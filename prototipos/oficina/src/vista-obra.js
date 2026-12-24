// Desenho das construções: na sala, no holograma e na planta explodida da Oficina.
const seta = (() => { let t; return () => { if (t) return t; const c = document.createElement('canvas'); c.width = c.height = 64; const g = c.getContext('2d'); g.fillStyle = '#fff'; g.globalAlpha = .28; g.fillRect(3, 3, 58, 58); g.globalAlpha = 1; g.beginPath(); g.moveTo(32, 12); g.lineTo(50, 34); g.lineTo(39, 34); g.lineTo(39, 52); g.lineTo(25, 52); g.lineTo(25, 34); g.lineTo(14, 34); g.fill(); return (t = new T.CanvasTexture(c)); }; })();
const ladrilho = (() => { let t; return () => { if (t) return t; const c = document.createElement('canvas'); c.width = c.height = 64; const g = c.getContext('2d'); g.fillStyle = '#fff'; g.globalAlpha = .3; g.fillRect(3, 3, 58, 58); g.globalAlpha = 1; g.strokeStyle = '#fff'; g.lineWidth = 4; g.strokeRect(5, 5, 54, 54); return (t = new T.CanvasTexture(c)); }; })();

class VistaObra extends Vista {
  trocar(mundo) { this.gObras = new Map(); this.gCaixas = new Map(); super.trocar(mundo); this.holo = null; }
  religar(mundo) { for (const g of this.gObras.values()) this.grupo.remove(g); for (const g of this.gCaixas.values()) this.grupo.remove(g); this.gObras = new Map(); this.gCaixas = new Map(); super.religar(mundo); }
  terreno() {
    super.terreno();
    const m = this.m, c = m.tomada;
    if (c) {
      const g = new T.Group(); g.position.set(c.x, 0, c.z);
      const b = new T.Mesh(fundeGeo([[G.caixa(1, .85, 1), 0x7f8fc0, 0, .42, 0], [G.cil(.36, .36, .1, 12), K.latao2, 0, .5, .5, RETO], [G.cil(.27, .27, .12, 12), K.tinta, 0, .5, .505, RETO], [G.caixa(1.06, .12, 1.06), K.escuro, 0, .86, 0], [G.caixa(.16, .5, .16), K.latao2, 0, 1.1, 0]]), matCor); b.castShadow = b.receiveShadow = true; g.add(b);
      const e = this.eixoT = new T.Mesh(fundeGeo([[G.cil(.18, .18, .1, 6), K.latao, 0, 0, 0, RETO], [G.caixa(.32, .07, .12), K.aco], [G.caixa(.07, .32, .12), K.aco]]), matCor); e.position.set(0, .5, .53); g.add(e);
      const p = m.portao.casas, ate = p.length ? Math.max(...p.map(q => q.x)) - c.x : 0;
      const l = this.eixoL = new T.Mesh(fundeGeo([[G.caixa(Math.abs(ate), .13, .13), K.aco, ate / 2, 0, 0], ...[.25, .75].map(k => [G.caixa(.1, .2, .2), K.latao, ate * k, 0, 0]), ...dentada(.26, 9, .1, K.latao, K.cobre2).map(([a, co, x = 0, y = 0, z = 0, rx = 0, ry = 0]) => [a, co, y - .1, x, z, ry, 0, RETO])]), matCor); l.position.set(0, 1.35, 0); g.add(l);
      this.grupo.add(g);
    } else this.eixoT = null;
    const p = m.portao.casas;
    if (p.length) {
      const x0 = Math.min(...p.map(q => q.i)), n = p.length, ps = [];
      for (let i = 0; i < n * 3; i++) ps.push([G.caixa(.13, 1.5, .13), K.escuro, x0 + (i + .5) / 3, .7, 0], [G.cone(.1, .22, 4), K.latao, x0 + (i + .5) / 3, -.08, 0, Math.PI]);
      for (const y of [.25, .8, 1.35]) ps.push([G.caixa(n, .13, .2), y > 1 ? K.latao2 : K.ferro, x0 + n / 2, y, 0]);
      this.grade = new T.Mesh(fundeGeo(ps), matCor); this.grade.position.z = p[0].z; this.grade.castShadow = true; this.grupo.add(this.grade);
      const arco = new T.Mesh(fundeGeo([[G.caixa(n + 1.4, .34, .7), 0x6f7fb4, x0 + n / 2, 1.72, 0], [G.caixa(.5, 1.7, .7), 0x5d6ca0, x0 - .3, .85, 0], [G.caixa(.5, 1.7, .7), 0x5d6ca0, x0 + n + .3, .85, 0], [G.oct(.2), K.ciano, x0 + n / 2, 1.75, .38]]), matCor); arco.position.z = p[0].z; arco.castShadow = true; this.grupo.add(arco);
    } else this.grade = null;
  }
  atores() {
    super.atores();
    for (const [b, g] of this.bonecos) if (b.auto) {
      const u = g.userData; u.dentro.remove(u.corpo);
      const a = new T.Mesh(VistaObra.auto ||= fundeGeo([[G.caixa(.16, .22, .2), K.tinta, -.13, .11, 0], [G.caixa(.16, .22, .2), K.tinta, .13, .11, 0], [G.caixa(.5, .42, .4), 0xb4543f, 0, .42, 0], [G.caixa(.54, .08, .44), K.latao2, 0, .26, 0], [G.cil(.12, .12, .05, 8), K.latao, 0, .44, .21, RETO], [G.cil(.08, .08, .06, 8), K.brasa, 0, .44, .215, RETO], [G.caixa(.4, .3, .36), K.ferro, 0, .8, 0], [G.caixa(.32, .09, .04), 0xffd25a, 0, .81, .19], [G.cil(.05, .07, .16, 6), K.escuro, .1, 1.02, -.05], [G.caixa(.13, .36, .15), 0x8e3f30, -.34, .4, .06, -.4], [G.caixa(.13, .36, .15), 0x8e3f30, .34, .4, .06, -.4], [G.ico(.11), K.ferro, -.34, .22, .16], [G.ico(.11), K.ferro, .34, .22, .16]]), matCor.clone());
      a.castShadow = true; u.dentro.add(a); u.corpo = a;
    }
  }
  casasVivas() {
    if (!Vista.cache || !Vista.cache['over-caixa0']) { Vista.cache ||= {}; for (let k = 0; k < 5; k++) { Vista.cache['over-passarela' + k] = fundeGeo([...[-.36, -.12, .12, .36].map((z, i) => [G.caixa(.72, .07, .21), i % 2 ? K.madeira : 0xbb8457, 0, -.06, z]), [G.caixa(.1, .13, 1), K.latao2, .41, -.06, 0], [G.caixa(.1, .13, 1), K.latao2, -.41, -.06, 0]]); Vista.cache['over-caixa' + k] = fundeGeo(caixote(-.5)); } }
    super.casasVivas();
    for (const [c, d] of this.dyn) if (d.tipo === 'over-passarela') d.o.rotation.y = -(c.over.dir || 0) * RETO; else if (d.tipo === 'over-caixa') d.o.rotation.y = .06;
  }

  // ---------- construções ----------
  criarObra(o) {
    const g = new T.Group(); g.userData.pecas = new Map(); g.userData.versao = o.versao;
    for (const b of o.blocos) {
      const cima = o.blocos.some(q => q.i === b.i && q.j === b.j && q.y === b.y + 1), p = new T.Group();
      const m = montarBloco(b.tipo, b.dir, { chamine: !cima }); p.add(m);
      const lig = (o.lida.lig[b.key] || []).map(l => ({ ...l, dir: l.dir < 4 ? (l.dir + o.k) % 4 : l.dir })), t = montarLigas(lig, b.tipo); p.add(t);
      p.userData = { m, t }; g.add(p); g.userData.pecas.set(b, p);
    }
    this.grupo.add(g); this.gObras.set(o, g); return g;
  }
  obras(dt) {
    const m = this.m;
    for (const [o, g] of this.gObras) if (o.fim || o.versao !== g.userData.versao) { this.grupo.remove(g); this.gObras.delete(o); }
    for (const o of m.obras) {
      const g = this.gObras.get(o) || this.criarObra(o), treme = o.calor > 1 || o.pavio ? .035 : 0, idade = m.t - o.nasce;
      g.position.set(o.desl.x + (Math.random() - .5) * treme, 0, o.desl.z + (Math.random() - .5) * treme);
      const perto = this.quem && Math.hypot(this.quem.x - o.cx, this.quem.z - o.cz) < 3.4 && this.raioX;
      for (const [b, p] of g.userData.pecas) {
        const u = p.userData.m.userData, k = o.versao ? 1 : Math.max(0, Math.min(1, (idade - b.ordem * .07) * 5)), e = 1 - Math.pow(1 - k, 3), jt = b.tremor > 0 ? (Math.random() - .5) * .08 : 0;
        p.visible = k > 0; p.position.set(b.i + .5 + jt, b.y + .5 + (1 - e) * 1.6, b.j + .5);
        const vivo = b.trava > 0 ? 0 : b.tipo === 'motor' || BLOCOS[b.tipo].grupo === 'dentro' ? (b.tem && o.ligada && !o.apagada ? 1 : b.forca) : b.forca || (b.tipo === 'roda' && b.corre && o.ligada ? 1 : 0) || (b.vento > 0 ? 1.3 : 0);
        girarPartes(u.gira, dt, b.tipo === 'rodas' ? (o.rolando ? vivo : 0) : b.tipo === 'passarela' ? (b.ext > 0 && b.ext < 4 ? 1 : 0) : vivo); girarPartes(p.userData.t.userData.gira, dt, vivo);
        if (u.casca) u.casca.visible = !perto || !(o.lida.lig[b.key] || []).length; p.userData.t.visible = perto || b.tipo === 'engrenagem' || b.tipo === 'motor' || b.tipo === 'cambio' || b.tipo === 'frasco';
        if (u.anda) { u.anda.position.z = -b.ext; u.haste.scale.z = Math.max(.01, b.ext); }
        if (u.mira) { const a = b.mira === undefined ? Math.atan2(RETOS[b.dir][0], RETOS[b.dir][1]) : b.mira; u.mira.rotation.y = a + Math.PI + b.dir * RETO; b.coice = Math.max(0, (b.coice || 0) - dt * 4); u.mira.position.set(0, 0, 0); u.mira.translateZ(b.coice * .16); }
        if (u.orbe) { const c = b.inf ? EFEITOS[b.inf].cor : 0x55f8ea; u.orbe.material.emissive.set(c); u.orbe.material.emissiveIntensity = b.inf ? .9 : .2; u.orbe.rotation.y += dt; }
        if (u.luz) u.luz.material.color.setScalar(o.apagada ? .12 : !o.ligada ? .45 : o.calor > 1 ? 1.2 + Math.sin(this.t * 22) * .5 : (o.calor ? 1.25 : .85) + Math.sin(this.t * 9) * .15);
        const x = b.i + .5 + o.desl.x, y = b.y + .5, z = b.j + .5 + o.desl.z, [dx, dz] = RETOS[b.dir], cor = b.ef ? EFEITOS[b.ef].cor : null;
        if (b.trava > 0 && Math.random() < .3) this.p(x + (Math.random() - .5), y + (Math.random() - .3) * .8, z + (Math.random() - .5), 0xbdf6ff, { v: .05, vida: .7, s: .1 });
        if (b.casca > 0 && Math.random() < .04) this.p(x + (Math.random() - .5), b.y + Math.random(), z + .5, 0x8ce440, { v: .05, vy: .4, vida: .7, s: .06 });
        if (b.vida < BLOCOS[b.tipo].vida * .5 && Math.random() < .12) this.p(x, y + .4, z, 0x4a4f63, { v: .2, vy: 1, vida: .9, s: .12 });
        if (b.tipo === 'fornalha' && o.ligada && !o.apagada) { if (Math.random() < (o.calor ? .55 : .2)) this.p(x - .26, b.y + 1.2, z - .26, o.calor > 1 ? 0xff8a5a : 0xdfe6f4, { v: .12, vy: 1.3 + o.calor * .6, vida: 1, s: .13 }); if (Math.random() < .1 + o.calor * .2) this.brilho(x, y, z + .8, 0xff8a2a, 5 + o.calor * 5); if (o.calor > 1 && Math.random() < .5) this.chama(x, y, z, 1.5); }
        if (b.tipo === 'ventilador' && b.faixa.length) for (let i = 0; i < 2; i++) { const n = b.faixa.length, v = 8 + Math.random() * 4; this.p(x + dx * .5 + dz * (Math.random() - .5) * .9, y + (Math.random() - .5) * .8 - .1, z + dz * .5 + dx * (Math.random() - .5) * .9, cor || 0xdff6ff, { v: .08, vx: dx * v, vz: dz * v, vy: b.y ? -b.y * 1.2 : 0, vida: n / 10, s: cor ? .09 : .055 }); if (cor && b.inf === 'fogo') this.brilho(x + dx * 2, 1, z + dz * 2, cor, 6); }
        if (b.tipo === 'bocal' && b.faixa.length) for (let i = 0; i < 2; i++) { const a = (Math.random() - .5) * .9, v = 5 + Math.random() * 2; this.p(x + dx * .5, y, z + dz * .5, cor || 0xe6ecff, { v: .2, vx: (dx - dz * a) * v, vz: (dz + dx * a) * v, vy: .3 - b.y, vida: .55, s: cor ? .13 : .17 }); }
        if (b.tipo === 'broca' && b.furando && Math.random() < .7) this.p(x + dx * .8, y - .1, z + dz * .8, Math.random() < .5 ? 0xffc65f : 0x9a9fb8, { v: 2, vy: 2.4, g: -9, vida: .5, s: .08 });
        if (b.tipo === 'broca' && b.ef && Math.random() < .5) this.p(x + dx * .7, y, z + dz * .7, cor, { v: .4, vida: .4, s: .08 });
        if (b.tipo === 'roda' && b.corre && vivo && Math.random() < .5) this.p(x + dx * .6 + (Math.random() - .5) * .5, .1, z + dz * .6 + (Math.random() - .5) * .5, 0xaee6ff, { v: .5, vy: 2, g: -7, vida: .5, s: .08 });
        if (perto && b.tem === 'v' && BLOCOS[b.tipo].grupo === 'dentro' && Math.random() < .12) this.p(x, y, z, cor || 0xffffff, { v: .5, vida: .4, s: .06 });
      }
    }
    for (const k of m.caixas) { let g = this.gCaixas.get(k); if (!g) { g = new T.Mesh(VistaObra.caixa ||= fundeGeo(caixote(0)), matCor); g.castShadow = g.receiveShadow = true; this.grupo.add(g); this.gCaixas.set(k, g); } g.position.set(k.x, 0, k.z); }
    for (const [k, g] of this.gCaixas) if (!m.caixas.includes(k)) { this.grupo.remove(g); this.gCaixas.delete(k); }
    if (this.grade) { const y = m.portao.prog * 1.45; this.grade.position.y += (y - this.grade.position.y) * Math.min(1, dt * 10); if (m.portao.trava > 0 && Math.random() < .5) this.p(m.portao.casas[0].x + Math.random() * 2, Math.random(), m.portao.casas[0].z + .2, 0xbdf6ff, { v: .05, vida: .8, s: .1 }); }
    if (this.eixoT) { const v = m.portao.trava > 0 ? 0 : m.portao.gira ? 4 * Math.min(2, m.portao.gira) : m.portao.prog > 0 ? -1.5 : 0; this.eixoT.rotation.z += v * dt; this.eixoL.rotation.x += v * dt; }
  }
  eventos(aoNo) {
    for (const e of this.m.fx) {
      const { x, z } = e;
      if (e.type === 'estouro') { this.estouro(x, .6, z, 0xffb32f, 60, { v: 5, vy: 5, g: -7, vida: 1, s: .2 }); this.estouro(x, .6, z, 0xff5626, 40, { v: 3.4, vy: 6, g: -6, vida: 1.1, s: .24 }); this.estouro(x, .6, z, 0x4a4f63, 26, { v: 2, vy: 3, g: -1, vida: 1.5, s: .24 }); this.brilho(x, 2, z, 0xffb32f, 60); this.tremor = .6; }
      if (e.type === 'montar') { for (const b of e.obra.blocos) this.estouro(b.i + .5, b.y + .1, b.j + .5, 0xffe3a8, 4, { v: 1.4, vy: 1, vida: .5, s: .07 }); }
      if (e.type === 'desmontar') for (const b of e.obra.blocos) this.estouro(b.i + .5, b.y + .5, b.j + .5, 0xffc65f, 7, { v: 1.6, vy: 2.6, g: -8, vida: .7, s: .11 });
      if (e.type === 'infundirPeca') { this.estouro(x, e.y + .6, z, EFEITOS[e.efeito].cor, 20, { v: 1.8, vy: 1.8, vida: .6, s: .1 }); this.rotulo(x, e.y + 1.5, z, `${e.nome} de ${EFEITOS[e.efeito].nome}`, EFEITOS[e.efeito].cor); }
      if (e.type === 'arrastar') this.estouro(x, .05, z, 0x9a8a6a, 6, { v: .9, vy: .6, vida: .5, s: .08 });
      if (e.type === 'tiro') { this.estouro(x, e.y + .64, z, 0xe6ecff, 8, { v: 1.2, vy: .8, vida: .4, s: .1 }); }
      if (e.type === 'soco') this.estouro(x, e.y + .5, z, 0xe6ecff, 8, { v: 1.6, vy: .5, vida: .35, s: .1 });
      if (e.type === 'portao') this.tremor = .15;
    }
    super.eventos(aoNo);
  }

  // ---------- holograma ----------
  mostrarHolo(h) {
    const chave = h && `${h.id}|${h.k}`;
    if (this.holo && this.holo.chave !== chave) { this.grupo.remove(this.holo.g); this.holo = null; }
    if (!h) return;
    if (!this.holo) {
      const g = new T.Group(), mat = new T.MeshLambertMaterial({ vertexColors: true, flatShading: true, transparent: true, opacity: .62, depthWrite: false });
      g.userData.mat = mat;
      for (const b of h.ps) { const m = montarBloco(b.tipo, b.dir, { mat }); m.position.set(b.i - h.ci, b.y + .5, b.j - h.cj); g.add(m); }
      g.userData.chao = new T.Group(); this.grupo.add(g); g.add(g.userData.chao); this.holo = { g, chave };
    }
    const { g } = this.holo; g.position.set(h.ci + .5, .02, h.cj + .5); g.userData.mat.emissive.set(h.ok ? 0x1c6b60 : 0x8a2418); g.userData.mat.emissiveIntensity = .8;
    const marca = `${h.ci},${h.cj},${h.ok},${this.m.versao}`; if (this.holo.marca === marca) return; this.holo.marca = marca;
    const ch = g.userData.chao; for (const q of [...ch.children]) { ch.remove(q); q.material.dispose(); }
    const plano = VistaObra.plano ||= new T.PlaneGeometry(.94, .94), poe = (c, y, cor, tex, rot, op) => { const q = new T.Mesh(plano, new T.MeshBasicMaterial({ map: tex, color: cor, transparent: true, opacity: op, depthWrite: false })); q.rotation.set(-RETO, 0, rot); q.position.set(c.i - h.ci, y, c.j - h.cj); q.renderOrder = 5; ch.add(q); };
    for (const b of h.ps) if (!b.y) poe(b, .03, b.ok ? 0x78eddb : 0xff9686, ladrilho(), 0, .9);
    for (const a of h.alcances) for (const c of a.casas) poe(c, .05, a.bom === false ? 0xff9686 : a.bom ? 0x78eddb : 0xf7c576, seta(), Math.atan2(-a.dx, -a.dz), .75);
  }
  quadro(dt, r, w, h, aoNo) { this.obras(dt); super.quadro(dt, r, w, h, aoNo); }
}
const caixote = y => [[G.caixa(.8, .8, .8), 0x9a8a72, 0, .4 + y * .82, 0], ...[-1, 1].flatMap(a => [-1, 1].flatMap(b => [[G.caixa(.9, .14, .14), K.madeira2, 0, .4 + y * .82 + a * .37, b * .37], [G.caixa(.14, .9, .14), K.madeira2, a * .37, .4 + y * .82, b * .37], [G.caixa(.14, .14, .9), K.madeira2, a * .37, .4 + y * .82 + b * .37, 0]])), [G.caixa(.3, .3, .84), K.latao2, 0, .4 + y * .82, 0, 0, 0, RETO / 2], [G.caixa(.84, .3, .3), K.latao2, 0, .4 + y * .82, 0, RETO / 2]];

// ---------- planta explodida ----------
class Planta {
  constructor() {
    const c = this.cena = new T.Scene(); this.t = 0; this.grupo = null;
    c.add(new T.HemisphereLight(0xcfe0ff, 0x3c2b52, 2.1)); const s = new T.DirectionalLight(0xfff0d6, 2.4); s.position.set(-4, 9, 6); c.add(s);
    this.cam = new T.OrthographicCamera(-1, 1, 1, -1, .1, 80); this.giro = .62 + RETO;
    this.bolhas = new T.InstancedMesh(new T.IcosahedronGeometry(1, 0), new T.MeshBasicMaterial(), 160); this.bolhas.frustumCulled = false; c.add(this.bolhas);
    const cv = document.createElement('canvas'); cv.width = cv.height = 192; const g = cv.getContext('2d');
    g.fillStyle = '#0e1b2e'; g.fillRect(0, 0, 192, 192); g.strokeStyle = '#31496a'; g.lineWidth = 3; for (let i = 0; i <= 3; i++) { g.beginPath(); g.moveTo(i * 64, 0); g.lineTo(i * 64, 192); g.moveTo(0, i * 64); g.lineTo(192, i * 64); g.stroke(); }
    g.strokeStyle = '#1c2f4a'; g.lineWidth = 1; for (let i = 0; i < 12; i++) { g.beginPath(); g.moveTo(i * 16, 0); g.lineTo(i * 16, 192); g.moveTo(0, i * 16); g.lineTo(192, i * 16); g.stroke(); } this.papel = new T.CanvasTexture(cv); this.papel.colorSpace = T.SRGBColorSpace;
  }
  /** Os andares sobem em escada, para a esquerda da tela, e nenhum tapa o outro. */
  andar(y) { const s = -2.02 * y; return new T.Vector3(Math.cos(this.giro) * s, 2.42 * y, -Math.sin(this.giro) * s); }
  lugar(k) { const [x, y, z] = ler(k); return this.andar(y).add(new T.Vector3(x - 1, .5, z - 1)); }
  refazer(o, andares) {
    if (this.grupo) { this.cena.remove(this.grupo); this.grupo.traverse(q => { if (q.userData.solta) q.geometry.dispose(); }); } const g = this.grupo = new T.Group(); this.cena.add(g);
    this.o = o; this.andares = andares; this.pecas = {};
    for (let y = 0; y < andares; y++) {
      const p = new T.Mesh(this.folha ||= new T.PlaneGeometry(3, 3), this.papelMat ||= new T.MeshBasicMaterial({ map: this.papel, depthWrite: false })); p.renderOrder = -2; p.rotation.x = -RETO; p.position.copy(this.andar(y)); p.position.y -= .01; g.add(p);
      const b = new T.Mesh(this['borda' + !y] ||= fundeGeo([[G.caixa(3.12, .08, .06), 0x48607e, 0, -.05, 1.53], [G.caixa(3.12, .08, .06), 0x48607e, 0, -.05, -1.53], [G.caixa(.06, .08, 3.12), 0x48607e, 1.53, -.05, 0], [G.caixa(.06, .08, 3.12), 0x48607e, -1.53, -.05, 0], ...(y ? [] : [[G.cone(.26, .36, 4), K.latao, 0, -.03, -1.98, -RETO, 0, 0, [1, 1, .25]], [G.caixa(.16, .05, .26), K.latao, 0, -.03, -1.7]])]), this.bordaMat ||= new T.MeshLambertMaterial({ vertexColors: true, flatShading: true, depthWrite: false })); b.renderOrder = -1; b.position.copy(this.andar(y)); g.add(b);
    }
    for (const k in o.blocos) {
      const [t, d] = o.blocos[k], p = new T.Group(), q = o.fl.r[k], morta = !q.tem && t !== 'ferro' && t !== 'roda';
      const m = montarBloco(t, d, { chamine: !o.blocos[viz(k, 4)], sombra: false }); if (m.userData.casca) m.userData.casca.visible = false;
      const l = montarLigas(o.lig[k], t); p.add(m, l); p.position.copy(this.lugar(k)); p.userData = { m, l, forca: q.tem ? Math.max(.5, q.forca) : 0, morta }; g.add(p); this.pecas[k] = p;
    }
    this.trechos = [];
    for (const f in o.fios) {
      let [a, b] = f.split('|'); if (o.fl.r[a] && o.fl.r[a].de === b) [a, b] = [b, a];
      const A = this.lugar(a), B = this.lugar(b), alto = Math.abs(A.y - B.y) > 1.2, vivo = !!(o.fl.r[a] && o.fl.r[a].tem && o.fl.r[b].tem) || (o.blocos[b] && o.blocos[b][0] === 'motor' && o.fl.r[b].tem) || (o.blocos[a] && o.blocos[a][0] === 'motor' && o.fl.r[a].tem);
      if (alto) {
        const v = o.fios[f] === 'v', C = A.clone(), D = B.clone(), sobe = B.y > A.y ? .5 : -.5; C.y += sobe; D.y -= sobe; const L = C.distanceTo(D);
        const e = new T.Mesh(fundeGeo(v ? [[G.cil(.1, .1, L, 8), K.cobre], [G.ico(.13, 1), K.latao, 0, L / 2, 0], [G.ico(.13, 1), K.latao, 0, -L / 2, 0]] : [[G.caixa(.12, L, .12), K.aco], [G.caixa(.18, .08, .18), K.latao, 0, L / 6, 0], [G.caixa(.18, .08, .18), K.latao, 0, -L / 6, 0], [G.ico(.12, 1), K.latao, 0, L / 2, 0], [G.ico(.12, 1), K.latao, 0, -L / 2, 0]]), matCor);
        const h = new T.Group(); e.userData.solta = true; h.position.copy(C).lerp(D, .5); h.quaternion.setFromUnitVectors(new T.Vector3(0, 1, 0), D.sub(C).normalize()); h.add(e); g.add(h); if (!v) this.pecas[a].userData.l.userData.gira.push({ o: e, eixo: 'y', vel: 4 });
      }
      if (vivo) this.trechos.push({ A, B, tipo: o.fios[f] });
    }
    this.mudaMarca();
  }
  /** Casa mais perto do cursor na tela, ou null. `px, py` em pixels do quadro. */
  casa(px, py, w, h) {
    let m = null, md = Infinity; const raio = this.passo * .62;
    for (let y = 0; y < this.andares; y++) for (let z = 0; z < 3; z++) for (let x = 0; x < 3; x++) { const k = `${x},${y},${z}`, [a, b] = this.naTela(k, w, h, this.o.blocos[k] ? .42 : .08), d = Math.hypot(a - px, b - py); if (d < md) { md = d; m = k; } }
    return md < raio ? m : null;
  }
  naTela(k, w, h, alto = .4) { const v = this.lugar(k); v.y += alto - .5; v.project(this.cam); return [(v.x * .5 + .5) * w, (-v.y * .5 + .5) * h]; }
  marcar(m) { this.marca = m; this.mudaMarca(); }
  mudaMarca() {
    const m = this.marca || {}; if (this.gm) this.cena.remove(this.gm); const g = this.gm = new T.Group(); this.cena.add(g); if (!this.o) return;
    const plano = this.plano ||= new T.PlaneGeometry(.96, .96), chao = (k, cor, op, tex = ladrilho(), rot = 0) => { const q = new T.Mesh(plano, new T.MeshBasicMaterial({ map: tex, color: cor, transparent: true, opacity: op, depthWrite: false })); q.rotation.set(-RETO, 0, rot); q.position.copy(this.lugar(k)); q.position.y -= .475; g.add(q); };
    if (m.casa) { chao(m.casa, m.ruim ? 0xff9686 : 0xfff2d8, .95); const [x, y, z] = ler(m.casa); for (const q of [y - 1, y + 1]) if (q >= 0 && q < this.andares) chao(`${x},${q},${z}`, 0xf7c576, .3); }
    for (const k of m.culpas || []) if (k) { const e = new T.LineSegments(this.aresta ||= new T.EdgesGeometry(new T.BoxGeometry(1.04, 1.04, 1.04)), new T.LineBasicMaterial({ color: 0xff9686 })); e.position.copy(this.lugar(k)); g.add(e); }
    const b = m.casa && (m.fantasma ? [m.fantasma, m.dir] : this.o.blocos[m.casa]);
    if (b && BLOCOS[b[0]].boca) { const f = viz(m.casa, b[1]), v = this.lugar(m.casa).add(VETOR[b[1]]); const q = new T.Mesh(plano, new T.MeshBasicMaterial({ map: seta(), color: 0xf7c576, transparent: true, opacity: .9, depthWrite: false })); q.rotation.set(-RETO, 0, -b[1] * RETO); q.position.set(v.x, v.y - .46, v.z); g.add(q); }
    if (m.fantasma) { const mat = new T.MeshLambertMaterial({ vertexColors: true, flatShading: true, transparent: true, opacity: .6, emissive: m.ruim ? 0x8a2418 : 0x123c3a }); const q = montarBloco(m.fantasma, m.dir, { mat }); if (q.userData.casca) q.userData.casca.visible = false; q.position.copy(this.lugar(m.casa)); g.add(q); if (m.fantasma === 'engrenagem') { const l = montarLigas([], 'engrenagem', { mat }); l.position.copy(q.position); g.add(l); } }
    if (m.sobre && this.pecas[m.sobre]) { const e = new T.LineSegments(this.aresta ||= new T.EdgesGeometry(new T.BoxGeometry(1.04, 1.04, 1.04)), new T.LineBasicMaterial({ color: 0xfff2d8 })); e.position.copy(this.lugar(m.sobre)); g.add(e); }
  }
  quadro(dt, r, w, h) {
    this.t += dt; const tres = this.andares > 1, v = { alto: tres ? 7.8 : 5, y: tres ? 2.6 : .15 }, lado = tres ? -2.02 : 0, cx = Math.cos(this.giro) * lado, cz = -Math.sin(this.giro) * lado;
    for (const k in this.pecas) { const u = this.pecas[k].userData; girarPartes(u.m.userData.gira, dt, u.forca * .7); girarPartes(u.l.userData.gira, dt, u.forca * .7); if (u.m.userData.luz) u.m.userData.luz.material.color.setScalar(.9 + Math.sin(this.t * 9) * .15); if (u.m.userData.orbe) u.m.userData.orbe.rotation.y += dt; }
    const M = this.M4 ||= new T.Matrix4(), P = this.P3 ||= new T.Vector3(); let n = 0;
    for (const s of this.trechos || []) if (s.tipo === 'v') { const L = s.A.distanceTo(s.B), q = Math.max(2, Math.round(L * 2.4)); for (let i = 0; i < q && n < 160; i++) { const k = ((this.t * 1.1 / L) + i / q) % 1; P.lerpVectors(s.A, s.B, k); const e = .075; M.makeScale(e, e, e).setPosition(P.x, P.y + .15, P.z + .02); this.bolhas.setMatrixAt(n++, M); } }
    M.makeScale(0, 0, 0); while (n < 160) this.bolhas.setMatrixAt(n++, M); this.bolhas.instanceMatrix.needsUpdate = true;
    const H = v.alto / 2, W = H * w / h, inc = .72, d = 20; Object.assign(this.cam, { left: -W, right: W, top: H, bottom: -H });
    this.cam.position.set(cx + Math.sin(this.giro) * Math.cos(inc) * d, Math.sin(inc) * d + v.y, cz + Math.cos(this.giro) * Math.cos(inc) * d); this.cam.lookAt(cx, v.y, cz); this.cam.updateProjectionMatrix(); this.cam.updateMatrixWorld();
    this.passo = h / v.alto * .84; if (r) r.render(this.cena, this.cam);
  }
}

/** Fotografa um projeto ou uma peça. Usado na paleta, nos cartões e nos modelos. */
const estudio = {
  foto(blocos, fios = {}, tam = 160) {
    if (!this.r) { this.r = new T.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true }); this.r.setPixelRatio(1); this.cena = new T.Scene(); this.cena.add(new T.HemisphereLight(0xdfe9ff, 0x4a3a66, 2.5)); const s = new T.DirectionalLight(0xfff0d6, 2.8); s.position.set(-4, 9, 7); this.cena.add(s); this.cam = new T.OrthographicCamera(-1, 1, 1, -1, .1, 60); }
    this.r.setSize(tam, tam, false); const g = new T.Group(), p = { blocos, fios };
    const ks = Object.keys(blocos), box = new T.Box3();
    for (const k of ks) { const [x, y, z] = ler(k), [t, d] = blocos[k], m = montarBloco(t, d, { chamine: !blocos[viz(k, 4)] }), l = montarLigas(ligacoes(p, k), t); if (m.userData.casca && ks.length > 1 && ligacoes(p, k).length) m.userData.casca.visible = false; m.position.set(x, y, z); l.position.copy(m.position); g.add(m, l); }
    this.cena.add(g); const giro = ks.length === 1 ? 2.35 : 2.5, inc = .55, dir = new T.Vector3(Math.sin(giro) * Math.cos(inc), Math.sin(inc), Math.cos(giro) * Math.cos(inc));
    g.updateMatrixWorld(true); box.setFromObject(g); const c = box.getCenter(new T.Vector3()); this.cam.position.copy(c).addScaledVector(dir, 20); this.cam.lookAt(c); this.cam.updateMatrixWorld();
    let r = 0; const v = new T.Vector3(); for (let i = 0; i < 8; i++) { v.set(i & 1 ? box.max.x : box.min.x, i & 2 ? box.max.y : box.min.y, i & 4 ? box.max.z : box.min.z).applyMatrix4(this.cam.matrixWorldInverse); r = Math.max(r, Math.abs(v.x), Math.abs(v.y)); }
    r *= ks.length === 1 ? .9 : .97; Object.assign(this.cam, { left: -r, right: r, top: r, bottom: -r }); this.cam.updateProjectionMatrix();
    this.r.render(this.cena, this.cam); this.cena.remove(g); return this.r.domElement.toDataURL();
  },
};
