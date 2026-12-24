// A batalha do prólogo: portões, máquina adormecida, bancos, avisos no chão e o chefe em partes.
// Letras a mais no mapa: G e H portões, D porta de bobina, f tocha em cima do muro. Qualquer outra letra ou número é só uma marca no chão.
const DO_MAPA = '#. ~RCWBPbmrE^GHD', PORTOES = 'GHD';
MOBS.parte = { nome: 'Caldeira', vida: 1, massa: 60, vel: 0, r: .6, alt: 1.2, dano: 0, quebra: 0, ritmo: 9, prep: 9 };

class BatalhaPrologo extends Batalha {
  constructor(linhas, { tema } = {}) {
    const marcas = {};
    super(linhas.map((l, j) => [...l].map((c, i) => { if (DO_MAPA.includes(c)) return c; (marcas[c] ||= []).push({ x: i + .5, z: j + .5 }); return c === 'f' ? '#' : '.'; }).join('')));
    Object.assign(this, { marcas, tema, avisos: [], atrasos: [], itens: [], calmo: 0, chefe: null, tocados: {} });
  }
  marca(k) { return (this.marcas[k] || [])[0]; }
  perto(p, r, qual) { return (qual ? [qual] : this.herois).some(h => !h.caiu && Math.hypot(h.x - p.x, h.z - p.z) < r); }
  depois(t, f) { this.atrasos.push({ t, f }); }

  // ---------- terreno ----------
  firme(c) { return super.firme(c) || (!!c && c.b === 'b' && this.andavel(c)); }
  solida(c) { return super.solida(c) || PORTOES.includes(c.b); }
  /** Bichos do outro lado do mapa não contam como luta, mas as partes do chefe também não são bichos. */
  vivos() { return super.vivos().filter(b => !b.parte && !b.dorme); }
  abrir(letra) { let n = 0; for (const c of this.casas) if (c.b === letra) { c.b = '.'; n++; } if (n) { this.mudou(); const L = this.casas.filter(c => c.b === '.'); this.ev('portao', { letra, x: L[0].x, z: L[0].z }); } }
  /** Enquanto `guardaRaiz` vale, só o que o jogador mandou lançar acende raiz. A Mine sozinha não resolve a sala por ele. */
  acender(c) {
    if (this.guardaRaiz && !(this.t - (this.mandou ?? -9) < 4)) return;
    super.acender(c); this.queimou = true;
    for (const b of this.mobs || []) if (b.mob === 'barril' && !b.morto && !b.pavio && Math.hypot(b.x - c.x, b.z - c.z) < 1.5) { b.pavio = true; this.depois(.5, () => this.estourarBarril(b, { modo: 'fogo' })); }
  }
  cortarRaiz(c) { c.b = '.'; this.ev('cortar', { x: c.x, z: c.z }); this.mudou(); }

  // ---------- inimigos ----------
  criarMob(mob, x, z, extra) { return Object.assign(super.criarMob(mob, x, z), extra); }
  /** Autômato desligado: só acorda com alguém perto ou com pancada, e acorda a turma toda. */
  pensar(b, T, dt, voa) {
    if (b.dorme) { if (b.vida < b.vidaMax || this.perto(b, 4.4)) for (const q of this.mobs) if (q.dorme === b.dorme && q !== b) q.dorme = 0; if (b.vida < b.vidaMax || this.perto(b, 4.4)) { b.dorme = 0; this.ev('acordou', { x: b.x, z: b.z }); } return; }
    super.pensar(b, T, dt, voa);
  }
  moverMob(b, dt) { if (b.parte) { if (b.tremor > 0) b.tremor -= dt; return; } super.moverMob(b, dt); }
  ferir(b, dano, o = {}) { return b && b.parte ? (b.morto ? 0 : this.chefe.ferir(b, dano, o)) : super.ferir(b, dano, o); }
  estado(b, ef, dx, dz) { if (b && b.parte) return b.morto || this.chefe.estado(b, ef); super.estado(b, ef, dx, dz); }
  lancar(b, ...r) { if (!b || !b.parte) super.lancar(b, ...r); }
  empurrar(b, ...r) { if (!b.parte) super.empurrar(b, ...r); }
  matar(b, modo) { const em = this.em(b.x, b.z); super.matar(b, modo); const k = modo === 'buraco' && em && em.b === '~' ? 'rio' : modo; this.tocados[k] = (this.tocados[k] || 0) + 1; }

  /** Pancada do lado de lá: fere heróis, peças e quem mais estiver no lugar errado. */
  ferirArea(dentro, { dano, quebra, imp = 7, x, z, poupa }) {
    let pegou = 0;
    for (const h of this.herois) if (!h.monta && !h.caiu && !(h.queda > 0) && dentro(h.x, h.z)) { const dx = h.x - x, dz = h.z - z, l = Math.hypot(dx, dz) || 1, v = h.vida; this.ferirHeroi(h, dano, dx, dz); if (h.vida < v) { pegou++; if (imp) this.empurrar(h, dx / l, dz / l, imp); } }
    for (const m of this.maqs.slice()) { let n = 0; for (const k of m.blocos.slice()) if (!m.fim && dentro(k.x, k.z)) { n++; this.ferirBloco(m, k, quebra); } if (n && imp && !m.fim) { const l = Math.hypot(m.x - x, m.z - z) || 1; m.vx += (m.x - x) / l * imp * 3 / m.massa; m.vz += (m.z - z) / l * imp * 3 / m.massa; } pegou += n; }
    if (!poupa) for (const b of this.mobs) if (!b.morto && !b.parte && b.nasce <= 0 && dentro(b.x, b.z)) { this.ferir(b, dano, { modo: 'impacto' }); this.lancar(b, b.x - x, b.z - z, imp, 3); }
    return pegou;
  }
  /** Marca vermelha que enche até `dura`. `fim` roda quando ela enche. */
  avisar(a) { a.t = 0; this.avisos.push(a); return a; }

  // ---------- máquinas ----------
  banco(m, tipo) { return m && m.blocos.find(b => b.tipo === tipo); }
  subir(h, m) {
    if (!this.banco(m, h === this.mine ? 'carona' : 'piloto')) return false;
    if (h === this.mine) { if (h.caiu || h.queda > 0) return false; h.monta = m; m.passageira = h; this.ev('subiu', { x: m.x, z: m.z, h }); return true; }
    return super.subir(h, m);
  }
  descerDa(h) { const m = h.monta; if (!m) return; const { piloto, comando } = m; super.descerDa(h); if (h === this.mine) Object.assign(m, { piloto, comando, passageira: null }); }
  posicionar(m, dt) { super.posicionar(m, dt); m.lugares = {}; for (const t of ['piloto', 'carona']) { const b = this.banco(m, t); if (b) m.lugares[t] = { x: b.x, z: b.z, y: b.h - .1 }; } }
  mexerHeroi(h, dt) {
    const m = h.monta, lugar = m && !m.fim && m.lugares[h === this.mine ? 'carona' : 'piloto'];
    if (m && !lugar) this.descerDa(h);
    if (m && lugar) { m.banco = lugar; const { dx, dz } = h; super.mexerHeroi(h, dt); if (h === this.mine) Object.assign(h, { dx, dz, golpe: 0 }); return; }
    super.mexerHeroi(h, dt);
  }
  /** Máquina velha caída no chão: três marteladas e ela acorda. */
  largar(p, x, z, ang, slot) { const { m } = this.invocar(p, x, z, ang, slot); Object.assign(m, { fase: 'dormindo', x, z, y: 0, batidas: 0 }); for (const b of m.blocos) { b.vida = b.P.vida * (b.tipo === 'fornalha' ? .3 : .55); this.avaliar(m, b); } this.fx.length = 0; this.posicionar(m, 0); return m; }
  passoMaquina(m, dt) { if (m.fase === 'dormindo') { m.t += dt; return this.posicionar(m, 0); } super.passoMaquina(m, dt); }
  martelo(h) {
    if (h.golpe > 0) return; const x = h.x + h.dx * .8, z = h.z + h.dz * .8; super.martelo(h); if (!(h.golpe > 0)) return;
    const m = this.maqs.find(q => q.fase === 'dormindo' && q.blocos.some(k => Math.hypot(k.x - x, k.z - z) < .8)), c = this.em(x, z);
    if (c && c.b === 'R' && !c.fogo && (c.dura = (c.dura ?? 6) - 1) <= 0) this.cortarRaiz(c);
    if (!m) return; m.batidas++; this.ev('pancada', { x, y: .6, z, v: 8 }); for (const b of m.blocos) { b.vida = Math.min(b.P.vida, b.vida + b.P.vida * .25); this.avaliar(m, b); this.ev('consertou', { x: b.x, y: b.h, z: b.z }); }
    if (m.batidas >= 3) { m.fase = 'viva'; m.turbo = 3; m.travado = 0; this.ev('maquinaAcordou', { m, x: m.x, z: m.z }); }
  }

  // ---------- magia ----------
  /** Da carona, mirar na própria máquina tempera as armas dela. */
  conjurar(F, quem, mx, mz) {
    const sua = quem === this.mine && quem.monta; if (sua && !this.temRelicario(sua) && Math.hypot(mx - sua.x, mz - sua.z) < sua.raio * .75) { const ef = F.raizes[0].efeito; this.ev('conjurar', { x: quem.x, z: quem.z, efeito: ef }); return this.temperar(sua, ef, 0, 0); }
    super.conjurar(F, quem, mx, mz);
  }
  mover(f, dt) { if (f.dono && f.dono.monta) f.tocou.set(f.dono.monta, 1); return super.mover(f, dt); }
  noCorpo(b, ef, forca, dx, dz, f) { if (b.maq && f && f.dono && f.dono.monta === b.maq) return; if (b.maq && b.maq.fase === 'dormindo') return; super.noCorpo(b, ef, forca, dx, dz, f); }

  // ---------- passo ----------
  passo(dt = PASSO) {
    super.passo(dt);
    for (const a of this.atrasos.slice()) if ((a.t -= dt) <= 0) { this.atrasos.splice(this.atrasos.indexOf(a), 1); a.f(); }
    for (const a of this.avisos.slice()) { a.t += dt; if (a.mexe) a.mexe(a, dt); if (a.t >= a.dura || a.cancelado) { this.avisos.splice(this.avisos.indexOf(a), 1); if (!a.cancelado && a.fim) a.fim(a); } }
    if (this.chefe && !this.chefe.parado) this.chefe.passo(dt);
    for (const o of this.itens.slice()) { o.t += dt; if (o.t < .5) continue; const carro = this.maqs.some(m => m.fase === 'viva' && Math.hypot(m.x - o.x, m.z - o.z) < m.raio + .3), h = this.herois.find(q => !q.caiu && !(q.queda > 0) && Math.hypot(q.x - o.x, q.z - o.z) < 1); if (h || carro) { this.itens.splice(this.itens.indexOf(o), 1); this.ev('pegou', { item: o, x: o.x, z: o.z, h: h || this.rudeus }); } }
    // Sem inimigo por perto a dupla se recupera.
    this.calmo = this.vivos().length || this.filaMobs.length || (this.chefe && !this.chefe.fim) ? 0 : this.calmo + dt;
    if (this.calmo > 2) for (const h of this.herois) if (!h.caiu) h.vida = Math.min(h.vidaMax, h.vida + 14 * dt);
  }
}
{
  const antes = ARMAS.serra;
  ARMAS.serra = function (m, b, dt, tb) { antes.call(this, m, b, dt, tb); const c = this.em(b.x + b.dx * .7, b.z + b.dz * .7); if (c && c.b === 'R' && !c.fogo && b.ly < 2 && (c.dura = (c.dura ?? 6) - dt * 22) <= 0) this.cortarRaiz(c); };
}
