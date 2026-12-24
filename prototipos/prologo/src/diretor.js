// O diretor: conversas, lutas, itens e o roteiro de cada sala. Cada roteiro é uma função geradora: `yield condição` espera a condição valer.
const NOMES = { R: ['Rudeus', 'r_rudeus.webp', '#f7c576'], M: ['Mine', 'r_mine.webp', '#ff98c5'], C: ['Caldeira', 'r_caldeira.webp', '#ff8a5c'] };
const LETRAS_POR_S = 46;

const PRO = {
  n: 0, chaveSala: '', cena: false, parado: true, marca: null, ultimaLeva: false, tem: { oficina: false, grimorio: false }, segredos: new Set(), jaDisse: new Set(), rotas: [], falas: [], fala: null, tempo: 0, quedas: 0, musica: null,

  // ---------- roteiro ----------
  get m() { return sala.m; },
  junto(g) { const it = typeof g === 'function' ? g() : g; this.rotas.push({ it, ate: null }); },
  passoRotas(dt) {
    this.dt = dt; for (const r of this.rotas.slice()) { if (r.ate && !r.ate()) continue; const n = r.it.next(); if (n.done) this.rotas.splice(this.rotas.indexOf(r), 1); else { const v = n.value; r.ate = typeof v === 'number' ? this.relogio(v) : v; } }
  },
  relogio(s) { let t = 0; return () => (t += this.dt) >= s; },

  // ---------- conversa ----------
  /** 'R: texto', 'M: texto'. Cada conversa tem um nome e só acontece uma vez. */
  dizer(id, ...linhas) { if (this.jaDisse.has(id)) return; this.jaDisse.add(id); for (const l of linhas) this.falas.push({ q: l[0], t: l.slice(3) }); },
  /** Fala urgente: corta a conversa que estiver no ar. */
  grita(id, ...linhas) { if (this.jaDisse.has(id)) return; this.falas = []; this.fala = null; this.dizer(id, ...linhas); },
  calou() { return () => !this.fala && !this.falas.length; },
  /** Conversa que vai ficando mais clara se a dupla demora. Para assim que `feito` valer. */
  *pista(id, feito, ...degraus) {
    let t = 0; for (const [seg, ...linhas] of degraus) { while (t < seg) { if (feito()) return; yield () => { if (!this.fala && !this.falas.length && !this.m.vivos().length) t += this.dt; return feito() || t >= seg; }; } if (feito()) return; this.dizer(`${id}-${seg}`, ...linhas); }
  },
  passoFala(dt) {
    const c = $('#conversa'); if (!this.fala) { const f = this.falas.shift(); if (!f) { if (c.classList.contains('on')) c.classList.remove('on'); return; } const [nome, foto, cor] = NOMES[f.q]; this.fala = { ...f, i: 0, resta: Math.max(1.5, .7 + f.t.split(' ').length * .3) }; c.classList.add('on'); c.classList.toggle('dela', f.q === 'M'); c.style.setProperty('--c', cor); c.querySelector('img').src = ARQ[foto]; c.querySelector('b').textContent = nome; c.classList.remove('nova'); void c.offsetWidth; c.classList.add('nova'); }
    const f = this.fala, antes = Math.floor(f.i); f.i = Math.min(f.t.length, f.i + dt * LETRAS_POR_S); if (Math.floor(f.i / 4) !== Math.floor(antes / 4) && f.i < f.t.length) SOM.tocar('fala', .16, f.q === 'M' ? 1.35 : f.q === 'C' ? .5 : .9, .03); const s = f.t.slice(0, Math.floor(f.i)); const p = c.querySelector('p'); if (p.textContent !== s) p.textContent = s; if (f.i >= f.t.length && (f.resta -= dt * (this.falas.length ? 1.15 : 1)) <= 0) this.fala = null;
  },
  pularFala() { const f = this.fala; if (!f) return false; if (f.i < f.t.length) f.i = f.t.length; else this.fala = null; return true; },

  // ---------- luta ----------
  /** Levas: [[tipo, quantos], ...]. A próxima entra quando sobram dois. Se a dupla cair, a luta recomeça. */
  *luta(levas, marcas, { nome } = {}) {
    const m = this.m; let i = 0; const pontos = marcas.flatMap(k => m.marcas[k] || []), chama = l => { let n = 0; for (const [mob, q] of l) for (let k = 0; k < q; k++) { const p = pontos[n % pontos.length]; m.filaMobs.push({ t: n * .06, mob, x: p.x, z: p.z }); n++; } };
    this.refazer = () => { i = 0; this.ultimaLeva = levas.length === 1; chama(levas[0]); }; this.refazer(); if (nome) SOM.tocar('aviso', .5, .8);
    yield () => { const n = m.vivos().length + m.filaMobs.length; if (i < levas.length - 1) { if (n <= 2) { chama(levas[++i]); this.ultimaLeva = i === levas.length - 1; } return false; } return !n; };
    this.refazer = null; this.ultimaLeva = false; m.ev('ondaVencida', {}); this.ganhou();
  },
  /** Inimigos que já estão na sala, dormindo ou de guarda. */
  *guarda(turma, grupos, marcas, extra = {}) {
    const m = this.m; const nasce = dorme => { let n = 0; for (const [mob, q] of grupos) for (let k = 0; k < q; k++) { const L = marcas.flatMap(t => m.marcas[t]), p = L[n % L.length], a = n * 2.4, r = n < L.length ? 0 : .9; m.criarMob(mob, p.x + Math.cos(a) * r, p.z + Math.sin(a) * r, { nasce: 0, dorme: dorme ? turma : 0, turma, ang: Math.PI, ...extra }); n++; } }; nasce(true);
    const todos = () => m.mobs.filter(b => b.turma === turma && !b.morto); this.guardas = [...(this.guardas || []), { turma, nasce, todos }]; yield () => !todos().length && m.t > .5; this.guardas = this.guardas.filter(g => g.turma !== turma);
  },
  ganhou() { const m = this.m; for (const h of m.herois) h.vida = Math.min(h.vidaMax, h.vida + 35); HUD.ultimo = HUD.uso = -99; },
  caiuTudo() {
    this.quedas++; const m = this.m; if (this.aoCair) return this.aoCair(); this.cortina(() => {
      for (const b of m.mobs) if (b.mob !== 'barril' && !b.parte) b.morto = 1; m.filaMobs = []; m.tiros = []; m.avisos = []; for (const o of m.maqs.slice()) if (o.fase !== 'dormindo') m.recolher(o, true);
      const p = this.volta || m.marcaInicio; m.herois.forEach((h, i) => Object.assign(h, { vida: 100, caiu: 0, x: p.x + (i ? 1 : -1) * .8, z: p.z, sx: p.x, sz: p.z, vx: 0, vz: 0, queda: 0, monta: null })); sala.cds = [0, 0, 0, 0];
      for (const g of this.guardas || []) g.nasce(false); if (this.refazer) this.refazer(); if (m.chefe && !m.chefe.fim && m.chefe.recomecar) m.chefe.recomecar();
    });
  },

  // ---------- itens ----------
  item(p, id, n = 1, dx = 0, extra = {}) { const o = { x: p.x + dx, z: p.z, id, itens: { [id]: n }, t: 0, ...extra }; this.m.itens.push(o); return o; },
  bau(p, itens, extra = {}) { const o = { x: p.x, z: p.z, bau: true, itens, t: 1, ...extra }; this.m.itens.push(o); return o; },
  pego(o) { return () => !this.m.itens.includes(o); },
  pegar(o) {
    for (const [id, n] of Object.entries(o.itens)) { ESTOQUE.tem[id] = semLimite(id) ? 1 : temDe(id) + n; this.achou(id, n); if (PARTES[id]) this.novaObra = true; else this.novaMagia = true; }
    SOM.tocar('fragmento', .6, .9); SOM.tocar('confirmar', .5, 1.1); if (o.segredo) { this.segredos.add(o.segredo); SOM.tocar('janela', .5, 1.2); } if (o.ao) o.ao(); reler(); recompilar();
  },
  achou(id, n) { const d = document.createElement('div'), P = PARTES[id] || PECAS[id]; d.className = 'achado'; d.innerHTML = `<img src="${PARTES[id] ? ICO['p_' + id] : ICO[id]}" alt=""><b>${P.nome}${n > 1 ? ` <i>×${n}</i>` : ''}</b>`; $('#achados').append(d); setTimeout(() => d.classList.add('sai'), 3400); setTimeout(() => d.remove(), 3900); },

  // ---------- tela ----------
  cortina(f, seg = .4) { const c = $('#cortina'); if (this.fechando) return; this.fechando = true; c.style.transitionDuration = seg + 's'; c.classList.add('on'); setTimeout(() => { f(); setTimeout(() => { c.classList.remove('on'); this.fechando = false; }, 90); }, seg * 1000 + 30); },
  faixas(liga) { this.cena = liga; $('#faixas').classList.toggle('on', liga); if (liga) { sala.mao = null; sala.botoes.clear(); } },
  olhar(p, seg) { this.foco = p; if (seg) this.junto(function* () { yield seg; if (PRO.foco === p) PRO.foco = null; }); },

  // ---------- o que a HUD pergunta ----------
  dicas: ({ tec, rato, acao, ic, ESPACO }) => ({
    andar: { vezes: 1, seg: 7, h: () => `<span class="wasd">${tec('W')}${tec('A')}${tec('S')}${tec('D')}</span>` + acao(ic('i_trocar'), tec('F'), 'Trocar de herói') },
    pedir: { vezes: 3, seg: 7, em: 'M', h: () => acao(ICO.mira, tec('Z'), 'Mine lança na mira') },
    lancar: { vezes: 3, seg: 7, em: 'M', h: () => acao(ICO.mira, rato(0), 'Lançar') },
    oficina: { vezes: 9, seg: 60, h: () => acao(ic('i_oficina'), tec('Tab'), 'Oficina') }, grimorio: { vezes: 9, seg: 60, h: () => acao(ICO.livro, tec('Tab'), 'Grimório') },
    escudo: { vezes: 2, seg: 6, h: () => acao(ICO.escudo, rato(1), 'Escudo') }, dirigir: { vezes: 2, seg: 7, h: () => `<span class="wasd">${tec('W')}${tec('A')}${tec('S')}${tec('D')}</span>` + acao(ic('i_sair'), tec('E'), 'Descer') },
    fuga: { vezes: 9, seg: 7, em: 'M', h: () => `<span class="wasd duas">${tec('A')}${tec('D')}</span>` + acao(ICO.mira, rato(0), 'Mine atira') },
  }),
  chave() { return this.chaveSala; },
  /** A fuga não tem título: ele cobriria a Caldeira. */
  titulo() { const s = SALAS[this.n]; if (s && !s.fuga) HUD.titulo({ sobre: s.sobre || '', nome: s.nome }); },
  ensinaMontar() { return this.esperaMontar && !sala.m.maqs.length; },
  marcadores(seta, tecla) {
    const m = sala.m; if (this.marca && !m.vivos().length) seta(this.marca.x, this.marca.y ?? .4, this.marca.z); const q = m.mine;
    if (sala.mine && !q.caiu) { const o = q.monta || sala.maqPerto(); if (o && !m.fuga && m.banco(o, 'carona') && Math.hypot(o.x - q.x, o.z - q.z) - o.raio < 1.8) tecla(o.x, 2.5, o.z, 'C', q.monta ? 'i_sair' : 'i_volante'); }
    if (m.chefe && m.chefe.modo === 'presa' && !m.chefe.fim) { const o = m.chefe.braco; seta(o.x, 1.9, o.z, '#9ff6ff'); }
  },
  /** Só as casas que existem: máquinas depois da Oficina, magias que têm alguma coisa dentro. */
  vagas(el) { el.R.classList.toggle('sem-obra', !this.tem.oficina); lidas.forEach((q, i) => el.R.querySelector(`[data-obra="${i}"]`).classList.toggle('vazia', !q.valido)); feiticos.forEach((c, i) => el.M.querySelector(`[data-slot="${i}"]`).classList.toggle('vazia', !c.valido)); },
  verTudo(el, H, { tec, rato }) {
    el.hud.classList.toggle('ver', H.ver); if (!H.ver) { H.tudo = ''; return; } const mine = sala.mine, q = sala.quem, m = sala.m, sobe = !!q.monta, id = [mine, sobe, this.tem.oficina, this.tem.grimorio, !!m.fuga].join(); if (id === H.tudo) return; H.tudo = id;
    const anda = tec('W') + tec('A') + tec('S') + tec('D'), pede = [tec('Z') + tec('X') + tec('C') + tec('V'), 'Mine lança na mira'], L = m.fuga ? [[tec('A') + tec('D'), 'Desviar'], [rato(0) + rato(1), 'Mine lança']] : sobe && !mine ? [[anda, 'Dirigir'], [tec('E'), 'Descer'], ...(sala.caronaAtira() ? [[rato(0) + rato(1), 'Mine lança']] : [pede])] : mine ? [[anda, 'Andar'], [rato(0) + rato(1) + tec('E') + tec('R'), 'Magias'], [tec('Espaço'), 'Esquiva'], [tec('C'), 'Subir de carona']] : [[anda, 'Andar'], [rato(0), 'Martelo'], [rato(1), 'Escudo'], [tec('Espaço'), 'Esquiva'], pede];
    if (!m.fuga) { if (this.tem.oficina) L.push(...(sobe ? [] : [[tec('1') + tec('2') + tec('3') + tec('4'), 'Segurar e soltar: chamar máquina'], ...(mine ? [] : [[tec('E'), 'Subir na máquina']])]), [tec('G'), 'Recolher máquina']); L.push([tec('F'), 'Trocar de herói']); if (this.tem.oficina && !mine || this.tem.grimorio && mine) L.push([tec('Tab'), mine ? 'Grimório' : 'Oficina']); }
    el.tudo.innerHTML = `<div class="teclado"><h3>${mine ? 'Mine' : 'Rudeus'}</h3>${[...L, [tec('Enter'), 'Passar a fala'], [tec('L'), 'Salas'], [tec('M'), 'Som']].map(([a, b]) => `<span>${a}</span><span>${b}</span>`).join('')}</div>`;
  },
};
