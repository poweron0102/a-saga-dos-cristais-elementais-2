// Junta tudo num arquivo só: node prototipos/prologo/montar.mjs
// Magia, máquinas, Oficina e HUD vêm dos outros protótipos, que não são alterados.
// O que o prólogo precisa mudar neles está em REMENDOS, e a montagem avisa se um trecho sumir de lá.
import fs from 'fs';
const aqui = new URL('.', import.meta.url).pathname, magia = aqui + '../magia/', arsenal = aqui + '../arsenal/', hud = aqui + '../hud/', jogo = aqui + '../../assets/', le = f => fs.readFileSync(f, 'utf8');
const tipo = { webp: 'image/webp', woff2: 'font/woff2' }, b64 = f => fs.readFileSync(f).toString('base64'), uri = f => `data:${tipo[f.split('.').pop()]};base64,${b64(f)}`;
const webps = pasta => Object.fromEntries(fs.readdirSync(pasta).filter(f => f.endsWith('.webp')).map(f => [f, uri(pasta + f)]));
const SONS = ['metal', 'impacto', 'explosao', 'gelo', 'prisma', 'queda', 'runa', 'vapor', 'vento', 'dano', 'esquiva', 'aviso', 'confirmar', 'fragmento', 'vitoria', 'rugido', 'fala', 'portao', 'janela', 'cura'], MUSICAS = ['aventura', 'combate', 'chefe'];

const falta = (onde, marca) => { throw Error(`O protótipo ${onde} mudou: falta "${marca.slice(0, 80)}"`); };
const corta = (onde, t, marca) => { const i = t.lastIndexOf(marca); return i < 0 ? falta(onde, marca) : t.slice(0, i); };
const remenda = (onde, t) => (REMENDOS[onde] || []).reduce((s, [de, para]) => (s.includes(de) ? s.replace(de, () => para) : falta(onde, de)), t);

const REMENDOS = {
  vista: [
    ["x.b === 'C' || x.b === 'B');", "x.b === 'C' || x.b === 'B' || 'GHD'.includes(x.b));"],
    ["topo(lotes.bloco, c, .85, 0x93a6d0, .5); lados(lotes.tijolo, c, -3.4, .85, 0x7f8fc0, 0x0a1424,", "topo(lotes.bloco, c, .85, cor.topo, .5); lados(lotes.tijolo, c, -3.4, .85, cor.lado, cor.fundo,"],
    ["hex(0xa6bfdc).multiplyScalar(v).getHex(), 1 / 3); lados(lotes.tijolo, c, -3.4, 0, 0x7f8fc0, 0x0a1424,", "hex(cor.piso).multiplyScalar(v).getHex(), 1 / 3); lados(lotes.tijolo, c, -3.4, 0, cor.lado, cor.fundo,"],
    ["const lotes = { ornado: [], bloco: [], tijolo: [] };", "const lotes = { ornado: [], bloco: [], tijolo: [] }, cor = { piso: 0xa6bfdc, topo: 0x93a6d0, lado: 0x7f8fc0, fundo: 0x0a1424, ...m.tema };"],
    ["this.cam.position.set(this.alvo.x + Math.sin(this.giro) * 18 + tx, 16 + ty, this.alvo.z + Math.cos(this.giro) * 18); this.cam.lookAt(this.alvo.x + tx, 0, this.alvo.z);\n    const H = this.altura / 2, W = H * w / h; Object.assign(this.cam, { left: -W, right: W, top: H, bottom: -H }); this.cam.updateProjectionMatrix(); this.cam.updateMatrixWorld();", 'this.enquadrar(w, h, tx, ty, dt);'],
  ],
  tela: [
    ['est.livro[est.slot][k] !== p && mudar(', 'est.livro[est.slot][k] !== p && temCristal(k, p) && mudar('],
    ['lista = Object.keys(PECAS);', 'lista = listaMagia();'], ["if (k === 'm') return modelos();", ''],
    ["c.valido ? c.nome : 'Incompleta'", "c.valido ? c.nome : c.raizes.length ? 'Incompleta' : 'Vazia'"], ["c.valido ? '' : 'ruim'", "c.valido || !c.raizes.length ? '' : 'ruim'"],
  ],
  maquina: [["const NUCLEO = '0,0,0', LIMITE_CARGA = 30, CARGA_CAMPO = 60;", "const NUCLEO = '0,0,0'; let LIMITE_CARGA = 30, CARGA_CAMPO = 60;"], ['function recusar(', 'function recusarAntes('], ['of COMBINA_FORMA) if (', 'of COMBINA_FORMA) if (temDe(forma) && '], ['of COMBINA) if (', 'of COMBINA) if (sabeEfeito(ef) && ']],
  'vista-arena': [['if (b.morto) continue; const T0 = MOBS[b.mob];', 'if (b.morto || b.parte) continue; const T0 = MOBS[b.mob];']],
  montagem: [
    ['const abas = () =>', 'const abasAntes = () =>'], ['lista = Object.keys(PARTES).slice(1);', 'lista = listaPecas();'], ["if (k === 'm') return modelosObra();", ''],
    ['Só a Fornalha por enquanto. Abra os Modelos com M se quiser um ponto de partida.', 'Só a Fornalha por enquanto.'], ["b = 'Não há cano nem eixo para ligar. Escolha uma peça e clique em uma face.'", "b = 'Escolha uma peça e clique em uma face.'"], ["t === 'cabeca' ? 'segue o alvo'", "PARTES[t].senta ? PARTES[t].senta : t === 'cabeca' ? 'segue o alvo'"], ['mudarProjeto(v.p, { novas: v.postas }); }', 'mudarProjeto(v.p, { novas: v.postas }); if (of.peca && sobraPeca(of.peca) <= 0) pegarPeca(of.peca); }'], ['const of = { slot: 1,', 'const of = { slot: 0,'],
  ],
  hud: [
    ["{ darDica('pilotar'); aprender('subiu'); }", "aprender('subiu');"],
    ['const DICAS = {', 'const DICAS = { ...PRO.dicas({ tec, rato, acao, ic, ESPACO }),'], ['return Object.assign(H, {', 'return Object.assign(H, { darDica, largarDica, sinal, selo,'],
    ['const k = chaveDaFase();', 'const k = PRO.chave();'], ['agenda = null; tituloDaFase(); }', 'agenda = null; PRO.titulo(); }'], ['ROTEIRO[m.fase].onda !== undefined && sala.mao === null)', 'PRO.ensinaMontar() && sala.mao === null)'],
    ["const R = ROTEIRO[m.fase]; if (H.t > aponta) { if (R.passe) beirada(g, ...pt(PASSES[R.passe][2], PASSES[R.passe][3], PASSES[R.passe][4]), null, '#ffcf7f', true); else if (chave === 'ir') beirada(g, ...pt(13, .5, 10), null, '#ffcf7f', true); }", "PRO.marcadores((x, y, z, cor = '#ffcf7f') => beirada(g, ...pt(x, y, z), null, cor, true), (x, y, z, t, icone) => tecla(g, ...pt(x, y, z), t, icone && ic(icone)));"],
    ['const R = ROTEIRO[m.fase], v = m.vivos(), poucos = R.onda !== undefined && m.leva === ONDAS[R.onda].levas.length - 1 && !m.filaMobs.length', 'const v = m.vivos(), poucos = PRO.ultimaLeva && !m.filaMobs.length'],
    ['function verTudo() {', 'function verTudo() { return PRO.verTudo(el, H, { tec, rato }); } function verTudoAntes() {'],
    ['const o = sala.maqPerto(); if (o && !(o.pane > 0)', "const o = sala.maqPerto(); if (o && m.banco(o, 'piloto') && !(o.pane > 0)"],
    ['const mine = sala.mine, teclasM = mine ?', 'const mine = sala.mine || sala.caronaAtira(), teclasM = mine ?'], ['ass = [mine,', 'ass = [mine, sala.caronaAtira(), PRO.tem.oficina,'],
    ["`; }).join('')}</div>`;\n  }\n  const pisca", "`; }).join('')}</div>`; PRO.vagas(el);\n  }\n  const pisca"],
  ],
};

const grimorio = le(magia + 'src/modelo.html').match(/<section id="grimorio">[\s\S]*?<\/section>/)[0].replace('<section id="grimorio">', '<section id="grimorio" hidden>');
const estilo = le(magia + 'src/estilo.css').replace(/%%(.+?\.woff2)%%/g, (_, f) => uri(magia + 'assets/' + f)).replace(/#(paleta|centro|tira|leitura|bancada|ficha|passos|cenario|modelos)\b/g, ':is(#$1, #$1O)');
let pagina = le(arsenal + 'src/modelo.html').replace('<title>Arsenal jogável</title>', '<title>Prólogo jogável</title>').replace('<div id="barra"></div>', () => '<div id="barra"></div>\n' + le(hud + 'src/hud.html') + le(aqui + 'src/prologo.html'));
const da = (pasta, onde, fim) => { const t = remenda(onde, le(pasta + `src/${onde}.js`)); return fim ? corta(onde, t, fim) : t; };
const codigo = [
  da(magia, 'magia'), da(magia, 'mundo'), da(magia, 'vista'), da(magia, 'tela', '// ---------- sala ----------'), da(arsenal, 'maquina'), da(arsenal, 'batalha'), da(arsenal, 'encanto'), da(arsenal, 'rato'), da(arsenal, 'pecas3d'), da(arsenal, 'vista-arena'), da(arsenal, 'montagem'), da(arsenal, 'sala', 'comecar();'),
  ...['pecas', 'batalha-prologo', 'caldeira', 'vista-prologo', 'diretor'].map(f => le(aqui + `src/${f}.js`)), da(hud, 'hud', '// ---------- encaixe na arena do arsenal ----------'), ...['salas', 'fuga', 'jogo'].map(f => le(aqui + `src/${f}.js`)), 'comecar();',
].join('\n').replace(/(localStorage\.\w+Item\(')/g, '$1prologo-');
const partes = {
  estilo: estilo + le(arsenal + 'src/extra.css') + le(hud + 'src/hud.css') + le(aqui + 'src/prologo.css'), grimorio, 'three.min.js': le(magia + 'assets/three.min.js').replace(/^console\.warn\('.*?'\),/, 'void 0,'),
  arquivos: JSON.stringify({ ...webps(magia + 'assets/'), ...webps(hud + 'assets/'), ...webps(aqui + 'assets/') }),
  sons: JSON.stringify(Object.fromEntries([...SONS.map(n => [n, b64(jogo + `sfx/${n}.ogg`)]), ...MUSICAS.map(n => ['m_' + n, b64(jogo + `musica/${n}.ogg`)])])), codigo,
};
fs.writeFileSync(aqui + 'prologo.html', pagina.replace(/%%(.+?)%%/g, (_, k) => partes[k]));
console.log('prologo.html', (fs.statSync(aqui + 'prologo.html').size / 1e6).toFixed(2), 'MB');
