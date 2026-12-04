//! Aviso das revisões do dia: uma notificação do Windows, sem som, uma vez por dia.
//! Sai na primeira vez que o app carrega no dia (ele inicia junto com o Windows) ou
//! quando o dia vira com o app aberto.

use chrono::NaiveDate;

use crate::db::Db;
use crate::models::Revisao;

/// Chave em `estado`: "desligado" desliga os avisos.
pub const CHAVE_LIGADO: &str = "avisos_revisao";
/// Chave em `estado`: último dia em que o aviso foi mostrado.
const CHAVE_DIA: &str = "aviso_revisao_dia";

/// Título e texto do aviso, ou `None` se não há revisão para `hoje` (nem atrasada).
pub fn texto_aviso(revisoes: &[Revisao], hoje: NaiveDate) -> Option<(String, String)> {
    let pendentes: Vec<&Revisao> = revisoes.iter().filter(|r| !r.dominada && r.data_revisao <= hoje).collect();
    if pendentes.is_empty() {
        return None;
    }
    let n = pendentes.len();
    let atrasadas = pendentes.iter().filter(|r| r.data_revisao < hoje).count();
    let titulo = if n == 1 { "1 revisão para hoje".to_string() } else { format!("{n} revisões para hoje") };
    let nomes: Vec<&str> = pendentes.iter().take(3).map(|r| r.materia.as_str()).collect();
    let mut corpo = match (nomes.len(), n) {
        (1, 1) => nomes[0].to_string(),
        (2, 2) => format!("{} e {}", nomes[0], nomes[1]),
        (3, 3) => format!("{}, {} e {}", nomes[0], nomes[1], nomes[2]),
        _ => format!("{} e mais {}", nomes.join(", "), n - nomes.len()),
    };
    if atrasadas > 0 {
        corpo.push_str(&if atrasadas == 1 { " (1 atrasada)".to_string() } else { format!(" ({atrasadas} atrasadas)") });
    }
    Some((titulo, corpo))
}

/// Mostra o aviso se ainda não foi mostrado hoje e se há revisões pendentes.
pub fn avisar_se_preciso(db: &Db, revisoes: &[Revisao], hoje: NaiveDate) {
    if matches!(db.get_estado(CHAVE_LIGADO), Ok(Some(ref v)) if v == "desligado") {
        return;
    }
    let dia = hoje.format("%Y-%m-%d").to_string();
    if matches!(db.get_estado(CHAVE_DIA), Ok(Some(ref v)) if *v == dia) {
        return;
    }
    let Some((titulo, corpo)) = texto_aviso(revisoes, hoje) else { return };
    let _ = db.set_estado(CHAVE_DIA, &dia);
    mostrar(titulo, corpo);
}

#[cfg(windows)]
pub fn mostrar(titulo: String, corpo: String) {
    // Em outra thread: não atrasa o carregamento da interface.
    std::thread::spawn(move || {
        let _ = windows_toast::mostrar(&titulo, &corpo);
    });
}

#[cfg(not(windows))]
pub fn mostrar(_titulo: String, _corpo: String) {}

#[cfg(windows)]
mod windows_toast {
    use windows::core::HSTRING;
    use windows::Data::Xml::Dom::XmlDocument;
    use windows::UI::Notifications::{ToastNotification, ToastNotificationManager};
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

    /// Identidade do app nas notificações (cada versão tem a sua).
    const AUMID: &str = if cfg!(feature = "cronograma") { "br.controle.estudos.cronograma" } else { "br.controle.estudos" };
    const ICONE: &[u8] = include_bytes!("../icons/icon.ico");

    fn escapar(s: &str) -> String {
        s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
    }

    /// Registra nome e ícone do app para as notificações (HKCU, sem pedir administrador).
    fn registrar() {
        let chave = format!(r"HKCU\Software\Classes\AppUserModelId\{AUMID}");
        let _ = crate::inicializacao::reg(&["add", &chave, "/v", "DisplayName", "/t", "REG_SZ", "/d", "Controle de Estudos", "/f"]);
        if let Some(base) = directories::BaseDirs::new() {
            let pasta = base.data_local_dir().join(crate::inicializacao::NOME);
            let icone = pasta.join("notificacao.ico");
            if std::fs::create_dir_all(&pasta).is_ok() && std::fs::write(&icone, ICONE).is_ok() {
                let caminho = icone.display().to_string();
                let _ = crate::inicializacao::reg(&["add", &chave, "/v", "IconUri", "/t", "REG_SZ", "/d", &caminho, "/f"]);
            }
        }
    }

    pub fn mostrar(titulo: &str, corpo: &str) -> windows::core::Result<()> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        registrar();
        let xml = format!(
            r#"<toast><visual><binding template="ToastGeneric"><text>{}</text><text>{}</text></binding></visual><audio silent="true"/></toast>"#,
            escapar(titulo),
            escapar(corpo)
        );
        let doc = XmlDocument::new()?;
        doc.LoadXml(&HSTRING::from(xml))?;
        let aviso = ToastNotification::CreateToastNotification(&doc)?;
        aviso.SetTag(&HSTRING::from("revisoes"))?;
        aviso.SetGroup(&HSTRING::from("revisoes"))?;
        ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(AUMID))?.Show(&aviso)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::models::Dificuldade;

    fn rev(materia: &str, dia: NaiveDate) -> Revisao {
        Revisao {
            id: 0,
            sessao_id: None,
            materia: materia.into(),
            dificuldade: Dificuldade::Medio,
            data_estudo: dia,
            tempo_seg: 0,
            data_revisao: dia,
            revisoes_feitas: 0,
            dominada: false,
        }
    }

    #[test]
    fn texto_do_aviso() {
        let hoje = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
        let ontem = hoje.pred_opt().unwrap();
        let amanha = hoje.succ_opt().unwrap();
        assert_eq!(texto_aviso(&[rev("Física", amanha)], hoje), None);
        assert_eq!(texto_aviso(&[rev("Física", hoje)], hoje), Some(("1 revisão para hoje".into(), "Física".into())));
        let v = [rev("Física", hoje), rev("Química", ontem), rev("Inglês", hoje), rev("Cálculo", hoje), rev("Outra", amanha)];
        assert_eq!(
            texto_aviso(&v, hoje),
            Some(("4 revisões para hoje".into(), "Física, Química, Inglês e mais 1 (1 atrasada)".into()))
        );
    }
}
