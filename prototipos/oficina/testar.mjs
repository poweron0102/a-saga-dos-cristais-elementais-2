// Prova que cada obstáculo da sala tem mais de uma saída: node prototipos/oficina/testar.mjs
import fs from 'fs'; import assert from 'assert';
const aqui = new URL('.', import.meta.url).pathname, le = f => fs.readFileSync(aqui + f, 'utf8');
const m = {}; new Function('module', ['../magia/src/magia.js', '../magia/src/mundo.js', 'src/obra.js', 'src/canteiro.js'].map(le).join('\n') + '\nObject.assign(module.exports, { compilar });')(m);
const { Canteiro, OBRA_SALA, PROJETOS, lerObra, ligar, porBloco, fluxo, compilar } = Object.assign(m, m.exports);
const proj = n => lerObra(PROJETOS.find(p => p.nome === n).p);
const novo = (n, i, j, k = 0) => { const w = new Canteiro(OBRA_SALA); const r = n ? w.implantar(proj(n), i, j, k) : {}; assert(!r.erro, `${n}: ${r.erro}`); return Object.assign(w, { o: r.obra }); };
const roda = (w, s, cada) => { for (let t = 0; t < s; t += 1 / 60) { w.passo(1 / 60); cada && cada(t); } return w; };
const prova = (nome, f) => { f(); console.log('ok ', nome); };

prova('modelos prontos são válidos', () => { for (const p of PROJETOS) { const o = lerObra(p.p); assert(o.valido, p.nome + JSON.stringify(o.problemas)); assert(!o.avisos.some(a => /sem (vapor|giro)|tampada/.test(a.texto)), p.nome + JSON.stringify(o.avisos)); } });
prova('ligação: vapor não entra em peça de giro, curva vira engrenagem', () => {
  let p = porBloco(porBloco({ blocos: {}, fios: {} }, '1,0,1', 'fornalha'), '1,0,0', 'ventilador');
  assert(/Motor/.test(ligar(p, '1,0,1', '1,0,0').erro));
  p = porBloco(porBloco({ blocos: {}, fios: {} }, '0,0,2', 'motor'), '1,0,0', 'broca');
  for (const [a, b] of [['0,0,2', '0,0,1'], ['0,0,1', '1,0,1'], ['1,0,1', '1,0,0']]) { const r = ligar(p, a, b); assert(r.p, r.erro); p = r.p; }
  assert.equal(p.blocos['0,0,1'][0], 'engrenagem'); assert.equal(p.blocos['1,0,1'][0], 'engrenagem');
});
prova('energia: divide, dobra com fogo, frasco tempera só o que vem depois', () => {
  const d = proj('Dragão'), f = fluxo(d); assert.equal(f.pede, 6); assert(Math.abs(f.r['1,0,0'].forca - 4 / 6) < .01);
  assert(fluxo(d, { vapor: 8, turbo: true }).r['1,0,0'].forca > 1.3); assert.equal(fluxo(d, { frascos: { '1,0,1': 'gelo' } }).r['0,0,1'].ef, 'gelo'); assert.equal(fluxo(d, { frascos: { '1,0,1': 'gelo' } }).r['1,0,2'].ef, null);
});
prova('rio: Quebra-gelo com Gelo atravessa sozinho, e sem Gelo para na beira', () => {
  let w = novo('Quebra-gelo', 7, 31); roda(w, 6); assert.equal(Math.min(...w.o.blocos.map(b => b.j)), 29);
  w = novo('Quebra-gelo', 7, 31); w.magiaNaObra(w.at(7, 30), 'gelo'); roda(w, 14); assert(Math.min(...w.o.blocos.map(b => b.j)) < 23 && !w.o.fim);
});
prova('rio: caixotes empurrados pelo Soprador viram passagem', () => { const w = novo('Soprador', 2, 33); roda(w, 9); assert(w.at(2, 27).over && w.at(2, 26).over); });
prova('rio: Aríete empurra caixote', () => { const w = novo('Aríete', 2, 32); roda(w, 6); assert(!w.at(2, 30).caixa); });
prova('rio: Ponte a vapor abre e recolhe na válvula', () => { const w = novo('Ponte a vapor', 6, 30); roda(w, 3); assert(w.at(6, 26).over); w.o.ligada = false; roda(w, 3); assert(!w.at(6, 26).over); });
prova('muralha: Roda do rio abre o portão, congelar o rio fecha, congelar a tomada segura', () => {
  const w = novo('Roda do rio', 10, 20); roda(w, 8); assert(w.aberto);
  w.naCasa(w.at(11, 20), 'gelo'); roda(w, 7); assert(!w.aberto);
  const v = novo('Roda do rio', 10, 20); roda(v, 8); v.naCasa(v.tomada, 'gelo'); v.desmontar(v.o); roda(v, 6); assert(v.aberto); roda(v, 12); assert(!v.aberto);
});
prova('muralha: Tatu fura as três rochas', () => { const w = novo('Tatu', 2, 21); roda(w, 12); assert([16, 17, 18].every(j => w.at(2, j).b === '.')); });
prova('muralha: Carrinho-bomba estoura com três fogos', () => { const w = novo('Carrinho-bomba', 2, 21); roda(w, 2); for (let i = 0; i < 3; i++) { w.magiaNaObra(w.at(w.o.blocos.find(b => b.tipo === 'fornalha').i, w.o.blocos.find(b => b.tipo === 'fornalha').j), 'fogo'); roda(w, .9); } roda(w, 1.5); assert(w.o.fim && w.at(2, 18).b === '.' && w.at(2, 17).b === '.'); });
prova('abismo: Soprador arremessa a dupla para o outro lado', () => { const w = novo('Soprador', 6, 13); for (const h of [w.rudeus, w.mine]) Object.assign(h, { x: 6.5, z: 11.4, sx: 6.5, sz: 11.4 }); roda(w, 3); assert(w.rudeus.z < 7 && w.mine.z < 7, `${w.rudeus.z} ${w.mine.z}`); });
prova('abismo: Ponte a vapor chega ao outro lado', () => { const w = novo('Ponte a vapor', 6, 12); roda(w, 3); assert([7, 8, 9, 10].every(j => w.at(6, j).over)); const r = w.rota({ x: 6.5, z: 12.5 - 2 }, 6.5, 5.5); assert(r.at(-1).j === 5); });
prova('Mine: uma magia de verdade tempera o ventilador', () => {
  const w = novo('Quebra-gelo', 7, 31), gelo = compilar({ '1,0': 'dardo', '0,1': 'agua', '1,-1': 'ar' }); w.o.ligada = false; Object.assign(w.mine, { x: 9.5, z: 30.5 });
  w.conjurar(gelo, w.mine, 7.5, 30.5); roda(w, 1); assert.equal(w.o.blocos.find(b => b.tipo === 'ventilador').inf, 'gelo');
  const onda = compilar({ '1,0': 'onda', '0,1': 'agua', '1,-1': 'ar' }); const v = novo('Quebra-gelo', 7, 31); Object.assign(v.mine, { x: 8.6, z: 31.5 }); v.conjurar(onda, v.mine, 7.5, 31); roda(v, 1.2);
  assert(v.o.blocos.every(b => !b.trava), 'uma magia, um efeito');
});
prova('magia: por trás também tempera, e sem boca o gelo trava', () => {
  const w = novo('Quebra-gelo', 7, 31); w.magiaNaObra(w.at(7, 32), 'gelo'); assert.equal(w.o.blocos.find(b => b.tipo === 'ventilador').inf, 'gelo');
  const v = novo('Ponte a vapor', 6, 30); roda(v, 3); v.magiaNaObra(v.at(6, 30), 'gelo'); v.o.ligada = false; roda(v, 4); assert(v.at(6, 26).over, 'passarela travada aberta'); roda(v, 7); assert(!v.at(6, 26).over);
  const d = novo('Dragão', 6, 30); d.magiaNaObra(d.at(5, 30), 'gelo'); assert.equal(d.o.blocos.find(b => b.tipo === 'frasco').inf, 'gelo');
});
prova('fogo: martelo ajuda e não conta para estourar', () => { const w = novo('Ponte a vapor', 6, 30); roda(w, 1); w.aticar(w.o, 4, true); assert.equal(w.o.calor, 1); w.aticar(w.o, 10); assert.equal(w.o.calor, 1); w.aticar(w.o, 10); assert(!w.o.pavio); w.aticar(w.o, 10); assert(w.o.pavio > 0); });
prova('praça: autômato quebra peça, fornalha perdida derruba tudo', () => { const w = novo('Torre', 6, 4); roda(w, 4); const f = w.o.blocos.find(b => b.tipo === 'fornalha'); w.ferir(f, 999); assert(w.o.fim); });
prova('praça: Torre derruba autômato', () => { const w = novo('Torre', 6, 5); w.acordados = true; roda(w, 25); const n = w.corpos.filter(b => b.auto && b.morto).length; assert(n >= 1, 'mortos ' + n); console.log('    derrubou', n, 'de 5'); });
prova('praça: vento joga autômato no abismo', () => { for (const z of [4.6, 5.6, 6.4]) { const w = novo('Soprador', 6, 2, 2), a = w.corpos.find(b => b.auto); Object.assign(a, { x: 6.5, z }); roda(w, 4); assert(a.morto, 'z ' + z + ' foi a ' + a.z); } });
prova('rio: só a Mine, com Onda de Gelo na beira, abre passagem', () => { const w = novo(); Object.assign(w.mine, { x: 2.5, z: 28.5 }); w.conjurar(compilar({ '1,0': 'onda', '0,1': 'agua', '1,-1': 'ar' }), w.mine, 2.5, 26); roda(w, 1); assert(w.rota(w.mine, 2.5, 24.5).at(-1).j <= 25); });
prova('muralha: Fornalha e Motor também giram a tomada', () => {
  const w = new Canteiro(OBRA_SALA), p = { blocos: { '1,0,0': ['acoplador', 0], '1,0,1': ['motor', 0], '1,0,2': ['fornalha', 0] }, fios: { '1,0,1|1,0,2': 'v', '1,0,0|1,0,1': 'g' } };
  assert(!w.implantar(lerObra(p), 9, 20, 0).erro); roda(w, 8); assert(w.aberto);
});
prova('praça: Dragão com fogo no Frasco e na Fornalha derruba autômato', () => { const w = novo('Dragão', 6, 5); w.acordados = true; roda(w, .5); w.magiaNaObra(w.at(6, 6), 'fogo'); const f = w.o.blocos.find(b => b.tipo === 'frasco'); f.inf = 'fogo'; f.infT = 30; roda(w, 15); const n = w.corpos.filter(b => b.auto && b.morto).length; assert(n >= 1, 'mortos ' + n); });
