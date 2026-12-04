//! Regras auxiliares usadas pelos comandos: formatação de textos e o
//! agrupamento das matérias estudadas (aprofundamento da versão pública).

use std::collections::{BTreeMap, HashMap};

use chrono::{Datelike, Duration, Local, NaiveDate, NaiveDateTime, Timelike};
use serde::Serialize;

use crate::models::Sessao;
use crate::revisao::dia_semana;

/// Hora local atual, sem frações de segundo.
pub fn agora() -> NaiveDateTime {
    let n = Local::now().naive_local();
    n.with_nanosecond(0).unwrap_or(n)
}

pub fn hoje() -> NaiveDate {
    Local::now().date_naive()
}

pub fn fmt_data(d: NaiveDate) -> String {
    d.format("%d/%m/%Y").to_string()
}

/// "04/12/2026 (sex)".
pub fn fmt_data_dia(d: NaiveDate) -> String {
    format!("{} ({})", fmt_data(d), dia_semana(d))
}

/// Duração legível: "1h 05min", "12min 30s", "45s".
pub fn fmt_duracao(seg: i64) -> String {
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

/// Texto da contagem regressiva: "faltam 12 dias", "é amanhã", "é hoje!", "passou há 3 dias".
pub fn texto_contagem(data: NaiveDate, hoje: NaiveDate) -> String {
    match (data - hoje).num_days() {
        0 => "é hoje!".into(),
        1 => "é amanhã".into(),
        n if n > 1 => format!("faltam {n} dias"),
        -1 => "foi ontem".into(),
        n => format!("passou há {} dias", -n),
    }
}

/// Texto em minúsculas e sem acentos, para comparar nomes de matérias.
pub fn normalizar(texto: &str) -> String {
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

/// Matéria que a pessoa já estudou (base do aprofundamento na versão pública).
#[derive(Debug, Serialize)]
pub struct MateriaEstudada {
    pub chave: String,
    pub materia: String,
    pub primeiro_estudo: NaiveDate,
}

/// Semana (segunda a domingo) com as matérias estudadas pela primeira vez nela.
#[derive(Debug, Serialize)]
pub struct SemanaEstudos {
    pub segunda: NaiveDate,
    pub materias: Vec<MateriaEstudada>,
}

/// Agrupa as matérias estudadas pela semana do primeiro estudo.
/// A mesma matéria escrita com outra caixa ou sem acento conta uma vez só.
pub fn materias_por_semana(sessoes: &[Sessao]) -> Vec<SemanaEstudos> {
    let mut primeira: HashMap<String, MateriaEstudada> = HashMap::new();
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
    let mut semanas: BTreeMap<NaiveDate, Vec<MateriaEstudada>> = BTreeMap::new();
    for m in primeira.into_values() {
        let segunda = m.primeiro_estudo - Duration::days(i64::from(m.primeiro_estudo.weekday().num_days_from_monday()));
        semanas.entry(segunda).or_default().push(m);
    }
    semanas
        .into_iter()
        .map(|(segunda, mut materias)| {
            materias.sort_by(|a, b| a.primeiro_estudo.cmp(&b.primeiro_estudo).then(a.materia.cmp(&b.materia)));
            SemanaEstudos { segunda, materias }
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::models::Dificuldade;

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
        assert_eq!(semanas[0].segunda, NaiveDate::from_ymd_opt(2026, 11, 30).unwrap());
        let nomes: Vec<&str> = semanas[0].materias.iter().map(|m| m.materia.as_str()).collect();
        assert_eq!(nomes, ["Matemática – Funções", "Física 1"]);
        assert_eq!(semanas[0].materias[1].primeiro_estudo, NaiveDate::from_ymd_opt(2026, 12, 2).unwrap());
    }

    #[test]
    fn normalizar_tira_acentos_e_maiusculas() {
        assert_eq!(normalizar("Matemática – FUNÇÃO"), "matematica – funcao");
    }

    #[test]
    fn textos_de_duracao_e_contagem() {
        assert_eq!(fmt_duracao(3900), "1h 05min");
        assert_eq!(fmt_duracao(750), "12min 30s");
        let d = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
        assert_eq!(texto_contagem(d + Duration::days(12), d), "faltam 12 dias");
        assert_eq!(texto_contagem(d - Duration::days(3), d), "passou há 3 dias");
    }
}
