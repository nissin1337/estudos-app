//! Interface gráfica (eframe/egui).

use std::time::Duration as StdDuration;

use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use eframe::egui::{self, Color32, RichText};

use crate::db::Db;
use crate::models::{Aprofundamento, Backup, Contador, Dificuldade, EstudoAtivo, ItemCronograma, Revisao, Sessao};
use crate::revisao::dia_semana;

const VERDE: Color32 = Color32::from_rgb(46, 160, 67);
const AMARELO: Color32 = Color32::from_rgb(222, 176, 28);
const VERMELHO: Color32 = Color32::from_rgb(212, 56, 56);
const AZUL: Color32 = Color32::from_rgb(58, 136, 230);

fn cor_dificuldade(d: Dificuldade) -> Color32 {
    match d {
        Dificuldade::Facil => VERDE,
        Dificuldade::Medio => AMARELO,
        Dificuldade::Dificil => VERMELHO,
    }
}

// ---------- formatação ----------

/// Hora local atual, sem frações de segundo.
fn agora() -> NaiveDateTime {
    let n = Local::now().naive_local();
    n.with_nanosecond(0).unwrap_or(n)
}

fn fmt_data(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// Duração legível: "1h 05min", "12min 30s", "45s".
fn fmt_duracao(seg: i64) -> String {
    let seg = seg.max(0);
    let (h, m, s) = (seg / 3600, (seg % 3600) / 60, seg % 60);
    if h > 0 {
        format!("{h}h {m:02}min")
    } else if m > 0 {
        format!("{m}min {s:02}s")
    } else {
        format!("{s}s")
    }
}

/// Formato do cronômetro: HH:MM:SS.
fn fmt_cronometro(seg: i64) -> String {
    let seg = seg.max(0);
    format!("{:02}:{:02}:{:02}", seg / 3600, (seg % 3600) / 60, seg % 60)
}

fn aplicar_tema(ctx: &egui::Context, escuro: bool) {
    ctx.set_visuals(if escuro { egui::Visuals::dark() } else { egui::Visuals::light() });
}

/// Três botões coloridos de dificuldade. Retorna a escolhida, se houver clique.
fn botoes_dificuldade(ui: &mut egui::Ui) -> Option<Dificuldade> {
    let mut escolha = None;
    ui.horizontal(|ui| {
        for d in Dificuldade::TODAS {
            let texto = RichText::new(d.nome()).size(18.0).strong().color(Color32::BLACK);
            let botao = egui::Button::new(texto).fill(cor_dificuldade(d)).min_size(egui::vec2(120.0, 42.0));
            if ui.add(botao).clicked() {
                escolha = Some(d);
            }
        }
    });
    escolha
}

const MESES: [&str; 12] = [
    "Janeiro", "Fevereiro", "Março", "Abril", "Maio", "Junho", "Julho", "Agosto", "Setembro", "Outubro", "Novembro",
    "Dezembro",
];

/// Primeiro dia do mês de `d`.
fn inicio_mes(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}

/// Calendário mensal em português para escolher um dia.
/// `mes` é o primeiro dia do mês exibido. Retorna `true` quando um dia é clicado.
fn calendario(ui: &mut egui::Ui, id: &str, selecionada: &mut NaiveDate, mes: &mut NaiveDate) -> bool {
    let hoje = Local::now().date_naive();
    let mut clicou = false;
    ui.horizontal(|ui| {
        if ui.button(" < ").on_hover_text("Mês anterior").clicked() {
            *mes = inicio_mes(*mes - Duration::days(1));
        }
        ui.label(RichText::new(format!("{} de {}", MESES[mes.month0() as usize], mes.year())).strong());
        if ui.button(" > ").on_hover_text("Próximo mês").clicked() {
            *mes = inicio_mes(*mes + Duration::days(32));
        }
        if ui.small_button("Hoje").clicked() {
            *mes = inicio_mes(hoje);
        }
    });
    egui::Grid::new(id).spacing([6.0, 4.0]).show(ui, |ui| {
        for nome in ["Dom", "Seg", "Ter", "Qua", "Qui", "Sex", "Sáb"] {
            ui.label(RichText::new(nome).weak());
        }
        ui.end_row();
        let mut coluna = mes.weekday().num_days_from_sunday();
        for _ in 0..coluna {
            ui.label("");
        }
        let mut dia = *mes;
        while dia.month() == mes.month() {
            let mut texto = RichText::new(format!("{:>2}", dia.day())).monospace();
            if dia == hoje {
                texto = texto.strong().color(AZUL);
            }
            if ui.add(egui::SelectableLabel::new(dia == *selecionada, texto)).clicked() {
                *selecionada = dia;
                clicou = true;
            }
            coluna += 1;
            if coluna == 7 {
                ui.end_row();
                coluna = 0;
            }
            dia += Duration::days(1);
        }
    });
    clicou
}

/// Texto da contagem regressiva: "faltam 12 dias", "é amanhã", "é hoje", "passou há 3 dias".
fn texto_contagem(data: NaiveDate, hoje: NaiveDate) -> String {
    match (data - hoje).num_days() {
        0 => "é hoje!".into(),
        1 => "é amanhã".into(),
        n if n > 1 => format!("faltam {n} dias"),
        -1 => "foi ontem".into(),
        n => format!("passou há {} dias", -n),
    }
}

/// Janela centralizada usada como diálogo.
fn dialogo(titulo: &str) -> egui::Window<'_> {
    egui::Window::new(titulo)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
}

// ---------- estado da interface ----------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Aba {
    Estudo,
    Revisoes,
    Historico,
    Cronograma,
    Aprofundamento,
}

fn fracao(feitos: usize, total: usize) -> f32 {
    if total == 0 {
        0.0
    } else {
        feitos as f32 / total as f32
    }
}

/// Texto em minúsculas e sem acentos, para a pesquisa ignorar "á", "ç" etc.
fn normalizar(texto: &str) -> String {
    texto
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

/// O item combina com a pesquisa se todas as palavras aparecem na matéria ou no assunto.
fn combina(item: &ItemCronograma, busca: &str) -> bool {
    let alvo = normalizar(&format!("{} {}", item.materia, item.assunto));
    normalizar(busca).split_whitespace().all(|palavra| alvo.contains(palavra))
}

/// Matéria que a pessoa já estudou (base do aprofundamento na versão pública).
struct MateriaEstudada {
    chave: String,
    materia: String,
    primeiro_estudo: NaiveDate,
}

/// Agrupa as matérias estudadas pela semana (segunda a domingo) do primeiro estudo.
/// A mesma matéria escrita com outra caixa ou sem acento conta uma vez só.
fn materias_por_semana(sessoes: &[Sessao]) -> Vec<(NaiveDate, Vec<MateriaEstudada>)> {
    let mut primeira: std::collections::HashMap<String, MateriaEstudada> = Default::default();
    for s in sessoes {
        let nome = s.materia.trim();
        let chave = normalizar(nome);
        let dia = s.inicio.date();
        let m = primeira.entry(chave.clone()).or_insert_with(|| MateriaEstudada {
            chave,
            materia: nome.to_string(),
            primeiro_estudo: dia,
        });
        if dia < m.primeiro_estudo {
            m.primeiro_estudo = dia;
            m.materia = nome.to_string();
        }
    }
    let mut semanas: std::collections::BTreeMap<NaiveDate, Vec<MateriaEstudada>> = Default::default();
    for m in primeira.into_values() {
        let segunda = m.primeiro_estudo - Duration::days(i64::from(m.primeiro_estudo.weekday().num_days_from_monday()));
        semanas.entry(segunda).or_default().push(m);
    }
    for lista in semanas.values_mut() {
        lista.sort_by(|a, b| a.primeiro_estudo.cmp(&b.primeiro_estudo).then(a.materia.cmp(&b.materia)));
    }
    semanas.into_iter().collect()
}

/// Campo de pesquisa com botão de limpar.
fn campo_pesquisa(ui: &mut egui::Ui, busca: &mut String) {
    ui.horizontal(|ui| {
        ui.label("Pesquisar:");
        ui.add(
            egui::TextEdit::singleline(busca)
                .hint_text("matéria ou assunto (ex.: funções, física 2)")
                .desired_width(320.0),
        );
        if !busca.is_empty() && ui.button("Limpar").clicked() {
            busca.clear();
        }
    });
}

/// Lista o cronograma agrupado por semana, com uma caixa de marcação por conteúdo.
/// `data_de` escolhe qual marcação é exibida (cronograma ou aprofundamento).
/// Com `busca` preenchida, mostra só os conteúdos que combinam, de todas as semanas.
/// Retorna as alterações feitas pelo usuário: (id, marcado).
fn lista_por_semana(
    ui: &mut egui::Ui,
    itens: &[ItemCronograma],
    chave: &str,
    data_de: fn(&ItemCronograma) -> Option<NaiveDate>,
    ocultar_feitos: bool,
    mostrar_status_cronograma: bool,
    busca: &str,
) -> Vec<(i64, bool)> {
    let mut mudancas = Vec::new();
    let pesquisando = !busca.trim().is_empty();
    let mut semanas: std::collections::BTreeMap<i64, Vec<&ItemCronograma>> = Default::default();
    for item in itens {
        if !pesquisando || combina(item, busca) {
            semanas.entry(item.semana).or_default().push(item);
        }
    }
    if pesquisando {
        let total: usize = semanas.values().map(Vec::len).sum();
        if total == 0 {
            ui.label("Nenhum conteúdo encontrado.");
            return mudancas;
        }
        ui.label(RichText::new(format!("{total} conteúdo(s) encontrado(s) em {} semana(s).", semanas.len())).weak());
    }
    // Abre automaticamente a primeira semana que ainda tem conteúdo pendente.
    let semana_atual = semanas
        .iter()
        .find(|(_, v)| v.iter().any(|i| data_de(i).is_none()))
        .map(|(s, _)| *s);

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        for (semana, lista) in &semanas {
            let feitos = lista.iter().filter(|i| data_de(i).is_some()).count();
            let completa = feitos == lista.len();
            let cor = if completa { VERDE } else { ui.visuals().strong_text_color() };
            let titulo = RichText::new(format!("Semana {semana}   ({feitos}/{})", lista.len()))
                .size(17.0)
                .strong()
                .color(cor);
            // Durante a pesquisa, todas as semanas com resultado ficam abertas.
            egui::CollapsingHeader::new(titulo)
                .id_salt((chave, *semana))
                .default_open(Some(*semana) == semana_atual)
                .open(pesquisando.then_some(true))
                .show(ui, |ui| {
                    if ocultar_feitos && completa && !pesquisando {
                        ui.label(RichText::new("Semana concluída.").color(VERDE));
                    }
                    for item in lista {
                        let feito = data_de(item);
                        if ocultar_feitos && feito.is_some() {
                            continue;
                        }
                        ui.horizontal(|ui| {
                            let mut marcado = feito.is_some();
                            if ui.checkbox(&mut marcado, "").changed() {
                                mudancas.push((item.id, marcado));
                            }
                            ui.label(RichText::new(&item.materia).strong());
                            ui.label(&item.assunto);
                            if let Some(d) = feito {
                                ui.label(RichText::new(format!("concluído em {}", fmt_data(d))).color(VERDE));
                            }
                            if mostrar_status_cronograma && item.concluido_em.is_none() {
                                ui.label(RichText::new("(ainda não concluído no cronograma)").weak());
                            }
                        });
                    }
                });
        }
    });
    mudancas
}

/// Formulário de edição de uma sessão.
struct Edicao {
    id: i64,
    materia: String,
    data: String,
    hora: String,
    minutos: u32,
    minutos_originais: u32,
    duracao_original: i64,
    dificuldade: Dificuldade,
    erro: Option<String>,
}

/// Formulário para escolher manualmente o dia de uma revisão.
struct AlteracaoData {
    id: i64,
    materia: String,
    data: String,
    /// Mês exibido no calendário.
    mes: NaiveDate,
    erro: Option<String>,
}

/// Janela de contadores de dias (com o formulário de novo/edição).
struct JanelaContadores {
    /// Contador sendo editado; `None` = novo.
    editando: Option<i64>,
    nome: String,
    data: NaiveDate,
    mes: NaiveDate,
    erro: Option<String>,
}

impl JanelaContadores {
    fn novo(hoje: NaiveDate) -> Self {
        Self { editando: None, nome: String::new(), data: hoje, mes: inicio_mes(hoje), erro: None }
    }
}

enum AcaoRevisao {
    Revisei(i64),
    Dominada(i64),
    AlterarData(i64),
}

pub struct EstudosApp {
    db: Db,
    aba: Aba,
    tema_escuro: bool,
    materia_input: String,
    /// Estudo em andamento (cronômetro).
    ativo: Option<EstudoAtivo>,
    /// Cache dos dados do banco, recarregado após cada alteração.
    sessoes: Vec<Sessao>,
    revisoes: Vec<Revisao>,
    cronograma: Vec<ItemCronograma>,
    contadores: Vec<Contador>,
    /// Matérias estudadas já aprofundadas (versão pública).
    aprofundamentos: Vec<Aprofundamento>,
    /// Janela de contadores aberta.
    janela_contadores: Option<JanelaContadores>,
    /// Aba de aprofundamento ativada pelo usuário.
    aprofundamento_ativo: bool,
    ocultar_concluidos: bool,
    ocultar_aprofundados: bool,
    busca_cronograma: String,
    busca_aprofundamento: String,
    /// Estado da opção "Iniciar junto com o Windows" (lido do registro ao abrir).
    iniciar_com_windows: bool,
    // Diálogos abertos
    janela_config: bool,
    /// Item do cronograma recém-concluído: pergunta se quer agendar revisão.
    perguntar_revisao: Option<i64>,
    revisao_pendente: Option<i64>,
    alterar_data: Option<AlteracaoData>,
    edicao: Option<Edicao>,
    excluir: Option<i64>,
    importar_pendente: Option<Backup>,
    confirmar_descarte: bool,
    filtro: String,
    /// Mensagem na barra de status: (texto, é erro?).
    status: Option<(String, bool)>,
}

impl EstudosApp {
    pub fn new(cc: &eframe::CreationContext<'_>, db: Db) -> Self {
        // Tema escuro por padrão; a escolha do usuário fica salva no banco.
        let tema_escuro = !matches!(db.get_estado("tema"), Ok(Some(ref t)) if t == "claro");
        aplicar_tema(&cc.egui_ctx, tema_escuro);
        let aprofundamento_ativo = matches!(db.get_estado("aprofundamento"), Ok(Some(ref v)) if v == "ativo");

        let mut app = Self {
            cronograma: Vec::new(),
            contadores: Vec::new(),
            aprofundamentos: Vec::new(),
            janela_contadores: None,
            aprofundamento_ativo,
            ocultar_concluidos: false,
            ocultar_aprofundados: false,
            busca_cronograma: String::new(),
            busca_aprofundamento: String::new(),
            perguntar_revisao: None,
            janela_config: false,
            iniciar_com_windows: crate::inicializacao::ativo(),
            ativo: None,
            db,
            aba: Aba::Estudo,
            tema_escuro,
            materia_input: String::new(),
            sessoes: Vec::new(),
            revisoes: Vec::new(),
            revisao_pendente: None,
            alterar_data: None,
            edicao: None,
            excluir: None,
            importar_pendente: None,
            confirmar_descarte: false,
            filtro: String::new(),
            status: None,
        };

        // Retoma o cronômetro se o app foi fechado durante um estudo.
        match app.db.carregar_ativo() {
            Ok(ativo) => app.ativo = ativo,
            Err(e) => app.erro(format!("Erro ao recuperar o cronômetro: {e}")),
        }
        if let Some(a) = &app.ativo {
            app.materia_input = a.materia.clone();
            app.status = Some((format!("Estudo de \"{}\" retomado.", a.materia), false));
        }
        app.recarregar();
        if let Some(aviso) = app.db.tirar_aviso() {
            app.erro(aviso);
        }
        if app.iniciar_com_windows {
            crate::inicializacao::corrigir_caminho();
        }
        app
    }

    /// Escolhe uma nova pasta para os dados (ex.: dentro do Proton Drive).
    fn trocar_pasta(&mut self, ctx: &egui::Context, nova: std::path::PathBuf) {
        if self.ativo.is_some() {
            self.erro("Finalize ou descarte o estudo em andamento antes de trocar a pasta dos dados.".into());
            return;
        }
        match self.db.trocar_pasta(nova) {
            Ok(copiou) => {
                // O banco pode ser outro (caso de quem acabou de formatar): relê tudo.
                self.tema_escuro = !matches!(self.db.get_estado("tema"), Ok(Some(ref t)) if t == "claro");
                aplicar_tema(ctx, self.tema_escuro);
                self.aprofundamento_ativo =
                    matches!(self.db.get_estado("aprofundamento"), Ok(Some(ref v)) if v == "ativo");
                self.ativo = self.db.carregar_ativo().unwrap_or(None);
                self.recarregar();
                let pasta = self.db.pasta().display().to_string();
                self.info(if copiou {
                    format!("Seus dados foram copiados para {pasta}.")
                } else {
                    format!("Dados abertos de {pasta}.")
                });
            }
            Err(e) => self.erro(format!("Erro ao trocar a pasta: {e}")),
        }
    }

    fn erro(&mut self, msg: String) {
        self.status = Some((msg, true));
    }

    fn info(&mut self, msg: String) {
        self.status = Some((msg, false));
    }

    fn recarregar(&mut self) {
        match self.db.listar_sessoes() {
            Ok(s) => self.sessoes = s,
            Err(e) => self.erro(format!("Erro ao ler sessões: {e}")),
        }
        match self.db.listar_revisoes(false) {
            Ok(r) => self.revisoes = r,
            Err(e) => self.erro(format!("Erro ao ler revisões: {e}")),
        }
        match self.db.listar_cronograma() {
            Ok(c) => self.cronograma = c,
            Err(e) => self.erro(format!("Erro ao ler o cronograma: {e}")),
        }
        match self.db.listar_contadores() {
            Ok(c) => self.contadores = c,
            Err(e) => self.erro(format!("Erro ao ler os contadores: {e}")),
        }
        match self.db.listar_aprofundamentos() {
            Ok(a) => self.aprofundamentos = a,
            Err(e) => self.erro(format!("Erro ao ler os aprofundamentos: {e}")),
        }
    }

    fn algum_dialogo_aberto(&self) -> bool {
        self.ativo.as_ref().is_some_and(|a| a.fim.is_some())
            || self.revisao_pendente.is_some()
            || self.perguntar_revisao.is_some()
            || self.janela_contadores.is_some()
            || self.janela_config
            || self.alterar_data.is_some()
            || self.edicao.is_some()
            || self.excluir.is_some()
            || self.importar_pendente.is_some()
            || self.confirmar_descarte
    }

    // ---------- ações do cronômetro ----------

    fn iniciar(&mut self) {
        let materia = self.materia_input.trim().to_string();
        if materia.is_empty() {
            return;
        }
        let ativo = EstudoAtivo { materia, inicio: agora(), fim: None };
        match self.db.salvar_ativo(&ativo) {
            Ok(()) => {
                self.ativo = Some(ativo);
                self.status = None;
            }
            Err(e) => self.erro(format!("Erro ao iniciar: {e}")),
        }
    }

    fn finalizar(&mut self) {
        let Some(mut ativo) = self.ativo.clone() else { return };
        ativo.fim = Some(agora());
        // Grava o término já agora; a dificuldade vem em seguida no diálogo.
        if let Err(e) = self.db.salvar_ativo(&ativo) {
            self.erro(format!("Erro ao finalizar: {e}"));
        }
        self.ativo = Some(ativo);
    }

    fn continuar_estudando(&mut self) {
        let Some(mut ativo) = self.ativo.clone() else { return };
        ativo.fim = None;
        if let Err(e) = self.db.salvar_ativo(&ativo) {
            self.erro(format!("Erro ao retomar: {e}"));
        }
        self.ativo = Some(ativo);
    }

    fn salvar_estudo(&mut self, dificuldade: Dificuldade) {
        let Some(ativo) = self.ativo.clone() else { return };
        let fim = ativo.fim.unwrap_or_else(agora);
        match self.db.registrar_estudo(&ativo.materia, ativo.inicio, fim, dificuldade) {
            Ok(data) => {
                self.ativo = None;
                self.materia_input.clear();
                self.info(format!(
                    "Sessão de \"{}\" salva ({}). Revisão agendada para {} ({}).",
                    ativo.materia,
                    fmt_duracao((fim - ativo.inicio).num_seconds()),
                    fmt_data(data),
                    dia_semana(data)
                ));
                self.recarregar();
            }
            Err(e) => self.erro(format!("Erro ao salvar a sessão: {e}")),
        }
    }

    fn descartar_estudo(&mut self) {
        match self.db.limpar_ativo() {
            Ok(()) => {
                self.ativo = None;
                self.info("Estudo descartado.".into());
            }
            Err(e) => self.erro(format!("Erro ao descartar: {e}")),
        }
    }

    // ---------- backup ----------

    fn exportar(&mut self) {
        let nome = format!("backup-estudos-{}.json", Local::now().format("%Y-%m-%d"));
        let Some(caminho) = rfd::FileDialog::new()
            .set_title("Exportar backup")
            .add_filter("JSON", &["json"])
            .set_file_name(nome)
            .save_file()
        else {
            return;
        };
        let resultado = self
            .db
            .exportar()
            .map_err(|e| e.to_string())
            .and_then(|b| serde_json::to_string_pretty(&b).map_err(|e| e.to_string()))
            .and_then(|json| std::fs::write(&caminho, json).map_err(|e| e.to_string()));
        match resultado {
            Ok(()) => self.info(format!("Backup exportado para {}", caminho.display())),
            Err(e) => self.erro(format!("Erro ao exportar: {e}")),
        }
    }

    fn escolher_backup(&mut self) {
        let Some(caminho) = rfd::FileDialog::new()
            .set_title("Importar backup")
            .add_filter("JSON", &["json"])
            .pick_file()
        else {
            return;
        };
        let resultado = std::fs::read_to_string(&caminho)
            .map_err(|e| e.to_string())
            .and_then(|txt| serde_json::from_str::<Backup>(&txt).map_err(|e| format!("arquivo inválido: {e}")));
        match resultado {
            // Só importa depois da confirmação no diálogo.
            Ok(b) => self.importar_pendente = Some(b),
            Err(e) => self.erro(format!("Erro ao importar: {e}")),
        }
    }

    /// Carrega um cronograma de um arquivo .txt (`semana|matéria|assunto`).
    fn importar_cronograma(&mut self) {
        let Some(caminho) = rfd::FileDialog::new()
            .set_title("Importar cronograma")
            .add_filter("Texto", &["txt"])
            .pick_file()
        else {
            return;
        };
        let itens = match std::fs::read_to_string(&caminho) {
            Ok(texto) => crate::cronograma::interpretar(&texto),
            Err(e) => {
                self.erro(format!("Erro ao ler o arquivo: {e}"));
                return;
            }
        };
        if itens.is_empty() {
            self.erro("Nenhum conteúdo válido encontrado. Use o formato semana|matéria|assunto.".into());
            return;
        }
        match self.db.substituir_cronograma(&itens) {
            Ok(()) => {
                self.info(format!("Cronograma importado: {} conteúdos.", itens.len()));
                self.recarregar();
            }
            Err(e) => self.erro(format!("Erro ao importar o cronograma: {e}")),
        }
    }

    // ---------- painéis ----------

    fn painel_topo(&mut self, ctx: &egui::Context, hoje: NaiveDate) {
        egui::TopBottomPanel::top("topo").show(ctx, |ui| {
            ui.add_enabled_ui(!self.algum_dialogo_aberto(), |ui| {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.heading(RichText::new("Controle de Estudos").strong());
                    ui.separator();

                    // Resumo de revisões, sempre visível.
                    let atrasadas = self.revisoes.iter().filter(|r| r.data_revisao < hoje).count();
                    let para_hoje = self.revisoes.iter().filter(|r| r.data_revisao == hoje).count();
                    ui.label(RichText::new(format!("Para hoje: {para_hoje}")).size(16.0).strong().color(AZUL));
                    let cor_atraso = if atrasadas > 0 { VERMELHO } else { ui.visuals().text_color() };
                    ui.label(RichText::new(format!("Atrasadas: {atrasadas}")).size(16.0).strong().color(cor_atraso));

                    // Contador mais próximo que ainda não passou.
                    if let Some(c) = self.contadores.iter().filter(|c| c.data >= hoje).min_by_key(|c| c.data) {
                        ui.separator();
                        let texto = format!("{}: {}", c.nome, texto_contagem(c.data, hoje));
                        let resp = ui.label(RichText::new(texto).size(16.0).strong().color(AMARELO));
                        resp.on_hover_text(format!("{} ({})", fmt_data(c.data), dia_semana(c.data)));
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let texto_tema = if self.tema_escuro { "Tema claro" } else { "Tema escuro" };
                        if ui.button(texto_tema).clicked() {
                            self.tema_escuro = !self.tema_escuro;
                            aplicar_tema(ui.ctx(), self.tema_escuro);
                            let valor = if self.tema_escuro { "escuro" } else { "claro" };
                            if let Err(e) = self.db.set_estado("tema", valor) {
                                self.erro(format!("Erro ao salvar o tema: {e}"));
                            }
                        }
                        if ui.button("Configurações").clicked() {
                            self.janela_config = true;
                        }
                        if ui.button("Contador de dias").clicked() {
                            self.janela_contadores = Some(JanelaContadores::novo(hoje));
                        }
                        if ui.button("Importar backup").clicked() {
                            self.escolher_backup();
                        }
                        if ui.button("Exportar backup").clicked() {
                            self.exportar();
                        }
                    });
                });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let revs = self.revisoes.iter().filter(|r| r.data_revisao <= hoje).count();
                    ui.selectable_value(&mut self.aba, Aba::Estudo, RichText::new("Estudo").size(16.0));
                    let rotulo = if revs > 0 { format!("Revisões ({revs})") } else { "Revisões".to_string() };
                    ui.selectable_value(&mut self.aba, Aba::Revisoes, RichText::new(rotulo).size(16.0));
                    ui.selectable_value(&mut self.aba, Aba::Historico, RichText::new("Histórico").size(16.0));
                    // A versão pública não tem a aba Cronograma.
                    if cfg!(feature = "cronograma") {
                        ui.selectable_value(&mut self.aba, Aba::Cronograma, RichText::new("Cronograma").size(16.0));
                    }
                    ui.selectable_value(&mut self.aba, Aba::Aprofundamento, RichText::new("Aprofundamento").size(16.0));
                });
                ui.add_space(4.0);
            });
        });

        // Barra de status (mensagens de sucesso/erro).
        if self.status.is_some() {
            egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some((msg, erro)) = &self.status {
                        let cor = if *erro { VERMELHO } else { ui.visuals().text_color() };
                        ui.label(RichText::new(msg).color(cor));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Fechar").clicked() {
                            self.status = None;
                        }
                    });
                });
            });
        }
    }

    /// Aba 1: registro de estudo com cronômetro.
    fn aba_estudo(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.heading("Matéria do dia");
        ui.add_space(8.0);

        match self.ativo.clone() {
            None => {
                ui.label("Matéria / assunto:");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut self.materia_input)
                        .hint_text("Ex.: Matemática – Funções")
                        .desired_width(420.0)
                        .font(egui::TextStyle::Heading),
                );
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(10.0);
                let pode = !self.materia_input.trim().is_empty();
                let botao = egui::Button::new(RichText::new("Iniciar").size(18.0).strong().color(Color32::WHITE))
                    .fill(AZUL)
                    .min_size(egui::vec2(160.0, 44.0));
                if (ui.add_enabled(pode, botao).clicked() || (enter && pode)) && !self.algum_dialogo_aberto() {
                    self.iniciar();
                }
            }
            Some(ativo) => {
                ui.label(RichText::new(&ativo.materia).size(22.0).strong());
                ui.label(format!(
                    "Início: {} às {}",
                    fmt_data(ativo.inicio.date()),
                    ativo.inicio.format("%H:%M:%S")
                ));
                let fim = ativo.fim.unwrap_or_else(agora);
                ui.add_space(10.0);
                ui.label(
                    RichText::new(fmt_cronometro((fim - ativo.inicio).num_seconds()))
                        .size(64.0)
                        .monospace()
                        .strong(),
                );
                ui.add_space(10.0);
                if ativo.fim.is_none() {
                    ui.horizontal(|ui| {
                        let botao =
                            egui::Button::new(RichText::new("Finalizar").size(18.0).strong().color(Color32::WHITE))
                                .fill(VERMELHO)
                                .min_size(egui::vec2(160.0, 44.0));
                        if ui.add(botao).clicked() {
                            self.finalizar();
                        }
                        ui.add_space(12.0);
                        if ui.button("Descartar").clicked() {
                            self.confirmar_descarte = true;
                        }
                    });
                } else {
                    ui.label("Escolha a dificuldade para salvar a sessão.");
                }
            }
        }
    }

    /// Aba 2: revisões agrupadas em Atrasadas / Para hoje / Próximas.
    fn aba_revisoes(&mut self, ui: &mut egui::Ui, hoje: NaiveDate) {
        let mut atrasadas = Vec::new();
        let mut de_hoje = Vec::new();
        let mut proximas = Vec::new();
        for r in &self.revisoes {
            match r.data_revisao.cmp(&hoje) {
                std::cmp::Ordering::Less => atrasadas.push(r.clone()),
                std::cmp::Ordering::Equal => de_hoje.push(r.clone()),
                std::cmp::Ordering::Greater => proximas.push(r.clone()),
            }
        }
        // A lista já vem ordenada por data do banco; garante de novo.
        for lista in [&mut atrasadas, &mut de_hoje, &mut proximas] {
            lista.sort_by(|a, b| a.data_revisao.cmp(&b.data_revisao).then(a.materia.cmp(&b.materia)));
        }

        let mut acao = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(8.0);
            if self.revisoes.is_empty() {
                ui.label("Nenhuma revisão pendente. Registre um estudo na aba \"Estudo\".");
            }
            for (titulo, cor, lista) in [
                ("Atrasadas", VERMELHO, &atrasadas),
                ("Para hoje", AZUL, &de_hoje),
                ("Próximas", ui.visuals().text_color(), &proximas),
            ] {
                if lista.is_empty() {
                    continue;
                }
                ui.add_space(6.0);
                ui.label(RichText::new(format!("{titulo} ({})", lista.len())).size(20.0).strong().color(cor));
                ui.add_space(4.0);
                for r in lista {
                    if let Some(a) = item_revisao(ui, r, cor, hoje) {
                        acao = Some(a);
                    }
                }
            }
        });

        match acao {
            Some(AcaoRevisao::Revisei(id)) => self.revisao_pendente = Some(id),
            Some(AcaoRevisao::AlterarData(id)) => {
                if let Some(r) = self.revisoes.iter().find(|r| r.id == id) {
                    self.alterar_data = Some(AlteracaoData {
                        id,
                        materia: r.materia.clone(),
                        data: fmt_data(r.data_revisao),
                        mes: inicio_mes(r.data_revisao),
                        erro: None,
                    });
                }
            }
            Some(AcaoRevisao::Dominada(id)) => match self.db.marcar_dominada(id) {
                Ok(()) => {
                    self.info("Matéria marcada como dominada e arquivada.".into());
                    self.recarregar();
                }
                Err(e) => self.erro(format!("Erro ao arquivar: {e}")),
            },
            None => {}
        }
    }

    /// Aba 3: histórico de sessões com totais e filtro.
    fn aba_historico(&mut self, ui: &mut egui::Ui, hoje: NaiveDate) {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label("Filtrar por matéria:");
            ui.add(egui::TextEdit::singleline(&mut self.filtro).hint_text("digite parte do nome").desired_width(260.0));
            if !self.filtro.is_empty() && ui.button("Limpar").clicked() {
                self.filtro.clear();
            }
        });

        let filtro = self.filtro.trim().to_lowercase();
        let filtradas: Vec<&Sessao> = self
            .sessoes
            .iter()
            .filter(|s| filtro.is_empty() || s.materia.to_lowercase().contains(&filtro))
            .collect();

        // Totais do dia, da semana (seg–dom) e do mês.
        let semana = hoje.iso_week();
        let (mut dia, mut sem, mut mes) = (0i64, 0i64, 0i64);
        for s in &filtradas {
            let d = s.inicio.date();
            if d == hoje {
                dia += s.duracao_seg;
            }
            if d.iso_week() == semana {
                sem += s.duracao_seg;
            }
            if d.year() == hoje.year() && d.month() == hoje.month() {
                mes += s.duracao_seg;
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (rotulo, total) in [("Hoje", dia), ("Semana", sem), ("Mês", mes)] {
                egui::Frame::group(ui.style()).inner_margin(8.0).show(ui, |ui| {
                    ui.vertical(|ui| {
                        ui.label(rotulo);
                        ui.label(RichText::new(fmt_duracao(total)).size(20.0).strong());
                    });
                });
            }
        });
        ui.add_space(8.0);

        if filtradas.is_empty() {
            ui.label("Nenhuma sessão encontrada.");
            return;
        }

        let mut editar = None;
        let mut excluir = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new("tabela_historico")
                .striped(true)
                .num_columns(6)
                .spacing([18.0, 6.0])
                .show(ui, |ui| {
                    for cab in ["Data", "Horário", "Matéria", "Duração", "Dificuldade", ""] {
                        ui.label(RichText::new(cab).strong());
                    }
                    ui.end_row();
                    for s in &filtradas {
                        ui.label(fmt_data(s.inicio.date()));
                        ui.label(format!("{} – {}", s.inicio.format("%H:%M"), s.fim.format("%H:%M")));
                        ui.label(&s.materia);
                        ui.label(fmt_duracao(s.duracao_seg));
                        ui.label(RichText::new(s.dificuldade.nome()).strong().color(cor_dificuldade(s.dificuldade)));
                        ui.horizontal(|ui| {
                            if ui.small_button("Editar").clicked() {
                                editar = Some((*s).clone());
                            }
                            if ui.small_button("Excluir").clicked() {
                                excluir = Some(s.id);
                            }
                        });
                        ui.end_row();
                    }
                });
        });

        if let Some(s) = editar {
            let minutos = ((s.duracao_seg + 30) / 60).max(1) as u32;
            self.edicao = Some(Edicao {
                id: s.id,
                materia: s.materia,
                data: s.inicio.format("%d/%m/%Y").to_string(),
                hora: s.inicio.format("%H:%M").to_string(),
                minutos,
                minutos_originais: minutos,
                duracao_original: s.duracao_seg,
                dificuldade: s.dificuldade,
                erro: None,
            });
        }
        if excluir.is_some() {
            self.excluir = excluir;
        }
    }

    /// Aba 4: cronograma da plataforma, com marcação de conteúdos concluídos.
    fn aba_cronograma(&mut self, ui: &mut egui::Ui, hoje: NaiveDate) {
        if self.cronograma.is_empty() {
            ui.add_space(8.0);
            ui.heading("Cronograma");
            ui.add_space(6.0);
            ui.label("Nenhum cronograma carregado.");
            ui.label("Importe um arquivo .txt com uma linha por conteúdo, no formato:");
            ui.label(RichText::new("semana|matéria|assunto").monospace().strong());
            ui.label(RichText::new("Ex.: 1|Matemática 1|Módulo 01 – Conjuntos").monospace());
            ui.label("Linhas que começam com # e itens com \"Revisão\" são ignorados.");
            ui.add_space(10.0);
            if ui.button("Importar cronograma (.txt)").clicked() {
                self.importar_cronograma();
            }
            return;
        }
        let total = self.cronograma.len();
        let feitos = self.cronograma.iter().filter(|c| c.concluido_em.is_some()).count();
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.heading("Cronograma");
            ui.label(RichText::new(format!("{feitos} de {total} conteúdos concluídos")).strong());
            ui.checkbox(&mut self.ocultar_concluidos, "Ocultar concluídos");
        });
        ui.add(egui::ProgressBar::new(fracao(feitos, total)).show_percentage());
        ui.add_space(6.0);
        campo_pesquisa(ui, &mut self.busca_cronograma);
        ui.add_space(4.0);

        let mudancas = lista_por_semana(
            ui,
            &self.cronograma,
            "cronograma",
            |i| i.concluido_em,
            self.ocultar_concluidos,
            false,
            &self.busca_cronograma,
        );
        for (id, marcado) in mudancas {
            match self.db.marcar_cronograma(id, marcado.then_some(hoje)) {
                Ok(()) => {
                    // Ao concluir, pergunta se quer agendar uma revisão.
                    if marcado {
                        self.perguntar_revisao = Some(id);
                    }
                }
                Err(e) => self.erro(format!("Erro ao atualizar o cronograma: {e}")),
            }
            self.recarregar();
        }
    }

    /// Aba 5: aprofundamento, que segue as semanas do cronograma depois de ativado.
    /// Aprofundamento da versão pública: usa as matérias que a pessoa já estudou
    /// (sessões da aba Estudo), agrupadas pela semana do primeiro estudo.
    fn aprofundamento_por_estudos(&mut self, ui: &mut egui::Ui, hoje: NaiveDate) {
        let semanas = materias_por_semana(&self.sessoes);
        let feitos: std::collections::HashMap<String, NaiveDate> =
            self.aprofundamentos.iter().map(|a| (a.chave.clone(), a.feito_em)).collect();
        let total: usize = semanas.iter().map(|(_, l)| l.len()).sum();
        let qtd_feitos = semanas.iter().flat_map(|(_, l)| l).filter(|m| feitos.contains_key(m.chave.as_str())).count();

        ui.horizontal(|ui| {
            ui.heading("Aprofundamento");
            ui.label(RichText::new(format!("{qtd_feitos} de {total} matérias aprofundadas")).strong());
            ui.checkbox(&mut self.ocultar_aprofundados, "Ocultar aprofundadas");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Desativar").on_hover_text("Esconde a lista; suas marcações ficam salvas").clicked() {
                    match self.db.set_estado("aprofundamento", "inativo") {
                        Ok(()) => self.aprofundamento_ativo = false,
                        Err(e) => self.erro(format!("Erro ao desativar: {e}")),
                    }
                }
            });
        });
        ui.add(egui::ProgressBar::new(fracao(qtd_feitos, total)).show_percentage());
        ui.add_space(6.0);
        if total == 0 {
            ui.label("Nenhuma matéria estudada ainda.");
            ui.label("Registre um estudo na aba \"Estudo\": a matéria aparece aqui na semana em que você estudou.");
            return;
        }
        campo_pesquisa(ui, &mut self.busca_aprofundamento);
        ui.add_space(4.0);

        let busca = normalizar(self.busca_aprofundamento.trim());
        let pesquisando = !busca.is_empty();
        let ocultar = self.ocultar_aprofundados;
        let primeira_semana = semanas[0].0;
        // Abre automaticamente a primeira semana com matéria pendente.
        let semana_atual = semanas
            .iter()
            .find(|(_, l)| l.iter().any(|m| !feitos.contains_key(m.chave.as_str())))
            .map(|(s, _)| *s);
        let mut mudancas: Vec<(String, String, bool)> = Vec::new();

        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let mut encontrados = 0;
            for (segunda, lista) in &semanas {
                let visiveis: Vec<&MateriaEstudada> = lista
                    .iter()
                    .filter(|m| !pesquisando || busca.split_whitespace().all(|p| m.chave.contains(p)))
                    .collect();
                if visiveis.is_empty() {
                    continue;
                }
                encontrados += visiveis.len();
                let n = (*segunda - primeira_semana).num_days() / 7 + 1;
                let feitos_sem = lista.iter().filter(|m| feitos.contains_key(m.chave.as_str())).count();
                let completa = feitos_sem == lista.len();
                let cor = if completa { VERDE } else { ui.visuals().strong_text_color() };
                let domingo = *segunda + Duration::days(6);
                let titulo = RichText::new(format!(
                    "Semana {n}  ({} a {})   ({feitos_sem}/{})",
                    segunda.format("%d/%m"),
                    domingo.format("%d/%m/%Y"),
                    lista.len()
                ))
                .size(17.0)
                .strong()
                .color(cor);
                egui::CollapsingHeader::new(titulo)
                    .id_salt(("aprof_estudos", *segunda))
                    .default_open(Some(*segunda) == semana_atual)
                    .open(pesquisando.then_some(true))
                    .show(ui, |ui| {
                        if ocultar && completa && !pesquisando {
                            ui.label(RichText::new("Semana concluída.").color(VERDE));
                        }
                        for m in visiveis {
                            let feito = feitos.get(m.chave.as_str()).copied();
                            if ocultar && feito.is_some() {
                                continue;
                            }
                            ui.horizontal(|ui| {
                                let mut marcado = feito.is_some();
                                if ui.checkbox(&mut marcado, "").changed() {
                                    mudancas.push((m.chave.clone(), m.materia.clone(), marcado));
                                }
                                ui.label(RichText::new(&m.materia).strong());
                                ui.label(RichText::new(format!("estudada em {}", fmt_data(m.primeiro_estudo))).weak());
                                if let Some(d) = feito {
                                    ui.label(RichText::new(format!("aprofundada em {}", fmt_data(d))).color(VERDE));
                                }
                            });
                        }
                    });
            }
            if pesquisando && encontrados == 0 {
                ui.label("Nenhuma matéria encontrada.");
            }
        });

        for (chave, materia, marcado) in mudancas {
            if let Err(e) = self.db.marcar_aprofundamento_materia(&chave, &materia, marcado.then_some(hoje)) {
                self.erro(format!("Erro ao atualizar o aprofundamento: {e}"));
            }
            self.recarregar();
        }
    }

    fn aba_aprofundamento(&mut self, ui: &mut egui::Ui, hoje: NaiveDate) {
        ui.add_space(8.0);
        if !self.aprofundamento_ativo {
            ui.heading("Aprofundamento");
            ui.add_space(6.0);
            if cfg!(feature = "cronograma") {
                ui.label("O aprofundamento acompanha o seu cronograma semana a semana.");
                ui.label("Depois de ativado, os conteúdos aparecem aqui agrupados pelas semanas do cronograma,");
            } else {
                ui.label("O aprofundamento acompanha o que você já estudou, semana a semana.");
                ui.label("Depois de ativado, as matérias registradas na aba \"Estudo\" aparecem aqui");
                ui.label("agrupadas pela semana em que você as estudou,");
            }
            ui.label("para você marcar o que já aprofundou.");
            ui.add_space(10.0);
            let botao = egui::Button::new(RichText::new("Ativar aprofundamento").size(18.0).strong().color(Color32::WHITE))
                .fill(AZUL)
                .min_size(egui::vec2(220.0, 44.0));
            if ui.add(botao).clicked() {
                match self.db.set_estado("aprofundamento", "ativo") {
                    Ok(()) => self.aprofundamento_ativo = true,
                    Err(e) => self.erro(format!("Erro ao ativar: {e}")),
                }
            }
            return;
        }
        if !cfg!(feature = "cronograma") {
            self.aprofundamento_por_estudos(ui, hoje);
            return;
        }

        let total = self.cronograma.len();
        let feitos = self.cronograma.iter().filter(|c| c.aprofundado_em.is_some()).count();
        ui.horizontal(|ui| {
            ui.heading("Aprofundamento");
            ui.label(RichText::new(format!("{feitos} de {total} conteúdos aprofundados")).strong());
            ui.checkbox(&mut self.ocultar_aprofundados, "Ocultar aprofundados");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Desativar").on_hover_text("Esconde a lista; suas marcações ficam salvas").clicked() {
                    match self.db.set_estado("aprofundamento", "inativo") {
                        Ok(()) => self.aprofundamento_ativo = false,
                        Err(e) => self.erro(format!("Erro ao desativar: {e}")),
                    }
                }
            });
        });
        ui.add(egui::ProgressBar::new(fracao(feitos, total)).show_percentage());
        ui.add_space(6.0);
        campo_pesquisa(ui, &mut self.busca_aprofundamento);
        ui.add_space(4.0);

        let mudancas = lista_por_semana(
            ui,
            &self.cronograma,
            "aprofundamento",
            |i| i.aprofundado_em,
            self.ocultar_aprofundados,
            true,
            &self.busca_aprofundamento,
        );
        for (id, marcado) in mudancas {
            if let Err(e) = self.db.marcar_aprofundamento(id, marcado.then_some(hoje)) {
                self.erro(format!("Erro ao atualizar o aprofundamento: {e}"));
            }
            self.recarregar();
        }
    }

    // ---------- diálogos ----------

    fn dialogos(&mut self, ctx: &egui::Context) {
        // Configurações: pasta dos dados e backups.
        if self.janela_config {
            let mut nova_pasta = None;
            let mut mudar_inicializacao = None;
            let mut backup_agora = false;
            let mut fechar = false;
            let pasta = self.db.pasta().to_path_buf();
            let padrao = crate::db::pasta_padrao().ok();
            dialogo("Configurações").show(ctx, |ui| {
                ui.set_max_width(560.0);
                ui.label(RichText::new("Pasta dos dados").strong().size(16.0));
                ui.label(RichText::new(pasta.display().to_string()).monospace());
                if padrao.as_ref() == Some(&pasta) {
                    ui.label(RichText::new("(pasta padrão do Windows — some se o PC for formatado)").weak());
                }
                ui.horizontal(|ui| {
                    if ui.button("Escolher pasta…").clicked() {
                        nova_pasta = rfd::FileDialog::new().set_title("Pasta dos dados").pick_folder();
                    }
                    if let Some(p) = &padrao {
                        if *p != pasta && ui.button("Voltar à pasta padrão").clicked() {
                            nova_pasta = Some(p.clone());
                        }
                    }
                    if ui.button("Abrir no Explorer").clicked() {
                        let _ = std::process::Command::new("explorer").arg(&pasta).spawn();
                    }
                });
                ui.label(
                    "Ao escolher uma pasta sem dados, o app copia os dados atuais para lá. \
                     Se a pasta já tiver um estudos.db (ex.: depois de formatar), o app abre esses dados.",
                );

                ui.separator();
                ui.label(RichText::new("Inicialização").strong().size(16.0));
                let mut iniciar = self.iniciar_com_windows;
                if ui.checkbox(&mut iniciar, "Iniciar junto com o Windows").changed() {
                    mudar_inicializacao = Some(iniciar);
                }

                ui.separator();
                ui.label(RichText::new("Backup automático").strong().size(16.0));
                ui.label(format!(
                    "Ao fechar o app, um backup é salvo em {} (ficam os {} mais recentes).",
                    self.db.pasta_backups().display(),
                    crate::db::BACKUPS_MANTIDOS
                ));
                ui.horizontal(|ui| {
                    backup_agora = ui.button("Fazer backup agora").clicked();
                    if ui.button("Abrir pasta de backups").clicked() {
                        let _ = std::fs::create_dir_all(self.db.pasta_backups());
                        let _ = std::process::Command::new("explorer").arg(self.db.pasta_backups()).spawn();
                    }
                });

                ui.separator();
                ui.label(RichText::new("Usando o Proton Drive").strong().size(16.0).color(AMARELO));
                ui.label("• Escolha como pasta dos dados uma pasta dentro do Proton Drive.");
                ui.label(
                    "• No Explorer, clique com o botão direito nessa pasta e marque \"Disponível offline\", \
                     para o banco ficar sempre no PC.",
                );
                ui.label(
                    "• Não abra o app em dois computadores ao mesmo tempo usando a mesma pasta: \
                     um pode sobrescrever o que o outro gravou.",
                );
                ui.label(
                    "• Depois de formatar: instale o Proton Drive, espere sincronizar e escolha a mesma pasta aqui.",
                );
                ui.add_space(8.0);
                fechar = ui.button("Fechar").clicked();
            });
            if let Some(p) = nova_pasta {
                self.trocar_pasta(ctx, p);
            }
            if let Some(ligar) = mudar_inicializacao {
                match crate::inicializacao::definir(ligar) {
                    Ok(()) => {
                        self.iniciar_com_windows = ligar;
                        self.info(if ligar {
                            "O app vai abrir junto com o Windows.".into()
                        } else {
                            "O app não vai mais abrir junto com o Windows.".into()
                        });
                    }
                    Err(e) => self.erro(format!("Erro ao configurar a inicialização: {e}")),
                }
            }
            if backup_agora {
                match self.db.backup_automatico() {
                    Ok(arq) => self.info(format!("Backup salvo em {}", arq.display())),
                    Err(e) => self.erro(format!("Erro no backup: {e}")),
                }
            }
            if fechar {
                self.janela_config = false;
            }
        }

        // Contadores de dias: lista + formulário com calendário.
        if let Some(janela) = self.janela_contadores.as_mut() {
            let hoje = Local::now().date_naive();
            let mut salvar = None;
            let mut excluir = None;
            let mut editar = None;
            let mut fechar = false;
            dialogo("Contador de dias").show(ctx, |ui| {
                if self.contadores.is_empty() {
                    ui.label("Nenhum contador ainda. Crie um abaixo (ex.: \"Prova EFOMM\").");
                }
                egui::Grid::new("lista_contadores").striped(true).spacing([14.0, 6.0]).show(ui, |ui| {
                    for c in &self.contadores {
                        ui.label(RichText::new(&c.nome).strong());
                        ui.label(format!("{} ({})", fmt_data(c.data), dia_semana(c.data)));
                        let cor = if c.data >= hoje { AMARELO } else { ui.visuals().weak_text_color() };
                        ui.label(RichText::new(texto_contagem(c.data, hoje)).strong().color(cor));
                        if ui.small_button("Editar").clicked() {
                            editar = Some(c.clone());
                        }
                        if ui.small_button("Excluir").clicked() {
                            excluir = Some(c.id);
                        }
                        ui.end_row();
                    }
                });
                ui.separator();
                let titulo = if janela.editando.is_some() { "Editar contador" } else { "Novo contador" };
                ui.label(RichText::new(titulo).strong());
                ui.horizontal(|ui| {
                    ui.label("Nome:");
                    ui.add(egui::TextEdit::singleline(&mut janela.nome).hint_text("Ex.: Prova EFOMM").desired_width(220.0));
                });
                ui.label(format!(
                    "Data: {} ({}) — {}",
                    fmt_data(janela.data),
                    dia_semana(janela.data),
                    texto_contagem(janela.data, hoje)
                ));
                calendario(ui, "cal_contador", &mut janela.data, &mut janela.mes);
                if let Some(erro) = &janela.erro {
                    ui.label(RichText::new(erro).color(VERMELHO));
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(if janela.editando.is_some() { "Salvar" } else { "Adicionar" }).clicked() {
                        let nome = janela.nome.trim().to_string();
                        if nome.is_empty() {
                            janela.erro = Some("Dê um nome ao contador.".into());
                        } else {
                            salvar = Some((janela.editando, nome, janela.data));
                        }
                    }
                    if janela.editando.is_some() && ui.button("Cancelar edição").clicked() {
                        *janela = JanelaContadores::novo(hoje);
                    }
                    if ui.button("Fechar").clicked() {
                        fechar = true;
                    }
                });
            });
            if let Some(c) = editar {
                if let Some(j) = self.janela_contadores.as_mut() {
                    *j = JanelaContadores {
                        editando: Some(c.id),
                        nome: c.nome,
                        data: c.data,
                        mes: inicio_mes(c.data),
                        erro: None,
                    };
                }
            }
            if let Some(id) = excluir {
                if let Err(e) = self.db.excluir_contador(id) {
                    self.erro(format!("Erro ao excluir o contador: {e}"));
                }
                self.recarregar();
            }
            if let Some((id, nome, data)) = salvar {
                match self.db.salvar_contador(id, &nome, data) {
                    Ok(()) => {
                        self.info(format!("Contador \"{nome}\": {}.", texto_contagem(data, hoje)));
                        self.janela_contadores = Some(JanelaContadores::novo(hoje));
                        self.recarregar();
                    }
                    Err(e) => self.erro(format!("Erro ao salvar o contador: {e}")),
                }
            }
            if fechar {
                self.janela_contadores = None;
            }
        }

        // Conteúdo do cronograma concluído: pergunta se quer revisar.
        if let Some(id) = self.perguntar_revisao {
            let titulo = self.cronograma.iter().find(|c| c.id == id).map(|c| c.titulo()).unwrap_or_default();
            dialogo("Quer revisar este conteúdo?").show(ctx, |ui| {
                ui.label(RichText::new(&titulo).strong().size(16.0));
                ui.add_space(4.0);
                ui.label("Conteúdo concluído! Para agendar a revisão, escolha a dificuldade:");
                ui.add_space(8.0);
                if let Some(d) = botoes_dificuldade(ui) {
                    let hoje = Local::now().date_naive();
                    match self.db.criar_revisao_avulsa(&titulo, hoje, d) {
                        Ok(data) => {
                            self.info(format!("Revisão de \"{titulo}\" agendada para {} ({}).", fmt_data(data), dia_semana(data)));
                            self.recarregar();
                        }
                        Err(e) => self.erro(format!("Erro ao agendar a revisão: {e}")),
                    }
                    self.perguntar_revisao = None;
                }
                ui.add_space(6.0);
                if ui.button("Não revisar").clicked() {
                    self.perguntar_revisao = None;
                }
            });
        }

        // Dificuldade do estudo recém-finalizado.
        if let Some(ativo) = self.ativo.clone() {
            if let Some(fim) = ativo.fim {
                dialogo("Como foi o estudo?").show(ctx, |ui| {
                    ui.label(RichText::new(&ativo.materia).strong().size(16.0));
                    ui.label(format!("Tempo estudado: {}", fmt_duracao((fim - ativo.inicio).num_seconds())));
                    ui.add_space(8.0);
                    if let Some(d) = botoes_dificuldade(ui) {
                        self.salvar_estudo(d);
                    }
                    ui.add_space(6.0);
                    if ui.button("Voltar a estudar").clicked() {
                        self.continuar_estudando();
                    }
                });
            }
        }

        // Dificuldade de uma revisão feita.
        if let Some(id) = self.revisao_pendente {
            let materia = self.revisoes.iter().find(|r| r.id == id).map(|r| r.materia.clone()).unwrap_or_default();
            dialogo("Como foi a revisão?").show(ctx, |ui| {
                ui.label(RichText::new(&materia).strong().size(16.0));
                ui.add_space(8.0);
                if let Some(d) = botoes_dificuldade(ui) {
                    let hoje = Local::now().date_naive();
                    match self.db.registrar_revisao(id, hoje, d) {
                        Ok(data) => {
                            self.info(format!("Próxima revisão de \"{materia}\": {} ({}).", fmt_data(data), dia_semana(data)));
                            self.recarregar();
                        }
                        Err(e) => self.erro(format!("Erro ao registrar a revisão: {e}")),
                    }
                    self.revisao_pendente = None;
                }
                ui.add_space(6.0);
                if ui.button("Cancelar").clicked() {
                    self.revisao_pendente = None;
                }
            });
        }

        // Escolha manual do dia da revisão.
        if let Some(alt) = self.alterar_data.as_mut() {
            let hoje = Local::now().date_naive();
            let mut salvar = None;
            let mut cancelar = false;
            dialogo("Editar revisão").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Título:");
                    ui.add(egui::TextEdit::singleline(&mut alt.materia).desired_width(360.0));
                });
                ui.add_space(6.0);
                let atual = NaiveDate::parse_from_str(alt.data.trim(), "%d/%m/%Y").ok();
                ui.horizontal(|ui| {
                    ui.label("Revisar em (dd/mm/aaaa):");
                    ui.add(egui::TextEdit::singleline(&mut alt.data).desired_width(110.0));
                    if let Some(d) = atual {
                        ui.label(RichText::new(dia_semana(d)).strong());
                    }
                });
                // Atalhos para ajustar a data sem digitar.
                ui.horizontal(|ui| {
                    let base = atual.unwrap_or(hoje);
                    let mut nova = None;
                    if ui.button("-1 dia").clicked() {
                        nova = Some(base - Duration::days(1));
                    }
                    if ui.button("+1 dia").clicked() {
                        nova = Some(base + Duration::days(1));
                    }
                    if ui.button("+1 semana").clicked() {
                        nova = Some(base + Duration::days(7));
                    }
                    if ui.button("Hoje").clicked() {
                        nova = Some(hoje);
                    }
                    if ui.button("Amanhã").clicked() {
                        nova = Some(hoje + Duration::days(1));
                    }
                    if let Some(d) = nova {
                        alt.data = fmt_data(d);
                        alt.mes = inicio_mes(d);
                        alt.erro = None;
                    }
                });
                // Calendário para escolher o dia com o mouse.
                ui.add_space(4.0);
                let mut escolhida = NaiveDate::parse_from_str(alt.data.trim(), "%d/%m/%Y").unwrap_or(hoje);
                if calendario(ui, "cal_revisao", &mut escolhida, &mut alt.mes) {
                    alt.data = fmt_data(escolhida);
                    alt.erro = None;
                }
                if let Some(erro) = &alt.erro {
                    ui.label(RichText::new(erro).color(VERMELHO));
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Salvar").clicked() {
                        let titulo = alt.materia.trim().to_string();
                        match NaiveDate::parse_from_str(alt.data.trim(), "%d/%m/%Y") {
                            _ if titulo.is_empty() => alt.erro = Some("Informe o título.".into()),
                            Ok(d) => salvar = Some((alt.id, titulo, d)),
                            Err(_) => alt.erro = Some("Data inválida. Use dd/mm/aaaa.".into()),
                        }
                    }
                    cancelar = ui.button("Cancelar").clicked();
                });
            });
            if cancelar {
                self.alterar_data = None;
            } else if let Some((id, materia, data)) = salvar {
                self.alterar_data = None;
                match self.db.atualizar_revisao(id, &materia, data) {
                    Ok(()) => {
                        self.info(format!("Revisão \"{materia}\" marcada para {} ({}).", fmt_data(data), dia_semana(data)));
                        self.recarregar();
                    }
                    Err(e) => self.erro(format!("Erro ao salvar a revisão: {e}")),
                }
            }
        }

        // Confirmação de exclusão.
        if let Some(id) = self.excluir {
            let descricao = self
                .sessoes
                .iter()
                .find(|s| s.id == id)
                .map(|s| format!("\"{}\" de {}", s.materia, fmt_data(s.inicio.date())))
                .unwrap_or_default();
            dialogo("Excluir sessão").show(ctx, |ui| {
                ui.label(format!("Excluir a sessão {descricao}?"));
                ui.label("A revisão vinculada a ela também será removida. Esta ação não pode ser desfeita.");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let botao = egui::Button::new(RichText::new("Excluir").strong().color(Color32::WHITE)).fill(VERMELHO);
                    if ui.add(botao).clicked() {
                        match self.db.excluir_sessao(id) {
                            Ok(()) => {
                                self.info("Sessão excluída.".into());
                                self.recarregar();
                            }
                            Err(e) => self.erro(format!("Erro ao excluir: {e}")),
                        }
                        self.excluir = None;
                    }
                    if ui.button("Cancelar").clicked() {
                        self.excluir = None;
                    }
                });
            });
        }

        // Edição de sessão.
        if self.edicao.is_some() {
            let mut salvar = false;
            let mut cancelar = false;
            if let Some(ed) = self.edicao.as_mut() {
                dialogo("Editar sessão").show(ctx, |ui| {
                    egui::Grid::new("form_edicao").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                        ui.label("Matéria:");
                        ui.add(egui::TextEdit::singleline(&mut ed.materia).desired_width(260.0));
                        ui.end_row();
                        ui.label("Data (dd/mm/aaaa):");
                        ui.add(egui::TextEdit::singleline(&mut ed.data).desired_width(120.0));
                        ui.end_row();
                        ui.label("Início (hh:mm):");
                        ui.add(egui::TextEdit::singleline(&mut ed.hora).desired_width(80.0));
                        ui.end_row();
                        ui.label("Duração (min):");
                        ui.add(egui::DragValue::new(&mut ed.minutos).range(1..=1440));
                        ui.end_row();
                        ui.label("Dificuldade:");
                        ui.horizontal(|ui| {
                            for d in Dificuldade::TODAS {
                                let texto = RichText::new(d.nome()).color(cor_dificuldade(d)).strong();
                                ui.selectable_value(&mut ed.dificuldade, d, texto);
                            }
                        });
                        ui.end_row();
                    });
                    if let Some(erro) = &ed.erro {
                        ui.label(RichText::new(erro).color(VERMELHO));
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        salvar = ui.button("Salvar").clicked();
                        cancelar = ui.button("Cancelar").clicked();
                    });
                });
            }
            if cancelar {
                self.edicao = None;
            } else if salvar {
                self.salvar_edicao();
            }
        }

        // Confirmação de importação.
        if let Some(b) = &self.importar_pendente {
            let resumo = format!("{} sessões e {} revisões", b.sessoes.len(), b.revisoes.len());
            let mut confirmar = false;
            let mut cancelar = false;
            dialogo("Importar backup").show(ctx, |ui| {
                ui.label(format!("O backup contém {resumo}."));
                ui.label(RichText::new("Todos os dados atuais serão substituídos.").color(VERMELHO).strong());
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    confirmar = ui.button("Importar").clicked();
                    cancelar = ui.button("Cancelar").clicked();
                });
            });
            if confirmar {
                if let Some(b) = self.importar_pendente.take() {
                    match self.db.importar(&b) {
                        Ok(()) => {
                            self.info(format!("Backup importado: {resumo}."));
                            self.recarregar();
                        }
                        Err(e) => self.erro(format!("Erro ao importar (nada foi alterado): {e}")),
                    }
                }
            } else if cancelar {
                self.importar_pendente = None;
            }
        }

        // Confirmação de descarte do cronômetro.
        if self.confirmar_descarte {
            dialogo("Descartar estudo").show(ctx, |ui| {
                ui.label("Descartar o estudo em andamento? O tempo não será salvo.");
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let botao = egui::Button::new(RichText::new("Descartar").strong().color(Color32::WHITE)).fill(VERMELHO);
                    if ui.add(botao).clicked() {
                        self.descartar_estudo();
                        self.confirmar_descarte = false;
                    }
                    if ui.button("Cancelar").clicked() {
                        self.confirmar_descarte = false;
                    }
                });
            });
        }
    }

    /// Valida o formulário de edição e grava no banco.
    fn salvar_edicao(&mut self) {
        let Some(ed) = self.edicao.as_mut() else { return };
        let materia = ed.materia.trim().to_string();
        let data = NaiveDate::parse_from_str(ed.data.trim(), "%d/%m/%Y");
        let hora = NaiveTime::parse_from_str(ed.hora.trim(), "%H:%M");
        let (Ok(data), Ok(hora)) = (data, hora) else {
            ed.erro = Some("Data ou hora inválida. Use dd/mm/aaaa e hh:mm.".into());
            return;
        };
        if materia.is_empty() {
            ed.erro = Some("Informe a matéria.".into());
            return;
        }
        // Mantém os segundos originais se a duração não foi alterada.
        let duracao_seg =
            if ed.minutos == ed.minutos_originais { ed.duracao_original } else { i64::from(ed.minutos) * 60 };
        let inicio = data.and_time(hora);
        let sessao = Sessao {
            id: ed.id,
            materia,
            inicio,
            fim: inicio + Duration::seconds(duracao_seg),
            duracao_seg,
            dificuldade: ed.dificuldade,
        };
        match self.db.atualizar_sessao(&sessao) {
            Ok(()) => {
                self.edicao = None;
                self.info("Sessão atualizada.".into());
                self.recarregar();
            }
            Err(e) => {
                if let Some(ed) = self.edicao.as_mut() {
                    ed.erro = Some(format!("Erro ao salvar: {e}"));
                }
            }
        }
    }
}

/// Desenha um item da lista de revisões e retorna a ação clicada.
fn item_revisao(ui: &mut egui::Ui, r: &Revisao, cor: Color32, hoje: NaiveDate) -> Option<AcaoRevisao> {
    let mut acao = None;
    egui::Frame::group(ui.style())
        .stroke(egui::Stroke::new(1.5_f32, cor))
        .rounding(6.0)
        .inner_margin(10.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(&r.materia).size(17.0).strong());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(r.dificuldade.nome()).strong().color(cor_dificuldade(r.dificuldade)));
                        ui.label("·");
                        ui.label(format!("Estudado em {}", fmt_data(r.data_estudo)));
                        // Revisões vindas do cronograma não têm tempo cronometrado.
                        if r.tempo_seg > 0 {
                            ui.label("·");
                            ui.label(format!("Tempo: {}", fmt_duracao(r.tempo_seg)));
                        }
                    });
                    let mut linha = format!("Revisão: {} ({})", fmt_data(r.data_revisao), dia_semana(r.data_revisao));
                    let atraso = (hoje - r.data_revisao).num_days();
                    if atraso > 0 {
                        linha.push_str(&format!(" — {atraso} dia(s) de atraso"));
                    }
                    if r.revisoes_feitas > 0 {
                        linha.push_str(&format!(" · {} revisão(ões) feita(s)", r.revisoes_feitas));
                    }
                    ui.label(RichText::new(linha).color(cor));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Dominada").on_hover_text("Arquiva a matéria e encerra as revisões").clicked() {
                        acao = Some(AcaoRevisao::Dominada(r.id));
                    }
                    if ui.button("Editar").on_hover_text("Alterar o título ou o dia desta revisão").clicked() {
                        acao = Some(AcaoRevisao::AlterarData(r.id));
                    }
                    let revisei = egui::Button::new(RichText::new("Revisei").strong().color(Color32::WHITE)).fill(VERDE);
                    if ui.add(revisei).clicked() {
                        acao = Some(AcaoRevisao::Revisei(r.id));
                    }
                });
            });
        });
    ui.add_space(4.0);
    acao
}

impl eframe::App for EstudosApp {
    /// Ao fechar o app, grava o backup automático na pasta dos dados.
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        let _ = self.db.backup_automatico();
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let hoje = Local::now().date_naive();
        self.painel_topo(ctx, hoje);
        self.dialogos(ctx);

        let bloqueado = self.algum_dialogo_aberto();
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_enabled_ui(!bloqueado, |ui| match self.aba {
                Aba::Estudo => self.aba_estudo(ui),
                Aba::Revisoes => self.aba_revisoes(ui, hoje),
                Aba::Historico => self.aba_historico(ui, hoje),
                Aba::Cronograma => self.aba_cronograma(ui, hoje),
                Aba::Aprofundamento => self.aba_aprofundamento(ui, hoje),
            });
        });

        // Cronômetro rodando: redesenha a cada segundo.
        // Caso contrário, redesenha de vez em quando para virar o dia corretamente.
        let rodando = self.ativo.as_ref().is_some_and(|a| a.fim.is_none());
        ctx.request_repaint_after(StdDuration::from_secs(if rodando { 1 } else { 30 }));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn item(materia: &str, assunto: &str) -> ItemCronograma {
        ItemCronograma {
            id: 1,
            semana: 1,
            materia: materia.into(),
            assunto: assunto.into(),
            concluido_em: None,
            aprofundado_em: None,
        }
    }

    fn sessao(materia: &str, dia: u32) -> Sessao {
        let inicio = NaiveDate::from_ymd_opt(2026, 12, dia).unwrap().and_hms_opt(10, 0, 0).unwrap();
        Sessao { id: 0, materia: materia.into(), inicio, fim: inicio, duracao_seg: 60, dificuldade: Dificuldade::Medio }
    }

    #[test]
    fn materias_agrupadas_pela_semana_do_primeiro_estudo() {
        // 01/12/2026 é terça (semana de 30/11); 08/12 é terça da semana seguinte.
        let sessoes = vec![
            sessao("Física 1", 8),
            sessao("Matemática – Funções", 1),
            sessao("matematica – funcoes", 9), // mesma matéria, outra grafia
            sessao("Física 1", 2),
        ];
        let semanas = materias_por_semana(&sessoes);
        assert_eq!(semanas.len(), 1);
        assert_eq!(semanas[0].0, NaiveDate::from_ymd_opt(2026, 11, 30).unwrap());
        let nomes: Vec<&str> = semanas[0].1.iter().map(|m| m.materia.as_str()).collect();
        assert_eq!(nomes, ["Matemática – Funções", "Física 1"]);
        assert_eq!(semanas[0].1[1].primeiro_estudo, NaiveDate::from_ymd_opt(2026, 12, 2).unwrap());
    }

    #[test]
    fn pesquisa_ignora_acentos_e_maiusculas() {
        let i = item("Matemática 1", "Módulo 04 – Função Afim");
        assert!(combina(&i, "funcao"));
        assert!(combina(&i, "MATEMATICA afim"));
        assert!(combina(&i, "  "));
        assert!(!combina(&i, "física"));
    }
}
