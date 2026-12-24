// Junta src/ e assets/ num único arquivo: node prototipos/magia/montar.mjs
import fs from 'fs';
const aqui = new URL('.', import.meta.url).pathname, le = f => fs.readFileSync(aqui + f, 'utf8');
const tipo = { webp: 'image/webp', woff2: 'font/woff2' };
const uri = f => `data:${tipo[f.split('.').pop()]};base64,${fs.readFileSync(aqui + 'assets/' + f).toString('base64')}`;
const imagens = Object.fromEntries(fs.readdirSync(aqui + 'assets').filter(f => f.endsWith('.webp')).map(f => [f, uri(f)]));
const partes = {
  estilo: le('src/estilo.css').replace(/%%(.+?\.woff2)%%/g, (_, f) => uri(f)),
  'three.min.js': le('assets/three.min.js').replace(/^console\.warn\('.*?'\),/, 'void 0,'),
  arquivos: JSON.stringify(imagens),
  codigo: ['magia', 'mundo', 'vista', 'tela'].map(f => le(`src/${f}.js`)).join('\n'),
};
fs.writeFileSync(aqui + 'grimorio.html', le('src/modelo.html').replace(/%%(.+?)%%/g, (_, k) => partes[k]));
console.log('grimorio.html', (fs.statSync(aqui + 'grimorio.html').size / 1e6).toFixed(2), 'MB');
