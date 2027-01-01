// Junta tudo num arquivo só: node prototipos/carrinho/montar.mjs
// Magia vem de ../magia e a arena de ../arsenal, sem mudar nada lá. Aqui só entra o que é do carrinho.
import fs from 'fs';
const aqui = new URL('.', import.meta.url).pathname, magia = aqui + '../magia/', ars = aqui + '../arsenal/src/', sfx = aqui + '../../assets/sfx/', le = f => fs.readFileSync(f, 'utf8');
const tipo = { webp: 'image/webp', woff2: 'font/woff2' }, uri = f => `data:${tipo[f.split('.').pop()]};base64,${fs.readFileSync(magia + 'assets/' + f).toString('base64')}`;
const imagens = Object.fromEntries(fs.readdirSync(magia + 'assets').filter(f => f.endsWith('.webp')).map(f => [f, uri(f)]));
const sons = Object.fromEntries(['metal', 'impacto', 'explosao', 'gelo', 'prisma', 'queda', 'runa', 'vapor', 'vento', 'dano', 'esquiva', 'aviso', 'confirmar', 'fragmento', 'vitoria', 'rugido'].map(n => [n, fs.readFileSync(sfx + n + '.ogg').toString('base64')]));
const troca = (t, a, b) => { if (!t.includes(a)) throw Error('O arsenal mudou: falta ' + a); return t.replaceAll(a, b); }, corta = (t, marca) => { const i = t.indexOf(marca); if (i < 0) throw Error('Falta "' + marca + '"'); return t.slice(0, i); };
const grimorio = le(magia + 'src/modelo.html').match(/<section id="grimorio">[\s\S]*?<\/section>/)[0].replace('<section id="grimorio">', '<section id="grimorio" hidden>');
const estilo = le(magia + 'src/estilo.css').replace(/%%(.+?\.woff2)%%/g, (_, f) => uri(f)).replace(/#(paleta|centro|tira|leitura|bancada|ficha|passos|cenario|modelos)\b/g, ':is(#$1, #$1O)');
// Projetos e magias daqui ficam guardados à parte dos do arsenal.
const chaves = t => t.replaceAll("'grimorio'))", "'carrinho-livro'))").replaceAll("setItem('grimorio'", "setItem('carrinho-livro'").replaceAll("getItem('grimorio')", "getItem('carrinho-livro')");
let montagem = troca(troca(le(ars + 'montagem.js'), "getItem('arsenal')", "getItem('carrinho')"), "setItem('arsenal'", "setItem('carrinho'");
montagem = troca(montagem, "jogo4(['Bombarda rúnica', 'Punho rúnico', 'Carrossel', 'Muralha móvel'])", "jogo4(['Carro de Serra', 'Carro do Relicário', 'Aríete', 'Cão de caça'])");
// Só magia que continua depois de bater enche o Relicário.
montagem = troca(montagem, 'magiaServe = c => c && c.valido && !soElo(c)', 'magiaServe = c => c && c.valido && !soElo(c) && c.raizes.some(n => n.elos.length)');
// Uma de um nível, para ver que ela se gasta, e três que continuam.
montagem = troca(montagem, "MODELOS[1].pecas, { '1,0': 'sopro', '0,1': 'fogo', '1,-1': 'fogo' }", "{ '1,0': 'dardo', '1,-1': 'ar', '2,-1': 'tocar', '2,-2': 'onda', '1,-2': 'agua' }, { '1,0': 'dardo', '1,1': 'terra', '2,-1': 'tocar', '2,-2': 'onda', '1,-2': 'fogo' }");
montagem = chaves(montagem).replace("{ '1,0': 'muro', '0,1': 'agua', '1,-1': 'ar', '1,1': 'ampliar' }", "{ '1,0': 'onda', '1,1': 'fogo', '2,-1': 'tocar', '2,-2': 'dardo', '1,-2': 'terra' }");
const partes = {
  estilo: estilo + le(ars + 'extra.css'), grimorio, 'three.min.js': le(magia + 'assets/three.min.js').replace(/^console\.warn\('.*?'\),/, 'void 0,'), arquivos: JSON.stringify(imagens), sons: JSON.stringify(sons),
  codigo: [le(magia + 'src/magia.js'), le(magia + 'src/mundo.js'), le(magia + 'src/vista.js'), chaves(corta(le(magia + 'src/tela.js'), '// ---------- sala ----------')), ...['maquina', 'batalha', 'encanto'].map(f => le(ars + f + '.js')), le(aqui + 'src/carrinho.js'), ...['rato', 'pecas3d', 'vista-arena'].map(f => le(ars + f + '.js')), montagem, troca(troca(le(ars + 'sala.js'), '\ncomecar();', ''), 'aperte Z, X, C ou V', 'aperte X, C ou V'), le(aqui + 'src/carrinho-sala.js')].join('\n'),
};
fs.writeFileSync(aqui + 'carrinho.html', le(ars + 'modelo.html').replace('Arsenal jogável', 'Carrinho em campo').replace(/%%(.+?)%%/g, (_, k) => partes[k]));
console.log('carrinho.html', (fs.statSync(aqui + 'carrinho.html').size / 1e6).toFixed(2), 'MB');
