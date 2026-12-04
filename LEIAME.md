# Controle de Estudos

Aplicativo desktop com revisão espaçada: Rust + SQLite por trás e interface em HTML/CSS/JS (pasta `ui/`) numa janela [Tauri 2](https://tauri.app). Precisa do Microsoft Edge WebView2, que já vem no Windows 10/11 atualizado.

## Baixar pronto
Na página de [Releases](https://github.com/nissin1337/estudos-app/releases), baixe
`ControleDeEstudos.exe`. É um arquivo único, não precisa instalar.

Abas: Estudo (cronômetro), Revisões, Histórico, Aprofundamento e Quadros. O Aprofundamento
lista, por semana, as matérias que você já estudou no app e deixa marcar o que já foi
aprofundado.

**Quadros** é um quadro branco infinito, um para cada matéria/assunto, com busca na lista:
- arraste o PDF da matéria para a lista (cria um quadro com ele) ou para dentro de um quadro
  e escreva por cima; as páginas são convertidas pelo leitor de PDF do próprio Windows;
- caneta com pressão (mesa digitalizadora), marca-texto, borracha (parte do traço ou traço
  inteiro; a ponta de borracha da caneta também apaga) e caneta laser;
- desenhe uma forma à mão e **segure a caneta parada no fim**: ela vira círculo, elipse,
  quadrado, retângulo, losango, triângulo, trapézio, paralelogramo, pentágono, hexágono,
  estrela, linha ou seta perfeitos;
- biblioteca de formas planas e sólidos (cubo, cilindro, cone, pirâmide, esfera, prisma),
  texto, notas adesivas, conectores, cenas (vistas salvas), fundo pontilhado/quadriculado/pautado
  e exportação em PNG;
- atalhos: V selecionar, P caneta, H marca-texto, E borracha, L laser, S formas, T texto,
  N nota, C conector, M ou Espaço mover a tela, I inserir PDF/imagem, Ctrl+Z/Y, Delete
  (aperte `?` dentro do quadro para ver todos). Em Configurações dá para escolher a pasta dos dados (ex.: uma pasta
sincronizada na nuvem), ligar "Iniciar junto com o Windows" e ver os backups automáticos.

## Requisitos para compilar
- Rust (toolchain `stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools com o workload "Desenvolvimento para desktop com C++"

## Compilar
Versão pública (a mesma da release):
```powershell
cargo build --release --no-default-features
```

Versão com a aba Cronograma (precisa do arquivo local `src/cronograma.txt`, que não
está no repositório, no formato `semana|matéria|assunto` por linha):
```powershell
cargo build --release
```

O executável fica em `target\release\EstudosApp.exe`. É um arquivo único: copie para onde quiser.

## Testes
```powershell
cargo test
cargo test --no-default-features
```

## Dados
- Versão pública: `%APPDATA%\ControleDeEstudos\estudos.db`
- Versão com cronograma: `%APPDATA%\EstudosApp\estudos.db`

Os arquivos dos quadros (páginas dos PDFs e imagens) ficam na subpasta `Quadros` da pasta dos
dados e vão junto quando você troca a pasta nas Configurações.

As duas versões usam pastas e entradas de inicialização diferentes, então podem
conviver no mesmo computador.

> Se o projeto estiver numa pasta com caminho muito longo, o Windows pode falhar
> ao gravar em `target\` (limite de 260 caracteres). Mova o projeto para um caminho
> curto (ex.: `D:\estudos-app`) ou defina `CARGO_TARGET_DIR` com um caminho curto.
