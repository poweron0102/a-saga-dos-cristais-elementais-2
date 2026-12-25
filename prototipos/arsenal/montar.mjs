// Junta tudo num arquivo só: node prototipos/arsenal/montar.mjs
// Magia, mundo, desenho e Grimório vêm de ../magia, sem mudar nada lá. Os sons são os do jogo.
import fs from 'fs';
const aqui = new URL('.', import.meta.url).pathname, magia = aqui + '../magia/', sfx = aqui + '../../assets/sfx/', le = f => fs.readFileSync(f, 'utf8');
const tipo = { webp: 'image/webp', woff2: 'font/woff2' }, uri = f => `data:${tipo[f.split('.').pop()]};base64,${fs.readFileSync(magia + 'assets/' + f).toString('base64')}`;
const imagens = Object.fromEntries(fs.readdirSync(magia + 'assets').filter(f => f.endsWith('.webp')).map(f => [f, uri(f)]));
const sons = Object.fromEntries(['metal', 'impacto', 'explosao', 'gelo', 'prisma', 'queda', 'runa', 'vapor', 'vento', 'dano', 'esquiva', 'aviso', 'confirmar', 'fragmento', 'vitoria', 'rugido'].map(n => [n, fs.readFileSync(sfx + n + '.ogg').toString('base64')]));
const corta = (t, marca) => { const i = t.indexOf(marca); if (i < 0) throw Error('O protótipo da magia mudou: falta "' + marca + '"'); return t.slice(0, i); };
const grimorio = le(magia + 'src/modelo.html').match(/<section id="grimorio">[\s\S]*?<\/section>/)[0].replace('<section id="grimorio">', '<section id="grimorio" hidden>');
// A Oficina usa os estilos do Grimório: cada id ganha um gêmeo com O no fim.
const estilo = le(magia + 'src/estilo.css').replace(/%%(.+?\.woff2)%%/g, (_, f) => uri(f)).replace(/#(paleta|centro|tira|leitura|bancada|ficha|passos|cenario|modelos)\b/g, ':is(#$1, #$1O)');
const partes = {
  estilo: estilo + le(aqui + 'src/extra.css'), grimorio, 'three.min.js': le(magia + 'assets/three.min.js').replace(/^console\.warn\('.*?'\),/, 'void 0,'), arquivos: JSON.stringify(imagens), sons: JSON.stringify(sons),
  codigo: [le(magia + 'src/magia.js'), le(magia + 'src/mundo.js'), le(magia + 'src/vista.js'), corta(le(magia + 'src/tela.js'), '// ---------- sala ----------'), ...['maquina', 'batalha', 'encanto', 'rato', 'pecas3d', 'vista-arena', 'montagem', 'sala'].map(f => le(aqui + `src/${f}.js`))].join('\n'),
};
fs.writeFileSync(aqui + 'arsenal.html', le(aqui + 'src/modelo.html').replace(/%%(.+?)%%/g, (_, k) => partes[k]));
console.log('arsenal.html', (fs.statSync(aqui + 'arsenal.html').size / 1e6).toFixed(2), 'MB');
