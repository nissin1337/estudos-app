//! Regras de agendamento das revisões.

use chrono::{Datelike, Duration, NaiveDate, Weekday};

use crate::models::Dificuldade;

/// Calcula a data da próxima revisão a partir do dia em que o estudo
/// (ou a revisão) foi concluído.
///
/// * Difícil: 2 dias depois.
/// * Médio: 4 dias depois.
/// * Fácil: no próximo sábado. Se o estudo foi no sábado ou no domingo,
///   vai para o sábado da semana seguinte (semana de segunda a domingo).
pub fn calcular_revisao(data: NaiveDate, dificuldade: Dificuldade) -> NaiveDate {
    let dias = match dificuldade {
        Dificuldade::Dificil => 2,
        Dificuldade::Medio => 4,
        Dificuldade::Facil => match data.weekday() {
            Weekday::Sat => 7,
            Weekday::Sun => 6,
            // Segunda (0) até sexta (4): dias que faltam até o sábado (5).
            outro => 5 - i64::from(outro.num_days_from_monday()),
        },
    };
    data + Duration::days(dias)
}

/// Nome abreviado do dia da semana em português.
pub fn dia_semana(data: NaiveDate) -> &'static str {
    match data.weekday() {
        Weekday::Mon => "seg",
        Weekday::Tue => "ter",
        Weekday::Wed => "qua",
        Weekday::Thu => "qui",
        Weekday::Fri => "sex",
        Weekday::Sat => "sáb",
        Weekday::Sun => "dom",
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn d(dia: u32) -> NaiveDate {
        // Semana de referência: segunda 30/11/2026 até domingo 06/12/2026.
        if dia >= 30 {
            NaiveDate::from_ymd_opt(2026, 11, dia).unwrap()
        } else {
            NaiveDate::from_ymd_opt(2026, 12, dia).unwrap()
        }
    }

    /// Os sete dias da semana de referência, de segunda a domingo.
    fn semana() -> [NaiveDate; 7] {
        [d(30), d(1), d(2), d(3), d(4), d(5), d(6)]
    }

    #[test]
    fn semana_de_referencia_comeca_na_segunda() {
        assert_eq!(d(30).weekday(), Weekday::Mon);
        assert_eq!(d(6).weekday(), Weekday::Sun);
    }

    #[test]
    fn dificil_dois_dias_em_todos_os_dias() {
        for data in semana() {
            assert_eq!(calcular_revisao(data, Dificuldade::Dificil), data + Duration::days(2));
        }
        // Seg 30/11 -> qua 02/12; dom 06/12 -> ter 08/12
        assert_eq!(calcular_revisao(d(30), Dificuldade::Dificil), d(2));
        assert_eq!(calcular_revisao(d(6), Dificuldade::Dificil), d(8));
    }

    #[test]
    fn medio_quatro_dias_em_todos_os_dias() {
        for data in semana() {
            assert_eq!(calcular_revisao(data, Dificuldade::Medio), data + Duration::days(4));
        }
        // Sex 04/12 -> ter 08/12 (atravessa o fim de semana)
        assert_eq!(calcular_revisao(d(4), Dificuldade::Medio), d(8));
    }

    #[test]
    fn facil_segunda_a_sexta_vai_para_o_sabado_da_mesma_semana() {
        for data in [d(30), d(1), d(2), d(3), d(4)] {
            let r = calcular_revisao(data, Dificuldade::Facil);
            assert_eq!(r, d(5), "estudo em {data}");
            assert_eq!(r.weekday(), Weekday::Sat);
        }
    }

    #[test]
    fn facil_sabado_vai_para_o_sabado_seguinte() {
        assert_eq!(calcular_revisao(d(5), Dificuldade::Facil), d(12));
    }

    #[test]
    fn facil_domingo_vai_para_o_sabado_da_semana_seguinte() {
        assert_eq!(calcular_revisao(d(6), Dificuldade::Facil), d(12));
    }

    #[test]
    fn facil_sempre_cai_num_sabado_futuro() {
        for data in semana() {
            let r = calcular_revisao(data, Dificuldade::Facil);
            assert_eq!(r.weekday(), Weekday::Sat);
            assert!(r > data);
            assert!((r - data).num_days() <= 7);
        }
    }

    #[test]
    fn virada_de_ano() {
        let qua = NaiveDate::from_ymd_opt(2026, 12, 30).unwrap();
        assert_eq!(calcular_revisao(qua, Dificuldade::Facil), NaiveDate::from_ymd_opt(2027, 1, 2).unwrap());
        assert_eq!(calcular_revisao(qua, Dificuldade::Medio), NaiveDate::from_ymd_opt(2027, 1, 3).unwrap());
    }
}
