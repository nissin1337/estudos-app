//! Embute o cronograma local (src/cronograma.txt), se existir.
//! O arquivo não vai para o repositório; sem ele, o app começa com o cronograma
//! vazio e permite importar um .txt pela aba "Cronograma".

use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/cronograma.txt");
    let destino = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("cronograma.txt");
    let conteudo = fs::read_to_string("src/cronograma.txt").unwrap_or_default();
    fs::write(destino, conteudo).expect("gravar cronograma embutido");
}
