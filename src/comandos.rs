//! Comandos chamados pela interface (pasta ui/) via `invoke`.
//! Cada alteração devolve uma mensagem; a interface recarrega os dados com `carregar`.

use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use chrono::{Duration, Local, NaiveDate, NaiveTime};
use serde::Serialize;
use tauri::State;

use crate::db::{self, Db};
use crate::logica::{self, agora, fmt_data_dia, fmt_duracao, hoje, texto_contagem};
use crate::models::{Aprofundamento, Backup, Contador, Dificuldade, EstudoAtivo, ItemCronograma, Revisao, Sessao};

pub struct Estado {
    pub db: Mutex<Db>,
    /// Backup escolhido, esperando a confirmação para ser importado.
    pub backup_pendente: Mutex<Option<Backup>>,
}

impl Estado {
    pub fn new(db: Db) -> Self {
        Self { db: Mutex::new(db), backup_pendente: Mutex::new(None) }
    }

    pub(crate) fn db(&self) -> MutexGuard<'_, Db> {
        // Um erro em outro comando não pode travar o app: recupera o banco mesmo assim.
        self.db.lock().unwrap_or_else(|e| e.into_inner())
    }
}

type R<T> = Result<T, String>;

fn erro(contexto: &str) -> impl Fn(rusqlite::Error) -> String + '_ {
    move |e| format!("{contexto}: {e}")
}

fn data(texto: &str) -> R<NaiveDate> {
    NaiveDate::parse_from_str(texto.trim(), "%Y-%m-%d").map_err(|_| "Data inválida.".to_string())
}

// ---------- leitura ----------

#[derive(Serialize)]
pub struct Dados {
    com_cronograma: bool,
    versao: &'static str,
    hoje: NaiveDate,
    tema: String,
    aprofundamento_ativo: bool,
    ativo: Option<EstudoAtivo>,
    sessoes: Vec<Sessao>,
    revisoes: Vec<Revisao>,
    cronograma: Vec<ItemCronograma>,
    contadores: Vec<Contador>,
    aprofundamentos: Vec<Aprofundamento>,
    semanas_estudos: Vec<logica::SemanaEstudos>,
    pasta: String,
    pasta_e_padrao: bool,
    pasta_padrao: Option<String>,
    pasta_backups: String,
    backups_mantidos: usize,
    iniciar_com_windows: bool,
    avisos_revisao: bool,
    aviso: Option<String>,
}

#[tauri::command]
pub fn carregar(estado: State<'_, Estado>) -> R<Dados> {
    let mut db = estado.db();
    let sessoes = db.listar_sessoes().map_err(erro("Erro ao ler sessões"))?;
    let padrao = db::pasta_padrao().ok();
    let revisoes = db.listar_revisoes(false).map_err(erro("Erro ao ler revisões"))?;
    // Primeira carga do dia: avisa as revisões pendentes (uma vez por dia, sem som).
    crate::notificacoes::avisar_se_preciso(&db, &revisoes, hoje());
    Ok(Dados {
        com_cronograma: cfg!(feature = "cronograma"),
        versao: env!("CARGO_PKG_VERSION"),
        hoje: hoje(),
        tema: db.get_estado("tema").ok().flatten().unwrap_or_else(|| "escuro".into()),
        aprofundamento_ativo: matches!(db.get_estado("aprofundamento"), Ok(Some(ref v)) if v == "ativo"),
        ativo: db.carregar_ativo().map_err(erro("Erro ao recuperar o cronômetro"))?,
        semanas_estudos: logica::materias_por_semana(&sessoes),
        sessoes,
        revisoes,
        cronograma: db.listar_cronograma().map_err(erro("Erro ao ler o cronograma"))?,
        contadores: db.listar_contadores().map_err(erro("Erro ao ler os contadores"))?,
        aprofundamentos: db.listar_aprofundamentos().map_err(erro("Erro ao ler os aprofundamentos"))?,
        pasta: db.pasta().display().to_string(),
        pasta_e_padrao: padrao.as_deref() == Some(db.pasta()),
        pasta_padrao: padrao.map(|p| p.display().to_string()),
        pasta_backups: db.pasta_backups().display().to_string(),
        backups_mantidos: db::BACKUPS_MANTIDOS,
        iniciar_com_windows: crate::inicializacao::ativo(),
        avisos_revisao: !matches!(db.get_estado(crate::notificacoes::CHAVE_LIGADO), Ok(Some(ref v)) if v == "desligado"),
        aviso: db.tirar_aviso(),
    })
}

/// Grava preferências simples da interface.
#[tauri::command]
pub fn definir_preferencia(estado: State<'_, Estado>, chave: String, valor: String) -> R<()> {
    let permitido = matches!(
        (chave.as_str(), valor.as_str()),
        ("tema", "escuro" | "claro") | ("aprofundamento", "ativo" | "inativo") | ("avisos_revisao", "ligado" | "desligado")
    );
    if !permitido {
        return Err("Preferência desconhecida.".into());
    }
    estado.db().set_estado(&chave, &valor).map_err(erro("Erro ao salvar a preferência"))
}

// ---------- cronômetro ----------

#[tauri::command]
pub fn iniciar_estudo(estado: State<'_, Estado>, materia: String) -> R<()> {
    let materia = materia.trim().to_string();
    if materia.is_empty() {
        return Err("Informe a matéria.".into());
    }
    let db = estado.db();
    if db.carregar_ativo().ok().flatten().is_some() {
        return Err("Já existe um estudo em andamento.".into());
    }
    db.salvar_ativo(&EstudoAtivo { materia, inicio: agora(), fim: None }).map_err(erro("Erro ao iniciar"))
}

/// `parar = true` grava o término (pede a dificuldade); `false` volta a contar.
#[tauri::command]
pub fn pausar_estudo(estado: State<'_, Estado>, parar: bool) -> R<()> {
    let db = estado.db();
    let Some(mut ativo) = db.carregar_ativo().map_err(erro("Erro ao ler o cronômetro"))? else {
        return Err("Nenhum estudo em andamento.".into());
    };
    ativo.fim = parar.then(agora);
    db.salvar_ativo(&ativo).map_err(erro("Erro ao salvar o cronômetro"))
}

#[tauri::command]
pub fn salvar_estudo(estado: State<'_, Estado>, dificuldade: Dificuldade) -> R<String> {
    let mut db = estado.db();
    let Some(ativo) = db.carregar_ativo().map_err(erro("Erro ao ler o cronômetro"))? else {
        return Err("Nenhum estudo em andamento.".into());
    };
    let fim = ativo.fim.unwrap_or_else(agora);
    let data = db
        .registrar_estudo(&ativo.materia, ativo.inicio, fim, dificuldade)
        .map_err(erro("Erro ao salvar a sessão"))?;
    Ok(format!(
        "\"{}\" salvo ({}). Revisão em {}.",
        ativo.materia,
        fmt_duracao((fim - ativo.inicio).num_seconds()),
        fmt_data_dia(data)
    ))
}

#[tauri::command]
pub fn descartar_estudo(estado: State<'_, Estado>) -> R<()> {
    estado.db().limpar_ativo().map_err(erro("Erro ao descartar"))
}

// ---------- revisões ----------

#[tauri::command]
pub fn registrar_revisao(estado: State<'_, Estado>, id: i64, dificuldade: Dificuldade) -> R<String> {
    let data = estado.db().registrar_revisao(id, hoje(), dificuldade).map_err(erro("Erro ao registrar a revisão"))?;
    Ok(format!("Próxima revisão em {}.", fmt_data_dia(data)))
}

#[tauri::command]
pub fn marcar_dominada(estado: State<'_, Estado>, id: i64) -> R<String> {
    estado.db().marcar_dominada(id).map_err(erro("Erro ao arquivar"))?;
    Ok("Matéria marcada como dominada e arquivada.".into())
}

#[tauri::command]
pub fn editar_revisao(estado: State<'_, Estado>, id: i64, titulo: String, data_revisao: String) -> R<String> {
    let titulo = titulo.trim().to_string();
    if titulo.is_empty() {
        return Err("Informe o título.".into());
    }
    let d = data(&data_revisao)?;
    estado.db().atualizar_revisao(id, &titulo, d).map_err(erro("Erro ao salvar a revisão"))?;
    Ok(format!("\"{titulo}\" marcada para {}.", fmt_data_dia(d)))
}

// ---------- histórico ----------

#[tauri::command]
pub fn editar_sessao(
    estado: State<'_, Estado>,
    id: i64,
    materia: String,
    dia: String,
    hora: String,
    duracao_seg: i64,
    dificuldade: Dificuldade,
) -> R<String> {
    let materia = materia.trim().to_string();
    if materia.is_empty() {
        return Err("Informe a matéria.".into());
    }
    let hora = NaiveTime::parse_from_str(hora.trim(), "%H:%M").map_err(|_| "Hora inválida.".to_string())?;
    if !(1..=24 * 3600).contains(&duracao_seg) {
        return Err("Duração inválida.".into());
    }
    let inicio = data(&dia)?.and_time(hora);
    let sessao = Sessao {
        id,
        materia,
        inicio,
        fim: inicio + Duration::seconds(duracao_seg),
        duracao_seg,
        dificuldade,
    };
    estado.db().atualizar_sessao(&sessao).map_err(erro("Erro ao salvar"))?;
    Ok("Sessão atualizada.".into())
}

#[tauri::command]
pub fn excluir_sessao(estado: State<'_, Estado>, id: i64) -> R<String> {
    estado.db().excluir_sessao(id).map_err(erro("Erro ao excluir"))?;
    Ok("Sessão excluída.".into())
}

// ---------- cronograma e aprofundamento ----------

#[tauri::command]
pub fn marcar_cronograma(estado: State<'_, Estado>, id: i64, feito: bool) -> R<()> {
    estado.db().marcar_cronograma(id, feito.then(hoje)).map_err(erro("Erro ao atualizar o cronograma"))
}

#[tauri::command]
pub fn agendar_revisao(estado: State<'_, Estado>, titulo: String, dificuldade: Dificuldade) -> R<String> {
    let data = estado
        .db()
        .criar_revisao_avulsa(&titulo, hoje(), dificuldade)
        .map_err(erro("Erro ao agendar a revisão"))?;
    Ok(format!("Revisão agendada para {}.", fmt_data_dia(data)))
}

#[tauri::command]
pub fn marcar_aprofundamento(estado: State<'_, Estado>, id: i64, feito: bool) -> R<()> {
    estado.db().marcar_aprofundamento(id, feito.then(hoje)).map_err(erro("Erro ao atualizar o aprofundamento"))
}

#[tauri::command]
pub fn marcar_aprofundamento_materia(estado: State<'_, Estado>, materia: String, feito: bool) -> R<()> {
    let materia = materia.trim().to_string();
    let chave = logica::normalizar(&materia);
    estado
        .db()
        .marcar_aprofundamento_materia(&chave, &materia, feito.then(hoje))
        .map_err(erro("Erro ao atualizar o aprofundamento"))
}

#[tauri::command]
pub async fn importar_cronograma(estado: State<'_, Estado>) -> R<Option<String>> {
    let Some(caminho) =
        rfd::FileDialog::new().set_title("Importar cronograma").add_filter("Texto", &["txt"]).pick_file()
    else {
        return Ok(None);
    };
    let texto = std::fs::read_to_string(&caminho).map_err(|e| format!("Erro ao ler o arquivo: {e}"))?;
    let itens = crate::cronograma::interpretar(&texto);
    if itens.is_empty() {
        return Err("Nenhum conteúdo válido encontrado. Use o formato semana|matéria|assunto.".into());
    }
    estado.db().substituir_cronograma(&itens).map_err(erro("Erro ao importar o cronograma"))?;
    Ok(Some(format!("Cronograma importado: {} conteúdos.", itens.len())))
}

// ---------- contadores ----------

#[tauri::command]
pub fn salvar_contador(estado: State<'_, Estado>, id: Option<i64>, nome: String, data_alvo: String) -> R<String> {
    let nome = nome.trim().to_string();
    if nome.is_empty() {
        return Err("Dê um nome ao contador.".into());
    }
    let d = data(&data_alvo)?;
    estado.db().salvar_contador(id, &nome, d).map_err(erro("Erro ao salvar o contador"))?;
    Ok(format!("{nome}: {}.", texto_contagem(d, hoje())))
}

#[tauri::command]
pub fn excluir_contador(estado: State<'_, Estado>, id: i64) -> R<()> {
    estado.db().excluir_contador(id).map_err(erro("Erro ao excluir o contador"))
}

// ---------- backup ----------

#[tauri::command]
pub async fn exportar_backup(estado: State<'_, Estado>) -> R<Option<String>> {
    let nome = format!("backup-estudos-{}.json", Local::now().format("%Y-%m-%d"));
    let Some(caminho) = rfd::FileDialog::new()
        .set_title("Exportar backup")
        .add_filter("JSON", &["json"])
        .set_file_name(nome)
        .save_file()
    else {
        return Ok(None);
    };
    let backup = estado.db().exportar().map_err(erro("Erro ao exportar"))?;
    let json = serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())?;
    std::fs::write(&caminho, json).map_err(|e| format!("Erro ao gravar: {e}"))?;
    Ok(Some(format!("Backup exportado para {}", caminho.display())))
}

/// Escolhe o arquivo e devolve o resumo; só importa depois de `confirmar_importacao`.
#[tauri::command]
pub async fn escolher_backup(estado: State<'_, Estado>) -> R<Option<String>> {
    let Some(caminho) = rfd::FileDialog::new().set_title("Importar backup").add_filter("JSON", &["json"]).pick_file()
    else {
        return Ok(None);
    };
    let texto = std::fs::read_to_string(&caminho).map_err(|e| format!("Erro ao ler o arquivo: {e}"))?;
    let b: Backup = serde_json::from_str(&texto).map_err(|e| format!("Arquivo inválido: {e}"))?;
    let resumo = format!("{} sessões e {} revisões", b.sessoes.len(), b.revisoes.len());
    *estado.backup_pendente.lock().unwrap_or_else(|e| e.into_inner()) = Some(b);
    Ok(Some(resumo))
}

#[tauri::command]
pub fn confirmar_importacao(estado: State<'_, Estado>, confirmar: bool) -> R<Option<String>> {
    let pendente = estado.backup_pendente.lock().unwrap_or_else(|e| e.into_inner()).take();
    match pendente {
        Some(b) if confirmar => {
            estado.db().importar(&b).map_err(erro("Erro ao importar (nada foi alterado)"))?;
            Ok(Some("Backup importado.".into()))
        }
        _ => Ok(None),
    }
}

#[tauri::command]
pub fn backup_agora(estado: State<'_, Estado>) -> R<String> {
    let arq = estado.db().backup_automatico()?;
    Ok(format!("Backup salvo em {}", arq.display()))
}

// ---------- configurações ----------

/// `padrao = true` volta para a pasta padrão; senão abre o seletor de pasta.
#[tauri::command]
pub async fn trocar_pasta(estado: State<'_, Estado>, padrao: bool) -> R<Option<String>> {
    let nova: PathBuf = if padrao {
        db::pasta_padrao()?
    } else {
        match rfd::FileDialog::new().set_title("Pasta dos dados").pick_folder() {
            Some(p) => p,
            None => return Ok(None),
        }
    };
    let mut db = estado.db();
    if db.carregar_ativo().ok().flatten().is_some() {
        return Err("Finalize ou descarte o estudo em andamento antes de trocar a pasta dos dados.".into());
    }
    let copiou = db.trocar_pasta(nova).map_err(|e| format!("Erro ao trocar a pasta: {e}"))?;
    let pasta = db.pasta().display().to_string();
    Ok(Some(if copiou { format!("Seus dados foram copiados para {pasta}.") } else { format!("Dados abertos de {pasta}.") }))
}

/// Abre no Explorer a pasta dos dados (`"dados"`) ou a de backups (`"backups"`).
#[tauri::command]
pub fn abrir_pasta(estado: State<'_, Estado>, qual: String) -> R<()> {
    let db = estado.db();
    let pasta = if qual == "backups" { db.pasta_backups() } else { db.pasta().to_path_buf() };
    let _ = std::fs::create_dir_all(&pasta);
    std::process::Command::new("explorer").arg(&pasta).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn definir_inicializacao(ligar: bool) -> R<String> {
    crate::inicializacao::definir(ligar).map_err(|e| format!("Erro ao configurar a inicialização: {e}"))?;
    Ok(if ligar { "O app vai abrir junto com o Windows." } else { "O app não vai mais abrir junto com o Windows." }.into())
}
