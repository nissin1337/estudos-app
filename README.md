# Controle de Estudos

Aplicativo para Windows que organiza a rotina de estudos: você marca o tempo de cada
matéria, o app agenda as revisões espaçadas e guarda o histórico de tudo. Agora também
tem **Quadros**, um quadro branco para escrever por cima dos PDFs das matérias.

Feito em Rust + SQLite, com interface em HTML/CSS/JS numa janela [Tauri 2](https://tauri.app)
nas cores da EFOMM (azul-marinho e dourado). Precisa do Microsoft Edge WebView2, que já vem
no Windows 10/11 atualizado.

## Baixar
Na página de [Releases](https://github.com/nissin1337/estudos-app/releases), baixe o
`.zip` da versão mais nova e abra o `ControleDeEstudos.exe`. É um arquivo único, não
precisa instalar.

## O que o app faz
- **Estudo**: cronômetro por matéria e assunto.
- **Revisões**: o app agenda as revisões espaçadas do que você estudou e mostra o que vence
  hoje; é só marcar "revisei".
  No dia da revisão, ao ligar o PC, o app avisa com uma notificação do Windows (sem som,
  uma vez por dia; dá para desligar em Configurações).
- **Histórico**: tudo o que você já estudou e revisou, com o tempo de cada sessão.
- **Aprofundamento**: por semana, as matérias que você estudou, para marcar o que já foi
  aprofundado.
- **Quadros**: quadro branco em páginas A4 (veja abaixo).
- **Configurações**: pasta dos dados (pode ser uma pasta sincronizada na nuvem), "Iniciar
  junto com o Windows", backups automáticos, tema dos quadros (claro ou escuro), fundo preto
  dos PDFs, espessura da caneta (fixa ou pela pressão) e as teclas de atalho do quadro.

## Novidade da 1.2.0: Quadros
Um quadro branco para cada matéria ou assunto, com busca na lista de quadros
(pelo nome, pelo texto escrito e pelo nome dos PDFs).

- **Páginas A4 em pé**: o quadro começa no topo da primeira página e a tela não passa das
  páginas. Os botões da barra de cima **adicionam uma página** depois da que está na tela ou
  **apagam a página** atual (Ctrl+Z desfaz). Ao importar um PDF, as páginas que faltam são
  criadas sozinhas. Quadros antigos foram convertidos para páginas automaticamente.
- **Ocultar as barras**: o botão na barra de cima (ou a tecla Tab) esconde a barra de
  ferramentas e a de opções, deixando só a página.

- **PDF da matéria**: arraste o PDF para a lista (cria um quadro com ele) ou para dentro de
  um quadro e escreva por cima. As páginas são convertidas pelo leitor de PDF do próprio
  Windows. Por padrão o quadro é escuro e os PDFs entram com **fundo preto** (dá para
  mudar em Configurações, e o botão "Fundo preto" troca página por página).
- **Caneta** para mesa digitalizadora, com espessura fixa (ou variando com a pressão, se
  ligar em Configurações), em linha contínua, tracejada ou pontilhada;
  marca-texto; borracha (parte do traço ou traço inteiro; a ponta de borracha da caneta
  também apaga) e **caneta laser** para apontar sem deixar marca.
- **Formas perfeitas**: desenhe à mão e segure a caneta parada no fim; o traço vira círculo,
  elipse, quadrado, retângulo, losango, triângulo, trapézio, paralelogramo, pentágono,
  hexágono, estrela, linha ou seta.
- **Biblioteca de geometria**: formas planas, sólidos (cubo, cilindro, cone, pirâmide,
  esfera, prisma) e eixos.
- Texto, notas adesivas, conectores, cenas (vistas salvas), fundo pontilhado, quadriculado
  ou pautado, e exportação em PNG.

### Atalhos do quadro
As teclas de uma letra podem ser trocadas em **Configurações → Atalhos do quadro**: clique na
tecla e aperte a nova. Os padrões são:

| Tecla | Ação |
|---|---|
| V | Selecionar |
| P | Caneta |
| H | Marca-texto |
| E | Borracha |
| L | Laser |
| S | Formas |
| T | Texto |
| N | Nota |
| C | Conector |
| M ou Espaço | Mover a tela |
| D | Linha contínua → tracejada → pontilhada |
| I | Inserir PDF ou imagem |
| 1 – 9 | Cor da ferramenta atual |
| Ctrl+Z / Ctrl+Y | Desfazer / refazer |
| Delete | Apagar a seleção |
| Tab | Ocultar / mostrar as barras |
| ? | Ver todos os atalhos |

## Dados
- Versão pública: `%APPDATA%\ControleDeEstudos\estudos.db`
- Versão com cronograma: `%APPDATA%\EstudosApp\estudos.db`

Os arquivos dos quadros (páginas dos PDFs e imagens) ficam na subpasta `Quadros` da pasta
dos dados e vão junto quando você troca a pasta nas Configurações. As duas versões usam
pastas e entradas de inicialização diferentes, então podem conviver no mesmo computador.

## Compilar
Requisitos:
- Rust (toolchain `stable-x86_64-pc-windows-msvc`)
- Visual Studio Build Tools com o workload "Desenvolvimento para desktop com C++"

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

Testes:
```powershell
cargo test
cargo test --no-default-features
```

> Se o projeto estiver numa pasta com caminho muito longo, o Windows pode falhar
> ao gravar em `target\` (limite de 260 caracteres). Mova o projeto para um caminho
> curto (ex.: `D:\estudos-app`) ou defina `CARGO_TARGET_DIR` com um caminho curto.
