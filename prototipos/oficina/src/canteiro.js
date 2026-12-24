// O mundo da Mine com construções dentro: a magia mexe nas máquinas e as máquinas mexem no cenário.
// Letras a mais no mapa: X caixote, T tomada de giro, G portão, a autômato.
const RETOS = [[0, -1], [1, 0], [0, 1], [-1, 0]];
const gira4 = (dx, dz, k) => { for (; k > 0; k--) [dx, dz] = [-dz, dx]; return [dx, dz]; };
const CARGA_CAMPO = 36;

/** Casas e direções de um projeto posto no mundo. O pivô é o meio da base. */
function planta(o, ci, cj, k) {
  const ks = Object.keys(o.blocos).map(ler), meio = i => { const v = ks.map(q => q[i]); return Math.round((Math.min(...v) + Math.max(...v)) / 2); };
  const px = meio(0), pz = meio(2);
  return Object.entries(o.blocos).map(([key, [tipo, d]]) => { const [x, y, z] = ler(key), [dx, dz] = gira4(x - px, z - pz, k); return { key, tipo, dir: (d + k) % 4, i: ci + dx, j: cj + dz, y }; });
}

class Canteiro extends Mundo {
  constructor(linhas, opt) {
    super(linhas, opt);
    this.obras = []; this.caixas = []; this.torque = 0; this.id = 0; this.portao = { prog: 0, trava: 0, casas: [] }; this.tomada = null;
    for (const c of this.casas) {
      if (c.b === 'X') { c.b = '.'; this.porCaixa(c, c); }
      if (c.b === 'T') { c.b = '.'; c.tomada = true; this.tomada = c; }
      if (c.b === 'G') { c.b = '.'; c.portao = true; this.portao.casas.push(c); }
      if (c.b === 'a') { c.b = '.'; const a = this.corpo('alvo', c.x, c.z); a.auto = true; a.vida = 45; a.dorme = true; a.bate = Math.random(); this.corpos.push(a); }
    }
  }
  porCaixa(c, casa) { c.caixa = { i: c.i, j: c.j, x: c.x, z: c.z, casa }; this.caixas.push(c.caixa); }
  get aberto() { return this.portao.prog > .55; }
  solida(c) {
    if (this._alto) return !c || !!(c.col && c.col.some((b, y) => b && y && b.obra !== this._alto)); // tiro alto passa por cima de tudo
    if (super.solida(c)) return true;
    return !!(c.tomada || (c.portao && !this.aberto) || c.caixa || c.haste || (c.col && c.col[0] && !(c.col[0].tipo === 'passarela' && !c.col[1])));
  }

  // ---------- pôr e tirar ----------
  checar(o, ci, cj, k) {
    const ps = planta(o, ci, cj, k); let msg = null;
    for (const b of ps) {
      const c = this.at(b.i, b.j);
      b.ok = !!c && c.b !== '#' && !(c.col && c.col[b.y]) && !c.portao && !c.tomada && (b.y > 0 || (!this.solida(c) && (c.b === '.' || c.b === 'P' || (c.over && c.over.resta === Infinity && c.over.tipo !== 'passarela'))));
      if (!b.ok) msg = !c || c.b === '#' || this.solida(c) ? 'Espaço ocupado' : 'Precisa de chão firme';
    }
    return { ps, ok: !msg, msg };
  }
  /** Casas que cada máquina alcança dali. Usado pelo holograma. */
  alcance(b) {
    const [dx, dz] = RETOS[b.dir], casas = [], em = (n, l = 0) => this.at(b.i + dx * n - dz * l, b.j + dz * n + dx * l), alto = b.y > 0;
    const reta = n => { for (let q = 1; q <= n; q++) { const c = em(q); if (!c || c.b === '#') { if (alto && c) continue; break; } casas.push(c); if (!alto && this.solida(c)) break; } };
    if (b.tipo === 'ventilador') reta(alto ? 7 : 5);
    if (b.tipo === 'bocal') for (const [n, ls] of [[1, [0]], [2, [-1, 0, 1]], [3, [-1, 0, 1]]]) for (const l of ls) { const c = em(n, l); if (c && c.b !== '#') casas.push(c); }
    if (b.tipo === 'passarela') for (let q = 1; q <= 4; q++) { const c = em(q); if (!c || (this.solida(c))) break; casas.push(c); }
    if (b.tipo === 'pistao') reta(2);
    if (b.tipo === 'canhao') reta(8);
    if (['broca', 'acoplador', 'roda'].includes(b.tipo)) { const c = em(1); if (c) casas.push(c); }
    const c = em(1), bom = b.tipo === 'roda' ? this.corre(c) : b.tipo === 'acoplador' ? !!(c && (c.tomada || (c.col && c.col[0] && BLOCOS[c.col[0].tipo].fam === 'g'))) : b.tipo === 'passarela' ? casas.some(q => q.b === '~' || q.b === ' ') : null;
    return { casas, dx, dz, bom };
  }
  corre(c) { return !!c && ((c.b === '~' && !c.over) || c.b === 'W'); }

  implantar(o, ci, cj, k) {
    const { ps, ok, msg } = this.checar(o, ci, cj, k); if (!ok || !o.valido) return { erro: msg || o.problemas[0].texto };
    while (this.obras.length && this.obras.reduce((s, q) => s + q.lida.carga, 0) + o.carga > CARGA_CAMPO) { this.ev('texto', { x: this.obras[0].cx, z: this.obras[0].cz, texto: 'Reciclada: passou da Carga' }); this.desmontar(this.obras[0]); }
    const ob = { id: ++this.id, lida: o, k, nasce: this.t, ligada: true, calor: 0, calorT: 0, pavio: 0, apagada: 0, emprestimo: 0, presa: 0, desl: { x: 0, z: 0 }, tf: 0, vapor: 0, versao: 0 };
    ob.blocos = ps.map((b, n) => ({ ...b, obra: ob, vida: BLOCOS[b.tipo].vida, forca: 0, ef: null, inf: null, infT: 0, trava: 0, casca: 0, vento: 0, jato: 0, recebe: 0, t: 0, t2: 0, ext: 0, fase: 0, faixa: [], ordem: n }));
    this.obras.push(ob); this.indexar();
    for (const b of this.corpos) if (!b.morto && ob.blocos.some(q => !q.y && q.tipo !== 'passarela' && Math.hypot(q.i + .5 - b.x, q.j + .5 - b.z) < .8)) this.desviar(b);
    this.ev('montar', { obra: ob }); return { obra: ob };
  }
  desviar(b) {
    const c = this.em(b.x, b.z); let m = null, md = 9;
    for (const n of this.casas) { const d = Math.hypot(n.x - b.x, n.z - b.z); if (d < md && this.andavel(n) && (n !== c || !this.solida(c))) { md = d; m = n; } }
    if (m && md > .3) { b.x = m.x; b.z = m.z; }
  }
  desmontar(ob) {
    for (const b of ob.blocos) this.recolher(b);
    this.obras.splice(this.obras.indexOf(ob), 1); ob.fim = true; this.indexar(); this.ev('desmontar', { obra: ob });
  }
  recolher(b) { for (const c of this.casas) { if (c.haste === b) c.haste = null; if (c.over && c.over.dono === b) { c.over = null; this.mudou(); } } b.ext = 0; }
  indexar() {
    for (const c of this.casas) c.col = null;
    for (const o of this.obras) {
      let x = 0, z = 0; o.blocos.forEach(b => { const c = this.at(b.i, b.j); if (c) (c.col ||= [])[b.y] = b; x += b.i + .5; z += b.j + .5; });
      o.cx = x / o.blocos.length; o.cz = z / o.blocos.length;
    }
  }
  perder(b) {
    const o = b.obra, cai = b.tipo === 'fornalha' || !o.lida.fornalha && b.tipo === 'roda';
    this.ev('quebrar', { x: b.i + .5, z: b.j + .5 }); this.recolher(b);
    if (cai) { this.ev('texto', { x: b.i + .5, z: b.j + .5, texto: 'Sem fornalha, tudo cai' }); return this.desmontar(o); }
    let p = tirarBloco(o.lida, b.key);
    const f = [o.lida.fornalha || o.lida.rodas[0]], foi = new Set(f);
    while (f.length) { const k = f.shift(); for (let d = 0; d < 6; d++) { const n = viz(k, d); if (p.blocos[n] && !foi.has(n)) { foi.add(n); f.push(n); } } }
    for (const k of Object.keys(p.blocos)) if (!foi.has(k)) p = tirarBloco(p, k);
    for (const q of o.blocos) if (!p.blocos[q.key]) this.recolher(q);
    o.blocos = o.blocos.filter(q => p.blocos[q.key]); o.lida = lerObra(p, 99); o.versao++; o.tf = 0;
    if (!o.blocos.some(q => !q.y)) return this.desmontar(o);
    this.indexar();
  }
  ferir(b, dano) { b.vida -= b.casca > 0 ? dano * .4 : dano; b.tremor = .2; if (b.vida <= 0 && !b.obra.fim) this.perder(b); }

  // ---------- magia nas peças ----------
  naCasa(c, ef, forca = 1, dx = 0, dz = 0) {
    if (!c) return;
    if (this._bala && c.b === 'C') { c.b = '.'; this.ev('quebrar', { x: c.x, z: c.z }); this.mudou(); }
    if (ef === 'arcano') return;
    if (ef === 'gelo' && (c.tomada || c.portao) && this.portao.casas.length) { if (this.portao.trava <= 0) this.ev('texto', { x: c.x, z: c.z, texto: 'Mecanismo travado' }); this.portao.trava = 10; }
    if (c.caixa && !this._obra && (ef === 'ar' || ef === 'explosao') && !(c.caixa.t > this.t)) { const lado = Math.abs(dx) > Math.abs(dz); this.empurraCaixa(c.caixa, lado ? Math.sign(dx) : 0, lado ? 0 : Math.sign(dz)); }
    if (c.col && c.col[0]) { if (!this._raspa && c.col[0].obra !== this._obra) this.magiaNaObra(c, ef); return; }
    super.naCasa(c, ef, forca, dx, dz);
  }
  naArea(x, z, r, ef, forca, f, soCasas) { const a = this._raspa; this._raspa = f && f.f === 'dardo'; super.naArea(x, z, r, ef, forca, f, soCasas); this._raspa = a; }
  /** A magia entra por onde bater e vai para a peça mais perto que sabe usar aquele elemento. Uma magia, um efeito. */
  magiaNaObra(c, ef) {
    const ali = c.col.find(Boolean), o = ali.obra; if (this.t < ((o.ult ||= {})[ef] || 0)) return;
    const frasco = o.blocos.some(b => b.tipo === 'frasco'), longe = b => Math.hypot(b.i - c.i, b.j - c.j) + b.y * .1;
    const perto = ts => o.blocos.filter(b => ts.includes(b.tipo) && !(frasco && ['bocal', 'canhao'].includes(b.tipo))).sort((a, b) => longe(a) - longe(b))[0];
    const diz = (b, texto) => this.ev('texto', { x: b.i + .5, z: b.j + .5, texto }); o.ult[ef] = this.t + .8;
    if (ef === 'terra') { for (const b of o.blocos) { b.casca = 12; b.vida = BLOCOS[b.tipo].vida; } return diz(ali, 'Reforçada'); }
    if (ef === 'raizes') { o.presa = 6; return diz(ali, 'Amarrada no chão'); }
    if (ef === 'vapor') { o.emprestimo = 6; o.tf = 0; return diz(ali, 'Pressão extra'); }
    const b = perto({ fogo: ['fornalha', ...BOCAS], magma: ['fornalha', ...BOCAS], explosao: ['fornalha', ...BOCAS], agua: ['roda', ...BOCAS], ar: ['ventilador'] }[ef] || BOCAS) || perto(BOCAS);
    if (b && b.tipo === 'fornalha') { if (ef === 'explosao') o.pavio = .25; else this.aticar(o, ef === 'magma' ? 20 : 10); return; }
    if (b && b.tipo === 'roda') { b.jato = 6; return diz(b, 'A água gira a roda'); }
    if (b) { b.inf = ef; b.infT = b.tipo === 'frasco' ? 30 : 16; if (ef === 'ar' && b.tipo === 'ventilador') b.vento = 8; o.tf = 0; return this.ev('infundirPeca', { x: b.i + .5, z: b.j + .5, y: b.y, efeito: ef, nome: BLOCOS[b.tipo].nome }); }
    if (ef === 'agua' && o.lida.fornalha) { o.apagada = 6; o.calor = 0; o.tf = 0; this.ev('apagar', { x: o.cx, z: o.cz }); return diz(ali, 'Fogo apagado'); }
    if (ef === 'gelo') { for (const q of o.blocos) if (TRAVAM.includes(q.tipo)) q.trava = 8; o.tf = 0; return diz(ali, 'Travou no gelo'); }
    o.ult[ef] = 0;
  }
  aticar(o, dura, leve) {
    if (o.apagada > 0) { o.apagada = 0; o.tf = 0; this.ev('texto', { x: o.cx, z: o.cz, texto: 'Fogo aceso' }); return; }
    if (leve) { if (!o.calor) { o.calor = 1; o.calorT = dura; o.sopro = true; } else o.calorT = Math.max(o.calorT, dura); }
    else { if (o.sopro) { o.sopro = false; o.calor = 0; } o.calor++; o.calorT = dura; this.ev('texto', { x: o.cx, z: o.cz, texto: ['', 'Vapor em dobro', 'Mais um e estoura', 'Corre!'][Math.min(3, o.calor)] }); if (o.calor >= 3 && !o.pavio) o.pavio = 1.2; }
    o.tf = 0;
  }
  estourar(o) {
    const f = o.blocos.find(b => b.tipo === 'fornalha') || o.blocos[0], x = f.i + .5, z = f.j + .5;
    this.desmontar(o); this.ev('estouro', { x, z });
    this.naArea(x, z, 2.7, 'explosao', 3, { tocou: new Map(), dx: 0, dz: -1, prof: 1, f: 'bomba' });
    for (const q of this.obras.slice()) for (const b of q.blocos.slice()) if (Math.hypot(b.i + .5 - x, b.j + .5 - z) < 2.8) this.ferir(b, 90);
  }

  // ---------- caixotes ----------
  empurraCaixa(k, di, dj, fila = 0) {
    if (!di && !dj) return false;
    const c = this.at(k.i, k.j), n = this.at(k.i + di, k.j + dj); if (!n) return false;
    if (n.caixa && (fila > 1 || !this.empurraCaixa(n.caixa, di, dj, fila + 1))) return false;
    if (this.solida(n)) return false;
    c.caixa = null; k.i = n.i; k.j = n.j; k.t = this.t + .3; n.caixa = k; this.ev('arrastar', { x: n.x, z: n.z });
    for (const b of this.corpos) if (this.em(b.x, b.z) === n) this.empurrar(b, di, dj, 4);
    return true;
  }
  caixotes(dt) {
    for (const k of this.caixas.slice()) {
      const c = this.at(k.i, k.j), v = Math.min(1, dt * 11); k.x += (c.x - k.x) * v; k.z += (c.z - k.z) * v;
      if (Math.hypot(k.x - c.x, k.z - c.z) > .25 || this.andavelSem(c)) continue;
      c.caixa = null; this.caixas.splice(this.caixas.indexOf(k), 1);
      if (c.b === '~') { c.over = { tipo: 'caixa', resta: Infinity, nasceu: this.t }; this.ev('mergulho', { x: c.x, z: c.z }); this.mudou(); }
      else { this.ev('abismo', { x: c.x, z: c.z }); if (!k.casa.caixa) this.porCaixa(k.casa, k.casa); }
    }
  }
  andavelSem(c) { return c.b === '.' || c.b === 'P' || !!c.over; }

  // ---------- passo ----------
  passo(dt = PASSO) {
    super.passo(dt);
    this.torque = 0;
    for (const o of this.obras.slice()) this.operar(o, dt);
    this.caixotes(dt);
    const p = this.portao;
    if (p.casas.length) {
      const antes = this.aberto; p.trava = Math.max(0, p.trava - dt);
      const embaixo = p.casas.some(c => (c.col && c.col[0]) || this.corpos.some(b => !b.morto && Math.hypot(b.x - c.x, b.z - c.z) < .8));
      if (this.torque > 0) p.prog = Math.min(1, p.prog + dt * this.torque / 5); else if (p.trava <= 0 && !(embaixo && this.aberto)) p.prog = Math.max(0, p.prog - dt / 7);
      p.gira = this.torque; if (antes !== this.aberto) { this.mudou(); this.ev('portao', { aberto: this.aberto }); }
    }
  }
  operar(o, dt) {
    if (this.t - o.nasce < .15 + o.blocos.length * .07) return; // ainda encaixando
    if (o.calorT > 0 && (o.calorT -= dt) <= 0) { o.calor = 0; o.sopro = false; o.tf = 0; }
    for (const k of ['apagada', 'emprestimo', 'presa']) if (o[k] > 0 && (o[k] -= dt) <= 0) { o[k] = 0; o.tf = 0; }
    if (o.pavio > 0 && (o.pavio -= dt) <= 0) return this.estourar(o);
    for (const b of o.blocos) { for (const k of ['trava', 'casca', 'vento', 'jato', 'recebe', 'tremor']) if (b[k] > 0) b[k] = Math.max(0, b[k] - dt); if (b.infT > 0 && (b.infT -= dt) <= 0) b.inf = null; }
    if ((o.tf -= dt) <= 0) {
      o.tf = .12; const extra = {}, frascos = {}, travado = new Set();
      for (const b of o.blocos) {
        if (b.trava > 0) travado.add(b.key);
        if (b.tipo === 'frasco' && b.inf) frascos[b.key] = b.inf;
        if (!o.ligada) continue;
        if (b.tipo === 'roda' && !b.trava) { const [dx, dz] = RETOS[b.dir]; b.corre = b.jato > 0 || this.corre(this.at(b.i + dx, b.j + dz)); if (b.corre) extra[b.key] = 3; }
        if (b.tipo === 'ventilador' && b.vento > 0) extra[b.key] = 3;
        if (b.recebe > 0) extra[b.key] = (extra[b.key] || 0) + 3;
      }
      const S = !o.ligada ? 0 : (o.lida.fornalha && !o.apagada ? VAPOR * (o.calor ? 2 : 1) : 0) + (o.emprestimo ? VAPOR : 0);
      o.fl = fluxo(o.lida, { vapor: S, turbo: o.calor > 0 || o.emprestimo > 0, extra, frascos, travado });
      for (const b of o.blocos) { const r = o.fl.r[b.key]; b.forca = r.forca; b.ef = b.inf || r.ef; b.tem = r.tem; }
    }
    this._obra = o; o.motorAnda = 0;
    for (const b of o.blocos.slice()) { if (o.fim) break; const f = this['op_' + b.tipo]; if (f) f.call(this, b, dt, o); }
    if (!o.fim) this.andar(o, dt);
    this._obra = null;
    if (!o.fim && o.blocos.some(b => !b.y && !this.andavelSem(this.at(b.i, b.j)))) { this.ev('mergulho', { x: o.cx, z: o.cz }); this.ev('texto', { x: o.cx, z: o.cz, texto: 'Afundou' }); this.desmontar(o); }
  }
  frente(b, n = 1, l = 0) { const [dx, dz] = RETOS[b.dir]; return this.at(b.i + dx * n - dz * l, b.j + dz * n + dx * l); }

  op_ventilador(b, dt, o) {
    const f = b.vento > 0 ? Math.max(1.4, b.forca) : b.forca, [dx, dz] = RETOS[b.dir], alto = b.y > 0; b.faixa = [];
    if (!f || b.trava > 0) return;
    const ef = b.ef, quente = ef === 'fogo' || ef === 'magma', n = Math.round(5 * Math.max(.5, Math.min(1.6, f))) + (alto ? 2 : 0);
    for (let q = 1; q <= n; q++) { const c = this.frente(b, q); if (!c) break; if (quente && c.b === 'W') break; if (alto && c.b === '#') continue; b.faixa.push(c); if (!alto && this.solida(c)) break; }
    const fim = b.faixa.length ? Math.max(Math.abs(b.faixa.at(-1).i - b.i), Math.abs(b.faixa.at(-1).j - b.j)) + .5 : 0;
    b.t -= dt; b.t2 -= dt;
    const pulsa = b.t <= 0; if (pulsa) { b.t = .35; for (const c of b.faixa) this.naCasa(c, ef || 'ar', f, dx, dz); }
    if (b.t2 <= 0 && f >= .5) { b.t2 = .6 / f; const c = b.faixa.find(q => q.caixa); if (c) this.empurraCaixa(c.caixa, dx, dz); }
    for (const q of this.corpos) {
      const rx = q.x - b.i - .5, rz = q.z - b.j - .5, frente = rx * dx + rz * dz; if (q.morto || q.queda > 0 || frente < .3 || frente > fim || Math.abs(rx * dz - rz * dx) > .62) continue;
      if (!q.escudo && !q.preso && (!q.auto || this.andavel(this.em(q.x, q.z)))) this.empurrar(q, dx, dz, (q.auto ? 5.8 : 7.8) * Math.min(1.35, Math.sqrt(f))); // autômato é pesado: sai da beira e cai
      if (pulsa && ef && ef !== 'ar' && (q.tipo === 'alvo' || q === this.rudeus)) this.noCorpo(q, ef, .45 * f, dx, dz, { prof: 1, f: 'maquina' });
    }
  }
  op_bocal(b, dt, o) {
    b.faixa = []; if (!b.forca) return;
    const ef = b.ef || 'vapor', [dx, dz] = RETOS[b.dir], n = b.forca > 1.2 ? 4 : 3;
    for (let q = 1; q <= n; q++) for (const l of q === 1 ? [0] : [-1, 0, 1]) { const c = this.frente(b, q, l); if (c && c.b !== '#' && (b.y > 0 || this.livre(b.i + .5 + dx * .7, b.j + .5 + dz * .7, c.x, c.z, false))) b.faixa.push(c); }
    if ((b.t -= dt) > 0) return; b.t = .4;
    for (const c of b.faixa) this.naCasa(c, ef, b.forca, dx, dz);
    for (const q of this.corpos) if (!q.morto && q.queda <= 0 && b.faixa.includes(this.em(q.x, q.z))) this.noCorpo(q, ef, .55 * b.forca, dx, dz, { prof: 1, f: 'maquina' });
  }
  op_canhao(b, dt, o) {
    if (!b.forca || (b.t -= dt) > 0) return;
    const [dx, dz] = RETOS[b.dir], x = b.i + .5, z = b.j + .5; let alvo = null, m = 9;
    for (const q of this.corpos) if (q.tipo === 'alvo' && !q.morto && !(q.queda > 0)) { const d = Math.hypot(q.x - x, q.z - z); if (d < m && ((q.x - x) * dx + (q.z - z) * dz) / d > .3 && (b.y > 0 || this.livre(x + dx * .8, z + dz * .8, q.x, q.z, false))) { m = d; alvo = q; } }
    const l = alvo ? Math.hypot(alvo.x - x, alvo.z - z) : 1, ax = alvo ? (alvo.x - x) / l : dx, az = alvo ? (alvo.z - z) / l : dz;
    b.t = 1 / b.forca; b.mira = Math.atan2(ax, az); b.coice = 1;
    this.soltar({ key: 'x', forma: 'dardo', efeito: b.ef || 'arcano', nivel: 1, glifos: new Set(), elos: [] }, { x: x + ax * .4, z: z + az * .4, dx: ax, dz: az, mx: 0, mz: 0, dono: o, prof: 0, forca: b.ef ? 1.9 : 3.3, noAliado: false });
    const f = this.formas.at(-1); f.bala = true; f.alto = b.y > 0 ? o : null; this.ev('tiro', { x: x + ax * .7, z: z + az * .7, y: b.y });
  }
  mover(f, dt) { if (!f.bala) return super.mover(f, dt); this._alto = f.alto; this._bala = true; this._obra = f.dono; const r = super.mover(f, dt); this._alto = this._obra = null; this._bala = false; return r; }

  op_broca(b, dt, o) {
    b.furando = false; if (!b.forca || b.trava > 0) return;
    const c = this.frente(b), [dx, dz] = RETOS[b.dir], ef = b.ef; if (!c) return;
    const dura = c.b === 'C' ? 1 : c.b === 'R' ? .45 : c.caixa ? 1.2 : c.bloco ? .6 : 0;
    if (dura) {
      b.furando = true; b.t2 += dt * b.forca;
      if (b.t2 >= dura) { b.t2 = 0; if (c.b === 'C' || c.b === 'R') c.b = '.'; if (c.caixa) { this.caixas.splice(this.caixas.indexOf(c.caixa), 1); c.caixa = null; } c.bloco = null; this.ev('quebrar', { x: c.x, z: c.z }); this.mudou(); }
    } else b.t2 = 0;
    if ((b.t -= dt) > 0) return; b.t = .32;
    if (ef) this.naCasa(c, ef, b.forca, dx, dz);
    if (c.col && c.col[0]) { this.ferir(c.col[0], 16 * b.forca); b.furando = true; }
    for (const q of this.corpos) if (!q.morto && q.tipo === 'alvo' && Math.hypot(q.x - c.x, q.z - c.z) < .85) { b.furando = true; this.noCorpo(q, ef || 'arcano', 1.5 * b.forca, dx, dz, { prof: 1, f: 'maquina' }); }
  }
  op_pistao(b, dt) {
    if (b.trava > 0) return;
    b.t -= dt; const f = b.forca, [dx, dz] = RETOS[b.dir];
    if (b.fase === 0) { // recolhido
      if (!f || b.t > 0) return; b.fase = 1; b.t = 0; b.foi = 0; this.ev('soco', { x: b.i + .5 + dx * .6, z: b.j + .5 + dz * .6, y: b.y });
    } else if (b.fase === 1) { // socando
      if (b.t > 0) return; b.t = .09 / Math.max(.6, f);
      const c = this.frente(b, b.foi + 1), max = f > 1.2 ? 3 : 2; let segue = b.foi < max && !!c && c.b !== '#';
      if (segue && !b.y) {
        for (const q of this.corpos) if (!q.morto && Math.hypot(q.x - c.x, q.z - c.z) < .75) { this.empurrar(q, dx, dz, 10.5 * Math.min(1.25, Math.max(.8, f))); if (q.tipo === 'alvo') this.noCorpo(q, b.ef || 'arcano', 2, dx, dz, { prof: 1, f: 'maquina' }); }
        if (c.caixa) segue = this.empurraCaixa(c.caixa, dx, dz); else if (this.solida(c)) { if (c.col && c.col[0]) this.ferir(c.col[0], 30); segue = false; }
      }
      if (segue) { b.foi++; if (!b.y) c.haste = b; } else { b.fase = 2; b.t = .45; }
    } else if (b.fase === 2) { if (b.t <= 0) b.fase = 3; } else { // voltando
      if (b.t > 0) return; b.t = .1; const c = this.frente(b, b.foi); if (c && c.haste === b) c.haste = null; if (--b.foi <= 0) { b.foi = 0; b.fase = 0; b.t = .7 / Math.max(.5, f || 1); }
    }
    b.ext += ((b.foi || 0) - b.ext) * Math.min(1, dt * 22);
  }
  op_passarela(b, dt) {
    b.t -= dt; if (b.trava > 0 || b.t > 0) return;
    const max = 4;
    if (b.forca) {
      if (b.ext >= max) return; const c = this.frente(b, b.ext + 1); if (!c || this.solida(c)) return;
      if ((c.b === '~' || c.b === ' ') && (!c.over || c.over.tipo === 'gelo')) { c.over = { tipo: 'passarela', resta: Infinity, nasceu: this.t, dono: b, dir: b.dir }; this.mudou(); }
      b.ext++; b.t = .16 / b.forca;
    } else if (b.ext > 0) { const c = this.frente(b, b.ext); if (c && c.over && c.over.dono === b) { c.over = null; this.mudou(); } b.ext--; b.t = .16; }
  }
  op_acoplador(b) {
    b.liga = false; if (!b.forca || b.trava > 0) return;
    const c = this.frente(b); if (!c) return;
    if (c.tomada) { this.torque += b.forca; b.liga = true; }
    const v = c.col && c.col[0]; if (v && v.obra !== b.obra && BLOCOS[v.tipo].fam === 'g') { v.recebe = .3; b.liga = true; }
  }
  op_rodas(b, dt, o) { if (b.forca && !b.trava && !o.presa) { if (!o.motorAnda) o.dirAnda = b.dir; o.motorAnda = Math.max(o.motorAnda, b.forca); } }
  andar(o, dt) {
    const d = o.desl, resto = Math.abs(d.x) + Math.abs(d.z), v = 1.7 * Math.min(1.8, o.motorAnda || .8);
    o.rolando = resto > 0; if (resto > 0) { const s = Math.min(resto, v * dt); d.x -= Math.sign(d.x) * Math.min(Math.abs(d.x), s); d.z -= Math.sign(d.z) * Math.min(Math.abs(d.z), s); if (Math.abs(d.x) + Math.abs(d.z) > .001) return; d.x = d.z = 0; }
    if (!o.motorAnda || o.blocos.some(b => b.tipo === 'passarela' && b.ext > 0) || o.blocos.some(b => b.tipo === 'pistao' && b.foi)) return;
    const [dx, dz] = RETOS[o.dirAnda], ocupa = new Set(o.blocos.map(b => b.i + ',' + b.j + ',' + b.y));
    for (const b of o.blocos) {
      const n = this.at(b.i + dx, b.j + dz); if (!n) return; if (ocupa.has(n.i + ',' + n.j + ',' + b.y)) continue;
      if (n.col && n.col[b.y]) return; if (b.y) { if (n.portao && !this.aberto) return; continue; }
      if (n.caixa && !(o.motorAnda > 1 && this.empurraCaixa(n.caixa, dx, dz))) return;
      const meu = n.col && n.col[0] && n.col[0].obra === o; if (!meu && this.solida(n)) return;
      if (!this.andavelSem(n)) return; // freia na beira
      if (n.over && n.over.resta < 1.5) return;
    }
    for (const b of o.blocos) { b.i += dx; b.j += dz; }
    d.x = -dx; d.z = -dz; this.indexar();
    for (const q of this.corpos) if (!q.morto && !(q.queda > 0)) { const c = this.em(q.x, q.z); if (c && c.col && c.col[0] && c.col[0].obra === o && this.solida(c)) { q.x += dx * .9; q.z += dz * .9; const n = this.em(q.x, q.z); if (this.solida(n)) this.desviar(q); } }
  }

  // ---------- gente ----------
  martelo(b) {
    if (b.golpe > 0 || b.queda > 0) return;
    const c = this.em(b.x + b.dx * .95, b.z + b.dz * .95), alvo = c && c.col && c.col.find(Boolean);
    if (!alvo) return super.martelo(b);
    b.golpe = .38; const o = alvo.obra; this.ev('bater', { x: c.x, z: c.z, efeito: b.infusao || 'arcano' });
    for (const q of o.blocos) q.vida = Math.min(BLOCOS[q.tipo].vida, q.vida + 30);
    if (b.infusao) { this.magiaNaObra(c, b.infusao); b.infusao = null; b.infT = 0; } else if (o.lida.fornalha) this.aticar(o, 4, true);
  }
  mexer(b, dt) {
    if (!b.auto) return super.mexer(b, dt);
    if (b.morto > 0) { b.morto = 9; return; }
    const caia = b.queda > 0; this.pensar(b, dt); super.mexer(b, dt);
    if (caia && b.queda <= 0) { b.morto = 9; }
  }
  pensar(b, dt) {
    b.ix = b.iz = 0; if (b.queda > 0 || b.noAr) return;
    const herois = [this.rudeus, this.mine].filter(Boolean);
    if (b.dorme) { if (this.acordados || herois.some(h => h.y < .3 && !(h.queda > 0) && Math.hypot(h.x - b.x, h.z - b.z) < 6.5 && this.andavel(this.em(h.x, h.z)))) { b.dorme = false; this.acordados = true; } else return; }
    if (b.congelado > 0 || b.tonto > 0 || b.cego > 0) return;
    for (const q of this.corpos) if (q !== b && q.auto && !q.morto) { const x = b.x - q.x, z = b.z - q.z, d = Math.hypot(x, z); if (d < .7) this.deslizar(b, (d ? x / d : Math.random() - .5) * dt * 1.5, (d ? z / d : .5) * dt * 1.5, false); }
    let m = 99, alvo = null;
    for (const h of herois) if (!(h.queda > 0)) { const d = Math.hypot(h.x - b.x, h.z - b.z); if (d < m) { m = d; alvo = { x: h.x, z: h.z, h }; } }
    for (const o of this.obras) for (const q of o.blocos) if (!q.y) { const d = Math.hypot(q.i + .5 - b.x, q.j + .5 - b.z) - .3; if (d < m) { m = d; alvo = { x: q.i + .5, z: q.j + .5, q }; } }
    if (!alvo) return;
    b.dx = (alvo.x - b.x) / (m || 1); b.dz = (alvo.z - b.z) / (m || 1); b.bate -= dt;
    if (m < .95) { if (b.bate <= 0) { b.bate = 1; b.golpe = .3; if (alvo.q) this.ferir(alvo.q, 13); else { this.ev('texto', { x: alvo.x, z: alvo.z, texto: alvo.h.escudo ? 'Bloqueou' : 'Ai!' }); if (!alvo.h.escudo) this.empurrar(alvo.h, b.dx, b.dz, 5); } } return; }
    if ((b.tr = (b.tr || 0) - dt) <= 0) { b.tr = .35; b.plano = this.rota(b, alvo.x, alvo.z); }
    let p = b.plano && b.plano[0]; if (p && Math.hypot(p.x - b.x, p.z - b.z) < .25) { b.plano.shift(); p = b.plano[0]; }
    const x = (p ? p.x : alvo.x) - b.x, z = (p ? p.z : alvo.z) - b.z, l = Math.hypot(x, z) || 1; if (p || m < 1.6) { b.ix = x / l * .5; b.iz = z / l * .5; }
  }
}

const OBRA_SALA = [
  '#############',
  '#...........#',
  '#..a..a..a..#',
  '#...........#',
  '#.a.......a.#',
  '#...........#',
  '#...........#',
  '#           #',
  '#           #',
  '#           #',
  '#           #',
  '#...........#',
  '#...........#',
  '#...........#',
  '#...........#',
  '#...........#',
  '#CCC#...#####',
  '#CCC#...#####',
  '#CCC#GGG#T###',
  '#..........~#',
  '#..........~#',
  '#..........~#',
  '#...d......~#',
  '#..........~#',
  '#...~~~~~~~~#',
  '#...~~~~~~~~#',
  '#~~~~~~~~~~~#',
  '#~~~~~~~~~~~#',
  '#...~~~~~~~~#',
  '#.X.........#',
  '#.X.........#',
  '#...........#',
  '#...........#',
  '#....r.m....#',
  '#...........#',
  '#...........#',
  '#############',
];
const OBRA_BANCADA = {
  padrao: ['.............', '.....RR....~~', '......CC...~~', '......X....~~', '.....d.....~~', '...........~~', '.m........r~~'],
  ponte: ['....~~~~.....', '....~~~~.....', '....~~~~.....', '....~~~~..d..', '....~~~~.....', '....~~~~.....', '.m..~~~~..r..'],
  gelo: ['......~~~....', '......~~~....', '......~~~....', '......~~~..d.', '......~~~....', '......~~~....', '.m....~~~..r.'],
  tunel: ['......###....', '......###....', '......CCC....', '......CCC..d.', '......CCC....', '......###....', '.m....###..r.'],
};

if (typeof module !== 'undefined') Object.assign(module.exports, { Canteiro, OBRA_SALA, OBRA_BANCADA, planta });
