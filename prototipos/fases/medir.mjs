// Mede no motor do arsenal o que as fases podem pedir: node prototipos/fases/medir.mjs
import fs from 'fs';
const base = new URL('../arsenal/', import.meta.url).pathname, le = f => fs.readFileSync(base + f, 'utf8'), m = {};
new Function('module', ['../magia/src/magia.js', '../magia/src/mundo.js', 'src/maquina.js', 'src/batalha.js', 'src/encanto.js'].map(le).join('\n'))(m);
const { Batalha, PROJETOS, prender, novoProjeto, lerMaquina, compilar } = m.exports;
const projeto = n => PROJETOS.find(p => p.nome === n).p;
const roda = (w, s, f) => { for (let t = 0; t < s; t += 1 / 60) { w.passo(1 / 60); w.fx.length = 0; if (f && f(t)) break; } return w; };
const monta = (...ps) => ps.reduce((p, [pai, d, t, dir]) => { const r = prender(p, pai, d, t, dir); if (r.erro) throw Error(`${t}: ${r.erro}`); return r.p; }, novoProjeto());

// Pátio ao sul, faixa de `vao` casas (abismo ou rio) e pátio ao norte.
const sala = (vao, chao = ' ') => { const f = c => `#${c.repeat(9)}#`, L = ['#'.repeat(11), ...Array(12).fill(f('.')), ...Array(vao).fill(f(chao)), ...Array(11).fill(f('.')), '#...r.m...#', f('.'), '#'.repeat(11)], w = new Batalha(L); w.imortal = true; w.beira = 13 + vao; return w; };
const poe = (q, x, z) => Object.assign(q, { x, z, sx: x, sz: z, vx: 0, vz: 0, queda: 0, dx: 0, dz: -1 });
const maior = f => { let r = 0; for (let v = 1; v <= 11; v++) { if (f(v)) r = v; else if (v > r + 2) break; } return r; };
const cruzou = (w, h) => { let caiu = false; roda(w, 3, () => (h.queda > 0 ? (caiu = true) : h.z < 13 && !h.noAr)); return !caiu && h.z < 13; };

console.log('RÉGUA DE VÃOS: o maior que cada coisa atravessa, em casas');
const linha = (nome, n) => console.log('  ' + nome.padEnd(34), n);
linha('Esquiva', maior(v => { const w = sala(v), h = poe(w.rudeus, 5.5, w.beira + .15); h.iz = -1; w.esquivar(h); return cruzou(w, h); }));
const magia = (nome, pecas) => linha(nome, maior(v => { const w = sala(v), h = poe(w.rudeus, 5.5, w.beira + .35); poe(w.mine, 5.5, w.beira + 1.6); w.conjurar(compilar(pecas), w.mine, h.x, h.z); return cruzou(w, h); }));
magia('Dardo de Ar no Rudeus', { '1,0': 'dardo', '0,1': 'ar' }); magia('Dardo de Explosão no Rudeus', { '1,0': 'dardo', '0,1': 'ar', '1,-1': 'fogo' });
magia('Sopro de Ar no Rudeus', { '1,0': 'sopro', '0,1': 'ar' }); magia('Sopro de Ar II, Acelerar', { '1,0': 'sopro', '0,1': 'ar', '1,-1': 'ar', '2,-1': 'acelerar' });
linha('Selo de Ar II, Mine sozinha', maior(v => { const w = sala(v), q = poe(w.mine, 5.5, w.beira + 2); poe(w.rudeus, 2, w.beira + 9); w.conjurar(compilar({ '1,0': 'selo', '0,1': 'ar', '1,-1': 'ar' }), q, 5.5, w.beira + .6); roda(w, .6); q.iz = -1; let caiu = false; roda(w, 3, () => { if (q.noAr) q.iz = 0; return q.queda > 0 ? (caiu = true) : q.z < 13 && !q.noAr; }); return !caiu && q.z < 13; }));
linha('Mola', maior(v => { const w = sala(v), M = w.invocar(monta(['0,0,0', 0, 'mola'], ['0,0,0', 2, 'placa']), 5.5, w.beira + 1.6, 0).m; roda(w, .9); const b = M.blocos.find(q => q.tipo === 'mola'); return cruzou(w, poe(w.rudeus, b.x, Math.min(b.z - .6, w.beira + .9))); }));
linha('Ventilador', maior(v => { const w = sala(v); w.invocar(monta(['0,0,0', 0, 'ventilador', 0], ['0,0,0', 2, 'placa']), 5.5, w.beira + 2.2, 0); roda(w, 1); return cruzou(w, poe(w.rudeus, 5.5, w.beira + .4)); }));
const carro = (p, jato, ar) => maior(v => { const w = sala(v), M = w.invocar(p, 5.5, w.beira + 7, 0).m; roda(w, .9); w.subir(w.rudeus, M); let deu = false; roda(w, 7, () => { if (M.fim || !M.comando) return true; const f = M.z - M.raio - w.beira; if (ar && !deu && f < 1.2) { deu = true; w.temperar(M, 'ar', 0, -1); } Object.assign(M.comando, { dx: 0, dz: -1, jato: jato && f < 2.6 }); return M.z < 12 && M.y > -.05; }); return !M.fim && !!M.comando && M.z < 12.5; });
const carros = PROJETOS.filter(q => lerMaquina(q.p).rodas), entre = L => `${Math.min(...L)} a ${Math.max(...L)}`;
linha('Carro empurrado por magia de Ar', entre(carros.map(q => carro(q.p, false, true)))); linha('Carro com Rojão', entre(carros.filter(q => lerMaquina(q.p).n.rojao).map(q => carro(q.p, true, false))));

console.log('\nRIO: casas seguidas que um lançamento cobre, da margem');
const FRIO = { '0,1': 'agua', '1,-1': 'ar' };
for (const [nome, p] of [['Sopro de Gelo', { '1,0': 'sopro', ...FRIO }], ['Onda de Gelo', { '1,0': 'onda', ...FRIO }], ['Sopro de Raízes', { '1,0': 'sopro', '0,1': 'agua', '1,-1': 'terra' }], ['Sopro de Terra', { '1,0': 'sopro', '0,1': 'terra' }], ['Trilha de magma', { '1,0': 'dardo', '0,1': 'fogo', '1,1': 'terra', '1,-1': 'rastro' }]]) {
  const w = sala(9, '~'), c = compilar(p); poe(w.mine, 5.5, w.beira + .4); w.conjurar(c, w.mine, 5.5, w.beira - 6); let n = 0; roda(w, 1.6, () => { let d = 0; while (d < 9 && [4, 5, 6].some(x => w.andavel(w.at(x, w.beira - 1 - d)))) d++; n = Math.max(n, d); }); console.log('  ' + nome.padEnd(18), `${n} de 9, por ${c.mana} de mana`);
}
{ const w = sala(7, '~'), M = w.invocar(projeto('Tanque dragão'), 5.5, w.beira + 5, 0).m; roda(w, .9); w.subir(w.rudeus, M); w.temperar(M, 'gelo', 0, -1); roda(w, 9, () => { if (M.fim) return true; Object.assign(M.comando, { dx: 0, dz: -1, fogo: true, mira: [5.5, M.z - 4] }); return M.z < 11; }); console.log('  Tanque dragão com Gelo abre a própria ponte em um rio de 7:', !M.fim && M.z < 12 ? 'sim' : 'não'); }
{ const w = sala(7, '~'); for (const c of w.casas) if (c.b === '~') c.over = { tipo: 'gelo', resta: 99, nasceu: 0 }; const L = Array.from({ length: 8 }, (_, i) => Object.assign(w.criarMob('automato', 3 + i * .7, w.beira - 3 - i % 2), { nasce: 0 })); poe(w.rudeus, 5.5, w.beira + 9); roda(w, .5); poe(w.mine, 5.5, w.beira + .6); w.conjurar(compilar({ '1,0': 'onda', '0,1': 'fogo', '1,-1': 'ampliar' }), w.mine, 5.5, w.beira - 3); roda(w, 2.5); console.log(`  Derreter o gelo sob a horda afunda ${L.filter(b => b.morto).length} de ${L.length}`); }

console.log('\nGATILHO com 7 casas: liga', compilar({ '1,0': 'dardo', '0,1': 'tocar', '-1,1': 'onda' }).raizes.reduce((s, r) => s + r.elos.length, 0), 'formas');

console.log('\nPROJETOS PRONTOS que cabem em cada etapa de peças');
const INICIO = ['fornalha', 'bloco', 'roda', 'placa', 'serra', 'cabeca', 'repetidora', 'relicario'], SETOR = { Fogo: ['emissor', 'barril', 'rojao'], Água: ['bobina', 'ima'], Terra: ['punho', 'espinhos', 'canhao'], Ar: ['ventilador', 'mola', 'rotor'] };
const quais = ks => { const S = new Set([...INICIO, ...ks.flatMap(k => SETOR[k])]); return PROJETOS.filter(q => Object.values(q.p).every(b => S.has(b[0]))).map(q => q.nome); };
const ks = Object.keys(SETOR); console.log('  Prólogo:', quais([]).length); for (const k of ks) console.log(`  ${k}:`, quais([k]).join(', ')); console.log('  Dois setores:', entre(ks.flatMap((a, i) => ks.slice(i + 1).map(b => quais([a, b]).length))));
