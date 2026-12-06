// Não abre a janela de console junto com o aplicativo no Windows.
#![windows_subsystem = "windows"]

mod comandos;
mod cronograma;
mod db;
mod inicializacao;
mod logica;
mod models;
mod notificacoes;
mod quadros;
mod revisao;

use tauri::{Manager, RunEvent};

fn main() {
    // Abre (ou cria) o banco na pasta de dados configurada.
    let db = match db::Db::abrir() {
        Ok(db) => db,
        Err(e) => {
            // Sem console, então o erro é mostrado numa caixa de diálogo nativa.
            let _ = rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Controle de Estudos")
                .set_description(format!("Não foi possível abrir o banco de dados:\n{e}"))
                .show();
            return;
        }
    };
    if inicializacao::ativo() {
        // Se o .exe mudou de lugar, atualiza o caminho registrado.
        inicializacao::corrigir_caminho();
    }

    let app = tauri::Builder::default()
        .manage(comandos::Estado::new(db))
        // A janela nasce escondida e aparece quando a interface termina de carregar
        // (evita o "piscar" branco).
        // Arquivos dos quadros: http://quadro.localhost/<id>/<arquivo>
        .register_uri_scheme_protocol("quadro", quadros::protocolo)
        .on_page_load(|webview, payload| {
            if matches!(payload.event(), tauri::webview::PageLoadEvent::Finished) {
                let _ = webview.window().show();
            }
        })
        .invoke_handler(tauri::generate_handler![
            comandos::carregar,
            comandos::definir_preferencia,
            comandos::iniciar_estudo,
            comandos::pausar_estudo,
            comandos::salvar_estudo,
            comandos::descartar_estudo,
            comandos::registrar_revisao,
            comandos::marcar_dominada,
            comandos::editar_revisao,
            comandos::editar_sessao,
            comandos::excluir_sessao,
            comandos::marcar_cronograma,
            comandos::agendar_revisao,
            comandos::marcar_aprofundamento,
            comandos::marcar_aprofundamento_materia,
            comandos::importar_cronograma,
            comandos::salvar_contador,
            comandos::excluir_contador,
            comandos::exportar_backup,
            comandos::escolher_backup,
            comandos::confirmar_importacao,
            comandos::backup_agora,
            comandos::trocar_pasta,
            comandos::abrir_pasta,
            comandos::definir_inicializacao,
            quadros::listar_quadros,
            quadros::criar_quadro,
            quadros::abrir_quadro,
            quadros::salvar_quadro,
            quadros::renomear_quadro,
            quadros::duplicar_quadro,
            quadros::excluir_quadro,
            quadros::importar_arquivos,
            quadros::escolher_arquivos,
            quadros::salvar_imagem,
            quadros::achar_pdf,
            quadros::ler_pdf,
            quadros::guardar_pdf,
            quadros::ler_pdf_quadro,
            quadros::exportar_png,
        ])
        .build(tauri::generate_context!());

    let app = match app {
        Ok(app) => app,
        Err(e) => {
            let _ = rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Controle de Estudos")
                .set_description(format!(
                    "Não foi possível abrir a janela:\n{e}\n\nO app precisa do Microsoft Edge WebView2 (já vem no Windows 10/11 atualizado)."
                ))
                .show();
            return;
        }
    };

    app.run(|app, evento| {
        // Ao fechar o app, grava o backup automático na pasta dos dados.
        if let RunEvent::Exit = evento {
            let estado = app.state::<comandos::Estado>();
            let db = estado.db.lock().unwrap_or_else(|e| e.into_inner());
            let _ = db.backup_automatico();
        }
    });
}
