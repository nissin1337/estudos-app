//! 1. Embute o cronograma local (src/cronograma.txt), se existir.
//!    O arquivo não vai para o repositório; sem ele, o app começa com o cronograma
//!    vazio e permite importar um .txt pela aba "Cronograma".
//!    Na versão pública (sem a feature "cronograma") nada é embutido.
//! 2. Prepara o Tauri (ícone, configuração e a interface da pasta ui/).

use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/cronograma.txt");
    let destino = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("cronograma.txt");
    let com_cronograma = env::var_os("CARGO_FEATURE_CRONOGRAMA").is_some();
    let conteudo = if com_cronograma { fs::read_to_string("src/cronograma.txt").unwrap_or_default() } else { String::new() };
    fs::write(destino, conteudo).expect("gravar cronograma embutido");

    tauri_build::build();
}
