// O Autômato Caldeira: uma máquina inimiga feita com as peças do jogador, que quebra em partes.
// Cada parte tem o seu jeito. O braço só cede quando está preso, a boca só engole magia aberta, a placa protege a Fornalha.
const ESCALA_CALDEIRA = .84;
const CORPO_CALDEIRA = {
  '0,0,0': ['fornalha', 0, null], '1,0,0': ['bloco', 0, '0,0,0'], '-1,0,0': ['bloco', 0, '0,0,0'], '0,0,1': ['bloco', 0, '0,0,0'], '1,0,1': ['bloco', 0, '1,0,0'], '-1,0,1': ['bloco', 0, '-1,0,0'],
  '2,0,1': ['roda', 0, '1,0,1'], '-2,0,1': ['roda', 0, '-1,0,1'], '2,0,-1': ['roda', 0, '1,0,-1'], '-2,0,-1': ['roda', 0, '-1,0,-1'], '1,0,-1': ['placa', 0, '1,0,0'], '-1,0,-1': ['placa', 0, '-1,0,0'], '0,0,-1': ['placa', 0, '0,0,0'],
  '1,1,0': ['bloco', 0, '1,0,0'], '-1,1,0': ['bloco', 0, '-1,0,0'], '0,1,0': ['bloco', 0, '0,0,0'], '0,1,-1': ['placa', 0, '0,1,0'], '0,2,0': ['emissor', 0, '0,1,0'],
};
const VIDA_CALDEIRA = { mao: 260, placa: 400, fornalha: 850, boca: 3 };

class Caldeira {
  constructor(m, x, z, ang = 0) {
    Object.assign(this, { m, x, z, ang, y: 0, vx: 0, vz: 0, t: 0, modo: 'parada', tm: 0, vez: 0, pressao: 0, bebeu: 0, espera: .8, parado: false, fim: false, tremor: 0, versao: 0, tamanho: 1, partes: [] });
    const parte = (tipo, vida, r, alt) => { const b = m.criarMob('parte', x, z); Object.assign(b, { parte: tipo, vida, vidaMax: vida, r, alt, nasce: 0, y: 0 }); this.partes.push(b); return b; };
    this.maos = [-1, 1].map(lado => ({ lado, viva: true, parte: parte('mao', VIDA_CALDEIRA.mao, .72, 1.3), x, y: .8, z, estado: 'solta' }));
    this.placa = parte('placa', VIDA_CALDEIRA.placa, .95, 1.7); this.fornalha = parte('fornalha', VIDA_CALDEIRA.fornalha, 1.05, 1.7); this.boca = { viva: true, n: VIDA_CALDEIRA.boca, aberta: 0 };
    for (const o of this.maos) [o.x, o.z] = this.descanso(o); this.arrumar();
  }
  frente() { return [-Math.sin(this.ang), -Math.cos(this.ang)]; }
  aqui(lx, lz) { const [a, b] = rodar(lx, lz, this.ang); return [this.x + a, this.z + b]; }
  descanso(o) { const k = this.tamanho; return this.aqui(o.lado * 1.95 * k, (-.95 + Math.sin(this.t * 2 + o.lado) * .12) * k); }
  ombro(o) { return this.aqui(o.lado * 1.35 * this.tamanho, -.1); }
  get bracos() { return this.maos.filter(o => o.viva); }
  get exposta() { return !this.bracos.length || !this.placa.vida || ['tonta', 'presa'].includes(this.modo); }
  /** A placa e os braços cobrem a Fornalha. Sem os braços, nada cobre. */
  guardaFornalha() { return !this.bracos.length ? 1 : (this.placa.vida ? .12 : .35) + (['tonta', 'presa'].includes(this.modo) ? .15 + .15 * (2 - this.bracos.length) : 0); }
  mudar(modo, d = {}) { this.modo = modo; this.tm = 0; Object.assign(this, d); }

  // ---------- apanhar ----------
  ferir(b, dano, o) {
    if (this.modo === 'pane' || this.fim || this.parado) return 0; const m = this.m;
    if (o.modo === 'magia' && this.boca.viva && this.boca.aberta > 0 && b.parte !== 'fornalha') return this.engasgar();
    if (this.fuga) return this.atrasar(b, dano);
    let k = 1; if (b.parte === 'mao') { const q = this.maos.find(q => q.parte === b); k = q.estado === 'presa' ? 2.3 : q.estado === 'cravada' ? .6 : .12; } if (b.parte === 'fornalha') k = this.guardaFornalha(); if (b.parte === 'placa' && o.modo === 'magia') k = .5;
    const d = dano * k; b.tremor = .15; this.tremor = .12;
    if (k < .3) { if (m.t > (b.som || 0)) { b.som = m.t + .3; m.ev('faisca', { x: b.x, y: b.y + .8, z: b.z }); m.ev('tinido', { x: b.x, z: b.z }); } }
    else if (d >= 9 || m.t > (b.som || 0)) { b.som = m.t + .25; m.ev('feriuChefe', { b, x: b.x, y: b.y + b.alt, z: b.z, dano: Math.round(d) }); }
    b.vida -= d; const est = b.vida < b.vidaMax * .34 ? 2 : b.vida < b.vidaMax * .67 ? 1 : 0; if (est !== (b.est || 0)) { b.est = est; this.versao++; m.ev('amassou', { x: b.x, y: b.y + .8, z: b.z, e: est }); }
    if (b.vida <= 0) this.perder(b); return d;
  }
  /** Gelo ou raiz só pegam o braço que está dentro da água. */
  estado(b, ef) {
    if (b.parte !== 'mao' || !['gelo', 'raizes'].includes(ef)) return; const o = this.maos.find(q => q.parte === b); if (o.estado === 'bebendo') this.prender(o, ef);
  }
  prender(o, ef) { o.estado = 'presa'; o.por = ef; this.mudar('presa', { braco: o, dura: ef === 'gelo' ? 6 : 4 }); this.m.ev('prendeuMao', { x: o.x, z: o.z, ef }); this.jaPrendeu = true; }
  engasgar() {
    this.boca.aberta = 0; if (this.fuga) this.engasgos = (this.engasgos || 0) + 1; else this.boca.n--; for (const a of this.m.avisos) if (a.dono === this) a.cancelado = true; const [x, z] = this.aqui(0, -.8); this.m.ev('engasgou', { x, z, n: this.boca.n });
    if (this.boca.n <= 0) { this.boca.viva = false; this.versao++; this.m.ev('peca', { tipo: 'emissor', x, y: 2, z, vx: 0, vz: 0, ang: this.ang }); this.m.ev('perdeuParte', { parte: 'boca', x, y: 2, z }); }
    if (this.fuga) { this.dist += 2.6; this.espera = 2; } else this.mudar('tonta', { dura: 1.3 }); return 1;
  }
  perder(b) {
    const m = this.m; b.vida = 0; this.versao++; m.ev('perdeuParte', { parte: b.parte, x: b.x, y: b.y + .8, z: b.z });
    if (b.parte === 'fornalha') { b.vida = 1; this.boca.aberta = 0; for (const a of m.avisos) if (a.dono === this) a.cancelado = true; this.mudar('pane'); m.ev('chefePane', { x: this.x, z: this.z }); m.avisar({ tipo: 'circulo', x: this.x, z: this.z, r: 5.4, dura: 3.2, fim: () => this.explodir() }); return; }
    b.morto = 1; if (b.parte === 'mao') { const o = this.maos.find(q => q.parte === b); o.viva = false; m.ev('peca', { tipo: 'punho', x: o.x, y: 1, z: o.z, vx: 0, vz: 0, ang: this.ang }); this.mudar('tonta', { dura: 2.6 }); m.ev('perdeuMao', { restam: this.bracos.length }); }
    else for (const k of ['0,0,-1', '1,0,-1', '-1,0,-1', '0,1,-1']) { const [x, , z] = ler(k), [X, Z] = this.aqui(x * ESCALA_CALDEIRA, z * ESCALA_CALDEIRA); m.ev('peca', { tipo: 'placa', x: X, y: 1, z: Z, vx: 0, vz: 0, ang: this.ang }); }
  }
  explodir() { const m = this.m; this.fim = true; for (const b of this.partes) b.morto = 1; m.explodir(this.x, 1, this.z, 5.2, 120, 14, {}); m.ferirArea((x, z) => Math.hypot(x - this.x, z - this.z) < 5.2, { dano: 34, quebra: 40, imp: 11, x: this.x, z: this.z, poupa: true }); m.ev('chefeCaiu', { x: this.x, z: this.z }); }

  // ---------- mexer ----------
  arrumar() {
    const poe = (b, [x, z], y = 0) => Object.assign(b, { x, z, y, vx: 0, vz: 0, ang: this.ang }); if (this.placa.vida) poe(this.placa, this.aqui(0, -.95)); poe(this.fornalha, this.aqui(0, .35));
    for (const o of this.maos) if (o.viva) poe(o.parte, [o.x, o.z], Math.max(0, o.y - .55));
  }
  /** Leva a mão até um ponto. `k` é a pressa. */
  mao(o, x, y, z, k, dt) { const e = Math.min(1, dt * k); o.x += (x - o.x) * e; o.y += (y - o.y) * e; o.z += (z - o.z) * e; }
  cabe(x, z) { for (let i = 0; i < 10; i++) { const c = this.m.em(x + Math.cos(i * .628) * 1.45, z + Math.sin(i * .628) * 1.45); if (!c || this.m.solida(c) || !this.m.firme(c)) return false; } return true; }
  andar(x, z, v, dt) { const dx = x - this.x, dz = z - this.z, d = Math.hypot(dx, dz); if (d < .12) return true; const p = Math.min(d, v * dt), ux = dx / d * p, uz = dz / d * p; let foi = false; if (this.cabe(this.x + ux, this.z)) { this.x += ux; foi = true; } if (this.cabe(this.x, this.z + uz)) { this.z += uz; foi = true; } this.rodando = v; return !foi; }
  virar(x, z, v, dt) { const d = difAng(angDe(x - this.x, z - this.z), this.ang); this.ang += limita(d, -v * dt, v * dt); return Math.abs(d); }
  /** O alvo é quem está mais perto. Carro com gente em cima conta como gente. */
  alvo() { let r = null, md = 1e9; const ve = (x, z, peso) => { const d = Math.hypot(x - this.x, z - this.z) - peso; if (d < md) { md = d; r = { x, z }; } }; for (const h of this.m.herois) if (!h.caiu && !(h.queda > 0)) ve(h.x, h.z, 1.5); for (const q of this.m.maqs) if (q.fase === 'viva') ve(q.x, q.z, 1); return r; }
  empurrarQuemEncosta() { for (const h of this.m.herois) if (!h.monta && !h.caiu) { const dx = h.x - this.x, dz = h.z - this.z, d = Math.hypot(dx, dz) || 1; if (d < 1.95) this.m.deslizar(h, dx / d * (1.95 - d), dz / d * (1.95 - d), false); } }

  passo(dt) {
    if (this.fim) return; this.t += dt; this.tm += dt; this.rodando = 0; if (this.tremor > 0) this.tremor -= dt; this.boca.aberta = Math.max(0, this.boca.aberta - dt);
    if (this.fuga) this.passoFuga(dt); else { this[this.modo](dt); this.empurrarQuemEncosta(); }
    for (const o of this.maos) if (o.viva && o.estado === 'solta') { const [x, z] = this.descanso(o); this.mao(o, x, .85 * this.tamanho + Math.sin(this.t * 3 + o.lado) * .06, z, 9, dt); } this.arrumar();
  }

  // ---------- os modos ----------
  parada() {}
  tonta() { if (this.tm > this.dura) this.mudar('escolhe', { espera: .5 }); }
  escolhe(dt) {
    const a = this.alvo(); if (!a) return; const longe = Math.hypot(a.x - this.x, a.z - this.z); this.virar(a.x, a.z, 2.6, dt); if (longe > 4.4) this.andar(a.x, a.z, 1.9 + this.pressao * .5, dt); if ((this.espera -= dt * (1 + this.pressao * .35)) > 0) return;
    const roda = this.bracos.length ? ['soco', 'sopro', 'bebe', 'investe', 'soco', 'bebe'] : ['sopro', 'investe', 'investe']; let q = roda[this.vez++ % roda.length]; if (q === 'sopro' && !this.boca.viva) q = this.bracos.length ? 'soco' : 'investe'; this[q + 'Prepara'](a);
  }

  // Soco: a mão sobe, a marca enche, a mão fica cravada no chão por um instante.
  socoPrepara(a) {
    const o = this.bracos.sort((p, q) => Math.hypot(p.x - a.x, p.z - a.z) - Math.hypot(q.x - a.x, q.z - a.z))[0]; o.estado = 'erguida'; const p = { x: a.x, z: a.z }; this.mudar('soco', { braco: o, ponto: p });
    this.m.avisar({ dono: this, tipo: 'circulo', x: a.x, z: a.z, r: 1.7, dura: 1.05, mexe: v => { if (v.t > .5) return; const b = this.alvo() || a, [sx, sz] = this.ombro(o), dx = b.x - sx, dz = b.z - sz, d = Math.hypot(dx, dz) || 1, l = Math.min(d, 4.6); p.x = v.x = sx + dx / d * l; p.z = v.z = sz + dz / d * l; }, fim: () => { o.estado = 'cravada'; o.x = p.x; o.z = p.z; o.y = .35; this.mudar('cravada'); this.m.ev('pisao', { x: p.x, z: p.z, r: 1.8 }); this.m.ferirArea((x, z) => Math.hypot(x - p.x, z - p.z) < 1.8, { dano: 22, quebra: 46, imp: 8, x: this.x, z: this.z }); } });
  }
  soco(dt) { const [x, z] = this.ombro(this.braco), p = this.ponto; this.virar(p.x, p.z, 2, dt); this.mao(this.braco, x + (p.x - x) * .35, 3.1, z + (p.z - z) * .35, 7, dt); }
  cravada() { if (this.tm > 1.5) { this.braco.estado = 'solta'; this.mudar('escolhe', { espera: 1 }); } }

  // Sopro: a boca acende e abre. Magia jogada dentro dela volta.
  soproPrepara() { this.boca.aberta = 9; this.mudar('sopro', { aceso: 0 }); this.m.avisar({ dono: this, tipo: 'cone', x: this.x, z: this.z, ang: this.ang, r: 7, meia: .42, dura: 1.35, mexe: v => { v.x = this.x; v.z = this.z; v.ang = this.ang; }, fim: () => { this.aceso = 1.5; } }); this.m.ev('bocaAbriu', { x: this.x, z: this.z }); }
  sopro(dt) {
    const a = this.alvo(); if (a) this.virar(a.x, a.z, this.aceso > 0 ? .55 : this.tm < .8 ? 2.2 : 0, dt); if (!(this.aceso > 0)) return; this.boca.aberta = .2;
    if ((this.tique = (this.tique || 0) - dt) <= 0) { this.tique = .28; const [fx, fz] = this.frente(), m = this.m, dentro = (x, z) => { const dx = x - this.x, dz = z - this.z, d = Math.hypot(dx, dz); return d < 7 && (dx * fx + dz * fz) / d > Math.cos(.44) && m.livre(this.x, this.z, x, z, false); }; m.ferirArea(dentro, { dano: 11, quebra: 13, imp: 2, x: this.x, z: this.z }); for (const c of m.casas) if (dentro(c.x, c.z)) m.naCasa(c, 'fogo', .6, fx, fz); }
    if ((this.aceso -= dt) <= 0) { this.boca.aberta = 0; this.mudar('escolhe', { espera: 1 }); }
  }

  // Investida: em linha reta até bater. Bateu, fica tonta com a Fornalha à mostra.
  investePrepara(a) { const ang = angDe(a.x - this.x, a.z - this.z); this.mudar('investe', { rumo: ang, corre: 0 }); this.m.avisar({ dono: this, tipo: 'faixa', x: this.x, z: this.z, ang, r: 13, larg: 3.2, dura: 1.15, mexe: v => { if (v.t < .45) { const b = this.alvo() || a; this.rumo = v.ang = angDe(b.x - this.x, b.z - this.z); } }, fim: () => { this.corre = 1.2; this.bateu = new Set(); this.m.ev('rojao', { x: this.x, y: 1, z: this.z }); } }); }
  investe(dt) {
    const dx = -Math.sin(this.rumo), dz = -Math.cos(this.rumo); if (!(this.corre > 0)) { this.virar(this.x + dx, this.z + dz, 5, dt); return; }
    this.ang = this.rumo; this.corre -= dt; const v = 12.5 * dt, X = this.x + dx * v, Z = this.z + dz * v; this.rodando = 12;
    if (!this.cabe(X, Z)) { this.m.ev('batida', { x: this.x + dx * 1.6, y: 1, z: this.z + dz * 1.6, v: 12 }); this.m.ev('pisao', { x: this.x + dx * 1.3, z: this.z + dz * 1.3, r: 1.4 }); return this.mudar('tonta', { dura: 3.1 }); }
    this.x = X; this.z = Z; if (!((this.tique -= dt) > 0)) { this.tique = .3; this.m.ferirArea((x, z) => Math.hypot(x - this.x, z - this.z) < 2.15, { dano: 26, quebra: 42, imp: 11, x: this.x, z: this.z }); } if (this.corre <= 0) this.mudar('escolhe', { espera: .8 });
  }

  // Beber: sem água ela derrete. O braço que entra no canal é a chance.
  bebePrepara() {
    const o = this.bracos[this.bebeu % this.bracos.length], oeste = this.x < this.m.w / 2, rio = this.m.casas.filter(c => c.b === '~'), z = limita(this.z, Math.min(...rio.map(c => c.z)) + 1.5, Math.max(...rio.map(c => c.z)) - 1.5), bx = oeste ? 2.5 : this.m.w - 2.5;
    this.mudar('bebe', { braco: o, poco: { x: bx, z }, beira: { x: oeste ? 5.7 : this.m.w - 5.7, z }, chegou: false });
  }
  bebe(dt) {
    const { braco: o, poco: p, beira: b } = this;
    if (!this.chegou) { this.virar(b.x, b.z, 4, dt); if (this.andar(b.x, b.z, 4.2, dt) || this.tm > 5) { if (Math.hypot(b.x - this.x, b.z - this.z) > 1.6) return this.mudar('escolhe', { espera: .3 }); this.chegou = true; this.tm = 0; this.m.ev('vaiBeber', { x: this.x, z: this.z }); } return; }
    this.virar(p.x, p.z, 5, dt); if (this.tm < .55) return this.mao(o, p.x, 2.2, p.z, 7, dt);
    if (o.estado !== 'bebendo') { o.estado = 'bebendo'; o.gole = 0; const c = this.m.em(p.x, p.z); if (c.over) { for (const q of this.m.casas) if (q.over && Math.hypot(q.x - p.x, q.z - p.z) < 1.8) q.over = null; this.m.mudou(); this.m.ev('rompeu', { x: p.x, z: p.z, dx: 0, dz: 0, tipo: 'gelo' }); } this.m.ev('mergulho', { x: p.x, z: p.z }); }
    this.mao(o, p.x, -.15, p.z, 12, dt); o.gole += dt; if (o.gole > .3) { const c = this.m.em(p.x, p.z); if (c.over && ['gelo', 'raiz'].includes(c.over.tipo)) return this.prender(o, c.over.tipo === 'gelo' ? 'gelo' : 'raizes'); }
    if (Math.floor(o.gole / .55) !== Math.floor((o.gole - dt) / .55)) this.m.ev('gole', { x: p.x, z: p.z });
    if (o.gole > 4.2) { o.estado = 'solta'; this.bebeu++; this.pressao = Math.min(2, this.pressao + 1); this.mudar('escolhe', { espera: .7 }); this.m.ev('bebeu', { x: this.x, z: this.z }); this.m.avisar({ dono: this, tipo: 'circulo', x: this.x, z: this.z, r: 3.4, dura: .6, fim: () => { this.m.ev('vaporzao', { x: this.x, z: this.z }); this.m.ferirArea((x, z) => Math.hypot(x - this.x, z - this.z) < 3.4, { dano: 10, quebra: 10, imp: 9, x: this.x, z: this.z }); } }); }
  }
  presa() { const o = this.braco; if (this.tm < this.dura) return; o.estado = 'solta'; const c = this.m.em(o.x, o.z); if (c && c.over) { c.over = null; this.m.mudou(); } this.m.ev('rompeu', { x: o.x, z: o.z, dx: 0, dz: 0, tipo: o.por === 'gelo' ? 'gelo' : 'raizes' }); this.bebeu++; this.mudar('escolhe', { espera: .8 }); }
  pane() {}
}
