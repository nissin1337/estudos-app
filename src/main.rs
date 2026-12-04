// Não abre a janela de console junto com o aplicativo no Windows.
#![windows_subsystem = "windows"]

mod app;
mod cronograma;
mod db;
mod inicializacao;
mod models;
mod revisao;

use eframe::egui;

fn main() -> eframe::Result {
    // Abre (ou cria) o banco em %APPDATA%\EstudosApp\estudos.db.
    let db = match db::Db::abrir() {
        Ok(db) => db,
        Err(e) => {
            // Sem console, então o erro é mostrado numa caixa de diálogo nativa.
            let _ = rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Controle de Estudos")
                .set_description(format!("Não foi possível abrir o banco de dados:\n{e}"))
                .show();
            return Ok(());
        }
    };

    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Controle de Estudos")
            .with_inner_size([1040.0, 720.0])
            .with_min_inner_size([820.0, 560.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Controle de Estudos",
        opcoes,
        Box::new(move |cc| Ok(Box::new(app::EstudosApp::new(cc, db)))),
    )
}
