// Junta tudo num arquivo só: node prototipos/hud/montar.mjs
// A batalha, a Oficina e o Grimório vêm de ../arsenal e ../magia, sem mudar nada lá. Aqui só entra a HUD.
import fs from 'fs';
const aqui = new URL('.', import.meta.url).pathname, arsenal = aqui + '../arsenal/', magia = aqui + '../magia/', sfx = aqui + '../../assets/sfx/', le = f => fs.readFileSync(f, 'utf8');
const tipo = { webp: 'image/webp', woff2: 'font/woff2' }, uri = f => `data:${tipo[f.split('.').pop()]};base64,${fs.readFileSync(f).toString('base64')}`;
const webps = pasta => Object.fromEntries(fs.readdirSync(pasta).filter(f => f.endsWith('.webp')).map(f => [f, uri(pasta + f)]));
const sons = Object.fromEntries(['metal', 'impacto', 'explosao', 'gelo', 'prisma', 'queda', 'runa', 'vapor', 'vento', 'dano', 'esquiva', 'aviso', 'confirmar', 'fragmento', 'vitoria', 'rugido'].map(n => [n, fs.readFileSync(sfx + n + '.ogg').toString('base64')]));
const falta = marca => { throw Error(`O protótipo do arsenal mudou: falta "${marca}"`); };
const corta = (t, marca) => { const i = t.lastIndexOf(marca); return i < 0 ? falta(marca) : t.slice(0, i); }, troca = (t, a, b) => (t.includes(a) ? t.replace(a, () => b) : falta(a));
const grimorio = le(magia + 'src/modelo.html').match(/<section id="grimorio">[\s\S]*?<\/section>/)[0].replace('<section id="grimorio">', '<section id="grimorio" hidden>');
const estilo = le(magia + 'src/estilo.css').replace(/%%(.+?\.woff2)%%/g, (_, f) => uri(magia + 'assets/' + f)).replace(/#(paleta|centro|tira|leitura|bancada|ficha|passos|cenario|modelos)\b/g, ':is(#$1, #$1O)');
let pagina = le(arsenal + 'src/modelo.html');
pagina = troca(pagina, '<title>Arsenal jogável</title>', '<title>HUD jogável</title>');
pagina = troca(pagina, '<div id="barra"></div>', '<div id="barra"></div>\n' + le(aqui + 'src/hud.html'));
const partes = {
  estilo: estilo + le(arsenal + 'src/extra.css') + le(aqui + 'src/hud.css'), grimorio, 'three.min.js': le(magia + 'assets/three.min.js').replace(/^console\.warn\('.*?'\),/, 'void 0,'),
  arquivos: JSON.stringify({ ...webps(magia + 'assets/'), ...webps(aqui + 'assets/') }), sons: JSON.stringify(sons),
  codigo: [le(magia + 'src/magia.js'), le(magia + 'src/mundo.js'), le(magia + 'src/vista.js'), corta(le(magia + 'src/tela.js'), '// ---------- sala ----------'), ...['maquina', 'batalha', 'encanto', 'rato', 'pecas3d', 'vista-arena', 'montagem'].map(f => le(arsenal + `src/${f}.js`)), corta(le(arsenal + 'src/sala.js'), 'comecar();'), le(aqui + 'src/hud.js'), le(aqui + 'src/laboratorio.js'), "location.hash ||= 'sala'; comecar();"].join('\n'),
};
fs.writeFileSync(aqui + 'hud.html', pagina.replace(/%%(.+?)%%/g, (_, k) => partes[k]));
console.log('hud.html', (fs.statSync(aqui + 'hud.html').size / 1e6).toFixed(2), 'MB');
