// Junta tudo num arquivo só: node prototipos/oficina/montar.mjs
// Magia, mundo, desenho e Grimório vêm de ../magia sem mudar nada lá.
import fs from 'fs';
const aqui = new URL('.', import.meta.url).pathname, magia = aqui + '../magia/', le = f => fs.readFileSync(f, 'utf8');
const tipo = { webp: 'image/webp', woff2: 'font/woff2' };
const uri = f => `data:${tipo[f.split('.').pop()]};base64,${fs.readFileSync(magia + 'assets/' + f).toString('base64')}`;
const imagens = Object.fromEntries(fs.readdirSync(magia + 'assets').filter(f => f.endsWith('.webp')).map(f => [f, uri(f)]));
const corta = (t, marca) => { const i = t.indexOf(marca); if (i < 0) throw Error('O protótipo da magia mudou: falta "' + marca + '"'); return t.slice(0, i); };
const grimorio = le(magia + 'src/modelo.html').match(/<section id="grimorio">[\s\S]*?<\/section>/)[0].replace('<section id="grimorio">', '<section id="grimorio" hidden>');
// A Oficina usa os mesmos estilos do Grimório: cada id ganha um gêmeo com O no fim.
const estilo = le(magia + 'src/estilo.css').replace(/%%(.+?\.woff2)%%/g, (_, f) => uri(f)).replace(/#(paleta|centro|fase|tira|leitura|bancada|ficha|mana|passos|cenario|modelos)\b/g, ':is(#$1, #$1O)');
const partes = {
  estilo: estilo + le(aqui + 'src/extra.css'), grimorio,
  'three.min.js': le(magia + 'assets/three.min.js').replace(/^console\.warn\('.*?'\),/, 'void 0,'),
  arquivos: JSON.stringify(imagens),
  codigo: [le(magia + 'src/magia.js'), le(magia + 'src/mundo.js'), le(magia + 'src/vista.js'), corta(le(magia + 'src/tela.js'), '// ---------- sala ----------'), ...['obra', 'canteiro', 'pecas3d', 'vista-obra', 'oficina', 'canteiro-tela'].map(f => le(aqui + `src/${f}.js`))].join('\n'),
};
fs.writeFileSync(aqui + 'oficina.html', le(aqui + 'src/modelo.html').replace(/%%(.+?)%%/g, (_, k) => partes[k]));
console.log('oficina.html', (fs.statSync(aqui + 'oficina.html').size / 1e6).toFixed(2), 'MB');
