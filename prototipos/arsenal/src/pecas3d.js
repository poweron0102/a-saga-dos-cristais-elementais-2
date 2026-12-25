// Modelos das peças e dos inimigos. Peça: cubo de lado 1, centro na origem, frente em -z.
const K = { ferro: 0x7386a6, escuro: 0x3a4468, navy: 0x4c5f86, tinta: 0x232a44, latao: 0xffc65f, latao2: 0xd9963f, cobre: 0xd9824a, cobre2: 0xa85c38, aco: 0xc3d0e6, madeira: 0xa8744c, madeira2: 0x7a4630, ciano: 0x55f8ea, brasa: 0xff8a2a, verm: 0xe2503c, verm2: 0xa8382c };
const RETO = Math.PI / 2;
function moldura(cor, s = .48, e = .1, canto = K.latao) {
  const p = [], h = s - e / 2, l = 2 * s; for (const a of [-1, 1]) for (const b of [-1, 1]) p.push([G.caixa(l, e, e), cor, 0, a * h, b * h], [G.caixa(e, l, e), cor, a * h, 0, b * h], [G.caixa(e, e, l), cor, a * h, b * h, 0]);
  if (canto) for (const a of [-1, 1]) for (const b of [-1, 1]) for (const c of [-1, 1]) p.push([G.caixa(.15, .15, .15), canto, a * (s - .055), b * (s - .055), c * (s - .055)]); return p;
}
function dentada(r, n, h, cor, cor2) { const p = [[G.cil(r, r, h, 14), cor], [G.cil(r * .55, r * .55, h * 1.25, 10), cor2], [G.cil(.07, .07, h * 1.6, 6), K.aco]]; for (let i = 0; i < n; i++) { const a = i / n * Math.PI * 2; p.push([G.caixa(r * .34, h * .9, r * .34), cor, Math.cos(a) * r * 1.07, 0, Math.sin(a) * r * 1.07, 0, -a]); } return p; }
const rebites = (pos, cor = K.latao) => pos.map(([x, y, z]) => [G.ico(.05, 0), cor, x, y, z]);

/** fixo: parado. gira: [geometria, eixo, posição, velocidade]. anda: avança para a frente com `ext`. luz: aceso. */
const FEITIO = {
  fornalha: () => {
    const p = [[G.caixa(1, .38, 1), K.escuro, 0, -.31, 0], [G.caixa(1.04, .08, 1.04), K.latao2, 0, -.11, 0], [G.cil(.42, .45, .44, 12), K.cobre, 0, .1, 0], [G.tor(.43, .04, 5, 14), K.latao, 0, .03, 0, RETO], [G.tor(.42, .04, 5, 14), K.latao, 0, .23, 0, RETO], [G.cil(.22, .42, .15, 12), K.cobre2, 0, .38, 0], [G.cil(.14, .17, .08, 8), K.latao, 0, .46, 0]], luz = [];
    for (let i = 0; i < 4; i++) { const a = i * RETO, s = Math.sin(a), c = Math.cos(a); p.push([G.caixa(.56, .29, .06), K.tinta, s * .49, -.31, c * .49, 0, a]); for (const x of [-.16, 0, .16]) luz.push([G.caixa(.1, .17, .04), K.brasa, s * .52 + c * x, -.31, c * .52 - s * x, 0, a]); }
    return { fixo: p, luz, chamine: [[G.cil(.11, .13, .36, 8), K.escuro, 0, .6, 0], [G.cil(.16, .13, .1, 8), K.latao, 0, .8, 0]] };
  },
  bloco: () => ({ fixo: [[G.caixa(.86, .86, .86), K.madeira], ...[-.2, .2].flatMap(v => [[G.caixa(.88, .03, .88), K.madeira2, 0, v, 0], [G.caixa(.03, .88, .88), K.madeira2, v, 0, 0]]), ...moldura(K.ferro, .49, .12)] }),
  placa: () => ({ fixo: [[G.caixa(.5, .5, .5), K.escuro, 0, 0, .2], [G.caixa(1.08, 1.06, .16), K.aco, 0, 0, -.28], [G.caixa(1.12, .14, .2), K.latao2, 0, .47, -.3], [G.caixa(1.12, .14, .2), K.latao2, 0, -.47, -.3], [G.caixa(.16, .8, .06), K.ferro, .28, 0, -.39], [G.caixa(.16, .8, .06), K.ferro, -.28, 0, -.39], ...rebites([[-.46, .3, -.38], [.46, .3, -.38], [-.46, -.3, -.38], [.46, -.3, -.38], [0, .3, -.38], [0, -.3, -.38]])] }),
  cabeca: () => ({ fixo: [[G.cil(.44, .48, .2, 12), K.escuro, 0, -.4, 0], [G.tor(.42, .05, 5, 16), K.latao, 0, -.29, 0, RETO], [G.caixa(.84, .56, .8), K.navy, 0, .04, 0], [G.caixa(.9, .12, .86), K.latao2, 0, .33, 0], [G.caixa(.74, .3, .06), K.tinta, 0, .06, -.41], [G.caixa(.5, .1, .1), K.ferro, 0, -.2, -.4], [G.cil(.1, .1, .1, 8), K.latao, .46, .05, 0, 0, 0, RETO], [G.cil(.1, .1, .1, 8), K.latao, -.46, .05, 0, 0, 0, RETO], [G.cil(.3, .34, .14, 10), K.escuro, 0, .43, 0]], luz: [[G.caixa(.2, .13, .05), K.ciano, -.18, .08, -.44], [G.caixa(.2, .13, .05), K.ciano, .18, .08, -.44]] }),
  rotor: () => ({ fixo: [[G.cil(.46, .5, .24, 12), K.escuro, 0, -.38, 0], [G.tor(.45, .05, 5, 16), K.latao, 0, -.25, 0, RETO], ...dentada(.36, 11, .16, K.latao, K.cobre2).map(([a, c, x = 0, y = 0, z = 0, ...r]) => [a, c, x, y - .1, z, ...r]), [G.cil(.17, .2, .5, 8), K.aco, 0, .18, 0], [G.cil(.32, .32, .12, 10), K.latao2, 0, .42, 0]] }),
  roda: () => {
    const p = [[G.cil(.58, .58, .32, 14), K.tinta, 0, 0, 0, 0, 0, RETO], [G.cil(.44, .44, .36, 12), K.madeira, 0, 0, 0, 0, 0, RETO], [G.cil(.15, .15, .5, 8), K.latao, 0, 0, 0, 0, 0, RETO]]; for (let i = 0; i < 4; i++) p.push([G.caixa(.39, .84, .09), K.latao2, 0, 0, 0, i * Math.PI / 4]); for (let i = 0; i < 12; i++) { const a = i / 12 * 6.283; p.push([G.caixa(.34, .1, .12), K.escuro, 0, Math.cos(a) * .58, Math.sin(a) * .58, -a]); }
    return { fixo: [[G.cil(.08, .08, 1, 6), K.aco, 0, 0, 0, 0, 0, RETO]], gira: [[p, 'x', [0, 0, 0], -1]] };
  },
  rojao: () => ({ fixo: [[G.cil(.3, .3, .66, 12), K.verm, 0, 0, .12, RETO], [G.cone(.3, .34, 12), K.latao, 0, 0, .6, RETO], [G.tor(.31, .05, 5, 14), K.latao, 0, 0, .3], [G.tor(.31, .05, 5, 14), K.latao, 0, 0, -.12], [G.cil(.38, .2, .26, 12), K.escuro, 0, 0, -.34, -RETO], [G.cil(.3, .3, .02, 12), K.brasa, 0, 0, -.475, RETO], ...[0, 1, 2, 3].map(i => [G.caixa(.05, .34, .36), K.verm2, Math.cos(i * RETO + .78) * .38, Math.sin(i * RETO + .78) * .38, .02, 0, 0, i * RETO + .78 - RETO])] }),
  serra: () => {
    const p = [[G.cil(.56, .56, .06, 18), K.aco], [G.cil(.3, .3, .1, 12), K.ferro], [G.cil(.13, .13, .2, 6), K.latao]]; for (let i = 0; i < 12; i++) { const a = i / 12 * 6.283; p.push([G.cone(.13, .26, 3), i % 2 ? K.aco : 0xe9f1ff, Math.cos(a) * .62, 0, Math.sin(a) * .62, RETO, 0, -a - .9, [1, 1, .35]]); }
    return { fixo: [[G.caixa(.62, .62, .4), K.navy, 0, 0, .28], [G.caixa(.7, .14, .5), K.verm, 0, .26, .24], [G.caixa(.7, .14, .5), K.verm, 0, -.26, .24], [G.caixa(.22, .34, .5), K.ferro, 0, 0, -.05]], gira: [[p, 'y', [0, 0, -.42], 24]] };
  },
  espinhos: () => ({ fixo: [[G.caixa(.7, .7, .4), K.escuro, 0, 0, .28], [G.caixa(1, 1, .14), K.ferro, 0, 0, .02], ...[[-.28, .28], [.28, .28], [0, 0], [-.28, -.28], [.28, -.28]].flatMap(([x, y]) => [[G.cone(.15, .62, 6), K.aco, x, y, -.34, -RETO], [G.cil(.18, .18, .08, 6), K.latao2, x, y, -.06, RETO]])] }),
  punho: () => ({ fixo: [...moldura(K.escuro, .46, .12), [G.caixa(.76, .76, .5), K.navy, 0, 0, .16], [G.cil(.27, .27, .3, 10), K.cobre, 0, 0, -.12, RETO], [G.tor(.27, .05, 5, 12), K.latao, 0, 0, -.27]], anda: [[G.cil(.1, .1, 1.1, 8), K.aco, 0, 0, .2, RETO], [G.caixa(.72, .62, .4), K.verm, 0, 0, -.42], [G.caixa(.78, .12, .3), K.latao, 0, .34, -.4], [G.caixa(.2, .3, .3), K.verm2, .42, -.05, -.36], ...[-.25, 0, .25].map(x => [G.caixa(.2, .5, .14), K.verm2, x, 0, -.64])] }),
  mola: () => ({ fixo: [[G.caixa(.92, .92, .18), K.escuro, 0, 0, .38], ...rebites([[-.36, .36, .28], [.36, .36, .28], [-.36, -.36, .28], [.36, -.36, .28]])], espiral: [...[0, 1, 2, 3, 4].map(i => [G.tor(.28, .055, 5, 12), i % 2 ? K.aco : K.ferro, 0, 0, .24 - i * .11, .12])], anda: [[G.caixa(.96, .96, .12), K.verm, 0, 0, -.34], [G.caixa(.6, .6, .06), K.latao, 0, 0, -.41], [G.cone(.18, .02, 4), K.verm, 0, 0, -.45, -RETO]] }),
  repetidora: () => ({ fixo: [[G.caixa(.6, .3, .7), K.escuro, 0, -.3, .06], [G.caixa(.5, .4, .72), K.navy, 0, .02, .08], [G.cil(.26, .26, .3, 10), K.latao2, 0, .3, .16, 0, 0, RETO], ...[-.13, .13].flatMap(x => [[G.cil(.09, .1, .8, 8), K.ferro, x, .04, -.42, RETO], [G.tor(.1, .04, 5, 10), K.latao, x, .04, -.78]])] }),
  canhao: () => ({ fixo: [[G.cil(.4, .47, .26, 10), K.escuro, 0, -.36, 0], [G.caixa(.16, .5, .42), K.navy, .3, -.08, .04], [G.caixa(.16, .5, .42), K.navy, -.3, -.08, .04], [G.ico(.31, 1), K.cobre, 0, .08, .16], [G.cil(.22, .29, .95, 12), K.cobre, 0, .1, -.3, -RETO], [G.tor(.24, .07, 6, 14), K.latao, 0, .1, -.76], [G.tor(.29, .05, 6, 14), K.latao, 0, .1, -.1], [G.cil(.17, .17, .02, 10), K.tinta, 0, .1, -.79, RETO], [G.cil(.04, .04, .22, 5), K.latao, 0, .4, .26, .4]] }),
  emissor: () => ({ fixo: [[G.caixa(.66, .66, .5), K.escuro, 0, 0, .24], [G.ico(.36, 1), K.verm, 0, .05, .02], [G.caixa(.5, .2, .56), K.verm, 0, .18, -.28], [G.caixa(.44, .13, .46), K.verm2, 0, -.18, -.22, .18], [G.caixa(.54, .07, .5), K.latao, 0, .3, -.24], ...[-1, 1].flatMap(s => [[G.cone(.1, .46, 5), K.latao, s * .24, .42, .14, .9], [G.cone(.05, .16, 4), 0xfff2d8, s * .17, .04, -.5, Math.PI], [G.ico(.07, 0), K.ciano, s * .24, .3, -.18]])], luz: [[G.cil(.15, .15, .08, 10), K.brasa, 0, -.02, -.3, RETO]] }),
  bobina: () => ({ fixo: [[G.cil(.42, .48, .2, 10), K.escuro, 0, -.4, 0], [G.cil(.14, .18, .7, 8), K.navy, 0, 0, 0], ...[0, 1, 2, 3].map(i => [G.tor(.3 - i * .045, .055, 6, 14), i % 2 ? K.latao : K.cobre, 0, -.24 + i * .16, 0, RETO]), [G.tor(.24, .07, 6, 14), K.aco, 0, .42, 0, RETO]], luz: [[G.ico(.2, 1), 0x9ff6ff, 0, .5, 0]] }),
  ventilador: () => { const p = [[G.cil(.1, .13, .18, 8), K.latao, 0, 0, 0, RETO]]; for (let i = 0; i < 4; i++) { const a = i * RETO + .4; p.push([G.caixa(.34, .22, .03), K.aco, Math.cos(a) * .22, Math.sin(a) * .22, 0, .5, 0, a]); } return { fixo: [...moldura(K.ferro, .49, .1), [G.caixa(.8, .8, .3), K.navy, 0, 0, .28], [G.tor(.41, .06, 6, 18), K.latao, 0, 0, -.42], [G.caixa(.8, .03, .03), K.escuro, 0, .13, -.46], [G.caixa(.8, .03, .03), K.escuro, 0, -.13, -.46]], gira: [[p, 'z', [0, 0, -.2], 16]] }; },
  ima: () => ({ fixo: [[G.cil(.4, .46, .18, 10), K.escuro, 0, -.4, 0], [G.cil(.12, .12, .2, 6), K.latao, 0, -.26, 0], [new T.TorusGeometry(.32, .13, 6, 12, Math.PI), K.verm, 0, .06, 0, Math.PI], [G.cil(.13, .13, .26, 8), K.verm, .32, .18, 0], [G.cil(.13, .13, .26, 8), K.verm, -.32, .18, 0], [G.cil(.14, .14, .16, 8), 0xf2f6ff, .32, .38, 0], [G.cil(.14, .14, .16, 8), 0xf2f6ff, -.32, .38, 0]] }),
  relicario: () => ({ fixo: [[G.cil(.44, .5, .18, 8), K.escuro, 0, -.41, 0], [G.tor(.44, .05, 5, 16), K.latao, 0, -.31, 0, RETO], [G.cil(.2, .3, .14, 8), K.latao2, 0, -.27, 0], [G.cil(.32, .44, .14, 8), K.escuro, 0, .42, 0], [G.tor(.38, .05, 5, 16), K.latao, 0, .35, 0, RETO], [G.cone(.14, .16, 6), K.latao, 0, .54, 0], ...[0, 1, 2, 3].flatMap(i => { const a = i * RETO + RETO / 2, x = Math.cos(a) * .4, z = Math.sin(a) * .4; return [[G.cil(.045, .045, .7, 6), K.latao2, x, 0, z], [G.ico(.075, 0), K.latao, x, 0, z]]; })], luz: [[G.oct(.25), 0xffffff, 0, .02, 0, 0, 0, 0, [.85, 1.25, .85]]] }),
  barril: () => ({ fixo: [[G.cil(.36, .36, .94, 12), K.verm], [G.cil(.41, .41, .34, 12), K.verm], ...[-.36, -.14, .14, .36].map(y => [G.tor(Math.abs(y) > .2 ? .37 : .42, .04, 5, 14), K.tinta, 0, y, 0, RETO]), ...[0, 1, 2, 3].map(i => [G.caixa(.22, .22, .04), K.latao, Math.sin(i * RETO) * .42, 0, Math.cos(i * RETO) * .42, 0, i * RETO, Math.PI / 4]), [G.cil(.05, .05, .16, 5), K.latao, 0, .52, 0]] }),
};
const FORMA = {};
function forma(tipo) { if (FORMA[tipo]) return FORMA[tipo]; const f = FEITIO[tipo](), o = { gira: (f.gira || []).map(([p, e, l, v]) => [fundeGeo(p), e, l, v]) }; for (const k of ['fixo', 'luz', 'chamine', 'anda', 'espiral']) if (f[k]) o[k] = fundeGeo(f[k]); return (FORMA[tipo] = o); }
const matLuz = new T.MeshBasicMaterial({ vertexColors: true });
const orientar = (o, dir) => { o.rotation.set(dir === 4 ? RETO : 0, dir < 4 ? -dir * RETO : 0, 0); return o; };

/** Peça solta, com tudo que se mexe separado. `mat` pinta de holograma. */
function montarPeca(tipo, dir, { mat, sombra = true, chamine = true, semFixo, base = matCor } = {}) {
  const f = forma(tipo), g = orientar(new T.Group(), dir), u = g.userData = { tipo, gira: [] }, poe = (geo, m = base) => { const o = new T.Mesh(geo, mat || m); o.castShadow = sombra && !mat; o.receiveShadow = !mat; g.add(o); return o; };
  if (!semFixo) { poe(f.fixo); if (f.chamine && chamine) poe(f.chamine); } if (f.luz) { u.luz = poe(f.luz, matLuz.clone()); if (tipo === 'relicario' && !mat) u.luz.material.color.set(0xff98c5); } if (f.espiral) u.espiral = poe(f.espiral); if (f.anda) u.anda = poe(f.anda);
  for (const [geo, eixo, p, vel] of f.gira) { const o = poe(geo); o.position.set(...p); u.gira.push({ o, eixo, vel }); } return g;
}
/** Junta geometrias já prontas numa malha só: menos chamadas de desenho. */
function juntarGeo(lista) {
  let n = 0; for (const [g] of lista) n += g.attributes.position.count; const pos = new Float32Array(n * 3), nor = new Float32Array(n * 3), cor = new Float32Array(n * 3), v = new T.Vector3(), N = new T.Matrix3(); let i = 0;
  for (const [g, M] of lista) { const p = g.attributes.position, q = g.attributes.normal; N.getNormalMatrix(M); cor.set(g.attributes.color.array, i * 3); for (let k = 0; k < p.count; k++, i++) { v.fromBufferAttribute(p, k).applyMatrix4(M).toArray(pos, i * 3); v.fromBufferAttribute(q, k).applyMatrix3(N).normalize().toArray(nor, i * 3); } }
  const g = new T.BufferGeometry(); g.setAttribute('position', new T.BufferAttribute(pos, 3)); g.setAttribute('normal', new T.BufferAttribute(nor, 3)); g.setAttribute('color', new T.BufferAttribute(cor, 3)); return g;
}
/** Máquina inteira em unidades de bloco, com o centro da Fornalha na origem. Cabeças e rotores viram grupos que giram. */
/** Lata amassada e lata quase caindo. `avarias` diz o estado de cada peça machucada, que sai da malha junta para poder tremer. */
const matAmassada = new T.MeshLambertMaterial({ vertexColors: true, flatShading: true, color: 0xa08a80 }), matSolta = new T.MeshLambertMaterial({ vertexColors: true, flatShading: true, color: 0x8a5c50, emissive: 0x5a1404 });
function montarMaquina(p, { mat, sombra = true, junto = false, avarias } = {}) {
  const raiz = new T.Group(), grupos = new Map(), pecas = new Map(), pos = k => new T.Vector3(...ler(k)), dono = k => (GIRAM.includes(p[k][0]) ? k : giraCom(p, k)), lotes = new Map();
  const grupo = g => { if (!g) return { g: raiz, o: new T.Vector3() }; if (grupos.has(g)) return grupos.get(g); const pai = grupo(giraCom(p, g)), q = new T.Group(), o = pos(g); q.position.copy(o).sub(pai.o); pai.g.add(q); const r = { g: q, o }; grupos.set(g, r); return r; };
  for (const k in p) {
    const [tipo, dir] = p[k], D = grupo(dono(k)), chamine = !p[passo3(k, 4)], est = avarias ? avarias.get(k) || 0 : 0, m = montarPeca(tipo, dir, { mat, sombra, chamine, semFixo: junto && !est, base: est === 2 ? matSolta : est ? matAmassada : matCor }), l = pos(k).sub(D.o); m.position.copy(l); if (est) { m.rotateZ((k.length % 2 ? 1 : -1) * .07 * est); m.rotateX(.06 * est); m.position.y -= .03 * est; m.userData.pende = est === 2 ? m.position.clone() : null; } D.g.add(m); pecas.set(k, m);
    if (junto && !est) { const L = lotes.get(D.g) || []; m.updateMatrix(); const f = forma(tipo); L.push([f.fixo, m.matrix.clone()]); if (f.chamine && chamine) L.push([f.chamine, m.matrix.clone()]); lotes.set(D.g, L); }
  }
  // Canudo de cristal entre o Relicário e cada arma que ele alimenta: dá para ver o que está ligado.
  if (!mat) for (const k in p) if (p[k][0] === 'relicario') for (const v of ligasDe(p, k)) { const D = grupo(dono(k)), a = pos(k), b = pos(v), o = new T.Mesh(FORMA.elo3 ||= fundeGeo([[G.cil(.11, .11, .34, 6), 0xffffff, 0, 0, 0, RETO], [G.tor(.15, .035, 5, 10), 0xffffff, 0, 0, 0]]), matLuz.clone()); o.material.color.set(0xff98c5); o.position.copy(a).add(b).multiplyScalar(.5).sub(D.o); o.lookAt(o.position.clone().add(b.clone().sub(a))); D.g.add(o); (pecas.get(k).userData.canos ||= []).push(o); }
  for (const [g, L] of lotes) { const o = new T.Mesh(juntarGeo(L), matCor); o.castShadow = sombra; o.receiveShadow = true; o.userData.solta = true; g.add(o); } return { raiz, grupos, pecas };
}

// ---------- inimigos ----------
const olho = (x, y, z, cor = 0xffd25a) => [G.caixa(.12, .08, .04), cor, x, y, z];
const FEITIO_MOB = {
  automato: () => ({ baixo: [[G.caixa(.16, .24, .2), K.tinta, -.13, .12, 0], [G.caixa(.16, .24, .2), K.tinta, .13, .12, 0], [G.caixa(.5, .18, .4), 0x8e3f30, 0, .31, 0], [G.caixa(.54, .08, .44), K.latao2, 0, .26, 0]], cima: [[G.caixa(.5, .3, .4), 0xb4543f, 0, .52, 0], [G.cil(.12, .12, .05, 8), K.latao, 0, .5, -.21, RETO], [G.cil(.08, .08, .06, 8), K.brasa, 0, .5, -.215, RETO], [G.caixa(.42, .32, .38), K.ferro, 0, .84, 0], olho(-.1, .86, -.2), olho(.1, .86, -.2), [G.cil(.05, .07, .16, 6), K.escuro, .1, 1.08, .05], [G.caixa(.13, .38, .15), 0x8e3f30, -.34, .48, -.06, .5], [G.caixa(.13, .38, .15), 0x8e3f30, .34, .48, -.06, .5], [G.ico(.12), K.ferro, -.34, .3, -.18], [G.ico(.12), K.ferro, .34, .3, -.18]] }),
  bomba: () => ({ baixo: [[G.caixa(.16, .24, .2), K.tinta, -.13, .12, 0], [G.caixa(.16, .24, .2), K.tinta, .13, .12, 0], [G.caixa(.44, .16, .36), 0x5a2a22, 0, .31, 0]], cima: [[G.cil(.3, .3, .62, 10), K.verm, 0, .7, 0], ...[.44, .7, .96].map(y => [G.tor(.31, .035, 5, 12), K.tinta, 0, y, 0, RETO]), [G.caixa(.34, .13, .06), K.tinta, 0, .82, -.29], olho(-.08, .82, -.32, 0xffe07a), olho(.08, .82, -.32, 0xffe07a), [G.caixa(.2, .2, .04), K.latao, 0, .57, -.3, 0, 0, Math.PI / 4], [G.cil(.035, .035, .24, 5), K.madeira, .04, 1.1, 0, .3], [G.ico(.09, 0), K.brasa, .04, 1.24, -.04], [G.caixa(.1, .34, .12), 0x5a2a22, -.36, .62, -.1, 1.1], [G.caixa(.1, .34, .12), 0x5a2a22, .36, .62, -.1, 1.1]] }),
  escudeiro: () => ({ baixo: [[G.caixa(.2, .26, .24), K.tinta, -.15, .13, 0], [G.caixa(.2, .26, .24), K.tinta, .15, .13, 0], [G.caixa(.58, .2, .46), 0x2d5a86, 0, .35, 0], [G.caixa(.62, .08, .5), K.latao, 0, .28, 0]], cima: [[G.caixa(.6, .34, .46), 0x3f78ad, 0, .6, 0], [G.cil(.25, .28, .3, 8), K.aco, 0, .94, 0], [G.cone(.27, .2, 8), K.ferro, 0, 1.18, 0], [G.caixa(.34, .07, .06), K.tinta, 0, .95, -.25], olho(0, .95, -.27, 0xff8a4a), [G.cone(.06, .26, 5), K.verm, 0, 1.34, .04, .3], [G.ico(.15), K.latao, -.37, .7, 0], [G.ico(.15), K.latao, .37, .7, 0], [G.cil(.03, .03, .8, 5), K.madeira2, .42, .62, -.1, .5], [G.cone(.08, .24, 4), K.aco, .42, .98, -.3, .5 - Math.PI / 2 * .6]], escudo: [[G.caixa(.78, .86, .09), 0x2d5a86, 0, 0, 0], [G.caixa(.86, .1, .12), K.latao, 0, .42, 0], [G.caixa(.86, .1, .12), K.latao, 0, -.42, 0], [G.caixa(.1, .86, .12), K.latao, .4, 0, 0], [G.caixa(.1, .86, .12), K.latao, -.4, 0, 0], [G.oct(.18), K.verm, 0, 0, -.06, 0, 0, 0, [1, 1.3, .5]]] }),
  lancador: () => ({ baixo: [[G.cil(.1, .32, .5, 7), 0x5b3a86, 0, .25, 0], [G.cil(.33, .34, .07, 7), K.latao, 0, .05, 0]], cima: [[G.cil(.2, .15, .34, 7), 0x7a52b4, 0, .62, 0], [G.ico(.2, 1), K.ferro, 0, .94, 0], [G.cone(.27, .42, 7), 0x5b3a86, 0, 1.16, .05, .25], olho(-.07, .94, -.19, 0x9ff6ff), olho(.07, .94, -.19, 0x9ff6ff), [G.cil(.12, .15, .62, 8), K.cobre, .3, .7, -.18, RETO + .15], [G.tor(.13, .035, 5, 10), K.latao, .3, .74, -.48], [G.cil(.09, .09, .02, 8), 0xb060ff, .3, .75, -.5, RETO + .15], [G.ico(.1), K.ferro, -.24, .6, -.12]] }),
  vespa: () => ({ baixo: [[G.ico(.18, 1), K.latao, 0, .16, .18, 0, 0, 0, [.8, .8, 1.5]], [G.tor(.13, .035, 5, 10), K.tinta, 0, .16, .12], [G.tor(.11, .035, 5, 10), K.tinta, 0, .15, .26], [G.cone(.05, .26, 5), K.aco, 0, .12, .5, RETO]], cima: [[G.ico(.15, 1), K.cobre, 0, .22, -.08], [G.ico(.14, 1), K.ferro, 0, .24, -.28], [G.ico(.07, 0), K.verm, -.09, .28, -.35], [G.ico(.07, 0), K.verm, .09, .28, -.35], [G.cil(.015, .015, .2, 4), K.tinta, -.06, .4, -.36, -.6], [G.cil(.015, .015, .2, 4), K.tinta, .06, .4, -.36, -.6]], asas: [[G.ico(.2, 0), 0xdff6ff, -.3, 0, 0, 0, 0, 0, [1.5, .1, .7]], [G.ico(.2, 0), 0xdff6ff, .3, 0, 0, 0, 0, 0, [1.5, .1, .7]]] }),
  golem: () => ({ baixo: [[G.caixa(.38, .46, .44), 0x5d6388, -.3, .23, 0, 0, .1], [G.caixa(.38, .46, .44), 0x5d6388, .3, .23, 0, 0, -.1], [G.ico(.5, 1), 0x767c9e, 0, .66, 0, .4, 0, 0, [1.1, .6, .9]]], cima: [[G.ico(.62, 1), 0x868cae, 0, 1.12, 0, .3, .4, 0, [1.12, .85, .9]], [G.ico(.27, 1), 0x9aa0c0, 0, 1.66, -.14], [G.caixa(.34, .07, .06), K.tinta, 0, 1.66, -.39], olho(-.08, 1.66, -.41, 0xff8a2a), olho(.08, 1.66, -.41, 0xff8a2a), [G.ico(.3, 0), 0x767c9e, -.72, 1.34, 0], [G.ico(.3, 0), 0x767c9e, .72, 1.34, 0], [G.cil(.14, .2, .6, 6), 0x868cae, -.78, .95, -.1, .3], [G.cil(.14, .2, .6, 6), 0x868cae, .78, .95, -.1, .3], [G.ico(.28, 0), 0x9aa0c0, -.8, .56, -.22], [G.ico(.28, 0), 0x9aa0c0, .8, .56, -.22], [G.oct(.17), K.brasa, 0, 1.16, -.55, 0, 0, 0, [1, 1.3, .5]], [G.oct(.12), K.ciano, -.3, 1.62, .16, .4], [G.oct(.1), K.ciano, .34, 1.58, .1, 0, 0, .4]] }),
  barril: () => ({ baixo: FEITIO.barril().fixo.map(([g, c, x = 0, y = 0, z = 0, rx = 0, ry = 0, rz = 0]) => [g, c, x * .8, y * .8 + .4, z * .8, rx, ry, rz, .8]), cima: [] }),
};
// A montagem inclui a malha do Blender no próprio HTML, inclusive para abrir offline.
// Decodifica uma vez. Cada rato vivo desenha o chassi e a chave separadamente.
function formaRato() {
  const cores = RATO.cores.map(hex), partes = {}, escala = .46;
  const bytes = s => Uint8Array.from(atob(s), c => c.charCodeAt(0));
  for (const [nome, [pontos, faces]] of Object.entries(RATO.pecas)) {
    const v = new DataView(bytes(pontos).buffer), f = new DataView(bytes(faces).buffer);
    const pos = [], nor = [], cor = [];
    for (let i = 0; i < f.byteLength; i += 2) {
      // Cada vértice ocupa 10 bytes. XYZ em mm, normal e índice da cor.
      const p = f.getUint16(i, true) * 10;
      for (let j = 0; j < 3; j++) {
        pos.push(v.getInt16(p + 2 * j, true) * escala / 1000);
        nor.push(v.getInt8(p + 6 + j) / 127);
      }
      cores[v.getUint8(p + 9)].toArray(cor, cor.length);
    }
    const g = new T.BufferGeometry();
    g.setAttribute('position', new T.Float32BufferAttribute(pos, 3));
    g.setAttribute('normal', new T.Float32BufferAttribute(nor, 3));
    g.setAttribute('color', new T.Float32BufferAttribute(cor, 3));
    partes[nome] = g;
  }
  const { Suspensão, Focinho, Dianteiro, Traseiro, Corda, Rabo } = partes;
  const identidade = new T.Matrix4(), juntar = (...lista) => juntarGeo(lista.map(g => [g, identidade]));
  const baixo = juntar(Suspensão, Dianteiro, Traseiro, Rabo), cima = juntar(Focinho, Corda);
  const chassi = juntar(baixo, Focinho), tudo = juntar(baixo, cima);
  const cacos = Object.values(partes).map(g => {
    g.computeBoundingBox();
    const c = g.boundingBox.getCenter(new T.Vector3());
    return [g.translate(-c.x, -c.y, -c.z), c];
  });
  const [chave, pivo] = cacos.find(([g]) => g === Corda);
  const material = new T.MeshPhongMaterial({ vertexColors: true, shininess: 32, specular: 0x454545 });
  return { tudo, baixo, cima, cacos, chassi, chave, pivo, material };
}

const FORMA_MOB = {};
function formaMob(t) { if (FORMA_MOB[t]) return FORMA_MOB[t];
  if (t === 'rato') return (FORMA_MOB[t] = formaRato());
  const f = FEITIO_MOB[t](), o = { tudo: fundeGeo([...f.baixo, ...f.cima]), baixo: fundeGeo(f.baixo) }; if (f.cima.length) o.cima = fundeGeo(f.cima); for (const k of ['escudo', 'asas']) if (f[k]) o[k] = fundeGeo(f[k]); const L = [...f.baixo, ...f.cima], n = Math.min(7, Math.ceil(L.length / 3)); o.cacos = Array.from({ length: n }, (_, i) => { const g = fundeGeo(L.filter((_, j) => Math.floor(j / 3) === i)); g.computeBoundingBox(); const c = g.boundingBox.getCenter(new T.Vector3()); g.translate(-c.x, -c.y, -c.z); return [g, c]; }).filter(([g]) => g.attributes.position.count); return (FORMA_MOB[t] = o); }
