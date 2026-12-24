// Simulação do cenário: a magia mexe em casas e corpos, e as casas reagem entre si.
const ABRE_FOGO = new Set(['fogo', 'magma', 'explosao']);
const FRIO = new Set(['agua', 'gelo']);
const PASSO = 1 / 60;

class Mundo {
  /** `linhas`: # parede, . piso, ~ rio, espaço abismo, R raiz, C rocha rachada, W cachoeira, B braseiro, P placa, b ponte. */
  constructor(linhas, opt = {}) {
    this.h = linhas.length; this.w = linhas[0].length;
    this.opt = opt; this.t = 0; this.mana = 100; this.ponte = 0;
    this.formas = []; this.fila = []; this.fx = []; this.corpos = []; this.versao = 0;
    this.casas = [];
    linhas.forEach((l, j) => [...l].forEach((c, i) => {
      const s = { i, j, b: c, x: i + .5, z: j + .5, over: null, fogo: 0, passou: false, bloco: null, gelado: 0, poca: null, aceso: false };
      if ('mrd'.includes(c)) {
        s.b = '.';
        this.corpos.push(this.corpo({ m: 'mine', r: 'rudeus', d: 'alvo' }[c], s.x, s.z));
      }
      this.casas.push(s);
    }));
    this.mine = this.corpos.find(c => c.tipo === 'mine');
    this.rudeus = this.corpos.find(c => c.tipo === 'rudeus');
  }
  corpo(tipo, x, z) {
    return { tipo, x, z, ox: x, oz: z, sx: x, sz: z, vx: 0, vz: 0, y: 0, r: tipo === 'alvo' ? .36 : .3, dx: 0, dz: -1, ix: 0, iz: 0,
      vida: 60, morto: 0, queima: 0, congelado: 0, preso: 0, cego: 0, tonto: 0, flutua: 0, queda: 0, infusao: null, infT: 0, escudo: false, golpe: 0 };
  }
  at(i, j) { return i < 0 || j < 0 || i >= this.w || j >= this.h ? null : this.casas[j * this.w + i]; }
  em(x, z) { return this.at(Math.floor(x), Math.floor(z)); }
  solida(c) { return !c || c.b === '#' || c.b === 'C' || c.b === 'B' || c.b === 'R' || (c.bloco && c.bloco.solido); }
  andavel(c) {
    if (this.solida(c)) return false;
    if (c.b === '.' || c.b === 'P') return true;
    if (c.b === 'b') return this.ponte > 0 && (this.t - this.ponte) > (this.fimPonte - c.j) * .16;
    return !!c.over;
  }
  mudou() { this.versao++; }
  ev(type, d = {}) { this.fx.push({ type, ...d }); }

  // ---------- lançar ----------
  conjurar(feitico, quem, mx, mz) {
    const dx = mx - quem.x, dz = mz - quem.z, l = Math.hypot(dx, dz) || 1;
    quem.dx = dx / l; quem.dz = dz / l;
    const aliado = quem === this.mine ? this.rudeus : this.mine;
    const ctx = { x: quem.x, z: quem.z, dx: dx / l, dz: dz / l, mx, mz, dono: quem, prof: 0, forca: 1,
      noAliado: !!aliado && Math.hypot(aliado.x - mx, aliado.z - mz) < .75 };
    this.ev('conjurar', { x: quem.x, z: quem.z, efeito: feitico.raizes[0] && feitico.raizes[0].efeito });
    feitico.raizes.forEach(n => this.soltar(n, ctx));
  }

  soltar(no, ctx, repetida) {
    if (this.formas.length > 150) return;
    const g = no.glifos, tem = k => g.has(k), forca = ctx.forca * (1 + (no.nivel - 1) * .35);
    const base = { no, dono: ctx.dono, prof: ctx.prof, forca, t: 0, x: ctx.x, z: ctx.z, dx: ctx.dx, dz: ctx.dz, tocou: new Map(), pulso: 0, ctx };
    const poe = f => { this.formas.push(f); this.ev('nasce', { f }); return f; };
    const leque = (n, a) => n === 1 ? [0] : [-a, 0, a];
    const gira = a => { const c = Math.cos(a), s = Math.sin(a); return { dx: ctx.dx * c - ctx.dz * s, dz: ctx.dx * s + ctx.dz * c }; };
    this.ev('no', { key: no.key });
    const largo = tem('ampliar');
    if (no.forma === 'dardo') {
      const m = ctx.prof ? 0 : .35;
      for (const a of leque(tem('dividir') ? 3 : 1, ctx.prof ? 2.09 : .28)) {
        const d = gira(a);
        poe({ ...base, ...d, f: 'dardo', tocou: new Map(ctx.ignora ? [[ctx.ignora, 1]] : []), x: ctx.x + d.dx * m, z: ctx.z + d.dz * m, vel: tem('acelerar') ? 17 : 10.5,
          resta: 10, raio: largo ? .34 : .17, area: largo ? 1.5 : .75, rebate: tem('ricochete') ? 2 : 0, fura: tem('atravessar') || no.efeito === 'estilhacos',
          noAliado: ctx.noAliado || ctx.prof > 0, efeito: no.efeito, casa: null, passo: 0 });
      }
    } else if (no.forma === 'sopro') {
      for (const a of leque(tem('dividir') ? 3 : 1, 2.09))
        poe({ ...base, ...gira(a), f: 'sopro', tocou: new Map(), dura: .55, alcance: largo ? 6.4 : 4.6, meia: largo ? .6 : .42, fura: tem('atravessar'), empuxo: tem('acelerar') ? 1.35 : 1, segue: ctx.prof ? null : ctx.dono });
    } else if (no.forma === 'onda') {
      const r = (largo ? 3.7 : 2.3) * (ctx.prof ? .85 : 1);
      if (tem('dividir')) for (const a of [-.95, 0, .95]) { const d = gira(a); poe({ ...base, ...d, tocou: new Map(), f: 'onda', dura: .3, x: ctx.x + d.dx * 2.4, z: ctx.z + d.dz * 2.4, alcance: r * .62 }); }
      else poe({ ...base, f: 'onda', dura: .3, alcance: r });
    } else if (no.forma === 'muro') {
      const n = largo ? 5 : 3, longe = ctx.prof ? .1 : 2.4, px = -ctx.dz, pz = ctx.dx, cs = new Set();
      for (const f of tem('dividir') ? [0, 1.5] : [0]) for (let k = -(n - 1) / 2; k <= (n - 1) / 2; k += .5) {
        const c = this.em(ctx.x + ctx.dx * (longe + f) + px * k, ctx.z + ctx.dz * (longe + f) + pz * k);
        if (c && c.b !== '#') cs.add(c);
      }
      poe({ ...base, f: 'muro', dura: tem('eco') ? 12 : 6, x: ctx.x + ctx.dx * longe, z: ctx.z + ctx.dz * longe, lista: [...cs], tique: 0 });
    } else if (no.forma === 'selo') {
      let x = ctx.x, z = ctx.z;
      if (!ctx.prof) { const l = Math.min(6.5, Math.hypot(ctx.mx - x, ctx.mz - z)); x += ctx.dx * l; z += ctx.dz * l; }
      for (const k of tem('dividir') ? [-1, 0, 1] : [0])
        poe({ ...base, f: 'selo', tocou: new Map(), x: x - ctx.dz * k * 1.3, z: z + ctx.dx * k * 1.3, dura: tem('eco') ? 24 : 12, alcance: largo ? 1.5 : .85, arma: tem('acelerar') ? .05 : .45, usos: tem('ricochete') ? 2 : 1 });
    } else if (no.forma === 'orbita') {
      const host = ctx.preso || (ctx.prof ? null : ctx.dono), n = tem('dividir') ? 6 : 3;
      poe({ ...base, f: 'orbita', host, dura: tem('eco') ? 10 : 5, raio: largo ? 2.3 : 1.45, giro: tem('acelerar') ? 6.4 : 3.6, bolas: Array.from({ length: n }, (_, i) => ({ a: i * Math.PI * 2 / n, viva: true, pausa: 0 })), fura: tem('atravessar') });
    } else if (no.forma === 'elo') {
      const alvo = ctx.dono === this.rudeus ? this.mine : this.rudeus, lim = largo ? 14 : 8;
      if (!alvo || Math.hypot(alvo.x - ctx.x, alvo.z - ctx.z) > lim) { this.ev('texto', { x: ctx.x, z: ctx.z, texto: 'Rudeus está longe' }); return; }
      const f = poe({ ...base, f: 'elo', host: alvo, x: alvo.x, z: alvo.z, de: { x: ctx.x, z: ctx.z }, dura: tem('eco') ? 10 : 5 });
      this.noCorpo(alvo, no.efeito, forca, ctx.dx, ctx.dz, f);
      this.gatilho(f, 'tocar', alvo.x, alvo.z, alvo);
    }
    if (tem('eco') && !repetida && ['dardo', 'sopro', 'onda'].includes(no.forma)) this.fila.push({ t: .5, no, ctx: { ...ctx, forca: ctx.forca * .6 } });
  }

  gatilho(f, tipo, x, z, corpo, dir) {
    for (const e of f.no.elos) if (e.tipo === tipo) {
      this.ev('no', { key: e.key });
      this.soltar(e.filho, { ...f.ctx, x, z, dx: (dir || f).dx, dz: (dir || f).dz, prof: f.prof + 1, preso: corpo || f.host || null, ignora: tipo === 'pulso' ? null : corpo, dono: f.dono, forca: f.ctx.forca * (tipo === 'pulso' ? .7 : 1) });
    }
  }
  pulsar(f, dt, cada, x, z, dir) {
    if (!f.no.elos.some(e => e.tipo === 'pulso')) return;
    f.pulso += dt;
    const c = f.no.glifos.has('acelerar') && f.f !== 'dardo' ? cada / 2 : cada;
    if (f.pulso >= c) { f.pulso -= c; this.gatilho(f, 'pulso', x, z, f.host, dir); }
  }

  // ---------- elemento em casas e corpos ----------
  naCasa(c, ef, forca = 1, dx = 0, dz = 0) {
    if (!c || c.b === '#' || ef === 'arcano') return;
    const b = c.b, quente = ABRE_FOGO.has(ef);
    if (quente && b === 'R' && !c.fogo) this.acender(c);
    if (quente && c.over && c.over.tipo === 'raiz' && !c.fogo) this.acender(c);
    if (quente && c.bloco && c.bloco.tipo === 'raizes' && !c.fogo) this.acender(c);
    if (FRIO.has(ef) && c.fogo) { c.fogo = 0; this.ev('apagar', { x: c.x, z: c.z }); this.mudou(); }
    if ((quente || ef === 'vapor') && c.over && c.over.tipo === 'gelo') { c.over = null; this.ev('derreter', { x: c.x, z: c.z }); this.mudou(); }
    if (quente && c.bloco && c.bloco.tipo === 'gelo') { c.bloco = null; this.ev('derreter', { x: c.x, z: c.z }); this.mudou(); }
    if (quente || ef === 'vapor') c.gelado = 0;
    if (b === '~') {
      const por = { gelo: ['gelo', 10], raizes: ['raiz', Infinity], magma: ['pedra', Infinity], terra: ['terra', 8] }[ef];
      if (por && (!c.over || c.over.tipo === por[0] || (c.over.tipo === 'terra' && por[0] !== 'gelo'))) {
        if (!c.over || c.over.tipo !== por[0]) { this.ev('ponte', { x: c.x, z: c.z, efeito: ef }); this.mudou(); }
        c.over = { tipo: por[0], resta: por[1], nasceu: c.over && c.over.tipo === por[0] ? c.over.nasceu : this.t };
      }
    }
    if ((b === '.' || b === 'P') && ef === 'gelo') { c.gelado = 6; }
    if (b === '.' && ef === 'magma') c.poca = { efeito: ef, resta: 2.6 };
    if ((ef === 'explosao' || ef === 'estilhacos') && b === 'C') { c.b = '.'; this.ev('quebrar', { x: c.x, z: c.z }); this.mudou(); }
    if ((ef === 'explosao' || ef === 'estilhacos') && c.bloco && c.bloco.tipo === 'terra') { c.bloco = null; this.ev('quebrar', { x: c.x, z: c.z }); this.mudou(); }
    if (ef === 'estilhacos' && (b === 'R' || (c.over && c.over.tipo === 'raiz'))) { if (b === 'R') c.b = '.'; else c.over = null; this.ev('cortar', { x: c.x, z: c.z }); this.mudou(); }
    if (b === 'B') {
      if ((ef === 'fogo' || ef === 'magma') && !c.aceso) { c.aceso = true; this.ev('braseiro', { x: c.x, z: c.z }); this.mudou(); }
      if (FRIO.has(ef) && c.aceso) { c.aceso = false; this.mudou(); }
    }
    if (ef === 'ar' && c.fogo > .2) for (const k of [1, 2]) {
      const n = this.em(c.x + dx * k, c.z + dz * k);
      if (n && n.b === 'R' && !n.fogo) this.acender(n);
    }
  }
  acender(c) { c.fogo = 1.35; c.passou = false; this.ev('acender', { x: c.x, z: c.z }); this.mudou(); }

  empurrar(b, dx, dz, v) {
    if (b.escudo) { this.ev('texto', { x: b.x, z: b.z, texto: 'Escudo segura' }); return; }
    if (b.preso > 0) return;
    const ja = b.vx * dx + b.vz * dz, n = Math.max(ja, v);
    b.vx = dx * n; b.vz = dz * n;
  }
  noCorpo(b, ef, forca, dx, dz, f) {
    if (b.queda > 0 || b.morto > 0) return;
    const heroi = b.tipo !== 'alvo';
    const l = Math.hypot(dx, dz) || 1; dx /= l; dz /= l;
    if (b === this.mine && f && f.prof === 0 && f.f !== 'selo') return;
    const v = { ar: 9.6, explosao: 10.5, agua: 4.2 }[ef];
    if (v && !(heroi && ef === 'agua')) this.empurrar(b, dx, dz, v * Math.min(1.35, .6 + forca * .4) * ((f && f.empuxo) || 1));
    if (ef === 'vapor') { if (b.flutua <= 0) this.ev('texto', { x: b.x, z: b.z, texto: 'Flutua' }); b.flutua = 1.6; }
    if (heroi) {
      if (b === this.rudeus && ef !== 'arcano' && ef !== 'ar') { if (b.infusao !== ef) this.ev('infundir', { x: b.x, z: b.z, efeito: ef }); b.infusao = ef; b.infT = 9; }
      return;
    }
    const dano = Math.round({ arcano: 7, fogo: 12, agua: 6, terra: 16, ar: 4, vapor: 6, magma: 18, explosao: 22, gelo: 10, raizes: 7, estilhacos: 17 }[ef] * forca * (b.congelado > 0 && ef !== 'gelo' ? 1.5 : 1));
    b.vida -= dano; b.tremor = .2;
    const estado = { fogo: ['queima', 2.5, 'Queima'], magma: ['queima', 3, 'Derrete'], gelo: ['congelado', 1.8, 'Congela'], raizes: ['preso', 2, 'Preso'], vapor: ['cego', 2, ''], terra: ['tonto', .8, 'Atordoa'] }[ef];
    if (estado) b[estado[0]] = estado[1];
    if (ef === 'fogo' || ef === 'magma') b.congelado = 0;
    this.ev('dano', { x: b.x, z: b.z, dano, efeito: ef, texto: estado ? estado[2] : '' });
    if (b.vida <= 0) { b.morto = 2.2; this.ev('morrer', { x: b.x, z: b.z, efeito: ef }); }
  }
  naArea(x, z, r, ef, forca, f, soCasas) {
    for (const c of this.casas) if (Math.hypot(c.x - x, c.z - z) < r + .3) this.naCasa(c, ef, forca, c.x - x, c.z - z);
    if (!soCasas) for (const b of this.corpos) if (!f.tocou.has(b) && Math.hypot(b.x - x, b.z - z) < r + b.r * .6) {
      f.tocou.set(b, 1);
      let dx = b.x - x, dz = b.z - z;
      if (Math.hypot(dx, dz) < .25) { dx = f.dx; dz = f.dz; }
      this.noCorpo(b, ef, forca, dx, dz, f);
    }
  }
  livre(x0, z0, x1, z1, quente) {
    const d = Math.hypot(x1 - x0, z1 - z0), n = Math.ceil(d / .3);
    for (let k = 1; k < n; k++) {
      const c = this.em(x0 + (x1 - x0) * k / n, z0 + (z1 - z0) * k / n);
      if (this.solida(c) || (quente && c.b === 'W')) return false;
    }
    return true;
  }

  // ---------- passo ----------
  passo(dt = PASSO) {
    this.t += dt;
    this.mana = Math.min(100, this.mana + dt * 15);
    for (const q of this.fila.slice()) if ((q.t -= dt) <= 0) { this.fila.splice(this.fila.indexOf(q), 1); this.soltar(q.no, q.ctx, true); }
    for (const f of this.formas.slice()) if (this.mover(f, dt)) { f.fim = true; this.formas.splice(this.formas.indexOf(f), 1); this.ev('some', { f }); }
    this.reagir(dt);
    for (const b of this.corpos) this.mexer(b, dt);
    if (!this.ponte && this.corpos.some(b => b.tipo !== 'alvo' && b.queda <= 0 && (this.em(b.x, b.z) || {}).b === 'P')) {
      this.ponte = this.t; this.fimPonte = Math.max(...this.casas.filter(c => c.b === 'b').map(c => c.j), 0);
      this.ev('placa', {}); this.mudou();
    }
  }

  mover(f, dt) {
    f.t += dt;
    const ef = f.no.efeito, g = f.no.glifos;
    if (f.f === 'dardo') {
      if (g.has('guiar')) {
        let alvo = null, m = 7;
        for (const b of this.corpos) if (b.tipo === 'alvo' && !b.morto && !f.tocou.has(b)) { const d = Math.hypot(b.x - f.x, b.z - f.z); if (d < m) { m = d; alvo = b; } }
        if (alvo) { const a = Math.atan2(f.dz, f.dx), q = Math.atan2(alvo.z - f.z, alvo.x - f.x), d = Math.atan2(Math.sin(q - a), Math.cos(q - a)), v = a + Math.max(-6 * dt, Math.min(6 * dt, d)); f.dx = Math.cos(v); f.dz = Math.sin(v); }
      }
      const d = f.vel * dt; f.resta -= d; f.passo += d;
      const nx = f.x + f.dx * d, nz = f.z + f.dz * d, c = this.em(nx, nz);
      if (c && c.b === 'W' && (f.efeito === 'fogo' || f.efeito === 'magma')) { f.efeito = 'arcano'; this.ev('chiar', { x: nx, z: nz }); }
      const arma = f.efeito === ef ? ef : 'arcano';
      if (this.solida(c)) {
        this.naArea(nx, nz, f.area * .5, arma, f.forca, f, true);
        this.naCasa(c, arma, f.forca, f.dx, f.dz);
        const lado = Math.floor(nx) !== Math.floor(f.x), topo = Math.floor(nz) !== Math.floor(f.z);
        const volta = { dx: lado ? -f.dx : f.dx, dz: topo ? -f.dz : f.dz };
        this.ev('bater', { x: f.x, z: f.z, efeito: arma });
        if (f.fura && !['#', 'B'].includes(c && c.b) && !this.solida(c)) { f.x = nx; f.z = nz; return false; }
        this.gatilho(f, 'tocar', f.x, f.z, null, f.rebate ? volta : f);
        if (f.rebate-- > 0) { f.dx = volta.dx; f.dz = volta.dz; f.tocou.clear(); return false; }
        this.gatilho(f, 'acabar', f.x, f.z);
        return true;
      }
      f.x = nx; f.z = nz;
      if (g.has('rastro') && c !== f.casa) { f.casa = c; this.naCasa(c, arma, f.forca, f.dx, f.dz); const l = this.em(f.x - f.dz * .7, f.z + f.dx * .7); this.naCasa(l, arma, f.forca, f.dx, f.dz); }
      if (f.passo > 2) { f.passo -= 2; this.gatilho(f, 'pulso', f.x, f.z); }
      for (const b of this.corpos) {
        if (b === f.dono && f.prof === 0) continue;
        if (b.tipo !== 'alvo' && !(f.noAliado && b === this.rudeus)) continue;
        if (b.morto || b.queda > 0 || f.tocou.has(b) || Math.hypot(b.x - f.x, b.z - f.z) > b.r + f.raio) continue;
        f.tocou.set(b, 1);
        this.noCorpo(b, arma, f.forca, f.dx, f.dz, f);
        this.naArea(b.x, b.z, f.area, arma, f.forca, f);
        this.ev('bater', { x: f.x, z: f.z, efeito: arma });
        this.gatilho(f, 'tocar', b.x, b.z, b);
        if (f.fura) continue;
        if (f.rebate-- > 0) { const a = Math.atan2(f.dz, f.dx) + 2.4; f.dx = Math.cos(a); f.dz = Math.sin(a); return false; }
        this.gatilho(f, 'acabar', b.x, b.z);
        return true;
      }
      if (f.resta <= 0) { this.naArea(f.x, f.z, f.area, arma, f.forca, f); this.ev('bater', { x: f.x, z: f.z, efeito: arma }); this.gatilho(f, 'acabar', f.x, f.z); return true; }
      return false;
    }
    if (f.f === 'sopro') {
      if (f.segue) { f.x = f.segue.x; f.z = f.segue.z; }
      const r = f.alcance * Math.min(1, f.t / .18), quente = ef === 'fogo' || ef === 'magma';
      const dentro = (x, z, folga) => { const dx = x - f.x, dz = z - f.z, d = Math.hypot(dx, dz); return d < r + folga && (d < .7 || (dx * f.dx + dz * f.dz) / d > Math.cos(f.meia + folga / Math.max(d, .8))) && (f.fura || this.livre(f.x, f.z, x, z, quente)); };
      for (const c of this.casas) if (!f.tocou.has(c) && dentro(c.x, c.z, .25)) { f.tocou.set(c, 1); this.naCasa(c, ef, f.forca, f.dx, f.dz); }
      for (const b of this.corpos) {
        if (b === f.dono && f.prof === 0) continue;
        if (!dentro(b.x, b.z, b.r)) continue;
        if (!f.tocou.has(b)) { f.tocou.set(b, 1); this.noCorpo(b, ef, f.forca, f.dx, f.dz, f); this.gatilho(f, 'tocar', b.x, b.z, b); }
        else if (ef === 'ar' && !b.escudo && !(b === this.mine && f.prof === 0)) this.empurrar(b, f.dx, f.dz, 7.5 * f.empuxo * (.6 + f.forca * .4));
      }
      this.pulsar(f, dt, .27, f.x + f.dx * r * .7, f.z + f.dz * r * .7);
      if (f.t >= f.dura) { this.gatilho(f, 'acabar', f.x + f.dx * f.alcance, f.z + f.dz * f.alcance); return true; }
      return false;
    }
    if (f.f === 'onda') {
      const r = f.alcance * Math.min(1, f.t / (f.dura * .8)), quente = ef === 'fogo' || ef === 'magma';
      for (const c of this.casas) { const d = Math.hypot(c.x - f.x, c.z - f.z); if (d < r + .25 && !f.tocou.has(c)) { f.tocou.set(c, 1); if (!quente || c.b === 'W' || this.semCachoeira(f, c)) { this.naCasa(c, ef, f.forca, (c.x - f.x) / (d || 1), (c.z - f.z) / (d || 1)); if (g.has('rastro') && c.b === '.' && ef !== 'arcano') c.poca = { efeito: ef, resta: 4 }; } } }
      for (const b of this.corpos) if (!f.tocou.has(b) && Math.hypot(b.x - f.x, b.z - f.z) < r + b.r) {
        f.tocou.set(b, 1);
        if (b === f.dono && f.prof === 0) continue;
        let dx = b.x - f.x, dz = b.z - f.z;
        if (Math.hypot(dx, dz) < .3) { if (f.host === b || f.ctx.preso === b) { dx = f.dx; dz = f.dz; } else { dx = f.dx; dz = f.dz; } }
        if (f.ctx.preso === b && b.tipo !== 'alvo') { if (ef !== 'ar' && ef !== 'explosao') continue; }
        this.noCorpo(b, ef, f.forca, dx, dz, f);
        this.gatilho(f, 'tocar', b.x, b.z, b, { dx: dx / (Math.hypot(dx, dz) || 1), dz: dz / (Math.hypot(dx, dz) || 1) });
      }
      this.pulsar(f, dt, .14, f.x, f.z);
      if (f.t >= f.dura) { this.gatilho(f, 'acabar', f.x, f.z); return true; }
      return false;
    }
    if (f.f === 'muro') {
      const solido = { terra: 'terra', gelo: 'gelo', raizes: 'raizes' }[ef];
      if (!f.pronto) {
        f.pronto = true;
        for (const c of f.lista) {
          this.naCasa(c, ef, f.forca, f.dx, f.dz);
          const ocupada = this.corpos.some(b => this.em(b.x, b.z) === c);
          if (solido && (c.b === '.' || c.b === 'P') && !ocupada) { c.bloco = { tipo: solido, solido: true, resta: f.dura, nasceu: this.t }; this.mudou(); }
        }
        f.vivas = f.lista.filter(c => solido ? c.bloco : c.b !== '#' && c.b !== 'B');
      }
      f.tique -= dt;
      if (f.tique <= 0 && !solido) { f.tique = .5; for (const c of f.vivas) this.naCasa(c, ef, f.forca, f.dx, f.dz); f.tocou.clear(); }
      for (const b of this.corpos) if (!f.tocou.has(b) && f.lista.some(c => Math.hypot(c.x - b.x, c.z - b.z) < (solido ? .95 : .65))) {
        f.tocou.set(b, 1);
        if (!solido) this.noCorpo(b, ef, f.forca * .6, f.dx, f.dz, { ...f, prof: 1 });
        this.gatilho(f, 'tocar', b.x, b.z, b);
      }
      this.pulsar(f, dt, 1.4, f.x, f.z);
      if (f.t >= f.dura) { this.gatilho(f, 'acabar', f.x, f.z); return true; }
      return false;
    }
    if (f.f === 'selo') {
      if (f.t > f.arma) {
        if (f.t > (f.pausa || 0)) for (const b of this.corpos) if (!b.morto && b.queda <= 0 && Math.hypot(b.x - f.x, b.z - f.z) < f.alcance * .75) {
          f.tocou.clear(); f.usos--; f.pausa = f.t + 1;
          this.ev('estourar', { x: f.x, z: f.z, r: f.alcance, efeito: ef });
          for (const o of this.corpos) if (Math.hypot(o.x - f.x, o.z - f.z) < f.alcance + .3) this.noCorpo(o, ef, f.forca, f.dx, f.dz, f);
          this.naArea(f.x, f.z, f.alcance, ef, f.forca, f, true);
          this.gatilho(f, 'tocar', f.x, f.z, b);
          break;
        }
        this.pulsar(f, dt, 1, f.x, f.z);
      }
      if (f.usos <= 0 || f.t >= f.dura) { this.gatilho(f, 'acabar', f.x, f.z); return true; }
      return false;
    }
    if (f.f === 'orbita') {
      if (f.host && !f.host.morto) { f.x = f.host.x; f.z = f.host.z; }
      for (const o of f.bolas) {
        o.a += f.giro * dt; o.pausa -= dt;
        o.x = f.x + Math.cos(o.a) * f.raio; o.z = f.z + Math.sin(o.a) * f.raio;
        if (!o.viva) continue;
        const c = this.em(o.x, o.z);
        if (g.has('rastro') && c !== o.casa) { o.casa = c; this.naCasa(c, ef, f.forca, -Math.sin(o.a), Math.cos(o.a)); }
        const alvo = o.pausa <= 0 && this.corpos.find(b => b !== f.host && !b.morto && b.queda <= 0 && b.tipo === 'alvo' && Math.hypot(b.x - o.x, b.z - o.z) < b.r + .22);
        const parede = o.pausa <= 0 && c && 'RCB'.includes(c.b) && ef !== 'arcano';
        if (alvo || parede) {
          if (alvo) this.noCorpo(alvo, ef, f.forca, alvo.x - f.x, alvo.z - f.z, f); else this.naCasa(c, ef, f.forca, o.x - f.x, o.z - f.z);
          const l = Math.hypot(o.x - f.x, o.z - f.z) || 1;
          this.ev('bater', { x: o.x, z: o.z, efeito: ef });
          this.gatilho(f, 'tocar', o.x, o.z, alvo || null, { dx: (o.x - f.x) / l, dz: (o.z - f.z) / l });
          if (f.fura) o.pausa = .5; else o.viva = false;
        }
      }
      f.pulso += dt;
      const cada = g.has('acelerar') ? .35 : .7;
      if (f.pulso > cada && f.no.elos.some(e => e.tipo === 'pulso')) { f.pulso -= cada; const v = f.bolas.filter(o => o.viva); const o = v[Math.floor(f.t / cada) % (v.length || 1)]; if (o) this.gatilho(f, 'pulso', o.x, o.z, null, { dx: Math.cos(o.a), dz: Math.sin(o.a) }); }
      if (f.t >= f.dura || !f.bolas.some(o => o.viva)) { this.gatilho(f, 'acabar', f.x, f.z); return true; }
      return false;
    }
    if (f.f === 'elo') {
      f.x = f.host.x; f.z = f.host.z; f.dx = f.host.dx; f.dz = f.host.dz;
      const c = this.em(f.x, f.z);
      if (g.has('rastro') && c !== f.casa) { f.casa = c; this.naCasa(c, ef, f.forca, f.dx, f.dz); }
      this.pulsar(f, dt, .8, f.x, f.z);
      if (f.t >= f.dura) { this.gatilho(f, 'acabar', f.x, f.z, f.host); return true; }
      return false;
    }
    return true;
  }
  semCachoeira(f, c) {
    const n = Math.ceil(Math.hypot(c.x - f.x, c.z - f.z) / .3);
    for (let k = 1; k < n; k++) if ((this.em(f.x + (c.x - f.x) * k / n, f.z + (c.z - f.z) * k / n) || {}).b === 'W') return false;
    return true;
  }

  reagir(dt) {
    for (const c of this.casas) {
      if (c.fogo > 0) {
        c.fogo -= dt;
        if (!c.passou && c.fogo < 1.05) {
          c.passou = true;
          for (const [i, j] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const n = this.at(c.i + i, c.j + j); if (n && !n.fogo && (n.b === 'R' || (n.over && n.over.tipo === 'raiz') || (n.bloco && n.bloco.tipo === 'raizes'))) this.acender(n); }
        }
        if (c.fogo <= 0) { c.fogo = 0; if (c.b === 'R') c.b = '.'; if (c.over && c.over.tipo === 'raiz') c.over = null; if (c.bloco && c.bloco.tipo === 'raizes') c.bloco = null; this.mudou(); }
      }
      if (c.over && c.over.resta !== Infinity && (c.over.resta -= dt) <= 0) { c.over = null; this.ev('derreter', { x: c.x, z: c.z }); this.mudou(); }
      if (c.bloco && (c.bloco.resta -= dt) <= 0) { c.bloco = null; this.mudou(); }
      if (c.gelado > 0) c.gelado -= dt;
      if (c.poca) {
        const antes = Math.ceil(c.poca.resta * 2); c.poca.resta -= dt;
        if (Math.ceil(c.poca.resta * 2) !== antes) for (const b of this.corpos) if (b.tipo === 'alvo' && !b.morto && this.em(b.x, b.z) === c) this.noCorpo(b, c.poca.efeito, .4, 0, 0, null);
        if (c.poca.resta <= 0) c.poca = null;
      }
    }
  }

  mexer(b, dt) {
    for (const k of ['queima', 'congelado', 'preso', 'cego', 'tonto', 'golpe', 'tremor']) if (b[k] > 0) b[k] = Math.max(0, b[k] - dt);
    if (b.infT > 0 && (b.infT -= dt) <= 0) b.infusao = null;
    if (b.morto > 0) { if ((b.morto -= dt) <= 0) Object.assign(b, { morto: 0, vida: 60, x: b.ox, z: b.oz, vx: 0, vz: 0, queima: 0, congelado: 0, preso: 0, queda: 0 }); return; }
    if (b.queda > 0) {
      b.y -= dt * 6;
      if ((b.queda -= dt) <= 0) { Object.assign(b, { queda: 0, x: b.sx, z: b.sz, y: 0, vx: 0, vz: 0, flutua: 0 }); this.ev('voltar', { x: b.x, z: b.z }); }
      return;
    }
    if (b.queima > 0 && b.tipo === 'alvo') { b.tq = (b.tq || 0) + dt; if (b.tq > .5) { b.tq = 0; b.vida -= 3; this.ev('dano', { x: b.x, z: b.z, dano: 3, efeito: 'fogo', texto: '' }); if (b.vida <= 0) { b.morto = 2.2; this.ev('morrer', { x: b.x, z: b.z, efeito: 'fogo' }); return; } } }
    const vel = Math.hypot(b.vx, b.vz), ar = vel > 3.2 || b.flutua > 0;
    b.noAr = ar;
    const aqui = this.em(b.x, b.z);
    b.anda = 0;
    if ((b.ix || b.iz) && vel < 2 && !b.preso) {
      const l = Math.hypot(b.ix, b.iz), v = (b.escudo ? 1.7 : 3.7) * Math.min(1, l);
      b.dxAnda = b.ix / l; b.dzAnda = b.iz / l; b.anda = v;
      this.deslizar(b, b.dxAnda * v * dt, b.dzAnda * v * dt, b.flutua > 0);
    }
    if (vel > .05) {
      const k = !ar && aqui && (aqui.gelado > 0 || (aqui.over && aqui.over.tipo === 'gelo')) ? .8 : ar ? 1.9 : 4.5;
      this.deslizar(b, b.vx * dt, b.vz * dt, ar);
      const q = Math.exp(-k * dt); b.vx *= q; b.vz *= q;
    } else b.vx = b.vz = 0;
    if (b.flutua > 0) b.flutua -= dt;
    const alto = Math.max(b.flutua > 0 ? .55 : 0, Math.min(.8, Math.max(0, vel - 3.2) * .16));
    b.y += (alto - b.y) * Math.min(1, dt * 12);
    const c = this.em(b.x, b.z);
    if (!ar && !this.andavel(c)) {
      if (this.solida(c)) this.soltarDaParede(b);
      else { b.queda = .75; this.ev(c.b === '~' ? 'mergulho' : 'abismo', { x: b.x, z: b.z }); }
    } else if (!ar && c && (c.b === '.' || c.b === 'P') && !c.bloco) { b.sx = b.x; b.sz = b.z; }
  }
  soltarDaParede(b) { b.x = b.sx; b.z = b.sz; }
  deslizar(b, dx, dz, voa) {
    const cabe = (x, z) => {
      for (const [i, j] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
        const c = this.em(x + i * b.r * .7, z + j * b.r * .7);
        if (this.solida(c)) return false;
      }
      return voa || this.andavel(this.em(x, z)) || !this.andavel(this.em(b.x, b.z));
    };
    if (cabe(b.x + dx, b.z)) b.x += dx; else if (Math.abs(b.vx) > 1) b.vx = 0;
    if (cabe(b.x, b.z + dz)) b.z += dz; else if (Math.abs(b.vz) > 1) b.vz = 0;
  }

  /** Caminho por onde dá para andar, até a casa alcançável mais perto do destino. */
  rota(b, x, z) {
    const ini = this.em(b.x, b.z); if (!ini) return [];
    const veio = new Map([[ini, null]]), fila = [ini]; let melhor = ini, md = Infinity;
    while (fila.length) {
      const c = fila.shift(), d = Math.hypot(c.x - x, c.z - z);
      if (d < md) { md = d; melhor = c; }
      for (const [i, j] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        const n = this.at(c.i + i, c.j + j);
        if (n && !veio.has(n) && !n.fogo && this.andavel(n) && !(n.over && n.over.resta < 2)) { veio.set(n, c); fila.push(n); }
      }
    }
    const r = []; for (let c = melhor; c && c !== ini; c = veio.get(c)) r.unshift(c);
    return r;
  }
  martelo(b) {
    if (b.golpe > 0 || b.queda > 0) return;
    b.golpe = .38;
    const x = b.x + b.dx * .85, z = b.z + b.dz * .85, ef = b.infusao || 'arcano';
    const c = this.em(x, z);
    if (c && c.b === 'C') { c.b = '.'; this.ev('quebrar', { x: c.x, z: c.z }); this.mudou(); }
    const f = { tocou: new Map([[b, 1], [this.mine, 1]]), dx: b.dx, dz: b.dz, prof: 1, f: 'martelo' };
    this.naArea(x, z, .75, ef, 1.3, f);
    this.ev('bater', { x, z, efeito: ef });
  }
}

const SALA = [
  '###########',
  '##...B...##',
  '##.......##',
  '#         #',
  '#WWWWWWWWW#',
  '#         #',
  '#.........#',
  '#..d...d..#',
  '#....d....#',
  '#....P....#',
  '#.........#',
  '#   bbb   #',
  '#   bbb   #',
  '#   bbb   #',
  '#.........#',
  '#.........#',
  '#.........#',
  '##C#RRR#C##',
  '#.#RRRRR#.#',
  '#..RRRRR..#',
  '#....R....#',
  '#.........#',
  '#~~~~~~~~~#',
  '#~~~~~~~~~#',
  '#~~~~~~~~~#',
  '#.........#',
  '#...r.m...#',
  '#.........#',
  '###########',
];
const BANCADA = [
  '..~~~..RR..',
  '..~~~..RR..',
  '..~~~...R..',
  '.m~~~...d.B',
  '..~~~r.....',
  '..~~~..d.C.',
  '..~~~....C.',
];
/** Para onde Mine mira na bancada, para o resultado aparecer. */
function miraBancada(feitico, w) {
  const n = feitico.raizes[0];
  if (n && n.forma === 'selo') return n.efeito === 'arcano' && !n.elos.some(e => e.tipo === 'tocar') ? [6.6, 3] : [w.rudeus.x, w.rudeus.z];
  return [8.5, 3.5];
}

if (typeof module !== 'undefined') module.exports = { Mundo, SALA, BANCADA, PASSO, miraBancada };
