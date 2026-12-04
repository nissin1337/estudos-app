//! "Iniciar junto com o Windows": entrada em
//! HKCU\Software\Microsoft\Windows\CurrentVersion\Run, feita com o reg.exe do
//! próprio Windows (sem dependência extra e sem pedir administrador).

use std::os::windows::process::CommandExt;
use std::process::Command;

const CHAVE_RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
/// Cada versão tem o seu nome, para as duas poderem iniciar com o Windows.
pub const NOME: &str = if cfg!(feature = "cronograma") { "EstudosApp" } else { "ControleDeEstudos" };
/// Não abre janela de console ao chamar o reg.exe.
const SEM_JANELA: u32 = 0x0800_0000;

pub(crate) fn reg(args: &[&str]) -> Result<String, String> {
    let saida = Command::new("reg")
        .args(args)
        .creation_flags(SEM_JANELA)
        .output()
        .map_err(|e| format!("não foi possível executar o reg.exe: {e}"))?;
    if saida.status.success() {
        Ok(String::from_utf8_lossy(&saida.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&saida.stderr).trim().to_string())
    }
}

/// Comando gravado no registro para abrir este executável.
fn comando_atual() -> Result<String, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Ok(format!("\"{}\"", exe.display()))
}

/// Valor registrado para `nome`, se houver.
fn valor(nome: &str) -> Option<String> {
    let saida = reg(&["query", CHAVE_RUN, "/v", nome]).ok()?;
    // Linha no formato: "    <nome>    REG_SZ    <valor>"
    saida.lines().find_map(|l| l.split_once("REG_SZ").map(|(_, v)| v.trim().to_string()))
}

fn definir_com_nome(nome: &str, ligar: bool) -> Result<(), String> {
    if ligar {
        let cmd = comando_atual()?;
        reg(&["add", CHAVE_RUN, "/v", nome, "/t", "REG_SZ", "/d", &cmd, "/f"]).map(|_| ())
    } else if valor(nome).is_some() {
        reg(&["delete", CHAVE_RUN, "/v", nome, "/f"]).map(|_| ())
    } else {
        Ok(())
    }
}

/// O app está configurado para iniciar com o Windows?
pub fn ativo() -> bool {
    valor(NOME).is_some()
}

/// Liga ou desliga a inicialização com o Windows.
pub fn definir(ligar: bool) -> Result<(), String> {
    definir_com_nome(NOME, ligar)
}

/// Se o .exe mudou de lugar, atualiza o caminho registrado.
pub fn corrigir_caminho() {
    if let (Some(atual), Ok(cmd)) = (valor(NOME), comando_atual()) {
        if !atual.eq_ignore_ascii_case(&cmd) {
            let _ = definir(true);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Usa um nome só de teste para não mexer na configuração real.
    #[test]
    fn liga_e_desliga_no_registro() {
        let nome = "EstudosAppTesteAutomatico";
        definir_com_nome(nome, true).unwrap();
        assert_eq!(valor(nome), Some(comando_atual().unwrap()));
        definir_com_nome(nome, false).unwrap();
        assert_eq!(valor(nome), None);
        // Desligar de novo não é erro.
        definir_com_nome(nome, false).unwrap();
    }
}
