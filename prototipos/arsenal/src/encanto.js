// A magia da Mine dentro das máquinas, e as máquinas dentro da magia dela. Completa a classe Batalha.
// Toda forma lançada por máquina tem ctx.deMaq e um dono com `maq`: ela não tempera máquina nenhuma, só age no resto.
const DOSAVEIS = ['canhao', 'punho', 'serra', 'espinhos', 'mola', 'repetidora', 'emissor', 'bobina', 'placa'], CONTINUAS = ['serra', 'emissor'];
const DESCANSO = { serra: .9, espinhos: .5, emissor: 1.1, placa: 1.2, mola: .45, bobina: .8, ventilador: 1.5 }; // segundos entre duas magias da mesma arma
const ALCANCE_MAGIA = { onda: 2.7, sopro: 4.3, dardo: 8, muro: 3.4, selo: 5.5, orbita: 3.4, elo: 4 };
const CONDUZ = ['gelo', 'agua', 'vapor'], IMA_CURVA = 5.8;
/** Magia barata enche mais o Relicário que magia cara. */
const usosDe = F => limita(Math.round(110 / (F.mana + 6)), 4, 8);
const soElo = F => F.raizes.every(n => n.forma === 'elo');
const PROTO = Mundo.prototype;

Object.assign(Batalha.prototype, {
  // ---------- lançar ----------
  maqEm(x, z, folga = .45) { let r = null, md = 1e9; for (const m of this.maqs) { const d = Math.hypot(m.x - x, m.z - z); if (m.fase === 'viva' && d < m.raio + folga && d < md) { md = d; r = m; } } return r; },
  blocosVazios(m) { return m.blocos.filter(b => b.tipo === 'relicario' && !b.carga).length; },
  temRelicario(m) { return !!m && m.blocos.some(b => b.tipo === 'relicario'); },
  /** Mirou numa máquina com Relicário: a magia vai direto para ele. Com Elo na máquina, a magia sai dela. */
  conjurar(F, quem, mx, mz) {
    const alvo = quem === this.mine ? this.maqEm(mx, mz) : null; this.lance = (this.lance || 0) + 1;
    if (alvo && this.temRelicario(alvo) && !soElo(F)) { const l = Math.hypot(mx - quem.x, mz - quem.z) || 1; quem.dx = (mx - quem.x) / l; quem.dz = (mz - quem.z) / l; const ef = F.raizes[0].efeito; this.ev('conjurar', { x: quem.x, z: quem.z, efeito: ef }); this.ev('fio', { de: { x: quem.x, z: quem.z }, m: alvo, efeito: ef }); this.temperar(alvo, ef, quem.dx, quem.dz); this.engolir(alvo, F, this.lance, true); return; }
    const presa = quem === this.mine && !F.raizes.some(n => n.forma === 'elo') && this.maqs.find(m => m.elo > this.t && m.fase === 'viva' && m !== alvo);
    this.lancando = { F, alvo, id: this.lance, solta: !!this.magiaSolta }; if (presa) this.ev('fio', { de: { x: quem.x, z: quem.z }, m: presa, efeito: F.raizes[0].efeito }); PROTO.conjurar.call(this, F, presa ? presa.mago : quem, mx, mz); this.lancando = null;
  },
  soltar(no, ctx, repetida) {
    if (this.lancando && !ctx.F) Object.assign(ctx, { F: this.lancando.F, alvoMaq: this.lancando.alvo, lance: this.lancando.id, solta: this.lancando.solta });
    if (no.forma === 'elo') { const m = ctx.dono.maq || (!ctx.prof && ctx.alvoMaq) || (this.rudeus && this.rudeus.monta); if (m && !m.fim) return this.prenderElo(no, ctx, m); }
    // Muro e Selo nascem onde a mira está, até 14 casas: no meio da horda não dá tempo de chegar perto.
    const base = { muro: 2.4, selo: 6.5 }[no.forma]; if (base && !ctx.prof && ctx.dono === this.mine) { const l = limita(Math.hypot(ctx.mx - ctx.x, ctx.mz - ctx.z), base, 14) - base; return PROTO.soltar.call(this, no, { ...ctx, x: ctx.x + ctx.dx * l, z: ctx.z + ctx.dz * l }, repetida); }
    if (no.forma !== 'orbita') return PROTO.soltar.call(this, no, ctx, repetida);
    const m = !ctx.prof && (ctx.dono.maq || ctx.alvoMaq); PROTO.soltar.call(this, no, m ? { ...ctx, preso: m.mago } : ctx, repetida);
    if (m) { const f = this.formas[this.formas.length - 1]; f.raio = Math.max(f.raio, m.raio + .8); this.ev('texto', { x: m.x, z: m.z, texto: 'Órbita na máquina' }); }
  },
  /** Elo na máquina: enquanto durar, a Mine lança de lá, e o que ele pulsar sai de lá também. */
  prenderElo(no, ctx, m) {
    const dura = no.glifos.has('eco') ? 12 : 6, f = { no, dono: ctx.dono, prof: ctx.prof, forca: ctx.forca, t: 0, x: m.x, z: m.z, dx: ctx.dx, dz: ctx.dz, tocou: new Map(), pulso: 0, ctx, f: 'elo', host: m.mago, de: { x: ctx.x, z: ctx.z }, dura };
    this.formas.push(f); this.ev('nasce', { f }); this.temperar(m, no.efeito); if (ctx.dono === this.mine) { m.elo = this.t + dura; this.ev('elo', { x: m.x, z: m.z, m, efeito: no.efeito }); } this.gatilho(f, 'tocar', m.x, m.z, m.mago);
  },

  // ---------- magia que encosta na máquina ----------
  banhar(m, ef, dx, dz, f) {
    if (!f || (f.ctx && (f.ctx.deMaq || f.ctx.solta)) || (f.dono && f.dono.maq === m)) return; this.temperar(m, ef, dx, dz); if (f.ctx && f.ctx.F) this.engolir(m, f.ctx.F, f.ctx.lance);
    if (f.f === 'onda' && !((m.ecoa || 0) > this.t)) { m.ecoa = this.t + 1.2; this.soltar({ ...f.no, elos: [], glifos: new Set() }, { x: m.x, z: m.z, dx: m.mago.dx, dz: m.mago.dz, mx: m.x, mz: m.z, dono: m.mago, prof: 1, forca: f.forca * .7, F: f.ctx.F, deMaq: true }); this.formas[this.formas.length - 1].alcance = m.raio + 1.6; }
  },
  /** O Relicário guarda a magia inteira: forma, gatilhos e glifos. Magia perdida só entra se ele estiver vazio; mirada na máquina, troca. */
  engolir(m, F, lance, mirada) {
    if (!F || soElo(F)) return false; const rs = m.blocos.filter(b => b.tipo === 'relicario'); if (!rs.length) return false; if (rs[0].carga && rs[0].carga.lance === lance) return true; if (!mirada && rs.some(b => b.carga)) return false;
    for (const b of rs) { const n = usosDe(F); b.carga = { F, ef: F.raizes[0].efeito, resta: n, max: n, lance }; b.cdMag = Math.min(b.cdMag || 0, .3); } this.ev('carregou', { m, F, x: rs[0].x, z: rs[0].z, efeito: F.raizes[0].efeito }); return true;
  },
  ligar(m) {
    const por = new Map(m.blocos.map(b => [b.key, b])); for (const b of m.blocos) { b.rel = null; if (['relicario', 'ventilador'].includes(b.tipo)) b.mago ||= { tipo: b.tipo, maq: m, morto: 0, x: 0, z: 0, dx: 0, dz: -1 }; }
    for (const b of m.blocos) if (b.tipo === 'relicario') { b.ligas = ligasDe(m.p, b.key).map(k => por.get(k)).filter(Boolean); for (const a of b.ligas) (a.rel ||= []).push(b); }
  },

  // ---------- a máquina lança ----------
  prontos(b) { return b.rel ? b.rel.filter(r => r.carga && r.carga.resta > .01) : []; },
  gastar(m, r, q = 1) { const C = r.carga; C.resta -= q; if (C.resta <= .01) { r.carga = null; this.ev('vazio', { m, b: r, x: r.x, z: r.z }); } return C; },
  lancarDaMaquina(m, F, mago, x, z, dx, dz, o = {}) {
    const l = Math.hypot(dx, dz) || 1, ctx = { x, z, dx: dx / l, dz: dz / l, mx: o.mx ?? x + dx * 3, mz: o.mz ?? z + dz * 3, dono: mago, prof: o.prof ?? 1, forca: o.forca ?? 1, F, deMaq: true, ignora: o.quem || null, ventado: !!o.ventado };
    this.ev('repetiu', { m, x, z, efeito: F.raizes[0].efeito }); for (const n of F.raizes) this.soltar(n, ctx);
  },
  /** Todo golpe de arma passa por aqui: gasta a dose do Dardo, a magia do Relicário encostado e o Selo da carona. Devolve o reforço do dano. */
  golpe(m, b, x, z, dx, dz, q, so) {
    if (m.selo && q && (!b || CORPO_A_CORPO.includes(b.tipo))) this.estourarSelo(m, q); if (!b) return 1; let k = 1;
    if (b.dose && so !== 'rel') { if (!b.doseFim) { b.doseFim = this.t + (CONTINUAS.includes(b.tipo) ? 1.2 : 0); this.detonar(x, z, b.dose, dx, dz); } k = 2.5; if (this.t >= b.doseFim) { b.dose = null; b.doseFim = 0; } }
    if (b.rel && so !== 'dose' && !((b.cdRel || 0) > this.t)) for (const r of this.prontos(b)) { b.cdRel = this.t + (DESCANSO[b.tipo] || .1); const C = this.gastar(m, r); if (q) this.somar(q, C.ef, 1, dx, dz); this.lancarDaMaquina(m, C.F, r.mago, x, z, dx, dz, { quem: q }); }
    return k;
  },
  detonar(x, z, D, dx, dz) {
    const r = 1.5; this.ev('detonou', { x, z, r, efeito: D.ef }); if (D.ef !== 'arcano') for (const c of this.casas) if (Math.hypot(c.x - x, c.z - z) < r) this.naCasa(c, D.ef, D.forca, dx, dz);
    for (const q of this.mobs) if (!q.morto && q.nasce <= 0 && Math.hypot(q.x - x, q.z - z) < r + q.r) { this.ferir(q, DANO_MAGIA[D.ef] * D.forca, { modo: 'magia' }); if (!q.morto) { if (D.ef !== 'arcano') this.estado(q, D.ef, q.x - x || dx, q.z - z || dz); this.lancar(q, dx || q.x - x, dz || q.z - z, 4, 2); } }
  },
  /** O tiro sai levando a dose e a magia. Quem abre é o impacto. */
  municiar(m, b, t) {
    if (b.dose) { t.dose = b.dose; t.ef ||= b.dose.ef === 'arcano' ? null : b.dose.ef; b.dose = null; } if (!b.rel) return; if (b.tipo === 'repetidora' && (b.conta = (b.conta || 0) + 1) % 6 !== 1) return;
    const r = this.prontos(b)[0]; if (!r) return; const C = this.gastar(m, r); t.magia = C.F; t.mago = r.mago; t.maq = m; t.ef = C.ef === 'arcano' ? t.ef : C.ef; t.runico = true;
  },
  abrirTiro(t, parede) { const x = t.x - (parede ? t.vx * .05 : 0), z = t.z - (parede ? t.vz * .05 : 0); if (t.dose) this.detonar(x, z, t.dose, t.vx * .1, t.vz * .1); if (t.magia) this.lancarDaMaquina(t.maq, t.magia, t.mago, x, z, t.vx, t.vz, { quem: t.tipo === 'virote' ? t.quem : null }); },
  soprarMagia(m, b) { if ((b.cdRel || 0) > this.t) return; const r = this.prontos(b)[0]; if (!r) return; b.cdRel = this.t + DESCANSO.ventilador; const C = this.gastar(m, r), n = C.F.raizes[0], d = n.forma === 'onda' ? 2.6 : .5; if (n.forma === 'sopro') return this.bafo(m, b, n, { F: C.F, forca: 1 }); this.lancarDaMaquina(m, C.F, b.mago, b.x + b.dx * d, b.z + b.dz * d, b.dx, b.dz, { prof: 0 }); },
  barrilRunico(m, b) { for (const r of this.prontos(b)) { const C = r.carga; r.carga = null; this.lancarDaMaquina(m, C.F, r.mago, b.x, b.z, b.dx || 0, b.dz || -1, { forca: 2 }); } },

  // ---------- Dardo carrega arma, Selo pega carona, Muro vira bigorna ----------
  dosar(m, ef, forca, x, z) { let r = null, md = 1e9; for (const b of m.blocos) if (DOSAVEIS.includes(b.tipo)) { const d = Math.hypot(b.x - x, b.z - z) + (b.dose ? 1 : 0); if (d < md) { md = d; r = b; } } if (r) { r.dose = { ef, forca }; r.doseFim = 0; this.ev('dose', { m, b: r, x: r.x, z: r.z, efeito: ef }); } },
  recolherSelo(f) {
    const m = this.maqs.find(q => q.fase === 'viva' && q.y < .3 && f.dono.maq !== q && q.blocos.some(b => !b.ly && Math.hypot(b.x - f.x, b.z - f.z) < f.alcance * .75 + .15)); if (!m) return false; const ef = f.no.efeito;
    this.temperar(m, ef, f.dx, f.dz); if (!this.engolir(m, f.ctx.F, f.ctx.lance)) m.selo = { no: f.no, ctx: f.ctx, dono: f.dono, alcance: f.alcance, forca: f.forca, usos: f.usos }; this.ev('recolheuSelo', { m, x: f.x, z: f.z, efeito: ef }); return true;
  },
  estourarSelo(m, q) {
    const s = m.selo, ef = s.no.efeito, dx = q.x - m.x, dz = q.z - m.z, l = Math.hypot(dx, dz) || 1, f = { no: s.no, ctx: { ...s.ctx, deMaq: true }, dono: m.mago, prof: 1, host: null, dx: dx / l, dz: dz / l, f: 'selo', forca: s.forca, tocou: new Map() }; if (--s.usos <= 0) m.selo = null; else s.usos = 1;
    this.ev('estourar', { x: q.x, z: q.z, r: s.alcance, efeito: ef }); this.facanha('carona'); this.naArea(q.x, q.z, s.alcance, ef, s.forca, f, true); for (const o of this.mobs.slice()) if (!o.morto && Math.hypot(o.x - q.x, o.z - q.z) < s.alcance + .7) this.noCorpo(o, ef, s.forca * 1.4, o.x - m.x, o.z - m.z, f); this.gatilho(f, 'tocar', q.x, q.z, q);
  },
  bigorna(q, muro) { this.ev('bigorna', { x: q.x, z: q.z, tipo: muro }); if (!q.morto) this.estado(q, muro); this.facanha('bigorna'); },
  /** Aríete rápido demais atravessa o Muro, e os cacos voam na fila de trás. */
  romperMuro(c, dx, dz) {
    const tipo = c.bloco.tipo; c.bloco = null; this.mudou(); this.ev('rompeu', { x: c.x, z: c.z, dx, dz, tipo });
    for (const q of this.mobs) { if (q.morto || q.nasce > 0) continue; const rx = q.x - c.x, rz = q.z - c.z, d = Math.hypot(rx, rz) || 1; if (d > 3.4 || (d > .9 && (rx * dx + rz * dz) / d < .55)) continue; this.ferir(q, tipo === 'raizes' ? 6 : 17, { modo: tipo === 'gelo' ? 'corte' : 'impacto' }); if (!q.morto) { this.estado(q, tipo); if (tipo === 'terra') this.lancar(q, dx, dz, 8, 4); } }
  },

  // ---------- a máquina muda a magia ----------
  /** Sopro que alcança um Ventilador sai do outro lado muito maior, acompanhando o Ventilador. */
  bafo(m, b, no, o) {
    this.soltar({ ...no, glifos: new Set([...no.glifos].filter(g => g !== 'dividir' && g !== 'eco')) }, { x: b.x, z: b.z, dx: b.dx, dz: b.dz, mx: b.x + b.dx * 5, mz: b.z + b.dz * 5, dono: b.mago, prof: 0, forca: o.forca * 1.5, F: o.F, deMaq: true, ventado: true });
    Object.assign(this.formas[this.formas.length - 1], { alcance: 8.4, meia: .5, dura: 1.3, bafo: true }); this.ev('bafo', { m, x: b.x, z: b.z, efeito: no.efeito });
  },
  eletrificar(b, dt) {
    if ((b.cdMuro = (b.cdMuro || 0) - dt) > 0) return; b.cdMuro = .45; for (const f of this.formas) { if (f.f !== 'muro' || !CONDUZ.includes(f.no.efeito)) continue; const L = (f.vivas || f.lista).filter(c => !['gelo'].includes(f.no.efeito) || c.bloco); let p = null, md = 6.5; for (const c of L) { const d = Math.hypot(c.x - b.x, c.z - b.z); if (d < md) { md = d; p = c; } } if (!p) continue; f.eletr = this.t + .8; this.ev('raio', { x0: b.x, y0: b.h + .45, z0: b.z, x1: p.x, y1: .8, z1: p.z }); }
  },
  cerca(f, dt) {
    f.vivas = (f.vivas || f.lista).filter(c => f.no.efeito !== 'gelo' || c.bloco); if ((f.tCerca = (f.tCerca || 0) - dt) <= 0) { f.tCerca = .1; this.ev('cerca', { lista: f.vivas }); }
    for (const q of this.mobs) { if (q.morto || q.nasce > 0 || (q.hits.cerca || 0) > this.t) continue; const c = f.vivas.find(c => Math.hypot(c.x - q.x, c.z - q.z) < 1.05 + q.r); if (!c) continue; q.hits.cerca = this.t + .4; this.ev('raio', { x0: c.x, y0: .8, z0: c.z, x1: q.x, y1: q.y + q.alt * .5, z1: q.z }); this.ferir(q, q.molhado > 0 ? 24 : 12, { modo: 'raio' }); this.facanha('cerca'); if (!q.morto) q.tonto = Math.max(q.tonto, .45); }
  },
  /** Dardo perto de um Ímã ligado faz curva até o inimigo, sem precisar do glifo Guiar. */
  curvar(f, dt) {
    for (const m of this.maqs) { if (m.fase !== 'viva' || f.ctx.alvoMaq === m || Math.hypot(m.x - f.x, m.z - f.z) > IMA_CURVA) continue; const b = m.blocos.find(q => q.tipo === 'ima'); if (!b) continue;
      let q = null, md = IMA_CURVA; for (const o of this.mobs) if (!o.morto && o.nasce <= 0 && o.mob !== 'barril' && !f.tocou.has(o) && Math.hypot(o.x - b.x, o.z - b.z) < IMA_CURVA + 1) { const d = Math.hypot(o.x - f.x, o.z - f.z); if (d < md) { md = d; q = o; } } if (!q) continue;
      const a = Math.atan2(f.dz, f.dx), d = Math.atan2(q.z - f.z, q.x - f.x) - a, v = a + limita(Math.atan2(Math.sin(d), Math.cos(d)), -11 * dt, 11 * dt); f.dx = Math.cos(v); f.dz = Math.sin(v); if (!f.imantado) { f.imantado = true; f.resta = Math.max(f.resta, 7); this.ev('imantou', { x: f.x, z: f.z, de: b }); } return; }
  },

  mover(f, dt) {
    const ef = f.no.efeito;
    if (f.f === 'dardo') {
      this.curvar(f, dt);
      if (!f.ctx.deMaq && !f.ctx.solta) for (const m of this.maqs) if (m.fase === 'viva' && f.dono.maq !== m && !f.tocou.has(m) && Math.hypot(f.x - m.x, f.z - m.z) < m.raio + .4 && m.blocos.some(b => b.ly < 2 && Math.hypot(b.x - f.x, b.z - f.z) < .5)) {
        f.tocou.set(m, 1); this.temperar(m, ef, f.dx, f.dz); this.ev('bater', { x: f.x, z: f.z, efeito: ef }); if (this.engolir(m, f.ctx.F, f.ctx.lance)) return true;
        this.dosar(m, ef, f.forca, f.x, f.z); this.gatilho(f, 'tocar', f.x, f.z, null); if (!f.fura) { this.gatilho(f, 'acabar', f.x, f.z); return true; }
      }
    }
    if (f.f === 'sopro') {
      if (f.segue && f.segue.maq) { f.dx = f.segue.dx; f.dz = f.segue.dz; }
      if (!f.ctx.ventado) for (const m of this.maqs) if (m.fase === 'viva') for (const b of m.blocos) if (b.tipo === 'ventilador' && !f.tocou.has(b)) { const dx = b.x - f.x, dz = b.z - f.z, d = Math.hypot(dx, dz), r = f.alcance * Math.min(1, f.t / .18); if (d > r + .4 || (d > .8 && (dx * f.dx + dz * f.dz) / d < Math.cos(f.meia + .4 / d))) continue; f.tocou.set(b, 1); this.bafo(m, b, f.no, { F: f.ctx.F, forca: f.forca }); if (f.dono === this.mine) this.facanha('bafo'); }
    }
    if (f.f === 'muro' && f.eletr > this.t) this.cerca(f, dt);
    if (f.f === 'selo') {
      if (!f.ctx.deMaq && f.t > f.arma && this.recolherSelo(f)) return true; // o de máquina só pega inimigo
      if (f.ctx.deMaq) { const t = this.corpos; this.corpos = t.filter(b => b.mob); const r = PROTO.mover.call(this, f, dt), novos = this.corpos.filter(b => !t.includes(b)); this.corpos = t; t.push(...novos); return r; }
    }
    return PROTO.mover.call(this, f, dt);
  },
});

/** Relicário sem arma encostada lança sozinho. Na Cabeça mira, no Rotor sai girando, no corpo vai para a frente. */
ARMAS.relicario = function (m, b, dt, tb) {
  if (!b.carga || b.ligas.length || (b.cdMag = (b.cdMag || 0) - dt * tb) > 0) return; const C = m.comando, F = b.carga.F, n = F.raizes[0], g = m.blocos.find(q => q.key === b.gira), A = ALCANCE_MAGIA[n.forma], perto = (r, meia) => { let q = null, md = r; for (const o of this.mobs) { if (o.morto || o.nasce > 0 || o.mob === 'barril') continue; const rx = o.x - b.x, rz = o.z - b.z, d = Math.hypot(rx, rz) - o.r; if (d < md && (meia >= 3 || (rx * b.dx + rz * b.dz) / (d + o.r) > Math.cos(meia))) { md = d; q = o; } } return q; };
  if (g && g.tipo === 'rotor') {
    if (!(C && C.fogo) && !perto(Math.max(4.4, A * .8), 4)) return; let dx = b.x - g.x, dz = b.z - g.z; const l = Math.hypot(dx, dz); if (l < .2) { dx = b.dx; dz = b.dz; } else { dx /= l; dz /= l; } b.cdMag = n.forma === 'orbita' ? 4 : .5; const d = n.forma === 'onda' ? 1.3 : .5; this.gastar(m, b, .4); return this.lancarDaMaquina(m, F, b.mago, b.x + dx * d, b.z + dz * d, dx, dz, { forca: .6 });
  }
  const todo = ['onda', 'orbita', 'elo'].includes(n.forma), mira = !!g, q = perto(A + (mira && n.forma === 'onda' ? 1.2 : 0), todo && !mira ? 4 : mira ? .45 : .6); if (!(C && C.fogo) && !q) return;
  b.cdMag = ({ orbita: 4.2, muro: 2.6, selo: 1.6 }[n.forma] || 1.15) * (mira ? 1 : 1.35); const a = C && C.mira ? { x: C.mira[0], z: C.mira[1] } : q || { x: b.x + b.dx * 3, z: b.z + b.dz * 3 }, d = mira && n.forma === 'onda' ? 1.3 : 0; this.gastar(m, b); this.lancarDaMaquina(m, F, b.mago, b.x + b.dx * d, b.z + b.dz * d, b.dx, b.dz, { prof: 0, mx: a.x, mz: a.z });
};
