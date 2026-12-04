//! Persistência em SQLite (rusqlite com a feature `bundled`).

use std::path::PathBuf;

use chrono::{Local, NaiveDate, NaiveDateTime};
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::models::{Backup, Contador, Dificuldade, EstudoAtivo, ItemCronograma, Revisao, Sessao};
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
    CREATE TABLE IF NOT EXISTS contadores (
        id   INTEGER PRIMARY KEY AUTOINCREMENT,
        nome TEXT NOT NULL,
        data TEXT NOT NULL
    );
";

const COLS_CRONOGRAMA: &str = "id, semana, materia, assunto, concluido_em, aprofundado_em";

const COLS_SESSAO: &str = "id, materia, inicio, fim, duracao_seg, dificuldade";
const COLS_REVISAO: &str =
    "id, sessao_id, materia, dificuldade, data_estudo, tempo_seg, data_revisao, revisoes_feitas, dominada";
const LIMPAR_ATIVO: &str = "DELETE FROM estado WHERE chave IN ('ativo_materia', 'ativo_inicio', 'ativo_fim')";

pub struct Db {
    conn: Connection,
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

impl Db {
    /// Abre o banco em `%APPDATA%\EstudosApp\estudos.db`, criando pasta e tabelas se preciso.
    pub fn abrir() -> Result<Db, String> {
        let base = directories::BaseDirs::new().ok_or("Pasta de dados do usuário não encontrada")?;
        let pasta: PathBuf = base.data_dir().join("EstudosApp");
        std::fs::create_dir_all(&pasta).map_err(|e| format!("Erro ao criar {}: {e}", pasta.display()))?;
        let conn = Connection::open(pasta.join("estudos.db")).map_err(|e| e.to_string())?;
        conn.execute_batch(ESQUEMA).map_err(|e| e.to_string())?;
        let mut db = Db { conn };
        db.semear_cronograma().map_err(|e| e.to_string())?;
        Ok(db)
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
