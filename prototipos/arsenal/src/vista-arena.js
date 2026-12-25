// Desenho da briga: máquinas, inimigos, tiros, destroços e clarões. E a mesa de montagem.
class VistaArena extends Vista {
  trocar(m) { this.limpar(); super.trocar(m); this.erguerFixos(); }
  limpar() { for (const L of [this.gMaq, this.gMob, this.gTiro]) if (L) for (const o of L.values()) this.grupo.remove(o.g || o); this.gMaq = new Map(); this.gMob = new Map(); this.gTiro = new Map(); this.cacos = []; this.aneis = []; this.raios = []; this.holo = null; if (this.gMarca) for (const o of this.gMarca.values()) this.grupo.remove(o); this.gMarca = new Map(); this.alvoMagia = null; }
  erguerFixos() {
    const g = this.grupo; if (this.imRaio && this.imRaio.parent === g) return;
    this.imRaio = new T.InstancedMesh(VistaArena.gRaio ||= new T.BoxGeometry(1, 1, 1), new T.MeshBasicMaterial({ color: 0xc8fbff, transparent: true, opacity: .95, blending: T.AdditiveBlending, depthWrite: false }), 260); this.imRaio.frustumCulled = false; g.add(this.imRaio);
    this.imTiro = new T.InstancedMesh(VistaArena.gTiro ||= new T.OctahedronGeometry(1), new T.MeshBasicMaterial(), 160); this.imTiro.frustumCulled = false; for (let i = 0; i < 160; i++) this.imTiro.setColorAt(i, hex(0xffffff)); g.add(this.imTiro); this.nTiro = 160; this.nRaio = 260;
  }
  atores() { const t = this.m.corpos; this.m.corpos = t.filter(b => b.tipo === 'mine' || b.tipo === 'rudeus'); super.atores(); this.m.corpos = t; }
  terreno() {
    super.terreno(); const p = []; for (const c of this.m.casas) if (c.espeto) for (const [a, b] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) { const n = this.m.at(c.i + a, c.j + b); if (!n || n.b === '#') continue; for (const u of [-.28, .28]) for (const y of [.22, .62]) p.push([G.cone(.11, .5, 5), K.aco, c.x + a * .7 + b * u, y, c.z + b * .7 + a * u, b * RETO, 0, -a * RETO]); p.push([G.caixa(a ? .08 : .98, .9, b ? .08 : .98), K.verm2, c.x + a * .5, .43, c.z + b * .5]); }
    if (p.length) { const o = new T.Mesh(fundeGeo(p), matCor); o.castShadow = true; this.grupo.add(o); }
  }

  // ---------- máquinas ----------
  soltaMaq(o) { this.grupo.remove(o.g); o.g.traverse(q => { if (q.userData.solta) q.geometry.dispose(); }); }
  maquinas(dt) {
    const M = this.m; for (const [m, o] of this.gMaq) if (m.fim || o.versao !== m.versao || (o.montando && m.fase === 'viva')) { this.soltaMaq(o); this.gMaq.delete(m); }
    for (const m of M.maqs) {
      let o = this.gMaq.get(m); if (!o) { const viva = m.fase === 'viva' || m.fase === undefined, r = montarMaquina(m.p, { junto: viva, avarias: new Map(m.blocos.filter(b => b.est).map(b => [b.key, b.est])) }), g = new T.Group(); r.raiz.scale.setScalar(U); r.raiz.position.set(-m.com[0], U * .5, -m.com[1]); g.add(r.raiz); o = { g, ...r, versao: m.versao, montando: !viva, alma: [] }; if (!viva) for (const [k, q] of r.pecas) o.alma.push({ q, fim: q.position.clone(), de: new T.Vector3((Math.random() - .5) * 9, Math.random() * 5 + 1, (Math.random() - .5) * 9), at: Math.random() * .35 }); this.grupo.add(g); this.gMaq.set(m, o); }
      const treme = m.pane > 0 ? .09 : m.turbo > 0 ? .012 : .005, roda = m.rodas ? (m.vx * -Math.sin(m.ang) + m.vz * -Math.cos(m.ang)) : 0; o.g.position.set(m.x + (Math.random() - .5) * treme, m.y + (m.fase === 'viva' && !(m.y > .05) ? Math.abs(Math.sin(this.t * 9 + m.id)) * Math.min(.05, Math.abs(roda) * .012) : 0), m.z); o.g.rotation.set(m.y < -.6 ? m.y * .25 : 0, m.ang, limita(-m.w * roda * .012, -.12, .12));
      for (const a of o.alma) { const k = limita((m.t / .42 - a.at) / (1 - a.at), 0, 1), e = k * k * (3 - 2 * k); a.q.position.lerpVectors(a.de, a.fim, e); a.q.scale.setScalar(.3 + .7 * e); a.q.rotation.z = (1 - e) * 3; if (Math.random() < .2) { const v = a.q.getWorldPosition(new T.Vector3()); this.p(v.x, v.y, v.z, 0x7dffb0, { v: .2, vida: .4, s: .08 }); } }
      for (const G2 of m.grupos.values()) { const q = o.grupos.get(G2.key); if (q) q.g.rotation.y = G2.ang; }
      if (m.pane > 0) this.emPane(m, dt);
      const cor = m.ef ? EFEITOS[m.ef].cor : null;
      for (const b of m.blocos) {
        const u = o.pecas.get(b.key); if (!u) continue; const d = u.userData; for (const q of d.gira) q.o.rotation[q.eixo] += dt * (b.tipo === 'roda' ? roda * 1.75 * -q.vel * -1 : q.vel * (m.tb || 1)); if (d.anda) { d.anda.position.z = b.tipo === 'mola' ? -b.ext * .9 : -b.ext / U * .9; if (d.espiral) d.espiral.scale.z = 1 + b.ext * 1.6; }
        if (d.luz) d.luz.material.color.set(b.tipo === 'fornalha' ? 0xffffff : cor || 0xffffff).multiplyScalar(b.tipo === 'fornalha' ? (m.turbo > 0 ? 1.4 : .9) + Math.sin(this.t * 11) * .15 : b.aceso ? 1.5 : 1);
        if (b.tipo === 'relicario') this.relicario(b, d, m);
        if (b.dose) { const c = EFEITOS[b.dose.ef].cor, a = this.t * 7 + b.x; for (let i = 0; i < 2; i++) this.p(b.x + Math.cos(a + i * 3.14) * .48, b.h + Math.sin(a * .7) * .2, b.z + Math.sin(a + i * 3.14) * .48, c, { v: 0, vida: .22, s: .1 }); this.brilho(b.x, 1, b.z, c, 5); }
        if (d.pende) { u.position.set(d.pende.x + (Math.random() - .5) * .05, d.pende.y + (Math.random() - .5) * .05, d.pende.z + (Math.random() - .5) * .05); if (Math.random() < .1) this.p(b.x, b.h + .25, b.z, 0xffa23a, { v: .9, vy: 1.6, g: -7, vida: .45, s: .06 }); if (Math.random() < .12) this.p(b.x, b.h + .3, b.z, 0x3a3f55, { v: .2, vy: 1.5, vida: 1, s: .16 }); } else if (b.est && Math.random() < .05) this.p(b.x, b.h + .3, b.z, 0x5a6078, { v: .2, vy: 1.1, vida: .8, s: .11 }); const X = b.x + b.dx * .4, Z = b.z + b.dz * .4;
        if (b.tipo === 'fornalha' && m.fase === 'viva' && Math.random() < (m.turbo > 0 ? .5 : .14)) { let y = b.h; for (const q of m.blocos) if (q !== b && Math.hypot(q.x - b.x, q.z - b.z) < .2) y = Math.max(y, q.h); this.p(b.x, y + .5, b.z, m.turbo > 0 ? 0xffb27a : 0xdfe6f4, { v: .2, vy: 1.4, vida: .9, s: .12 }); }
        if (b.tipo === 'emissor' && b.aceso) for (let i = 0; i < 3; i++) { const a = (Math.random() - .5) * .8, v = 6.5 + Math.random() * 2.5, c = cor || [0xffe07a, 0xffa23a, 0xff5626][Math.random() * 3 | 0]; this.p(X, b.h + .02, Z, c, { v: .15, vx: (b.dx - b.dz * a) * v, vz: (b.dz + b.dx * a) * v, vy: (.45 - b.h) * 1.6 + b.dy * 6, vida: .52, s: .15, arr: 1 }); if (i === 0) this.brilho(b.x + b.dx * 2, 1, b.z + b.dz * 2, c, 9); }
        if (b.tipo === 'rojao' && b.queima > 0) { for (let i = 0; i < 4; i++) this.p(X, b.h, Z, [0xffe07a, 0xffa23a, 0xff5626, 0xdfe6f4][i], { v: .5, vx: b.dx * 9, vz: b.dz * 9, vida: .45, s: .17, arr: 1 }); this.brilho(X, 1, Z, 0xffa23a, 20); }
        if (b.tipo === 'ventilador' && m.fase === 'viva' && b.soprando !== false && Math.random() < .8) { const v = 8 + Math.random() * 4; this.p(X + b.dz * (Math.random() - .5) * .5, b.h + (Math.random() - .5) * .5, Z - b.dx * (Math.random() - .5) * .5, cor || 0xdff6ff, { v: .3, vx: b.dx * v, vz: b.dz * v, vida: .45, s: cor ? .08 : .05 }); }
        if (b.tipo === 'serra') { if (b.cortando) this.brilho(X, 1, Z, 0xffd98a, 6); if (cor && Math.random() < .3) this.p(X, b.h, Z, cor, { v: 1, vida: .3, s: .08 }); }
        if (b.tipo === 'ima' && m.fase === 'viva' && Math.random() < .35) { const a = Math.random() * 6.28, r = 2 + Math.random() * 3; this.p(m.x + Math.cos(a) * r, .3 + Math.random(), m.z + Math.sin(a) * r, 0xff9a8a, { v: 0, vx: -Math.cos(a) * r * 2.2, vz: -Math.sin(a) * r * 2.2, vida: .42, s: .06 }); }
        if (b.tipo === 'bobina' && Math.random() < .12) this.raio(b.x, b.h + .4, b.z, b.x + (Math.random() - .5) * .9, b.h + Math.random() * .7, b.z + (Math.random() - .5) * .9, .4);
        else if (cor && b.tipo !== 'bloco' && b.tipo !== 'roda' && Math.random() < .035) this.p(b.x, b.h + .2, b.z, cor, { v: .4, vy: .8, vida: .6, s: .08 });
        if (m.casca > 0 && Math.random() < .04) this.p(b.x, b.h, b.z, 0x8ce440, { v: .6, vy: .5, vida: .6, s: .07 });
      }
    }
  }

  /** Fornalha perdida: apito, vapor para todo lado e o círculo do estouro no chão. */
  emPane(m, dt) { m.tAlarme = (m.tAlarme || 0) - dt; for (let i = 0; i < 3; i++) this.p(m.x + (Math.random() - .5), m.y + .6 + Math.random(), m.z + (Math.random() - .5), [0xffffff, 0xff6a4a, 0xffa23a][i], { v: 2, vy: 2.6, vida: .6, s: .13 }); this.brilho(m.x, 1.5, m.z, 0xff4a2a, 14 + Math.sin(this.t * 26) * 10); if (m.tAlarme <= 0) { m.tAlarme = .34; this.anel(m.x, m.z, 3, 0xff4a2a, .34, .9); if (this.som) this.som({ type: 'alarme' }); } }
  /** Cristal na cor da magia guardada. Cada faísca em volta é um uso que ainda resta. */
  relicario(b, d, m) {
    const C = b.carga, cor = C ? EFEITOS[C.ef].cor : 0x46506e, k = C ? .75 + .45 * C.resta / C.max : .6; d.luz.material.color.set(cor); if (C) d.luz.material.color.multiplyScalar(1.05 + Math.sin(this.t * 5) * .2); d.luz.scale.setScalar(k); d.luz.rotation.y = this.t * (C ? 2.4 : .4); for (const o of d.canos || []) o.material.color.set(cor); if (!d.halo) { d.halo = new T.Sprite(new T.SpriteMaterial({ map: this.halo, blending: T.AdditiveBlending, transparent: true, depthWrite: false })); d.luz.parent.add(d.halo); } d.halo.visible = !!C; d.halo.material.color.set(cor); d.halo.material.opacity = .55 + Math.sin(this.t * 5) * .15; d.halo.scale.setScalar(C ? 1.5 + 1.1 * C.resta / C.max : 1);
    if (!C || m.fase !== 'viva') return; const n = Math.ceil(C.resta - .05); for (let i = 0; i < n; i++) { const a = this.t * 2.6 + i / n * 6.283; this.p(b.x + Math.cos(a) * .55, b.h + .06 + Math.sin(a * 2) * .06, b.z + Math.sin(a) * .55, cor, { v: 0, vida: .09, s: .1 }); } if (Math.random() < .2) this.brilho(b.x, 1.4, b.z, cor, 5);
  }
  /** Selo preso embaixo do carro, ligação do Elo com a Mine, e a máquina que a mira escolheu. */
  marcas(dt) {
    const usa = new Set(), marca = (k, m, r, cor, op) => { usa.add(k); let o = this.gMarca.get(k); if (!o) { o = new T.Mesh(new T.PlaneGeometry(2, 2), new T.MeshBasicMaterial({ map: this.sigilo, transparent: true, depthWrite: false, side: T.DoubleSide, blending: T.AdditiveBlending })); o.rotation.x = -RETO; this.grupo.add(o); this.gMarca.set(k, o); } o.position.set(m.x, .07, m.z); o.scale.setScalar(r); o.rotation.z += dt * 1.4; o.material.color.set(cor); o.material.opacity = op; };
    for (const m of this.m.maqs) { if (m.fase !== 'viva') continue; if (m.selo) marca('s' + m.id, m, m.raio + .5, EFEITOS[m.selo.no.efeito].cor, .8); if (m.elo > this.m.t && this.m.mine) { const q = this.m.mine, k = Math.random(); this.p(q.x + (m.x - q.x) * k, .8 + Math.sin(k * 3.14) * .5, q.z + (m.z - q.z) * k, 0xff98c5, { v: .05, vida: .4, s: .08 }); } }
    if (this.alvoMagia && !this.alvoMagia.fim) marca('alvo', this.alvoMagia, this.alvoMagia.raio + .75, 0xff98c5, .55 + Math.sin(this.t * 7) * .2);
    for (const [k, o] of this.gMarca) if (!usa.has(k)) { this.grupo.remove(o); o.geometry.dispose(); o.material.dispose(); this.gMarca.delete(k); }
  }
  formas(dt) { super.formas(dt); for (const f of this.m.formas) if (f.f === 'sopro' && f.segue && f.segue.maq) { const o = this.objs.get(f); if (o) o.rotation.y = Math.atan2(f.dx, f.dz) + Math.PI; if (f.bafo) this.bafo(f); } }
  /** O bafo precisa parecer enorme: labareda para fogo, jato grosso para o resto. */
  bafo(f) { const ef = f.no.efeito, quente = ef === 'fogo' || ef === 'magma' || ef === 'explosao', cor = EFEITOS[ef].cor; for (let i = 0; i < 9; i++) { const a = (Math.random() - .5) * 1.1, v = 11 + Math.random() * 5; this.p(f.x + f.dx * .5, .5 + Math.random() * .5, f.z + f.dz * .5, quente ? [0xffe07a, 0xffa23a, 0xff5626][i % 3] : cor, { v: .3, vx: (f.dx - f.dz * a) * v, vz: (f.dz + f.dx * a) * v, vy: .8, vida: .62, s: .2, arr: quente ? 1 : 0 }); } this.brilho(f.x + f.dx * 3, 1.4, f.z + f.dz * 3, quente ? 0xffa23a : cor, 26); this.tremor = Math.max(this.tremor, .06); }

  // ---------- inimigos ----------
  inimigos(dt) {
    const M = this.m, vivos = new Set(M.mobs); for (const [b, o] of this.gMob) if (!vivos.has(b) || b.morto) { this.grupo.remove(o.g); o.corpo.material.dispose(); this.gMob.delete(b); }
    for (const b of M.mobs) {
      if (b.morto) continue; const T0 = MOBS[b.mob]; let o = this.gMob.get(b);
      if (!o) { const f = formaMob(b.mob), g = new T.Group(), d = new T.Group(); g.add(d); const c = new T.Mesh(f.chassi || f.tudo, (f.material || matCor).clone()); c.castShadow = true; d.add(c); o = { g, d, corpo: c, passo: Math.random() * 6 };
        if (f.chave) {
          o.chave = new T.Mesh(f.chave, c.material);
          o.chave.position.copy(f.pivo);
          o.chave.castShadow = true;
          c.add(o.chave);
        }
        if (f.escudo) { o.escudo = new T.Mesh(f.escudo, matCor); o.escudo.position.set(-.05, .58, -.46); o.escudo.castShadow = true; d.add(o.escudo); } if (f.asas) { o.asas = new T.Mesh(f.asas, new T.MeshLambertMaterial({ vertexColors: true, transparent: true, opacity: .7 })); o.asas.position.y = .32; d.add(o.asas); } this.grupo.add(g); this.gMob.set(b, o); }
      const { g, d, corpo } = o, jt = b.tremor > 0 ? (Math.random() - .5) * .12 : 0, k = b.nasce > 0 ? 1 - b.nasce / .55 : 1; g.position.set(b.x + jt, b.y, b.z); g.scale.setScalar(Math.max(.05, k)); let a = difAng(b.ang, g.rotation.y); g.rotation.y += a * Math.min(1, dt * 12);
      const deitado = b.caido > 0 || b.y > .1 && !T0.voa || b.voo > 1.2 && b.caido > 0; o.passo += dt * (b.anda ? 7 + b.anda * 2 : 0); const h = b.alt * .5;
      if (deitado) { d.position.y = h * .6; d.rotation.set(b.rot, 0, b.rot * .3); corpo.position.y = -h; if (o.escudo) o.escudo.position.y = .58 - h; } else { d.position.y = Math.abs(Math.sin(o.passo)) * (b.anda ? .07 : 0) * (b.mob === 'golem' ? .7 : 1); corpo.position.y = 0; if (o.escudo) o.escudo.position.y = .58; const pr = b.prep > 0 ? 1 - b.prep / T0.prep : 0; d.rotation.set(pr * .4 - (b.golpe > 0 ? .55 : 0), b.tonto > 0 ? Math.sin(this.t * 14) * .3 : 0, b.anda ? Math.sin(o.passo) * .09 : 0); d.position.z = b.golpe > 0 ? -.18 : pr * .1; }
      if (o.chave && !deitado) {
        // As rodas ficam no chão. A corda desenrola com o deslocamento.
        d.position.y = 0;
        d.rotation.z = 0;
        if (b.anda) o.chave.rotation.y -= dt * b.anda * 2.8;
      }
      if (b.mob === 'bomba') { this.p(b.x, b.y + 1.25, b.z, Math.random() < .5 ? 0xffe07a : 0xff5626, { v: .5, vy: 1.4, vida: .3, s: .08 }); if (b.prep > 0) { this.brilho(b.x, 1, b.z, 0xff4a2a, 14); if (Math.random() < .25) this.anel(b.x, b.z, 2, 0xff4a2a, .2, .7); g.scale.setScalar(1 + (1 - b.prep / T0.prep) * .25); } }
      if (o.escudo) o.escudo.visible = b.escudo > 0; if (o.asas) o.asas.rotation.z = Math.sin(this.t * 60) * .5;
      const e = b.prep > 0 && Math.sin(this.t * 30) > 0 ? 0x7a1408 : b.congelado > 0 ? 0x1b6f8f : b.queima > 0 ? 0x5a1e00 : b.derretido > 0 ? 0x6a1000 : 0; corpo.material.emissive.set(b.tremor > .08 ? 0x8a6a4a : e); corpo.material.color.set(b.congelado > 0 ? 0x9af2ff : b.molhado > 0 ? 0x9ab8ff : b.preso > 0 ? 0xa8e8a0 : 0xffffff);
      if (b.congelado > 0) { if (!o.gelo) { o.gelo = new T.Mesh(VistaArena.gelo ||= new T.IcosahedronGeometry(1, 0), VistaArena.mGelo ||= new T.MeshLambertMaterial({ color: 0xbdf6ff, emissive: 0x2a8fb0, emissiveIntensity: .5, transparent: true, opacity: .5, flatShading: true, depthWrite: false })); g.add(o.gelo); } o.gelo.visible = true; o.gelo.scale.set(b.r * 1.5, b.alt * .66, b.r * 1.5); o.gelo.position.y = b.alt * .5; } else if (o.gelo) o.gelo.visible = false;
      if (b.queima > 0 && Math.random() < .5) this.chama(b.x, b.y + b.alt * .5, b.z, b.mob === 'rato' ? .7 : 1); if (b.molhado > 0 && Math.random() < .1) this.p(b.x + (Math.random() - .5) * .5, b.y + b.alt * .6, b.z, 0x7ac8ff, { v: .1, g: -5, vida: .5, s: .06 }); if (b.preso > 0 && Math.random() < .3) this.p(b.x + (Math.random() - .5) * .8, b.y + .1, b.z + (Math.random() - .5) * .8, 0x7cc657, { v: .1, vy: .9, vida: .5, s: .11 }); if (b.flutua > 0 && Math.random() < .4) this.p(b.x + (Math.random() - .5) * .6, b.y, b.z, 0xdfe6ff, { v: .2, vida: .6, s: .12 }); if (b.voo > 1 && Math.hypot(b.vx, b.vz) > 5) this.p(b.x, b.y + .4, b.z, 0xffffff, { v: .2, vida: .35, s: .07 });
    }
  }
  /** Pedaço de lata com física só de enfeite. */
  caco(geo, x, y, z, vx, vy, vz, s = 1, ang = 0, mat = matCor, vida = 2.4) { if (this.cacos.length > 130) { const v = this.cacos.shift(); this.grupo.remove(v.o); } const o = new T.Mesh(geo, mat); o.castShadow = true; o.position.set(x, y, z); o.rotation.y = ang; o.scale.setScalar(s); this.grupo.add(o); this.cacos.push({ o, vx, vy, vz, s, rx: (Math.random() - .5) * 13, rz: (Math.random() - .5) * 13, vida: vida * (.7 + Math.random() * .5) }); }
  destrocos(dt) {
    for (const c of this.cacos.slice()) { const p = c.o.position; c.vida -= dt; c.vy -= 20 * dt; p.x += c.vx * dt; p.y += c.vy * dt; p.z += c.vz * dt; const chao = this.m.firme(this.m.em(p.x, p.z)); if (p.y < .1 && chao && p.y > -.6) { p.y = .1; if (c.vy < -2.5) { c.vy *= -.38; c.rx *= .6; c.rz *= .6; } else { c.vy = 0; c.rx = c.rz = 0; } c.vx *= .7; c.vz *= .7; } const q = this.m.em(p.x, p.z); if (this.m.solida(q) && p.y < .9) { c.vx *= -.4; c.vz *= -.4; p.x += c.vx * dt * 2; p.z += c.vz * dt * 2; } c.o.rotation.x += c.rx * dt; c.o.rotation.z += c.rz * dt; if (c.vida < .4) c.o.scale.setScalar(Math.max(.01, c.s * c.vida / .4)); if (c.vida <= 0) { this.grupo.remove(c.o); this.cacos.splice(this.cacos.indexOf(c), 1); } }
    for (const a of this.aneis.slice()) { a.t += dt; const k = a.t / a.dura; if (k >= 1) { this.grupo.remove(a.o); a.o.material.dispose(); this.aneis.splice(this.aneis.indexOf(a), 1); continue; } a.o.scale.setScalar(a.r * (.25 + .75 * (1 - Math.pow(1 - k, 3)))); a.o.material.opacity = (1 - k) * a.op; }
    const M4 = this._m4 ||= new T.Matrix4(), A = this._a ||= new T.Vector3(), B = this._b ||= new T.Vector3(), Qn = this._q ||= new T.Quaternion(), S = this._s ||= new T.Vector3(), Z = new T.Vector3(0, 0, 1); let n = 0;
    for (const r of this.raios.slice()) { r.t -= dt; if (r.t <= 0) { this.raios.splice(this.raios.indexOf(r), 1); continue; } for (let i = 1; i < r.pts.length && n < 260; i++) { A.set(...r.pts[i - 1]); B.set(...r.pts[i]); const L = A.distanceTo(B); S.copy(B).sub(A).normalize(); Qn.setFromUnitVectors(Z, S); const e = r.e * (r.t / r.max); S.set(e, e, L); this.imRaio.setMatrixAt(n++, M4.compose(A.lerp(B, .5), Qn, S)); } } const cheio = n; M4.makeScale(0, 0, 0); while (n < Math.max(cheio, this.nRaio || 0)) this.imRaio.setMatrixAt(n++, M4); this.nRaio = cheio; this.imRaio.instanceMatrix.needsUpdate = true;
    n = 0; for (const t of this.m.tiros) { if (n >= 160) break; const v = Math.hypot(t.vx, t.vy, t.vz) || 1; S.set(t.vx / v, t.vy / v, t.vz / v); Qn.setFromUnitVectors(Z, S); const bala = t.tipo === 'bala', ped = t.tipo === 'pedra' || t.tipo === 'devolvida'; S.set(bala ? .2 : ped ? .2 : .055, bala ? .2 : ped ? .2 : .055, bala ? .2 : ped ? .26 : .34); this.imTiro.setMatrixAt(n, M4.compose(A.set(t.x, t.y, t.z), Qn, S)); if (t.runico) { const c = EFEITOS[t.ef || 'arcano'].cor; for (let i = 0; i < 2; i++) this.p(t.x, t.y, t.z, c, { v: .7, vida: .5, s: .13 }); this.brilho(t.x, 1, t.z, c, 12); } this.imTiro.setColorAt(n, hex(t.ef ? EFEITOS[t.ef].cor : ped ? (t.tipo === 'pedra' ? 0xd070ff : 0x78eddb) : bala ? 0x2c3350 : 0xffe07a)); n++; if (bala || ped) this.p(t.x, t.y, t.z, t.ef ? EFEITOS[t.ef].cor : ped ? 0xb060ff : 0xffa23a, { v: .2, vida: .35, s: .1 }); }
    const usados = n; M4.makeScale(0, 0, 0); while (n < (this.nTiro || 0)) this.imTiro.setMatrixAt(n++, M4); this.nTiro = usados; this.imTiro.instanceMatrix.needsUpdate = true; if (this.imTiro.instanceColor) this.imTiro.instanceColor.needsUpdate = true;
  }
  anel(x, z, r, cor, dura = .35, op = .9, y = .08) { const o = new T.Mesh(VistaArena.gAnel ||= new T.RingGeometry(.78, 1, 40), new T.MeshBasicMaterial({ color: cor, transparent: true, opacity: op, blending: T.AdditiveBlending, depthWrite: false, side: T.DoubleSide })); o.rotation.x = -RETO; o.position.set(x, y, z); this.grupo.add(o); this.aneis.push({ o, r, t: 0, dura, op }); }
  raio(x0, y0, z0, x1, y1, z1, e = 1) { const pts = [], n = Math.max(3, Math.ceil(Math.hypot(x1 - x0, z1 - z0) * 3)); for (let i = 0; i <= n; i++) { const k = i / n, j = i && i < n ? .16 * e : 0; pts.push([x0 + (x1 - x0) * k + (Math.random() - .5) * 2 * j, y0 + (y1 - y0) * k + (Math.random() - .5) * 2 * j, z0 + (z1 - z0) * k + (Math.random() - .5) * 2 * j]); } this.raios.push({ pts, t: .16, max: .16, e: .07 * e }); if (e === 1) { this.brilho(x1, 1, z1, 0x9ff6ff, 14); this.estouro(x1, y1, z1, 0xc8fbff, 5, { v: 2, vy: 1, vida: .3, s: .07 }); } }

  eventos(aoNo) {
    for (const e of this.m.fx) {
      const { x, y = .5, z } = e; if (this.som) this.som(e);
      if (e.type === 'ferido') { if (e.dano >= 9 && !e.b.morto || e.morreu && e.dano > 25) this.rotulo(x + (Math.random() - .5) * .4, y + .3, z, String(e.dano), e.modo === 'raio' ? '#9ff6ff' : e.dano > 45 ? '#ffd25a' : '#fff2d8'); }
      if (e.type === 'pancada') { const f = Math.min(1.6, e.v / 8); this.estouro(x, y, z, 0xfff2d8, 5 + f * 6 | 0, { v: 3 * f, vy: 2, g: -7, vida: .35, s: .09 * f }); this.anel(x, z, .5 + f * .7, 0xfff2d8, .22, .7, y); this.tremor = Math.max(this.tremor, .1 * f); this.pausa = Math.max(this.pausa || 0, e.v > 8 ? .045 : 0); }
      if (e.type === 'corte') { for (let i = 0; i < 4; i++) this.p(x, y, z, i % 2 ? 0xffe07a : 0xffa23a, { v: 1.2, vx: e.dx * 6 * (Math.random() < .5 ? 1 : -1), vz: e.dz * 6, vy: 2.5, g: -11, vida: .35, s: .06 }); }
      if (e.type === 'faisca' || e.type === 'lata') this.estouro(x, y, z, 0xffe07a, 5, { v: 2, vy: 1.6, g: -8, vida: .3, s: .055 });
      if (e.type === 'batida') { this.estouro(x, y, z, 0xffe07a, 8, { v: 2.4, vy: 2, g: -9, vida: .4, s: .07 }); this.tremor = Math.max(this.tremor, Math.min(.25, e.v * .025)); }
      if (e.type === 'bum') { const r = e.r, c = e.ef ? EFEITOS[e.ef].cor : 0xffb32f; this.estouro(x, y, z, c, 16 + r * 12 | 0, { v: r * 2.2, vy: r * 1.8, g: -7, vida: .7, s: .09 + r * .04 }); this.estouro(x, y, z, 0xff5626, 6 + r * 6 | 0, { v: r * 1.3, vy: r * 2, g: -4, vida: .7, s: .1 + r * .04 }); this.estouro(x, y, z, 0x3a3f55, 4 + r * 4 | 0, { v: r * .8, vy: 1.8, vida: 1.2, s: .1 + r * .04 }); this.anel(x, z, r, c, .4); this.brilho(x, 1.6, z, 0xffb32f, 18 + r * 12); this.tremor = Math.max(this.tremor, .12 + r * .13); if (r > 2) this.pausa = .06; }
      if (e.type === 'raio') this.raio(e.x0, e.y0, e.z0, e.x1, e.y1, e.z1);
      if (e.type === 'estilhacou') { for (let i = 0; i < 9; i++) this.caco(VistaArena.lasca ||= fundeGeo([[G.oct(.14), 0xbdf6ff, 0, 0, 0, 0, 0, 0, [.7, 1.5, .6]]]), x, y + .2, z, (Math.random() - .5) * 11, 3 + Math.random() * 5, (Math.random() - .5) * 11, .8 + Math.random() * .8, 0, VistaArena.mGelo || matCor, 1); this.estouro(x, y, z, 0xd6fbff, 26, { v: 4, vy: 3, g: -8, vida: .6, s: .1 }); this.anel(x, z, 1.7, 0x9ff6ff, .3); this.rotulo(x, y + 1.1, z, 'Estilhaçou!', '#9ff6ff'); this.pausa = .06; this.tremor = Math.max(this.tremor, .18); }
      if (e.type === 'congelou') this.estouro(x, y + .4, z, 0xbdf6ff, 12, { v: 1.6, vy: 1.4, vida: .5, s: .09 });
      if (e.type === 'labareda') { for (let i = 0; i <= 8; i++) this.chama(e.a.x + (e.b.x - e.a.x) * i / 8, .6, e.a.z + (e.b.z - e.a.z) * i / 8, 1.2); }
      if (e.type === 'morreu') this.morte(e.b, e.modo);
      if (e.type === 'escudoFora') { const f = formaMob('escudeiro').escudo, b = e.b; this.caco(f, b.x, b.y + .7, b.z, (e.dx || 0) * 5 + (Math.random() - .5) * 3, 6, (e.dz || 0) * 5, 1, b.ang, matCor, 3); this.rotulo(b.x, b.y + 1.6, b.z, 'Escudo quebrado', '#ffd25a'); }
      if (e.type === 'peca') this.caco(forma(e.tipo).fixo, x, y, z, e.vx * .6 + (Math.random() - .5) * 5, 4 + Math.random() * 4, e.vz * .6 + (Math.random() - .5) * 5, U, e.ang, matAmassada, 6.5);
      if (e.type === 'chegou') { this.anel(x, z, e.r, 0x7dffb0, .4); this.estouro(x, .1, z, 0xcfd6ea, 22, { v: 4, vy: 1.4, vida: .5, s: .14 }); this.tremor = Math.max(this.tremor, .28); this.pausa = Math.max(this.pausa || 0, .03); }
      if (e.type === 'invocar') this.anel(e.m.x, e.m.z, e.m.raio + .7, 0x7dffb0, .8, .6);
      if (e.type === 'recolher') for (const b of e.m.blocos) this.estouro(b.x, b.h, b.z, 0x7dffb0, 4, { v: 1, vy: 2, vida: .5, s: .09 });
      if (e.type === 'temperou') { const c = EFEITOS[e.efeito].cor; this.anel(x, z, 2.1, c, .5); for (const b of e.m.blocos) this.estouro(b.x, b.h, b.z, c, 4, { v: 1.6, vy: 1.6, vida: .6, s: .1 }); if (!e.m.blocos.some(b => b.tipo === 'relicario')) this.rotulo(x, 2.4, z, 'Máquina de ' + EFEITOS[e.efeito].nome, c); this.brilho(x, 1.5, z, c, 24); }
      if (e.type === 'fio') { const c = EFEITOS[e.efeito].cor, a = e.de, b = e.m; for (let i = 0; i <= 22; i++) { const k = i / 22; this.p(a.x + (b.x - a.x) * k, .8 + Math.sin(k * 3.14) * 1.3 + k * .6, a.z + (b.z - a.z) * k, c, { v: .12, vida: .35 + k * .35, s: .13 }); } }
      if (e.type === 'carregou') { const c = EFEITOS[e.efeito].cor; this.anel(x, z, 1.5, c, .5); this.brilho(x, 1.5, z, c, 26); this.rotulo(x, 3, z, e.F.nome.split(' › ')[0] + ' guardada', c); }
      if (e.type === 'vazio') this.rotulo(x, 2.6, z, 'Relicário vazio', '#c3cce0'); if (e.type === 'repetiu') { const c = EFEITOS[e.efeito].cor; this.estouro(x, .8, z, c, 9, { v: 1.8, vy: 1.6, vida: .4, s: .1 }); this.brilho(x, 1.2, z, c, 14); }
      if (e.type === 'dose') { const c = EFEITOS[e.efeito].cor; this.anel(x, z, 1, c, .35); this.rotulo(x, 2.4, z, PARTES[e.b.tipo].nome + ' no ponto', c); }
      if (e.type === 'detonou') { const c = EFEITOS[e.efeito].cor; this.estouro(x, .6, z, c, 26, { v: 3.4, vy: 2.6, g: -6, vida: .55, s: .12 }); this.anel(x, z, e.r, c, .35); this.anel(x, z, e.r * .6, 0xffffff, .2); this.brilho(x, 1.2, z, c, 26); this.tremor = Math.max(this.tremor, .2); this.pausa = Math.max(this.pausa || 0, .05); }
      if (e.type === 'recolheuSelo') { const c = EFEITOS[e.efeito].cor; this.anel(x, z, 1.6, c, .4); this.rotulo(x, 2.6, z, 'Selo a bordo', c); } if (e.type === 'elo') this.rotulo(x, 3.7, z, 'Mine lança daqui', '#ff98c5');
      if (e.type === 'bigorna') { this.anel(x, z, 1.3, 0xffffff, .22); this.estouro(x, .6, z, e.tipo === 'gelo' ? 0xbdf6ff : e.tipo === 'terra' ? 0xc9a274 : 0x7cc657, 16, { v: 3, vy: 2.4, g: -8, vida: .5, s: .12 }); this.tremor = Math.max(this.tremor, .2); this.pausa = Math.max(this.pausa || 0, .05); }
      if (e.type === 'rompeu') { const c = e.tipo === 'gelo' ? 0xbdf6ff : e.tipo === 'terra' ? 0xa8744c : 0x5f9e45, geo = VistaArena['cac' + e.tipo] ||= fundeGeo([[G.oct(.2), c, 0, 0, 0, 0, 0, 0, [.9, 1.3, .8]]]); for (let i = 0; i < 8; i++) this.caco(geo, x, .3 + Math.random() * .7, z, e.dx * (5 + Math.random() * 6) + (Math.random() - .5) * 5, 2 + Math.random() * 4, e.dz * (5 + Math.random() * 6) + (Math.random() - .5) * 5, .7 + Math.random() * .7, 0, matCor, 1.3); this.estouro(x, .6, z, c, 18, { v: 3, vy: 2.6, g: -8, vida: .6, s: .13 }); this.tremor = Math.max(this.tremor, .28); this.pausa = Math.max(this.pausa || 0, .04); }
      if (e.type === 'bafo') { this.rotulo(x, 3.7, z, 'Bafo de ' + EFEITOS[e.efeito].nome, EFEITOS[e.efeito].cor); this.tremor = Math.max(this.tremor, .2); } if (e.type === 'imantou') { this.raio(e.de.x, e.de.h + .2, e.de.z, x, .7, z, .5); }
      if (e.type === 'cerca' && e.lista.length) { const c = e.lista[Math.random() * e.lista.length | 0], d = e.lista[Math.random() * e.lista.length | 0], r = () => (Math.random() - .5) * .8; this.raio(c.x + r(), .2 + Math.random() * .9, c.z + r(), d.x + r(), .2 + Math.random() * .9, d.z + r(), .6); this.brilho(c.x, 1, c.z, 0x9ff6ff, 8); }
      if (e.type === 'perdeu') { this.rotulo(x, y + 1.1, z, 'Perdeu ' + PARTES[e.tipo].nome + (e.n > 1 ? ` e mais ${e.n - 1}` : ''), '#ff9686'); this.estouro(x, y, z, 0xffa23a, 18, { v: 3, vy: 3, g: -9, vida: .6, s: .1 }); this.estouro(x, y, z, 0x3a3f55, 8, { v: 1, vy: 1.6, vida: 1, s: .16 }); this.anel(x, z, 1.1, 0xff6a4a, .3); this.tremor = Math.max(this.tremor, .2); this.pausa = Math.max(this.pausa || 0, .05); }
      if (e.type === 'amassou') this.estouro(x, y, z, 0xffe07a, e.e === 2 ? 14 : 8, { v: 2.4, vy: 2, g: -9, vida: .4, s: .08 });
      if (e.type === 'pane') { this.rotulo(x, 3.2, z, 'VAI EXPLODIR!', '#ff6a4a'); this.tremor = Math.max(this.tremor, .3); this.pausa = Math.max(this.pausa || 0, .1); }
      if (e.type === 'consertou') this.estouro(x, y + .3, z, 0x7dffb0, 5, { v: 1.2, vy: 1.8, vida: .5, s: .08 });
      if (e.type === 'remontou') { this.rotulo(x, y + 1.1, z, '+ ' + PARTES[e.tipo].nome, '#7dffb0'); this.anel(x, z, 1, 0x7dffb0, .35); this.estouro(x, y, z, 0x7dffb0, 12, { v: 1.4, vy: 1.6, vida: .5, s: .09 }); }
      if (e.type === 'salvou') { this.rotulo(x, 3, z, 'Salva por um triz!', '#7dffb0'); this.anel(x, z, 2.4, 0x7dffb0, .5); }
      if (e.type === 'virote') { if (Math.random() < .5) this.p(x, y, z, 0xffe07a, { v: .6, vida: .15, s: .12 }); } if (e.type === 'tiro') { this.estouro(x, y + .06, z, 0xffd98a, 9, { v: 1.8, vy: .6, vida: .3, s: .13 }); this.estouro(x, y, z, 0xdfe6f4, 8, { v: 1, vy: .8, vida: .7, s: .14 }); this.brilho(x, 1, z, 0xffb32f, 16); this.tremor = Math.max(this.tremor, .1); }
      if (e.type === 'soco' || e.type === 'mola') this.estouro(x, y, z, 0xe6ecff, 9, { v: 2, vy: .8, vida: .3, s: .1 }); if (e.type === 'mola') this.anel(x, z, 1, 0xffd25a, .25, .8, y); if (e.type === 'rojao') this.tremor = Math.max(this.tremor, .1);
      if (e.type === 'pisao') { this.anel(x, z, e.r, 0xff6a4a, .45); this.estouro(x, .1, z, 0x9a9fb8, 26, { v: 4.6, vy: 2, g: -6, vida: .6, s: .15 }); this.tremor = Math.max(this.tremor, .35); } if (e.type === 'portal') { this.anel(x, z, .8, 0xff6a4a, .5); this.estouro(x, .1, z, 0xff8a5a, 10, { v: .8, vy: 2.4, vida: .6, s: .09 }); } if (e.type === 'espetou' || e.type === 'tombo') { this.estouro(x, y, z, 0xffe07a, 12, { v: 2.6, vy: 2.4, g: -9, vida: .5, s: .09 }); this.tremor = Math.max(this.tremor, .14); }
      if (e.type === 'heroiCaiu') this.rotulo(x, 1.7, z, 'Caiu! Chegue perto', '#ff9686'); if (e.type === 'dorHeroi') { this.rotulo(x, 1.7, z, '-' + Math.round(e.dano), '#ff9686'); this.estouro(x, .7, z, 0xff9686, 8, { v: 1.8, vy: 1.6, vida: .4, s: .08 }); } if (e.type === 'esquiva') this.estouro(x, .3, z, 0xffffff, 10, { v: 1.4, vy: .5, vida: .35, s: .09 });
    }
    super.eventos(aoNo);
  }
  /** Cada jeito de morrer tem seu desmonte: fatiado, em cacos de gelo, em chamas ou em pedaços. */
  morte(b, modo) {
    const f = formaMob(b.mob), { x, z } = b, y = b.y, v = [b.vx, b.vz], r = () => Math.random() - .5; if (modo === 'buraco') return; if (b.mob === 'barril') return;
    if (modo === 'corte' && f.cima) { const c = Math.cos(b.ang), s = Math.sin(b.ang); this.caco(f.cima, x, y + .05, z, v[0] * .5 + c * 3 + r() * 2, 5.5, v[1] * .5 - s * 3 + r() * 2, 1, b.ang); this.caco(f.baixo, x, y, z, v[0] * .3 - c * .8, 1.6, v[1] * .3 + s * .8, 1, b.ang); this.anel(x, z, .8, 0xffa23a, .2, 1, y + b.alt * .4); this.estouro(x, y + b.alt * .4, z, 0xffa23a, 16, { v: 3, vy: 1.6, g: -8, vida: .5, s: .08 }); return; }
    const F = modo === 'explosao' ? 1.7 : modo === 'espeto' ? .5 : 1; for (const [g, c] of f.cacos) { const [cx, cz] = rodar(c.x, c.z, b.ang); this.caco(g, x + cx, y + c.y, z + cz, v[0] * .6 + (cx * 7 + r() * 5) * F, (3 + Math.random() * 4) * F, v[1] * .6 + (cz * 7 + r() * 5) * F, 1, b.ang); }
    this.estouro(x, y + .5, z, modo === 'fogo' ? 0xff8a2a : modo === 'raio' ? 0x9ff6ff : 0xffe07a, 14, { v: 2.6, vy: 2.4, g: -7, vida: .5, s: .1 }); if (b.mob === 'golem') { this.anel(x, z, 2.6, 0xffb32f, .6); this.tremor = .6; this.pausa = .12; this.estouro(x, 1, z, 0x9aa0c0, 40, { v: 5, vy: 5, g: -10, vida: 1, s: .18 }); }
  }

  /** Máquina fantasma na mira, antes de invocar. */
  mostrarHolo(h) {
    if (this.holo && (!h || this.holo.id !== h.id)) { this.grupo.remove(this.holo.g); this.holo = null; } if (!h) return;
    if (!this.holo) { const mat = new T.MeshLambertMaterial({ vertexColors: true, flatShading: true, transparent: true, opacity: .6, depthWrite: false }), r = montarMaquina(h.p, { mat }), g = new T.Group(); r.raiz.scale.setScalar(U); r.raiz.position.set(-h.com[0], U * .5, -h.com[1]); g.add(r.raiz); const a = new T.Mesh(new T.RingGeometry(h.raio + .55, h.raio + .7, 40), new T.MeshBasicMaterial({ transparent: true, opacity: .9, side: T.DoubleSide, depthWrite: false })); a.rotation.x = -RETO; a.position.y = .06; g.add(a); const s = new T.Mesh(new T.ConeGeometry(.28, .5, 3), a.material); s.rotation.set(-RETO, 0, 0); s.scale.y = 1; s.position.set(0, .06, -h.raio - 1); g.add(s); this.grupo.add(g); this.holo = { g, mat, a, id: h.id }; }
    const { g, mat, a } = this.holo; g.position.set(h.x, Math.sin(this.t * 4) * .03, h.z); g.rotation.y = h.ang; mat.emissive.set(h.ok ? 0x1c7a50 : 0x8a2418); a.material.color.set(h.ok ? 0x7dffb0 : 0xff9686);
  }
  quadro(dt, r, w, h, aoNo) { this.maquinas(dt); this.marcas(dt); this.inimigos(dt); this.destrocos(dt); super.quadro(dt, r, w, h, aoNo); }
}

// ---------- mesa de montagem ----------
class Mesa {
  constructor() {
    const c = this.cena = new T.Scene(); c.add(new T.HemisphereLight(0xcfe0ff, 0x3c2b52, 2.1)); const s = new T.DirectionalLight(0xfff0d6, 2.5); s.position.set(-5, 10, 4); s.castShadow = true; s.shadow.mapSize.set(1024, 1024); Object.assign(s.shadow.camera, { left: -5, right: 5, top: 5, bottom: -5, near: 1, far: 30 }); s.shadow.bias = -.001; s.shadow.normalBias = .03; c.add(s);
    this.cam = new T.PerspectiveCamera(30, 1, .1, 80); this.az = 2.55; this.el = .5; this.dist = 14.4; this.alvo = new T.Vector3(0, .7, 0); this.foco = this.alvo.clone(); this.t = 0; this.ray = new T.Raycaster();
    const chao = fundeGeo([[G.cil(3.9, 4.1, .3, 36), 0x18283f, 0, -.66, 0], [G.tor(3.92, .05, 5, 48), K.latao2, 0, -.5, 0, RETO], ...Array.from({ length: 12 }, (_, i) => [G.caixa(.12, .04, .5), K.latao2, Math.sin(i * RETO / 3) * 3.55, -.5, Math.cos(i * RETO / 3) * 3.55, 0, i * RETO / 3]), [G.cone(.32, .5, 3), K.latao, 0, -.49, -3.1, -RETO, 0, 0, [1.2, 1, .1]]]), b = new T.Mesh(chao, matCor); b.receiveShadow = true; c.add(b);
    const cv = document.createElement('canvas'); cv.width = cv.height = 320; const g = cv.getContext('2d'); g.strokeStyle = '#3b5578'; g.lineWidth = 2; for (let i = 0; i <= 5; i++) { g.beginPath(); g.moveTo(i * 63 + 2, 2); g.lineTo(i * 63 + 2, 318); g.moveTo(2, i * 63 + 2); g.lineTo(318, i * 63 + 2); g.stroke(); } const gr = new T.Mesh(new T.PlaneGeometry(5, 5), new T.MeshBasicMaterial({ map: new T.CanvasTexture(cv), transparent: true, opacity: .8, depthWrite: false })); gr.rotation.x = -RETO; gr.position.y = -.498; c.add(gr);
  }
  refazer(p, novas = []) { if (this.o) this.cena.remove(this.o.raiz); this.p = p; this.o = montarMaquina(p); this.cena.add(this.o.raiz); this.pulos = novas.map(k => ({ k, t: 0 })); this.ang = this.ang || new Map(); for (const [k, g] of this.o.grupos) g.g.rotation.y = this.ang.get(k) || 0; const ys = Object.keys(p).map(k => ler(k)[1]); this.foco.set(0, Math.max(.35, Math.max(...ys) * .45), 0); this.marcar(this.marca); }
  /** Peça e face sob o cursor. Cabeça e rotor param enquanto se monta, então a conta é na grade. */
  sob(nx, ny) {
    this.ray.setFromCamera({ x: nx, y: ny }, this.cam); const O = this.ray.ray.origin, V = this.ray.ray.direction; let m = null, mt = 1e9;
    for (const k in this.p) { const [x, y, z] = ler(k), c = [x, y, z], o = [O.x, O.y, O.z], v = [V.x, V.y, V.z]; let t0 = -1e9, t1 = 1e9, f = -1; for (let i = 0; i < 3; i++) { const a = (c[i] - .5 - o[i]) / v[i], b = (c[i] + .5 - o[i]) / v[i], p = Math.min(a, b), q = Math.max(a, b); if (p > t0) { t0 = p; f = i === 0 ? (v[0] > 0 ? 3 : 1) : i === 1 ? (v[1] > 0 ? 5 : 4) : v[2] > 0 ? 0 : 2; } t1 = Math.min(t1, q); } if (t0 < t1 && t0 > 0 && t0 < mt) { mt = t0; m = { k, d: f }; } } return m;
  }
  marcar(m) {
    this.marca = m; if (this.gm) { this.cena.remove(this.gm); this.gm = null; } if (!m) return; const g = this.gm = new T.Group(); this.cena.add(g); const aresta = this.ar ||= new T.EdgesGeometry(new T.BoxGeometry(1.05, 1.05, 1.05)), caixa = (k, cor) => { const e = new T.LineSegments(aresta, new T.LineBasicMaterial({ color: cor })); e.position.set(...ler(k)); g.add(e); };
    for (const f of m.fantasmas || []) { const mat = new T.MeshLambertMaterial({ vertexColors: true, flatShading: true, transparent: true, opacity: .68, emissive: m.ruim ? 0x8a2418 : 0x14523c, depthWrite: true }), q = montarPeca(f.tipo, f.dir, { mat }); q.position.set(...ler(f.k)); g.add(q); caixa(f.k, m.ruim ? 0xff9686 : 0x7dffb0); if (PARTES[f.tipo].boca) this.setaEm(g, f.k, f.dir, f.tipo); }
    for (const k of m.sobre || []) if (this.p[k]) { caixa(k, 0xfff2d8); if (PARTES[this.p[k][0]].boca) this.setaEm(g, k, this.p[k][1], this.p[k][0]); }
  }
  setaEm(g, k, d, tipo) { const s = tipo === 'rojao' ? -1 : 1, v = new T.Vector3(...LADOS[d]), q = new T.Mesh(this.cone ||= new T.ConeGeometry(.16, .42, 4), new T.MeshBasicMaterial({ color: tipo === 'rojao' ? 0xff9a5a : 0xf7c576 })); q.quaternion.setFromUnitVectors(new T.Vector3(0, 1, 0), v.clone().multiplyScalar(s)); q.position.set(...ler(k)).addScaledVector(v, .95); g.add(q); }
  quadro(dt, r, w, h, parada) {
    this.t += dt; if (this.o) { for (const m of this.o.pecas.values()) { for (const q of m.userData.gira) q.o.rotation[q.eixo] += q.vel * dt * (m.userData.tipo === 'roda' ? 1.5 : .5); if (m.userData.luz && m.userData.tipo === 'fornalha') m.userData.luz.material.color.setScalar(.95 + Math.sin(this.t * 9) * .15); } for (const [k, g] of this.o.grupos) { const t = this.p[k][0]; let a = this.ang.get(k) || 0; if (parada) a += difAng(0, a) * Math.min(1, dt * 14); else a = t === 'rotor' ? a + dt * 2.4 : Math.sin(this.t * .9) * .55; this.ang.set(k, a); g.g.rotation.y = a; } }
    for (const q of this.pulos || []) { q.t = Math.min(1, q.t + dt * 5); const o = this.o.pecas.get(q.k); if (o) o.scale.setScalar(1 + Math.sin(q.t * Math.PI) * .28 * (1 - q.t) + (q.t < .3 ? (q.t / .3 - 1) * .5 : 0)); }
    this.alvo.lerp(this.foco, Math.min(1, dt * 6)); const c = Math.cos(this.el), W = w / h; this.cam.aspect = W; this.cam.position.set(this.alvo.x + Math.sin(this.az) * c * this.dist, this.alvo.y + Math.sin(this.el) * this.dist, this.alvo.z + Math.cos(this.az) * c * this.dist); this.cam.lookAt(this.alvo); this.cam.updateProjectionMatrix(); this.cam.updateMatrixWorld(); r.render(this.cena, this.cam);
  }
}

/** Retratos de peças, máquinas e inimigos para cartões e paleta. */
const estudio = {
  foto(monta, tam = 160, giro = 2.45) {
    if (!this.r) { this.r = new T.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true }); this.r.setPixelRatio(1); this.cena = new T.Scene(); this.cena.add(new T.HemisphereLight(0xdfe9ff, 0x4a3a66, 2.5)); const s = new T.DirectionalLight(0xfff0d6, 2.8); s.position.set(-3, 9, -7); this.cena.add(s); this.cam = new T.OrthographicCamera(-1, 1, 1, -1, .1, 60); }
    this.r.setSize(tam, tam, false); const g = monta(); this.cena.add(g); g.updateMatrixWorld(true); const box = new T.Box3().setFromObject(g), c = box.getCenter(new T.Vector3()), dir = new T.Vector3(Math.sin(giro) * .85, .5, Math.cos(giro) * .85).normalize(); this.cam.position.copy(c).addScaledVector(dir, 20); this.cam.lookAt(c); this.cam.updateMatrixWorld(); const v = new T.Vector3(), M = new T.Matrix4(); let x0 = 1e9, x1 = -1e9, y0 = 1e9, y1 = -1e9;
    g.traverse(o => { if (!o.isMesh || !o.visible) return; M.multiplyMatrices(this.cam.matrixWorldInverse, o.matrixWorld); const a = o.geometry.attributes.position; for (let i = 0; i < a.count; i += 2) { v.fromBufferAttribute(a, i).applyMatrix4(M); x0 = Math.min(x0, v.x); x1 = Math.max(x1, v.x); y0 = Math.min(y0, v.y); y1 = Math.max(y1, v.y); } }); const r = Math.max(x1 - x0, y1 - y0) / 2 * 1.06, mx = (x0 + x1) / 2, my = (y0 + y1) / 2; Object.assign(this.cam, { left: mx - r, right: mx + r, top: my + r, bottom: my - r }); this.cam.updateProjectionMatrix(); this.r.render(this.cena, this.cam); this.cena.remove(g); return this.r.domElement.toDataURL();
  },
  peca(t) { return this.foto(() => montarPeca(t, 0, { sombra: false }), 128, 2.45); }, maquina(p, tam = 160) { return this.foto(() => montarMaquina(p, { sombra: false }).raiz, tam, 2.5); }, mob(t) { return this.foto(() => { const f = formaMob(t), g = new T.Group(); g.add(new T.Mesh(f.tudo, f.material || matCor)); if (f.escudo) { const e = new T.Mesh(f.escudo, matCor); e.position.set(-.05, .58, -.46); g.add(e); } if (f.asas) { const e = new T.Mesh(f.asas, matCor); e.position.y = .32; g.add(e); } return g; }, 96, 2.6); },
};
