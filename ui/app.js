"use strict";

// ======================================================================
// Ligação com o Rust
// ======================================================================
const invoke = (cmd, args) => window.__TAURI__.core.invoke(cmd, args);

/** Dados vindos do comando `carregar`. */
let D = null;

/** Estado só da interface. */
const ui = {
  aba: "estudo",
  filtro: "",
  busca: { cronograma: "", aprofundamento: "" },
  ocultar: { cronograma: false, aprofundamento: false },
  abertas: { cronograma: new Set(), aprofundamento: new Set() },
  iniciadas: new Set(),
  modalEstudoAberto: false,
};

// ======================================================================
// Ícones (traço, 24x24)
// ======================================================================
const ICONES = {
  relogio: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
  repetir: '<path d="M4 12a8 8 0 0 1 14-5.3L20 9"/><path d="M20 4v5h-5"/><path d="M20 12a8 8 0 0 1-14 5.3L4 15"/><path d="M4 20v-5h5"/>',
  grafico: '<path d="M4 20V10"/><path d="M10 20V4"/><path d="M16 20v-7"/><path d="M22 20H2"/>',
  calendario: '<rect x="3" y="5" width="18" height="16" rx="2"/><path d="M16 3v4M8 3v4M3 10h18"/>',
  camadas: '<path d="m12 3 9 5-9 5-9-5 9-5z"/><path d="m3 13 9 5 9-5"/>',
  bandeira: '<path d="M5 21V4"/><path d="M5 4h11l-2 4 2 4H5"/>',
  nuvem: '<path d="M7 18a5 5 0 1 1 1-9.9A6 6 0 0 1 19 10a4 4 0 0 1-1 8H7z"/>',
  engrenagem: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>',
  lua: '<path d="M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z"/>',
  sol: '<circle cx="12" cy="12" r="4"/><path d="M12 2v2M12 20v2M4.9 4.9l1.4 1.4M17.7 17.7l1.4 1.4M2 12h2M20 12h2M4.9 19.1l1.4-1.4M17.7 6.3l1.4-1.4"/>',
  play: '<path d="M7 4v16l13-8z"/>',
  parar: '<rect x="6" y="6" width="12" height="12" rx="2"/>',
  lixo: '<path d="M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14"/>',
  lapis: '<path d="M4 20h4L19 9l-4-4L4 16v4z"/><path d="m13.5 6.5 4 4"/>',
  trofeu: '<path d="M8 4h8v5a4 4 0 0 1-8 0V4z"/><path d="M8 6H5a3 3 0 0 0 3 4M16 6h3a3 3 0 0 1-3 4M12 13v4M8 21h8M9 17h6"/>',
  check: '<path d="m5 12 5 5 9-10"/>',
  busca: '<circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/>',
  seta: '<path d="m9 6 6 6-6 6"/>',
  esquerda: '<path d="m15 6-6 6 6 6"/>',
  livro: '<path d="M4 4h6a3 3 0 0 1 3 3v13a2 2 0 0 0-2-2H4z"/><path d="M20 4h-6a3 3 0 0 0-3 3v13a2 2 0 0 1 2-2h7z"/>',
  fogo: '<path d="M12 22c4 0 7-3 7-7 0-4-3-6-4-10-2 2-3 4-3 6-1-1-2-2-2-4-3 2-5 5-5 8 0 4 3 7 7 7z"/>',
  alerta: '<path d="M12 3 2 21h20L12 3z"/><path d="M12 10v5M12 18v.01"/>',
  pasta: '<path d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  baixar: '<path d="M12 4v11M7 10l5 5 5-5M5 20h14"/>',
  subir: '<path d="M12 20V9M7 14l5-5 5 5M5 4h14"/>',
  ok: '<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>',
  quadro: '<rect x="3" y="4" width="18" height="13" rx="2"/><path d="M8 21l4-4 4 4"/><path d="M7 13c1.5-3 3-4 4-2s2.5 1 3.5-1.5"/>',
};

function icone(nome) {
  return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${ICONES[nome] || ""}</svg>`;
}

function preencherIcones(raiz = document) {
  raiz.querySelectorAll("i[data-icone]").forEach((i) => {
    if (!i.firstChild) i.innerHTML = icone(i.dataset.icone);
  });
}

// ======================================================================
// Utilitários
// ======================================================================
const $ = (sel, raiz = document) => raiz.querySelector(sel);
const $$ = (sel, raiz = document) => [...raiz.querySelectorAll(sel)];

function esc(t) {
  return String(t ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
}

/** "2026-12-04" → Date local. */
function pd(s) {
  const [a, m, d] = s.split("-").map(Number);
  return new Date(a, m - 1, d);
}

/** "2026-12-04T10:20:30" → Date local. */
function pdt(s) {
  const [data, hora = "00:00:00"] = s.split("T");
  const [a, m, d] = data.split("-").map(Number);
  const [h, mi, se] = hora.split(":").map((x) => parseInt(x, 10));
  return new Date(a, m - 1, d, h, mi, se || 0);
}

const p2 = (n) => String(n).padStart(2, "0");
const iso = (d) => `${d.getFullYear()}-${p2(d.getMonth() + 1)}-${p2(d.getDate())}`;
const fmtData = (d) => `${p2(d.getDate())}/${p2(d.getMonth() + 1)}/${d.getFullYear()}`;
const fmtCurta = (d) => `${p2(d.getDate())}/${p2(d.getMonth() + 1)}`;
const fmtHora = (d) => `${p2(d.getHours())}:${p2(d.getMinutes())}`;
const DIAS = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];
const DIAS_LONGOS = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"];
const MESES = ["Janeiro", "Fevereiro", "Março", "Abril", "Maio", "Junho", "Julho", "Agosto", "Setembro", "Outubro", "Novembro", "Dezembro"];
const fmtDataDia = (d) => `${fmtData(d)} (${DIAS[d.getDay()]})`;
const somaDias = (d, n) => new Date(d.getFullYear(), d.getMonth(), d.getDate() + n);
const difDias = (a, b) => Math.round((a - b) / 86400000);
const hoje = () => { const n = new Date(); return new Date(n.getFullYear(), n.getMonth(), n.getDate()); };
const segundaDe = (d) => somaDias(d, -((d.getDay() + 6) % 7));

function fmtDur(seg) {
  seg = Math.max(0, Math.round(seg));
  const h = Math.floor(seg / 3600), m = Math.floor((seg % 3600) / 60), s = seg % 60;
  if (h > 0) return `${h}h ${p2(m)}min`;
  if (m > 0) return `${m}min ${p2(s)}s`;
  return `${s}s`;
}

function fmtCron(seg) {
  seg = Math.max(0, Math.floor(seg));
  return `${p2(Math.floor(seg / 3600))}:${p2(Math.floor((seg % 3600) / 60))}:${p2(seg % 60)}`;
}

function textoContagem(data) {
  const n = difDias(data, hoje());
  if (n === 0) return "é hoje!";
  if (n === 1) return "é amanhã";
  if (n > 1) return `faltam ${n} dias`;
  if (n === -1) return "foi ontem";
  return `passou há ${-n} dias`;
}

/** Minúsculas e sem acentos, para a pesquisa. */
const normalizar = (t) => t.toLowerCase().normalize("NFD").replace(/[̀-ͯ]/g, "");
const combina = (texto, busca) => {
  const alvo = normalizar(texto);
  return normalizar(busca).split(/\s+/).filter(Boolean).every((p) => alvo.includes(p));
};

const NOMES_DIF = { Facil: "Fácil", Medio: "Médio", Dificil: "Difícil" };
const DICA_DIF = { Facil: "revisa no sábado", Medio: "revisa em 4 dias", Dificil: "revisa em 2 dias" };
const COR_DIF = { Facil: "var(--verde)", Medio: "var(--amarelo)", Dificil: "var(--vermelho)" };
const etiqueta = (d) => `<span class="etiqueta ${d}">${NOMES_DIF[d]}</span>`;

// ======================================================================
// Avisos e ações
// ======================================================================
function avisar(texto, erro = false) {
  const div = document.createElement("div");
  div.className = "aviso" + (erro ? " erro" : "");
  div.innerHTML = `<i>${icone(erro ? "alerta" : "ok")}</i><div>${esc(texto)}</div>`;
  $("#avisos").appendChild(div);
  setTimeout(() => {
    div.classList.add("saindo");
    setTimeout(() => div.remove(), 260);
  }, erro ? 7000 : 4200);
}

async function carregar() {
  try {
    D = await invoke("carregar");
  } catch (e) {
    avisar(String(e), true);
    return;
  }
  document.documentElement.dataset.theme = D.tema === "claro" ? "claro" : "escuro";
  if (D.aviso) avisar(D.aviso, true);
  if (!D.com_cronograma && ui.aba === "cronograma") ui.aba = "estudo";
  desenhar();
}

/** Chama um comando, recarrega os dados e mostra a mensagem devolvida. */
async function executar(cmd, args) {
  try {
    const r = await invoke(cmd, args);
    await carregar();
    if (typeof r === "string" && r) avisar(r);
    return { ok: true, valor: r };
  } catch (e) {
    avisar(String(e), true);
    return { ok: false };
  }
}

// ======================================================================
// Modal
// ======================================================================
let modalTravado = false;

function abrirModal(html, { largo = false, travado = false } = {}) {
  const m = $("#modal");
  m.className = "modal" + (largo ? " largo" : "");
  m.innerHTML = html;
  preencherIcones(m);
  modalTravado = travado;
  $("#modal-fundo").hidden = false;
  const foco = $("input:not([type=hidden])", m);
  if (foco) setTimeout(() => foco.focus(), 30);
  return m;
}

function fecharModal() {
  $("#modal-fundo").hidden = true;
  $("#modal").innerHTML = "";
  modalTravado = false;
}

$("#modal-fundo").addEventListener("mousedown", (e) => {
  if (e.target.id === "modal-fundo" && !modalTravado) fecharModal();
});
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !$("#modal-fundo").hidden && !modalTravado) fecharModal();
});

function confirmar(titulo, texto, rotulo, perigo = true) {
  return new Promise((ok) => {
    const m = abrirModal(`
      <h2>${esc(titulo)}</h2>
      <p class="subtitulo">${texto}</p>
      <div class="rodape-modal">
        <button class="botao fantasma" data-r="0">Cancelar</button>
        <button class="botao ${perigo ? "vermelho" : "primario"}" data-r="1">${esc(rotulo)}</button>
      </div>`);
    $$("[data-r]", m).forEach((b) => (b.onclick = () => { fecharModal(); ok(b.dataset.r === "1"); }));
  });
}

/** Botões grandes de dificuldade. */
function htmlDificuldades() {
  return `<div class="dificuldades">${["Facil", "Medio", "Dificil"]
    .map((d) => `<button class="dificuldade ${d}" data-dif="${d}">${NOMES_DIF[d]}<small>${DICA_DIF[d]}</small></button>`)
    .join("")}</div>`;
}

function aoEscolherDificuldade(m, fn) {
  $$("[data-dif]", m).forEach((b) => (b.onclick = () => fn(b.dataset.dif)));
}

/** Calendário mensal: chama `aoMudar(date)` ao clicar num dia. */
function calendario(container, inicial, aoMudar) {
  let sel = inicial;
  let mes = new Date(inicial.getFullYear(), inicial.getMonth(), 1);
  function desenharCal() {
    const h = hoje();
    let html = `<div class="cab">
      <button class="botao fantasma icone" data-mes="-1" title="Mês anterior">${icone("esquerda")}</button>
      <span>${MESES[mes.getMonth()]} de ${mes.getFullYear()}</span>
      <button class="botao fantasma icone" data-mes="1" title="Próximo mês">${icone("seta")}</button>
    </div><div class="dias">${["D", "S", "T", "Q", "Q", "S", "S"].map((n) => `<div class="nome-dia">${n}</div>`).join("")}`;
    for (let i = 0; i < mes.getDay(); i++) html += "<div></div>";
    for (let d = new Date(mes); d.getMonth() === mes.getMonth(); d = somaDias(d, 1)) {
      const cls = [iso(d) === iso(sel) ? "sel" : "", iso(d) === iso(h) ? "hoje" : ""].join(" ");
      html += `<button class="${cls}" data-dia="${iso(d)}">${d.getDate()}</button>`;
    }
    container.innerHTML = html + "</div>";
    $$("[data-mes]", container).forEach((b) => (b.onclick = () => {
      mes = new Date(mes.getFullYear(), mes.getMonth() + Number(b.dataset.mes), 1);
      desenharCal();
    }));
    $$("[data-dia]", container).forEach((b) => (b.onclick = () => definir(pd(b.dataset.dia))));
  }
  function definir(d) {
    sel = d;
    mes = new Date(d.getFullYear(), d.getMonth(), 1);
    desenharCal();
    aoMudar(d);
  }
  container.classList.add("calendario");
  desenharCal();
  return { definir, valor: () => sel };
}

// ======================================================================
// Estrutura: menu, resumo e contagem
// ======================================================================
const ABAS = {
  estudo: { nome: "Estudo", icone: "relogio" },
  revisoes: { nome: "Revisões", icone: "repetir" },
  historico: { nome: "Histórico", icone: "grafico" },
  cronograma: { nome: "Cronograma", icone: "calendario" },
  aprofundamento: { nome: "Aprofundamento", icone: "camadas" },
  quadros: { nome: "Quadros", icone: "quadro" },
};

function revisoesDivididas() {
  const h = iso(hoje());
  const ord = (a, b) => a.data_revisao.localeCompare(b.data_revisao) || a.materia.localeCompare(b.materia);
  const lista = [...D.revisoes].sort(ord);
  return {
    atrasadas: lista.filter((r) => r.data_revisao < h),
    hoje: lista.filter((r) => r.data_revisao === h),
    proximas: lista.filter((r) => r.data_revisao > h),
  };
}

function desenhar() {
  const rev = revisoesDivididas();
  const pendentes = rev.atrasadas.length + rev.hoje.length;

  // Menu
  $("#menu").innerHTML = Object.entries(ABAS)
    .filter(([id]) => id !== "cronograma" || D.com_cronograma)
    .map(([id, a]) => {
      const selo = id === "revisoes" && pendentes
        ? `<span class="selo ${rev.atrasadas.length ? "vermelho" : ""}">${pendentes}</span>` : "";
      return `<button class="item-menu ${ui.aba === id ? "ativo" : ""}" data-aba="${id}"><i>${icone(a.icone)}</i><span>${a.nome}</span>${selo}</button>`;
    })
    .join("");
  $$("#menu [data-aba]").forEach((b) => (b.onclick = () => irPara(b.dataset.aba)));

  // Resumo no topo
  $("#resumo").innerHTML = `
    <span class="chip" data-ir="revisoes"><span class="ponto" style="background:var(--azul)"></span>Para hoje: ${rev.hoje.length}</span>
    <span class="chip" data-ir="revisoes"><span class="ponto" style="background:${rev.atrasadas.length ? "var(--vermelho)" : "var(--muito-suave)"}"></span>Atrasadas: ${rev.atrasadas.length}</span>`;
  $$("#resumo [data-ir]").forEach((c) => (c.onclick = () => irPara(c.dataset.ir)));

  // Contador mais próximo
  const h = iso(hoje());
  const prox = D.contadores.filter((c) => c.data >= h).sort((a, b) => a.data.localeCompare(b.data))[0];
  $("#contagem-lateral").innerHTML = prox
    ? (() => {
        const n = difDias(pd(prox.data), hoje());
        const num = n === 0 ? "Hoje!" : `${n}<span>${n === 1 ? "dia" : "dias"}</span>`;
        return `<div class="cartao-contagem" title="${fmtDataDia(pd(prox.data))}"><small>Contagem</small><strong>${esc(prox.nome)}</strong><div class="numero">${num}</div></div>`;
      })()
    : "";
  const cc = $(".cartao-contagem");
  if (cc) cc.onclick = modalContadores;

  // Tema
  const escuro = document.documentElement.dataset.theme !== "claro";
  $("#texto-tema").textContent = escuro ? "Tema claro" : "Tema escuro";
  $('[data-acao="tema"] i').innerHTML = icone(escuro ? "sol" : "lua");

  $("#titulo-pagina").textContent = ABAS[ui.aba].nome;
  const dataLonga = new Date().toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long", year: "numeric" });
  $("#data-hoje").textContent = dataLonga.charAt(0).toUpperCase() + dataLonga.slice(1);

  const pagina = $("#pagina");
  // A aba Quadros cuida da própria página (e não pode ser redesenhada com um quadro aberto).
  if (ui.aba === "quadros") {
    const novaAba = pagina.dataset.aba !== ui.aba;
    pagina.dataset.aba = ui.aba;
    Quadros.desenhar(pagina, novaAba);
    if (D.ativo && D.ativo.fim && !ui.modalEstudoAberto) modalDificuldadeEstudo();
    return;
  }
  const rolagem = pagina.dataset.aba === ui.aba ? pagina.scrollTop : 0;
  const PAGINAS = { estudo: paginaEstudo, revisoes: paginaRevisoes, historico: paginaHistorico, cronograma: paginaCronograma, aprofundamento: paginaAprofundamento };
  const novaAba = pagina.dataset.aba !== ui.aba;
  pagina.innerHTML = PAGINAS[ui.aba](rev);
  pagina.dataset.aba = ui.aba;
  if (!novaAba) $$(":scope > *", pagina).forEach((e) => (e.style.animation = "none"));
  preencherIcones(pagina);
  ligarPagina[ui.aba]?.(pagina);
  pagina.scrollTop = rolagem;

  // Estudo finalizado esperando a dificuldade
  if (D.ativo && D.ativo.fim && !ui.modalEstudoAberto) modalDificuldadeEstudo();
}

function irPara(aba) {
  if (ui.aba === "quadros" && aba !== "quadros") Quadros.sair();
  ui.aba = aba;
  desenhar();
}

// Botões fixos da lateral
$$(".rodape-lateral [data-acao]").forEach((b) => {
  b.onclick = () => ({ contadores: modalContadores, backup: modalBackup, config: modalConfig, tema: alternarTema })[b.dataset.acao]();
});

async function alternarTema() {
  const novo = document.documentElement.dataset.theme === "claro" ? "escuro" : "claro";
  document.documentElement.dataset.theme = novo;
  try {
    await invoke("definir_preferencia", { chave: "tema", valor: novo });
    D.tema = novo;
  } catch (e) {
    avisar(String(e), true);
  }
  desenhar();
}

const ligarPagina = {};

// ======================================================================
// Aba Estudo
// ======================================================================
function estatisticas(sessoes) {
  const h = hoje();
  const seg = segundaDe(h);
  let dia = 0, sem = 0, mes = 0;
  for (const s of sessoes) {
    const d = pdt(s.inicio);
    const di = new Date(d.getFullYear(), d.getMonth(), d.getDate());
    if (+di === +h) dia += s.duracao_seg;
    if (+segundaDe(di) === +seg) sem += s.duracao_seg;
    if (di.getFullYear() === h.getFullYear() && di.getMonth() === h.getMonth()) mes += s.duracao_seg;
  }
  return { dia, sem, mes };
}

function sequencia() {
  const dias = new Set(D.sessoes.map((s) => s.inicio.slice(0, 10)));
  let d = hoje();
  if (!dias.has(iso(d))) d = somaDias(d, -1);
  let n = 0;
  while (dias.has(iso(d))) { n++; d = somaDias(d, -1); }
  return n;
}

function materiasRecentes() {
  const vistas = new Set();
  const lista = [];
  for (const s of [...D.sessoes].sort((a, b) => b.inicio.localeCompare(a.inicio))) {
    const k = normalizar(s.materia.trim());
    if (!vistas.has(k)) { vistas.add(k); lista.push(s.materia.trim()); }
  }
  return lista;
}

const RAIO = 100, CIRC = 2 * Math.PI * RAIO;

function paginaEstudo(rev) {
  const a = D.ativo;
  let heroi;
  if (a) {
    const inicio = pdt(a.inicio);
    const rodando = !a.fim;
    heroi = `<div class="heroi"><div class="cronometro">
      <div class="anel">
        <svg viewBox="0 0 230 230"><defs><linearGradient id="grad-anel" x1="0" y1="0" x2="1" y2="1">
          <stop offset="0" style="stop-color:var(--anel-1)"/><stop offset="1" style="stop-color:var(--anel-2)"/></linearGradient></defs>
          <circle class="fundo-anel" cx="115" cy="115" r="${RAIO}"/>
          <circle class="frente-anel" id="anel" cx="115" cy="115" r="${RAIO}" stroke-dasharray="${CIRC}" stroke-dashoffset="${CIRC}"/>
        </svg>
        <div class="tempo"><strong id="tempo">00:00:00</strong><span id="tempo-sub">desta hora</span></div>
      </div>
      <div class="info">
        ${rodando ? '<span class="pulso">Estudando agora</span>' : '<span class="suave">Pausado — escolha a dificuldade</span>'}
        <h2>${esc(a.materia)}</h2>
        <div class="suave">Começou ${fmtData(inicio)} às ${fmtHora(inicio)}</div>
        <div class="acoes">
          ${rodando
            ? `<button class="botao vermelho grande" id="finalizar"><i data-icone="parar"></i>Finalizar</button>
               <button class="botao fantasma" id="descartar">Descartar</button>`
            : `<button class="botao primario grande" id="escolher-dif">Escolher dificuldade</button>`}
        </div>
      </div>
    </div></div>`;
  } else {
    const recentes = materiasRecentes();
    heroi = `<div class="heroi">
      <h2>O que você vai estudar agora?</h2>
      <div class="suave">Digite a matéria e o assunto. O tempo continua contando mesmo se você fechar o app.</div>
      <div class="linha-iniciar">
        <input id="materia" class="campo grande" list="lista-materias" placeholder="Ex.: Matemática – Funções" autocomplete="off">
        <datalist id="lista-materias">${recentes.map((m) => `<option value="${esc(m)}">`).join("")}</datalist>
        <button class="botao primario grande" id="iniciar" disabled><i data-icone="play"></i>Iniciar</button>
      </div>
      ${recentes.length ? `<div class="recentes">${recentes.slice(0, 6).map((m) => `<span class="chip" data-materia="${esc(m)}">${esc(m)}</span>`).join("")}</div>` : ""}
    </div>`;
  }

  const e = estatisticas(D.sessoes);
  const seq = sequencia();
  const est = (rot, ic, val) => `<div class="cartao estat"><span class="rotulo"><i data-icone="${ic}"></i>${rot}</span><span class="valor">${val}</span></div>`;

  // Últimos 7 dias
  const h = hoje();
  const porDia = {};
  for (const s of D.sessoes) porDia[s.inicio.slice(0, 10)] = (porDia[s.inicio.slice(0, 10)] || 0) + s.duracao_seg;
  const dias7 = [...Array(7)].map((_, i) => somaDias(h, i - 6));
  const max = Math.max(1, ...dias7.map((d) => porDia[iso(d)] || 0));
  const barras = dias7.map((d) => {
    const v = porDia[iso(d)] || 0;
    return `<div class="coluna ${+d === +h ? "hoje" : ""}" title="${fmtDataDia(d)}: ${fmtDur(v)}">
      <div class="barra ${v ? "cheia" : ""}" style="height:${Math.max(4, (v / max) * 100)}%"></div><span>${DIAS[d.getDay()]}</span></div>`;
  }).join("");

  const pend = [...rev.atrasadas, ...rev.hoje];
  const mini = pend.length
    ? `<div class="mini-lista">${pend.slice(0, 5).map((r) => `<div class="mini-item">
        <span class="ponto" style="width:8px;height:8px;border-radius:50%;background:${COR_DIF[r.dificuldade]}"></span>
        <span class="nome" title="${esc(r.materia)}">${esc(r.materia)}</span>
        ${r.data_revisao < iso(h) ? `<span class="atraso" style="font-size:12px">${difDias(h, pd(r.data_revisao))}d</span>` : ""}
        <button class="botao verde" data-revisei="${r.id}" style="padding:5px 10px">Revisei</button></div>`).join("")}
       ${pend.length > 5 ? `<button class="botao fantasma" data-ir="revisoes">Ver todas (${pend.length})</button>` : ""}</div>`
    : `<div class="vazio" style="padding:24px 10px"><div class="icone-vazio">${icone("check")}</div>Nada para revisar hoje.</div>`;

  return `${heroi}
    <div class="grade grade-4" style="margin-top:16px">
      ${est("Hoje", "relogio", fmtDur(e.dia))}
      ${est("Esta semana", "calendario", fmtDur(e.sem))}
      ${est("Este mês", "grafico", fmtDur(e.mes))}
      ${est("Sequência", "fogo", `${seq} ${seq === 1 ? "dia" : "dias"}`)}
    </div>
    <div class="grade grade-2" style="margin-top:16px">
      <div class="cartao"><h3 style="margin:0 0 4px;font-size:15px">Últimos 7 dias</h3><div class="semana-barras">${barras}</div></div>
      <div class="cartao"><h3 style="margin:0 0 12px;font-size:15px">Revisões pendentes</h3>${mini}</div>
    </div>`;
}

ligarPagina.estudo = (p) => {
  const campo = $("#materia", p);
  if (campo) {
    const botao = $("#iniciar", p);
    const atualizar = () => (botao.disabled = !campo.value.trim());
    campo.oninput = atualizar;
    const iniciar = () => campo.value.trim() && executar("iniciar_estudo", { materia: campo.value });
    botao.onclick = iniciar;
    campo.onkeydown = (e) => e.key === "Enter" && iniciar();
    $$("[data-materia]", p).forEach((c) => (c.onclick = () => { campo.value = c.dataset.materia; atualizar(); campo.focus(); }));
    setTimeout(() => campo.focus(), 50);
  }
  const fin = $("#finalizar", p);
  if (fin) fin.onclick = async () => { const r = await executar("pausar_estudo", { parar: true }); if (r.ok) modalDificuldadeEstudo(); };
  const desc = $("#descartar", p);
  if (desc) desc.onclick = async () => {
    if (await confirmar("Descartar estudo", "Descartar o estudo em andamento? O tempo não será salvo.", "Descartar")) {
      executar("descartar_estudo").then((r) => r.ok && avisar("Estudo descartado."));
    }
  };
  const esc2 = $("#escolher-dif", p);
  if (esc2) esc2.onclick = modalDificuldadeEstudo;
  $$("[data-revisei]", p).forEach((b) => (b.onclick = () => modalRevisei(Number(b.dataset.revisei))));
  $$("[data-ir]", p).forEach((b) => (b.onclick = () => irPara(b.dataset.ir)));
  atualizarCronometro();
};

function atualizarCronometro() {
  const a = D && D.ativo;
  const t = $("#tempo");
  if (!a || !t) return;
  const fim = a.fim ? pdt(a.fim) : new Date();
  const seg = (fim - pdt(a.inicio)) / 1000;
  t.textContent = fmtCron(seg);
  const horas = Math.floor(seg / 3600);
  $("#tempo-sub").textContent = horas ? `${horas}h completa${horas > 1 ? "s" : ""}` : "desta hora";
  $("#anel").style.strokeDashoffset = CIRC * (1 - (seg % 3600) / 3600);
}

function modalDificuldadeEstudo() {
  const a = D.ativo;
  if (!a) return;
  ui.modalEstudoAberto = true;
  const fim = a.fim ? pdt(a.fim) : new Date();
  const m = abrirModal(`
    <h2>Como foi o estudo?</h2>
    <p class="subtitulo"><strong>${esc(a.materia)}</strong><br>Tempo estudado: ${fmtDur((fim - pdt(a.inicio)) / 1000)}</p>
    ${htmlDificuldades()}
    <div class="rodape-modal"><button class="botao fantasma" id="voltar">Voltar a estudar</button></div>`, { travado: true });
  aoEscolherDificuldade(m, async (d) => {
    fecharModal();
    ui.modalEstudoAberto = false;
    await executar("salvar_estudo", { dificuldade: d });
  });
  $("#voltar", m).onclick = async () => {
    fecharModal();
    ui.modalEstudoAberto = false;
    await executar("pausar_estudo", { parar: false });
  };
}

// ======================================================================
// Aba Revisões
// ======================================================================
function itemRevisao(r) {
  const h = hoje();
  const dr = pd(r.data_revisao);
  const atraso = difDias(h, dr);
  return `<div class="item-revisao" style="--cor:${COR_DIF[r.dificuldade]}">
    <div class="corpo">
      <strong>${esc(r.materia)}</strong>
      <div class="meta">
        ${etiqueta(r.dificuldade)}
        <span><i data-icone="calendario"></i>Revisar ${fmtDataDia(dr)}${atraso > 0 ? ` · <span class="atraso">${atraso} dia${atraso > 1 ? "s" : ""} de atraso</span>` : ""}</span>
        <span><i data-icone="livro"></i>Estudado em ${fmtData(pd(r.data_estudo))}</span>
        ${r.tempo_seg > 0 ? `<span><i data-icone="relogio"></i>${fmtDur(r.tempo_seg)}</span>` : ""}
        ${r.revisoes_feitas > 0 ? `<span><i data-icone="repetir"></i>${r.revisoes_feitas} revisão(ões)</span>` : ""}
      </div>
    </div>
    <div class="acoes">
      <button class="botao verde" data-revisei="${r.id}"><i data-icone="check"></i>Revisei</button>
      <button class="botao icone" data-editar="${r.id}" title="Editar título ou data"><i data-icone="lapis"></i></button>
      <button class="botao icone" data-dominada="${r.id}" title="Dominada: arquiva e encerra as revisões"><i data-icone="trofeu"></i></button>
    </div>
  </div>`;
}

function paginaRevisoes(rev) {
  if (!D.revisoes.length) {
    return `<div class="cartao vazio"><div class="icone-vazio">${icone("repetir")}</div>
      <h3>Nenhuma revisão pendente</h3><p>Quando você salvar um estudo na aba Estudo, a revisão aparece aqui na data certa.</p></div>`;
  }
  const secao = (titulo, cor, lista) => !lista.length ? "" : `
    <div class="titulo-secao"><h2><span class="ponto" style="width:10px;height:10px;border-radius:50%;background:${cor}"></span>${titulo} <span class="contagem">${lista.length}</span></h2></div>
    <div class="lista">${lista.map(itemRevisao).join("")}</div>`;
  return `<div>${secao("Atrasadas", "var(--vermelho)", rev.atrasadas)}${secao("Para hoje", "var(--azul)", rev.hoje)}${secao("Próximas", "var(--muito-suave)", rev.proximas)}</div>`;
}

ligarPagina.revisoes = (p) => {
  $$("[data-revisei]", p).forEach((b) => (b.onclick = () => modalRevisei(Number(b.dataset.revisei))));
  $$("[data-editar]", p).forEach((b) => (b.onclick = () => modalEditarRevisao(Number(b.dataset.editar))));
  $$("[data-dominada]", p).forEach((b) => (b.onclick = async () => {
    const r = D.revisoes.find((x) => x.id === Number(b.dataset.dominada));
    if (r && await confirmar("Matéria dominada?", `<strong>${esc(r.materia)}</strong> sai da lista de revisões e fica arquivada.`, "Marcar como dominada", false)) {
      executar("marcar_dominada", { id: r.id });
    }
  }));
};

function modalRevisei(id) {
  const r = D.revisoes.find((x) => x.id === id);
  if (!r) return;
  const m = abrirModal(`
    <h2>Como foi a revisão?</h2>
    <p class="subtitulo"><strong>${esc(r.materia)}</strong></p>
    ${htmlDificuldades()}
    <div class="rodape-modal"><button class="botao fantasma" id="cancelar">Cancelar</button></div>`);
  aoEscolherDificuldade(m, (d) => { fecharModal(); executar("registrar_revisao", { id, dificuldade: d }); });
  $("#cancelar", m).onclick = fecharModal;
}

function modalEditarRevisao(id) {
  const r = D.revisoes.find((x) => x.id === id);
  if (!r) return;
  const m = abrirModal(`
    <h2>Editar revisão</h2>
    <label class="rotulo-campo">Título</label>
    <input class="campo" id="titulo" value="${esc(r.materia)}">
    <label class="rotulo-campo">Revisar em <strong id="data-txt" style="color:var(--texto)"></strong></label>
    <div class="atalhos">
      <button class="botao" data-sh="-1">-1 dia</button><button class="botao" data-sh="1">+1 dia</button>
      <button class="botao" data-sh="7">+1 semana</button><button class="botao" data-hj="0">Hoje</button><button class="botao" data-hj="1">Amanhã</button>
    </div>
    <div id="cal"></div>
    <div class="erro" id="erro"></div>
    <div class="rodape-modal"><button class="botao fantasma" id="cancelar">Cancelar</button><button class="botao primario" id="salvar">Salvar</button></div>`);
  const mostrar = (d) => ($("#data-txt", m).textContent = fmtDataDia(d));
  const cal = calendario($("#cal", m), pd(r.data_revisao), mostrar);
  mostrar(cal.valor());
  $$("[data-sh]", m).forEach((b) => (b.onclick = () => cal.definir(somaDias(cal.valor(), Number(b.dataset.sh)))));
  $$("[data-hj]", m).forEach((b) => (b.onclick = () => cal.definir(somaDias(hoje(), Number(b.dataset.hj)))));
  $("#cancelar", m).onclick = fecharModal;
  $("#salvar", m).onclick = async () => {
    const titulo = $("#titulo", m).value.trim();
    if (!titulo) { $("#erro", m).textContent = "Informe o título."; return; }
    fecharModal();
    executar("editar_revisao", { id, titulo, dataRevisao: iso(cal.valor()) });
  };
}

// ======================================================================
// Aba Histórico
// ======================================================================
function paginaHistorico() {
  const f = ui.filtro.trim();
  const sessoes = D.sessoes.filter((s) => !f || combina(s.materia, f)).sort((a, b) => b.inicio.localeCompare(a.inicio));
  const e = estatisticas(sessoes);
  const est = (rot, val) => `<div class="cartao estat"><span class="rotulo">${rot}</span><span class="valor">${fmtDur(val)}</span></div>`;

  let linhas = "";
  let diaAtual = null;
  const totaisDia = {};
  for (const s of sessoes) totaisDia[s.inicio.slice(0, 10)] = (totaisDia[s.inicio.slice(0, 10)] || 0) + s.duracao_seg;
  for (const s of sessoes) {
    const dia = s.inicio.slice(0, 10);
    if (dia !== diaAtual) {
      diaAtual = dia;
      const d = pd(dia);
      linhas += `<tr class="dia-grupo"><td colspan="5">${DIAS_LONGOS[d.getDay()]}, ${fmtData(d)} · ${fmtDur(totaisDia[dia])}</td></tr>`;
    }
    const ini = pdt(s.inicio), fim = pdt(s.fim);
    linhas += `<tr>
      <td class="suave">${fmtHora(ini)} – ${fmtHora(fim)}</td>
      <td class="materia">${esc(s.materia)}</td>
      <td>${fmtDur(s.duracao_seg)}</td>
      <td>${etiqueta(s.dificuldade)}</td>
      <td class="acoes">
        <button class="botao fantasma icone" data-editar="${s.id}" title="Editar"><i data-icone="lapis"></i></button>
        <button class="botao fantasma icone" data-excluir="${s.id}" title="Excluir"><i data-icone="lixo"></i></button>
      </td></tr>`;
  }

  return `<div>
    <div class="barra-ferramentas">
      <div class="busca"><i>${icone("busca")}</i><input id="filtro" class="campo" placeholder="Filtrar por matéria" value="${esc(ui.filtro)}"></div>
    </div>
    <div class="grade grade-3">${est("Hoje", e.dia)}${est("Esta semana", e.sem)}${est("Este mês", e.mes)}</div>
    <div class="cartao" style="margin-top:16px;padding:16px 8px 8px">
      ${sessoes.length
        ? `<table class="tabela"><thead><tr><th>Horário</th><th>Matéria</th><th>Duração</th><th>Dificuldade</th><th></th></tr></thead><tbody>${linhas}</tbody></table>`
        : `<div class="vazio">${D.sessoes.length ? "Nenhuma sessão encontrada." : "Nenhuma sessão registrada ainda."}</div>`}
    </div></div>`;
}

ligarPagina.historico = (p) => {
  const f = $("#filtro", p);
  f.oninput = () => {
    ui.filtro = f.value;
    const pos = f.selectionStart;
    desenhar();
    const novo = $("#filtro");
    novo.focus();
    novo.setSelectionRange(pos, pos);
  };
  $$("[data-editar]", p).forEach((b) => (b.onclick = () => modalEditarSessao(Number(b.dataset.editar))));
  $$("[data-excluir]", p).forEach((b) => (b.onclick = async () => {
    const s = D.sessoes.find((x) => x.id === Number(b.dataset.excluir));
    if (s && await confirmar("Excluir sessão",
      `Excluir <strong>${esc(s.materia)}</strong> de ${fmtData(pdt(s.inicio))}?<br>A revisão ligada a ela também será removida. Não dá para desfazer.`, "Excluir")) {
      executar("excluir_sessao", { id: s.id });
    }
  }));
};

function modalEditarSessao(id) {
  const s = D.sessoes.find((x) => x.id === id);
  if (!s) return;
  const ini = pdt(s.inicio);
  const minOrig = Math.max(1, Math.round(s.duracao_seg / 60));
  let dif = s.dificuldade;
  const m = abrirModal(`
    <h2>Editar sessão</h2>
    <label class="rotulo-campo">Matéria</label><input class="campo" id="materia" value="${esc(s.materia)}">
    <div class="grade grade-3" style="gap:12px">
      <div><label class="rotulo-campo">Data</label><input class="campo" id="dia" type="date" value="${iso(ini)}"></div>
      <div><label class="rotulo-campo">Início</label><input class="campo" id="hora" type="time" value="${fmtHora(ini)}"></div>
      <div><label class="rotulo-campo">Duração (min)</label><input class="campo" id="min" type="number" min="1" max="1440" value="${minOrig}"></div>
    </div>
    <label class="rotulo-campo">Dificuldade</label>
    ${htmlDificuldades()}
    <div class="erro" id="erro"></div>
    <div class="rodape-modal"><button class="botao fantasma" id="cancelar">Cancelar</button><button class="botao primario" id="salvar">Salvar</button></div>`);
  const marcar = () => $$("[data-dif]", m).forEach((b) => b.classList.toggle("sel", b.dataset.dif === dif));
  marcar();
  aoEscolherDificuldade(m, (d) => { dif = d; marcar(); });
  $("#cancelar", m).onclick = fecharModal;
  $("#salvar", m).onclick = async () => {
    const min = parseInt($("#min", m).value, 10);
    if (!(min >= 1 && min <= 1440)) { $("#erro", m).textContent = "Duração entre 1 e 1440 minutos."; return; }
    // Mantém os segundos originais se a duração não mudou.
    const duracaoSeg = min === minOrig ? s.duracao_seg : min * 60;
    try {
      const msg = await invoke("editar_sessao", {
        id, materia: $("#materia", m).value, dia: $("#dia", m).value, hora: $("#hora", m).value, duracaoSeg, dificuldade: dif,
      });
      fecharModal();
      await carregar();
      avisar(msg);
    } catch (e) {
      $("#erro", m).textContent = String(e);
    }
  };
}

// ======================================================================
// Listas por semana (Cronograma e Aprofundamento)
// ======================================================================
/**
 * semanas: [{ chave, titulo, datas, itens: [{ id, feito: "AAAA-MM-DD"|null, titulo, sub, nota }] }]
 */
function htmlSemanas(lista, semanas) {
  const busca = ui.busca[lista].trim();
  const pesquisando = !!busca;
  const ocultar = ui.ocultar[lista];
  const abertas = ui.abertas[lista];

  // Na primeira vez, abre a primeira semana com algo pendente.
  if (!ui.iniciadas.has(lista)) {
    ui.iniciadas.add(lista);
    const atual = semanas.find((s) => s.itens.some((i) => !i.feito));
    if (atual) abertas.add(atual.chave);
  }

  let encontrados = 0;
  const blocos = semanas.map((s) => {
    const visiveis = s.itens.filter((i) => !pesquisando || combina(`${i.titulo} ${i.sub}`, busca));
    if (!visiveis.length) return "";
    encontrados += visiveis.length;
    const feitos = s.itens.filter((i) => i.feito).length;
    const completa = feitos === s.itens.length;
    const aberta = pesquisando || abertas.has(s.chave);
    const itens = visiveis
      .filter((i) => !(ocultar && i.feito && !pesquisando))
      .map((i) => `<div class="conteudo-item ${i.feito ? "feito" : ""}" data-item="${esc(i.id)}">
          <span class="caixa">${icone("check")}</span>
          <div class="textos"><strong>${esc(i.titulo)}</strong>${i.sub ? `<span>${esc(i.sub)}</span>` : ""}</div>
          ${i.feito ? `<span class="quando">${fmtCurta(pd(i.feito))}</span>` : i.nota ? `<span class="pendente">${esc(i.nota)}</span>` : ""}
        </div>`)
      .join("");
    return `<div class="semana ${aberta ? "aberta" : ""} ${completa ? "completa" : ""}" data-semana="${esc(s.chave)}">
      <div class="semana-cabecalho">
        <span class="seta">${icone("seta")}</span>
        <strong>${esc(s.titulo)}</strong>${s.datas ? `<span class="datas">${esc(s.datas)}</span>` : ""}
        <span class="mini-progresso"><div class="progresso"><div style="width:${(feitos / s.itens.length) * 100}%"></div></div>${feitos}/${s.itens.length}</span>
      </div>
      <div class="semana-corpo">${itens || '<div class="suave" style="padding:8px 10px;color:var(--verde)">Semana concluída.</div>'}</div>
    </div>`;
  }).join("");

  const cabecalhoBusca = pesquisando
    ? `<p class="suave" style="margin:0 0 12px">${encontrados ? `${encontrados} resultado(s) encontrado(s).` : "Nada encontrado."}</p>` : "";
  return cabecalhoBusca + blocos;
}

function htmlFerramentas(lista, placeholder, rotuloOcultar) {
  return `<div class="barra-ferramentas">
    <div class="busca"><i>${icone("busca")}</i><input class="campo" data-busca="${lista}" placeholder="${placeholder}" value="${esc(ui.busca[lista])}"></div>
    <label class="alternar"><input type="checkbox" data-ocultar="${lista}" ${ui.ocultar[lista] ? "checked" : ""}><span class="trilho"></span>${rotuloOcultar}</label>
  </div>`;
}

function htmlProgresso(feitos, total, texto, extra = "") {
  const pct = total ? Math.round((feitos / total) * 100) : 0;
  return `<div class="cartao" style="margin-bottom:16px">
    <div style="display:flex;align-items:center;gap:16px;margin-bottom:12px">
      <div style="flex:1"><div class="estat"><span class="valor">${pct}%</span><span class="suave">${feitos} de ${total} ${texto}</span></div></div>
      ${extra}
    </div>
    <div class="progresso"><div style="width:${pct}%"></div></div>
  </div>`;
}

/** Liga pesquisa, alternador, abrir/fechar semanas e o clique nos itens. */
function ligarSemanas(p, lista, aoMarcar) {
  const campo = $(`[data-busca="${lista}"]`, p);
  if (campo) campo.oninput = () => {
    ui.busca[lista] = campo.value;
    const pos = campo.selectionStart;
    desenhar();
    const novo = $(`[data-busca="${lista}"]`);
    novo.focus();
    novo.setSelectionRange(pos, pos);
  };
  const alt = $(`[data-ocultar="${lista}"]`, p);
  if (alt) alt.onchange = () => { ui.ocultar[lista] = alt.checked; desenhar(); };
  $$(".semana-cabecalho", p).forEach((c) => (c.onclick = () => {
    const sem = c.parentElement;
    const k = sem.dataset.semana;
    sem.classList.toggle("aberta");
    if (sem.classList.contains("aberta")) ui.abertas[lista].add(k); else ui.abertas[lista].delete(k);
  }));
  $$("[data-item]", p).forEach((el) => (el.onclick = () => aoMarcar(el.dataset.item, !el.classList.contains("feito"))));
}

// ======================================================================
// Aba Cronograma
// ======================================================================
function semanasCronograma(campo, nota) {
  const mapa = new Map();
  for (const c of D.cronograma) {
    if (!mapa.has(c.semana)) mapa.set(c.semana, []);
    mapa.get(c.semana).push({
      id: String(c.id), feito: c[campo], titulo: c.materia, sub: c.assunto,
      nota: nota && !c.concluido_em ? "ainda não feito no cronograma" : "",
    });
  }
  return [...mapa.entries()].sort((a, b) => a[0] - b[0]).map(([n, itens]) => ({ chave: String(n), titulo: `Semana ${n}`, datas: "", itens }));
}

function paginaCronograma() {
  if (!D.cronograma.length) {
    return `<div class="cartao vazio"><div class="icone-vazio">${icone("calendario")}</div>
      <h3>Nenhum cronograma carregado</h3>
      <p>Importe um arquivo .txt com uma linha por conteúdo no formato <code>semana|matéria|assunto</code>.</p>
      <p class="muito-suave">Ex.: 1|Matemática 1|Módulo 01 – Conjuntos. Linhas com # e itens de "Revisão" são ignorados.</p>
      <button class="botao primario" id="importar-cron" style="margin-top:14px"><i data-icone="subir"></i>Importar cronograma</button></div>`;
  }
  const feitos = D.cronograma.filter((c) => c.concluido_em).length;
  return `<div>${htmlProgresso(feitos, D.cronograma.length, "conteúdos concluídos")}
    ${htmlFerramentas("cronograma", "Pesquisar matéria ou assunto (ex.: funções, física 2)", "Ocultar concluídos")}
    ${htmlSemanas("cronograma", semanasCronograma("concluido_em", false))}</div>`;
}

ligarPagina.cronograma = (p) => {
  const imp = $("#importar-cron", p);
  if (imp) imp.onclick = async () => {
    try {
      const msg = await invoke("importar_cronograma");
      if (msg) { await carregar(); avisar(msg); }
    } catch (e) { avisar(String(e), true); }
  };
  ligarSemanas(p, "cronograma", async (id, feito) => {
    const r = await executar("marcar_cronograma", { id: Number(id), feito });
    if (r.ok && feito) {
      const c = D.cronograma.find((x) => x.id === Number(id));
      if (c) modalPerguntarRevisao(`${c.materia} – ${c.assunto}`);
    }
  });
};

function modalPerguntarRevisao(titulo) {
  const m = abrirModal(`
    <h2>Quer revisar este conteúdo?</h2>
    <p class="subtitulo"><strong>${esc(titulo)}</strong><br>Conteúdo concluído! Para agendar a revisão, escolha a dificuldade:</p>
    ${htmlDificuldades()}
    <div class="rodape-modal"><button class="botao fantasma" id="nao">Não revisar</button></div>`);
  aoEscolherDificuldade(m, (d) => { fecharModal(); executar("agendar_revisao", { titulo, dificuldade: d }); });
  $("#nao", m).onclick = fecharModal;
}

// ======================================================================
// Aba Aprofundamento
// ======================================================================
function semanasEstudos() {
  const feitos = new Map(D.aprofundamentos.map((a) => [a.chave, a.feito_em]));
  if (!D.semanas_estudos.length) return [];
  const primeira = pd(D.semanas_estudos[0].segunda);
  return D.semanas_estudos.map((s) => {
    const seg = pd(s.segunda);
    const n = Math.round(difDias(seg, primeira) / 7) + 1;
    return {
      chave: s.segunda,
      titulo: `Semana ${n}`,
      datas: `${fmtCurta(seg)} a ${fmtData(somaDias(seg, 6))}`,
      itens: s.materias.map((m) => ({
        id: m.materia, feito: feitos.get(m.chave) || null, titulo: m.materia,
        sub: `estudada em ${fmtData(pd(m.primeiro_estudo))}`, nota: "",
      })),
    };
  });
}

function paginaAprofundamento() {
  if (!D.aprofundamento_ativo) {
    const texto = D.com_cronograma
      ? "O aprofundamento acompanha o seu cronograma semana a semana. Depois de ativado, os conteúdos aparecem aqui agrupados pelas semanas do cronograma, para você marcar o que já aprofundou."
      : "O aprofundamento acompanha o que você já estudou. Depois de ativado, as matérias registradas na aba Estudo aparecem aqui agrupadas pela semana em que você as estudou, para você marcar o que já aprofundou.";
    return `<div class="cartao vazio"><div class="icone-vazio">${icone("camadas")}</div>
      <h3>Aprofundamento</h3><p>${texto}</p>
      <button class="botao primario grande" id="ativar" style="margin-top:16px">Ativar aprofundamento</button></div>`;
  }
  const desativar = `<button class="botao fantasma" id="desativar" title="Esconde a lista; suas marcações ficam salvas">Desativar</button>`;
  if (D.com_cronograma) {
    const feitos = D.cronograma.filter((c) => c.aprofundado_em).length;
    return `<div>${htmlProgresso(feitos, D.cronograma.length, "conteúdos aprofundados", desativar)}
      ${htmlFerramentas("aprofundamento", "Pesquisar matéria ou assunto", "Ocultar aprofundados")}
      ${htmlSemanas("aprofundamento", semanasCronograma("aprofundado_em", true))}</div>`;
  }
  const semanas = semanasEstudos();
  const total = semanas.reduce((n, s) => n + s.itens.length, 0);
  const feitos = semanas.reduce((n, s) => n + s.itens.filter((i) => i.feito).length, 0);
  if (!total) {
    return `<div>${htmlProgresso(0, 0, "matérias aprofundadas", desativar)}
      <div class="cartao vazio"><h3>Nenhuma matéria estudada ainda</h3><p>Registre um estudo na aba Estudo: a matéria aparece aqui na semana em que você estudou.</p></div></div>`;
  }
  return `<div>${htmlProgresso(feitos, total, "matérias aprofundadas", desativar)}
    ${htmlFerramentas("aprofundamento", "Pesquisar matéria", "Ocultar aprofundadas")}
    ${htmlSemanas("aprofundamento", semanas)}</div>`;
}

ligarPagina.aprofundamento = (p) => {
  const at = $("#ativar", p);
  if (at) at.onclick = () => executar("definir_preferencia", { chave: "aprofundamento", valor: "ativo" });
  const de = $("#desativar", p);
  if (de) de.onclick = () => executar("definir_preferencia", { chave: "aprofundamento", valor: "inativo" });
  ligarSemanas(p, "aprofundamento", (id, feito) =>
    D.com_cronograma
      ? executar("marcar_aprofundamento", { id: Number(id), feito })
      : executar("marcar_aprofundamento_materia", { materia: id, feito }));
};

// ======================================================================
// Contador de dias
// ======================================================================
function modalContadores(editando = null) {
  const h = iso(hoje());
  // Próximos primeiro (do mais perto ao mais longe), depois os que já passaram.
  const lista = [...D.contadores].sort((a, b) =>
    (b.data >= h) - (a.data >= h) || (a.data >= h ? a.data.localeCompare(b.data) : b.data.localeCompare(a.data)));
  const c = editando ? D.contadores.find((x) => x.id === editando) : null;
  const itens = lista.map((x) => {
    const n = difDias(pd(x.data), hoje());
    return `<div class="contador-item" style="${n < 0 ? "opacity:.55" : ""}">
      <span class="dias-num">${n === 0 ? "Hoje" : Math.abs(n)}</span>
      <div class="textos"><strong>${esc(x.nome)}</strong><span>${fmtDataDia(pd(x.data))} · ${textoContagem(pd(x.data))}</span></div>
      <button class="botao fantasma icone" data-ed="${x.id}" title="Editar"><i data-icone="lapis"></i></button>
      <button class="botao fantasma icone" data-ex="${x.id}" title="Excluir"><i data-icone="lixo"></i></button>
    </div>`;
  }).join("");
  const m = abrirModal(`
    <h2>Contador de dias</h2>
    <p class="subtitulo">Conte os dias até uma data importante, como o dia da prova. O mais próximo aparece na lateral.</p>
    ${itens ? `<div class="lista-contadores">${itens}</div>` : ""}
    <div class="config-bloco" style="border-top:1px solid var(--borda);padding-top:14px">
      <h3>${c ? "Editar contador" : "Novo contador"}</h3>
      <input class="campo" id="nome" placeholder="Ex.: Prova EFOMM" value="${esc(c ? c.nome : "")}">
      <label class="rotulo-campo">Data: <strong id="data-txt" style="color:var(--texto)"></strong></label>
      <div id="cal"></div>
      <div class="erro" id="erro"></div>
    </div>
    <div class="rodape-modal">
      ${c ? '<button class="botao fantasma" id="cancelar-ed">Cancelar edição</button>' : ""}
      <button class="botao fantasma" id="fechar">Fechar</button>
      <button class="botao primario" id="salvar">${c ? "Salvar" : "Adicionar"}</button>
    </div>`, { largo: true });
  const mostrar = (d) => ($("#data-txt", m).textContent = `${fmtDataDia(d)} — ${textoContagem(d)}`);
  const cal = calendario($("#cal", m), c ? pd(c.data) : hoje(), mostrar);
  mostrar(cal.valor());
  $("#fechar", m).onclick = fecharModal;
  const ce = $("#cancelar-ed", m);
  if (ce) ce.onclick = () => modalContadores();
  $$("[data-ed]", m).forEach((b) => (b.onclick = () => modalContadores(Number(b.dataset.ed))));
  $$("[data-ex]", m).forEach((b) => (b.onclick = async () => {
    const r = await executar("excluir_contador", { id: Number(b.dataset.ex) });
    if (r.ok) modalContadores();
  }));
  $("#salvar", m).onclick = async () => {
    const nome = $("#nome", m).value.trim();
    if (!nome) { $("#erro", m).textContent = "Dê um nome ao contador."; return; }
    const r = await executar("salvar_contador", { id: c ? c.id : null, nome, dataAlvo: iso(cal.valor()) });
    if (r.ok) modalContadores();
  };
}

// ======================================================================
// Backup
// ======================================================================
function modalBackup() {
  const m = abrirModal(`
    <h2>Backup</h2>
    <p class="subtitulo">Salve todos os seus dados num arquivo .json, ou restaure um backup salvo antes.
      Além disso, o app guarda sozinho um backup toda vez que é fechado (veja em Configurações).</p>
    <div class="grade" style="grid-template-columns:1fr 1fr">
      <button class="botao grande" id="exportar"><i data-icone="baixar"></i>Exportar backup</button>
      <button class="botao grande" id="importar"><i data-icone="subir"></i>Importar backup</button>
    </div>
    <div class="rodape-modal"><button class="botao fantasma" id="fechar">Fechar</button></div>`);
  $("#fechar", m).onclick = fecharModal;
  $("#exportar", m).onclick = async () => {
    try {
      const msg = await invoke("exportar_backup");
      if (msg) { fecharModal(); avisar(msg); }
    } catch (e) { avisar(String(e), true); }
  };
  $("#importar", m).onclick = async () => {
    let resumo;
    try { resumo = await invoke("escolher_backup"); } catch (e) { avisar(String(e), true); return; }
    if (!resumo) return;
    const ok = await confirmar("Importar backup",
      `O backup contém ${esc(resumo)}.<br><strong style="color:var(--vermelho)">Os dados atuais serão substituídos.</strong>`, "Importar");
    const r = await executar("confirmar_importacao", { confirmar: ok });
    if (r.ok && !ok) fecharModal();
  };
}

// ======================================================================
// Configurações
// ======================================================================
function modalConfig() {
  const m = abrirModal(`
    <h2>Configurações</h2>
    <div class="config-bloco">
      <h3>Pasta dos dados</h3>
      <div class="caminho">${esc(D.pasta)}</div>
      ${D.pasta_e_padrao ? '<p class="muito-suave">Pasta padrão do Windows: some se o PC for formatado.</p>' : ""}
      <div class="linha-botoes">
        <button class="botao" id="escolher"><i data-icone="pasta"></i>Escolher pasta…</button>
        ${!D.pasta_e_padrao && D.pasta_padrao ? '<button class="botao" id="padrao">Voltar à pasta padrão</button>' : ""}
        <button class="botao fantasma" data-abrir="dados">Abrir no Explorer</button>
      </div>
      <p>Ao escolher uma pasta sem dados, o app copia os dados atuais para lá. Se a pasta já tiver um estudos.db (ex.: depois de formatar), o app abre esses dados.</p>
    </div>
    <div class="config-bloco">
      <h3>Inicialização</h3>
      <label class="alternar" style="color:var(--texto)"><input type="checkbox" id="iniciar" ${D.iniciar_com_windows ? "checked" : ""}><span class="trilho"></span>Iniciar junto com o Windows</label>
      <label class="alternar" style="color:var(--texto);margin-top:10px"><input type="checkbox" id="avisos-revisao" ${D.avisos_revisao ? "checked" : ""}><span class="trilho"></span>Avisar as revisões do dia</label>
      <p class="muito-suave">Uma notificação do Windows, sem som, quando o app abre no dia em que há revisão (ou alguma atrasada).</p>
    </div>
    <div class="config-bloco">
      <h3>Quadros</h3>
      <div class="linha-botoes" id="tema-quadros">
        <span style="color:var(--texto)">Tema:</span>
        <button class="botao ${Quadros.config.ler().tema === "claro" ? "primario" : ""}" data-tema="claro">Claro</button>
        <button class="botao ${Quadros.config.ler().tema === "escuro" ? "primario" : ""}" data-tema="escuro">Escuro</button>
      </div>
      <label class="alternar" style="color:var(--texto);margin-top:10px"><input type="checkbox" id="pdf-preto" ${Quadros.config.ler().pdfPreto ? "checked" : ""}><span class="trilho"></span>PDFs entram com fundo preto</label>
      <p class="muito-suave">Dá para trocar página por página no botão "Fundo preto" do quadro.</p>
      <label class="alternar" style="color:var(--texto);margin-top:10px"><input type="checkbox" id="caneta-pressao" ${Quadros.config.ler().pressao ? "checked" : ""}><span class="trilho"></span>Espessura da caneta muda com a pressão</label>
      <p class="muito-suave">Desligado: o traço tem sempre a mesma espessura.</p>
    </div>
    <div class="config-bloco">
      <h3>Atalhos do quadro</h3>
      <p>Clique numa tecla e aperte a nova. Se ela já for de outra ação, as duas trocam.</p>
      <div class="config-atalhos" id="atalhos-quadro"></div>
      <div class="linha-botoes"><button class="botao fantasma" id="atalhos-padrao">Voltar ao padrão</button></div>
    </div>
    <div class="config-bloco">
      <h3>Backup automático</h3>
      <p>Ao fechar o app, um backup é salvo em:</p>
      <div class="caminho">${esc(D.pasta_backups)}</div>
      <p class="muito-suave">Ficam os ${D.backups_mantidos} mais recentes.</p>
      <div class="linha-botoes">
        <button class="botao" id="backup-agora">Fazer backup agora</button>
        <button class="botao fantasma" data-abrir="backups">Abrir pasta de backups</button>
      </div>
    </div>
    <div class="config-bloco dica">
      <h3>Usando o Proton Drive (ou outra nuvem)</h3>
      <ul>
        <li>Escolha como pasta dos dados uma pasta dentro do Proton Drive.</li>
        <li>No Explorer, clique com o botão direito nessa pasta e marque "Disponível offline".</li>
        <li>Não abra o app em dois computadores ao mesmo tempo usando a mesma pasta.</li>
        <li>Depois de formatar: instale o Proton Drive, espere sincronizar e escolha a mesma pasta aqui.</li>
      </ul>
    </div>
    <p class="muito-suave" style="margin:10px 0 0;font-size:12px">Controle de Estudos ${esc(D.versao)}${D.com_cronograma ? " · com cronograma" : ""}</p>
    <div class="rodape-modal"><button class="botao primario" id="fechar">Fechar</button></div>`, { largo: true });
  $("#fechar", m).onclick = fecharModal;
  const trocar = async (padrao) => {
    try {
      const msg = await invoke("trocar_pasta", { padrao });
      if (msg) { await carregar(); avisar(msg); modalConfig(); }
    } catch (e) { avisar(String(e), true); }
  };
  $("#escolher", m).onclick = () => trocar(false);
  const pp = $("#padrao", m);
  if (pp) pp.onclick = () => trocar(true);
  $$("[data-abrir]", m).forEach((b) => (b.onclick = () => invoke("abrir_pasta", { qual: b.dataset.abrir }).catch((e) => avisar(String(e), true))));
  $("#iniciar", m).onchange = async (e) => {
    const r = await executar("definir_inicializacao", { ligar: e.target.checked });
    if (!r.ok) e.target.checked = !e.target.checked;
  };
  $$("#tema-quadros [data-tema]", m).forEach((b) => (b.onclick = () => {
    Quadros.config.definir("tema", b.dataset.tema);
    $$("#tema-quadros [data-tema]", m).forEach((x) => x.classList.toggle("primario", x === b));
  }));
  $("#pdf-preto", m).onchange = (e) => Quadros.config.definir("pdfPreto", e.target.checked);
  $("#caneta-pressao", m).onchange = (e) => Quadros.config.definir("pressao", e.target.checked);
  desenharAtalhosQuadro(m);
  $("#atalhos-padrao", m).onclick = () => {
    Quadros.atalhos.restaurar();
    desenharAtalhosQuadro(m);
    avisar("Atalhos do quadro voltaram ao padrão");
  };
  $("#avisos-revisao", m).onchange = async (e) => {
    const r = await executar("definir_preferencia", { chave: "avisos_revisao", valor: e.target.checked ? "ligado" : "desligado" });
    if (!r.ok) e.target.checked = !e.target.checked;
  };
  $("#backup-agora", m).onclick = async () => {
    try { avisar(await invoke("backup_agora")); } catch (e) { avisar(String(e), true); }
  };
}

/** Lista de atalhos do quadro em Configurações; um clique grava a próxima tecla apertada. */
function desenharAtalhosQuadro(m) {
  const caixa = $("#atalhos-quadro", m);
  caixa.innerHTML = Quadros.atalhos.lista().map((a) =>
    `<span>${esc(a.nome)}</span><button class="botao tecla-atalho" data-acao-tecla="${a.id}" title="Padrão: ${esc(a.padrao)}">${esc(a.tecla)}</button>`).join("");
  $$("[data-acao-tecla]", caixa).forEach((b) => (b.onclick = () => {
    if (b.classList.contains("gravando")) return;
    $$(".gravando", caixa).forEach((x) => x.click && x.dispatchEvent(new Event("cancelar")));
    const antes = b.textContent;
    b.classList.add("gravando");
    b.textContent = "Aperte…";
    const fim = () => {
      window.removeEventListener("keydown", tecla, true);
      b.removeEventListener("cancelar", fim);
      b.classList.remove("gravando");
    };
    const tecla = (e) => {
      if (["Shift", "Control", "Alt", "Meta", "CapsLock"].includes(e.key)) return;
      e.preventDefault();
      e.stopImmediatePropagation();
      fim();
      if (e.key === "Escape") { b.textContent = antes; return; }
      try {
        const outra = Quadros.atalhos.definir(b.dataset.acaoTecla, e.key);
        if (outra) avisar(`Trocou com "${outra.nome}", que agora usa ${outra.tecla}`);
      } catch (erro) {
        avisar(erro.message, true);
      }
      desenharAtalhosQuadro(m);
    };
    b.addEventListener("cancelar", () => { b.textContent = antes; fim(); });
    window.addEventListener("keydown", tecla, true);
  }));
}

// ======================================================================
// Início
// ======================================================================
preencherIcones();
carregar();

setInterval(() => {
  atualizarCronometro();
  // Virou o dia: recarrega para as revisões mudarem de grupo.
  if (D && iso(hoje()) !== D.hoje) carregar();
}, 1000);
