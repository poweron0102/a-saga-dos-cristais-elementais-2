// Desenho do que é só do prólogo: portões, baús, marcas de perigo, a Caldeira e a câmera virada para trás.
Vista.prototype.enquadrar = function (w, h, tx, ty) {
  const c = this.cam; c.position.set(this.alvo.x + Math.sin(this.giro) * 18 + tx, 16 + ty, this.alvo.z + Math.cos(this.giro) * 18); c.lookAt(this.alvo.x + tx, 0, this.alvo.z);
  const H = this.altura / 2, W = H * w / h; Object.assign(c, { left: -W, right: W, top: H, bottom: -H }); c.updateProjectionMatrix(); c.updateMatrixWorld();
};
const MADEIRA = 0x8a5636, BAU = () => ({
  caixa: fundeGeo([[G.caixa(.86, .42, .58), MADEIRA, 0, .22, 0], ...[-.32, 0, .32].map(x => [G.caixa(.1, .46, .62), K.latao2, x, .23, 0]), [G.caixa(.9, .07, .62), K.latao, 0, .42, 0], [G.oct(.1), K.ciano, 0, .34, .33]]),
  tampa: fundeGeo([[G.cil(.31, .31, .84, 12), MADEIRA, 0, 0, 0, 0, 0, RETO, [1, 1, .95]], ...[-.32, 0, .32].map(x => [G.cil(.33, .33, .1, 12), K.latao2, x, 0, 0, 0, 0, RETO])]),
});
const GRADE = () => fundeGeo([...[-.32, 0, .32].map(x => [G.cil(.06, .06, 1.7, 6), K.ferro, x, .85, 0]), ...[-.32, 0, .32].map(x => [G.cone(.1, .24, 5), K.latao, x, 1.8, 0]), [G.caixa(1, .1, .14), K.latao2, 0, .45, 0], [G.caixa(1, .1, .14), K.latao2, 0, 1.3, 0]]);
const PORTA_BOBINA = () => fundeGeo([[G.caixa(.5, 1.5, 1), K.escuro, 0, .75, 0], [G.caixa(.56, .12, 1.02), K.latao2, 0, 1.44, 0], [G.caixa(.56, .12, 1.02), K.latao2, 0, .1, 0], [G.caixa(.06, .5, .16), 0x55708f, .28, .95, .06, .5], [G.caixa(.06, .5, .16), 0x55708f, .28, .6, -.08, .5], [G.cil(.1, .14, .5, 8), K.navy, 0, 1.75, 0], ...[0, 1, 2].map(i => [G.tor(.2 - i * .04, .045, 6, 12), K.cobre, 0, 1.6 + i * .15, 0, RETO]), [G.ico(.13, 1), 0x4a5878, 0, 2.08, 0]]);
const SETA = new T.Shape([[-.9, -.35], [0, .45], [.9, -.35], [.9, .1], [0, .9], [-.9, .1]].map(p => new T.Vector2(...p)));

class VistaPrologo extends VistaArena {
  trocar(m) { this.traseira = false; if (m.tema) { this.cena.background.set(m.tema.ceu); this.cena.fog.color.set(m.tema.ceu); } super.trocar(m); }
  limpar() { super.limpar(); this.portoes = new Map(); this.gItens = new Map(); this.gAvisos = new Map(); this.gChefe = null; this.pontas = []; this.pedras = []; }

  // ---------- cenário ----------
  terreno() {
    super.terreno(); const m = this.m, por = {};
    for (const c of m.casas) if ('GHD'.includes(c.b)) (por[c.b] ||= []).push(c);
    for (const [letra, L] of Object.entries(por)) { const g = new T.Group(); for (const c of L) { const o = new T.Mesh(letra === 'D' ? VistaPrologo.porta ||= PORTA_BOBINA() : VistaPrologo.grade ||= GRADE(), matCor); o.position.set(c.x, 0, c.z); o.castShadow = o.receiveShadow = true; g.add(o); } this.grupo.add(g); this.portoes.set(letra, { g, L, y: 0 }); }
    const p = []; this.tochas = m.marcas.f || []; for (const t of this.tochas) { p.push([G.cil(.3, .2, .3, 8), K.escuro, t.x, 1, t.z], [G.tor(.3, .05, 5, 12), K.latao, t.x, 1.15, t.z, RETO], [G.caixa(.5, .12, .5), K.latao2, t.x, .88, t.z]); const s = new T.Sprite(new T.SpriteMaterial({ map: this.halo, color: 0xff9a4a, blending: T.AdditiveBlending, transparent: true, opacity: .5, depthWrite: false })); s.position.set(t.x, 1.5, t.z); s.scale.setScalar(4.2); this.grupo.add(s); }
    for (const c of m.marcas.V || []) for (const [r, g] of [[1.5, .16], [1, .08]]) { const o = new T.Mesh(new T.RingGeometry(r - g, r, 40), new T.MeshBasicMaterial({ color: 0xf7c576, transparent: true, opacity: .6, depthWrite: false })); o.rotation.x = -RETO; o.position.set(c.x, .03, c.z); this.grupo.add(o); }
    for (const [k, d] of [['<', 1], ['>', -1], ['v', 0]]) for (const c of m.marcas[k] || []) { const o = new T.Mesh(VistaPrologo.seta ||= new T.ShapeGeometry(SETA), new T.MeshBasicMaterial({ color: 0xf7c576, transparent: true, opacity: .55, depthWrite: false })); o.rotation.set(-RETO, 0, d * RETO * .62); o.position.set(c.x, .03, c.z); this.grupo.add(o); }
    if (p.length) { const o = new T.Mesh(fundeGeo(p), matCor); o.castShadow = true; this.grupo.add(o); }
  }
  portas(dt) { for (const [k, d] of this.portoes) if (!d.L.some(c => c.b === k)) { d.y -= dt * 2.6; d.g.position.y = d.y; if (d.y < -2.4) { this.grupo.remove(d.g); this.portoes.delete(k); } } for (const t of this.tochas || []) if (Math.random() < .5) this.chama(t.x, 1.1, t.z, .9); }

  /** Peça vira a própria peça, cristal vira cristal, forma e glifo viram o desenho flutuando. */
  coisa(id) {
    const g = new T.Group(), cor = EFEITOS[id] ? EFEITOS[id].cor : PARTES[id] ? '#f7c576' : '#ff98c5', luz = new T.Sprite(new T.SpriteMaterial({ map: this.halo, color: hex(cor), blending: T.AdditiveBlending, transparent: true, opacity: .8, depthWrite: false })); luz.scale.setScalar(1.7); g.add(luz);
    if (PARTES[id]) { const q = montarPeca(id, 0); q.scale.setScalar(.56); g.add(q); g.userData.roda = q; } else if (EFEITOS[id]) { const q = new T.Mesh(VistaPrologo.cristal ||= fundeGeo([[G.oct(.26), 0xffffff, 0, 0, 0, 0, 0, 0, [.8, 1.35, .8]], [G.oct(.14), 0xffffff, .18, -.12, .08, .3, 0, .4, [.7, 1.4, .7]]]), new T.MeshLambertMaterial({ vertexColors: true, flatShading: true, color: hex(cor), emissive: hex(cor), emissiveIntensity: .45 })); g.add(q); g.userData.roda = q; }
    else { const t = new T.Texture(); t.colorSpace = T.SRGBColorSpace; const i = new Image(); i.onload = () => { t.image = i; t.needsUpdate = true; }; i.src = ICO[id]; const q = new T.Sprite(new T.SpriteMaterial({ map: t, transparent: true, depthWrite: false })); q.scale.setScalar(.85); g.add(q); }
    return g;
  }
  itens(dt) {
    const vivos = new Set(this.m.itens); for (const [o, d] of this.gItens) if (!vivos.has(o)) { if (d.tampa) { d.abre = Math.min(1, (d.abre || 0) + dt * 4); d.tampa.rotation.x = -d.abre * 1.9; continue; } this.grupo.remove(d.g); this.gItens.delete(o); }
    for (const o of this.m.itens) {
      let d = this.gItens.get(o); if (!d) { const g = new T.Group(); d = { g }; if (o.bau) { const f = VistaPrologo.bau ||= BAU(), c = new T.Mesh(f.caixa, matCor), q = new T.Group(), t = new T.Mesh(f.tampa, matCor); q.position.set(0, .44, -.28); t.position.set(0, 0, .28); q.add(t); c.castShadow = t.castShadow = true; g.add(c, q); g.rotation.y = this.giro; d.tampa = q; } else { d.c = this.coisa(o.id); g.add(d.c); } g.position.set(o.x, 0, o.z); this.grupo.add(g); this.gItens.set(o, d); }
      if (d.c) { const k = Math.min(1, o.t * 2.5); d.c.position.y = .75 + Math.sin(this.t * 2.6 + o.x) * .09; d.c.scale.setScalar(k); if (d.c.userData.roda) d.c.userData.roda.rotation.y = this.t * 1.3; } if (Math.random() < .09) this.p(o.x + (Math.random() - .5) * .8, .3 + Math.random() * .7, o.z + (Math.random() - .5) * .8, 0xffe7a8, { v: .05, vy: .7, vida: .9, s: .05 });
    }
  }

  // ---------- perigo no chão ----------
  avisosNoChao() {
    const vivos = new Set(this.m.avisos); for (const [a, o] of this.gAvisos) if (!vivos.has(a)) { this.grupo.remove(o.g); o.g.traverse(q => { if (q.isMesh) { q.geometry.dispose(); q.material.dispose(); } }); this.gAvisos.delete(a); }
    for (const a of this.m.avisos) {
      let o = this.gAvisos.get(a); if (!o) {
        const mat = op => new T.MeshBasicMaterial({ color: 0xff2f3a, transparent: true, opacity: op, depthWrite: false, side: T.DoubleSide }), geo = () => (a.tipo === 'circulo' ? new T.CircleGeometry(a.r, 40) : a.tipo === 'cone' ? new T.CircleGeometry(a.r, 24, RETO - a.meia, a.meia * 2) : new T.PlaneGeometry(a.larg, a.r).translate(0, a.r / 2, 0));
        const g = new T.Group(), leito = new T.Mesh(geo(), mat(.24)), cheio = new T.Mesh(geo(), mat(.42)); leito.rotation.x = cheio.rotation.x = -RETO; cheio.position.y = .012; g.add(leito, cheio); if (a.tipo === 'circulo') { const aro = new T.Mesh(new T.RingGeometry(a.r - .1, a.r, 44), mat(.9)); aro.rotation.x = -RETO; aro.position.y = .02; g.add(aro); } this.grupo.add(g); o = { g, cheio }; this.gAvisos.set(a, o);
      }
      const k = Math.min(1, a.t / a.dura); o.g.position.set(a.x, .06, a.z); o.g.rotation.y = a.ang || 0; if (a.tipo === 'faixa') o.cheio.scale.set(1, Math.max(.01, k), 1); else o.cheio.scale.setScalar(Math.max(.01, k));
    }
  }

  // ---------- a Caldeira ----------
  corpoChefe(C) {
    const p = {}; for (const [k, b] of Object.entries(CORPO_CALDEIRA)) if ((b[0] !== 'placa' || C.placa.vida > 0) && (b[0] !== 'emissor' || C.boca.viva)) p[k] = b; const est = new Map(); for (const k in p) { const e = p[k][0] === 'placa' ? C.placa.est : p[k][0] === 'fornalha' ? C.fornalha.est : 0; if (e) est.set(k, e); }
    const r = montarMaquina(p, { avarias: est }); r.raiz.scale.setScalar(ESCALA_CALDEIRA); r.raiz.position.y = ESCALA_CALDEIRA * .5; return r;
  }
  chefe(dt) {
    const C = this.m.chefe; let d = this.gChefe; if (d && (!C || C.fim)) { this.grupo.remove(d.g); this.gChefe = null; return; } if (!C || C.fim) return;
    if (!d) {
      const g = new T.Group(), maos = C.maos.map(o => { const q = montarPeca('punho', 0), h = new T.Group(); q.scale.setScalar(1.35); h.add(q); const elos = Array.from({ length: 5 }, () => { const e = new T.Mesh(VistaPrologo.elo ||= fundeGeo([[G.caixa(.3, .3, .34), K.navy], [G.cil(.2, .2, .36, 8), K.latao2, 0, 0, 0, 0, 0, RETO]]), matCor); e.castShadow = true; g.add(e); return e; }), gelo = new T.Mesh(VistaArena.gelo ||= new T.IcosahedronGeometry(1, 0), new T.MeshLambertMaterial({ color: 0xbdf6ff, emissive: 0x2a8fb0, emissiveIntensity: .6, transparent: true, opacity: .55, flatShading: true, depthWrite: false })); gelo.scale.set(1.25, 1.5, 1.25); g.add(h, gelo); return { h, elos, gelo }; });
      const olhos = new T.Mesh(fundeGeo([[G.caixa(.34, .12, .06), 0xffffff, -.42, 2.02, -1.08, 0, 0, -.25], [G.caixa(.34, .12, .06), 0xffffff, .42, 2.02, -1.08, 0, 0, .25]]), new T.MeshBasicMaterial({ color: 0xffb03a })), corpo = new T.Group(); corpo.add(olhos); g.add(corpo); this.grupo.add(g); d = this.gChefe = { g, corpo, maos, olhos, versao: -1 };
    }
    if (d.versao !== C.versao) { d.versao = C.versao; if (d.r) d.corpo.remove(d.r.raiz); d.r = this.corpoChefe(C); d.corpo.add(d.r.raiz); }
    const treme = C.modo === 'pane' ? .16 : C.tremor > 0 ? .1 : .015, tomba = C.modo === 'tonta' ? Math.sin(this.t * 9) * .07 : 0; d.corpo.position.set(C.x + (Math.random() - .5) * treme, C.y + Math.abs(Math.sin(this.t * 8)) * Math.min(.09, C.rodando * .012), C.z + (Math.random() - .5) * treme); d.corpo.scale.setScalar(C.tamanho); d.corpo.rotation.set(C.modo === 'tonta' ? .06 : 0, C.ang, tomba);
    for (const [k, q] of d.r.pecas) { const u = q.userData; for (const r of u.gira || []) r.o.rotation[r.eixo] += dt * C.rodando * 1.4; if (u.luz) u.luz.material.color.setScalar(k === '0,0,0' ? (C.exposta ? 1.8 + Math.sin(this.t * 14) * .7 : 1) : C.boca.aberta > 0 ? 2 : .8); }
    d.olhos.material.color.set(C.modo === 'tonta' ? 0x55637f : C.boca.aberta > 0 ? 0xff4a2a : C.pressao ? 0xff7a2a : 0xffc04a);
    C.maos.forEach((o, i) => {
      const u = d.maos[i], on = o.viva; u.h.visible = on; for (const e of u.elos) e.visible = on; u.gelo.visible = on && o.estado === 'presa' && o.por === 'gelo'; if (!on) return; const [sx, sz] = C.ombro(o), sy = 1.55 * C.tamanho, baixo = o.estado === 'cravada' || o.estado === 'bebendo' || o.estado === 'presa' || o.estado === 'erguida';
      u.h.scale.setScalar(C.tamanho); u.h.position.set(o.x, o.y, o.z); u.h.rotation.set(0, C.ang, 0); u.h.children[0].rotation.set(baixo ? -RETO : -.25, 0, 0); u.elos.forEach((e, k) => { const q = (k + .5) / 5; e.position.set(sx + (o.x - sx) * q, sy + (o.y - sy) * q + Math.sin(q * 3.14) * .45, sz + (o.z - sz) * q); e.lookAt(o.x, o.y, o.z); }); u.gelo.position.set(o.x, .35, o.z);
      if (o.estado === 'presa') { if (Math.random() < .3) this.p(o.x + (Math.random() - .5) * 1.6, .5 + Math.random(), o.z + (Math.random() - .5) * 1.6, o.por === 'gelo' ? 0xd6fbff : 0x7cc657, { v: .1, vy: .5, vida: .7, s: .09 }); this.brilho(o.x, 1.4, o.z, o.por === 'gelo' ? 0x7ff2ff : 0x8fe08a, 14); } else if (o.estado === 'bebendo' && Math.random() < .5) this.p(o.x + (Math.random() - .5), -.1, o.z + (Math.random() - .5), 0xbfeeff, { v: .6, vy: 1.8, g: -5, vida: .6, s: .1 });
      if (o.parte.est === 2 && Math.random() < .15) this.p(o.x, o.y + .4, o.z, 0xffa23a, { v: 1, vy: 1.6, g: -7, vida: .5, s: .07 });
    });
    const [fx, fz] = C.frente(), bx = C.x + fx * .75 * C.tamanho, bz = C.z + fz * .75 * C.tamanho;
    if (Math.random() < .35 + C.pressao * .2) this.p(C.x, 2.7 * C.tamanho, C.z, C.bracos.length ? 0xdfe6f4 : 0xff8a5a, { v: .3, vy: 1.8, vida: 1, s: .2 });
    if (C.exposta && Math.random() < .5) { const [x, z] = C.aqui(0, .9); this.p(x, .6 + Math.random() * .6, z, 0xffa23a, { v: .8, vy: 1.4, vida: .5, s: .12 }); }
    if (C.boca.aberta > 0 && !(C.aceso > 0)) { this.brilho(bx, 2, bz, 0xff6a2a, 15); for (let i = 0; i < 2; i++) this.p(bx + (Math.random() - .5) * 1.6, 1.6 + Math.random() * 1.2, bz + (Math.random() - .5) * 1.6, 0xffc06a, { v: 0, vx: 0, vida: .3, s: .1 }); }
    if (C.aceso > 0) this.jorro(bx, bz, fx, fz, 7.2, .42); if (C.modo === 'pane') { for (let i = 0; i < 4; i++) this.p(C.x + (Math.random() - .5) * 2.6, .5 + Math.random() * 2, C.z + (Math.random() - .5) * 2.6, [0xffffff, 0xff6a4a, 0xffa23a, 0xffe07a][i], { v: 3, vy: 3, vida: .6, s: .17 }); this.brilho(C.x, 2, C.z, 0xff4a2a, 22 + Math.sin(this.t * 26) * 14); this.tremor = Math.max(this.tremor, .12); }
  }
  jorro(x, z, fx, fz, alc, meia) { for (let i = 0; i < 9; i++) { const a = (Math.random() - .5) * 2 * Math.tan(meia), v = alc * 1.9 * (.75 + Math.random() * .4); this.p(x, 1.9, z, [0xffe07a, 0xffa23a, 0xff5626][i % 3], { v: .4, vx: (fx - fz * a) * v, vz: (fz + fx * a) * v, vy: -1.7, vida: .55, s: .24, arr: 1 }); } this.brilho(x + fx * 3, 1.5, z + fz * 3, 0xff8a3a, 28); this.tremor = Math.max(this.tremor, .05); }

  // ---------- câmera ----------
  /** Na fuga a câmera corre na frente do carro, olhando para trás. No resto, é a de sempre. */
  enquadrar(w, h, tx, ty, dt) {
    if (!this.traseira) { if (this.cam.isPerspectiveCamera) { this.cam = this.camReta; this.giro = this.giroReto; } return super.enquadrar(w, h, tx, ty); }
    if (!this.cam.isPerspectiveCamera) { this.camReta = this.cam; this.giroReto = this.giro; this.cam = this.camFuga ||= new T.PerspectiveCamera(46, 1, .3, 90); this.giro = Math.PI; this.fx = this.traseira.x; }
    const o = this.traseira, c = this.cam; this.fx += (o.x * .55 + this.m.w * .225 - this.fx) * Math.min(1, dt * 3); c.aspect = w / h; c.position.set(this.fx + tx, 10.2 + ty, o.z - 16.5); c.lookAt(this.fx + tx * .5, .4, o.z + 1.2); c.updateProjectionMatrix(); c.updateMatrixWorld(); this.alvo.set(this.fx, 0, o.z + 1);
  }
  noChao(nx, ny) { const r = new T.Raycaster(); r.setFromCamera({ x: nx, y: ny }, this.cam); const o = r.ray.origin, d = r.ray.direction, k = d.y > -.04 ? 60 : Math.min(60, -o.y / d.y); return [o.x + d.x * k, o.z + d.z * k]; }

  eventos(aoNo) {
    for (const e of this.m.fx) {
      const { x, z, y = .5 } = e;
      if (e.type === 'feriuChefe') { this.rotulo(x + (Math.random() - .5) * .5, y + .5, z, String(e.dano), e.dano > 40 ? '#ffd25a' : '#fff2d8'); this.estouro(x, y, z, 0xffe07a, 7, { v: 2.6, vy: 2, g: -8, vida: .35, s: .08 }); }
      if (e.type === 'perdeuParte') { this.estouro(x, y, z, 0xffa23a, 40, { v: 4.5, vy: 4, g: -9, vida: .8, s: .15 }); this.estouro(x, y, z, 0x3a3f55, 16, { v: 1.6, vy: 2, vida: 1.2, s: .22 }); this.anel(x, z, 2.4, 0xffb32f, .5); this.brilho(x, 1.5, z, 0xffb32f, 40); this.tremor = .5; this.pausa = .14; }
      if (e.type === 'prendeuMao') { this.anel(x, z, 2.2, e.ef === 'gelo' ? 0x9ff6ff : 0x7cc657, .5); this.estouro(x, .6, z, e.ef === 'gelo' ? 0xd6fbff : 0x7cc657, 36, { v: 2.6, vy: 3, g: -5, vida: .8, s: .13 }); this.tremor = .3; this.pausa = .1; }
      if (e.type === 'engasgou') { this.estouro(x, 2, z, 0xffa23a, 34, { v: 3.6, vy: 2.4, g: -5, vida: .7, s: .16 }); this.brilho(x, 2, z, 0xffa23a, 36); this.tremor = .3; this.pausa = .08; }
      if (e.type === 'vaporzao') { this.anel(x, z, 3.6, 0xffffff, .5); this.estouro(x, .6, z, 0xe6ecff, 46, { v: 5, vy: 1.6, vida: .9, s: .24 }); this.tremor = .3; } if (e.type === 'gole') this.estouro(x, 0, z, 0xaee6ff, 14, { v: 1.4, vy: 3, g: -9, vida: .6, s: .12 });
      if (e.type === 'pegou') { this.estouro(x, .7, z, 0xffe7a8, 30, { v: 2, vy: 2.6, g: -3, vida: .8, s: .1 }); this.anel(x, z, 1.2, 0xffe7a8, .5); this.brilho(x, 1.4, z, 0xffe7a8, 22); } if (e.type === 'maquinaAcordou') { this.anel(x, z, 2.6, 0xffb32f, .6); this.brilho(x, 1.4, z, 0xffa23a, 40); this.tremor = .3; }
      if (e.type === 'acordou') this.rotulo(x, 1.5, z, '!', '#ff6a4a'); if (e.type === 'poeira') { this.estouro(x + (Math.random() - .5) * 8, 3.4, z + (Math.random() - .5) * 6, 0xb9a994, 9, { v: .5, vy: -.5, g: -5, vida: 1.1, s: .1 }); this.tremor = Math.max(this.tremor, e.f || .2); }
      if (e.type === 'atirouPedra') this.pedras.push({ ...e, t: 0, o: (() => { const q = new T.Mesh(VistaPrologo.pedra ||= geoRocha(3), matCor); q.castShadow = true; this.grupo.add(q); return q; })() });
    }
    super.eventos(aoNo);
  }
  quadro(dt, r, w, h, aoNo) {
    this.portas(dt); this.itens(dt); this.avisosNoChao(); this.chefe(dt);
    for (const p of this.pedras.slice()) { p.t += dt; const k = p.t / p.dura; if (k >= 1) { this.grupo.remove(p.o); this.pedras.splice(this.pedras.indexOf(p), 1); continue; } const [ax, az] = p.para(); p.o.position.set(p.x + (ax - p.x) * k, 2.2 * (1 - k) + Math.sin(k * 3.14) * 3.4, p.z + (az - p.z) * k); p.o.rotation.x += dt * 9; p.o.scale.setScalar(1.3); }
    for (const m of this.m.maqs) if (m.fase === 'viva' && m.rodas && Math.hypot(m.vx, m.vz) > 2.5 && m.y < .1 && Math.random() < .5) { const [bx, bz] = rodar((Math.random() - .5) * 1.4, m.raio * .8, m.ang); this.p(m.x + bx, .12, m.z + bz, 0xa9a2b8, { v: .3, vy: .7, vida: .55, s: .13 }); }
    super.quadro(dt, r, w, h, aoNo);
  }
}
