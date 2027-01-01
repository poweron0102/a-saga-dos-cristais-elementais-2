// A tela do carrinho: toque chama e segurar monta, Espaço derrapa, E em movimento pula fora. E os efeitos novos.
const SALA_ANTES = {}; for (const k of ['pegar', 'soltarMao', 'montaria', 'quadro', 'hud', 'tecla', 'ia', 'objetivo', 'manter', 'trocarHeroi']) SALA_ANTES[k] = sala[k];
const TOQUE = .2, noCampo = i => sala.m.maqs.find(o => o.slot === i && o.fase === 'viva');
Object.assign(sala, {
  // ---------- toque curto no número: o carro vem, ou vai, se obedece ----------
  pegar(i) { if (noCampo(i) && this.mao === null) { this.toque = { i, t: performance.now() }; return; } SALA_ANTES.pegar.call(this, i); },
  soltarMao(i) { if (this.toque && this.toque.i === i) { this.toque = null; return this.assobiar(i); } SALA_ANTES.soltarMao.call(this, i); },
  assobiar(i) {
    const o = noCampo(i), r = this.m.rudeus; if (!o) return; if (o.piloto) return this.avisar('Você já está nele'); const [x, z] = this.mira, perto = Math.min(Math.hypot(x - r.x, z - r.z), Math.hypot(x - o.x, z - o.z) - o.raio) < 1.4;
    if (this.m.obedece(o) && !perto) return this.m.mandar(o, x, z); if (!this.m.chamarMaq(o)) this.avisar('Sem rodas, ele não vem');
  },
  montaria() { const q = this.quem; if (!this.mine && q.monta && this.m.rapido(q.monta)) { this.m.pularFora(q); return this.hud(true); } SALA_ANTES.montaria.call(this); },
  trocarHeroi() { this.marreta = null; if (this.quem.monta && this.m.rapido(this.quem.monta)) this.m.pularFora(this.quem); SALA_ANTES.trocarHeroi.call(this); },
  tecla(e) { const k = e.key.toLowerCase(); if (this.mine && k === 'q') return this.pedirMarreta(); SALA_ANTES.tecla.call(this, e); },

  // ---------- jogando com a Mine: o Rudeus arremessa para a mira ----------
  pedirMarreta() { const m = this.m, r = m.rudeus, o = m.maqs.filter(q => q.fase === 'viva' && q.rodas).sort((a, b) => Math.hypot(a.x - r.x, a.z - r.z) - Math.hypot(b.x - r.x, b.z - r.z))[0]; if (!o || r.caiu) return this.avisar('Nenhum carro em campo'); this.marreta = { o, em: [...this.mira], t: 6 }; m.ev('texto', { x: r.x, z: r.z, texto: 'Deixa comigo!' }); },
  marretar(r, dt) {
    const M = this.marreta, o = M.o; if ((M.t -= dt) <= 0 || o.fim || o.solto || r.caiu) { this.marreta = null; return false; } o.espera = .2;
    const l = Math.hypot(M.em[0] - o.x, M.em[1] - o.z) || 1, dx = (M.em[0] - o.x) / l, dz = (M.em[1] - o.z) / l, R = o.raio + .5, d = Math.hypot(o.x - dx * R - r.x, o.z - dz * R - r.z), bate = () => { r.ix = r.iz = 0; r.dx = dx; r.dz = dz; this.m.martelo(r); return true; };
    // Dá a volta no carro até ficar atrás dele. Sem espaço para isso, bate de onde está.
    if (d < .55 || (M.t < 3 && Math.hypot(r.x - o.x, r.z - o.z) < R + .8)) return bate(); const quer = Math.atan2(-dz, -dx), esta = Math.atan2(r.z - o.z, r.x - o.x), falta = difAng(quer, esta), longe = Math.hypot(r.x - o.x, r.z - o.z) > R + 2.2, a = Math.abs(falta) < .5 || longe ? quer : esta + Math.sign(falta) * .6, q = Math.abs(falta) < .5 ? R : R + .5;
    const px = o.x + Math.cos(a) * q, pz = o.z + Math.sin(a) * q, n = Math.hypot(px - r.x, pz - r.z) || 1; r.ix = (px - r.x) / n; r.iz = (pz - r.z) / n; r.dx = r.ix; r.dz = r.iz; return true;
  },
  ia(dt) { const r = this.m.rudeus; if (this.mine && this.marreta && !(r.queda > 0) && !r.noAr && this.marretar(r, dt)) return; SALA_ANTES.ia.call(this, dt); },
  /** Em paz, a Mine enche o pente sozinha com a última que você pediu. Na luta, quem escolhe é você. */
  manter(dt) {
    const m = this.m; if (this.pedido || m.mine.caiu || this.mine) return; if (m.mobs.some(b => !b.morto && b.mob !== 'barril' && Math.hypot(b.x - m.mine.x, b.z - m.mine.z) < 14)) return;
    for (const o of m.maqs) { if (o.fase !== 'viva' || !m.temRelicario(o) || !m.blocosVazios(o)) continue; if ((o.tVazio = (o.tVazio || 0) + dt) < 1.1) continue; const f = this.favorita[o.slot], i = magiaServe(feiticos[f]) ? f : -1; if (i < 0 || m.mana < feiticos[i].mana + 30) continue; o.tVazio = 0; this.pedido = { i, maq: o, em: [o.x, o.z], t: 4, perto: 99, auto: true }; return; }
  },

  quadro(dtReal) {
    const k = this.teclas, q = this.quem; if (this.toque && performance.now() - this.toque.t > TOQUE * 1000) { const i = this.toque.i; this.toque = null; SALA_ANTES.pegar.call(this, i); }
    const esp = k.has(' '), jato = k.has('shift'); if (q.monta) { if (q.monta.comando) q.monta.comando.deriva = esp; k.delete(' '); if (jato) k.add(' '); }
    try { SALA_ANTES.quadro.call(this, dtReal); } finally { k.delete(' '); if (esp) k.add(' '); }
  },
  hud(tudo) {
    SALA_ANTES.hud.call(this, tudo); const r = this.m.rudeus, b = $('#barra');
    if (tudo && this.mao === null) {
      const p = b.querySelector('.placa.teclas'), jato = r.monta && r.monta.blocos.some(k => k.tipo === 'rojao'), atira = r.monta && r.monta.blocos.some(k => ATIRAM.includes(k.tipo));
      if (this.mine) p.innerHTML = '<b>Q</b>Rudeus arremessa<b>Espaço</b>Esquiva'; else if (r.monta) p.innerHTML = `<b>Espaço</b>Derrapar<b>E correndo</b>Pular fora${jato ? '<b>Shift</b>Rojão' : ''}${atira ? '<b>Clique</b>Atirar' : ''}`; else p.innerHTML = '<b>Clique ×3</b>Arremessa<b>Toque 1 a 4</b>Chama<b>Clique dir.</b>Escudo';
    }
    for (const e of b.querySelectorAll('[data-obra] .rel')) { const i = +e.closest('[data-obra]').dataset.obra, o = noCampo(i), c = o ? o.blocos.filter(k => k.pente).flatMap(k => k.pente) : [], t = c.map(q => EFEITOS[q.ef].cor).join(); if (e.dataset.p !== t || tudo) { e.dataset.p = t; e.innerHTML = c.map(q => `<i style="background:${EFEITOS[q.ef].cor}"></i>`).join(''); } }
  },
  objetivo() { SALA_ANTES.objetivo.call(this); const R = ROTEIRO[this.m.fase], p = $('#objetivo p'); if (R.onda === 0 && this.m.leva < 0 && p && !p.dataset.novo) { p.dataset.novo = 1; p.innerHTML = 'Segure <b>1</b> e solte para montar. Três marteladas nele e ele voa. Toque <b>1</b> e ele volta.'; } },
});
addEventListener('pointerup', () => { if (sala.toque) { const i = sala.toque.i; sala.toque = null; sala.assobiar(i); } });

// ---------- efeitos ----------
const VISTA_EV = VistaArena.prototype.eventos, VISTA_REL = VistaArena.prototype.relicario, VISTA_MARCAS = VistaArena.prototype.marcas;
Object.assign(VistaArena.prototype, {
  eventos(aoNo) {
    for (const e of this.m.fx) {
      const { x, z } = e;
      if (e.type === 'arremessou') { this.anel(x, z, 1.8, 0xffd25a, .3); this.anel(x - e.dx, z - e.dz, 1.1, 0xffffff, .2); for (let i = 0; i < 22; i++) this.p(x - e.dx * 1.1, .2 + Math.random() * .5, z - e.dz * 1.1, i % 3 ? 0xdfe6f4 : 0xffd98a, { v: 1.6, vx: -e.dx * (2 + Math.random() * 5), vz: -e.dz * (2 + Math.random() * 5), vy: 1.6, vida: .55, s: .16 }); this.tremor = Math.max(this.tremor, .16); this.pausa = Math.max(this.pausa || 0, .06); }
      if (e.type === 'quique') { this.anel(x, z, 1.1, 0xffe07a, .25, .9, .4); this.estouro(x, .4, z, 0xffe07a, 14, { v: 3.6, vy: 2.6, g: -9, vida: .45, s: .09 }); this.pausa = Math.max(this.pausa || 0, .03); }
      if (e.type === 'assobio') { this.anel(x, z, 1.2, 0x7de8ff, .3); this.anel(x, z, 2.2, 0x7de8ff, .5, .5); this.rotulo(x, 1.8, z, 'Fiiu!', '#7de8ff'); }
      if (e.type === 'ordem') { this.anel(x, z, 1.1, 0xff7a5a, .4); this.anel(x, z, .6, 0xff7a5a, .6); this.rotulo(x, 1.8, z, 'Pega!', '#ff9686'); }
      if (e.type === 'arranque') { this.anel(x, z, 1.3 + e.k, 0xffa23a, .3); for (let i = 0; i < 16 * e.k + 6; i++) this.p(x - e.dx, .25, z - e.dz, [0xffe07a, 0xffa23a, 0xff5626][i % 3], { v: 1.2, vx: -e.dx * 6, vz: -e.dz * 6, vy: 1, vida: .4, s: .14 }); this.tremor = Math.max(this.tremor, .1); }
      if (e.type === 'carregou') { const c = EFEITOS[e.efeito].cor; e.type = 'prendeu'; this.anel(x, z, 1.5, c, .5); this.brilho(x, 1.5, z, c, 26); this.rotulo(x, 3, z, `${e.fica.nome} · ${e.n} de ${PENTE}`, c); }
      if (e.type === 'consumiu') { const c = EFEITOS[e.efeito].cor; for (const b of e.m.blocos) if (b.tipo === 'relicario') for (let i = 0; i < 16; i++) { const a = i / 16 * 6.283; this.p(b.x + Math.cos(a) * 1.1, b.h + .3, b.z + Math.sin(a) * 1.1, c, { v: .1, vx: -Math.cos(a) * 2.6, vz: -Math.sin(a) * 2.6, vida: .4, s: .1 }); } this.rotulo(x, 2.4, z, 'Consumida: nada vinha depois', '#aab4cc'); }
      if (e.type === 'pulou') this.rotulo(x, 1.8, z, 'Fui!', '#ffd25a');
      if (e.type === 'escorreu') { const c = EFEITOS[e.efeito].cor; for (const b of e.m.blocos) for (let i = 0; i < 3; i++) this.p(b.x + (Math.random() - .5) * .5, b.h + .2, b.z + (Math.random() - .5) * .5, c, { v: .5, vy: -.4, g: -5, vida: .5, s: .08 }); this.rotulo(x, 2, z, 'Escorreu', '#aab4cc'); }
    }
    for (const m of this.m.maqs) {
      const v = Math.hypot(m.vx, m.vz); if (v < 2 || m.fase !== 'viva') continue;
      if (m.deriva > .05 || m.solto || m.volta) for (const b of m.blocos) if (b.tipo === 'roda' && Math.random() < .55) { const q = m.deriva > .9 ? 0xff7a3a : m.deriva > .05 ? 0xffd25a : 0xcfd6ea; this.p(b.x, .08, b.z, q, { v: .9, vx: -m.vx * .15, vz: -m.vz * .15, vy: m.deriva > .05 ? 1.7 : .8, g: m.deriva > .05 ? -6 : 0, vida: .4, s: m.deriva > .05 ? .07 : .12 }); }
    }
    VISTA_EV.call(this, aoNo);
  },
  /** Uma conta para cada magia presa, na cor dela. A da frente, maior, é a próxima a sair. */
  relicario(b, d, m) {
    const C = b.carga; if (C) { const n = C.resta; C.resta = 0; const max = C.max; C.max = 1; VISTA_REL.call(this, b, d, m); C.resta = n; C.max = max; } else VISTA_REL.call(this, b, d, m); if (!C || m.fase !== 'viva') return;
    d.luz.scale.setScalar(1); d.halo.scale.setScalar(1.4 + b.pente.length * .3); b.pente.forEach((c, i) => { const a = this.t * 1.7 - i * 6.283 / PENTE; this.p(b.x + Math.cos(a) * .58, b.h + .1, b.z + Math.sin(a) * .58, EFEITOS[c.ef].cor, { v: 0, vida: .09, s: i ? .13 : .21 }); });
  },
  marcas(dt) { VISTA_MARCAS.call(this, dt); for (const m of this.m.maqs) if (m.ordem && m.ordem.q && !m.ordem.q.morto && Math.random() < .5) { const q = m.ordem.q, a = this.t * 5 + (Math.random() < .5 ? 3.14 : 0); this.p(q.x + Math.cos(a) * .6, q.y + .1, q.z + Math.sin(a) * .6, 0xff7a5a, { v: 0, vida: .25, s: .1 }); } },
});
{ const ev = SOM.evento; SOM.evento = function (e) { const M = { balanco: ['esquiva', .35, 1.3 - .25 * (e.n || 0)], arremessou: ['impacto', 1, .7], quique: ['metal', .7, .9], assobio: ['esquiva', .8, 2.6], ordem: ['aviso', .4, 1.6], arranque: ['vento', .8, 1.6], derrapou: ['vapor', .3, 1.9], pulou: ['esquiva', .7, .9], escorreu: ['vapor', .35, 1.7], consumiu: ['vapor', .5, .8], prendeu: ['prisma', .8, 1 + .12 * (e.n || 0)] }[e.type]; if (M) this.tocar(...M); ev.call(this, e); }; }
comecar();
