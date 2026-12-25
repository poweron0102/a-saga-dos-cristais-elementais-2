// Roda magias e máquinas nas regras aprovadas dos protótipos e grava o resultado
// em src/game/rules/casos.ron. Os testes em Rust refazem cada caso e comparam.
// Uso: node tools/casos.mjs
import { readFileSync, writeFileSync } from 'node:fs';
import vm from 'node:vm';

const raiz = new URL('../', import.meta.url);
const le = f => readFileSync(new URL(f, raiz), 'utf8').replace(/if \(typeof module[\s\S]*$/, '');
const cx = vm.createContext({ Math, Object, Set, Map, Infinity, module: undefined });
const bancos = `Object.assign(PARTES, {
  piloto: { grupo: 'move', nome: 'Banco piloto', carga: 1, vida: 70, massa: .4, banco: true },
  carona: { grupo: 'move', nome: 'Banco carona', carga: 1, vida: 70, massa: .4, banco: true } });`;
vm.runInContext(`${le('prototipos/magia/src/magia.js')}\n${le('prototipos/arsenal/src/maquina.js')}\n${bancos}
  globalThis.R = { PECAS, MODELOS, compilar, prever, casas, PARTES, prender, soltar3, virar, lerMaquina, novoProjeto, fornalhaExposta, PROJETOS };`, cx);
const { R } = cx;

let semente = 20261225;
const sorte = () => { semente = (semente * 1664525 + 1013904223) % 4294967296; return semente / 4294967296; };
const um = l => l[Math.floor(sorte() * l.length)];
const S = JSON.stringify;
const chave = k => `(${k})`;
const lista = l => `[${[...l].join(', ')}]`;

const galho = n => `${n.forma}:${n.efeito}:${n.nivel}{${[...n.glifos].sort().join(',')}}(${n.elos.map(e => `${e.tipo}>${galho(e.filho)}`).join(' ')})`;
const casas = R.casas(2).filter(k => k !== '0,0');
const magias = R.MODELOS.map(m => m.pecas);
for (let i = 0; i < 260; i++) {
  const p = {}, n = 2 + Math.floor(sorte() * 8);
  if (sorte() < .85) p[um(R.casas(1).filter(k => k !== '0,0'))] = um(Object.keys(R.PECAS).filter(k => R.PECAS[k].tipo === 'forma'));
  for (let j = 0; j < n; j++) p[um(casas)] ??= um(Object.keys(R.PECAS));
  magias.push(p);
}
const M = magias.map(p => {
  const c = R.compilar(p), livre = casas.filter(k => !p[k]), k = um(livre), id = um(Object.keys(R.PECAS)), v = R.prever(p, k, id);
  return `(pieces: ${lista(Object.entries(p).map(([k, id]) => `(${chave(k)}, ${S(id)})`))}, valid: ${c.valido}, mana: ${c.mana}, name: ${S(c.nome)}, tree: ${lista(c.raizes.map(n => S(galho(n))))}, `
    + `notes: ${lista([...c.problemas, ...c.avisos].map(x => S(x.texto)).sort())}, next: (${chave(k)}, ${S(id)}), good: ${!v.ruim && !v.neutro}, says: ${S(v.texto)})`;
});

const estado = p => lista(Object.entries(p).map(([k, b]) => `(${chave(k)}, ${S(b[0])}, ${b[1]})`));
const O = [];
for (let i = 0; i < 160; i++) {
  let p = R.novoProjeto(); const passos = [];
  for (let j = 0; j < 14; j++) {
    const ks = Object.keys(p), k = um(ks);
    if (sorte() < .12) { p = R.soltar3(p, k); passos.push(`Take(${chave(k)}, ${estado(p)})`); continue; }
    if (sorte() < .1) { const q = R.virar(p, k); if (q) p = q; passos.push(`Turn(${chave(k)}, ${estado(p)})`); continue; }
    const d = Math.floor(sorte() * 6), t = um(Object.keys(R.PARTES).filter(t => t !== 'fornalha' && !R.PARTES[t].banco)), r = R.prender(p, k, d, t);
    if (r.p) p = r.p;
    passos.push(`Put(${chave(k)}, ${d}, ${S(t)}, ${S(r.erro || '')}, ${estado(p)})`);
  }
  const l = R.lerMaquina(p);
  O.push(`(steps: ${lista(passos)}, charge: ${l.carga}, mass: ${l.massa.toFixed(4)}, hp: ${l.vida}.0, speed: ${l.vel.toFixed(4)}, exposed: ${R.fornalhaExposta(p)})`);
}
writeFileSync(new URL('src/game/rules/casos.ron', raiz), `// Gerado por tools/casos.mjs. Não edite.\n(\n  spells: [\n    ${M.join(',\n    ')}\n  ],\n  builds: [\n    ${O.join(',\n    ')}\n  ],\n)\n`);
console.log(M.length, 'magias e', O.length, 'máquinas');
