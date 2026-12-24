// Desenho 3D do mundo, em low-poly, com as texturas do próprio jogo.
const T = THREE;
const hex = c => new T.Color(c);
const TEX = {};
function carregarTexturas(uris) {
  return Promise.all(Object.entries(uris).map(([n, u]) => new Promise(ok => {
    const i = new Image();
    i.onload = () => { const t = new T.Texture(i); t.wrapS = t.wrapT = T.RepeatWrapping; t.colorSpace = T.SRGBColorSpace; t.anisotropy = 4; t.needsUpdate = true; TEX[n] = t; ok(); };
    i.src = u;
  })));
}

/** Junta geometrias coloridas numa só malha. */
function fundeGeo(partes) {
  const pos = [], nor = [], cor = [];
  for (const [g0, cor0, x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0, s = 1] of partes) {
    const g = g0.index ? g0.toNonIndexed() : g0.clone();
    const e = Array.isArray(s) ? s : [s, s, s];
    g.applyMatrix4(new T.Matrix4().compose(new T.Vector3(x, y, z), new T.Quaternion().setFromEuler(new T.Euler(rx, ry, rz)), new T.Vector3(...e)));
    g.computeVertexNormals();
    const c = hex(cor0), p = g.attributes.position, n = g.attributes.normal;
    for (let i = 0; i < p.count; i++) { pos.push(p.getX(i), p.getY(i), p.getZ(i)); nor.push(n.getX(i), n.getY(i), n.getZ(i)); cor.push(c.r, c.g, c.b); }
  }
  const g = new T.BufferGeometry();
  g.setAttribute('position', new T.Float32BufferAttribute(pos, 3));
  g.setAttribute('normal', new T.Float32BufferAttribute(nor, 3));
  g.setAttribute('color', new T.Float32BufferAttribute(cor, 3));
  return g;
}
const G = {
  ico: (r, d = 1) => new T.IcosahedronGeometry(r, d), oct: r => new T.OctahedronGeometry(r), cil: (a, b, h, n = 8) => new T.CylinderGeometry(a, b, h, n),
  cone: (r, h, n = 5) => new T.ConeGeometry(r, h, n), caixa: (x, y, z) => new T.BoxGeometry(x, y, z), tor: (r, t, n = 6, m = 16) => new T.TorusGeometry(r, t, n, m),
};
const matCor = new T.MeshLambertMaterial({ vertexColors: true, flatShading: true });

function modeloMine() {
  const pele = 0xffd2a0, rosa = 0xf06fae, rosa2 = 0xff9ccb, roxo = 0x6b44b8, escuro = 0x46307c;
  const corpo = fundeGeo([
    [G.caixa(.11, .16, .15), 0x3b2550, -.09, .08, .02], [G.caixa(.11, .16, .15), 0x3b2550, .09, .08, .02],
    [G.cil(.17, .34, .46, 9), roxo, 0, .37, 0], [G.cil(.345, .355, .06, 9), 0xffd987, 0, .17, 0], [G.cil(.19, .19, .08, 9), 0xffd987, 0, .57, 0],
    [G.caixa(.3, .34, .06), escuro, 0, .42, -.2, .22], [G.oct(.075), 0x74f9e9, 0, .6, .18],
    [G.cil(.055, .075, .28, 6), roxo, -.23, .5, .06, -.5, 0, -.5], [G.ico(.07), pele, -.31, .4, .14],
    [G.cil(.055, .075, .28, 6), roxo, .23, .5, .06, -.5, 0, .5], [G.ico(.07), pele, .31, .4, .14],
    [G.ico(.29, 2), pele, 0, .9, .05], [G.ico(.33, 2), rosa, 0, .95, -.05], [G.ico(.14, 1), rosa2, -.27, 1.18, -.04], [G.ico(.14, 1), rosa2, .27, 1.18, -.04],
    [G.ico(.24, 1), rosa, 0, .68, -.22, 0, 0, 0, [1.15, 1.55, .7]], [G.ico(.12, 1), rosa, -.29, .78, .02, 0, 0, 0, [.7, 1.7, .9]], [G.ico(.12, 1), rosa, .29, .78, .02, 0, 0, 0, [.7, 1.7, .9]],
    [G.ico(.16, 1), rosa2, -.12, 1.07, .2, .3, 0, .4, [1.2, .55, .6]], [G.ico(.16, 1), rosa2, .13, 1.08, .19, .3, 0, -.4, [1.2, .55, .6]],
    [G.ico(.042, 1), 0x352e40, -.1, .89, .325, 0, 0, 0, [.8, 1.5, .5]], [G.ico(.042, 1), 0x352e40, .1, .89, .325, 0, 0, 0, [.8, 1.5, .5]],
  ]);
  const cajado = fundeGeo([[G.cil(.025, .03, 1.05, 5), 0x8a5a3c, 0, .1, 0], [G.tor(.09, .022, 5, 8), 0xffd987, 0, .66, 0], [G.oct(.085), 0x74f9e9, 0, .66, 0]]);
  return { corpo, mao: cajado, px: .33, py: .42, pz: .16, anel: 0xff98c5 };
}
function modeloRudeus() {
  const pele = 0xffce96, verde = 0x1a7f8d, loiro = 0xf9b13c, claro = 0xffe07a;
  const fios = [];
  for (let i = 0; i < 9; i++) { const a = i / 9 * Math.PI * 2; fios.push([G.cone(.12, .32, 4), i % 2 ? loiro : claro, Math.cos(a) * .22, 1.12 + (i % 3) * .03, Math.sin(a) * .2 - .04, Math.sin(a) * .85, 0, -Math.cos(a) * .85]); }
  const corpo = fundeGeo([
    [G.caixa(.14, .2, .18), 0x5a3527, -.1, .1, .02], [G.caixa(.14, .2, .18), 0x5a3527, .1, .1, .02],
    [G.cil(.21, .3, .42, 8), verde, 0, .4, 0], [G.cil(.31, .31, .05, 8), 0xffcf73, 0, .21, 0], [G.cil(.25, .25, .07, 8), 0x7a4630, 0, .38, 0],
    [G.tor(.18, .075, 6, 10), 0xef573d, 0, .64, .02, Math.PI / 2], [G.caixa(.12, .34, .05), 0xef573d, .1, .48, -.24, .35],
    [G.cil(.07, .085, .3, 6), verde, -.28, .48, .04, -.4, 0, -.45], [G.ico(.085), 0x7a4630, -.36, .36, .12],
    [G.cil(.07, .085, .3, 6), verde, .28, .48, .04, -.4, 0, .45], [G.ico(.085), 0x7a4630, .36, .36, .12],
    [G.ico(.29, 2), pele, 0, .91, .05], [G.ico(.31, 1), loiro, 0, .98, -.07], [G.cone(.15, .36, 4), claro, 0, 1.3, -.02, -.1], ...fios,
    [G.tor(.29, .035, 5, 14), 0x7a4630, 0, 1.03, .0, Math.PI / 2 - .2], [G.cil(.09, .09, .06, 8), 0xffcf73, -.11, 1.07, .28, Math.PI / 2 - .2], [G.cil(.09, .09, .06, 8), 0xffcf73, .11, 1.07, .28, Math.PI / 2 - .2],
    [G.cil(.06, .06, .08, 8), 0x64ecf1, -.11, 1.07, .285, Math.PI / 2 - .2], [G.cil(.06, .06, .08, 8), 0x64ecf1, .11, 1.07, .285, Math.PI / 2 - .2],
    [G.ico(.042, 1), 0x352e40, -.1, .89, .325, 0, 0, 0, [.8, 1.5, .5]], [G.ico(.042, 1), 0x352e40, .1, .89, .325, 0, 0, 0, [.8, 1.5, .5]],
  ]);
  const martelo = fundeGeo([[G.cil(.03, .035, .75, 5), 0x9a5d3f, 0, .12, 0], [G.caixa(.2, .22, .36), 0x60718a, 0, .5, 0], [G.caixa(.22, .24, .06), 0xffc168, 0, .5, .15], [G.caixa(.22, .24, .06), 0xffc168, 0, .5, -.15]]);
  return { corpo, mao: martelo, px: .38, py: .4, pz: .12, anel: 0xffcf73 };
}
function modeloAlvo() {
  return fundeGeo([
    [G.cil(.3, .34, .08, 8), 0x6d4a36, 0, .04, 0], [G.cil(.05, .06, .6, 5), 0x8a5a3c, 0, .3, 0], [G.cil(.04, .04, .8, 5), 0x8a5a3c, 0, .72, 0, 0, 0, Math.PI / 2],
    [G.cil(.23, .19, .5, 8), 0xd8a468, 0, .66, 0], [G.cil(.24, .24, .06, 8), 0x9a4438, 0, .82, 0], [G.cil(.215, .215, .06, 8), 0x9a4438, 0, .5, 0],
    [G.ico(.19, 1), 0xe6bb80, 0, 1.06, 0], [G.cone(.24, .16, 7), 0x7a4630, 0, 1.24, 0], [G.ico(.035), 0x352e40, -.07, 1.07, .17], [G.ico(.035), 0x352e40, .07, 1.07, .17],
  ]);
}
const acaso = s => { let a = Math.sin(s * 127.1) * 43758.5453; return () => { a = Math.sin(a * 12.9898 + 78.233) * 43758.5453; return a - Math.floor(a); }; };

function geoRaiz(seed, deitada) {
  const r = acaso(seed + 1), p = [];
  for (let i = 0; i < (deitada ? 5 : 6); i++) {
    const pts = [];
    if (deitada) { const z = -.4 + i * .2; for (let k = 0; k <= 4; k++) pts.push(new T.Vector3(-.56 + k * .28, .02 + r() * .09, z + (r() - .5) * .2)); }
    else { const a = r() * 6.28; let x = Math.cos(a) * .42, z = Math.sin(a) * .42; for (let k = 0; k <= 4; k++) { pts.push(new T.Vector3(x, k * (.18 + r() * .09), z)); x += (r() - .5) * .42 - x * .22; z += (r() - .5) * .42 - z * .22; } }
    p.push([new T.TubeGeometry(new T.CatmullRomCurve3(pts), 6, deitada ? .06 : .05 + r() * .05, 5), r() > .5 ? 0x5f8f3f : 0x7a6a3c]);
    for (let k = 0; k < 2; k++) { const q = pts[1 + Math.floor(r() * 3)]; p.push([G.cone(.09, .26, 4), r() > .4 ? 0x7cc657 : 0x4fa04c, q.x + (r() - .5) * .2, q.y + .1, q.z + (r() - .5) * .2, r() * 2 - 1, r() * 6, r() * 2 - 1, [1, 1, .35]]); }
    if (!deitada && r() > .5) { const q = pts[4]; p.push([G.cone(.035, .16, 4), 0xe9b8ff, q.x, q.y + .08, q.z]); }
  }
  return fundeGeo(p);
}
function geoRocha(seed) {
  const r = acaso(seed + 5), p = [[G.ico(.5, 1), 0x8b8fa8, 0, .38, 0, r(), r(), r(), [1, 1.05, 1]], [G.ico(.3, 0), 0x767a96, .22, .2, .24, r()], [G.ico(.26, 0), 0x9a9fb8, -.26, .16, .2, r()]];
  for (let i = 0; i < 6; i++) p.push([G.caixa(.035, .4, .05), 0xffb869, Math.cos(i * 1.05) * .43, .3 + r() * .35, Math.sin(i * 1.05) * .43, r() - .5, -i * 1.05, r() * 2 - 1]);
  return fundeGeo(p);
}
function geoGelo(seed, alto) {
  const r = acaso(seed + 9), p = [];
  if (!alto) { p.push([G.cil(.68, .6, .14, 6), 0xbdf6ff, 0, -.07, 0, 0, r()]); for (let i = 0; i < 3; i++) p.push([G.oct(.09), 0xe8ffff, (r() - .5) * .8, .02, (r() - .5) * .8, r(), r(), r(), [1, .7, 1]]); }
  else for (let i = 0; i < 6; i++) p.push([G.cil(.0, .2, .8 + r() * .55, 5), i % 2 ? 0x8ff0ff : 0xd6fbff, (r() - .5) * .55, .45, (r() - .5) * .55, (r() - .5) * .4, r() * 3, (r() - .5) * .4]);
  return fundeGeo(p);
}
function geoPedra(seed, cor, alto) {
  const r = acaso(seed + 13), p = [];
  if (!alto) for (let i = 0; i < 5; i++) p.push([G.ico(.3, 0), i % 2 ? cor : hex(cor).multiplyScalar(.8).getHex(), (r() - .5) * .62, -.14, (r() - .5) * .62, r(), r(), r(), [1.2, .55, 1.2]]);
  else { p.push([G.caixa(.96, 1.05, .96), cor, 0, .5, 0, 0, (r() - .5) * .16]); p.push([G.ico(.35, 0), hex(cor).multiplyScalar(1.15).getHex(), .1, 1.05, 0, r(), r(), 0, [1.1, .5, 1.1]]); p.push([G.caixa(.7, .3, .7), hex(cor).multiplyScalar(.75).getHex(), 0, .15, .2]); }
  return fundeGeo(p);
}

class Vista {
  constructor(mundo, { altura = 10.5, giro = .45, foco = null, fundo = 0x0a1424, rotulos = null, lado = 1 } = {}) {
    this.altura = altura; this.giro = giro; this.foco = foco; this.rotulos = rotulos; this.lado = lado;
    const c = this.cena = new T.Scene(); c.background = hex(fundo); c.fog = new T.Fog(fundo, 30, 46);
    c.add(new T.HemisphereLight(0xbfd4ff, 0x3c2b52, 1.9));
    const sol = this.sol = new T.DirectionalLight(0xfff0d6, 2.5); sol.castShadow = true; sol.shadow.mapSize.set(1024, 1024);
    Object.assign(sol.shadow.camera, { left: -11, right: 11, top: 11, bottom: -11, near: 1, far: 40 }); sol.shadow.bias = -.0008; sol.shadow.normalBias = .03;
    c.add(sol, sol.target);
    this.luz = new T.PointLight(0xffffff, 0, 7, 1.4); c.add(this.luz);
    this.cam = new T.OrthographicCamera(-1, 1, 1, -1, .1, 80);
    this.alvo = new T.Vector3(); this.tremor = 0; this.t = 0;
    this.criarParticulas();
    this.trocar(mundo);
  }
  trocar(mundo) {
    if (this.grupo) this.cena.remove(this.grupo);
    this.grupo = new T.Group(); this.cena.add(this.grupo);
    this.m = mundo; this.dyn = new Map(); this.objs = new Map(); this.versao = -1; this.sumindo = [];
    this.terreno(); this.atores();
    const f = this.foco || this.pontoCamera(); this.alvo.set(f[0], 0, f[1]);
    for (const p of this.ps) p.vida = 0;
  }
  /** Troca o mundo por outro igual, sem refazer o terreno. Usado pela bancada. */
  religar(mundo) {
    for (const d of this.dyn.values()) { this.grupo.remove(d.o); d.o.material.dispose(); }
    for (const o of this.objs.values()) this.descartar(o);
    const gs = [...this.bonecos.values()];
    this.bonecos = new Map(mundo.corpos.map((b, i) => [b, gs[i]]));
    this.m = mundo; this.dyn = new Map(); this.objs = new Map(); this.versao = -1;
  }
  descartar(o) {
    this.grupo.remove(o);
    o.traverse(x => { if (x.isMesh) x.geometry.dispose(); if (x.material) x.material.dispose(); });
  }
  pontoCamera() { const a = this.m.mine, b = this.m.rudeus; return [a.x * .7 + b.x * .3, a.z * .7 + b.z * .3 - 1.7]; }

  terreno() {
    const m = this.m, piso = x => x && (x.b === '.' || x.b === 'P' || x.b === 'R' || x.b === 'C' || x.b === 'B');
    const lotes = { ornado: [], bloco: [], tijolo: [] };
    const face = (l, vs, uv, cor, corB) => { const c1 = hex(cor), c2 = hex(corB === undefined ? cor : corB); for (const i of [0, 1, 2, 0, 2, 3]) l.push([vs[i], uv[i], i < 2 ? c2 : c1]); };
    const lados = (l, c, y0, y1, cor, corB, igual) => {
      const { i, j } = c, s = .5;
      for (const [di, dj, a, b] of [[0, 1, [i, j + 1], [i + 1, j + 1]], [1, 0, [i + 1, j + 1], [i + 1, j]], [0, -1, [i + 1, j], [i, j]], [-1, 0, [i, j], [i, j + 1]]]) {
        const v = m.at(i + di, j + dj);
        if (v && igual(v)) continue;
        const u0 = (di ? a[1] : a[0]) * s, u1 = (di ? b[1] : b[0]) * s, k = dj ? 1 : .72;
        face(l, [[a[0], y0, a[1]], [b[0], y0, b[1]], [b[0], y1, b[1]], [a[0], y1, a[1]]], [[u0, y0 * s], [u1, y0 * s], [u1, y1 * s], [u0, y1 * s]], hex(cor).multiplyScalar(k).getHex(), corB);
      }
    };
    const topo = (l, c, y, cor, s) => { const { i, j } = c; face(l, [[i, y, j + 1], [i + 1, y, j + 1], [i + 1, y, j], [i, y, j]], [[i * s, -(j + 1) * s], [(i + 1) * s, -(j + 1) * s], [(i + 1) * s, -j * s], [i * s, -j * s]], cor); };
    for (const c of m.casas) {
      const v = .93 + (Math.sin(c.i * 12.9 + c.j * 78.2) * .5 + .5) * .12;
      if (c.b === '#') { topo(lotes.bloco, c, .85, 0x93a6d0, .5); lados(lotes.tijolo, c, -3.4, .85, 0x7f8fc0, 0x0a1424, x => x.b === '#'); }
      else if (piso(c)) { topo(lotes.ornado, c, 0, hex(0xa6bfdc).multiplyScalar(v).getHex(), 1 / 3); lados(lotes.tijolo, c, -3.4, 0, 0x7f8fc0, 0x0a1424, x => piso(x) || x.b === '#'); }
      else if (c.b === '~') topo(lotes.bloco, c, -1.1, 0x24507c, .5);
    }
    for (const [n, l] of Object.entries(lotes)) {
      if (!l.length) continue;
      const g = new T.BufferGeometry();
      g.setAttribute('position', new T.Float32BufferAttribute(l.flatMap(v => v[0]), 3)); g.setAttribute('uv', new T.Float32BufferAttribute(l.flatMap(v => v[1]), 2)); g.setAttribute('color', new T.Float32BufferAttribute(l.flatMap(v => [v[2].r, v[2].g, v[2].b]), 3));
      g.computeVertexNormals();
      const me = new T.Mesh(g, new T.MeshLambertMaterial({ map: TEX[n], vertexColors: true })); me.receiveShadow = true; me.castShadow = n !== 'ornado'; this.grupo.add(me);
    }
    const rio = m.casas.filter(c => c.b === '~'); this.aguas = [];
    if (rio.length) {
      const x0 = Math.min(...rio.map(c => c.i)), x1 = Math.max(...rio.map(c => c.i)) + 1, z0 = Math.min(...rio.map(c => c.j)), z1 = Math.max(...rio.map(c => c.j)) + 1;
      for (const [y, op, esc, cor, vx, vz] of [[-.3, .82, .28, 0x4fb6ea, .05, .02], [-.26, .38, .19, 0xbff2ff, -.035, .03]]) {
        const t = TEX.agua.clone(); t.needsUpdate = true; t.repeat.set((x1 - x0) * esc, (z1 - z0) * esc);
        const a = new T.Mesh(new T.PlaneGeometry(x1 - x0, z1 - z0), new T.MeshBasicMaterial({ map: t, color: cor, transparent: true, opacity: op, blending: op < .5 ? T.AdditiveBlending : T.NormalBlending, depthWrite: false }));
        a.rotation.x = -Math.PI / 2; a.position.set((x0 + x1) / 2, y, (z0 + z1) / 2); this.grupo.add(a); this.aguas.push([t, vx, vz]);
      }
    }
    const queda = m.casas.filter(c => c.b === 'W');
    if (queda.length) {
      const j = queda[0].j + .5, n = queda.length, cx = m.w / 2;
      for (const [dz, op, cor, v, esc] of [[0, .78, 0x69c4f0, .75, .3], [.14, .5, 0xe2fbff, 1.15, .2]]) {
        const t = TEX.agua.clone(); t.needsUpdate = true; t.repeat.set(n * esc * 1.6, .55);
        const q = new T.Mesh(new T.PlaneGeometry(n, 5.6), new T.MeshBasicMaterial({ map: t, color: cor, transparent: true, opacity: op, side: T.DoubleSide, depthWrite: false, blending: op < .6 ? T.AdditiveBlending : T.NormalBlending }));
        q.position.set(cx, -.7, j + dz); this.grupo.add(q); this.aguas.push([t, 0, v]);
      }
      const arco = new T.Mesh(fundeGeo([[G.caixa(n + 1.2, .4, .8), 0x6f7fb4, cx, 2.25, j], [G.caixa(n + 1.5, .14, 1), 0x8fa2d6, cx, 2.5, j], [G.caixa(.9, 3, .9), 0x5d6ca0, .5, 1, j], [G.caixa(.9, 3, .9), 0x5d6ca0, m.w - .5, 1, j], [G.oct(.26), 0x55f8ea, cx, 2.3, j + .46]]), matCor);
      arco.castShadow = true; this.grupo.add(arco); this.cachoeira = { j, n };
    } else this.cachoeira = null;
    for (const c of m.casas) {
      if (c.b === 'P') {
        this.placa = new T.Mesh(fundeGeo([[G.cil(.46, .5, .08, 8), 0x6f7fb4, 0, .04, 0], [G.cil(.36, .36, .1, 8), 0xffcf73, 0, .07, 0], [G.oct(.14), 0x55f8ea, 0, .12, 0, 0, 0, 0, [1, .4, 1]]]), matCor);
        this.placa.position.set(c.x, 0, c.z); this.placa.receiveShadow = true; this.grupo.add(this.placa);
      }
      if (c.b === 'B') {
        const b = new T.Mesh(fundeGeo([[G.caixa(.95, .4, .95), 0x93a6d0, 0, .2, 0], [G.caixa(.76, .16, .76), 0x7486b8, 0, .46, 0], [G.cil(.4, .24, .24, 9), 0x353c58, 0, .66, 0], [G.tor(.38, .05, 5, 12), 0xffcf73, 0, .78, 0, Math.PI / 2]]), matCor);
        b.position.set(c.x, 0, c.z); b.castShadow = b.receiveShadow = true; this.grupo.add(b);
      }
    }
  }

  atores() {
    this.bonecos = new Map();
    for (const b of this.m.corpos) {
      const g = new T.Group(), dentro = new T.Group(); g.add(dentro);
      if (b.tipo === 'alvo') { const a = new T.Mesh(Vista.alvo ||= modeloAlvo(), matCor.clone()); a.castShadow = true; dentro.add(a); g.userData.corpo = a; dentro.rotation.y = this.lado > 0 ? this.giro : -1.2; }
      else {
        const mo = b.tipo === 'mine' ? (Vista.mine ||= modeloMine()) : (Vista.rudeus ||= modeloRudeus());
        const corpo = new T.Mesh(mo.corpo, matCor), mao = new T.Mesh(mo.mao, matCor.clone()); corpo.castShadow = mao.castShadow = true;
        mao.position.set(mo.px, mo.py, mo.pz); mao.rotation.x = .25; dentro.add(corpo, mao);
        const anel = new T.Mesh(new T.RingGeometry(.44, .5, 28), new T.MeshBasicMaterial({ color: mo.anel, transparent: true, opacity: .9, depthWrite: false })); anel.rotation.x = -Math.PI / 2; anel.position.y = .025; g.add(anel);
        const esc = new T.Mesh(fundeGeo([[G.caixa(.62, .74, .09), 0x384b6d, 0, 0, 0], [G.caixa(.7, .1, .11), 0xf6c576, 0, .34, 0], [G.caixa(.7, .1, .11), 0xf6c576, 0, -.34, 0], [G.oct(.16), 0x55f8ea, 0, 0, .06, 0, 0, 0, [1, 1.4, .5]]]), matCor); esc.position.set(0, .5, .42); esc.visible = false; esc.castShadow = true; dentro.add(esc);
        Object.assign(g.userData, { mao, anel, escudo: esc, corpo });
        dentro.rotation.y = Math.atan2(b.dx, b.dz);
      }
      g.userData.dentro = dentro; this.grupo.add(g); this.bonecos.set(b, g);
    }
  }

  // ---------- casas que mudam ----------
  casasVivas() {
    const m = this.m, quer = new Map();
    for (const c of m.casas) {
      if (c.b === 'R') quer.set(c, 'raiz'); else if (c.b === 'C') quer.set(c, 'rocha');
      else if (c.bloco) quer.set(c, 'bloco-' + c.bloco.tipo); else if (c.over) quer.set(c, 'over-' + c.over.tipo);
      else if (c.b === 'b' && m.andavel(c)) quer.set(c, 'ponte');
    }
    for (const [c, d] of this.dyn) if (quer.get(c) !== d.tipo) { this.grupo.remove(d.o); d.o.material.dispose(); this.dyn.delete(c); }
    for (const [c, tipo] of quer) if (!this.dyn.has(c)) {
      const k = (c.i * 7 + c.j * 13) % 5, cache = Vista.cache ||= {}, id = tipo + k;
      const geo = cache[id] ||= { raiz: () => geoRaiz(k), rocha: () => geoRocha(k), 'over-gelo': () => geoGelo(k), 'over-raiz': () => geoRaiz(k + 20, true), 'over-pedra': () => geoPedra(k, 0x6d6480), 'over-terra': () => geoPedra(k, 0x9a7a52),
        'bloco-terra': () => geoPedra(k, 0x9a8a6a, true), 'bloco-gelo': () => geoGelo(k, true), 'bloco-raizes': () => geoRaiz(k + 40),
        ponte: () => fundeGeo([0, 1, 2].map(q => [G.caixa(1, .1, .29), q % 2 ? 0xa8744c : 0xbb8457, 0, -.06, -.33 + q * .33]).concat([[G.caixa(.1, .12, 1), 0x7a4630, -.35, -.14, 0], [G.caixa(.1, .12, 1), 0x7a4630, .35, -.14, 0]])) }[tipo]();
      const mat = tipo.endsWith('gelo') ? new T.MeshLambertMaterial({ vertexColors: true, flatShading: true, transparent: true, opacity: .88, emissive: 0x1b6f8f, emissiveIntensity: .35 }) : matCor.clone();
      const o = new T.Mesh(geo, mat); o.castShadow = tipo !== 'over-gelo'; o.receiveShadow = true; o.position.set(c.x, 0, c.z); o.rotation.y = tipo === 'ponte' ? 0 : k * 1.3;
      this.grupo.add(o); this.dyn.set(c, { o, tipo, t: this.versao < 0 && !this.m.t ? 1 : 0 });
    }
  }

  // ---------- partículas ----------
  criarParticulas() {
    const n = this.np = 700; this.ps = Array.from({ length: n }, () => ({ vida: 0 })); this.ip = 0;
    this.im = new T.InstancedMesh(new T.OctahedronGeometry(1), new T.MeshBasicMaterial(), n); this.im.frustumCulled = false; this.im.instanceMatrix.setUsage(T.DynamicDrawUsage);
    for (let i = 0; i < n; i++) this.im.setColorAt(i, hex(0xffffff)); this.cena.add(this.im);
    const cv = document.createElement('canvas'); cv.width = cv.height = 64; const g = cv.getContext('2d'), gr = g.createRadialGradient(32, 32, 0, 32, 32, 32); gr.addColorStop(0, 'rgba(255,255,255,.9)'); gr.addColorStop(.4, 'rgba(255,255,255,.28)'); gr.addColorStop(1, 'rgba(255,255,255,0)'); g.fillStyle = gr; g.fillRect(0, 0, 64, 64); this.halo = new T.CanvasTexture(cv);
    const sv = document.createElement('canvas'); sv.width = sv.height = 256; const s = sv.getContext('2d'); s.translate(128, 128); s.strokeStyle = s.fillStyle = '#fff';
    for (const [r, l] of [[120, 7], [98, 3], [58, 4]]) { s.lineWidth = l; s.beginPath(); s.arc(0, 0, r, 0, 7); s.stroke(); }
    for (let i = 0; i < 12; i++) { s.save(); s.rotate(i * Math.PI / 6); s.fillRect(-2, 100, 4, i % 3 ? 9 : 18); if (i % 2) { s.beginPath(); s.arc(0, 78, 6, 0, 7); s.fill(); } s.restore(); }
    s.beginPath(); for (let i = 0; i < 8; i++) { const a = i * Math.PI / 4, r = i % 2 ? 15 : 52; s.lineTo(Math.cos(a) * r, Math.sin(a) * r); } s.closePath(); s.fill(); this.sigilo = new T.CanvasTexture(sv);
  }
  p(x, y, z, cor, o = {}) {
    const q = this.ps[this.ip = (this.ip + 1) % this.np], a = Math.random() * 6.28, v = (o.v || 1) * (.5 + Math.random());
    Object.assign(q, { x, y, z, vx: Math.cos(a) * v + (o.vx || 0), vy: (o.vy || 0) * (.6 + Math.random() * .8), vz: Math.sin(a) * v + (o.vz || 0), g: o.g || 0, max: o.vida || .6, vida: (o.vida || .6) * (.6 + Math.random() * .4), s: (o.s || .07) * (.6 + Math.random() * .8), arr: o.arr || 0, cor: hex(cor) });
  }
  estouro(x, y, z, cor, n, o) { for (let i = 0; i < n; i++) this.p(x, y, z, cor, o); }
  chama(x, y, z, f = 1) { this.p(x + (Math.random() - .5) * .5 * f, y, z + (Math.random() - .5) * .5 * f, [0xffe07a, 0xffa23a, 0xff5626][Math.random() * 3 | 0], { v: .15, vy: 1.7, vida: .55, s: .11 * f, arr: 1 }); }

  // ---------- formas ----------
  criarForma(f) {
    const ef = f.no.efeito, cor = hex(EFEITOS[ef].cor), o = new T.Group();
    const luz = (r, op = .8) => { const s = new T.Sprite(new T.SpriteMaterial({ map: this.halo, color: cor, blending: T.AdditiveBlending, transparent: true, opacity: op, depthWrite: false })); s.scale.setScalar(r); return s; };
    const solido = new T.MeshBasicMaterial({ color: cor.clone().lerp(hex(0xffffff), .35) });
    const chao = (g, op, mapa) => { const q = new T.Mesh(g, new T.MeshBasicMaterial({ color: cor, map: mapa || null, transparent: true, opacity: op, depthWrite: false, side: T.DoubleSide, blending: T.AdditiveBlending })); q.rotation.x = -Math.PI / 2; q.position.y = .06; return q; };
    if (f.f === 'dardo') { const d = new T.Mesh(new T.OctahedronGeometry(f.raio * .9), solido); d.scale.set(1, 1, 2.6); o.add(d, luz(f.raio * 7)); o.position.y = .62; }
    if (f.f === 'onda') { o.add(o.userData.disco = chao(new T.CircleGeometry(1, 40), .34), o.userData.aro = chao(new T.RingGeometry(.9, 1, 40), .95)); }
    if (f.f === 'sopro') { const g = new T.CircleGeometry(f.alcance, 20, -f.meia + Math.PI / 2, f.meia * 2); const q = chao(g, .22); o.add(q); o.rotation.y = Math.atan2(f.dx, f.dz) + Math.PI; }
    if (f.f === 'selo') { const r = Math.min(f.alcance, 1.1); o.add(o.userData.sig = chao(new T.PlaneGeometry(r * 2.1, r * 2.1), .95, this.sigilo)); o.add(luz(r * 2.4, .3)); }
    if (f.f === 'orbita') { o.userData.bolas = f.bolas.map(() => { const b = new T.Group(); b.add(new T.Mesh(G.ico(.15, 1), solido), luz(1, .7)); o.add(b); return b; }); }
    if (f.f === 'elo') { o.add(o.userData.sig = chao(new T.PlaneGeometry(1.7, 1.7), .95, this.sigilo)); for (let i = 0; i <= 14; i++) { const k = i / 14; this.p(f.de.x + (f.x - f.de.x) * k, .7 + Math.sin(k * 3.1) * .7, f.de.z + (f.z - f.de.z) * k, EFEITOS[ef].cor, { v: .1, vida: .7, s: .09 }); } }
    this.grupo.add(o); this.objs.set(f, o); return o;
  }
  formas(dt) {
    for (const f of this.m.formas) {
      const o = this.objs.get(f) || this.criarForma(f), cor = EFEITOS[f.efeito || f.no.efeito].cor, u = o.userData;
      if (f.f === 'dardo') { o.position.set(f.x, .62, f.z); o.rotation.y = Math.atan2(f.dx, f.dz); this.p(f.x, .62, f.z, cor, { v: .25, vida: .4, s: .08 }); if (f.efeito !== f.no.efeito) o.children[0].material.color.set(cor); this.brilho(f.x, 1, f.z, cor, 9); }
      if (f.f === 'onda') { const r = f.alcance * Math.min(1, f.t / (f.dura * .8)); o.position.set(f.x, 0, f.z); u.disco.scale.setScalar(r); u.aro.scale.setScalar(r); for (let i = 0; i < 4; i++) { const a = Math.random() * 6.28; this.p(f.x + Math.cos(a) * r, .15, f.z + Math.sin(a) * r, cor, { v: .3, vy: 1.4, g: -2, vida: .5, s: .09 }); } this.brilho(f.x, 1.2, f.z, cor, 14); }
      if (f.f === 'sopro') { o.position.set(f.x, 0, f.z); for (let i = 0; i < 4; i++) { const a = Math.atan2(f.dz, f.dx) + (Math.random() - .5) * 2 * f.meia, v = 8 + Math.random() * 5; this.p(f.x + Math.cos(a) * .4, .3 + Math.random() * .8, f.z + Math.sin(a) * .4, cor, { v: .1, vx: Math.cos(a) * v, vz: Math.sin(a) * v, vida: f.alcance / 13, s: .09 }); } this.brilho(f.x + f.dx * 2, 1, f.z + f.dz * 2, cor, 8); }
      if (f.f === 'selo') { o.position.set(f.x, 0, f.z); u.sig.rotation.z += dt * .8; u.sig.material.opacity = f.t < f.arma ? .35 : .75 + Math.sin(this.t * 5) * .2; if (Math.random() < .15) this.p(f.x + (Math.random() - .5), .1, f.z + (Math.random() - .5), cor, { v: .1, vy: .8, vida: .8, s: .05 }); }
      if (f.f === 'orbita') f.bolas.forEach((b, i) => { u.bolas[i].visible = b.viva; u.bolas[i].position.set(b.x || f.x, .65, b.z || f.z); if (b.viva && Math.random() < .5) this.p(b.x, .65, b.z, cor, { v: .1, vida: .35, s: .07 }); });
      if (f.f === 'elo') { o.position.set(f.x, 0, f.z); u.sig.rotation.z -= dt * 1.5; u.sig.material.opacity = Math.min(.9, (f.dura - f.t) * 1.5); }
      if (f.f === 'muro') { const s = ['terra', 'gelo', 'raizes'].includes(f.no.efeito); if (!s) for (const c of f.lista) { if (f.no.efeito === 'fogo' || f.no.efeito === 'magma') { if (Math.random() < .5) this.chama(c.x, .1, c.z, 1.3); } else if (Math.random() < .4) this.p(c.x + (Math.random() - .5), .1, c.z + (Math.random() - .5), cor, { v: .2, vx: f.no.efeito === 'ar' ? f.dx * 2 : 0, vz: f.no.efeito === 'ar' ? f.dz * 2 : 0, vy: 2.2, vida: .6, s: .1 }); } }
    }
    for (const [f, o] of this.objs) if (f.fim) { this.descartar(o); this.objs.delete(f); }
  }
  brilho(x, y, z, cor, f) { this.luz.position.set(x, y, z); this.luz.color.set(cor); this.luz.intensity = Math.max(this.luz.intensity, f); }

  eventos(aoNo) {
    const CO = ef => EFEITOS[ef || 'arcano'].cor;
    for (const e of this.m.fx.splice(0)) {
      const { x, z } = e;
      if (e.type === 'no') aoNo && aoNo(e.key);
      if (e.type === 'conjurar') { this.estouro(x, .3, z, CO(e.efeito), 12, { v: 1.6, vy: 1.6, vida: .45 }); }
      if (e.type === 'bater') { this.estouro(x, .6, z, CO(e.efeito), 10, { v: 2.4, vy: 1.8, g: -5, vida: .45, s: .08 }); this.brilho(x, 1, z, CO(e.efeito), 16); }
      if (e.type === 'ponte') this.estouro(x, 0, z, CO(e.efeito), 7, { v: 1, vy: 2.4, g: -6, vida: .6, s: .09 });
      if (e.type === 'derreter') this.estouro(x, 0, z, 0xbfeeff, 8, { v: .8, vy: 1.6, g: -3, vida: .7, s: .07 });
      if (e.type === 'apagar' || e.type === 'chiar') this.estouro(x, .5, z, 0xe6ecff, 14, { v: .6, vy: 2, vida: .9, s: .13 });
      if (e.type === 'chiar') this.rotulo(x, 1.2, z, 'A água apagou o fogo', '#bfeeff');
      if (e.type === 'acender') this.estouro(x, .3, z, 0xffa23a, 6, { v: .7, vy: 2, vida: .5, s: .1 });
      if (e.type === 'quebrar') { this.estouro(x, .4, z, 0x9a9fb8, 18, { v: 2.6, vy: 3.4, g: -11, vida: .8, s: .14 }); this.tremor = .22; }
      if (e.type === 'cortar') this.estouro(x, .4, z, 0x7cc657, 14, { v: 2, vy: 2.6, g: -8, vida: .7, s: .1 });
      if (e.type === 'mergulho') this.estouro(x, -.2, z, 0xaee6ff, 26, { v: 1.7, vy: 4.4, g: -11, vida: .8, s: .11 });
      if (e.type === 'voltar') this.estouro(x, .4, z, 0xfff2d8, 12, { v: 1, vy: 2, vida: .5 });
      if (e.type === 'estourar') { this.estouro(x, .1, z, CO(e.efeito), 24, { v: 2.4, vy: 3, g: -4, vida: .6, s: .1 }); this.brilho(x, 1, z, CO(e.efeito), 18); }
      if (e.type === 'infundir') { this.rotulo(x, 1.7, z, 'Martelo de ' + EFEITOS[e.efeito].nome, CO(e.efeito)); }
      if (e.type === 'braseiro') { this.estouro(x, .9, z, 0xffa23a, 40, { v: 2, vy: 4, g: -4, vida: 1, s: .13 }); this.brilho(x, 1.6, z, 0xffa23a, 30); }
      if (e.type === 'placa') this.tremor = .15;
      if (e.type === 'dano') { this.rotulo(x + (Math.random() - .5) * .5, 1.5, z, e.texto ? `${e.dano} ${e.texto}` : `${e.dano}`, CO(e.efeito)); }
      if (e.type === 'morrer') this.estouro(x, .6, z, 0xd8a468, 24, { v: 2, vy: 3, g: -9, vida: .8, s: .12 });
      if (e.type === 'texto') this.rotulo(x, 1.7, z, e.texto, '#fff2d8');
    }
  }
  rotulo(x, y, z, texto, cor) {
    if (!this.rotulos) return;
    const s = document.createElement('span'); s.textContent = texto; s.style.color = cor; s.className = 'rotulo'; this.rotulos.append(s);
    while (this.rotulos.children.length > 14) this.rotulos.firstChild.remove();
    s._p = [x, y, z]; s.addEventListener('animationend', () => s.remove());
  }

  quadro(dt, renderer, w, h, aoNo) {
    const m = this.m; this.t += dt; this.w = w; this.h = h;
    this.luz.intensity *= Math.exp(-7 * dt);
    this.eventos(aoNo);
    if (this.versao !== m.versao || m.ponte) { this.casasVivas(); this.versao = m.versao; }
    for (const [c, d] of this.dyn) {
      d.t = Math.min(1, d.t + dt * 4.5); const e = 1 - Math.pow(1 - d.t, 3); let s = e;
      if (c.over && c.over.resta < 2.2) { d.o.position.y = -.05 + Math.sin(this.t * 18) * .025; s *= .82 + .18 * Math.min(1, c.over.resta / 2.2); } else d.o.position.y = d.tipo === 'ponte' ? (1 - e) * -1.2 : 0;
      if (c.fogo > 0) { const k = 1 - c.fogo / 1.35; s *= 1 - k * .75; d.o.material.color.setRGB(1 - k * .8, 1 - k * .88, 1 - k * .9); d.o.material.emissive && d.o.material.emissive.setRGB(.5 * (1 - k), .16 * (1 - k), 0); for (let i = 0; i < 2; i++) this.chama(c.x, .15 + Math.random() * .4, c.z, 1.4); if (Math.random() < .2) this.brilho(c.x, 1, c.z, 0xff8a3a, 10); }
      d.o.scale.set(d.tipo === 'ponte' ? 1 : s, s, d.tipo === 'ponte' ? 1 : s);
    }
    for (const c of m.casas) {
      if (c.aceso) { this.chama(c.x, .82, c.z, 1.1); if (Math.random() < .5) this.brilho(c.x, 1.6, c.z, 0xffa23a, 8); }
      if (c.gelado > 0 && Math.random() < .05) this.p(c.x + (Math.random() - .5), .04, c.z + (Math.random() - .5), 0xd6fbff, { v: .02, vida: 1.2, s: .07 });
      if (c.poca && Math.random() < .28) { if (c.poca.efeito === 'fogo' || c.poca.efeito === 'magma') this.chama(c.x, .05, c.z, .9); else this.p(c.x + (Math.random() - .5), .05, c.z + (Math.random() - .5), EFEITOS[c.poca.efeito].cor, { v: .1, vy: .7, vida: .7, s: .08 }); }
    }
    if (this.cachoeira) for (let i = 0; i < 2; i++) this.p(m.w / 2 + (Math.random() - .5) * this.cachoeira.n, -.2, this.cachoeira.j + .3, 0xe2fbff, { v: .3, vy: .9, vida: .8, s: .1 });
    this.formas(dt);
    for (const [t, vx, vy] of this.aguas) { t.offset.x += vx * dt; t.offset.y += vy * dt; }
    if (this.placa) this.placa.position.y += ((m.ponte ? -.06 : 0) - this.placa.position.y) * .2;
    for (const [b, g] of this.bonecos) {
      const u = g.userData, d = u.dentro, jit = b.tremor > 0 ? (Math.random() - .5) * .12 : 0;
      g.visible = !(b.morto > 0); g.position.set(b.x + jit, b.y, b.z);
      const q = Math.max(0, b.queda), cair = q > 0 ? Math.max(.15, q / .75) : 1; d.scale.setScalar(cair);
      if (b.tipo === 'alvo') {
        const cor = b.congelado > 0 ? 0x7ff2ff : b.queima > 0 ? 0xff9a5a : b.preso > 0 ? 0x8fe08a : b.cego > 0 ? 0xc6ccff : 0xffffff; u.corpo.material.color.set(cor); u.corpo.material.emissive.set(b.congelado > 0 ? 0x145a70 : 0);
        if (b.queima > 0 && Math.random() < .5) this.chama(b.x, .6, b.z, .8); if (b.preso > 0 && Math.random() < .2) this.p(b.x + (Math.random() - .5) * .6, .1, b.z + (Math.random() - .5) * .6, 0x7cc657, { v: .1, vy: 1, vida: .5, s: .1 });
        d.rotation.z = Math.sin(this.t * 30) * (b.tremor > 0 ? .12 : 0) + (b.tonto > 0 ? Math.sin(this.t * 9) * .15 : 0); continue;
      }
      let a = Math.atan2(b.dx, b.dz) - d.rotation.y; a = Math.atan2(Math.sin(a), Math.cos(a)); d.rotation.y += a * Math.min(1, dt * 14);
      const anda = b.anda > .2; d.position.y = anda ? Math.abs(Math.sin(this.t * 11)) * .07 : Math.sin(this.t * 2.4) * .012; d.rotation.z = anda ? Math.sin(this.t * 11) * .05 : 0;
      const voa = b.noAr && Math.hypot(b.vx, b.vz) > 3.2; d.rotation.x = voa ? -.45 : 0; if (voa) this.p(b.x, .3 + b.y, b.z, 0xf1fffa, { v: .4, vida: .4, s: .07 });
      if (b.flutua > 0) this.p(b.x + (Math.random() - .5) * .6, b.y - .1, b.z + (Math.random() - .5) * .6, 0xdfe6ff, { v: .2, vida: .6, s: .12 });
      u.anel.position.y = .03 - b.y; u.anel.visible = !q; u.escudo.visible = !!b.escudo;
      if (b.tipo === 'rudeus') { u.mao.rotation.x = b.golpe > 0 ? 1.9 - (b.golpe / .38) * 2.6 : .35; u.mao.material.emissive.set(b.infusao ? EFEITOS[b.infusao].cor : 0); u.mao.material.emissiveIntensity = .75; if (b.infusao && Math.random() < .35) this.p(b.x + Math.cos(-d.rotation.y) * .4, .9 + b.y, b.z + Math.sin(-d.rotation.y) * .4, EFEITOS[b.infusao].cor, { v: .2, vy: .8, vida: .5, s: .06 }); }
      else u.mao.rotation.x = .25 + (this.lancou > 0 ? this.lancou * 1.6 : 0);
    }
    if (this.lancou > 0) this.lancou = Math.max(0, this.lancou - dt * 3.5);
    // partículas
    const M4 = new T.Matrix4(), Q = new T.Quaternion(), E = new T.Euler(), V = new T.Vector3(), S = new T.Vector3();
    this.ps.forEach((q, i) => {
      if (q.vida <= 0) { M4.makeScale(0, 0, 0); this.im.setMatrixAt(i, M4); return; }
      q.vida -= dt; q.vy += q.g * dt; q.x += q.vx * dt; q.y += q.vy * dt; q.z += q.vz * dt;
      const k = Math.max(0, q.vida / q.max), s = q.s * Math.min(1, k * 1.8); E.set(this.t * 3 + i, this.t * 2, i);
      this.im.setMatrixAt(i, M4.compose(V.set(q.x, q.y, q.z), Q.setFromEuler(E), S.set(s, s * (q.arr ? 1.7 : 1), s))); this.im.setColorAt(i, q.cor);
    });
    this.im.instanceMatrix.needsUpdate = true; this.im.instanceColor.needsUpdate = true;
    // câmera
    const [fx, fz] = this.foco || this.pontoCamera(), kk = Math.min(1, dt * 4.5); this.alvo.x += (fx - this.alvo.x) * kk; this.alvo.z += (fz - this.alvo.z) * kk;
    this.tremor = Math.max(0, this.tremor - dt); const tr = this.tremor * .35, tx = (Math.random() - .5) * tr, ty = (Math.random() - .5) * tr;
    this.cam.position.set(this.alvo.x + Math.sin(this.giro) * 18 + tx, 16 + ty, this.alvo.z + Math.cos(this.giro) * 18); this.cam.lookAt(this.alvo.x + tx, 0, this.alvo.z);
    const H = this.altura / 2, W = H * w / h; Object.assign(this.cam, { left: -W, right: W, top: H, bottom: -H }); this.cam.updateProjectionMatrix(); this.cam.updateMatrixWorld();
    this.sol.position.set(this.alvo.x - 7, 15, this.alvo.z + 5); this.sol.target.position.copy(this.alvo);
    if (this.rotulos) for (const s of this.rotulos.children) { const v = new T.Vector3(...s._p).project(this.cam); s.style.left = (v.x * .5 + .5) * 100 + '%'; s.style.top = (-v.y * .5 + .5) * 100 + '%'; }
    renderer.render(this.cena, this.cam);
  }
  noChao(nx, ny) { const r = new T.Raycaster(); r.setFromCamera({ x: nx, y: ny }, this.cam); const o = r.ray.origin, d = r.ray.direction, k = -o.y / d.y; return [o.x + d.x * k, o.z + d.z * k]; }
  relativo(x, y) { const c = Math.cos(this.giro), s = Math.sin(this.giro); return [c * x - s * y, -s * x - c * y]; }
}
