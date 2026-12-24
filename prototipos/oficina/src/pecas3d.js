// Modelos das peças, tubos e eixos. Cada bloco ocupa um cubo de lado 1, com o centro na origem e a frente em -z.
const K = { ferro: 0x7386a6, escuro: 0x3a4468, navy: 0x4c5f86, tinta: 0x232a44, latao: 0xffc65f, latao2: 0xd9963f, cobre: 0xd9824a, cobre2: 0xa85c38, aco: 0xc3d0e6, madeira: 0xa8744c, madeira2: 0x7a4630, ciano: 0x55f8ea, brasa: 0xff8a2a };
const RETO = Math.PI / 2;
function moldura(cor, s = .48, e = .1, canto = K.latao) {
  const p = [], h = s - e / 2, l = 2 * s;
  for (const a of [-1, 1]) for (const b of [-1, 1]) p.push([G.caixa(l, e, e), cor, 0, a * h, b * h], [G.caixa(e, l, e), cor, a * h, 0, b * h], [G.caixa(e, e, l), cor, a * h, b * h, 0]);
  if (canto) for (const a of [-1, 1]) for (const b of [-1, 1]) for (const c of [-1, 1]) p.push([G.caixa(.15, .15, .15), canto, a * (s - .055), b * (s - .055), c * (s - .055)]);
  return p;
}
const paineis = (cor, cor2) => { const p = []; for (const a of [-1, 1]) p.push([G.caixa(.8, .8, .04), cor, 0, 0, a * .43], [G.caixa(.04, .8, .8), cor, a * .43, 0, 0], [G.caixa(.8, .04, .8), cor, 0, a * .43, 0], [G.caixa(.34, .34, .05), cor2, 0, 0, a * .44, 0, 0, RETO / 2], [G.caixa(.05, .34, .34), cor2, a * .44, 0, 0, RETO / 2], [G.caixa(.34, .05, .34), cor2, 0, a * .44, 0, 0, RETO / 2]); return p; };
/** Roda dentada deitada (eixo y). */
function dentada(r, n, h, cor, cor2) {
  const p = [[G.cil(r, r, h, 14), cor], [G.cil(r * .55, r * .55, h * 1.25, 10), cor2], [G.cil(.07, .07, h * 1.6, 6), K.aco]];
  for (let i = 0; i < n; i++) { const a = i / n * Math.PI * 2; p.push([G.caixa(r * .34, h * .9, r * .34), cor, Math.cos(a) * r * 1.07, 0, Math.sin(a) * r * 1.07, 0, -a]); }
  return p;
}
const gira3 = (partes, rx = 0, ry = 0, rz = 0) => { const g = fundeGeo(partes); g.applyMatrix4(new T.Matrix4().makeRotationFromEuler(new T.Euler(rx, ry, rz))); return g; };

/** fixo: sempre à vista. casca: some no raio X. gira: [geometria, eixo, posição, velocidade]. */
const FEITIO = {
  ferro: () => ({ fixo: moldura(K.ferro), casca: paineis(K.navy, K.ferro) }),
  fornalha: () => {
    const p = [[G.caixa(.96, .36, .96), K.escuro, 0, -.32, 0], [G.caixa(1, .07, 1), K.latao2, 0, -.13, 0], [G.cil(.4, .43, .44, 12), K.cobre, 0, .09, 0], [G.tor(.415, .035, 5, 14), K.latao, 0, .02, 0, RETO], [G.tor(.405, .035, 5, 14), K.latao, 0, .22, 0, RETO], [G.cil(.2, .4, .15, 12), K.cobre2, 0, .38, 0], [G.cil(.13, .15, .08, 8), K.latao, 0, .46, 0]];
    for (let i = 0; i < 4; i++) { const a = i * RETO, s = Math.sin(a), c = Math.cos(a); p.push([G.caixa(.5, .28, .06), K.tinta, s * .47, -.31, c * .47, 0, a], [G.caixa(.56, .05, .08), K.ferro, s * .48, -.16, c * .48, 0, a]); }
    p.push([G.cil(.12, .12, .06, 10), K.latao, .27, .12, .3, RETO, 0, 0], [G.cil(.09, .09, .07, 10), 0xfff2d8, .27, .12, .305, RETO, 0, 0], [G.caixa(.02, .08, .02), 0xef573d, .285, .135, .345, 0, 0, -.6]);
    const luz = []; for (let i = 0; i < 4; i++) { const a = i * RETO; for (const x of [-.14, 0, .14]) luz.push([G.caixa(.09, .16, .04), K.brasa, Math.sin(a) * .5 + Math.cos(a) * x, -.31, Math.cos(a) * .5 - Math.sin(a) * x, 0, a]); }
    return { fixo: p, luz, chamine: [[G.cil(.1, .12, .34, 8), K.escuro, -.26, .5, -.26], [G.cil(.14, .12, .08, 8), K.latao, -.26, .68, -.26]] };
  },
  motor: () => ({
    fixo: [[G.caixa(.96, .16, .96), K.escuro, 0, -.41, 0], [G.caixa(.96, .1, .96), K.ferro, 0, .43, 0], ...[[-1, -1], [1, -1], [-1, 1], [1, 1]].map(([a, b]) => [G.caixa(.1, .8, .1), K.ferro, a * .42, 0, b * .42]), [G.cil(.2, .2, .62, 10), K.cobre, 0, -.02, 0], [G.tor(.2, .035, 5, 12), K.latao, 0, .16, 0, RETO], [G.tor(.2, .035, 5, 12), K.latao, 0, -.2, 0, RETO], [G.caixa(.3, .12, .3), K.latao2, 0, .32, 0]],
    gira: [-1, 1].map(s => [gira3([[G.tor(.31, .055, 6, 16), K.latao], [G.caixa(.58, .06, .05), K.latao2], [G.caixa(.06, .58, .05), K.latao2], [G.cil(.08, .08, .1, 8), K.aco, 0, 0, 0, RETO]], 0, RETO), 'x', [s * .42, 0, 0], 5]),
  }),
  engrenagem: () => ({ fixo: moldura(K.latao2, .48, .09, K.ferro) }),
  cambio: () => ({ fixo: moldura(0x2f9c9c, .48, .11, K.latao), gira: [[gira3(dentada(.27, 9, .1, K.latao, K.cobre2)), 'y', [-.1, .16, -.08], 3], [gira3(dentada(.15, 7, .1, K.aco, K.ferro)), 'y', [.2, .16, .12], -6]] }),
  frasco: () => ({ fixo: [[G.cil(.42, .47, .16, 10), K.latao2, 0, -.41, 0], [G.cil(.45, .4, .14, 10), K.latao2, 0, .42, 0], ...[0, 1, 2, 3].map(i => [G.cil(.035, .035, .8, 5), K.latao, Math.cos(i * RETO + .78) * .4, 0, Math.sin(i * RETO + .78) * .4]), [G.tor(.3, .025, 5, 12), K.latao, 0, 0, 0, RETO]], orbe: [[G.ico(.29, 1), 0xffffff]] }),
  roda: () => {
    const p = [[G.cil(.08, .08, .92, 8), K.aco, 0, 0, 0, 0, 0, RETO]];
    for (const x of [-.27, .27]) p.push([G.tor(.42, .045, 5, 14), K.madeira2, x, 0, 0, 0, RETO]);
    for (let i = 0; i < 8; i++) { const a = i * Math.PI / 4; p.push([G.caixa(.62, .05, .26), K.madeira, 0, Math.sin(a) * .44, Math.cos(a) * .44, -a], [G.caixa(.06, .05, .42), K.madeira2, .27, Math.sin(a) * .22, Math.cos(a) * .22, -a], [G.caixa(.06, .05, .42), K.madeira2, -.27, Math.sin(a) * .22, Math.cos(a) * .22, -a]); }
    return { fixo: [[G.caixa(.1, .3, .7), K.escuro, -.43, -.33, .1], [G.caixa(.1, .3, .7), K.escuro, .43, -.33, .1], [G.caixa(.1, .34, .16), K.ferro, -.43, -.05, -.05], [G.caixa(.1, .34, .16), K.ferro, .43, -.05, -.05], [G.caixa(.9, .12, .12), K.latao2, 0, -.42, .42]], gira: [[fundeGeo(p), 'x', [0, 0, -.12], -2.2]] };
  },
  pistao: () => ({ fixo: [...moldura(K.ferro, .48, .1), [G.caixa(.82, .82, .5), K.navy, 0, 0, .18], [G.cil(.26, .26, .4, 10), K.cobre, 0, 0, -.12, RETO], [G.tor(.26, .04, 5, 12), K.latao, 0, 0, -.3]], anda: [[G.caixa(.86, .86, .12), K.aco, 0, 0, -.45], [G.caixa(.92, .14, .15), K.latao, 0, .36, -.45], [G.caixa(.92, .14, .15), K.latao, 0, -.36, -.45]], haste: [[G.cil(.09, .09, 1, 8), K.aco, 0, 0, -.5, RETO]] }),
  bocal: () => ({ fixo: [[G.caixa(.96, .14, .96), K.escuro, 0, -.42, 0], [G.caixa(.7, .72, .5), K.navy, 0, 0, .2], [G.ico(.34, 1), K.cobre, 0, 0, .02], [G.cil(.4, .17, .36, 12), K.cobre, 0, 0, -.28, -RETO], [G.tor(.4, .045, 6, 14), K.latao, 0, 0, -.46], [G.cil(.34, .34, .02, 12), K.tinta, 0, 0, -.465, RETO], ...[0, 1, 2, 3, 4].map(i => [G.cil(.04, .04, .04, 6), K.latao, Math.cos(i * 1.257) * .19, Math.sin(i * 1.257) * .19, -.48, RETO])] }),
  canhao: () => ({ fixo: [[G.caixa(.96, .16, .96), K.escuro, 0, -.41, 0], [G.cil(.34, .42, .3, 10), K.navy, 0, -.2, 0], [G.tor(.35, .04, 5, 14), K.latao, 0, -.05, 0, RETO]], mira: [[G.ico(.28, 1), K.cobre, 0, .1, .06], [G.cil(.16, .21, .8, 10), K.ferro, 0, .14, -.32, -RETO], [G.tor(.18, .05, 5, 12), K.latao, 0, .14, -.7], [G.cil(.12, .12, .02, 10), K.tinta, 0, .14, -.725, RETO], [G.tor(.21, .035, 5, 12), K.latao, 0, .14, -.18]] }),
  ventilador: () => {
    const p = [[G.cil(.09, .12, .16, 8), K.latao, 0, 0, 0, RETO]];
    for (let i = 0; i < 4; i++) { const a = i * RETO + .4; p.push([G.caixa(.32, .2, .03), K.aco, Math.cos(a) * .2, Math.sin(a) * .2, 0, .5, 0, a]); }
    return { fixo: [...moldura(K.ferro, .48, .1), [G.caixa(.82, .82, .3), K.navy, 0, 0, .28], [G.tor(.385, .05, 6, 18), K.latao, 0, 0, -.42], [G.caixa(.78, .025, .025), K.escuro, 0, .13, -.45], [G.caixa(.78, .025, .025), K.escuro, 0, -.13, -.45], [G.caixa(.025, .78, .025), K.escuro, .13, 0, -.45], [G.caixa(.025, .78, .025), K.escuro, -.13, 0, -.45]], gira: [[fundeGeo(p), 'z', [0, 0, -.2], 13]] };
  },
  broca: () => {
    const p = [[G.cone(.4, .8, 9), K.aco, 0, 0, -.1, -RETO]];
    for (let i = 0; i < 4; i++) p.push([G.tor(.35 - i * .085, .045, 5, 10), i % 2 ? K.latao : K.latao2, .02 * (i % 2 ? 1 : -1), 0, .14 - i * .18, .22]);
    return { fixo: [...moldura(K.escuro, .48, .1), [G.caixa(.82, .82, .44), K.navy, 0, 0, .22], [G.cil(.4, .44, .12, 12), K.latao, 0, 0, -.06, RETO]], gira: [[fundeGeo(p), 'z', [0, 0, -.42], 11]] };
  },
  rodas: () => ({ fixo: [[G.caixa(.62, .34, .94), K.escuro, 0, -.12, 0], [G.caixa(.94, .1, .96), K.ferro, 0, .1, 0], ...moldura(K.ferro, .48, .08, null).filter(q => q[3] >= 0), [G.caixa(.3, .12, .3), K.latao, 0, .19, 0], [G.cone(.13, .26, 4), K.latao, 0, .18, -.33, -RETO]], gira: [-.25, .25].map(z => [fundeGeo([...[-1, 1].flatMap(s => [[G.cil(.24, .24, .16, 12), K.tinta, s * .4, 0, 0, 0, 0, RETO], [G.cil(.13, .13, .18, 6), K.latao, s * .4, 0, 0, 0, 0, RETO], [G.caixa(.19, .04, .22), K.aco, s * .4, 0, 0]]), [G.cil(.04, .04, .8, 5), K.aco, 0, 0, 0, 0, 0, RETO]]), 'x', [0, -.26, z], -5]) }),
  passarela: () => ({ fixo: [[G.caixa(.96, .14, .96), K.escuro, 0, -.43, 0], ...[-.3, -.1, .1, .3].map((z, i) => [G.caixa(.7, .05, .18), i % 2 ? K.madeira : 0xbb8457, 0, -.34, z]), [G.caixa(.12, .2, .94), K.latao2, .42, -.34, 0], [G.caixa(.12, .2, .94), K.latao2, -.42, -.34, 0]], gira: [[fundeGeo([[G.cil(.1, .1, .74, 8), K.latao, 0, 0, 0, 0, 0, RETO], [G.caixa(.72, .23, .04), K.aco], [G.caixa(.72, .04, .23), K.aco]]), 'x', [0, -.34, -.42], -5]] }),
  acoplador: () => ({ fixo: [[G.caixa(.96, .16, .96), K.escuro, 0, -.41, 0], [G.caixa(.7, .66, .56), K.navy, 0, -.02, .16], [G.cil(.3, .34, .16, 12), K.latao2, 0, 0, -.18, RETO]], gira: [[fundeGeo([[G.cil(.27, .27, .1, 12), K.latao, 0, 0, 0, RETO], ...[0, 1, 2].map(i => [G.caixa(.13, .13, .22), K.aco, Math.cos(i * 2.094) * .17, Math.sin(i * 2.094) * .17, -.12]), [G.cil(.07, .07, .3, 6), K.aco, 0, 0, -.1, RETO]]), 'z', [0, 0, -.32], 5]] }),
};
const FORMA = {};
function forma(tipo) {
  if (FORMA[tipo]) return FORMA[tipo];
  const f = FEITIO[tipo](), o = { gira: f.gira || [] };
  for (const k of ['fixo', 'casca', 'luz', 'chamine', 'orbe', 'anda', 'haste', 'mira']) if (f[k]) o[k] = fundeGeo(f[k]);
  return (FORMA[tipo] = o);
}
const matLuz = new T.MeshBasicMaterial({ vertexColors: true });
const VETOR = DIRS.map(d => new T.Vector3(...d));
const DEPE = VETOR.map(v => new T.Quaternion().setFromUnitVectors(new T.Vector3(0, 1, 0), v));

/** Monta o bloco. `mat` troca o material de tudo (holograma). */
function montarBloco(tipo, dir, { mat, sombra = true, chamine = true } = {}) {
  const f = forma(tipo), g = new T.Group(), u = g.userData = { tipo, gira: [], fase: Math.random() * 6 };
  const poe = (geo, m = matCor, pai = g) => { const o = new T.Mesh(geo, mat || m); o.castShadow = sombra && !mat; o.receiveShadow = !mat; pai.add(o); return o; };
  u.fixo = poe(f.fixo); if (f.casca) u.casca = poe(f.casca);
  if (f.luz) u.luz = poe(f.luz, matLuz.clone());
  if (f.chamine && chamine) u.chamine = poe(f.chamine);
  if (f.orbe) { u.orbe = poe(f.orbe, new T.MeshLambertMaterial({ color: 0xbfeef0, emissive: 0x55f8ea, emissiveIntensity: .25, transparent: true, opacity: .85, flatShading: true })); }
  if (f.haste) { u.haste = poe(f.haste); u.haste.scale.z = .01; }
  if (f.anda) u.anda = poe(f.anda);
  if (f.mira) u.mira = poe(f.mira);
  for (const [geo, eixo, p, vel] of f.gira) { const o = poe(geo); o.position.set(...p); u.gira.push({ o, eixo, vel }); }
  g.rotation.y = -dir * RETO; return g;
}
/** Tubo e eixo por dentro de um bloco, do centro até cada face ligada. Fora do giro do bloco. */
const LIGA = {};
function montarLigas(ligas, tipo, { mat, longe = .5 } = {}) {
  const g = new T.Group(), u = g.userData = { gira: [] };
  const poe = (geo, d) => { const o = new T.Mesh(geo, mat || matCor); o.quaternion.copy(DEPE[d]); g.add(o); return o; };
  for (const l of ligas) {
    if (l.tipo === 'v') poe(LIGA.tubo ||= fundeGeo([[G.cil(.11, .11, .5, 8), K.cobre, 0, .25, 0], [G.cil(.155, .155, .08, 8), K.latao, 0, .44, 0]]), l.dir);
    else {
      const o = new T.Group(), dente = tipo === 'engrenagem' || tipo === 'cambio'; o.quaternion.copy(DEPE[l.dir]); g.add(o);
      const e = new T.Mesh(dente ? (LIGA.dente ||= fundeGeo([[G.caixa(.11, .5, .11), K.aco, 0, .25, 0], ...dentada(.23, 9, .09, K.latao, K.cobre2).map(([a, c, x = 0, y = 0, z = 0, ...r]) => [a, c, x, y + .27, z, ...r]), [G.cil(.1, .1, .05, 6), K.latao, 0, .46, 0]])) : (LIGA.eixo ||= fundeGeo([[G.caixa(.13, .5, .13), K.aco, 0, .25, 0], [G.caixa(.17, .07, .17), K.latao, 0, .12, 0], [G.caixa(.17, .07, .17), K.latao, 0, .43, 0]])), mat || matCor);
      o.add(e); u.gira.push({ o: e, eixo: 'y', vel: [1, 1, -1, -1, 1, -1][l.dir] * 4 });
    }
  }
  if (tipo && ligas.some(l => l.tipo === 'v')) { const n = new T.Mesh(LIGA.no ||= fundeGeo([[G.ico(.16, 1), K.cobre2]]), mat || matCor); g.add(n); }
  if (tipo === 'engrenagem') { const n = new T.Mesh(ligas.length ? (LIGA.caixa ||= fundeGeo([[G.caixa(.17, .17, .17), K.cobre2]])) : (LIGA.solta ||= fundeGeo(dentada(.3, 10, .12, K.latao, K.cobre2))), mat || matCor); g.add(n); }
  return g;
}
function girarPartes(lista, dt, f) { for (const q of lista) q.o.rotation[q.eixo] += q.vel * f * dt; }
