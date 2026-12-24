// Interface: o Grimório (construção) e a sala de teste.
const $ = s => document.querySelector(s);
const el = (h) => { const t = document.createElement('template'); t.innerHTML = h.trim(); return t.content.firstChild; };
const ICO = {};
const TECLAS = ['Clique esq.', 'Clique dir.', 'E', 'R'];
const CORES = { cristal: null, forma: '#ff98c5', gatilho: '#f7c576', glifo: '#78eddb' };
const FASES = [['Prólogo', 1, 7], ['Campanha', 2, 19], ['Final', 3, 37]];
const PADRAO = ['Dardo de Fogo', 'Onda de Gelo', 'Rajada', 'Um cristal, duas formas'].map(n => MODELOS.find(m => m.nome === n).pecas);

const est = { aba: 'grimorio', slot: 3, raio: 2, livro: PADRAO.map(p => ({ ...p })), peca: null, sobre: null, cursor: null, volta: [] };
try { const s = JSON.parse(localStorage.getItem('grimorio')); if (s && s.livro.length === 4) { est.livro = s.livro; est.raio = s.raio; } } catch { }
const guardar = () => { try { localStorage.setItem('grimorio', JSON.stringify({ livro: est.livro, raio: est.raio })); } catch { } };
const visiveis = p => Object.fromEntries(Object.entries(p).filter(([k]) => raioDe(k) <= est.raio));
const atual = () => visiveis(est.livro[est.slot]);
let feiticos = [];

async function fatiar() {
  const corta = async (src, cols, lins, nomes, tam) => {
    const i = new Image(); i.src = src; await i.decode();
    const w = i.width / cols, h = i.height / lins;
    nomes.forEach((n, k) => {
      if (!n) return;
      const c = document.createElement('canvas'); c.width = c.height = tam;
      const g = c.getContext('2d'); g.imageSmoothingQuality = 'high'; g.drawImage(i, (k % cols) * w, Math.floor(k / cols) * h, w, h, 0, 0, tam, tam); ICO[n] = c.toDataURL();
    });
  };
  await corta(ARQ['icones.webp'], 8, 4, ['rudeus', 'mine', , , 'martelo', 'escudo', , 'trocar', 'dardo', 'onda', , , 'livro', , , 'mira', , , , , , , , , 'fogo', 'agua', 'terra', 'ar', 'ricochete', 'ampliar'], 128);
  await corta(ARQ['simbolos.webp'], 4, 4, [, , , , 'dividir', 'eco', 'atravessar', 'acelerar'], 128);
  await corta(ARQ['runas.webp'], 4, 4, ['sopro', 'muro', , 'orbita', 'elo', 'tocar', 'acabar', 'pulso', 'rastro', 'guiar', 'vapor', 'magma', 'explosao', 'gelo', 'raizes', 'estilhacos'], 128);
  ICO.selo = 'data:image/svg+xml;utf8,' + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128" stroke-linejoin="round"><g stroke="#111b36" stroke-width="5"><ellipse cx="64" cy="82" rx="57" ry="30" fill="#c98f45"/><ellipse cx="64" cy="76" rx="57" ry="30" fill="#ffcf7f"/><ellipse cx="64" cy="76" rx="42" ry="20" fill="#5b2f63"/></g><ellipse cx="64" cy="76" rx="33" ry="14" fill="none" stroke="#ff9ccb" stroke-width="4"/><path d="M64 14L73 49L98 58L73 67L64 98L55 67L30 58L55 49Z" fill="#ff8cc4" stroke="#111b36" stroke-width="5"/><path d="M64 27L69 53L84 58L64 60Z" fill="#ffe3f1"/></svg>`);
}
const iconeDe = ef => ICO[ef] || ICO.livro;

// ---------- desenho do círculo ----------
const TAM = { 1: 82, 2: 55, 3: 40 };
const pos = (k, s) => { const [q, r] = ler(k); return [s * Math.sqrt(3) * (q + r / 2), s * 1.5 * r]; };
const hexa = (s, x = 0, y = 0) => Array.from({ length: 6 }, (_, i) => { const a = Math.PI / 6 + i * Math.PI / 3; return `${(x + s * Math.cos(a)).toFixed(1)},${(y + s * Math.sin(a)).toFixed(1)}`; }).join(' ');
const octo = s => Array.from({ length: 8 }, (_, i) => { const a = Math.PI / 8 + i * Math.PI / 4; return `${(s * Math.cos(a)).toFixed(1)},${(s * Math.sin(a)).toFixed(1)}`; }).join(' ');

function ficha(peca, s, no, mini) {
  const p = PECAS[peca], img = (n, t, x = 0, y = 0) => `<image href="${ICO[n]}" x="${x - t / 2}" y="${y - t / 2}" width="${t}" height="${t}"/>`;
  if (p.tipo === 'forma') {
    const ef = EFEITOS[no ? no.efeito : 'arcano'], arc = !no || no.efeito === 'arcano';
    return `<polygon points="${hexa(s * .84)}" fill="#0f1a2e" stroke="#0b1424" stroke-width="5"/><polygon points="${hexa(s * .82)}" fill="${ef.cor}" fill-opacity="${arc ? .14 : .26}" stroke="${ef.cor}" stroke-width="${mini ? 2 : 3}"/>`
      + img(peca, s * (mini ? 1.05 : .9), 0, mini ? 0 : -s * .13)
      + (arc ? '' : `<g transform="translate(${s * .46} ${-s * .47})"><circle r="${s * .3}" fill="#0f1a2e" stroke="${ef.cor}" stroke-width="2"/>${img(no.efeito, s * .46)}</g>`)
      + (mini ? '' : `<text class="nome" y="${s * .53}" fill="${ef.cor}" style="font-size:${s < 45 ? 10 : 11.5}px">${ef.nome}${no && no.nivel > 1 ? ' ' + 'I'.repeat(no.nivel) : ''}</text>`);
  }
  if (p.tipo === 'cristal') { const c = EFEITOS[peca].cor, r = s * .66; return `<path d="M0 ${-r}L${r * .86} 0L0 ${r}L${-r * .86} 0Z" fill="#0f1a2e" stroke="#0b1424" stroke-width="5"/><path d="M0 ${-r}L${r * .86} 0L0 ${r}L${-r * .86} 0Z" fill="${c}" fill-opacity=".22" stroke="${c}" stroke-width="2.5" stroke-linejoin="round"/>` + img(peca, s * .68); }
  if (p.tipo === 'gatilho') return `<circle r="${s * .57}" fill="#2c2532" stroke="#0b1424" stroke-width="6"/><circle r="${s * .57}" fill="none" stroke="#f7c576" stroke-width="2.5"/>` + img(peca, s * .82);
  return `<polygon points="${octo(s * .6)}" fill="#133039" stroke="#0b1424" stroke-width="6"/><polygon points="${octo(s * .6)}" fill="none" stroke="#78eddb" stroke-width="2.5"/>` + img(peca, s * .8);
}
function fios(c, pecas, s) {
  let h = '';
  const f = (a, b, cor, vivo) => { const [x1, y1] = pos(a, s), [x2, y2] = pos(b, s), d = `M${x1} ${y1}L${x2} ${y2}`; h += `<path class="fio" d="${d}" stroke="${cor}"/>` + (vivo ? `<path class="corrente" d="${d}" stroke="${cor}"/>` : ''); };
  for (const no of Object.values(c.nos)) {
    if (no.ordem === 0) f(FOCO, no.key, '#ff98c5', true);
    no.cristais.forEach(k => f(k, no.key, EFEITOS[pecas[k]].cor, no.ordem >= 0));
    no.glifos.forEach(k => f(k, no.key, '#78eddb', no.ordem >= 0));
    no.elos.forEach(e => { f(no.key, e.gatilho, '#f7c576', true); f(e.gatilho, e.filho, '#f7c576', true); });
  }
  return h;
}
let ultimas = {};
function desenharCirculo() {
  const pecas = atual(), c = feiticos[est.slot], s = TAM[est.raio], R = 231;
  const alvo = est.sobre, livre = alvo && alvo !== FOCO;
  let h = `<g class="gira" fill="none" stroke="#f7c576" opacity=".2"><circle r="${R}" stroke-width="1.5"/><circle r="${R - 8}" stroke-width=".8"/>${Array.from({ length: 36 }, (_, i) => `<path d="M0 ${-R + 8}V${-R + (i % 3 ? 4 : 0)}" transform="rotate(${i * 10})"/>`).join('')}</g>`;
  for (const k of casas(est.raio)) { const [x, y] = pos(k, s); if (k !== FOCO) h += `<polygon class="casa ${raioDe(k) === 1 ? 'dentro' : ''} ${k === alvo ? 'alvo' : ''}" data-k="${k}" points="${hexa(s * .95, x, y)}"/>`; }
  h += fios(c, pecas, s);
  h += `<g data-k="${FOCO}"><circle r="${s * .78}" fill="#3b2641" stroke="#ff98c5" stroke-width="3"/><image href="${ICO.mine}" x="${-s * .72}" y="${-s * .72}" width="${s * 1.44}" height="${s * 1.44}"/></g>`;
  for (const [k, p] of Object.entries(pecas)) {
    const [x, y] = pos(k, s);
    h += `<g transform="translate(${x} ${y})"><g class="ficha ${c.usados.has(k) ? '' : 'solta'} ${ultimas[k] === p ? '' : 'nasce'}" data-k="${k}" id="f${k.replace(',', '_')}">${ficha(p, s, c.nos[k])}</g></g>`;
  }
  if (livre && est.peca && !pecas[alvo]) { const [x, y] = pos(alvo, s), d = compilar({ ...pecas, [alvo]: est.peca }); h += `<g class="fantasma" transform="translate(${x} ${y})">${ficha(est.peca, s, d.nos[alvo])}</g>`; }
  for (const p of c.problemas) if (p.key !== FOCO) { const [x, y] = pos(p.key, s); h += `<polygon class="culpa" points="${hexa(s * .97, x, y)}"/>`; }
  $('#circulo').innerHTML = h;
  ultimas = { ...pecas };
}
function miniCirculo(pecas) {
  const s = 26, c = compilar(pecas); let h = '';
  for (const k of casas(2)) { const [x, y] = pos(k, s); h += `<polygon points="${hexa(s * .93, x, y)}" fill="#12233a" stroke="#26374f"/>`; }
  h += `<circle r="${s * .6}" fill="#ff98c5"/>`;
  for (const [k, p] of Object.entries(pecas)) { const [x, y] = pos(k, s); h += `<g transform="translate(${x} ${y})">${ficha(p, s, c.nos[k], true)}</g>`; }
  return `<svg viewBox="-64 -106 186 176" aria-hidden="true">${h}</svg>`;
}

function desenharTira() {
  const t = $('#tira'), c = feiticos[est.slot], pecas = atual(), k = est.sobre;
  let cls = '', a, b = '';
  if (k && k !== FOCO && pecas[k]) {
    const p = PECAS[pecas[k]], no = c.nos[k];
    a = no ? titulo(no) : p.nome;
    b = no && no.cristais.length > 1 && !no.briga ? `${no.cristais.map(x => PECAS[pecas[x]].nome).join(' + ')}. ${p.desc}` : p.desc;
    const av = [...c.problemas, ...c.avisos].find(x => x.key === k); if (av) { cls = c.problemas.includes(av) ? 'erro' : 'aviso'; a = av.texto; }
  } else if (k && k !== FOCO && est.peca) { const v = prever(pecas, k, est.peca); a = v.texto; b = PECAS[est.peca].desc; cls = v.ruim ? 'erro' : v.neutro ? 'aviso' : ''; }
  else if (est.info) { a = PECAS[est.info].nome; b = PECAS[est.info].desc; }
  else if (c.problemas.length) { cls = 'erro'; a = c.problemas[0].texto; }
  else if (c.avisos.length) { cls = 'aviso'; a = c.avisos[0].texto; }
  else if (est.peca) { a = `${PECAS[est.peca].nome} na mão`; b = PECAS[est.peca].desc; }
  else { a = 'O que encosta, liga.'; b = est.raio > 1 ? 'Forma encostada na Mine sai no clique. As outras esperam um gatilho.' : 'Encoste uma forma na Mine e cristais na forma.'; }
  t.className = cls; t.innerHTML = `<b>${a}</b>${b ? `<span>${b}</span>` : ''}`;
}

function cartao(i, sala) {
  const c = feiticos[i], n = c.raizes[0], ef = n && n.efeito;
  return `<button class="magia placa ${!sala && est.aba === 'grimorio' && i === est.slot ? 'on' : ''} ${c.valido ? '' : 'ruim'}" data-slot="${i}"><div class="par"><img src="${n ? ICO[n.forma] : ICO.livro}" alt="">${ef && ef !== 'arcano' ? `<img src="${iconeDe(ef)}" alt="">` : ''}</div><div><b>${TECLAS[i]}</b><span>${c.valido ? c.nome : 'Incompleta'}</span></div>${sala ? `<small>${c.mana}</small>` : ''}</button>`;
}
function topo() {
  $('#topo').innerHTML = `<button class="aba placa on"><img src="${ICO.mine}" alt="">Grimório</button><button class="aba placa" data-ir="sala"><img src="${ICO.mira}" alt="">Sala</button>` + [0, 1, 2, 3].map(i => cartao(i)).join('');
}

function leitura() {
  const c = feiticos[est.slot], pecas = atual(), vezes = c.mana ? Math.floor(100 / c.mana) : 0;
  $('#mana').innerHTML = `<b>${c.mana}</b> de mana <i class="${c.mana > LIMITE ? 'cheio' : ''}" style="--v:${Math.min(100, c.mana / LIMITE * 100)}%"></i> ${c.valido ? (vezes > 1 ? `${vezes} seguidas` : 'uma por vez') : `limite ${LIMITE}`}`;
  let h = ''; const efs = new Set();
  const anda = (n, nivel, quando) => {
    const p = PECAS[n.forma], ef = EFEITOS[n.efeito]; if (n.efeito !== 'arcano') efs.add(n.efeito);
    const gl = [...n.glifos].map(g => `<em>${PECAS[g].nome}:</em> ${GLIFO_EM[g][n.forma]}.`).join(' ');
    h += `<div class="passo" style="--n:${nivel}"><img src="${ICO[n.forma]}" alt=""><h4><small>${quando}</small>${titulo(n)}</h4><p>${p.desc} ${n.efeito === 'arcano' ? '' : `Em inimigos, ${ef.corpo}.`} ${gl}</p></div>`;
    n.elos.forEach(e => anda(e.filho, nivel + 1, QUANDO[e.tipo]));
  };
  c.raizes.forEach(n => anda(n, 0, 'No clique'));
  $('#passos').innerHTML = h || '<p style="color:var(--mudo)">O círculo está vazio.</p>';
  const cen = [...efs].flatMap(e => EFEITOS[e].cenario.map(t => [e, t])).slice(0, 6);
  $('#cenario').hidden = !cen.length;
  $('#cenario').innerHTML = cen.length ? '<b>No cenário</b>' + cen.map(([e, t]) => `<span><img src="${iconeDe(e)}" alt="">${t}</span>`).join('') : '';
}

function paleta() {
  const grupos = [['cristal', 'Cristais', 'o quê'], ['forma', 'Formas', 'como'], ['gatilho', 'Gatilhos', 'quando'], ['glifo', 'Glifos', 'quanto']];
  $('#paleta').innerHTML = grupos.map(([t, n, q]) => `<h3>${n}<small>${t === 'gatilho' && est.raio < 2 ? 'chegam na Campanha' : q}</small></h3><div class="${t === 'gatilho' && est.raio < 2 ? 'cedo' : ''}">${Object.entries(PECAS).filter(([, p]) => p.tipo === t).map(([id, p]) => `<button class="peca placa ${est.peca === id ? 'on' : ''}" data-peca="${id}" data-tipo="${t}" aria-pressed="${est.peca === id}"><img src="${ICO[id]}" alt="" draggable="false"><span>${p.nome}</span></button>`).join('')}</div>`).join('');
}
function fases() { $('#fase').innerHTML = FASES.map(([n, r, q]) => `<button class="${est.raio === r ? 'on' : ''}" data-raio="${r}" title="Círculo de ${q} casas"><b>${q}</b>${n}</button>`).join(''); }

function recompilar() { feiticos = est.livro.map(p => compilar(visiveis(p))); }
function tudo() { recompilar(); topo(); paleta(); fases(); desenharCirculo(); desenharTira(); leitura(); $('#bDesfazer').disabled = !est.volta.length; $('#bLimpar').disabled = !Object.keys(atual()).length; }
function mudar(f) {
  est.volta.push([est.slot, { ...est.livro[est.slot] }]); if (est.volta.length > 60) est.volta.shift();
  f(est.livro[est.slot]); guardar(); tudo(); bancada.recomecar();
}
const encaixar = (k, p) => k !== FOCO && est.livro[est.slot][k] !== p && mudar(b => { b[k] = p; });
const tirar = k => atual()[k] && mudar(b => { delete b[k]; });
const mover = (a, b) => a !== b && b !== FOCO && mudar(m => { const p = m[a], q = m[b]; delete m[a]; if (q) m[a] = q; m[b] = p; });
function desfazer() { const v = est.volta.pop(); if (!v) return; est.slot = v[0]; est.livro[v[0]] = v[1]; guardar(); tudo(); bancada.recomecar(); }
function escolher(slot) { est.slot = slot; ultimas = atual(); est.sobre = null; tudo(); bancada.recomecar(); }

// ---------- mouse e teclado do Grimório ----------
let puxa = null;
const casaEm = (x, y) => { const e = document.elementFromPoint(x, y), k = e && e.closest('#circulo [data-k]'); return k ? k.dataset.k : null; };
const escala = () => $('#quadro').getBoundingClientRect().width / 1280;
function ligarGrimorio() {
  addEventListener('pointerdown', e => {
    if (est.aba !== 'grimorio' || e.button) return;
    const t = e.target.closest('[data-peca]'), k = !t && casaEm(e.clientX, e.clientY);
    if (t) puxa = { peca: t.dataset.peca, x: e.clientX, y: e.clientY };
    else if (k && k !== FOCO) puxa = { de: k, peca: atual()[k], x: e.clientX, y: e.clientY };
  });
  addEventListener('pointermove', e => {
    if (est.aba !== 'grimorio') return;
    if (puxa && puxa.peca && !puxa.indo && Math.hypot(e.clientX - puxa.x, e.clientY - puxa.y) > 6) { puxa.indo = true; puxa.antes = est.peca; est.peca = puxa.peca; $('#arrasto').src = ICO[puxa.peca]; $('#arrasto').hidden = false; paleta(); }
    if (puxa && puxa.indo) { const q = $('#quadro').getBoundingClientRect(), s = escala(); $('#arrasto').style.left = (e.clientX - q.left) / s + 'px'; $('#arrasto').style.top = (e.clientY - q.top) / s + 'px'; }
    const k = casaEm(e.clientX, e.clientY), info = e.target.closest && e.target.closest('[data-peca]');
    const ni = info ? info.dataset.peca : null;
    if (k !== est.sobre || ni !== est.info) { est.sobre = k; est.info = ni; desenharCirculo(); desenharTira(); }
  });
  addEventListener('pointerup', e => {
    if (!puxa) return;
    const p = puxa, k = casaEm(e.clientX, e.clientY); puxa = null; $('#arrasto').hidden = true;
    if (p.indo) {
      est.peca = p.antes;
      if (p.de) { if (k) mover(p.de, k); else tirar(p.de); } else if (k) encaixar(k, p.peca);
      paleta(); desenharCirculo(); desenharTira(); return;
    }
    if (p.de) { if (k !== p.de) return; if (p.peca) { est.peca = est.peca === p.peca ? null : p.peca; paleta(); desenharCirculo(); desenharTira(); } else if (est.peca) encaixar(k, est.peca); }
    else { est.peca = est.peca === p.peca ? null : p.peca; paleta(); desenharTira(); }
  });
  addEventListener('contextmenu', e => { e.preventDefault(); if (est.aba === 'grimorio') { const k = casaEm(e.clientX, e.clientY); if (k) tirar(k); else { est.peca = null; paleta(); desenharTira(); } } });
  $('#fase').onclick = e => { const b = e.target.closest('[data-raio]'); if (b) { est.raio = +b.dataset.raio; guardar(); ultimas = {}; tudo(); bancada.recomecar(); } };
  $('#topo').onclick = e => { const b = e.target.closest('[data-slot]'); if (b) escolher(+b.dataset.slot); if (e.target.closest('[data-ir]')) ir('sala'); };
  $('#paleta').addEventListener('keydown', e => { const b = e.target.closest('[data-peca]'); if (b && e.key === 'Enter') { est.peca = b.dataset.peca; paleta(); desenharTira(); } });
  $('#bModelos').onclick = () => modelos(); $('#bDesfazer').onclick = desfazer; $('#bTestar').onclick = () => ir('sala');
  $('#bLimpar').onclick = () => mudar(b => { for (const k of Object.keys(b)) delete b[k]; });
  $('#modelos').onclick = e => { const b = e.target.closest('[data-m]'); if (!b) return; const m = MODELOS[b.dataset.m]; if (est.raio < 2 && Object.keys(m.pecas).some(k => raioDe(k) > est.raio)) est.raio = 2; mudar(p => { for (const k of Object.keys(p)) delete p[k]; Object.assign(p, m.pecas); }); modelos(false); };
}
function modelos(abre = $('#modelos').hidden) {
  const m = $('#modelos'); m.hidden = !abre;
  if (abre && !m.children.length) m.innerHTML = MODELOS.map((x, i) => `<button class="placa" data-m="${i}">${miniCirculo(x.pecas)}<div><b>${x.nome}</b><span>${x.nota}</span></div></button>`).join('');
}
function teclaGrimorio(e) {
  const k = e.key.toLowerCase(), lista = Object.keys(PECAS);
  if (k === 'z' && (e.ctrlKey || e.metaKey) || k === 'u') return desfazer();
  if (e.ctrlKey || e.metaKey) return;
  if (k === 'escape') { if (!$('#modelos').hidden) return modelos(false); est.peca = null; paleta(); return desenharTira(); }
  if ('1234'.includes(k)) return escolher(+k - 1);
  if (k === 'm') return modelos();
  if (k === 't' || k === 'tab') return ir('sala');
  if (k === 'q' || k === 'e') { const i = lista.indexOf(est.peca); est.peca = lista[(i + (k === 'e' ? 1 : lista.length - (i < 0 ? 0 : 1))) % lista.length]; paleta(); desenharCirculo(); return desenharTira(); }
  const passo = { a: [-1, 0], arrowleft: [-1, 0], d: [1, 0], arrowright: [1, 0], w: [0, -1], arrowup: [0, -1], s: [0, 1], arrowdown: [0, 1] }[k];
  if (passo) {
    const de = est.sobre || FOCO, [x, y] = pos(de, 1); let m = null, md = 9;
    for (const c of casas(est.raio)) { const [a, b] = pos(c, 1), dx = a - x, dy = b - y; if (c === de) continue; const f = dx * passo[0] + dy * passo[1], l = Math.abs(dx * passo[1]) + Math.abs(dy * passo[0]); if (f < .5) continue; const d = f + l * 1.6 + (a > x ? -.01 : 0); if (d < md) { md = d; m = c; } }
    if (m) { est.sobre = m; desenharCirculo(); desenharTira(); } return;
  }
  if (k === ' ' && est.sobre && est.peca) return encaixar(est.sobre, est.peca);
  if ((k === 'x' || k === 'delete') && est.sobre) return tirar(est.sobre);
}
function acenderNo(k) { const g = document.getElementById('f' + k.replace(',', '_')); if (!g) return; g.classList.remove('acende', 'nasce'); void g.getBoundingClientRect(); g.classList.add('acende'); }

// ---------- bancada ----------
const bancada = {
  iniciar() { this.m = new Mundo(BANCADA); this.v = new Vista(this.m, { altura: 8.7, giro: -.28, foco: [5.5, 3.9], fundo: 0x0d1b2f, rotulos: $('#rotBancada'), lado: -1 }); this.recomecar(); },
  recomecar() { if (!this.v) return; this.m = new Mundo(BANCADA); this.v.religar(this.m); this.lancou = false; this.calmo = 0; this.acc = 0; $('#rotBancada').textContent = ''; },
  quadro(dt) {
    const c = feiticos[est.slot], m = this.m;
    this.acc = Math.min(.1, this.acc + dt);
    while (this.acc >= PASSO) { this.acc -= PASSO; m.passo(); }
    if (!this.lancou && m.t > .7) { this.lancou = true; if (c.valido) { const [x, z] = miraBancada(c, m); m.conjurar(c, m.mine, x, z); this.v.lancou = 1; } }
    if (this.lancou) { const quieto = !m.formas.length && !m.fila.length && !m.casas.some(c => c.fogo > 0) && m.corpos.every(b => Math.hypot(b.vx, b.vz) < .5 && !b.queda); this.calmo = quieto ? this.calmo + dt : 0; if (this.calmo > 1.5 || m.t > 9) return this.recomecar(); }
    const r = $('#bancada'); this.v.quadro(dt, render, r.clientWidth, r.clientHeight, acenderNo);
  },
};

// ---------- sala ----------
const OBJ = [
  ['Atravesse o rio', 'Congele a água e passe antes que derreta. Raízes, Terra e Magma também dão passagem.'],
  ['Abra o caminho', 'Raízes queimam e o fogo se espalha. A rocha rachada dos lados quebra com Explosão, Estilhaços ou martelo.'],
  ['Leve Rudeus até a placa', 'Mande Rudeus para a beira com Q, fique atrás dele e sopre Ar. Se ele erguer o escudo, não sai do lugar.'],
  ['Acenda o braseiro', 'A cachoeira apaga todo fogo que passa. Volte ao Grimório e leve o fogo dentro de outra forma.'],
  ['Sala concluída', 'Continue experimentando ou aperte Backspace para recomeçar.'],
];
const sala = {
  iniciar() { this.recomecar(true); },
  recomecar(nova) {
    this.m = new Mundo(SALA); this.quem = this.m.mine; this.ordem = null; this.etapa = 0; this.acc = 0; this.espera = 0; this.plano = [];
    if (nova) this.v = new Vista(this.m, { altura: 10.6, giro: .42, rotulos: $('#rotSala') });
    else { this.v.trocar(this.m); }
    this.hud(true);
  },
  teclas: new Set(), mouse: [0, .3], botoes: new Set(),
  lancar(i) {
    const c = feiticos[i], m = this.m;
    if (this.quem !== m.mine || m.mine.queda > 0 || this.espera > 0) return;
    if (!c.valido) return this.avisar('Esta magia está incompleta. Abra o Grimório com Tab.');
    if (m.mana < c.mana) return this.avisar('Sem mana');
    m.mana -= c.mana; this.espera = .34; this.v.lancou = 1; m.conjurar(c, m.mine, ...this.mira);
    const b = $('#barra').querySelector(`[data-slot="${i}"]`); b.classList.add('usou'); setTimeout(() => b.classList.remove('usou'), 160);
  },
  apertar(b) { if (this.quem === this.m.mine) { if (b !== 1) this.lancar(b ? 1 : 0); } else if (!b && !this.botoes.has(2)) this.m.martelo(this.quem); },
  avisar(t) { const a = $('#aviso'); a.textContent = t; a.classList.add('on'); clearTimeout(this.ta); this.ta = setTimeout(() => a.classList.remove('on'), 2200); },
  trocarHeroi() { const m = this.m; this.quem.ix = this.quem.iz = 0; this.quem.escudo = false; this.quem = this.quem === m.mine ? m.rudeus : m.mine; this.ordem = this.quem === m.mine ? [m.rudeus.x, m.rudeus.z] : null; this.hud(true); },
  mandar() { if (this.quem !== this.m.mine) return; this.ordem = this.ordem ? null : [...this.mira]; this.plano = []; this.avisar(this.ordem ? 'Rudeus vai até a mira e espera' : 'Rudeus volta a seguir'); this.hud(true); },
  ia(dt) {
    const m = this.m, r = m.rudeus; if (this.quem !== m.mine) { m.mine.ix = m.mine.iz = 0; return; }
    r.ix = r.iz = 0; if (r.queda > 0) return;
    if (r.noAr) { if (this.ordem) this.ordem = [r.x, r.z]; return; } // lançado: espera onde cair
    const [x, z] = this.ordem || [m.mine.x, m.mine.z], d = Math.hypot(x - r.x, z - r.z), perto = this.ordem ? .2 : 1.7;
    if (d < perto) { if (this.ordem) { r.dx += (m.mine.x - r.x) * .02; r.dz += (m.mine.z - r.z) * .02; } return; }
    this.tp = (this.tp || 0) - dt; if (this.tp <= 0) { this.tp = .2; this.plano = m.rota(r, x, z); }
    let p = this.plano[0]; if (p && Math.hypot(p.x - r.x, p.z - r.z) < .22) { this.plano.shift(); p = this.plano[0]; }
    let tx, tz; if (p) [tx, tz] = [p.x, p.z]; else if (this.ordem && m.andavel(m.em(x, z)) && d < 1.2) [tx, tz] = [x, z]; else return;
    const l = Math.hypot(tx - r.x, tz - r.z) || 1; r.ix = (tx - r.x) / l; r.iz = (tz - r.z) / l; r.dx = r.ix; r.dz = r.iz;
  },
  quadro(dt) {
    const m = this.m, q = this.quem, k = this.teclas;
    this.espera -= dt;
    const t = $('#tela'), v = this.v;
    if (v.w) this.mira = v.noChao(this.mouse[0], this.mouse[1]); else this.mira = [q.x, q.z - 2];
    const ex = (k.has('d') || k.has('arrowright') ? 1 : 0) - (k.has('a') || k.has('arrowleft') ? 1 : 0), ey = (k.has('w') || k.has('arrowup') ? 1 : 0) - (k.has('s') || k.has('arrowdown') ? 1 : 0);
    [q.ix, q.iz] = ex || ey ? v.relativo(ex, ey) : [0, 0];
    const dx = this.mira[0] - q.x, dz = this.mira[1] - q.z, l = Math.hypot(dx, dz) || 1; if (l > .3) { q.dx = dx / l; q.dz = dz / l; }
    if (q !== m.mine) q.escudo = this.botoes.has(2);
    for (const b of this.botoes) this.apertar(b);
    this.ia(dt);
    this.acc = Math.min(.1, this.acc + dt); while (this.acc >= PASSO) { this.acc -= PASSO; m.passo(); }
    const a = m.mine, br = m.casas.find(c => c.b === 'B').aceso;
    const et = br ? 4 : a.z < 11 ? 3 : a.z < 17 ? (m.ponte ? 3 : 2) : a.z < 22 ? 1 : 0;
    if (et > this.etapa) { this.etapa = et; this.avisar(et === 4 ? 'O braseiro acendeu' : 'Passagem aberta'); this.hud(true); if (et === 4) this.festa = 3; }
    if (this.festa > 0) { this.festa -= dt; if (Math.random() < .3) v.estouro(1.5 + Math.random() * 8, 1.5 + Math.random() * 2, 1 + Math.random() * 6, ['#ff5626', '#369fff', '#8ce440', '#f7c576', '#ff98c5'][Math.random() * 5 | 0], 16, { v: 2.4, vy: 2, g: -4, vida: .9, s: .11 }); }
    this.hud();
    v.quadro(dt, render, t.clientWidth, t.clientHeight);
  },
  hud(tudo) {
    const m = this.m, mine = this.quem === m.mine;
    if (tudo) {
      $('#cMine').innerHTML = `<img src="${ICO.mine}" alt=""><div><b>Mine</b><p id="tMana"></p><i id="bMana"></i></div>`;
      $('#cRudeus').innerHTML = `<img src="${ICO.rudeus}" alt=""><div><b>Rudeus</b><p id="tRud"></p></div>`;
      $('#cMine').classList.toggle('ativo', mine); $('#cRudeus').classList.toggle('ativo', !mine);
      const [n, d] = OBJ[this.etapa]; $('#objetivo').innerHTML = `<small>${this.etapa < 4 ? `Desafio ${this.etapa + 1} de 4` : 'Fim'}</small><h2>${n}</h2><p>${d}</p>`;
      const meio = mine ? [0, 1, 2, 3].map(i => cartao(i, true)).join('') : `<div class="magia placa"><div class="par"><img src="${ICO.martelo}" alt=""></div><div><b>Clique esq.</b><span>Martelo</span></div></div><div class="magia placa"><div class="par"><img src="${ICO.escudo}" alt=""></div><div><b>Clique dir.</b><span>Escudo, ancora contra o vento</span></div></div>`;
      $('#barra').innerHTML = `<div class="placa teclas"><b>WASD</b>Mover<b>Mouse</b>Mirar</div>${meio}<div class="placa teclas"><b>Q</b>${this.ordem ? 'Rudeus, venha' : 'Rudeus, vá ali'}<b>F</b>Trocar herói</div><button class="placa teclas" data-ir="1"><b>Tab</b>Grimório<b>Backspace</b>Recomeçar</button>`;
    }
    $('#tMana').textContent = `Mana ${Math.floor(m.mana)}`; $('#bMana').style.setProperty('--v', m.mana + '%');
    const r = m.rudeus; $('#tRud').innerHTML = (mine ? (this.ordem ? 'Esperando na posição' : 'Seguindo Mine') : 'Você está no controle') + '<br>' + (r.infusao ? `<span style="color:${EFEITOS[r.infusao].cor}">Martelo de ${EFEITOS[r.infusao].nome}</span>` : 'Martelo comum');
    if (mine) for (const b of $('#barra').querySelectorAll('[data-slot]')) b.classList.toggle('sem', m.mana < feiticos[b.dataset.slot].mana);
  },
};
function ligarSala() {
  const t = $('#sala');
  t.addEventListener('pointermove', e => { const q = $('#tela').getBoundingClientRect(); sala.mouse = [(e.clientX - q.left) / q.width * 2 - 1, 1 - (e.clientY - q.top) / q.height * 2]; });
  t.addEventListener('pointerdown', e => { const s = e.target.closest('[data-slot]'); if (s) return sala.lancar(+s.dataset.slot); if (e.target.closest('[data-ir]')) return ir('grimorio'); if (e.target.closest('#tela, .rotulos')) { sala.botoes.add(e.button); sala.apertar(e.button); } });
  addEventListener('pointerup', e => sala.botoes.delete(e.button)); addEventListener('blur', () => { sala.teclas.clear(); sala.botoes.clear(); });
}
function ir(aba) {
  if (!sala.v) return;
  est.aba = aba; $('#grimorio').hidden = aba !== 'grimorio'; $('#sala').hidden = aba !== 'sala'; sala.teclas.clear(); sala.botoes.clear(); puxa = null; modelos(false);
  recompilar(); if (aba === 'sala') sala.hud(true); else { ultimas = atual(); tudo(); bancada.recomecar(); }
  (aba === 'sala' ? $('#tela') : $('#bancada')).append(render.domElement); medir();
  if (document.activeElement) document.activeElement.blur();
}

// ---------- laço ----------
let render;
function medir() {
  const s = Math.min(innerWidth / 1280, innerHeight / 720), q = $('#quadro'); q.style.transform = `scale(${s}) translate(-50%, -50%)`;
  if (!render) return;
  const p = est.aba === 'sala' ? $('#tela') : $('#bancada'); render.setPixelRatio(1);
  const d = Math.min(1.5, devicePixelRatio || 1) * s; render.setSize(Math.max(2, Math.round(p.clientWidth * d)), Math.max(2, Math.round(p.clientHeight * d)), false);
}
async function comecar() {
  await fatiar();
  recompilar(); ligarGrimorio(); medir(); tudo(); // o menu funciona mesmo sem 3D
  try {
    render = new T.WebGLRenderer({ antialias: true, powerPreference: 'high-performance' });
  } catch {
    $('#bancada small').textContent = 'Este visualizador não tem WebGL. Abra o arquivo no navegador para ver a prévia e a sala.';
    addEventListener('resize', medir); addEventListener('keydown', e => { if (e.key === 'Tab' || e.key === ' ') e.preventDefault(); teclaGrimorio(e); });
    return;
  }
  render.shadowMap.enabled = true; render.shadowMap.type = T.PCFShadowMap;
  await carregarTexturas(Object.fromEntries(Object.entries(ARQ).filter(([k]) => k.startsWith('t_')).map(([k, v]) => [k.slice(2, -5), v])));
  bancada.iniciar(); sala.iniciar(); ligarSala();
  addEventListener('resize', medir);
  addEventListener('keydown', e => {
    if (e.key === 'Tab' || e.key === ' ' || e.key.startsWith('Arrow') || e.key === 'Backspace') e.preventDefault();
    if (est.aba === 'grimorio') return teclaGrimorio(e);
    const k = e.key.toLowerCase(); if (e.repeat && !['e', 'r'].includes(k)) return; sala.teclas.add(k);
    if (k === 'tab') ir('grimorio'); if (k === 'e') sala.lancar(2); if (k === 'r' && !e.ctrlKey) sala.lancar(3); if (k === 'q') sala.mandar(); if (k === 'f') sala.trocarHeroi(); if (k === 'backspace') sala.recomecar();
  });
  addEventListener('keyup', e => sala.teclas.delete(e.key.toLowerCase()));
  ir(location.hash === '#sala' ? 'sala' : 'grimorio');
  let antes = performance.now();
  const laco = agora => { const dt = Math.min(.05, (agora - antes) / 1000); antes = agora; (est.aba === 'sala' ? sala : bancada).quadro(dt); requestAnimationFrame(laco); };
  requestAnimationFrame(laco);
}
comecar();
