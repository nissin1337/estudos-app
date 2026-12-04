//! Persistência em SQLite (rusqlite com a feature `bundled`).

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate, NaiveDateTime};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

use crate::models::{Aprofundamento, Backup, Contador, Dificuldade, EstudoAtivo, ItemCronograma, Revisao, Sessao};
use crate::revisao::calcular_revisao;

const FMT_DATA_HORA: &str = "%Y-%m-%d %H:%M:%S";
const FMT_DATA: &str = "%Y-%m-%d";

/// Esquema do banco. `estado` guarda pares chave/valor (cronômetro ativo e tema).
const ESQUEMA: &str = "
    PRAGMA foreign_keys = ON;
    CREATE TABLE IF NOT EXISTS sessoes (
        id          INTEGER PRIMARY KEY AUTOINCREMENT,
        materia     TEXT    NOT NULL,
        inicio      TEXT    NOT NULL,
        fim         TEXT    NOT NULL,
        duracao_seg INTEGER NOT NULL,
        dificuldade TEXT    NOT NULL
    );
    CREATE TABLE IF NOT EXISTS revisoes (
        id              INTEGER PRIMARY KEY AUTOINCREMENT,
        sessao_id       INTEGER REFERENCES sessoes(id) ON DELETE CASCADE,
        materia         TEXT    NOT NULL,
        dificuldade     TEXT    NOT NULL,
        data_estudo     TEXT    NOT NULL,
        tempo_seg       INTEGER NOT NULL,
        data_revisao    TEXT    NOT NULL,
        revisoes_feitas INTEGER NOT NULL DEFAULT 0,
        dominada        INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE IF NOT EXISTS estado (
        chave TEXT PRIMARY KEY,
        valor TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS cronograma (
        id             INTEGER PRIMARY KEY AUTOINCREMENT,
        semana         INTEGER NOT NULL,
        materia        TEXT    NOT NULL,
        assunto        TEXT    NOT NULL,
        concluido_em   TEXT,
        aprofundado_em TEXT
    );
    CREATE TABLE IF NOT EXISTS aprofundamentos (
        chave    TEXT PRIMARY KEY,
        materia  TEXT NOT NULL,
        feito_em TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS contadores (
        id   INTEGER PRIMARY KEY AUTOINCREMENT,
        nome TEXT NOT NULL,
        data TEXT NOT NULL
    );
    CREATE TABLE IF NOT EXISTS quadros (
        id         INTEGER PRIMARY KEY AUTOINCREMENT,
        nome       TEXT NOT NULL,
        criado     TEXT NOT NULL,
        atualizado TEXT NOT NULL,
        dados      TEXT NOT NULL DEFAULT '',
        miniatura  TEXT NOT NULL DEFAULT '',
        texto      TEXT NOT NULL DEFAULT ''
    );
";

const COLS_CRONOGRAMA: &str = "id, semana, materia, assunto, concluido_em, aprofundado_em";

const COLS_SESSAO: &str = "id, materia, inicio, fim, duracao_seg, dificuldade";
const COLS_REVISAO: &str =
    "id, sessao_id, materia, dificuldade, data_estudo, tempo_seg, data_revisao, revisoes_feitas, dominada";
const LIMPAR_ATIVO: &str = "DELETE FROM estado WHERE chave IN ('ativo_materia', 'ativo_inicio', 'ativo_fim')";

const ARQUIVO_BANCO: &str = "estudos.db";
/// Nome da pasta em %APPDATA%. A versão pública usa outra pasta, para nunca
/// misturar com os dados da versão com cronograma no mesmo PC.
const NOME_PASTA_APP: &str = if cfg!(feature = "cronograma") { "EstudosApp" } else { "ControleDeEstudos" };
/// Pasta (dentro da pasta dos dados) com os arquivos de cada quadro.
const PASTA_QUADROS: &str = "Quadros";
/// Quantos backups automáticos manter na pasta Backups.
pub const BACKUPS_MANTIDOS: usize = 10;

pub struct Db {
    conn: Connection,
    /// Pasta onde está o `estudos.db` em uso.
    pasta: PathBuf,
    aviso: Option<String>,
}

// ---------- conversões de/para texto ----------

fn txt_dh(dt: NaiveDateTime) -> String {
    dt.format(FMT_DATA_HORA).to_string()
}

fn txt_d(d: NaiveDate) -> String {
    d.format(FMT_DATA).to_string()
}

fn erro_conv(col: usize, msg: String) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(col, rusqlite::types::Type::Text, msg.into())
}

fn ler_data_hora(row: &Row, col: usize) -> rusqlite::Result<NaiveDateTime> {
    let s: String = row.get(col)?;
    NaiveDateTime::parse_from_str(&s, FMT_DATA_HORA).map_err(|e| erro_conv(col, format!("data/hora inválida '{s}': {e}")))
}

fn ler_data(row: &Row, col: usize) -> rusqlite::Result<NaiveDate> {
    let s: String = row.get(col)?;
    NaiveDate::parse_from_str(&s, FMT_DATA).map_err(|e| erro_conv(col, format!("data inválida '{s}': {e}")))
}

fn ler_dificuldade(row: &Row, col: usize) -> rusqlite::Result<Dificuldade> {
    let s: String = row.get(col)?;
    Dificuldade::from_codigo(&s).ok_or_else(|| erro_conv(col, format!("dificuldade inválida '{s}'")))
}

fn sessao_de_linha(row: &Row) -> rusqlite::Result<Sessao> {
    Ok(Sessao {
        id: row.get(0)?,
        materia: row.get(1)?,
        inicio: ler_data_hora(row, 2)?,
        fim: ler_data_hora(row, 3)?,
        duracao_seg: row.get(4)?,
        dificuldade: ler_dificuldade(row, 5)?,
    })
}

fn revisao_de_linha(row: &Row) -> rusqlite::Result<Revisao> {
    Ok(Revisao {
        id: row.get(0)?,
        sessao_id: row.get(1)?,
        materia: row.get(2)?,
        dificuldade: ler_dificuldade(row, 3)?,
        data_estudo: ler_data(row, 4)?,
        tempo_seg: row.get(5)?,
        data_revisao: ler_data(row, 6)?,
        revisoes_feitas: row.get(7)?,
        dominada: row.get(8)?,
    })
}

fn ler_data_opcional(row: &Row, col: usize) -> rusqlite::Result<Option<NaiveDate>> {
    let s: Option<String> = row.get(col)?;
    s.map(|s| NaiveDate::parse_from_str(&s, FMT_DATA).map_err(|e| erro_conv(col, format!("data inválida '{s}': {e}"))))
        .transpose()
}

fn item_cronograma_de_linha(row: &Row) -> rusqlite::Result<ItemCronograma> {
    Ok(ItemCronograma {
        id: row.get(0)?,
        semana: row.get(1)?,
        materia: row.get(2)?,
        assunto: row.get(3)?,
        concluido_em: ler_data_opcional(row, 4)?,
        aprofundado_em: ler_data_opcional(row, 5)?,
    })
}

/// Apaga a pasta (tentando algumas vezes se um arquivo estiver em uso). `true` = não existe mais.
fn apagar_pasta(pasta: &Path) -> bool {
    for tentativa in 0..5 {
        if !pasta.exists() || std::fs::remove_dir_all(pasta).is_ok() {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(150 * (tentativa + 1)));
    }
    !pasta.exists()
}

/// Copia uma pasta inteira (com subpastas).
fn copiar_pasta(origem: &Path, destino: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(destino)?;
    for entrada in std::fs::read_dir(origem)? {
        let entrada = entrada?;
        let alvo = destino.join(entrada.file_name());
        if entrada.file_type()?.is_dir() {
            copiar_pasta(&entrada.path(), &alvo)?;
        } else {
            std::fs::copy(entrada.path(), alvo)?;
        }
    }
    Ok(())
}

// ---------- configuração (pasta dos dados) ----------

/// Configuração gravada em `%APPDATA%\EstudosApp\config.json` (fora do banco,
/// porque diz onde o banco está).
#[derive(Default, Serialize, Deserialize)]
struct Config {
    /// Pasta escolhida pelo usuário (ex.: dentro do Proton Drive). `None` = pasta padrão.
    pasta_dados: Option<PathBuf>,
}

/// Pasta padrão: `%APPDATA%\EstudosApp`. Também guarda o `config.json`.
pub fn pasta_padrao() -> Result<PathBuf, String> {
    let base = directories::BaseDirs::new().ok_or("Pasta de dados do usuário não encontrada")?;
    Ok(base.data_dir().join(NOME_PASTA_APP))
}

fn ler_config() -> Config {
    pasta_padrao()
        .ok()
        .and_then(|p| std::fs::read_to_string(p.join("config.json")).ok())
        .and_then(|txt| serde_json::from_str(&txt).ok())
        .unwrap_or_default()
}

fn gravar_config(config: &Config) -> Result<(), String> {
    let pasta = pasta_padrao()?;
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    std::fs::write(pasta.join("config.json"), json).map_err(|e| format!("Erro ao gravar config.json: {e}"))
}

/// Abre (ou cria) `estudos.db` dentro de `pasta` e garante as tabelas.
fn conectar(pasta: &Path) -> Result<Connection, String> {
    std::fs::create_dir_all(pasta).map_err(|e| format!("Erro ao criar {}: {e}", pasta.display()))?;
    let conn = Connection::open(pasta.join(ARQUIVO_BANCO)).map_err(|e| e.to_string())?;
    conn.execute_batch(ESQUEMA).map_err(|e| e.to_string())?;
    Ok(conn)
}

/// Dos nomes de arquivo na pasta Backups, quais apagar para sobrar só `manter`.
/// Considera apenas os backups automáticos (`backup-AAAA-MM-DD.json`).
fn backups_para_apagar(nomes: &[String], manter: usize) -> Vec<String> {
    let mut automaticos: Vec<&String> = nomes
        .iter()
        .filter(|n| {
            n.strip_prefix("backup-")
                .and_then(|r| r.strip_suffix(".json"))
                .is_some_and(|d| NaiveDate::parse_from_str(d, FMT_DATA).is_ok())
        })
        .collect();
    // A data no formato AAAA-MM-DD ordena em ordem cronológica.
    automaticos.sort();
    let excesso = automaticos.len().saturating_sub(manter);
    automaticos[..excesso].iter().map(|n| n.to_string()).collect()
}

impl Db {
    /// Abre o banco na pasta configurada (ou na padrão `%APPDATA%\EstudosApp`).
    /// Se a pasta configurada não existir (ex.: Proton Drive ainda não sincronizou),
    /// usa a padrão e deixa um aviso em `aviso`.
    pub fn abrir() -> Result<Db, String> {
        let padrao = pasta_padrao()?;
        let mut aviso = None;
        let pasta = match ler_config().pasta_dados {
            Some(p) if p.is_dir() => p,
            Some(p) => {
                aviso = Some(format!(
                    "A pasta dos dados ({}) não foi encontrada; usando a pasta padrão. \
                     Verifique se o Proton Drive está sincronizado e reabra o app.",
                    p.display()
                ));
                padrao
            }
            None => padrao,
        };
        let conn = conectar(&pasta)?;
        let mut db = Db { conn, pasta, aviso };
        db.semear_cronograma().map_err(|e| e.to_string())?;
        db.limpar_quadros_excluidos();
        Ok(db)
    }

    /// Pasta onde está o `estudos.db` em uso.
    pub fn pasta(&self) -> &Path {
        &self.pasta
    }

    /// Aviso gerado ao abrir (pasta configurada indisponível), entregue uma vez.
    pub fn tirar_aviso(&mut self) -> Option<String> {
        self.aviso.take()
    }

    /// Passa a usar `nova` como pasta dos dados.
    /// Se lá ainda não há `estudos.db`, copia o banco atual para lá; se já há
    /// (ex.: depois de formatar o PC), abre o que existe. Retorna `true` se copiou.
    pub fn trocar_pasta(&mut self, nova: PathBuf) -> Result<bool, String> {
        if nova == self.pasta {
            return Ok(false);
        }
        std::fs::create_dir_all(&nova).map_err(|e| format!("Erro ao criar {}: {e}", nova.display()))?;
        let destino = nova.join(ARQUIVO_BANCO);
        let copiou = !destino.exists();
        if copiou {
            // VACUUM INTO grava uma cópia consistente do banco aberto.
            let caminho = destino.to_string_lossy().replace('\'', "''");
            self.conn
                .execute_batch(&format!("VACUUM INTO '{caminho}'"))
                .map_err(|e| format!("Erro ao copiar o banco: {e}"))?;
            // Os arquivos dos quadros (páginas de PDF, imagens) vão junto.
            let quadros = self.pasta_quadros();
            let destino_quadros = nova.join(PASTA_QUADROS);
            if quadros.is_dir() && !destino_quadros.exists() {
                copiar_pasta(&quadros, &destino_quadros).map_err(|e| format!("Erro ao copiar os quadros: {e}"))?;
            }
        }
        self.conn = conectar(&nova)?;
        self.pasta = nova;
        self.semear_cronograma().map_err(|e| e.to_string())?;
        let padrao = pasta_padrao()?;
        let pasta_dados = (self.pasta != padrao).then(|| self.pasta.clone());
        gravar_config(&Config { pasta_dados })?;
        Ok(copiou)
    }

    /// Pasta dos backups automáticos.
    pub fn pasta_backups(&self) -> PathBuf {
        self.pasta.join("Backups")
    }

    /// Grava `Backups\backup-AAAA-MM-DD.json` e mantém só os 10 mais recentes.
    pub fn backup_automatico(&self) -> Result<PathBuf, String> {
        let pasta = self.pasta_backups();
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        let arquivo = pasta.join(format!("backup-{}.json", Local::now().format(FMT_DATA)));
        let backup = self.exportar().map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(&backup).map_err(|e| e.to_string())?;
        std::fs::write(&arquivo, json).map_err(|e| format!("Erro ao gravar o backup: {e}"))?;

        let nomes: Vec<String> = std::fs::read_dir(&pasta)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .collect();
        for nome in backups_para_apagar(&nomes, BACKUPS_MANTIDOS) {
            let _ = std::fs::remove_file(pasta.join(nome));
        }
        Ok(arquivo)
    }

    /// Na primeira execução, carrega o cronograma embutido no executável.
    fn semear_cronograma(&mut self) -> rusqlite::Result<()> {
        let total: i64 = self.conn.query_row("SELECT COUNT(*) FROM cronograma", [], |r| r.get(0))?;
        if total > 0 {
            return Ok(());
        }
        self.substituir_cronograma(&crate::cronograma::itens_padrao())
    }

    /// Troca todo o cronograma pelos itens informados (as marcações são perdidas).
    pub fn substituir_cronograma(&mut self, itens: &[crate::cronograma::ItemPadrao]) -> rusqlite::Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM cronograma", [])?;
        for item in itens {
            tx.execute(
                "INSERT INTO cronograma (semana, materia, assunto) VALUES (?1, ?2, ?3)",
                params![item.semana, item.materia, item.assunto],
            )?;
        }
        tx.commit()
    }

    // ---------- cronograma e aprofundamento ----------

    pub fn listar_cronograma(&self) -> rusqlite::Result<Vec<ItemCronograma>> {
        let mut stmt = self
            .conn
            .prepare(&format!("SELECT {COLS_CRONOGRAMA} FROM cronograma ORDER BY semana, id"))?;
        let linhas = stmt.query_map([], item_cronograma_de_linha)?;
        linhas.collect()
    }

    /// Marca (Some) ou desmarca (None) um conteúdo como concluído no cronograma.
    pub fn marcar_cronograma(&self, id: i64, dia: Option<NaiveDate>) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE cronograma SET concluido_em = ?1 WHERE id = ?2",
            params![dia.map(txt_d), id],
        )?;
        Ok(())
    }

    /// Marca (Some) ou desmarca (None) o aprofundamento de um conteúdo.
    pub fn marcar_aprofundamento(&self, id: i64, dia: Option<NaiveDate>) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE cronograma SET aprofundado_em = ?1 WHERE id = ?2",
            params![dia.map(txt_d), id],
        )?;
        Ok(())
    }

    /// Cria uma revisão que não vem de uma sessão cronometrada (ex.: item do cronograma).
    pub fn criar_revisao_avulsa(&self, materia: &str, dia: NaiveDate, dificuldade: Dificuldade) -> rusqlite::Result<NaiveDate> {
        let data_revisao = calcular_revisao(dia, dificuldade);
        self.conn.execute(
            "INSERT INTO revisoes (sessao_id, materia, dificuldade, data_estudo, tempo_seg, data_revisao)
             VALUES (NULL, ?1, ?2, ?3, 0, ?4)",
            params![materia, dificuldade.codigo(), txt_d(dia), txt_d(data_revisao)],
        )?;
        Ok(data_revisao)
    }

    // ---------- estado (chave/valor) ----------

    pub fn get_estado(&self, chave: &str) -> rusqlite::Result<Option<String>> {
        self.conn
            .query_row("SELECT valor FROM estado WHERE chave = ?1", [chave], |r| r.get(0))
            .optional()
    }

    pub fn set_estado(&self, chave: &str, valor: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO estado (chave, valor) VALUES (?1, ?2)
             ON CONFLICT(chave) DO UPDATE SET valor = excluded.valor",
            params![chave, valor],
        )?;
        Ok(())
    }

    // ---------- cronômetro ativo ----------

    /// Recupera o estudo em andamento (se o app foi fechado com o cronômetro rodando).
    pub fn carregar_ativo(&self) -> rusqlite::Result<Option<EstudoAtivo>> {
        let (Some(materia), Some(inicio)) = (self.get_estado("ativo_materia")?, self.get_estado("ativo_inicio")?) else {
            return Ok(None);
        };
        let Ok(inicio) = NaiveDateTime::parse_from_str(&inicio, FMT_DATA_HORA) else {
            return Ok(None);
        };
        let fim = self
            .get_estado("ativo_fim")?
            .and_then(|s| NaiveDateTime::parse_from_str(&s, FMT_DATA_HORA).ok());
        Ok(Some(EstudoAtivo { materia, inicio, fim }))
    }

    pub fn salvar_ativo(&self, ativo: &EstudoAtivo) -> rusqlite::Result<()> {
        self.set_estado("ativo_materia", &ativo.materia)?;
        self.set_estado("ativo_inicio", &txt_dh(ativo.inicio))?;
        match ativo.fim {
            Some(fim) => self.set_estado("ativo_fim", &txt_dh(fim))?,
            None => {
                self.conn.execute("DELETE FROM estado WHERE chave = 'ativo_fim'", [])?;
            }
        }
        Ok(())
    }

    pub fn limpar_ativo(&self) -> rusqlite::Result<()> {
        self.conn.execute(LIMPAR_ATIVO, [])?;
        Ok(())
    }

    // ---------- sessões ----------

    /// Grava a sessão concluída, agenda a primeira revisão e limpa o cronômetro,
    /// tudo numa única transação. Retorna a data da revisão.
    pub fn registrar_estudo(
        &mut self,
        materia: &str,
        inicio: NaiveDateTime,
        fim: NaiveDateTime,
        dificuldade: Dificuldade,
    ) -> rusqlite::Result<NaiveDate> {
        let duracao = (fim - inicio).num_seconds().max(0);
        let data_revisao = calcular_revisao(fim.date(), dificuldade);
        let tx = self.conn.transaction()?;
        tx.execute(
            "INSERT INTO sessoes (materia, inicio, fim, duracao_seg, dificuldade) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![materia, txt_dh(inicio), txt_dh(fim), duracao, dificuldade.codigo()],
        )?;
        let sessao_id = tx.last_insert_rowid();
        tx.execute(
            "INSERT INTO revisoes (sessao_id, materia, dificuldade, data_estudo, tempo_seg, data_revisao)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![sessao_id, materia, dificuldade.codigo(), txt_d(fim.date()), duracao, txt_d(data_revisao)],
        )?;
        tx.execute(LIMPAR_ATIVO, [])?;
        tx.commit()?;
        Ok(data_revisao)
    }

    pub fn listar_sessoes(&self) -> rusqlite::Result<Vec<Sessao>> {
        let mut stmt = self
            .conn
            .prepare(&format!("SELECT {COLS_SESSAO} FROM sessoes ORDER BY inicio DESC, id DESC"))?;
        let linhas = stmt.query_map([], sessao_de_linha)?;
        linhas.collect()
    }

    /// Atualiza uma sessão editada e mantém a revisão vinculada coerente.
    pub fn atualizar_sessao(&mut self, s: &Sessao) -> rusqlite::Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute(
            "UPDATE sessoes SET materia = ?1, inicio = ?2, fim = ?3, duracao_seg = ?4, dificuldade = ?5 WHERE id = ?6",
            params![s.materia, txt_dh(s.inicio), txt_dh(s.fim), s.duracao_seg, s.dificuldade.codigo(), s.id],
        )?;
        tx.execute(
            "UPDATE revisoes SET materia = ?1, data_estudo = ?2, tempo_seg = ?3 WHERE sessao_id = ?4",
            params![s.materia, txt_d(s.fim.date()), s.duracao_seg, s.id],
        )?;
        tx.commit()
    }

    /// Exclui a sessão e a revisão vinculada a ela.
    pub fn excluir_sessao(&mut self, id: i64) -> rusqlite::Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM revisoes WHERE sessao_id = ?1", [id])?;
        tx.execute("DELETE FROM sessoes WHERE id = ?1", [id])?;
        tx.commit()
    }

    // ---------- revisões ----------

    pub fn listar_revisoes(&self, incluir_dominadas: bool) -> rusqlite::Result<Vec<Revisao>> {
        let filtro = if incluir_dominadas { "" } else { "WHERE dominada = 0" };
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {COLS_REVISAO} FROM revisoes {filtro} ORDER BY data_revisao, materia"
        ))?;
        let linhas = stmt.query_map([], revisao_de_linha)?;
        linhas.collect()
    }

    /// Registra uma revisão feita em `dia` e agenda a próxima. Retorna a nova data.
    pub fn registrar_revisao(&self, id: i64, dia: NaiveDate, dificuldade: Dificuldade) -> rusqlite::Result<NaiveDate> {
        let proxima = calcular_revisao(dia, dificuldade);
        self.conn.execute(
            "UPDATE revisoes SET dificuldade = ?1, data_revisao = ?2, revisoes_feitas = revisoes_feitas + 1 WHERE id = ?3",
            params![dificuldade.codigo(), txt_d(proxima), id],
        )?;
        Ok(proxima)
    }

    /// Altera manualmente o título e o dia da próxima revisão.
    pub fn atualizar_revisao(&self, id: i64, titulo: &str, data: NaiveDate) -> rusqlite::Result<()> {
        self.conn.execute(
            "UPDATE revisoes SET materia = ?1, data_revisao = ?2 WHERE id = ?3",
            params![titulo, txt_d(data), id],
        )?;
        Ok(())
    }

    /// Arquiva a matéria e encerra o ciclo de revisões.
    pub fn marcar_dominada(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE revisoes SET dominada = 1 WHERE id = ?1", [id])?;
        Ok(())
    }

    // ---------- aprofundamento pelas matérias estudadas (versão pública) ----------

    /// Matérias já aprofundadas: chave normalizada -> dia.
    pub fn listar_aprofundamentos(&self) -> rusqlite::Result<Vec<Aprofundamento>> {
        let mut stmt = self.conn.prepare("SELECT chave, materia, feito_em FROM aprofundamentos")?;
        let linhas = stmt.query_map([], |row| {
            Ok(Aprofundamento { chave: row.get(0)?, materia: row.get(1)?, feito_em: ler_data(row, 2)? })
        })?;
        linhas.collect()
    }

    /// Marca (Some) ou desmarca (None) o aprofundamento de uma matéria estudada.
    pub fn marcar_aprofundamento_materia(
        &self,
        chave: &str,
        materia: &str,
        dia: Option<NaiveDate>,
    ) -> rusqlite::Result<()> {
        match dia {
            Some(d) => self.conn.execute(
                "INSERT INTO aprofundamentos (chave, materia, feito_em) VALUES (?1, ?2, ?3)
                 ON CONFLICT(chave) DO UPDATE SET materia = excluded.materia, feito_em = excluded.feito_em",
                params![chave, materia, txt_d(d)],
            )?,
            None => self.conn.execute("DELETE FROM aprofundamentos WHERE chave = ?1", [chave])?,
        };
        Ok(())
    }

    // ---------- contadores de dias ----------

    pub fn listar_contadores(&self) -> rusqlite::Result<Vec<Contador>> {
        let mut stmt = self.conn.prepare("SELECT id, nome, data FROM contadores ORDER BY data, nome")?;
        let linhas = stmt.query_map([], |row| {
            Ok(Contador { id: row.get(0)?, nome: row.get(1)?, data: ler_data(row, 2)? })
        })?;
        linhas.collect()
    }

    /// Cria (id = None) ou atualiza um contador.
    pub fn salvar_contador(&self, id: Option<i64>, nome: &str, data: NaiveDate) -> rusqlite::Result<()> {
        match id {
            Some(id) => self.conn.execute(
                "UPDATE contadores SET nome = ?1, data = ?2 WHERE id = ?3",
                params![nome, txt_d(data), id],
            )?,
            None => self
                .conn
                .execute("INSERT INTO contadores (nome, data) VALUES (?1, ?2)", params![nome, txt_d(data)])?,
        };
        Ok(())
    }

    pub fn excluir_contador(&self, id: i64) -> rusqlite::Result<()> {
        self.conn.execute("DELETE FROM contadores WHERE id = ?1", [id])?;
        Ok(())
    }

    // ---------- backup ----------

    pub fn exportar(&self) -> rusqlite::Result<Backup> {
        Ok(Backup {
            versao: 2,
            exportado_em: Local::now().naive_local(),
            sessoes: self.listar_sessoes()?,
            revisoes: self.listar_revisoes(true)?,
            cronograma: self.listar_cronograma()?,
            contadores: self.listar_contadores()?,
            aprofundamentos: self.listar_aprofundamentos()?,
        })
    }

    /// Substitui todos os dados pelos do backup. Se algo falhar, nada é alterado.
    pub fn importar(&mut self, b: &Backup) -> rusqlite::Result<()> {
        let tx = self.conn.transaction()?;
        tx.execute("DELETE FROM revisoes", [])?;
        tx.execute("DELETE FROM sessoes", [])?;
        for s in &b.sessoes {
            tx.execute(
                &format!("INSERT INTO sessoes ({COLS_SESSAO}) VALUES (?1, ?2, ?3, ?4, ?5, ?6)"),
                params![s.id, s.materia, txt_dh(s.inicio), txt_dh(s.fim), s.duracao_seg, s.dificuldade.codigo()],
            )?;
        }
        for r in &b.revisoes {
            tx.execute(
                &format!("INSERT INTO revisoes ({COLS_REVISAO}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)"),
                params![
                    r.id,
                    r.sessao_id,
                    r.materia,
                    r.dificuldade.codigo(),
                    txt_d(r.data_estudo),
                    r.tempo_seg,
                    txt_d(r.data_revisao),
                    r.revisoes_feitas,
                    r.dominada
                ],
            )?;
        }
        if !b.aprofundamentos.is_empty() {
            tx.execute("DELETE FROM aprofundamentos", [])?;
            for a in &b.aprofundamentos {
                tx.execute(
                    "INSERT INTO aprofundamentos (chave, materia, feito_em) VALUES (?1, ?2, ?3)",
                    params![a.chave, a.materia, txt_d(a.feito_em)],
                )?;
            }
        }
        if !b.contadores.is_empty() {
            tx.execute("DELETE FROM contadores", [])?;
            for c in &b.contadores {
                tx.execute(
                    "INSERT INTO contadores (id, nome, data) VALUES (?1, ?2, ?3)",
                    params![c.id, c.nome, txt_d(c.data)],
                )?;
            }
        }
        // Backups antigos não têm cronograma: nesse caso o atual é mantido.
        if !b.cronograma.is_empty() {
            tx.execute("DELETE FROM cronograma", [])?;
            for c in &b.cronograma {
                tx.execute(
                    &format!("INSERT INTO cronograma ({COLS_CRONOGRAMA}) VALUES (?1, ?2, ?3, ?4, ?5, ?6)"),
                    params![
                        c.id,
                        c.semana,
                        c.materia,
                        c.assunto,
                        c.concluido_em.map(txt_d),
                        c.aprofundado_em.map(txt_d)
                    ],
                )?;
            }
        }
        tx.commit()
    }
}

// ---------- quadros (aba Quadros) ----------

/// Quadro na lista: sem o conteúdo, que só é lido ao abrir.
#[derive(Serialize)]
pub struct ResumoQuadro {
    pub id: i64,
    pub nome: String,
    pub criado: String,
    pub atualizado: String,
    pub miniatura: String,
    /// Textos escritos no quadro e nomes dos PDFs, para a busca.
    pub texto: String,
}

#[derive(Serialize)]
pub struct Quadro {
    pub id: i64,
    pub nome: String,
    /// JSON com os elementos, gravado e lido pela interface.
    pub dados: String,
}

impl Db {
    pub fn pasta_quadros(&self) -> PathBuf {
        self.pasta.join(PASTA_QUADROS)
    }

    /// Pasta com os arquivos (páginas de PDF, imagens) de um quadro.
    pub fn pasta_quadro(&self, id: i64) -> PathBuf {
        self.pasta_quadros().join(id.to_string())
    }

    pub fn listar_quadros(&self) -> rusqlite::Result<Vec<ResumoQuadro>> {
        let mut st = self.conn.prepare(
            "SELECT id, nome, criado, atualizado, miniatura, texto FROM quadros ORDER BY atualizado DESC, id DESC",
        )?;
        let linhas = st.query_map([], |r| {
            Ok(ResumoQuadro {
                id: r.get(0)?,
                nome: r.get(1)?,
                criado: r.get(2)?,
                atualizado: r.get(3)?,
                miniatura: r.get(4)?,
                texto: r.get(5)?,
            })
        })?;
        linhas.collect()
    }

    pub fn criar_quadro(&self, nome: &str) -> rusqlite::Result<i64> {
        let agora = txt_dh(Local::now().naive_local());
        self.conn.execute(
            "INSERT INTO quadros (nome, criado, atualizado) VALUES (?1, ?2, ?2)",
            params![nome, agora],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn abrir_quadro(&self, id: i64) -> rusqlite::Result<Option<Quadro>> {
        self.conn
            .query_row("SELECT id, nome, dados FROM quadros WHERE id = ?1", [id], |r| {
                Ok(Quadro { id: r.get(0)?, nome: r.get(1)?, dados: r.get(2)? })
            })
            .optional()
    }

    /// Grava o conteúdo. A miniatura vazia mantém a anterior; `editado` = false
    /// (só mudou a posição da tela) não mexe na data de edição.
    pub fn salvar_quadro(&self, id: i64, dados: &str, miniatura: &str, texto: &str, editado: bool) -> rusqlite::Result<()> {
        let agora = txt_dh(Local::now().naive_local());
        self.conn.execute(
            "UPDATE quadros SET dados = ?2, texto = ?3,
                    atualizado = CASE WHEN ?6 THEN ?4 ELSE atualizado END,
                    miniatura = CASE WHEN ?5 = '' THEN miniatura ELSE ?5 END
             WHERE id = ?1",
            params![id, dados, texto, agora, miniatura, editado],
        )?;
        Ok(())
    }

    pub fn renomear_quadro(&self, id: i64, nome: &str) -> rusqlite::Result<()> {
        self.conn.execute("UPDATE quadros SET nome = ?2 WHERE id = ?1", params![id, nome])?;
        Ok(())
    }

    /// Cria uma cópia do quadro (com os arquivos) e devolve o id novo.
    pub fn duplicar_quadro(&self, id: i64, nome: &str) -> Result<i64, String> {
        let agora = txt_dh(Local::now().naive_local());
        self.conn
            .execute(
                "INSERT INTO quadros (nome, criado, atualizado, dados, miniatura, texto)
                 SELECT ?2, ?3, ?3, dados, miniatura, texto FROM quadros WHERE id = ?1",
                params![id, nome, agora],
            )
            .map_err(|e| e.to_string())?;
        let novo = self.conn.last_insert_rowid();
        let origem = self.pasta_quadro(id);
        if origem.is_dir() {
            copiar_pasta(&origem, &self.pasta_quadro(novo)).map_err(|e| format!("Erro ao copiar os arquivos: {e}"))?;
        }
        Ok(novo)
    }

    /// Apaga o quadro e a pasta com os arquivos dele. Se o Windows ainda estiver
    /// usando algum arquivo (antivírus, indexação), a pasta fica anotada e é
    /// apagada na próxima vez que o app abrir.
    pub fn excluir_quadro(&self, id: i64) -> Result<(), String> {
        self.conn.execute("DELETE FROM quadros WHERE id = ?1", [id]).map_err(|e| e.to_string())?;
        if !apagar_pasta(&self.pasta_quadro(id)) {
            let mut pendentes = self.quadros_a_apagar();
            pendentes.push(id);
            let txt = pendentes.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
            self.conn
                .execute("INSERT OR REPLACE INTO estado (chave, valor) VALUES ('quadros_apagar', ?1)", [txt])
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn quadros_a_apagar(&self) -> Vec<i64> {
        self.conn
            .query_row("SELECT valor FROM estado WHERE chave = 'quadros_apagar'", [], |r| r.get::<_, String>(0))
            .optional()
            .ok()
            .flatten()
            .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default()
    }

    /// Termina de apagar as pastas de quadros excluídos que ficaram presas.
    pub fn limpar_quadros_excluidos(&self) {
        let pendentes = self.quadros_a_apagar();
        if pendentes.is_empty() {
            return;
        }
        let restantes: Vec<i64> = pendentes
            .into_iter()
            .filter(|id| {
                // Nunca apaga a pasta de um quadro que existe.
                let existe = self
                    .conn
                    .query_row("SELECT 1 FROM quadros WHERE id = ?1", [id], |_| Ok(()))
                    .optional()
                    .ok()
                    .flatten()
                    .is_some();
                !existe && !apagar_pasta(&self.pasta_quadro(*id))
            })
            .collect();
        let txt = restantes.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
        let _ = self.conn.execute("INSERT OR REPLACE INTO estado (chave, valor) VALUES ('quadros_apagar', ?1)", [txt]);
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mantem_so_os_backups_automaticos_mais_recentes() {
        let mut nomes: Vec<String> = (1..=12).map(|d| format!("backup-2026-12-{d:02}.json")).collect();
        // Arquivos que não são backups automáticos nunca são apagados.
        nomes.push("backup-estudos-2026-01-01.json".into());
        nomes.push("anotacoes.txt".into());
        let apagar = backups_para_apagar(&nomes, 10);
        assert_eq!(apagar, vec!["backup-2026-12-01.json".to_string(), "backup-2026-12-02.json".to_string()]);
        assert!(backups_para_apagar(&nomes[..5], 10).is_empty());
    }
}

#[cfg(test)]
mod testes_copia {
    use super::*;

    /// A troca de pasta copia o banco com VACUUM INTO; confere que a cópia abre com os dados.
    #[test]
    fn vacuum_into_copia_o_banco() {
        let pasta = std::env::temp_dir().join(format!("estudos-teste-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        let origem = conectar(&pasta.join("a")).unwrap();
        origem.execute("INSERT INTO contadores (nome, data) VALUES ('Prova', '2027-01-10')", []).unwrap();
        let destino = pasta.join("b's").join(ARQUIVO_BANCO);
        std::fs::create_dir_all(destino.parent().unwrap()).unwrap();
        let caminho = destino.to_string_lossy().replace('\'', "''");
        origem.execute_batch(&format!("VACUUM INTO '{caminho}'")).unwrap();
        let copia = conectar(destino.parent().unwrap()).unwrap();
        let n: i64 = copia.query_row("SELECT COUNT(*) FROM contadores", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 1);
        drop((origem, copia));
        let _ = std::fs::remove_dir_all(&pasta);
    }
}

#[cfg(test)]
mod testes_quadros {
    use super::*;

    #[test]
    fn cria_salva_duplica_e_exclui_quadro() {
        let pasta = std::env::temp_dir().join(format!("estudos-quadros-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        let db = Db { conn: conectar(&pasta).unwrap(), pasta: pasta.clone(), aviso: None };
        let id = db.criar_quadro("Física").unwrap();
        db.salvar_quadro(id, "{\"elementos\":[]}", "data:image/png;base64,AA", "ondas", true).unwrap();
        // Miniatura vazia mantém a anterior.
        db.salvar_quadro(id, "{}", "", "ondas mru", false).unwrap();
        let lista = db.listar_quadros().unwrap();
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].miniatura, "data:image/png;base64,AA");
        assert_eq!(lista[0].texto, "ondas mru");
        assert_eq!(db.abrir_quadro(id).unwrap().unwrap().dados, "{}");

        std::fs::create_dir_all(db.pasta_quadro(id)).unwrap();
        std::fs::write(db.pasta_quadro(id).join("a.png"), b"x").unwrap();
        let copia = db.duplicar_quadro(id, "Física (cópia)").unwrap();
        assert!(db.pasta_quadro(copia).join("a.png").is_file());

        db.excluir_quadro(id).unwrap();
        assert!(!db.pasta_quadro(id).exists());
        assert!(db.abrir_quadro(id).unwrap().is_none());
        assert_eq!(db.listar_quadros().unwrap().len(), 1);
        drop(db);
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
