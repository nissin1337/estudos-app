//! Cronograma de estudos: leitura do formato `semana|matéria|assunto`.
//!
//! Se existir `src/cronograma.txt` na hora da compilação, ele é embutido no
//! executável (veja `build.rs`). Esse arquivo fica fora do repositório.

/// Cronograma embutido na compilação (vazio se não havia arquivo).
const CRONOGRAMA: &str = include_str!(concat!(env!("OUT_DIR"), "/cronograma.txt"));

/// Um conteúdo do cronograma.
pub struct ItemPadrao {
    pub semana: i64,
    pub materia: String,
    pub assunto: String,
}

/// Cronograma embutido no executável.
pub fn itens_padrao() -> Vec<ItemPadrao> {
    interpretar(CRONOGRAMA)
}

/// Lê um texto no formato `semana|matéria|assunto` (uma linha por conteúdo).
/// Linhas vazias, comentários (`#`) e itens de "Revisão" são ignorados.
pub fn interpretar(texto: &str) -> Vec<ItemPadrao> {
    texto
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter(|l| !l.contains("Revisão"))
        .filter_map(|l| {
            let mut partes = l.splitn(3, '|');
            let semana = partes.next()?.trim().parse().ok()?;
            let materia = partes.next()?.trim().to_string();
            let assunto = partes.next()?.trim().to_string();
            (!materia.is_empty() && !assunto.is_empty()).then_some(ItemPadrao { semana, materia, assunto })
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn interpreta_formato_e_ignora_revisoes() {
        let texto = "# comentário\n\
                     1|Matemática 1|Módulo 01 – Conjuntos\n\
                     \n\
                     2|Física 2|Módulo 03 – Calorimetria (Revisão)\n\
                     2|Inglês|Módulo 02 – Articles\n\
                     linha inválida\n\
                     x|Matéria|Assunto\n";
        let itens = interpretar(texto);
        assert_eq!(itens.len(), 2);
        assert_eq!(itens[0].semana, 1);
        assert_eq!(itens[0].materia, "Matemática 1");
        assert_eq!(itens[0].assunto, "Módulo 01 – Conjuntos");
        assert_eq!(itens[1].semana, 2);
        assert_eq!(itens[1].materia, "Inglês");
    }

    #[test]
    fn cronograma_embutido_nao_tem_revisoes() {
        assert!(itens_padrao().iter().all(|i| !i.assunto.contains("Revisão")));
    }
}
