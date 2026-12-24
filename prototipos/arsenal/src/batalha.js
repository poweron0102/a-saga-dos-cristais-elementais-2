// A briga: inimigos com massa, máquinas como corpos rígidos no plano e a magia da Mine agindo nos dois.
// Letras a mais no mapa: ^ parede com espetos, E barril, s nascedouro.
const U = .62, GRAV = 24;
const rodar = (x, z, a) => { const c = Math.cos(a), s = Math.sin(a); return [x * c + z * s, -x * s + z * c]; };
const angDe = (dx, dz) => Math.atan2(-dx, -dz);
const difAng = (a, b) => Math.atan2(Math.sin(a - b), Math.cos(a - b));
const limita = (v, a, b) => Math.max(a, Math.min(b, v));

const MOBS = {
  automato: { nome: 'Autômato', vida: 72, massa: 1, vel: 2.4, r: .34, alt: 1.05, dano: 12, quebra: 15, ritmo: 1, prep: .3 },
  rato: { nome: 'Rato de corda', vida: 16, massa: .35, vel: 3.8, r: .22, alt: .5, dano: 3, quebra: 6, ritmo: .7, prep: .12 },
  escudeiro: { nome: 'Escudeiro', vida: 95, massa: 1.5, vel: 1.75, r: .38, alt: 1.15, dano: 12, quebra: 22, ritmo: 1.4, prep: .42, escudo: 90 },
  lancador: { nome: 'Lançador', vida: 58, massa: .9, vel: 2, r: .32, alt: 1.2, dano: 12, quebra: 26, ritmo: 2.4, prep: .55, longe: 8.5 },
  vespa: { nome: 'Vespa', vida: 36, massa: .3, vel: 3.1, r: .3, alt: .5, dano: 7, quebra: 16, ritmo: 1.8, prep: .35, voa: 1.25 },
  bomba: { nome: 'Pavio curto', vida: 52, massa: 1.1, vel: 3.5, r: .34, alt: 1.1, dano: 26, quebra: 78, ritmo: 9, prep: .55 },
  golem: { nome: 'Golem', vida: 640, massa: 5, vel: 1.2, r: .68, alt: 1.75, dano: 30, quebra: 34, ritmo: 2.6, prep: .85, pedra: true },
  barril: { nome: 'Barril', vida: 6, massa: .8, vel: 0, r: .34, alt: .8, dano: 0, coisa: true },
};
const FACANHAS = {
  repeteco: ['Repeteco', 'Vença alguém com magia lançada pela máquina'], cerca: ['Cerca elétrica', 'Ponha um Muro de Gelo perto de uma Bobina'], bafo: ['Bafo de dragão', 'Acerte um Ventilador com um Sopro da Mine'],
  bigorna: ['Bigorna', 'Prense alguém contra um Muro da Mine'], carona: ['Carona', 'Passe o carro por um Selo e bata em alguém'],
  bomba: ['Última viagem', 'Exploda uma máquina em pane no meio de três inimigos'], triz: ['Por um triz', 'Salve uma máquina em pane com o martelo'],
  estilhaco: ['Estilhaçou', 'Quebre um inimigo congelado'], curto: ['Curto-circuito', 'Raio em três molhados de uma vez'], labareda: ['Labareda', 'Vento que passa o fogo adiante'],
  boliche: ['Boliche', 'Acerte um inimigo com outro'], buraco: ['Buraco adentro', 'Jogue alguém no abismo'], espeto: ['Espetado', 'Jogue alguém nos espetos'],
  queda: ['Pouso ruim', 'Derrote só com a queda'], fatiador: ['Linha de corte', 'Três cortados em dois segundos'], cadeia: ['Reação em cadeia', 'Um barril estoura outro'], devolvida: ['De volta', 'Devolva uma pedrada'],
};
const ONDAS = [
  { nome: 'Patrulha', onde: 'sul', levas: [[['automato', 6], ['lancador', 2], ['bomba', 1]], [['automato', 7], ['lancador', 3], ['bomba', 3]]] },
  { nome: 'Enxame', onde: 'sul', levas: [[['rato', 16], ['automato', 4], ['lancador', 2]], [['rato', 16], ['automato', 5], ['bomba', 3], ['vespa', 4]]] },
  { nome: 'Linha de escudos', onde: 'sul', levas: [[['escudeiro', 5], ['lancador', 3], ['bomba', 2]], [['automato', 7], ['escudeiro', 4], ['lancador', 3], ['bomba', 3]]] },
  { nome: 'Vespeiro', onde: 'norte', levas: [[['vespa', 9], ['rato', 10], ['bomba', 2]], [['vespa', 8], ['lancador', 4], ['automato', 5], ['bomba', 3]]] },
  { nome: 'O Golem', onde: 'norte', levas: [[['golem', 1], ['rato', 12], ['bomba', 2]], [['golem', 1], ['escudeiro', 3], ['automato', 6], ['lancador', 2]]] },
  { nome: 'Tudo de uma vez', onde: 'norte', levas: [[['golem', 1], ['escudeiro', 4], ['lancador', 3]], [['automato', 9], ['vespa', 7], ['bomba', 4]], [['golem', 2], ['rato', 18], ['lancador', 3], ['bomba', 3]]] },
];
const ROTEIRO = [{ onda: 0 }, { onda: 1 }, { onda: 2 }, { passe: 'parede' }, { passe: 'vao' }, { onda: 3 }, { onda: 4 }, { onda: 5 }, { fim: true }];
const DANO_MAGIA = { arcano: 7, fogo: 12, agua: 6, terra: 16, ar: 5, vapor: 6, magma: 18, explosao: 22, gelo: 10, raizes: 7, estilhacos: 17 };

class Batalha extends Mundo {
  constructor(linhas, opt = {}) {
    super(linhas, opt);
    Object.assign(this, { maqs: [], tiros: [], id: 0, facanhas: new Set(), abates: 0, nasc: [], fase: 0, espera: 4, leva: -1, filaMobs: [], tc: 0, cortes: [], comRoteiro: !!opt.roteiro, estrago: 1 });
    for (const c of this.casas) {
      if (c.b === '^') { c.b = '#'; c.espeto = true; }
      if (c.b === 'E') { c.b = '.'; this.criarMob('barril', c.x, c.z).nasce = 0; }
      if (c.b === 's') { c.b = '.'; this.nasc.push(c); }
    }
    for (const h of [this.rudeus, this.mine]) if (h) Object.assign(h, { vida: 100, vidaMax: 100, caiu: 0, dash: 0, cdDash: 0, dor: 0 });
    this.mobs = this.corpos.filter(b => b.mob);
  }
  get herois() { return [this.rudeus, this.mine].filter(Boolean); }
  firme(c) { return !!c && (c.b === '.' || c.b === 'P' || c.b === 'R' || !!c.over); }
  vivos() { return this.mobs.filter(b => !b.morto && b.mob !== 'barril'); }
  facanha(k) { if (!this.facanhas.has(k)) { this.facanhas.add(k); this.ev('facanha', { k }); } }

  // ---------- inimigos ----------
  criarMob(mob, x, z) {
    const T = MOBS[mob], b = this.corpo('alvo', x, z);
    Object.assign(b, { mob, r: T.r, vida: T.vida, vidaMax: T.vida, massa: T.massa, alt: T.alt, vy: 0, rot: 0, vr: 0, caido: 0, molhado: 0, derretido: 0, acum: {}, ang: Math.random() * 6, escudo: T.escudo || 0, bate: .4 + Math.random(), prep: 0, nasce: .55, hits: {}, voo: 0, y: T.voa || 0 });
    this.corpos.push(b); (this.mobs ||= []).push(b); return b;
  }
  chamar(grupos, onde) {
    const h = this.herois, cx = h.reduce((s, q) => s + q.x, 0) / h.length, cz = h.reduce((s, q) => s + q.z, 0) / h.length;
    const area = onde || (cz < 17 ? 'norte' : 'sul'), pts = this.nasc.filter(c => (c.z < 17) === (area === 'norte')).sort((a, b) => Math.hypot(b.x - cx, b.z - cz) - Math.hypot(a.x - cx, a.z - cz)).slice(0, 3);
    let n = 0; for (const [mob, q] of grupos) for (let i = 0; i < q; i++) { const p = pts[n % (pts.length || 1)]; if (p) this.filaMobs.push({ t: n * .07, mob, x: p.x, z: p.z }); n++; }
  }
  nascer(f) { for (let i = 0; i < 12; i++) { const x = f.x + (Math.random() - .5) * 4, z = f.z + (Math.random() - .5) * 4, c = this.em(x, z); if (this.firme(c) && !this.solida(c)) { this.ev('portal', { x, z }); return this.criarMob(f.mob, x, z); } } }

  /** Distância em casas até a fonte mais perto. Serve de mapa para todo mundo andar. */
  campo(fontes, passa) {
    const d = new Float32Array(this.casas.length).fill(1e4), f = []; for (const c of fontes) if (c) { const i = c.j * this.w + c.i; if (d[i]) { d[i] = 0; f.push(i); } }
    for (let q = 0; q < f.length; q++) { const i = f[q], x = i % this.w, y = (i / this.w) | 0; for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const X = x + a, Y = y + b; if (X < 0 || Y < 0 || X >= this.w || Y >= this.h) continue; const n = Y * this.w + X; if (d[n] < 1e4 || !passa(this.casas[n])) continue; d[n] = d[i] + 1; f.push(n); } }
    return d;
  }
  descer(campo, x, z) {
    const c = this.em(x, z); if (!c) return null; const v = (i, j) => (i < 0 || j < 0 || i >= this.w || j >= this.h ? 1e4 : campo[j * this.w + i]); let m = v(c.i, c.j), r = null;
    for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) { if (!a && !b) continue; const q = v(c.i + a, c.j + b) + (a && b ? .4 : 0); if (a && b && (v(c.i + a, c.j) >= 1e4 || v(c.i, c.j + b) >= 1e4)) continue; if (q < m) { m = q; r = [c.x + a, c.z + b]; } }
    return r;
  }
  mapas(dt) {
    if ((this.tc -= dt) > 0) return; this.tc = .25; const chao = c => this.firme(c) && !this.solida(c);
    const presas = this.herois.filter(h => !h.caiu && !h.monta).map(h => this.em(h.x, h.z)); for (const m of this.maqs) presas.push(this.em(m.x, m.z));
    this.cPresa = this.campo(presas, chao); this.cVoa = this.campo(presas, c => !this.solida(c));
    if (this.maqs.some(m => m.rodas)) { const largo = c => { if (!chao(c)) return false; for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) if (!chao(this.at(c.i + a, c.j + b))) return false; return true; }; this.cMob = this.campo(this.vivos().map(b => this.em(b.x, b.z)), largo); }
  }

  passo(dt = PASSO) {
    this.mobs = this.corpos.filter(b => b.mob && !b.morto);
    this.mapas(dt); super.passo(dt);
    for (const f of this.filaMobs.slice()) if ((f.t -= dt) <= 0) { this.filaMobs.splice(this.filaMobs.indexOf(f), 1); this.nascer(f); }
    this.trombar(dt); for (const m of this.maqs.slice()) this.passoMaquina(m, dt); this.passoTiros(dt);
    for (let i = this.corpos.length - 1; i >= 0; i--) { const b = this.corpos[i]; if (b.mob && b.morto) this.corpos.splice(i, 1); }
    if (this.comRoteiro) this.dirigir(dt);
  }
  /** Ondas, parede e vão, na ordem do roteiro. */
  dirigir(dt) {
    const R = ROTEIRO[this.fase], h = this.herois; if (!R || R.fim) return;
    if (h.every(q => q.caiu)) { this.derrota = (this.derrota || 0) + dt; if (this.derrota > 2) this.recomecarOnda(); return; }
    if (R.passe) { const z = Math.min(...h.filter(q => !q.caiu && !(q.y > .3 && !q.monta)).map(q => q.z)); if (R.passe === 'parede' ? z < 22 : z < 15) this.avancar(); return; }
    const O = ONDAS[R.onda];
    if (this.leva < 0) { if (O.onde === 'norte' && !h.some(q => q.z < 15)) return; if ((this.espera -= dt) <= 0) { this.leva = 0; this.tLeva = 0; this.chamar(this.medir(O.levas[0]), O.onde); this.ev('onda', { n: R.onda + 1, nome: O.nome }); } return; }
    this.tLeva += dt; const n = this.vivos().length + this.filaMobs.length;
    if (this.leva < O.levas.length - 1) { if (n <= 2 || this.tLeva > 16) { this.leva++; this.tLeva = 0; this.chamar(this.medir(O.levas[this.leva]), O.onde); } } else if (!n && this.tLeva > 1) { this.ev('ondaVencida', { n: R.onda + 1 }); this.avancar(); }
  }
  /** Quanto mais Carga em campo, maior a horda. Duas máquinas não podem deixar a onda vazia. */
  medir(leva) { const c = this.maqs.reduce((s, m) => s + m.carga, 0), k = limita(.55 + c / 60, .6, 1.55); return leva.map(([t, q]) => [t, t === 'golem' ? q : Math.max(1, Math.round(q * k))]); }
  avancar() { this.fase++; this.leva = -1; this.espera = 5; for (const h of this.herois) h.vida = Math.min(100, h.vida + 40); this.ev('fase', {}); }
  recomecarOnda() {
    this.derrota = 0; this.leva = -1; this.espera = 4; this.filaMobs = []; this.tiros = []; for (const b of this.corpos) if (b.mob && b.mob !== 'barril') b.morto = 1; for (const m of this.maqs.slice()) this.recolher(m);
    this.herois.forEach((h, i) => { const z = this.fase < 5 ? 41.5 : 13; Object.assign(h, { vida: 100, caiu: 0, x: 12.5 + i * 2, z, sx: 12.5 + i * 2, sz: z, vx: 0, vz: 0, queda: 0 }); }); this.ev('derrota', {});
  }

  // ---------- dano, impulso e estados ----------
  /** o: { modo, dx, dz, quieto }. modo: corte, impacto, tiro, fogo, raio, magia, queda, espeto, explosao. */
  ferir(b, dano, o = {}) {
    if (!b || b.morto || !b.mob) return 0; const T = MOBS[b.mob], bruto = o.modo === 'corte' || o.modo === 'impacto' || o.modo === 'explosao' || o.modo === 'tiro' || o.modo === 'queda';
    if (T.coisa) { if (dano >= 5 || o.modo === 'fogo') this.estourarBarril(b, o); return 0; }
    if (b.escudo > 0 && o.dx !== undefined && ['corte', 'tiro', 'fogo', 'impacto', 'magia'].includes(o.modo) && -(o.dx * -Math.sin(b.ang) + o.dz * -Math.cos(b.ang)) > .3 * Math.hypot(o.dx, o.dz)) {
      b.escudo -= dano * (o.modo === 'impacto' ? 2.2 : o.modo === 'corte' ? 1.3 : 1); this.ev('faisca', { x: b.x - o.dx * .4, y: b.y + .7, z: b.z - o.dz * .4 });
      if (b.escudo <= 0) { b.escudo = 0; b.tonto = 1; this.ev('escudoFora', { b, dx: o.dx, dz: o.dz }); } return 0;
    }
    if (T.pedra && !b.derretido && o.modo !== 'queda') dano *= .6; if (b.mob === 'bomba' && o.modo === 'tiro' && !(b.congelado > 0)) dano *= .35; // virote ricocheteia no barril
    if (b.derretido) dano *= 1.4;
    if (b.congelado > 0 && bruto && dano >= 3) {
      b.congelado = 0; dano = dano * 3 + 8; this.facanha('estilhaco'); this.ev('estilhacou', { x: b.x, y: b.y + .6, z: b.z });
      for (const q of this.mobs) if (q !== b && !q.morto && Math.hypot(q.x - b.x, q.z - b.z) < 1.7) this.ferir(q, 9, { modo: 'magia' });
    }
    b.vida -= dano; b.tremor = .15; if (!o.quieto || b.vida <= 0) this.ev('ferido', { b, x: b.x, y: b.y + b.alt, z: b.z, dano: Math.round(dano), modo: o.modo, morreu: b.vida <= 0 });
    if (b.vida <= 0) this.matar(b, o.modo || 'magia'); return dano;
  }
  matar(b, modo) {
    if (b.morto) return; b.morto = 1; this.abates++; if (b.mob === 'bomba' && modo !== 'buraco') this.estouroPavio(b);
    if (modo === 'corte') { this.cortes = this.cortes.filter(t => this.t - t < 2); this.cortes.push(this.t); if (this.cortes.length >= 3) this.facanha('fatiador'); }
    if (modo === 'queda') this.facanha('queda'); if (modo === 'espeto') this.facanha('espeto'); if (modo === 'buraco' && b.voo > 0) this.facanha('buraco');
    this.ev('morreu', { b, modo });
  }
  /** Estraga peça de perto e também derruba os próprios amigos. Longe da máquina, é um presente. */
  estouroPavio(b) { const T = MOBS.bomba, r = 2; this.explodir(b.x, b.y + .5, b.z, r, 46, 9); for (const m of this.maqs.slice()) for (const k of m.blocos.slice()) { const d = Math.hypot(k.x - b.x, k.z - b.z); if (d < r) this.ferirBloco(m, k, T.quebra * (1 - .7 * d / r)); } for (const h of this.herois) { const d = Math.hypot(h.x - b.x, h.z - b.z); if (d < r * .85 && !h.monta) { this.ferirHeroi(h, T.dano, h.x - b.x, h.z - b.z); this.empurrar(h, (h.x - b.x) / (d || 1), (h.z - b.z) / (d || 1), 7); } } }
  estourarBarril(b, o = {}) { if (b.morto) return; b.morto = 1; if (o.modo === 'explosao') this.facanha('cadeia'); this.explodir(b.x, b.y + .4, b.z, 2.7, 75, 10, { tudo: true }); }
  /** Joga o corpo. A massa segura, flutuar solta. */
  lancar(b, dx, dz, imp, vy = 0, giro = 1) {
    if (!b || b.morto) return; if (!b.mob) { if (!b.maq) this.empurrar(b, dx, dz, imp * .8); return; }
    const l = Math.hypot(dx, dz) || 1, k = Math.pow(b.massa, -.75) * (b.flutua > 0 ? 1.9 : 1) * (b.preso > 0 ? .25 : 1); dx /= l; dz /= l; const ja = b.vx * dx + b.vz * dz, v = Math.min(17, imp * k);
    if (ja < v) { b.vx += dx * (v - Math.max(0, ja)); b.vz += dz * (v - Math.max(0, ja)); }
    if (vy) b.vy = Math.max(b.vy, Math.min(12, vy * Math.pow(k, .6))); if (v > 3 || b.vy > 3) { b.caido = Math.max(b.caido, .55); b.voo = 2.5; b.prep = 0; b.vr = (Math.random() < .5 ? -1 : 1) * (4 + v) * giro; }
  }
  empurrar(b, dx, dz, v) {
    if (b.maq) { b.maq.vx += dx * v * .035; b.maq.vz += dz * v * .035; return; }
    if (b.mob) { const k = Math.pow(b.massa, -.6) * (b.flutua > 0 ? 1.6 : 1), n = v * Math.min(1.5, k); if (b.preso > 0) return; const ja = b.vx * dx + b.vz * dz; if (ja < n) { b.vx = dx * n; b.vz = dz * n; } if (v > 6) { b.voo = 2; b.caido = Math.max(b.caido, .3); b.vy = Math.max(b.vy, 2.4 * Math.min(1.3, k)); } return; }
    super.empurrar(b, dx, dz, v);
  }
  estado(b, ef, dx = 0, dz = 0) {
    if (!b || b.morto || !b.mob) return; const g = b.mob === 'golem' ? .5 : 1, T = MOBS[b.mob];
    if (T.coisa) { if (['fogo', 'magma', 'explosao'].includes(ef)) this.estourarBarril(b, { modo: 'fogo' }); return; }
    if (ef === 'gelo') { if (!(b.congelado > 0)) { b.resGelo = this.t < (b.fimGelo || 0) ? Math.min(3, (b.resGelo || 0) + 1) : 0; } b.fimGelo = this.t + 8; b.congelado = Math.max(b.congelado, 3 * g * Math.pow(.55, b.resGelo || 0)); b.queima = 0; b.prep = 0; this.ev('congelou', { x: b.x, y: b.y, z: b.z }); }
    if (ef === 'fogo' || ef === 'magma') { if (b.molhado > 0 && ef === 'fogo') { b.molhado = 0; this.ev('apagar', { x: b.x, z: b.z }); } else { b.queima = ef === 'magma' ? 5 : 3.2; b.congelado = 0; if (ef === 'magma') { b.derretido = 8; if (b.escudo > 0) { b.escudo = 0; this.ev('escudoFora', { b, dx, dz }); } } } }
    if (ef === 'agua') { b.molhado = 7; b.queima = 0; } if (ef === 'raizes') b.preso = 3 * g; if (ef === 'terra') b.tonto = Math.max(b.tonto, .9 * g); if (ef === 'vapor') { b.flutua = 2 * g; b.cego = 1; }
    if (ef === 'ar') this.lancar(b, dx, dz, 7, 3); if (ef === 'explosao') { this.ev('bum', { x: b.x, y: b.y + .5, z: b.z, r: 1 }); this.lancar(b, dx, dz, 8, 6); }
  }
  /** Armas temperadas somam elemento aos poucos. Molhado congela três vezes mais rápido. */
  somar(b, ef, q, dx, dz) { if (!ef || ef === 'arcano' || !b || b.morto) return; const a = b.acum[ef] = (b.acum[ef] || 0) + q * (ef === 'gelo' && b.molhado > 0 ? 3 : 1); if (a >= 1) { b.acum[ef] = 0; this.estado(b, ef, dx, dz); } }
  noCorpo(b, ef, forca, dx, dz, f) {
    if (b.maq) return this.banhar(b.maq, ef, dx, dz, f); if (!b.mob) { if (b.monta || b.caiu) return; return super.noCorpo(b, ef, forca, dx, dz, f); }
    if (b.morto || b.nasce > 0) return; const l = Math.hypot(dx, dz) || 1; dx /= l; dz /= l; const molhado = b.molhado > 0;
    if (ef === 'gelo' && molhado) b.congelado = 0; this.ferir(b, DANO_MAGIA[ef] * forca, { modo: ef === 'explosao' ? 'explosao' : ef === 'estilhacos' ? 'corte' : ef === 'terra' ? 'impacto' : 'magia', dx, dz }); if (f && f.ctx && f.ctx.deMaq && b.morto) this.facanha('repeteco'); if (b.morto) return;
    if (ef === 'ar') { if (b.queima > 0) this.espalhar(b); this.lancar(b, dx, dz, 8.5 * forca, 4); } else if (ef === 'explosao') this.lancar(b, dx, dz, 9.5, 7); else { this.estado(b, ef, dx, dz); if (ef === 'agua') this.lancar(b, dx, dz, 4, 0, 0); }
  }
  espalhar(b) { let n = 0; for (const q of this.mobs) if (q !== b && !q.morto && !q.queima && !q.molhado && Math.hypot(q.x - b.x, q.z - b.z) < 1.9) { this.estado(q, 'fogo'); this.ev('labareda', { a: b, b: q }); n++; } if (n) this.facanha('labareda'); }
  /** o.tudo: também fere máquinas e heróis de perto. */
  explodir(x, y, z, r, dano, imp, o = {}) {
    this.ev('bum', { x, y, z, r, ef: o.ef });
    for (const c of this.casas) if (Math.hypot(c.x - x, c.z - z) < r + .2) { if (c.b === 'C') this.quebrarParede(c); if (c.fogo === 0 && c.b === 'R') this.acender(c); }
    for (const b of this.mobs) { if (b.morto) continue; const dx = b.x - x, dz = b.z - z, d = Math.hypot(dx, dz, (b.y + .4 - y) * .6); if (d > r + b.r) continue; const k = 1 - .55 * d / (r + b.r); this.ferir(b, dano * k, { modo: 'explosao' }); if (!b.morto) { this.lancar(b, dx || .01, dz, imp * k, imp * .75 * k); if (o.ef) this.somar(b, o.ef, 1, dx, dz); } }
    if (o.tudo) for (const m of this.maqs.slice()) if (m !== o.dono) for (const b of m.blocos.slice()) if (Math.hypot(b.x - x, b.z - z) < r * .8) this.ferirBloco(m, b, dano * .35);
    if (o.tudo) for (const h of this.herois) { const d = Math.hypot(h.x - x, h.z - z); if (d < r * .8 && !h.monta) { this.ferirHeroi(h, 14, h.x - x, h.z - z); this.empurrar(h, (h.x - x) / (d || 1), (h.z - z) / (d || 1), 7); } }
  }
  quebrarParede(c) { const f = [c]; while (f.length) { const q = f.pop(); if (q.b !== 'C') continue; q.b = '.'; this.ev('quebrar', { x: q.x, z: q.z }); for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const n = this.at(q.i + a, q.j + b); if (n && n.b === 'C') f.push(n); } } this.mudou(); }
  naCasa(c, ef, forca, dx, dz) { if (c && c.b === 'C' && (ef === 'explosao' || ef === 'estilhacos')) return this.quebrarParede(c); super.naCasa(c, ef, forca, dx, dz); }

  // ---------- movimento dos inimigos ----------
  mexer(b, dt) { if (b.maq) return; if (b.mob) return this.moverMob(b, dt); this.mexerHeroi(b, dt); }
  bater(b, v, c, nx, nz) {
    if (b.mob === 'barril') { if (v > 5) this.estourarBarril(b); return; }
    if (c && c.espeto && v > 4) { this.ev('espetou', { x: b.x, y: b.y + .5, z: b.z }); return this.ferir(b, b.mob === 'golem' ? 90 : 999, { modo: 'espeto' }); }
    if (v > 5) { this.ferir(b, (v - 3.4) * 4.4, { modo: 'impacto' }); this.ev('pancada', { x: b.x, y: b.y + .5, z: b.z, v }); }
  }
  moverMob(b, dt) {
    const T = MOBS[b.mob]; if (b.morto) return; if (b.nasce > 0) { b.nasce -= dt; return; }
    for (const k of ['congelado', 'preso', 'cego', 'tonto', 'tremor', 'molhado', 'derretido', 'flutua', 'voo', 'golpe']) if (b[k] > 0) b[k] = Math.max(0, b[k] - dt);
    if (b.queima > 0) { b.queima -= dt; if ((b.tq = (b.tq || 0) + dt) > .4) { b.tq = 0; this.ferir(b, 3, { modo: 'fogo', quieto: true }); if (b.morto) return; } }
    const c = this.em(b.x, b.z), firme = this.firme(c), voa = T.voa && !b.congelado && b.caido <= 0 && !b.preso; let ar = false;
    if (voa) { b.y += (T.voa + Math.sin(this.t * 3 + b.ang) * .08 - b.y) * Math.min(1, dt * 5); b.vy = 0; }
    else if (b.flutua > 0) { b.y += (1.15 - b.y) * Math.min(1, dt * 4); b.vy = 0; ar = true; }
    else if (b.y > .001 || b.vy > 0 || !firme) {
      ar = true; b.vy -= GRAV * dt; b.y += b.vy * dt;
      if (b.y <= 0 && firme && b.y > -.5) { const q = -b.vy; b.y = 0; if (q > 7.5) { this.ferir(b, (q - 6) * 4.5, { modo: 'queda' }); this.ev('tombo', { x: b.x, z: b.z, v: q }); if (b.morto) return; if (b.mob === 'barril' && q > 8) return this.estourarBarril(b); } b.vy = q > 5 ? q * .28 : 0; b.caido = Math.max(b.caido, q > 4 ? .5 : 0); }
      if (b.y < -3.2 || (b.y < -.4 && c && c.b === '~')) { this.ev(c && c.b === '~' ? 'mergulho' : 'abismo', { x: b.x, z: b.z }); return b.mob === 'barril' ? void (b.morto = 1) : this.matar(b, 'buraco'); }
    }
    const v = Math.hypot(b.vx, b.vz);
    if (v > .02) {
      const fundo = b.y < -.05; let nx = b.x + b.vx * dt, nz = b.z + b.vz * dt; const para = (x, z) => { const q = this.em(x, z); return !q || (this.solida(q) && b.y < 1.05) || (fundo && this.firme(q)); };
      const rx = Math.sign(b.vx) * b.r * .8, rz = Math.sign(b.vz) * b.r * .8;
      if (para(nx + rx, b.z)) { const q = Math.abs(b.vx); this.bater(b, q, this.em(nx + rx, b.z)); if (b.morto) return; b.vx *= -.35; nx = b.x; } if (para(nx, nz + rz)) { const q = Math.abs(b.vz); this.bater(b, q, this.em(nx, nz + rz)); if (b.morto) return; b.vz *= -.35; nz = b.z; }
      b.x = nx; b.z = nz; const q = Math.exp(-(ar ? .5 : b.mob === 'barril' ? 1.4 : c && c.gelado > 0 ? 1 : 5.5) * dt); b.vx *= q; b.vz *= q;
    }
    if (ar || b.caido > 0) { b.rot += b.vr * dt; if (!ar) b.vr *= Math.exp(-7 * dt); if (!ar) b.caido -= dt; if (b.caido <= 0 && !ar) { b.rot = 0; b.vr = 0; } } else { b.rot = 0; }
    b.anda = 0; if (!ar && b.caido <= 0 && v < 2.6 && !b.congelado && !b.tonto && b.mob !== 'barril') this.pensar(b, T, dt, voa);
    if (this.solida(this.em(b.x, b.z)) && b.y < .9 && !b.morto) { const s = this.casas.filter(q => this.firme(q) && !this.solida(q)).sort((p, q) => Math.hypot(p.x - b.x, p.z - b.z) - Math.hypot(q.x - b.x, q.z - b.z))[0]; if (s) { b.x += (s.x - b.x) * .3; b.z += (s.z - b.z) * .3; } }
  }
  alvoDe(b) {
    let m = 1e9, r = null; for (const h of this.herois) if (!h.caiu && !h.monta && !(h.queda > 0)) { const d = Math.hypot(h.x - b.x, h.z - b.z); if (d < m) { m = d; r = { x: h.x, z: h.z, h, d }; } }
    for (const q of this.maqs) if (q.fase === 'viva' && Math.hypot(q.x - b.x, q.z - b.z) - q.raio - .6 < m) for (const k of q.blocos) { if (k.h > 1.5 && !MOBS[b.mob].voa && !MOBS[b.mob].longe) continue; const d = Math.hypot(k.x - b.x, k.z - b.z) - .3, gosto = this.gosta(b.mob, k); if (d - .6 - gosto < m) { m = d - .6 - gosto; r = { x: k.x, z: k.z, m: q, k, d }; } } return r;
  }
  /** Cada inimigo tem uma peça preferida: rato rói roda, vespa pica o alto, lançador mira em arma. */
  gosta(mob, k) { if (mob === 'rato') return k.tipo === 'roda' ? 1.6 : 0; if (mob === 'vespa') return Math.min(2, k.ly) * .9 - (k.tipo === 'placa' ? 1 : 0); if (mob === 'lancador') return ATIRAM.includes(k.tipo) || k.tipo === 'cabeca' || k.tipo === 'relicario' ? 1.5 : 0; return 0; }
  pensar(b, T, dt, voa) {
    const a = this.alvoDe(b); if (!a) return; const dx = (a.x - b.x) / (a.d || 1), dz = (a.z - b.z) / (a.d || 1), quer = angDe(a.x - b.x, a.z - b.z); b.ang += limita(difAng(quer, b.ang), -dt * (b.mob === 'escudeiro' ? 2.4 : 9), dt * (b.mob === 'escudeiro' ? 2.4 : 9)); b.dx = dx; b.dz = dz;
    b.bate -= dt; if (b.cego > 0) return; const alc = (T.longe || b.r + .62 + (b.mob === 'golem' ? .5 : 0));
    if (b.prep > 0) { b.prep -= dt; if (b.prep <= 0) this.golpear(b, T, a); return; }
    const vista = !T.longe || this.livre(b.x, b.z, a.x, a.z, false);
    if (a.d < alc && vista && b.bate <= 0) { b.prep = T.prep; b.bate = T.ritmo * (.85 + Math.random() * .3); return; }
    if (b.preso > 0) return; if (T.longe && a.d < T.longe * .55) return this.andarMob(b, -dx, -dz, T.vel * .8 * dt, voa); if (a.d < alc * .85 && vista) return;
    let ux = dx, uz = dz; if (a.d > 1.6 && !(a.d < 5 && this.reta(b.x, b.z, a.x, a.z, voa))) { const p = this.descer(voa ? this.cVoa : this.cPresa, b.x, b.z); if (p) { const l = Math.hypot(p[0] - b.x, p[1] - b.z) || 1; ux = (p[0] - b.x) / l; uz = (p[1] - b.z) / l; } }
    this.andarMob(b, ux, uz, T.vel * dt * (b.queima > 0 ? 1.2 : 1), voa); b.anda = T.vel;
  }
  reta(x0, z0, x1, z1, voa) { const n = Math.ceil(Math.hypot(x1 - x0, z1 - z0) / .4); for (let k = 1; k <= n; k++) { const c = this.em(x0 + (x1 - x0) * k / n, z0 + (z1 - z0) * k / n); if (this.solida(c) || (!voa && !this.firme(c))) return false; } return true; }
  andarMob(b, ux, uz, d, voa) { const ok = (x, z) => { const c = this.em(x, z), q = this.em(x + Math.sign(ux) * b.r * .7, z + Math.sign(uz) * b.r * .7); return !this.solida(c) && !this.solida(q) && (voa || this.firme(c)); }; if (ok(b.x + ux * d, b.z)) b.x += ux * d; if (ok(b.x, b.z + uz * d)) b.z += uz * d; }
  golpear(b, T, a) {
    b.golpe = .25; const dx = -Math.sin(b.ang), dz = -Math.cos(b.ang); if (b.mob === 'bomba') return this.matar(b, 'explosao');
    if (b.mob === 'lancador') { const l = a.d || 1; this.tiros.push({ tipo: 'pedra', x: b.x + dx * .5, y: 1, z: b.z + dz * .5, vx: (a.x - b.x) / l * 7.5, vy: a.k ? (a.k.h - 1) / l * 7.5 : 0, vz: (a.z - b.z) / l * 7.5, dano: T.dano, quebra: T.quebra, vida: 2.2, r: .22 }); return this.ev('arremesso', { x: b.x, z: b.z }); }
    if (b.mob === 'golem') {
      this.ev('pisao', { x: b.x, z: b.z, r: 2.3 }); for (const h of this.herois) { const d = Math.hypot(h.x - b.x, h.z - b.z); if (d < 2.3 && !h.monta) { this.ferirHeroi(h, T.dano, h.x - b.x, h.z - b.z); this.empurrar(h, (h.x - b.x) / (d || 1), (h.z - b.z) / (d || 1), 7); } }
      for (const m of this.maqs.slice()) { const L = m.blocos.map(k => [Math.hypot(k.x - b.x, k.z - b.z), k]).filter(([d]) => d < 2.2).sort((p, q) => p[0] - q[0]), n = L.length; L.slice(0, 4).forEach(([, k], i) => this.ferirBloco(m, k, i ? T.quebra : k.tipo === 'placa' || k.tipo === 'fornalha' ? T.quebra * 1.5 : T.quebra * 3)); if (m.fim) continue; if (n) { const d = Math.hypot(m.x - b.x, m.z - b.z) || 1; m.vx += (m.x - b.x) / d * 30 / m.massa; m.vz += (m.z - b.z) / d * 30 / m.massa; } } return;
    }
    if (T.voa) { b.vx = dx * 5; b.vz = dz * 5; } if (a.d > b.r + 1.2) return; if (a.h) this.ferirHeroi(a.h, T.dano, a.h.x - b.x, a.h.z - b.z); else if (a.k) this.ferirBloco(a.m, a.k, T.quebra);
  }
  /** Inimigo contra inimigo: separa, e quem vem voando derruba os outros. */
  trombar(dt) {
    const L = this.mobs; for (let i = 0; i < L.length; i++) for (let j = i + 1; j < L.length; j++) {
      const a = L[i], b = L[j]; if (a.morto || b.morto || Math.abs(a.y - b.y) > .9) continue; let dx = b.x - a.x, dz = b.z - a.z; const R = a.r + b.r; if (Math.abs(dx) > R || Math.abs(dz) > R) continue; const d = Math.hypot(dx, dz) || .01; if (d > R) continue;
      dx /= d; dz /= d; const s = a.massa + b.massa, p = (R - d) * .5, mover = (q, x, z) => { const c = this.em(q.x + x, q.z + z); if (!this.solida(c) && (this.firme(c) || q.y > .1 || MOBS[q.mob].voa)) { q.x += x; q.z += z; } }; mover(a, -dx * p * b.massa / s * 1.6, -dz * p * b.massa / s * 1.6); mover(b, dx * p * a.massa / s * 1.6, dz * p * a.massa / s * 1.6);
      const vr = (a.vx - b.vx) * dx + (a.vz - b.vz) * dz; if (vr > 4.5) {
        const q = Math.hypot(a.vx, a.vz) > Math.hypot(b.vx, b.vz) ? b : a, o = q === a ? b : a, sg = q === b ? 1 : -1; if ((q.hits.trom || 0) > this.t) continue; q.hits.trom = this.t + .3;
        this.facanha('boliche'); this.ev('pancada', { x: q.x, y: q.y + .5, z: q.z, v: vr }); this.ferir(q, (vr - 2.5) * 3 * Math.min(1.6, o.massa / q.massa), { modo: 'impacto' }); if (!q.morto) this.lancar(q, dx * sg, dz * sg, vr * .8 * o.massa, 3); if (o.mob === 'barril') this.estourarBarril(o); else { o.vx *= .6; o.vz *= .6; this.ferir(o, (vr - 3) * 2, { modo: 'impacto', quieto: true }); }
      }
    }
  }

  // ---------- heróis ----------
  ferirHeroi(h, d, dx = 0, dz = 0) {
    if (h.caiu || h.dash > 0 || h.dor > 0 || h.monta || this.imortal) return; const l = Math.hypot(dx, dz) || 1; if (h.escudo && -(dx * h.dx + dz * h.dz) / l > .2) { this.ev('faisca', { x: h.x + h.dx * .5, y: .6, z: h.z + h.dz * .5 }); return; }
    h.vida -= d; h.dor = .45; h.tremor = .2; this.ev('dorHeroi', { h, x: h.x, z: h.z, dano: d }); if (h.vida <= 0) { h.vida = 0; h.caiu = 6; h.escudo = false; this.ev('heroiCaiu', { h, x: h.x, z: h.z }); }
  }
  esquivar(h) { if (h.cdDash > 0 || h.caiu || h.monta || h.queda > 0) return; const l = Math.hypot(h.ix, h.iz); const dx = l ? h.ix / l : h.dx, dz = l ? h.iz / l : h.dz; h.dash = .24; h.cdDash = .75; this.empurrar(Object.assign(h, { escudo: false }), dx, dz, 7.4); this.ev('esquiva', { x: h.x, z: h.z }); }
  mexerHeroi(h, dt) {
    for (const k of ['dash', 'cdDash', 'dor']) if (h[k] > 0) h[k] -= dt;
    if (h.monta) { const m = h.monta, p = m.banco; if (m.fim) return this.descerDa(h); Object.assign(h, { x: p.x, z: p.z, y: p.y, vx: 0, vz: 0, anda: 0, noAr: false, dx: -Math.sin(m.ang), dz: -Math.cos(m.ang) }); h.golpe = 0; return; }
    if (h.caiu > 0) { const o = this.herois.find(q => q !== h), perto = o && !o.caiu && Math.hypot(o.x - h.x, o.z - h.z) < 1.4; h.ix = h.iz = 0; if ((h.caiu -= dt * (perto ? 2.5 : 1)) <= 0) { h.caiu = 0; h.vida = 45; this.ev('heroiVoltou', { h, x: h.x, z: h.z }); } }
    super.mexer(h, dt); if (h.queda > 0 && !h.pagou) { h.pagou = true; if (!this.imortal) h.vida = Math.max(1, h.vida - 15); } if (!(h.queda > 0)) h.pagou = false;
  }
  martelo(h) {
    if (h.golpe > 0 || h.queda > 0 || h.caiu || h.monta) return; h.golpe = .38; const x = h.x + h.dx * .8, z = h.z + h.dz * .8, ef = h.infusao; let pegou = false;
    for (const b of this.mobs) if (!b.morto && b.y < 1.3 && Math.hypot(b.x - x, b.z - z) < .85 + b.r) { pegou = true; if (b.mob === 'barril') { this.lancar(b, h.dx, h.dz, 11, 4); continue; } this.ferir(b, 15, { modo: 'impacto', dx: h.dx, dz: h.dz }); this.lancar(b, h.dx, h.dz, 7.5, 4.5); if (ef) this.somar(b, ef, 1, h.dx, h.dz); }
    const c = this.em(x, z); if (c && c.b === 'C') { c.dura = (c.dura ?? 5) - 1; this.ev('faisca', { x, y: .6, z }); if (c.dura <= 0) this.quebrarParede(c); }
    const m = this.maqs.find(q => q.fase === 'viva' && q.blocos.some(k => Math.hypot(k.x - x, k.z - z) < .75)); if (m) { pegou = true; this.consertar(m); if (ef) { this.temperar(m, ef, h.dx, h.dz); h.infusao = null; h.infT = 0; } }
    this.ev(pegou ? 'pancada' : 'bater', { x, y: .6, z, v: 7, efeito: ef || 'arcano' });
  }

  // ---------- máquinas: montar ----------
  erguer(m, p) {
    const velho = new Map((m.blocos || []).map(b => [b.key, b])), gv = m.grupos || new Map(), com = m.com; let M = 0, cx = 0, cz = 0; m.p = p;
    for (const k in p) { const [x, , z] = ler(k), q = PARTES[p[k][0]].massa; M += q; cx += x * U * q; cz += z * U * q; } m.massa = M; m.com = [cx / M, cz / M]; m.inercia = 0; m.raio = 0; m.rodas = 0; m.grupos = new Map();
    m.blocos = Object.keys(p).map(k => {
      const [x, y, z] = ler(k), [tipo, dir] = p[k], P = PARTES[tipo], b = velho.get(k) || { key: k, vida: P.vida, t: Math.random() * .3, ext: 0, fase: 0, queima: 0, cd: .6 + Math.random() * .5, vx: 0, vz: 0, coice: 0 };
      Object.assign(b, { tipo, dir, P, lx: x * U - m.com[0], lz: z * U - m.com[1], ly: y, gira: GIRAM.includes(tipo) ? k : giraCom(p, k), novo: true }); const r = Math.hypot(b.lx, b.lz); m.inercia += P.massa * (r * r + .06); m.raio = Math.max(m.raio, r + U * .7); if (tipo === 'roda') m.rodas++; return b;
    });
    for (const b of m.blocos) if (GIRAM.includes(b.tipo)) { const g = gv.get(b.key); m.grupos.set(b.key, { key: b.key, tipo: b.tipo, lx: b.lx, lz: b.lz, pai: giraCom(p, b.key), ang: g ? g.ang : 0, vel: g ? g.vel : 0 }); }
    m.vel = m.rodas ? velocidadeDe(M, m.rodas) : 0; { const R = m.blocos.filter(b => b.tipo === 'roda'); m.torto = R.length ? R.reduce((s, b) => s + b.lx, 0) / R.length : 0; } const tem = ts => m.blocos.some(b => ts.includes(b.tipo)); m.bate = tem(['serra', 'espinhos', 'punho', 'mola', 'barril', 'ima']); m.dist = m.bate ? 0 : tem(['canhao', 'repetidora']) ? 5 : tem(['bobina', 'emissor', 'ventilador']) ? 2.4 : 0; m.versao = (m.versao || 0) + 1; this.ligar(m);
    if (com) { const [dx, dz] = rodar(m.com[0] - com[0], m.com[1] - com[1], m.ang); m.x += dx; m.z += dz; }
  }
  /** Invoca um projeto: as peças se juntam no ar e a máquina cai em cima de quem estiver embaixo. */
  /** O chão livre mais perto onde a máquina cabe inteira. O fantasma e a queda usam a mesma conta. */
  achar(blocos, x, z, ang) {
    const cabe = (X, Z) => blocos.every(b => { if (b.ly > 1) return true; const [dx, dz] = rodar(b.lx, b.lz, ang), c = this.em(X + dx, Z + dz); return !!c && !this.solida(c) && (b.ly || this.firme(c)); });
    for (let r = 0; r <= 3; r += .5) for (let i = 0; i < (r ? 12 : 1); i++) { const X = x + Math.cos(i * .524) * r, Z = z + Math.sin(i * .524) * r; if (cabe(X, Z)) return [X, Z]; } return null;
  }
  invocar(p, x, z, ang, slot = null) {
    const lida = lerMaquina(p); if (!lida.valido) return { erro: 'Projeto vazio' }; const m = { id: ++this.id, slot, ang, vx: 0, vz: 0, vy: 0, w: 0, y: 2.1, x, z, fase: 'montando', t: 0, ef: null, efT: 0, turbo: 0, casca: 0, comando: null, travado: 0, re: 0, nome: lida.nome, carga: lida.carga, p0: copiar(p), pane: 0 }; this.erguer(m, p);
    const ok = this.achar(m.blocos, x, z, ang); if (!ok) return { erro: 'Sem espaço aqui' }; [m.x, m.z] = ok;
    for (const q of this.maqs.filter(q => slot !== null && q.slot === slot)) { if (igual3(q.p0, p) && q.fase === 'viva' && !q.pane) this.herdar(m, q); this.recolher(q, false, true); } while (this.maqs.length && this.maqs.reduce((s, q) => s + q.carga, 0) + m.carga > CARGA_CAMPO) this.recolher(this.maqs[0]);
    m.corpo = Object.assign(this.corpo('maq', m.x, m.z), { maq: m, r: m.raio * .7 }); this.corpos.push(m.corpo); this.maqs.push(m); this.posicionar(m, 0); this.ev('invocar', { m }); return { m };
  }
  recolher(m, quieto, troca) { if (m.fim) return; m.fim = true; this.maqs.splice(this.maqs.indexOf(m), 1); const i = this.corpos.indexOf(m.corpo); if (i >= 0) this.corpos.splice(i, 1); for (const h of this.herois) if (h.monta === m) this.descerDa(h); if (!quieto) this.ev('recolher', { m, troca }); }
  subir(h, m) { if (h.caiu || h.queda > 0) return false; h.monta = m; m.piloto = h; m.comando = { dx: 0, dz: 0, fogo: false, jato: false, mira: null }; h.escudo = false; this.ev('subiu', { x: m.x, z: m.z }); return true; }
  descerDa(h) { const m = h.monta; if (!m) return; h.monta = null; m.piloto = null; m.comando = null; h.y = 0; let s = null, md = 99; for (const c of this.casas) if (this.firme(c) && !this.solida(c)) { const d = Math.hypot(c.x - m.x, c.z - m.z); if (d > m.raio * .8 && d < md) { md = d; s = c; } } if (s) Object.assign(h, { x: s.x, z: s.z, sx: s.x, sz: s.z, vx: 0, vz: 0, queda: 0 }); }
  posicionar(m, dt) {
    for (const b of m.blocos) {
      let x = b.lx, z = b.lz, dx = LADOS[b.dir][0], dz = LADOS[b.dir][2], g = b.gira; while (g) { const G = m.grupos.get(g); if (!G) break; const [a, c] = rodar(x - G.lx, z - G.lz, G.ang); x = G.lx + a; z = G.lz + c;[dx, dz] = rodar(dx, dz, G.ang); g = G.pai; }
      [x, z] = rodar(x, z, m.ang);[b.dx, b.dz] = rodar(dx, dz, m.ang); b.dy = LADOS[b.dir][1]; x += m.x; z += m.z; if (dt && !b.novo) { b.vx = (x - b.x) / dt; b.vz = (z - b.z) / dt; } else b.vx = b.vz = 0; b.novo = false; b.x = x; b.z = z; b.h = (b.ly + .5) * U + m.y; if (b.mago) Object.assign(b.mago, { x: b.x, z: b.z, dx: b.dx, dz: b.dz });
    }
    const [fx, fz] = rodar(0, -1, m.ang); Object.assign(m.mago ||= { tipo: 'maq', maq: m, morto: 0 }, { x: m.x, z: m.z, dx: fx, dz: fz });
    let s = null; for (const b of m.blocos) { if (b.gira) continue; const [x, y, z] = ler(b.key), topo = !m.p[`${x},${y + 1},${z}`]; if (!topo) continue; const n = Math.abs(x) * 3 + (z < 0 ? 4 : 0) - z + y * .4 + (b.tipo === 'bloco' || b.tipo === 'fornalha' ? 0 : b.tipo === 'roda' ? 9 : 5); if (!s || n < s.n) s = { n, b }; }
    if (!s) s = { b: m.blocos[0] }; m.banco = { x: s.b.x, z: s.b.z, y: s.b.h + U * .5 };
  }

  // ---------- máquinas: andar e bater ----------
  passoMaquina(m, dt) {
    m.t += dt; if (m.fase === 'montando') { m.corpo.x = m.x; m.corpo.z = m.z; if (m.t > .42) m.fase = 'caindo'; return; }
    if (m.fase === 'caindo') { m.vy -= 40 * dt; m.y += m.vy * dt; if (m.y <= 0) { m.y = 0; m.vy = 0; m.fase = 'viva'; this.posicionar(m, 0); this.ev('chegou', { x: m.x, z: m.z, r: m.raio + .8 }); for (const b of this.mobs) { const dx = b.x - m.x, dz = b.z - m.z, d = Math.hypot(dx, dz); if (!b.morto && d < m.raio + .8 + b.r) { if (b.mob !== 'barril') this.ferir(b, 16, { modo: 'impacto' }); this.lancar(b, dx || .1, dz, 9, 5); } } for (const h of this.herois) if (!h.monta && Math.hypot(h.x - m.x, h.z - m.z) < m.raio) this.empurrar(h, h.x - m.x || .1, h.z - m.z, 5); } else this.posicionar(m, 0); return; }
    for (const k of ['efT', 'turbo', 'casca', 'voando']) if (m[k] > 0) m[k] = Math.max(0, m[k] - dt); if (!m.efT) m.ef = null; if (m.pane > 0 && (m.pane -= dt) <= 0) return this.explodirMaquina(m); const tb = m.tb = m.pane > 0 ? 1.7 : m.turbo > 0 ? 1.45 : 1, C = m.comando;
    // alvo e cabeças
    let alvo = null, md = 1e9; for (const b of this.mobs) if (!b.morto && b.mob !== 'barril' && b.nasce <= 0) { const d = Math.hypot(b.x - m.x, b.z - m.z); if (d < md) { md = d; alvo = b; } } m.alvo = alvo; m.dAlvo = md;
    for (const G of m.grupos.values()) {
      if (G.tipo === 'rotor') { G.vel += (9.5 * tb - G.vel) * Math.min(1, dt * 1.6); G.ang += G.vel * dt; continue; }
      const p = C && C.mira ? { x: C.mira[0], z: C.mira[1] } : alvo && md < 11 ? alvo : null; let soma = m.ang, g = G.pai; while (g) { soma += m.grupos.get(g).ang; g = m.grupos.get(g).pai; }
      const [ox, oz] = rodar(G.lx, G.lz, m.ang), quer = p ? angDe(p.x - m.x - ox, p.z - m.z - oz) : soma; G.ang += limita(difAng(quer - soma, G.ang), -6.5 * tb * dt, 6.5 * tb * dt);
    }
    this.guiar(m, dt, tb);
    // chão
    let apoio = 0, n = 0; for (const b of m.blocos) if (!b.ly && !b.gira) { n++; if (this.firme(this.em(b.x, b.z))) apoio++; }
    if (m.voando > 0) { m.y += (.35 - m.y) * Math.min(1, dt * 6); m.vy = 0; } else if (m.y > 0 || m.vy > 0 || apoio < n * .38) { m.vy -= GRAV * dt; m.y += m.vy * dt; if (m.y <= 0 && m.y > -.6 && apoio >= n * .38) { if (m.vy < -6) this.ev('chegou', { x: m.x, z: m.z, r: m.raio }); m.y = 0; m.vy = 0; } }
    if (m.y < -.6) { for (const h of this.herois) if (h.monta === m) this.descerDa(h); m.w += dt * 3; } if (m.y < -5) { this.ev('abismo', { x: m.x, z: m.z }); this.ev('maquinaCaiu', { m }); return this.recolher(m, true); }
    m.ang += m.w * dt; m.x += m.vx * dt; m.z += m.vz * dt; this.posicionar(m, dt); if (m.y > -.5) this.paredes(m); if (m.fim) return; m.corpo.x = m.x; m.corpo.z = m.z;
    this.contatos(m, dt); for (const b of m.blocos.slice()) { if (m.fim) return; const f = ARMAS[b.tipo]; if (f && m.blocos.includes(b)) f.call(this, m, b, dt, tb); b.coice = Math.max(0, b.coice - dt * 5); }
    for (const h of this.herois) if (!h.monta && !(h.queda > 0) && h.y < 1) for (const b of m.blocos) if (!b.ly || b.ly === 1) { const dx = h.x - b.x, dz = h.z - b.z, d = Math.hypot(dx, dz); if (d < .56 && d > .01) { this.deslizar(h, dx / d * (.56 - d), dz / d * (.56 - d), false); } }
  }
  /** Motor e direção. Sem piloto, caça sozinha e evita beirada. */
  guiar(m, dt, tb) {
    let gas = 0, leme = 0; const C = m.comando, [fx, fz] = rodar(0, -1, m.ang), chao = m.y < .15;
    if (m.rodas) {
      let qx = 0, qz = 0;
      if (C) { qx = C.dx; qz = C.dz; if (qx || qz) { const d = difAng(angDe(qx, qz), m.ang); if (Math.abs(d) > 2.3 && Math.hypot(m.vx, m.vz) < 2) { gas = -.7; leme = -limita(difAng(d + Math.PI, 0) * 3, -1, 1); } else { leme = limita(d * 3.4, -1, 1); gas = Math.abs(d) > 1.1 ? .45 : 1; } } }
      else {
        const a = m.alvo, r = this.rudeus && !this.rudeus.caiu ? this.rudeus : this.herois[0]; let px, pz, para = 0;
        if (a && m.dAlvo < 15) { px = a.x; pz = a.z; para = m.dist; if (!this.reta(m.x, m.z, a.x, a.z) && this.cMob) { const p = this.descer(this.cMob, m.x, m.z); if (p) { const p2 = this.descer(this.cMob, p[0], p[1]) || p; [px, pz] = p2; para = 0; } } } else if (r) { px = r.x; pz = r.z; para = 3.2; }
        if (px !== undefined) {
          const dx = px - m.x, dz = pz - m.z, d = Math.hypot(dx, dz), dif = difAng(angDe(dx, dz), m.ang); if (d > para) { leme = limita(dif * 3, -1, 1); gas = Math.abs(dif) > 1.3 ? .35 : Math.abs(dif) > .6 ? .6 : 1; } else { leme = limita(dif * 2, -1, 1); if (d < para * .6) gas = -.6; }
          const v = Math.hypot(m.vx, m.vz), olha = m.raio * .75 + .35 + v * .3, s = gas < 0 ? -1 : 1; if (!(m.voando > 0)) for (const l of [-.5, 0, .5]) { const c = this.em(m.x + fx * olha * s + fz * l, m.z + fz * olha * s - fx * l); if (!this.firme(c)) { m.re = Math.max(m.re, .35); break; } }
          if (gas && v < .35) m.travado += dt; else m.travado = Math.max(0, m.travado - dt * 2); if (m.travado > .9) { m.travado = 0; m.re = .8; m.reL = Math.random() < .5 ? -1 : 1; } if (m.re > 0) { m.re -= dt; gas = -.75; leme = -leme || m.reL || 0; const c = this.em(m.x - fx * (m.raio + .4), m.z - fz * (m.raio + .4)); if (!this.firme(c) || this.solida(c)) gas = 0; }
        }
      }
    }
    m.gas = gas; if (!chao) return; let vf = m.vx * fx + m.vz * fz, vl = m.vx * fz - m.vz * fx; const jato = m.jato > this.t;
    if (m.rodas) { const quer = gas * m.vel * tb, k = Math.min(1, dt * (2 + m.rodas * 5 / m.massa)); if (!jato || quer > vf) vf += (quer - vf) * k; vl *= Math.exp(-(jato ? 1.5 : 7) * dt); const giro = leme * (2.9 + 2 / Math.max(1, m.massa * .2)); m.w += (giro - m.w) * Math.min(1, dt * (m.rodas > 1 ? 9 : 3)); if (m.torto) m.w -= m.torto * vf * dt * 5; }
    else { const v = Math.hypot(vf, vl), q = Math.max(0, v - dt * (jato ? 4 : 13)) / (v || 1); vf *= q; vl *= q; m.w *= Math.exp(-(jato ? 1 : 5) * dt); }
    m.vx = fx * vf + fz * vl; m.vz = fz * vf - fx * vl; const v = Math.hypot(m.vx, m.vz); if (v > 14) { m.vx *= 14 / v; m.vz *= 14 / v; }
    if (C && m.rodas && !jato && !(m.voando > 0)) this.frear(m);
  }
  /** Com piloto, o carro para na beirada e desliza ao longo dela. Só o rojão ou o vento da Mine passam do limite. */
  frear(m) {
    const base = m.blocos.filter(b => !b.ly && !b.gira), apoio = (x, z) => base.reduce((s, b) => { const c = this.em(b.x + x, b.z + z); return s + (!c || this.firme(c) || this.solida(c) ? 1 : 0); }, 0), ja = apoio(0, 0), min = base.length * .7, X = m.vx * .16, Z = m.vz * .16, livre = (x, z) => { const q = apoio(x, z); return q >= min || (ja < min && q >= ja); };
    if (livre(X, Z)) return; if (livre(X, 0)) m.vz = 0; else if (livre(0, Z)) m.vx = 0; else m.vx = m.vz = 0;
  }
  paredes(m) {
    const R = .33; for (const b of m.blocos.slice()) {
      if (b.gira && b.gira !== b.key || b.ly > 1) continue; const i0 = Math.floor(b.x), j0 = Math.floor(b.z);
      for (let i = i0 - 1; i <= i0 + 1; i++) for (let j = j0 - 1; j <= j0 + 1; j++) {
        const c = this.at(i, j); if (c && !this.solida(c)) continue; const px = limita(b.x, i, i + 1), pz = limita(b.z, j, j + 1); let nx = b.x - px, nz = b.z - pz, d = Math.hypot(nx, nz); if (d > R) continue; if (d < .001) { nx = m.x - b.x; nz = m.z - b.z; d = Math.hypot(nx, nz) || 1; nx /= d; nz /= d; d = -.2; } else { nx /= d; nz /= d; }
        const pen = R - d; m.x += nx * pen; m.z += nz * pen; for (const q of m.blocos) { q.x += nx * pen; q.z += nz * pen; }
        const rx = b.x - m.x, rz = b.z - m.z, vn = (m.vx + m.w * rz) * nx + (m.vz - m.w * rx) * nz; if (vn >= 0) continue; const v = -vn, rn = nx * rz - nz * rx;
        if (c && c.bloco && c.bloco.solido && v * m.massa * (b.tipo === 'espinhos' ? 1.8 : 1) > 62) { this.romperMuro(c, -nx, -nz); m.vx *= .8; m.vz *= .8; continue; }
        if (c && c.b === 'C' && v * m.massa * (['espinhos', 'punho', 'placa'].includes(b.tipo) ? 1.8 : 1) > 40) { this.quebrarParede(c); m.vx *= .7; m.vz *= .7; continue; }
        const J = 1.2 * v / (1 / m.massa + rn * rn / m.inercia); m.vx += nx * J / m.massa; m.vz += nz * J / m.massa; m.w += J * rn / m.inercia;
        if (v > 3.5) this.ev('batida', { x: px, y: b.h, z: pz, v }); if (b.tipo === 'barril' && v > 4) return this.perderBloco(m, b); if (v > 6.5 && !['espinhos', 'punho'].includes(b.tipo)) this.ferirBloco(m, b, (v - 5.5) * (b.tipo === 'placa' ? 5 : 9)); if (m.fim) return;
      }
    }
    for (const o of this.maqs) if (o !== m && o.fase === 'viva' && Math.hypot(o.x - m.x, o.z - m.z) < o.raio + m.raio) for (const a of m.blocos) for (const b of o.blocos) { if (Math.abs(a.h - b.h) > .5) continue; const dx = a.x - b.x, dz = a.z - b.z, d = Math.hypot(dx, dz); if (d < .6 && d > .01) { const p = (.6 - d) * .5; m.x += dx / d * p; m.z += dz / d * p; m.vx += dx / d * p * 6; m.vz += dz / d * p * 6; } }
  }
  contatos(m, dt) {
    for (const q of this.mobs) {
      if (q.morto || q.nasce > 0 || Math.hypot(q.x - m.x, q.z - m.z) > m.raio + q.r + .5) continue;
      for (const b of m.blocos) {
        if (b.h - .33 > q.y + q.alt + .05 || b.h + .33 < q.y - .1) continue; let nx = q.x - b.x, nz = q.z - b.z; const R = q.r + .32; if (Math.abs(nx) > R || Math.abs(nz) > R) continue; const d = Math.hypot(nx, nz) || .01; if (d > R) continue; nx /= d; nz /= d;
        const s = m.massa + q.massa, pen = R - d, c = this.em(q.x + nx * (pen + q.r * .85), q.z + nz * (pen + q.r * .85)), preso = this.solida(c) && q.y < 1; if (!preso) { q.x += nx * pen * m.massa / s; q.z += nz * pen * m.massa / s; } if (!b.gira || preso) { const f = preso ? pen : pen * q.massa / s; m.x -= nx * f; m.z -= nz * f; }
        const v = (b.vx - q.vx) * nx + (b.vz - q.vz) * nz; if (v < .6) continue; const esp = b.tipo === 'espinhos' && b.dx * nx + b.dz * nz > .1, k = 'c' + m.id;
        if (preso && v > 1.5 && (q.hits.prensa || 0) < this.t) { q.hits.prensa = this.t + .25; const muro = c && c.bloco && c.bloco.tipo; this.ferir(q, (6 + v * 2.5) * (muro ? 2.4 : 1), { modo: 'impacto' }); this.ev('pancada', { x: q.x, y: .5, z: q.z, v: 6 }); if (muro) this.bigorna(q, muro); if (q.morto) break; }
        const massaV = m.massa / s; if (q.vx * nx + q.vz * nz < v) { q.vx += nx * v * 1.1 * massaV; q.vz += nz * v * 1.1 * massaV; } if (!b.gira) { const J = v * q.massa / s * .7; m.vx -= nx * J; m.vz -= nz * J; }
        if (v > 3 && (q.hits[k] || 0) < this.t) {
          q.hits[k] = this.t + .3; const forte = (b.tipo === 'placa' ? 1.4 : 1) * (esp ? this.golpe(m, b, q.x, q.z, nx, nz, q) : m.selo ? this.golpe(m, null, q.x, q.z, nx, nz, q) : 1); if (q.morto) break; if (b.tipo === 'barril' && v > 4) { this.perderBloco(m, b); return; }
          this.ferir(q, esp ? (v - 1.5) * 9 * forte : (v - 2.2) * 3.6 * forte, { modo: esp ? 'corte' : 'impacto', dx: nx, dz: nz }); this.ev('pancada', { x: q.x - nx * q.r, y: b.h, z: q.z - nz * q.r, v: v + (esp ? 2 : 0) }); if (!q.morto) { this.lancar(q, nx, nz, v * 1.35 * forte * (q.massa > 3 ? 1.5 : 1), Math.min(6, v * .75)); this.somar(q, m.ef, .6, nx, nz); }
        } if (q.morto) break;
      }
    }
  }
  /** Magia da Mine na máquina: todas as armas passam a bater com o elemento, e alguns mexem na própria máquina. */
  temperar(m, ef, dx = 0, dz = 0) {
    if (m.fim || ef === 'arcano' || (m.ultMagia || 0) > this.t) return; m.ultMagia = this.t + .4; const novo = m.ef !== ef; m.ef = ef; m.efT = 12;
    if (ef === 'fogo' || ef === 'magma') m.turbo = 6; if (ef === 'terra') { m.casca = 10; m.pane = 0; for (const b of m.blocos) { b.vida = Math.min(b.P.vida, b.vida + b.P.vida * .5); this.avaliar(m, b); } } if (ef === 'ar' && m.rodas) { const [fx, fz] = rodar(0, -1, m.ang); m.vx += fx * 7; m.vz += fz * 7; m.jato = this.t + .5; m.voando = .45; }
    if (ef === 'explosao') { const b = m.blocos.find(q => q.tipo === 'barril'); if (b) return this.perderBloco(m, b); } if (novo) this.ev('temperou', { m, x: m.x, z: m.z, efeito: ef });
  }
  ferirBloco(m, b, d) { if (m.fim || m.pane > 0 || !m.blocos.includes(b)) return; d *= this.estrago; if (b.tipo === 'placa' && (b.dose || b.rel)) this.golpe(m, b, b.x + b.dx * .7, b.z + b.dz * .7, b.dx, b.dz, null); b.vida -= d * (m.casca > 0 ? .35 : 1); b.tremor = this.t + .15; this.ev('lata', { x: b.x, y: b.h, z: b.z }); if (b.vida <= 0) this.perderBloco(m, b); else this.avaliar(m, b); }
  perderBloco(m, b) {
    if (m.fim) return; if (b.tipo === 'fornalha') return this.entrarEmPane(m, b); if (b.tipo === 'barril') this.barrilRunico(m, b); const p = copiar(m.p), antes = new Map(m.blocos.map(q => [q.key, q])); delete p[b.key]; const foi = [b, ...firmar(p).map(([k]) => antes.get(k))];
    for (const q of foi) if (q !== b || b.tipo !== 'barril') this.ev('peca', { tipo: q.tipo, x: q.x, y: q.h, z: q.z, vx: q.vx, vz: q.vz, ang: m.ang }); this.erguer(m, p); this.posicionar(m, 0); if (b.tipo !== 'barril') this.ev('perdeu', { m, tipo: b.tipo, n: foi.length, x: b.x, y: b.h, z: b.z }); if (b.tipo === 'barril') this.explodir(b.x, b.h, b.z, m.ef === 'explosao' ? 3.8 : 2.9, 85, 11, { tudo: true, ef: m.ef });
  }
  morrerMaquina(m) { for (const q of m.blocos) this.ev('peca', { tipo: q.tipo, x: q.x, y: q.h, z: q.z, vx: q.vx + (q.x - m.x) * 5, vz: q.vz + (q.z - m.z) * 5, ang: m.ang }); const n = m.blocos.filter(b => b.tipo === 'barril').length; this.recolher(m, true); this.ev('maquinaMorreu', { m }); this.explodir(m.x, .6, m.z, 2.2 + n * .4, 35 + n * 40, 9, { ef: m.ef }); }

  // ---------- quebrar e consertar ----------
  /** 0 inteira, 1 amassada, 2 quase caindo. Mudou de estado, a tela remonta a peça. */
  avaliar(m, b) { const f = b.vida / b.P.vida, e = f < .34 ? 2 : f < .67 ? 1 : 0; if (e !== (b.est || 0)) { if (e > (b.est || 0)) this.ev('amassou', { m, x: b.x, y: b.h, z: b.z, e }); b.est = e; m.versao++; } }
  /** Sem Fornalha a máquina ainda dá uma última arrancada antes de explodir. Dá tempo de pular, de jogá-la nos inimigos ou de salvar no martelo. */
  entrarEmPane(m, b) { b.vida = 1; b.est = 2; m.versao++; m.pane = 2.4; this.ev('pane', { m, x: m.x, z: m.z }); }
  explodirMaquina(m) { const h = this.herois.find(q => q.monta === m), antes = this.abates; if (h) { this.descerDa(h); h.dash = 0; h.dor = 0; this.ferirHeroi(h, 22); this.empurrar(h, h.x - m.x || .1, h.z - m.z, 8); } this.morrerMaquina(m); if (this.abates - antes >= 3) this.facanha('bomba'); }
  /** Martelo: cuida das três peças piores. Sem nenhuma ruim, ou a cada três batidas, põe de volta uma que caiu. */
  consertar(m) {
    m.batidas = (m.batidas || 0) + 1; m.turbo = Math.max(m.turbo, 2); if (m.pane > 0) { m.pane = 0; const b = m.blocos.find(q => q.tipo === 'fornalha'); b.vida = b.P.vida * .4; this.avaliar(m, b); this.facanha('triz'); return this.ev('salvou', { m, x: m.x, z: m.z }); }
    const ruins = m.blocos.filter(b => b.vida < b.P.vida * .98).sort((a, b) => a.vida / a.P.vida - b.vida / b.P.vida).slice(0, 3); for (const b of ruins) { b.vida = Math.min(b.P.vida, b.vida + 32); this.avaliar(m, b); this.ev('consertou', { x: b.x, y: b.h, z: b.z }); }
    if (ruins.length && m.batidas % 3) return; const k = Object.keys(m.p0).find(k => !m.p[k] && m.p0[k][0] !== 'barril' && m.p[m.p0[k][2]]); if (!k) return ruins.length || this.ev('texto', { x: m.x, z: m.z, texto: 'Está inteira' });
    const p = copiar(m.p); p[k] = [...m.p0[k]]; this.erguer(m, p); this.posicionar(m, 0); const b = m.blocos.find(q => q.key === k); b.vida = b.P.vida * .5; this.avaliar(m, b); this.ev('remontou', { m, tipo: b.tipo, x: b.x, y: b.h, z: b.z });
  }
  /** Chamar de novo traz a mesma máquina, com os estragos e a magia guardada. */
  herdar(m, velha) { this.erguer(m, copiar(velha.p)); for (const b of m.blocos) { const v = velha.blocos.find(q => q.key === b.key); if (v) Object.assign(b, { vida: v.vida, est: v.est, carga: v.carga, dose: v.dose }); } m.jaTeve = velha.jaTeve; m.herdou = true; }
  inteireza(m) { let v = 0, t = 0; for (const k in m.p0) t += PARTES[m.p0[k][0]].vida; for (const b of m.blocos) v += Math.max(0, b.vida); return v / t; }

  // ---------- tiros ----------
  passoTiros(dt) {
    for (const t of this.tiros.slice()) {
      t.vida -= dt; if (t.g) t.vy -= t.g * dt; t.x += t.vx * dt; t.y += t.vy * dt; t.z += t.vz * dt; const c = this.em(t.x, t.z), fora = () => this.tiros.splice(this.tiros.indexOf(t), 1); let bateu = false;
      if (t.tipo === 'pedra') {
        for (const h of this.herois) if (!h.caiu && !h.monta && Math.hypot(h.x - t.x, h.z - t.z) < .42 && h.y < 1.1) { const l = Math.hypot(t.vx, t.vz); if (h.escudo && -(t.vx * h.dx + t.vz * h.dz) / l > .2) this.devolver(t, h.dx, h.dz); else { this.ferirHeroi(h, t.dano, t.vx, t.vz); bateu = true; } }
        if (t.tipo === 'pedra') for (const m of this.maqs) for (const b of m.blocos) if (!bateu && Math.hypot(b.x - t.x, b.z - t.z) < .45 && Math.abs(b.h - t.y) < .5) { this.ferirBloco(m, b, t.quebra || t.dano); bateu = true; }
      } else for (const q of this.mobs) if (!q.morto && !(t.foi && t.foi.has(q)) && Math.hypot(q.x - t.x, q.z - t.z) < q.r + t.r && t.y > q.y - .3 && t.y < q.y + q.alt + .3) {
        t.quem = q;         const l = Math.hypot(t.vx, t.vz) || 1, dx = t.vx / l, dz = t.vz / l; if (t.tipo === 'bala') { bateu = true; break; } if (q.mob === 'barril') { this.estourarBarril(q); bateu = true; break; }
        this.ferir(q, t.dano * (t.dose ? 2.5 : 1), { modo: 'tiro', dx, dz }); if (!q.morto) { this.lancar(q, dx, dz, t.imp || 1.6, 0, 0); this.somar(q, t.ef, .4, dx, dz); } if (t.fura-- > 0) (t.foi ||= new Set()).add(q); else { bateu = true; break; }
      }
      const parede = (!c || this.solida(c)) && t.y < .95 && t.y > -.2;
      if (bateu || parede || (t.y < .05 && this.firme(c)) || t.vida <= 0 || t.y < -3) { fora(); if ((t.magia || t.dose) && t.y > -1) this.abrirTiro(t, parede); if (c && c.b === 'C' && parede && t.tipo === 'virote') { c.dura = (c.dura ?? 5) - .12; if (c.dura <= 0) this.quebrarParede(c); } if (t.tipo === 'bala' && t.y > -1) this.explodir(t.x, Math.max(.2, t.y), t.z, t.ef === 'explosao' ? 2.3 : 1.55, 26, 8, { ef: t.ef, dono: t.dono }); else this.ev('faisca', { x: t.x, y: t.y, z: t.z }); }
    }
  }
  devolver(t, dx, dz) { t.tipo = 'devolvida'; t.vx = dx * 13; t.vz = dz * 13; t.dano = 24; t.imp = 6; t.vida = 2; t.fura = 0; this.facanha('devolvida'); this.ev('faisca', { x: t.x, y: t.y, z: t.z }); }
}

// ---------- o que cada peça faz ----------
const alcanca = (b, q, folga = .3) => b.h + folga > q.y && b.h - folga < q.y + q.alt;
const ARMAS = {
  serra(m, b, dt, tb) {
    const x = b.x + b.dx * .42, z = b.z + b.dz * .42, h = b.h + b.dy * .42; b.cortando = false; b.t -= dt;
    for (const q of this.mobs) if (!q.morto && q.nasce <= 0 && Math.hypot(q.x - x, q.z - z) < .46 + q.r && h + .3 > q.y && h - .35 < q.y + q.alt) {
      if ((q.hits[b.key] || 0) > this.t) { b.cortando = true; continue; } q.hits[b.key] = this.t + .1 / tb; b.cortando = true; const dx = q.x - m.x, dz = q.z - m.z, l = Math.hypot(dx, dz) || 1, v = Math.hypot(b.vx, b.vz);
      if (q.mob === 'barril') { this.estourarBarril(q); continue; } const forte = this.golpe(m, b, q.x, q.z, dx / l, dz / l, q); if (q.morto) continue; const trava = q.escudo; this.ferir(q, (4.2 + v * .4) * tb * forte, { modo: 'corte', dx: dx / l, dz: dz / l, quieto: true }); this.ev('corte', { x: (q.x + x) / 2, y: Math.max(.2, h), z: (q.z + z) / 2, dx: -b.dz, dz: b.dx, b: q }); if (trava > 0 && q.escudo < trava) { this.ferirBloco(m, b, 2.6); if (m.fim || !m.blocos.includes(b)) return; } if (!q.morto) { this.somar(q, m.ef, .22, dx / l, dz / l); q.vx *= .8; q.vz *= .8; } if (m.fim) return;
    }
    const c = this.em(x + b.dx * .2, z + b.dz * .2); if (c && c.b === 'C' && b.ly < 2) { b.cortando = true; c.dura = (c.dura ?? 5) - dt * 5; if (b.t < 0) { b.t = .1; this.ev('faisca', { x, y: h, z }); } if (c.dura <= 0) this.quebrarParede(c); }
  },
  punho(m, b, dt, tb) {
    if (b.fase) { b.ext += ((b.fase === 1 ? 1.15 : 0) - b.ext) * Math.min(1, dt * (b.fase === 1 ? 38 : 7)); b.t -= dt; if (b.t <= 0) { if (b.fase === 1) { b.fase = 2; b.t = .35; } else { b.fase = 0; b.cd = .75 / tb; b.ext = 0; } } if (b.fase !== 1 || b.deu) return; b.deu = true;
      let n = 0, forte = 0; for (const q of this.mobs) { if (q.morto || q.nasce > 0) continue; const rx = q.x - b.x, rz = q.z - b.z, f = rx * b.dx + rz * b.dz, l = Math.abs(rx * b.dz - rz * b.dx); if (b.dy ? Math.hypot(rx, rz) > .7 : f < 0 || f > 1.7 + q.r || l > .42 + q.r || !alcanca(b, q, .4)) continue; n++; if (q.mob === 'barril') { this.lancar(q, b.dx, b.dz, 14, 4); continue; } forte ||= this.golpe(m, b, q.x, q.z, b.dx, b.dz, q); if (q.morto) continue; this.ferir(q, 20 * tb * forte, { modo: 'impacto', dx: b.dx, dz: b.dz }); if (!q.morto) { this.somar(q, m.ef, 1, b.dx, b.dz); this.lancar(q, b.dx, b.dz, b.dy ? 2 : 11 * tb, b.dy ? 12 : 4); } }
      const c = this.em(b.x + b.dx * 1.1, b.z + b.dz * 1.1); if (c && c.b === 'C' && b.ly < 2) { this.quebrarParede(c); n++; } this.ev(n ? 'pancada' : 'soco', { x: b.x + b.dx * 1.1, y: b.h, z: b.z + b.dz * 1.1, v: 10 }); m.vx -= b.dx * 5 / m.massa; m.vz -= b.dz * 5 / m.massa; return; }
    if ((b.cd -= dt) > 0) return; let vai = m.comando && m.comando.fogo; if (!vai) for (const q of this.mobs) { if (q.morto || q.nasce > 0) continue; const rx = q.x - b.x, rz = q.z - b.z, f = rx * b.dx + rz * b.dz, l = Math.abs(rx * b.dz - rz * b.dx); if (b.dy ? Math.hypot(rx, rz) < .6 && q.y > b.h : f > 0 && f < 1.35 + q.r && l < .35 + q.r && alcanca(b, q, .4)) { vai = true; break; } }
    if (!vai) { const c = this.em(b.x + b.dx * .9, b.z + b.dz * .9); vai = c && c.b === 'C' && b.ly < 2; } if (vai) { b.fase = 1; b.t = .14; b.deu = false; }
  },
  mola(m, b, dt, tb) {
    b.ext += (0 - b.ext) * Math.min(1, dt * 6); if ((b.cd -= dt * tb) > 0) return; const x = b.x + b.dx * .35, z = b.z + b.dz * .35; let n = 0;
    for (const q of this.mobs) if (!q.morto && q.nasce <= 0 && Math.hypot(q.x - x, q.z - z) < .5 + q.r && b.h + b.dy * .4 + .4 > q.y && b.h - .4 < q.y + q.alt) { n++; const up = b.dy > 0, l = Math.hypot(q.x - m.x, q.z - m.z) || 1; if (q.mob !== 'barril') this.ferir(q, 4 * (n === 1 ? this.golpe(m, b, q.x, q.z, b.dx, b.dz, q) : 1), { modo: 'impacto' }); if (!q.morto) { this.somar(q, m.ef, 1, b.dx, b.dz); this.lancar(q, up ? (q.x - m.x) / l : b.dx, up ? (q.z - m.z) / l : b.dz, up ? 4 : 9.5 * tb, up ? 12 : 9.5); } }
    for (const h of this.herois) if (!h.monta && !h.caiu && !(h.queda > 0) && !b.dy && Math.hypot(h.x - x, h.z - z) < .72 && !h.escudo) { n++; h.vx = b.dx * 14.5; h.vz = b.dz * 14.5; h.dor = .5; }
    if (n) { b.ext = 1; b.cd = .5; this.ev('mola', { x, y: b.h, z }); m.vx -= b.dx * 3 / m.massa; m.vz -= b.dz * 3 / m.massa; }
  },
  repetidora(m, b, dt, tb) {
    if ((b.cd -= dt * tb) > 0) return; const C = m.comando, q = C ? null : this.naMira(b, 9, .8, .5); if (!q && !(C && C.fogo)) return; b.cd = .17; b.coice = 1;
    const d = q ? Math.max(.6, Math.hypot(q.x - b.x, q.z - b.z)) : 7, [dx, dz] = rodar(q ? (q.x - b.x) / d : b.dx, q ? (q.z - b.z) / d : b.dz, (Math.random() - .5) * .09), vy = b.dy && !q ? 17 : ((q ? q.y + q.alt * .5 : .55) - b.h) / d * 17;
    this.tiros.push({ tipo: 'virote', x: b.x + dx * .3, y: b.h + .02, z: b.z + dz * .3, vx: dx * 17, vy, vz: dz * 17, dano: 5.5, ef: m.ef, vida: .62, r: .12, fura: m.ef === 'estilhacos' ? 4 : 0, dono: m }); this.municiar(m, b, this.tiros[this.tiros.length - 1]); this.ev('virote', { x: b.x + dx * .5, y: b.h, z: b.z + dz * .5 });
  },
  canhao(m, b, dt, tb) {
    if ((b.cd -= dt * tb) > 0) return; const C = m.comando; const alvo = C ? null : this.naMira(b, 11, .9, 1.1);
    if (!(C && C.fogo) && !alvo) return; b.cd = 1.9; b.coice = 1.6; const d = alvo ? Math.hypot(alvo.x - b.x, alvo.z - b.z) : C.mira ? limita((C.mira[0] - b.x) * b.dx + (C.mira[1] - b.z) * b.dz, 2, 11) : 6, V = 13, t = d / V, g = 15;
    this.tiros.push({ tipo: 'bala', x: b.x + b.dx * .6, y: b.h + .1, z: b.z + b.dz * .6, vx: (alvo ? (alvo.x - b.x) / d : b.dx) * V, vy: (.35 - b.h) / t + .5 * g * t, vz: (alvo ? (alvo.z - b.z) / d : b.dz) * V, g, dano: 0, ef: m.ef, vida: 3, r: .2, dono: m }); this.municiar(m, b, this.tiros[this.tiros.length - 1]); this.ev('tiro', { x: b.x + b.dx * .7, y: b.h, z: b.z + b.dz * .7 }); m.vx -= b.dx * 16 / m.massa; m.vz -= b.dz * 16 / m.massa; m.w -= (b.dx * (b.z - m.z) - b.dz * (b.x - m.x)) * 6 / m.inercia;
  },
  emissor(m, b, dt, tb) {
    const C = m.comando, A = 3.7; let vai = C && C.fogo; if (!vai) for (const q of this.mobs) if (!q.morto && q.nasce <= 0 && q.mob !== 'barril' && this.cone(b, q, A, .5)) { vai = true; break; } b.aceso = vai; if (!vai || (b.t -= dt * tb) > 0) return; b.t = .15; const forte = this.golpe(m, b, b.x + b.dx * 2.7, b.z + b.dz * 2.7, b.dx, b.dz, null), ef = m.ef || 'fogo';
    for (const q of this.mobs) if (!q.morto && q.nasce <= 0 && this.cone(b, q, A, .46)) { const dx = q.x - b.x, dz = q.z - b.z, l = Math.hypot(dx, dz) || 1; this.ferir(q, (ef === 'gelo' || ef === 'agua' ? 1.4 : 2.6) * forte, { modo: ef === 'fogo' || ef === 'magma' ? 'fogo' : 'magia', dx: dx / l, dz: dz / l, quieto: true }); if (!q.morto) { this.somar(q, ef, ef === 'gelo' ? .17 : .25, dx / l, dz / l); q.vx += dx / l * .5; q.vz += dz / l * .5; } }
    for (let k = 1; k < 4; k++) this.naCasa(this.em(b.x + b.dx * k, b.z + b.dz * k), ef, .5, b.dx, b.dz);
  },
  bobina(m, b, dt, tb) {
    this.eletrificar(b, dt); if ((b.cd -= dt * tb) > 0) return; let q = null, md = 3.7; for (const o of this.mobs) if (!o.morto && o.nasce <= 0 && o.mob !== 'barril') { const d = Math.hypot(o.x - b.x, o.z - b.z) - (o.molhado > 0 ? 1 : 0); if (d < md) { md = d; q = o; } } if (!q) return; b.cd = .85;
    let px = b.x, py = b.h + .45, pz = b.z, n = 0, molhados = 0; const foi = new Set(), forte = this.golpe(m, b, q.x, q.z, (q.x - b.x) / (md || 1), (q.z - b.z) / (md || 1), q, 'dose'); let fim = q; while (q && n < 12) { fim = q; foi.add(q); n++; const w = q.molhado > 0; if (w) molhados++; this.ev('raio', { x0: px, y0: py, z0: pz, x1: q.x, y1: q.y + q.alt * .5, z1: q.z }); px = q.x; py = q.y + q.alt * .5; pz = q.z; const Q = q; this.ferir(Q, (w ? 22 : 11) * forte, { modo: 'raio' }); if (!Q.morto) { Q.tonto = Math.max(Q.tonto, .4); this.somar(Q, m.ef, .5, 0, 0); } if (!w && n >= 3) break; q = null; let d0 = w ? 4.2 : 2.4; for (const o of this.mobs) if (!o.morto && !foi.has(o) && o.nasce <= 0 && o.mob !== 'barril') { const d = Math.hypot(o.x - px, o.z - pz) - (o.molhado > 0 ? 1.2 : 0); if (d < d0) { d0 = d; q = o; } } } if (molhados >= 3) this.facanha('curto'); this.golpe(m, b, fim.x, fim.z, b.dx, b.dz, fim, 'rel');
  },
  ventilador(m, b, dt, tb) {
    if (b.rel && this.mobs.some(q => !q.morto && q.nasce <= 0 && q.mob !== 'barril' && this.cone(b, q, 5, .34))) this.soprarMagia(m, b);
    b.folego = ((b.folego ?? 2.8) - dt); if (b.folego < -1.3) b.folego = 2.8; b.soprando = !!m.comando || b.folego > 0; if (!b.soprando) return; const f = (m.ef === 'ar' ? 1.6 : 1) * tb, A = 5; b.t -= dt; const pulsa = b.t <= 0; if (pulsa) b.t = .3; m.vx -= b.dx * 9 * f * dt / m.massa * 2; m.vz -= b.dz * 9 * f * dt / m.massa * 2;
    for (const q of this.mobs) if (!q.morto && q.nasce <= 0 && this.cone(b, q, A, .34)) { const d = Math.hypot(q.x - b.x, q.z - b.z), k = f * (1 - d / (A + 1.5)) * Math.pow(q.massa, q.mob === 'golem' ? -1.3 : -.7) * (q.flutua > 0 ? 2 : 1); if (q.preso <= 0) { q.vx += b.dx * 46 * k * dt; q.vz += b.dz * 46 * k * dt; } if (Math.hypot(q.vx, q.vz) > 4.5) { q.voo = 1.5; q.caido = Math.max(q.caido, .15); } if (pulsa) { if (q.queima > 0) this.espalhar(q); this.somar(q, m.ef === 'ar' ? null : m.ef, .3, b.dx, b.dz); } }
    for (const t of this.tiros) if (t.tipo === 'pedra' && this.cone(b, { x: t.x, z: t.z, y: t.y - .3, alt: .6, r: .2 }, 3.2, .5)) this.devolver(t, b.dx, b.dz);
    if (!m.rodas || m.comando) for (const h of this.herois) if (!h.monta && !h.escudo && !(h.queda > 0) && this.cone(b, { x: h.x, z: h.z, y: 0, alt: 1.2, r: .3 }, A, .2)) this.empurrar(h, b.dx, b.dz, 7.8);
  },
  ima(m, b, dt, tb) { for (const q of this.mobs) if (!q.morto && q.nasce <= 0 && !MOBS[q.mob].pedra) { const dx = m.x - q.x, dz = m.z - q.z, d = Math.hypot(dx, dz); if (d > 5.2 || d < .3 || q.preso > 0) continue; const f = 15 * tb * (1 - d / 6.5) * Math.pow(q.massa, -.35) * dt; q.vx += dx / d * f; q.vz += dz / d * f; if (MOBS[q.mob].voa) q.y = Math.max(.5, q.y - dt); } },
  rojao(m, b, dt, tb) {
    const C = m.comando; if (b.queima > 0) { b.queima -= dt; const F = 92 * tb, fx = -b.dx * F, fz = -b.dz * F; m.vx += fx / m.massa * dt; m.vz += fz / m.massa * dt; m.w += (fx * (b.z - m.z) - fz * (b.x - m.x)) / m.inercia * dt * .55; m.jato = this.t + .15; if (!b.dy) m.voando = .18; else m.vy -= 0; if (b.queima <= 0) b.cd = 3.4;
      for (const q of this.mobs) if (!q.morto && this.cone(b, q, 1.7, .6)) this.somar(q, m.ef || 'fogo', dt * 4, b.dx, b.dz); return; }
    if ((b.cd -= dt * tb) > 0) return; let vai = C && C.jato; if (!C && m.alvo && m.dAlvo > 1.6 && m.dAlvo < 8.5) { const dx = m.alvo.x - m.x, dz = m.alvo.z - m.z, l = Math.hypot(dx, dz) || 1; vai = b.gira || (-(dx * b.dx + dz * b.dz) / l > .93 && this.reta(m.x, m.z, m.alvo.x + dx / l * 2.5, m.alvo.z + dz / l * 2.5)) || (!m.rodas && true); } if (vai) { b.queima = .85; this.golpe(m, b, b.x + b.dx * 1.1, b.z + b.dz * 1.1, b.dx, b.dz, null); this.ev('rojao', { x: b.x, y: b.h, z: b.z }); }
  },
};
/** Inimigo mais perto dentro do ângulo da peça, com linha de tiro. Do segundo andar para cima, atira por cima de muro. */
Batalha.prototype.naMira = function (b, A, cos, min) { let r = null, md = A; for (const q of this.mobs) { if (q.morto || q.nasce > 0 || q.mob === 'barril') continue; const rx = q.x - b.x, rz = q.z - b.z, d = Math.hypot(rx, rz); if (d < md && d > min && (rx * b.dx + rz * b.dz) / d > cos && (b.ly > 0 || this.livre(b.x, b.z, q.x, q.z, false))) { md = d; r = q; } } return r; };
Batalha.prototype.cone = function (b, q, A, meia) { const rx = q.x - b.x, rz = q.z - b.z, d = Math.hypot(rx, rz); if (d > A + q.r) return false; if (b.dy > 0) return d < 1.3 && q.y > b.h - .2; const k = Math.max(0, d - .3) * .35 + .45; if (b.h - k > q.y + q.alt || b.h + k < q.y) return false; return d < .5 || (rx * b.dx + rz * b.dz) / d > Math.cos(meia + q.r / Math.max(.6, d)); };

const MAPA_ARENA = [
  '###########################',
  '#.........................#',
  '#...s.................s...#',
  '#.........................#',
  '^......##.........##......^',
  '^......##....E....##......^',
  '^.........................^',
  '#..E...               E...#',
  '#......               ....#',
  '#..........................',
  '^.........................^',
  '^......E...........E......^',
  '#.........................#',
  '#...s.................s...#',
  '#.........................#',
  '#                         #',
  '#                         #',
  '#                         #',
  '#                         #',
  '########...........########',
  '########...........########',
  '########...........########',
  '###########CCCCC###########',
  '###########CCCCC###########',
  '#.........................#',
  '#...s.................s...#',
  '#.........................#',
  '#......##.........##......#',
  '#......##....E....##......#',
  '^.........................^',
  '^.........       .........^',
  '^..E......       ......E..^',
  '^.........       .........^',
  '^.........       .........^',
  '^.........       .........^',
  '^.........................^',
  '#......##.........##......#',
  '#......##....E....##......#',
  '#.........................#',
  '#...s.................s...#',
  '#.........................#',
  '#...........r.m...........#',
  '#.........................#',
  '###########################',
].map(l => l.slice(0, 27).replace(/\.$/, '#'));
const MAPA_BANCADA = ['###############', '#.............^', '#.............^', '#.............^', '#...........E.^', '#.............^', '#.m.......    ^', '###############'];

if (typeof module !== 'undefined') Object.assign(module.exports, { Batalha, MOBS, ONDAS, MAPA_ARENA, MAPA_BANCADA, FACANHAS, rodar, compilar });
