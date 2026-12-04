//! Estruturas de dados do aplicativo.

use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};

/// Grau de dificuldade informado ao terminar um estudo ou uma revisão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dificuldade {
    Facil,
    Medio,
    Dificil,
}

impl Dificuldade {
    pub const TODAS: [Dificuldade; 3] = [Dificuldade::Facil, Dificuldade::Medio, Dificuldade::Dificil];

    /// Código gravado no banco.
    pub fn codigo(self) -> &'static str {
        match self {
            Dificuldade::Facil => "facil",
            Dificuldade::Medio => "medio",
            Dificuldade::Dificil => "dificil",
        }
    }

    pub fn from_codigo(codigo: &str) -> Option<Self> {
        match codigo {
            "facil" => Some(Dificuldade::Facil),
            "medio" => Some(Dificuldade::Medio),
            "dificil" => Some(Dificuldade::Dificil),
            _ => None,
        }
    }

    /// Nome exibido na interface.
    pub fn nome(self) -> &'static str {
        match self {
            Dificuldade::Facil => "Fácil",
            Dificuldade::Medio => "Médio",
            Dificuldade::Dificil => "Difícil",
        }
    }
}

/// Uma sessão de estudo concluída.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sessao {
    pub id: i64,
    pub materia: String,
    pub inicio: NaiveDateTime,
    pub fim: NaiveDateTime,
    pub duracao_seg: i64,
    pub dificuldade: Dificuldade,
}

/// Item do ciclo de revisões de uma sessão.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Revisao {
    pub id: i64,
    pub sessao_id: Option<i64>,
    pub materia: String,
    /// Dificuldade da última avaliação (estudo ou revisão).
    pub dificuldade: Dificuldade,
    pub data_estudo: NaiveDate,
    pub tempo_seg: i64,
    pub data_revisao: NaiveDate,
    pub revisoes_feitas: i64,
    /// `true` quando a matéria foi marcada como "Dominada" (arquivada).
    pub dominada: bool,
}

/// Estudo em andamento. Fica salvo no banco para o cronômetro
/// sobreviver ao fechamento do aplicativo.
#[derive(Debug, Clone)]
pub struct EstudoAtivo {
    pub materia: String,
    pub inicio: NaiveDateTime,
    /// Preenchido ao clicar em "Finalizar", enquanto a dificuldade não é escolhida.
    pub fim: Option<NaiveDateTime>,
}

/// Um conteúdo do cronograma da plataforma.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemCronograma {
    pub id: i64,
    pub semana: i64,
    pub materia: String,
    pub assunto: String,
    /// Dia em que foi marcado como concluído no cronograma.
    pub concluido_em: Option<NaiveDate>,
    /// Dia em que o aprofundamento deste conteúdo foi concluído.
    pub aprofundado_em: Option<NaiveDate>,
}

impl ItemCronograma {
    /// Nome usado nas revisões: "Matéria – Assunto".
    pub fn titulo(&self) -> String {
        format!("{} – {}", self.materia, self.assunto)
    }
}

/// Contagem regressiva até uma data escolhida (ex.: dia da prova).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contador {
    pub id: i64,
    pub nome: String,
    pub data: NaiveDate,
}

/// Conteúdo do arquivo de backup em JSON.
#[derive(Debug, Serialize, Deserialize)]
pub struct Backup {
    pub versao: u32,
    pub exportado_em: NaiveDateTime,
    pub sessoes: Vec<Sessao>,
    pub revisoes: Vec<Revisao>,
    /// Ausente em backups antigos (versão 1).
    #[serde(default)]
    pub cronograma: Vec<ItemCronograma>,
    #[serde(default)]
    pub contadores: Vec<Contador>,
    #[serde(default)]
    pub aprofundamentos: Vec<Aprofundamento>,
}

/// Matéria estudada marcada como aprofundada (versão pública).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Aprofundamento {
    /// Nome da matéria normalizado (minúsculas, sem acentos).
    pub chave: String,
    pub materia: String,
    pub feito_em: NaiveDate,
}
