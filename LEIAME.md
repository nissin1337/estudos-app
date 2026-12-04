# Controle de Estudos

Aplicativo desktop em Rust (eframe/egui + SQLite) com revisão espaçada.

## Requisitos
- Rust (toolchain `stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools com o workload "Desenvolvimento para desktop com C++"

## Compilar
```powershell
cargo build --release
```
O executável fica em `target\release\EstudosApp.exe`. É um arquivo único: copie para onde quiser.

## Testes das regras de revisão
```powershell
cargo test
```

## Dados
O banco fica em `%APPDATA%\EstudosApp\estudos.db`.

> Se o projeto estiver numa pasta com caminho muito longo, o Windows pode falhar
> ao gravar em `target\` (limite de 260 caracteres). Mova o projeto para um caminho
> curto (ex.: `D:\estudos-app`) ou defina `CARGO_TARGET_DIR` com um caminho curto.
