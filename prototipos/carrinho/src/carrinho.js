// O carrinho em campo: martelada arremessa, chamado traz de volta, piloto derrapa e pula fora.
// E o Relicário como pente: a Mine prende magia, o carro solta quando faz alguma coisa. Completa a classe Batalha.
const GOLPES = [{ dura: .32, bate: .08, dano: 10 }, { dura: .36, bate: .1, dano: 12 }, { dura: .55, bate: .24, dano: 28 }], ELO_GOLPE = .6;
/** Quantas magias cabem num Relicário. A primeira que entra é a primeira que sai. */
const PENTE = 4;
Object.assign(PASSA_MAGIA, { roda: 'deixa um rastro da magia no chão, no arremesso e na derrapagem', fornalha: 'banha o carro inteiro no arranque', placa: 'a pancada solta a magia, dada ou recebida' });
PARTES.roda.faz = 'Anda com piloto, ou quando o martelo arremessa. Encostada na Cabeça, o carro obedece a um alvo.';
PARTES.relicario.faz = `Guarda até ${PENTE} magias da Mine: o que vinha depois do nível que bateu nele. Elas saem, uma por vez, quando o carro bate, corta ou arranca.`;
PARTES.cabeca.faz = 'Olha sempre para o inimigo. Encostada numa Roda, o carro vai atrás de quem você marcar.';

// Conselhos da Oficina que contavam com a magia entrando no carro por qualquer lado.
for (const [L, fora] of [[COMBINA_FORMA, ['onda', 'selo']], [COMBINA, ['ar', 'fogo', 'terra']]]) for (let i = L.length - 1; i >= 0; i--) if ((fora.includes(L[i][1]) && !L[i][0].includes('ventilador')) || (L === COMBINA_FORMA && L[i][0].includes('canhao'))) L.splice(i, 1);

const DE_ANTES = {}; for (const k of ['guiar', 'paredes', 'contatos', 'passoMaquina', 'temperar', 'subir', 'mexerHeroi', 'gastar', 'engolir', 'banhar', 'ferir', 'ferirBloco', 'herdar', 'mover', 'conjurar', 'recolherSelo', 'prenderElo', 'erguer']) DE_ANTES[k] = Batalha.prototype[k];
const velMax = m => limita(7.5 + 32 / m.massa, 8.5, 13.6) * (m.rodas ? 1 : .55) * (m.ef === 'ar' ? 1.2 : 1);

Object.assign(Batalha.prototype, {
  // ---------- martelo: conserta, conserta, arremessa ----------
  martelo(h) {
    if (h.queda > 0 || h.caiu || h.monta) return; if (h.golpe > 0) return;
    const segue = h.nGolpe !== undefined && this.t < h.fimGolpe + ELO_GOLPE, n = segue ? (h.nGolpe + 1) % 3 : 0, G = GOLPES[n];
    Object.assign(h, { nGolpe: n, golpe: G.dura, bateEm: this.t + G.bate, fimGolpe: this.t + G.dura }); this.ev('balanco', { x: h.x, z: h.z, n });
  },
  mexerHeroi(h, dt) { DE_ANTES.mexerHeroi.call(this, h, dt); if (h.bateEm && this.t >= h.bateEm) { h.bateEm = 0; if (!h.caiu && !h.monta) this.acertar(h); } },
  acertar(h) {
    const n = h.nGolpe, G = GOLPES[n], x = h.x + h.dx * .8, z = h.z + h.dz * .8, ef = h.infusao; let pegou = false;
    for (const b of this.mobs) {
      if (b.morto || b.y > 1.3) continue; const rx = b.x - h.x, rz = b.z - h.z, d = Math.hypot(rx, rz) || .01;
      if (!(n === 0 ? Math.hypot(b.x - x, b.z - z) < .85 + b.r : n === 1 ? d < 1.6 + b.r && (rx * h.dx + rz * h.dz) / d > -.15 : Math.hypot(rx - h.dx, rz - h.dz) < 1.3 + b.r)) continue; pegou = true;
      if (b.mob === 'barril') { this.lancar(b, h.dx, h.dz, 11, 4); continue; } this.ferir(b, G.dano, { modo: 'impacto', dx: h.dx, dz: h.dz }); if (b.morto) continue; if (ef) this.somar(b, ef, 1, h.dx, h.dz);
      if (n === 2) this.lancar(b, h.dx + rx / d * .4, h.dz + rz / d * .4, 8.5, 4.8); else { b.tonto = Math.max(b.tonto, n ? .75 : .35); b.prep = 0; }
    }
    const c = this.em(x, z); if (c && c.b === 'C') { c.dura = (c.dura ?? 5) - (n === 2 ? 2 : 1); this.ev('faisca', { x, y: .6, z }); if (c.dura <= 0) this.quebrarParede(c); }
    const r = n === 2 ? 1.15 : .85, m = this.maqs.find(q => q.fase === 'viva' && q.blocos.some(k => Math.hypot(k.x - x, k.z - z) < r));
    if (m) { pegou = true; if (n === 2 && !(m.pane > 0)) this.arremessar(m, h.dx, h.dz); else if (m.pane > 0 || this.inteireza(m) < .999) this.consertar(m); }
    this.ev(pegou ? 'pancada' : 'bater', { x, y: .6, z, v: n === 2 ? 10 : 6, efeito: ef || 'arcano' });
  },
  /** O carro sai para onde o Rudeus olha. Leve vai longe e quica, pesado vai perto e não para em ninguém. */
  arremessar(m, dx, dz) {
    const l = Math.hypot(dx, dz) || 1, v = velMax(m); m.volta = m.ordem = null; m.solto = { t: 0, quiques: 0 }; m.vx = dx / l * v; m.vz = dz / l * v; m.turbo = Math.max(m.turbo, 1.5);
    this.ev('arremessou', { m, x: m.x, z: m.z, dx: dx / l, dz: dz / l, v }); this.arrancar(m); this.facanha('arremesso');
  },
  /** Um assobio: o carro volta para o Rudeus, por cima de quem estiver no caminho. */
  chamarMaq(m) { if (m.fase !== 'viva' || m.piloto) return false; if (!m.rodas) { this.ev('texto', { x: m.x, z: m.z, texto: 'Sem rodas' }); return false; } m.solto = m.ordem = null; m.volta = { t: 0 }; this.ev('assobio', { m, x: this.rudeus.x, z: this.rudeus.z }); this.arrancar(m); return true; },
  /** Cabeça encostada numa roda: o carro obedece a um alvo. */
  obedece(m) { return m.rodas > 0 && m.blocos.some(b => b.tipo === 'cabeca' && [0, 1, 2, 3, 4, 5].some(d => { const q = m.p[passo3(b.key, d)]; return q && q[0] === 'roda'; })); },
  mandar(m, x, z) {
    let q = null, md = 1.6; for (const b of this.mobs) if (!b.morto && b.mob !== 'barril') { const d = Math.hypot(b.x - x, b.z - z) - b.r; if (d < md) { md = d; q = b; } }
    m.solto = m.volta = null; m.ordem = { q, x, z }; this.ev('ordem', { m, x: q ? q.x : x, z: q ? q.z : z }); this.arrancar(m); return true;
  },

  /** Roda presa na Cabeça continua no chassi: ela não gira junto com a mira. */
  erguer(m, p) { DE_ANTES.erguer.call(this, m, p); for (const b of m.blocos) if (b.tipo === 'roda') b.gira = null; },

  // ---------- pilotar ----------
  subir(h, m) { const r = DE_ANTES.subir.call(this, h, m); m.solto = m.volta = m.ordem = null; m.deriva = 0; return r; },
  rapido(m) { return m && m.y < .3 && Math.hypot(m.vx, m.vz) > 3.4; },
  /** O Rudeus rola para fora e o carro segue reto. Na primeira pancada, o Relicário despeja o que sobrou. */
  pularFora(h) {
    const m = h.monta, v = Math.hypot(m.vx, m.vz), dx = m.vx / v, dz = m.vz / v, vx = m.vx, vz = m.vz, px = m.x - dx * (m.raio + .7), pz = m.z - dz * (m.raio + .7), c = this.em(px, pz); this.descerDa(h);
    if (this.firme(c) && !this.solida(c)) Object.assign(h, { x: px, z: pz, sx: px, sz: pz }); h.dash = .3; h.dx = dx; h.dz = dz; const k = Math.max(9, Math.min(14, v * 1.35)) / v; m.vx = vx * k; m.vz = vz * k; m.solto = { t: 0, quiques: 0, tudo: true }; this.facanha('pulou'); this.ev('pulou', { m, x: h.x, z: h.z }); this.arrancar(m);
  },

  guiar(m, dt, tb) {
    m.acao = (m.acao || 0); for (const k of ['impulso', 'macio', 'espera']) if (m[k] > 0) m[k] = Math.max(0, m[k] - dt); if (m.y > .15) return;
    if (m.solto) return this.deslizarSolto(m, dt); if (m.comando && m.rodas) return this.pilotar(m, dt, tb); if (m.comando || !m.rodas) return DE_ANTES.guiar.call(this, m, dt, tb);
    if (m.volta) return this.voltar(m, dt); if (m.ordem) return this.cumprir(m, dt);
    // Sem ordem: perto da briga ele espera; em paz, segue a dupla devagar.
    if (!this.rudeus) { m.demo = (m.demo ?? .8) - dt; if (m.demo <= 0 && m.alvo) { m.demo = 1.5; return this.arremessar(m, m.alvo.x - m.x, m.alvo.z - m.z); } const q = Math.exp(-7 * dt); m.vx *= q; m.vz *= q; m.w *= q; return; } // na bancada ele se arremessa sozinho
    const r = this.rudeus, d = Math.hypot(r.x - m.x, r.z - m.z), briga = this.mobs.some(b => !b.morto && b.mob !== 'barril' && (Math.hypot(b.x - m.x, b.z - m.z) < 12 || Math.hypot(b.x - r.x, b.z - r.z) < 9)); m.segue = !briga && !r.caiu && !(m.espera > 0) && d > (m.segue ? 3 : 5.5);
    if (m.segue) { const a = m.alvo, da = m.dAlvo, v = m.vel; m.alvo = null; m.dAlvo = 1e9; m.vel = v * .62; DE_ANTES.guiar.call(this, m, dt, 1); Object.assign(m, { alvo: a, dAlvo: da, vel: v }); return; }
    const q = Math.exp(-7 * dt); m.vx *= q; m.vz *= q; m.w *= q; m.gas = 0;
  },
  /** Vira o bico para onde ele está indo. */
  aprumar(m, dt, k = 13) { if (Math.hypot(m.vx, m.vz) > .6) { m.ang += difAng(angDe(m.vx, m.vz), m.ang) * Math.min(1, dt * k); m.w = 0; } },
  deslizarSolto(m, dt) {
    const s = m.solto; s.t += dt; let v = Math.hypot(m.vx, m.vz);
    if (m.rodas && m.torto) { const [a, b] = rodar(m.vx, m.vz, -m.torto * v * .42 * dt); m.vx = a; m.vz = b; } // roda só de um lado: sai em curva
    const f = m.rodas ? Math.max(0, v - dt * (1.1 + v * (.5 + m.massa * .028))) : Math.max(0, v - dt * 14); if (v > .01) { m.vx *= f / v; m.vz *= f / v; } this.aprumar(m, dt); this.beirada(m, dt); v = Math.hypot(m.vx, m.vz); m.gas = v > 1 ? 1 : 0;
    if (v < 1.7 || s.t > 4) { if (s.tudo) this.despejar(m, m.x, m.z, ...rodar(0, -1, m.ang)); m.solto = null; }
  },
  /** Caminho livre para a largura do carro. */
  retaLarga(m, x, z) { const l = Math.hypot(x - m.x, z - m.z) || 1, nx = -(z - m.z) / l * .75, nz = (x - m.x) / l * .75; return [-1, 0, 1].every(k => this.reta(m.x + nx * k, m.z + nz * k, x + nx * k * .4, z + nz * k * .4)); },
  irPara(m, x, z, V, dt, s) {
    let px = x, pz = z; if (!this.retaLarga(m, x, z)) { if ((s.tr = (s.tr || 0) - dt) <= 0) { s.tr = .3; s.rota = this.rota({ x: m.x, z: m.z }, x, z); } const R = s.rota || []; while (R.length > 1 && Math.hypot(R[0].x - m.x, R[0].z - m.z) < 1.1) R.shift(); let p = R[0]; for (const q of R.slice(0, 7)) if (this.retaLarga(m, q.x, q.z)) p = q; if (p) { px = p.x; pz = p.z; } }
    const l = Math.hypot(px - m.x, pz - m.z) || 1, k = Math.min(1, dt * 5.5); m.vx += ((px - m.x) / l * V - m.vx) * k; m.vz += ((pz - m.z) / l * V - m.vz) * k; this.aprumar(m, dt, 10); this.beirada(m, dt); m.gas = 1;
  },
  voltar(m, dt) {
    const s = m.volta, r = this.rudeus, d = Math.hypot(r.x - m.x, r.z - m.z); s.t += dt; if (d < m.raio + 1.15 || s.t > 7) { m.volta = null; m.vx *= .35; m.vz *= .35; return; } this.irPara(m, r.x, r.z, velMax(m) * .82 * limita(d / 3.4, .45, 1), dt, s);
  },
  /** Vai até o alvo e passa por cima. Quem atira para antes. Vencido o alvo, pega o vizinho e depois espera. */
  cumprir(m, dt) {
    const o = m.ordem; if (o.q && o.q.morto) { let q = null, md = 6; for (const b of this.mobs) if (!b.morto && b.mob !== 'barril' && b.nasce <= 0) { const d = Math.hypot(b.x - m.x, b.z - m.z); if (d < md) { md = d; q = b; } } if (!q) { m.ordem = null; return; } Object.assign(o, { q, passa: 0 }); }
    const p = o.q || o, d = Math.hypot(p.x - m.x, p.z - m.z), V = velMax(m) * .7; if (!o.q && d < 1) { m.ordem = null; return; }
    if (o.q && m.dist && d < m.dist && this.livre(m.x, m.z, p.x, p.z, false)) { const k = Math.exp(-6 * dt); m.vx *= k; m.vz *= k; m.ang += difAng(angDe(p.x - m.x, p.z - m.z), m.ang) * Math.min(1, dt * 6); m.w = 0; return; }
    // Passou por cima: segue mais um pouco antes de dar a volta, em vez de girar em cima dele.
    if (o.q && !m.dist && d < m.raio + .5 && !(o.passa > 0)) o.passa = .45; if (o.passa > 0) { o.passa -= dt; const v = Math.hypot(m.vx, m.vz) || 1; this.irPara(m, m.x + m.vx / v * 2, m.z + m.vz / v * 2, V, dt, {}); return; }
    this.irPara(m, p.x, p.z, V, dt, o);
  },
  /** Direção com derrapagem: segurar Espaço solta a traseira, e largar dá um arranque para onde o bico aponta. */
  pilotar(m, dt, tb) {
    const C = m.comando, [fx, fz] = rodar(0, -1, m.ang); let gas = 0, leme = 0, vf = m.vx * fx + m.vz * fz, vl = m.vx * fz - m.vz * fx; const v0 = Math.hypot(vf, vl), jato = m.jato > this.t;
    if (C.dx || C.dz) { const d = difAng(angDe(C.dx, C.dz), m.ang); if (Math.abs(d) > 2.3 && v0 < 2 && !C.deriva) { gas = -.7; leme = -limita(difAng(d + Math.PI, 0) * 3, -1, 1); } else { leme = limita(d * 3.4, -1, 1); gas = Math.abs(d) > 1.1 ? .45 : 1; } }
    const der = C.deriva && v0 > 2.2 && !(m.impulso > 0); if (der) { if (!m.deriva) { m.acaoDeriva = false; this.ev('derrapou', { m }); } m.deriva = (m.deriva || 0) + dt; if (m.deriva > .22 && !m.acaoDeriva) { m.acaoDeriva = true; this.riscar(m); } gas = Math.max(gas, .75); }
    else if (m.deriva) { if (m.deriva > .3) { const k = limita(m.deriva / 1.1, .35, 1); m.impulso = .3 + .3 * k; vf = Math.max(vf, 0) + 3 + 5.5 * k; this.ev('arranque', { m, x: m.x, z: m.z, dx: fx, dz: fz, k }); this.banharTudo(m); if (k > .9) this.facanha('derrapou'); } m.deriva = 0; }
    const quer = gas * m.vel * tb * (m.impulso > 0 ? 1.9 : der ? 1.12 : 1), k = Math.min(1, dt * (2 + m.rodas * 5 / m.massa)); if (!jato || quer > vf) vf += (quer - vf) * k; vl *= Math.exp(-(jato ? 1.5 : der ? .9 : 7) * dt);
    const giro = leme * (2.9 + 2 / Math.max(1, m.massa * .2)) * (der ? 1.75 : 1); m.w += (giro - m.w) * Math.min(1, dt * (m.rodas > 1 ? der ? 6 : 9 : 3)); if (m.torto) m.w -= m.torto * vf * dt * 5;
    m.gas = gas; m.vx = fx * vf + fz * vl; m.vz = fz * vf - fx * vl; const v = Math.hypot(m.vx, m.vz); if (v > 14) { m.vx *= 14 / v; m.vz *= 14 / v; } if (!jato && !(m.voando > 0)) this.frear(m);
  },
  /** Solto ou voltando, ele raspa na beirada em vez de cair. */
  beirada(m, dt) {
    const base = m.blocos.filter(b => !b.ly && !b.gira), apoio = (x, z) => base.reduce((s, b) => { const c = this.em(b.x + x, b.z + z); return s + (!c || this.firme(c) || this.solida(c) ? 1 : 0); }, 0), min = base.length * .7, T = dt + .05, X = m.vx * T, Z = m.vz * T, livre = (x, z) => apoio(x, z) >= min;
    if (livre(X, Z) || apoio(0, 0) < min) return; const v = Math.hypot(m.vx, m.vz); if (livre(X, 0)) m.vz *= -.3; else if (livre(0, Z)) m.vx *= -.3; else { m.vx *= -.3; m.vz *= -.3; } if (v > 4) this.ev('batida', { x: m.x, y: .2, z: m.z, v });
  },

  // ---------- bater ----------
  passoMaquina(m, dt) {
    DE_ANTES.passoMaquina.call(this, m, dt); if (m.fim) return;
    if (m.descarga) { const D = m.descarga; if ((D.t -= dt) <= 0) { D.t = .13; const r = m.blocos.find(b => b.tipo === 'relicario' && b.carga); if (r) { const C = this.gastar(m, r); this.lancarDaMaquina(m, C.F, r.mago, D.x, D.z, D.dx, D.dz, { forca: 1.4 }); } else m.descarga = null; } }
    if (m.rastro) this.passoRastro(m, dt);
  },
  /** Na parede o carro solto quica, e quase não se machuca. Placa na frente não sente nada. */
  paredes(m) {
    const livre = !!(m.solto || m.volta || m.impulso > 0); if (!livre) return DE_ANTES.paredes.call(this, m); const vx = m.vx, vz = m.vz, n = this.fx.length; m.macio = .1; DE_ANTES.paredes.call(this, m); if (m.fim) return;
    const novos = this.fx.slice(n), bat = novos.find(e => e.type === 'batida'); if (!bat || novos.some(e => e.type === 'quebrar' || e.type === 'rompeu')) return;
    if (m.solto) { const e = limita(.98 - m.massa * .045, .25, .75), k = (1 + e) / 1.2 - 1; m.vx += (m.vx - vx) * k; m.vz += (m.vz - vz) * k; m.w = 0; if (++m.solto.quiques === 2) this.facanha('tabela'); this.ev('quique', { x: bat.x, z: bat.z, v: bat.v }); }
    if (bat.v > 4) this.baterForte(m, bat.x, bat.z, vx, vz, null);
  },
  ferirBloco(m, b, d) { return DE_ANTES.ferirBloco.call(this, m, b, m.macio > 0 && this.naParede(b) ? d * (b.tipo === 'placa' || m.blocos.some(q => q.tipo === 'placa' && Math.hypot(q.x - b.x, q.z - b.z) < .9) ? 0 : .18) : d); },
  naParede(b) { for (const [x, z] of [[.4, 0], [-.4, 0], [0, .4], [0, -.4]]) if (this.solida(this.em(b.x + x, b.z + z))) return true; return false; },
  contatos(m, dt) {
    this.batendo = m; this.batidos = []; const vx = m.vx, vz = m.vz; DE_ANTES.contatos.call(this, m, dt); if (m.solto || m.volta) { m.vx += (vx - m.vx) * .55; m.vz += (vz - m.vz) * .55; } const L = this.batidos; // embalado, ele perde menos na trombada this.batendo = null; if (m.fim) return;
    for (const [q, dx, dz] of L) this.baterForte(m, q.x, q.z, dx, dz, q);
  },
  /** Atropelar vale mais quando alguém mandou: arremesso, volta ou arranque. */
  ferir(b, dano, o = {}) { const m = this.batendo; if (m && o.modo === 'impacto') { if (m.solto || m.volta || m.impulso > 0 || m.deriva > .2) dano *= 1.5; if (o.dx !== undefined && dano > 8) this.batidos.push([b, o.dx, o.dz]); } return DE_ANTES.ferir.call(this, b, dano, o); },
  baterForte(m, x, z, dx, dz, q) {
    if (m.solto && m.solto.tudo && this.despejar(m, x, z, dx, dz)) return;
    for (const b of m.blocos) if (b.tipo === 'placa' && b.rel && Math.hypot(b.x - x, b.z - z) < 1.2) return void this.golpe(m, b, x, z, dx, dz, q);
    // Relicário que não encosta em nada que solte: a própria batida o abre.
    for (const b of m.blocos) if (b.tipo === 'relicario' && b.carga && !b.gira && !(b.ligas || []).some(a => a.tipo !== 'fornalha') && !((b.cdRel || 0) > this.t)) { b.cdRel = this.t + .5; const C = this.gastar(m, b); return this.lancarDaMaquina(m, C.F, b.mago, x, z, dx, dz, { quem: q }); }
  },
  despejar(m, x, z, dx, dz) { if (m.solto) m.solto.tudo = false; if (!m.blocos.some(b => b.tipo === 'relicario' && b.carga)) return false; m.descarga = { t: 0, x, z, dx, dz }; if (m.blocos.reduce((s, b) => s + (b.pente ? b.pente.length : 0), 0) >= 3) this.facanha('despejo'); return true; },

  // ---------- Relicário: um pente de magias ----------
  arrancar(m) { this.banharTudo(m); this.riscar(m); },
  /** Encostado na Fornalha, o arranque banha o carro inteiro. Um elemento que ainda está valendo não gasta outra magia. */
  banharTudo(m) { const f = m.blocos.find(b => b.tipo === 'fornalha'); if (!f || !f.rel) return; const r = this.prontos(f)[0]; if (!r || r.carga.ef === 'arcano' || (m.ef === r.carga.ef && m.efT > 3)) return; const C = this.gastar(m, r); this.temperar(m, C.ef, 0, 0, true); },
  /** Encostado numa roda, o caminho fica marcado com o elemento. */
  riscar(m) { const b = m.blocos.find(q => q.tipo === 'roda' && this.prontos(q).length); if (!b || m.rastro) return; const C = this.gastar(m, this.prontos(b)[0]); if (C.ef !== 'arcano') m.rastro = { ef: C.ef, t: 1.5, tique: 0 }; },
  passoRastro(m, dt) {
    const R = m.rastro; if ((R.t -= dt) <= 0) { m.rastro = null; return; } if ((R.tique -= dt) > 0) return; R.tique = .07; const v = Math.hypot(m.vx, m.vz) || 1, dx = m.vx / v, dz = m.vz / v;
    for (const b of m.blocos) if (b.tipo === 'roda') { const c = this.em(b.x, b.z); if (!c) continue; this.naCasa(c, R.ef, 1, dx, dz); if (c.b === '.') c.poca = { efeito: R.ef, resta: 3.5 }; }
    for (const q of this.mobs) if (!q.morto && q.nasce <= 0 && (q.hits.risco || 0) < this.t && Math.hypot(q.x - m.x, q.z - m.z) < m.raio + .5) { q.hits.risco = this.t + .6; this.noCorpo(q, R.ef, .7, dx, dz, null); }
  },
  atualizar(b) { b.carga = b.pente && b.pente.length ? { F: b.pente[0].F, ef: b.pente[0].ef, resta: b.pente.length, max: PENTE } : null; },
  gastar(m, r, q = 1) { const C = r.carga; r.frac = (r.frac || 0) + q; if (r.frac >= .99) { r.frac = 0; r.pente.shift(); this.atualizar(r); if (!r.carga) this.ev('vazio', { m, b: r, x: r.x, z: r.z }); } return C; },
  /** O nível que bate no Relicário se gasta para abrir a porta, e o que vinha depois fica preso. Sem nada depois, a magia some e nada fica. */
  engolir(m, F, lance) {
    if (!F || soElo(F)) return false; const rs = m.blocos.filter(b => b.tipo === 'relicario'); if (!rs.length) return false; if (lance && m.ultLance === lance) return true; m.ultLance = lance;
    const bateu = this.noAtual ? [this.noAtual] : F.raizes, visto = new Set(), resto = bateu.flatMap(n => n.elos.map(e => e.filho)).filter(n => !visto.has(n.key) && visto.add(n.key)), fica = resto; if (!fica.length) { this.ev('consumiu', { m, x: m.x, z: m.z, efeito: bateu[0].efeito }); return true; }
    const G = { raizes: fica, mana: F.mana, nome: nomear(fica), valido: true };
    const r = rs.sort((a, b) => (a.pente || []).length - (b.pente || []).length)[0]; r.pente ||= []; const cheia = r.pente.length >= PENTE; if (cheia) r.pente.shift(); r.pente.push({ F: G, ef: fica[0].efeito }); this.atualizar(r); if (r.pente.length === PENTE) this.facanha('pente');
    this.ev('carregou', { m, F, fica: G, x: r.x, z: r.z, efeito: fica[0].efeito, n: r.pente.length }); return true;
  },
  herdar(m, velha) { DE_ANTES.herdar.call(this, m, velha); for (const b of m.blocos) { const v = velha.blocos.find(q => q.key === b.key); if (v && v.pente) { b.pente = v.pente; this.atualizar(b); } } },
  blocosVazios(m) { return m.blocos.filter(b => b.tipo === 'relicario' && (b.pente || []).length < PENTE).length; },
  barrilRunico(m, b) { for (const r of this.prontos(b)) while (r.carga) { const C = this.gastar(m, r); this.lancarDaMaquina(m, C.F, r.mago, b.x, b.z, b.dx || 0, b.dz || -1, { forca: 1.4 }); } },

  // ---------- sem Relicário, a magia escorre ----------
  escorrer(m, ef) { if ((m.escorreu || 0) > this.t) return; m.escorreu = this.t + .8; this.ev('escorreu', { m, x: m.x, z: m.z, efeito: ef }); },
  /** `dentro`: a magia que sai do Relicário pela Fornalha. É o único jeito de um elemento entrar no carro. */
  temperar(m, ef, dx, dz, dentro) {
    if (!dentro) { if (!this.temRelicario(m)) this.escorrer(m, ef); return; }
    if (ef !== 'ar') { m.ultMagia = 0; return DE_ANTES.temperar.call(this, m, ef, dx, dz); } m.ef = 'ar'; m.efT = 12; m.turbo = 6; this.ev('temperou', { m, x: m.x, z: m.z, efeito: ef });
  },
  dosar() { },
  banhar(m, ef, dx, dz, f) { if (!f || (f.ctx && (f.ctx.deMaq || f.ctx.solta)) || (f.dono && f.dono.maq === m)) return; if (!this.temRelicario(m)) return this.escorrer(m, ef); this.noAtual = f.no; this.engolir(m, f.ctx && f.ctx.F, f.ctx && f.ctx.lance); this.noAtual = null; },
  mover(f, dt) { this.noAtual = f.no; const r = DE_ANTES.mover.call(this, f, dt); this.noAtual = null; return r; },
  recolherSelo(f) { const m = this.maqEm(f.x, f.z, .2); return m && this.temRelicario(m) ? DE_ANTES.recolherSelo.call(this, f) : false; },
  prenderElo(no, ctx, m) { return this.temRelicario(m) ? DE_ANTES.prenderElo.call(this, no, ctx, m) : this.escorrer(m, no.efeito); },
  conjurar(F, quem, mx, mz) {
    const a = quem === this.mine ? this.maqEm(mx, mz) : null; if (!a || this.temRelicario(a)) return DE_ANTES.conjurar.call(this, F, quem, mx, mz);
    this.maqEm = () => null; try { return DE_ANTES.conjurar.call(this, F, quem, mx, mz); } finally { delete this.maqEm; }
  },
});

/** No corpo do carro o Relicário não lança sozinho: espera o carro fazer alguma coisa. Na Cabeça e no Rotor, a máquina é que faz. */
{ const lanca = ARMAS.relicario; ARMAS.relicario = function (m, b, dt, tb) { if (b.gira) lanca.call(this, m, b, dt, tb); }; }

// As do carrinho vêm primeiro na lista. Das antigas ficam as que ainda fazem sentido.
const FEITOS_ANTES = { ...FACANHAS }; for (const k in FACANHAS) delete FACANHAS[k];
Object.assign(FACANHAS, {
  arremesso: ['Bola de ferro', 'Martele o carro três vezes seguidas'], tabela: ['Tabela', 'Faça o carro quicar duas vezes num arremesso'], derrapou: ['Traseira solta', 'Segure a derrapagem até o arranque máximo'],
  pulou: ['Fui!', 'Aperte E com o carro correndo'], pente: ['Pente cheio', `Prenda ${PENTE} magias no mesmo Relicário`], despejo: ['Despejo', 'Pule fora com três magias guardadas'],
}); for (const k of ['estilhaco', 'boliche', 'buraco', 'espeto', 'cadeia', 'fatiador', 'bigorna', 'repeteco', 'triz']) FACANHAS[k] = FEITOS_ANTES[k];

/** Os quatro do teste: dois do prólogo, um torto e um que obedece. */
const DO_CARRINHO = [
  { nome: 'Carro de Serra', nota: 'O primeiro do prólogo. Sem Relicário: a magia escorre.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,0', D, 'roda'], ['0,0,-1', D, 'roda'], ['0,0,-1', F, 'serra']) },
  { nome: 'Carro do Relicário', nota: 'O Relicário encosta na Serra e na Fornalha.', p: montar3(['0,0,0', F, 'relicario'], ['0,0,0', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,-1', F, 'serra']) },
  { nome: 'Aríete', nota: 'Pesado, com placa na frente. Vai perto e não para em ninguém.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', D, 'bloco'], ['0,0,-1', F, 'placa'], ['1,0,-1', F, 'placa'], ['0,0,0', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,0', C, 'bloco']) },
  { nome: 'Cão de caça', nota: 'A Cabeça encosta nas rodas: vai atrás de quem você marcar.', p: montar3(['0,0,0', F, 'cabeca'], ['0,0,-1', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,0', D, 'serra'], ['0,0,0', C, 'bloco']) },
  { nome: 'Riscador', nota: 'O Relicário entre as rodas: cada arranque marca o chão.', p: montar3(['0,0,0', F, 'relicario'], ['0,0,-1', D, 'roda'], ['0,0,-1', F, 'placa'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda']) },
  { nome: 'Bumerangue', nota: 'Rodas só de um lado: sai em curva e volta.', p: (() => { let p = novoProjeto(); for (const [a, d, t] of [['0,0,0', F, 'bloco'], ['0,0,0', D, 'roda'], ['0,0,-1', D, 'roda'], ['0,0,-1', F, 'serra'], ['0,0,0', 3, 'serra']]) p = prender(p, a, d, t, undefined, false).p; return p; })() },
];
PROJETOS.unshift(...DO_CARRINHO);
if (typeof module !== 'undefined') Object.assign(module.exports, { DO_CARRINHO, PENTE, montar3, FACANHAS });
