// Um robô joga o prólogo inteiro no navegador, sem desenhar: node prototipos/prologo/testar.mjs [parte do nome]
// `corrida` vai da primeira à última sala com o que achou no caminho. As outras provas começam direto em cada sala.
import { spawn } from 'child_process'; import fs from 'fs'; import os from 'os'; import path from 'path';
const aqui = new URL('.', import.meta.url).pathname, so = process.argv[2], dorme = ms => new Promise(r => setTimeout(r, ms));

// ---------- navegador ----------
async function abrir() {
  const base = os.homedir() + '/.cache/ms-playwright/', d = fs.readdirSync(base).filter(x => x.startsWith('chromium_headless_shell')).sort().pop(), perfil = fs.mkdtempSync(path.join(os.tmpdir(), 'prologo-'));
  const p = spawn(`${base}${d}/chrome-headless-shell-linux64/chrome-headless-shell`, ['--headless', '--remote-debugging-port=0', '--user-data-dir=' + perfil, '--window-size=960,540', '--mute-audio', '--enable-unsafe-swiftshader', 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
  const porta = await new Promise((ok, ko) => { let b = ''; p.stderr.on('data', q => { b += q; const m = /ws:\/\/[^:]+:(\d+)/.exec(b); if (m) ok(m[1]); }); setTimeout(() => ko(Error('sem navegador')), 15000); });
  const s = new WebSocket((await (await fetch(`http://127.0.0.1:${porta}/json`)).json()).find(t => t.type === 'page').webSocketDebuggerUrl); await new Promise(r => { s.onopen = r; }); let id = 0; const espera = new Map(), erros = [];
  s.onmessage = ({ data }) => { const m = JSON.parse(data); if (m.id) { const [ok, ko] = espera.get(m.id); espera.delete(m.id); m.error ? ko(Error(m.error.message)) : ok(m.result); } else if (m.method === 'Runtime.exceptionThrown') erros.push((m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text).slice(0, 300)); };
  const cmd = (method, params = {}) => new Promise((ok, ko) => { espera.set(++id, [ok, ko]); s.send(JSON.stringify({ id, method, params })); }), J = async e => { const r = await cmd('Runtime.evaluate', { expression: e, returnByValue: true, awaitPromise: true }); if (r.exceptionDetails) throw Error((r.exceptionDetails.exception?.description || r.exceptionDetails.text).slice(0, 300)); return r.result.value; };
  const ate = async (e, ms = 9000) => { for (const t = Date.now(); Date.now() - t < ms; await dorme(60)) if (await J(e)) return true; return false; };
  const tecla = (k, type = 'keyDown') => cmd('Input.dispatchKeyEvent', { type, key: k, code: /^\d$/.test(k) ? 'Digit' + k : k.length === 1 ? 'Key' + k.toUpperCase() : k }), aperta = async k => { await tecla(k); await dorme(60); await tecla(k, 'keyUp'); };
  const rato = (type, x, y, button = 'none') => cmd('Input.dispatchMouseEvent', { type, x, y, button, clickCount: type === 'mousePressed' ? 1 : 0 }), clica = async (x, y, b = 'left') => { await rato('mouseMoved', x, y); await dorme(80); await rato('mousePressed', x, y, b); await dorme(80); await rato('mouseReleased', x, y, b); };
  await cmd('Runtime.enable'); await cmd('Page.enable'); await cmd('Emulation.setDeviceMetricsOverride', { width: 960, height: 540, deviceScaleFactor: 1, mobile: false }); const carrega = async () => { if (!await ate(`typeof sala !== 'undefined' && !!sala.v && !!document.querySelector('#bNovo')`, 60000)) throw Error('a página não abriu'); await J(`(${ROBO})(); 1`); };
  await cmd('Page.navigate', { url: 'file://' + aqui + 'prologo.html' }); await carrega();
  return { J, ate, tecla, aperta, rato, clica, cmd, erros, carrega, fechar() { s.close(); p.kill('SIGKILL'); setTimeout(() => fs.rmSync(perfil, { recursive: true, force: true }), 300); } };
}

// ---------- o robô, dentro da página ----------
const ROBO = () => {
  const B = window.B = { modo: null, mira: null, plano: [], tp: 0 }, comandar = sala.comandar;
  /** Anda o jogo sem desenhar, até `f` valer. */
  B.anda = (seg, f, passo = 1 / 60) => { const v = sala.v, { quadro, noChao } = v, hq = HUD.quadro; PRO.semDesenho = true; v.quadro = () => { v.m.fx.length = 0; v.pausa = 0; v.w = 1; }; HUD.quadro = () => { HUD.t += passo; }; v.noChao = () => B.mira || [sala.quem.x, sala.quem.z - 3]; let t = 0; try { for (; t < seg; t += passo) { sala.quadro(passo); if (f && f()) break; } } finally { v.quadro = quadro; v.noChao = noChao; HUD.quadro = hq; PRO.semDesenho = false; } return +t.toFixed(1); };
  sala.comandar = function (dt) { const m = this.m, q = this.quem; if (!B.modo || PRO.cena) return comandar.call(this, dt); if (m.fuga) { B.dirigir(m); return comandar.call(this, dt); } q.ix = q.iz = 0; q.escudo = false; this.mira = B.mira || [q.x, q.z - 3]; B.modo(m, q); };
  B.ir = (x, z, perto = .4) => { const m = sala.m, q = sala.quem, d = Math.hypot(x - q.x, z - q.z); if (d < perto) return true; if ((B.tp -= 1 / 60) <= 0) { B.tp = .25; B.plano = m.rota(q, x, z); } let p = B.plano[0]; if (p && Math.hypot(p.x - q.x, p.z - q.z) < .3) { B.plano.shift(); p = B.plano[0]; } if (!p) p = { x, z }; const l = Math.hypot(p.x - q.x, p.z - q.z) || 1, ux = (p.x - q.x) / l, uz = (p.z - q.z) / l; if (q.monta) Object.assign(q.monta.comando ||= {}, { dx: ux, dz: uz, mira: [p.x, p.z] }); else Object.assign(q, { ix: ux, iz: uz, dx: ux, dz: uz }); return false; };
  B.bate = (x, z, dx, dz) => { const q = sala.quem; if (B.ir(x, z, .3)) { q.dx = dx; q.dz = dz; sala.m.martelo(q); } };
  B.lutar = () => { const m = sala.m, q = sala.quem, L = m.vivos().filter(b => b.nasce <= 0).sort((a, b) => Math.hypot(a.x - q.x, a.z - q.z) - Math.hypot(b.x - q.x, b.z - q.z)), r = L[0]; if (!r) return false; const d = Math.hypot(r.x - q.x, r.z - q.z) || 1; q.dx = (r.x - q.x) / d; q.dz = (r.z - q.z) / d; B.mira = [r.x, r.z]; if (!q.monta && d < 1.2 + r.r) { if (r.prep > 0 && r.prep < .2) q.escudo = true; else m.martelo(q); } else B.ir(r.x, r.z, .3); return true; };
  B.acorda = turma => { const b = sala.m.mobs.find(b => b.turma === turma && !b.morto); if (b) B.ir(b.x, b.z, 1); };
  B.chama = (x, z) => { if (sala.cds[0] <= 0) { sala.m.invocar(of.livro[0], x, z, 0, 0); sala.cds[0] = 5; } };
  B.senta = () => { const m = sala.m, q = sala.quem, o = m.maqs[0]; if (o && o.fase === 'viva' && B.ir(o.x, o.z, 1.9)) sala.montaria(); };
  // Na fuga: procura a faixa livre à frente, foge do que está marcado e atira na boca aberta.
  B.dirigir = m => {
    const c = m.carro, v = sala.v; if (!c || c.fim) return; v.giro = Math.PI; let melhor = c.x, menor = 1e9; for (let x = 1.9; x <= m.w - 1.9; x += .3) { let k = Math.abs(x - c.x) * .35 + Math.abs(x - m.w / 2) * .05; for (let d = 0; d < 11; d++) for (const o of [-.85, 0, .85]) { const q = m.em(x + o, c.z - d); if (!q || m.solida(q) && q.b !== 'C' || q.b === ' ') k += (14 - d) * 2; } for (const a of m.avisos) if (Math.abs(x - a.x) < (a.larg / 2 || a.r) + .95) k += 25; for (const b of m.mobs) if (b.mob === 'barril' && !b.morto && b.z < c.z && c.z - b.z < 8 && Math.abs(b.x - x) < 1.4) k += 8; if (k < menor) { menor = k; melhor = x; } }
    sala.teclas.clear(); const dx = melhor - c.x; if (Math.abs(dx) > .18) sala.teclas.add(v.relativo(1, 0)[0] * dx > 0 ? 'd' : 'a'); const C = m.chefe; B.mira = [C.x, C.z]; if (C.boca.aberta > 0 || m.mana > 70) sala.lancar(0, [C.x, C.z - .5], true);
  };
  // No chefe: sai do vermelho, congela o braço dentro da água, devolve o fogo e bate no que estiver aberto.
  B.chefe = (m, q) => {
    const C = m.chefe, pede = (i, p) => { if (!sala.pedido && m.mana > 20) { B.mira = sala.mira = [p.x, p.z]; sala.pedir(i); } }; if (C.modo !== 'presa' && sala.sairDaMarca(q)) { q.dx = q.ix; q.dz = q.iz; return; } const bebe = C.maos.find(o => o.estado === 'bebendo'); if (bebe && B.gelo) pede(1, bebe); if (C.boca.aberta > 0 && C.modo === 'sopro') pede(0, C);
    const solto = C.maos.find(o => o.viva && ['presa', 'cravada'].includes(o.estado)), rato = m.vivos().find(b => Math.hypot(b.x - q.x, b.z - q.z) < 3), a = rato || (solto ? solto.parte : C.exposta || !C.placa.vida ? C.fornalha : C.placa), d = Math.hypot(a.x - q.x, a.z - q.z) || 1; q.dx = (a.x - q.x) / d; q.dz = (a.z - q.z) / d; if (d < a.r + 1.25) return m.martelo(q);
    if (d < 3) { q.ix = q.dx; q.iz = q.dz; } else { const p = m.casas.filter(c => m.andavel(c) && m.firme(c)).sort((s, t) => Math.hypot(s.x - a.x, s.z - a.z) - Math.hypot(t.x - a.x, t.z - a.z))[0]; B.ir(p.x, p.z, .3); }
  };
};

// ---------- as salas ----------
const nada = '()=>{}', SALAS = [
  async ({ J, roda }) => {
    await roda('os três guardas', 90, `()=>B.lutar()||B.acorda('a')`, `PRO.tempo>1&&!sala.m.mobs.some(b=>b.turma==='a')`); await roda('chega nas raízes', 25, `()=>B.ir(12.5,26)`, `sala.m.rudeus.z<26.6`);
    await J(`B.mira=sala.mira=[12.5,22.4]; sala.pedir(0)`); await roda('a raiz pega fogo e acaba', 26, nada, `sala.m.queimou&&!sala.m.casas.some(c=>c.fogo>0||c.b==='R')`); await roda('segredo: cristal de fogo', 25, `()=>B.ir(21.5,20.5)`, `ESTOQUE.tem.fogo===2`);
    await roda('segundo pátio', 120, `()=>B.lutar()||B.acorda('b')`, `!sala.m.mobs.some(b=>b.turma==='b')`); await roda('sai', 40, `()=>B.ir(12.5,.6,.2)`, `PRO.saindo`);
  },
  async ({ J, roda, certo }) => {
    await roda('três marteladas acordam a máquina', 15, `()=>B.bate(12.5,20.7,0,-1)`, `sala.m.maqs[0].fase==='viva'`); await roda('ratos', 90, `()=>B.lutar()`, `PRO.jaDisse.has('faltacorte')`); await roda('acha a Serra', 15, `()=>B.ir(7.5,21.5)`, `ESTOQUE.tem.serra===1`);
    await J(`of.livro[0]=prender(of.livro[0],'0,0,-1',0,'serra').p; reler(); fotografar(); ir('sala')`); await roda('portão abre com a Serra no projeto', 6, nada, `!sala.m.casas.some(c=>c.b==='G')`); await roda('segredo: dois blocos', 25, `m=>m.at(4,24).b==='C'?B.bate(5.6,24.5,-1,0):B.ir(2.5,24.5)`, `temDe('bloco')===3`);
    await roda('segunda horda', 90, `(m,q)=>{ if(q.z>12.5&&!m.vivos().length) return B.ir(12.5,11); if(!m.maqs.length) B.chama(q.x,q.z-2.5); B.lutar(); }`, `PRO.marca&&PRO.marca.z<4&&!sala.m.vivos().length`); await roda('parede rachada', 25, `()=>B.bate(12.5,4.4,0,-1)`, `!sala.m.casas.some(c=>c.b==='C'&&c.j<5)`); await roda('sai', 20, `()=>B.ir(12.5,.6,.2)`, `PRO.saindo`);
  },
  async ({ J, roda, certo }) => {
    await roda('pega os quatro itens', 25, `(m,q)=>{const o=m.itens.find(o=>!o.bau); if(o) B.ir(o.x,o.z)}`, `PRO.tem.grimorio`); await J(`if(!sala.mine) sala.trocarHeroi(); est.slot=1; est.livro[1]={'1,0':'sopro','0,1':'agua','1,-1':'ar'}; recompilar()`);
    await J(`B.usado=temDe('fogo'); ESTOQUE.tem.fogo=1; B.nega=temCristal('0,-1','fogo'); ESTOQUE.tem.fogo=B.usado`); await certo('cristal gasto em outra magia não entra', `B.nega===false`);
    await roda('gelo vira ponte', 40, `(m,q)=>m.casas.some(c=>c.over)?B.ir(12.5,9.5):q.z>11&&B.ir(12.5,15.5,.3)&&m.mana>15&&sala.lancar(1,[12.5,9])`, `sala.m.mine.z<11&&!sala.m.mine.queda`);
    await roda('guarda do outro lado', 60, `(m,q)=>{ const v=m.vivos().sort((a,b)=>Math.hypot(a.x-q.x,a.z-q.z)-Math.hypot(b.x-q.x,b.z-q.z))[0]; if(v&&m.mana>20) sala.lancar(0,[v.x,v.z]); if(!v) B.acorda('n'); }`, `!sala.m.mobs.some(b=>b.turma==='n')`); await roda('chegam nove', 14, nada, `sala.m.vivos().length>=6`);
    await roda('ponte para eles, e fogo', 90, `m=>{ const no=m.mobs.filter(b=>(m.em(b.x,b.z)||{}).b==='~'), ponte=m.casas.some(c=>c.over); if(!ponte&&m.mana>40&&B.ir(12.5,10.4,.3)) sala.lancar(1,[12.5,16]); else if(no.length>=2&&m.mana>12) sala.lancar(0,[no[0].x,no[0].z]); else if(ponte) B.ir(12.5,7,.3); const v=!no.length&&m.vivos().find(b=>b.z<11); if(v&&m.mana>12) sala.lancar(0,[v.x,v.z]); }`, `PRO.marca&&PRO.marca.z<6`); await certo('o rio levou pelo menos três', `sala.m.tocados.rio>=3`);
    await roda('sai com a página', 40, `m=>m.itens.some(o=>o.itens.onda)?B.ir(12.5,4.5):B.ir(12.5,.6,.2)`, `PRO.saindo&&ESTOQUE.tem.onda===1`); await J(`if(sala.mine) sala.trocarHeroi()`);
  },
  async ({ J, roda, certo }) => {
    await J(`if(sala.mine) sala.trocarHeroi()`); await roda('acha os bancos', 15, `()=>B.ir(12.5,30.5)`, `ESTOQUE.tem.piloto===1&&ESTOQUE.tem.carona===1`); await certo('sem banco ninguém sobe', `!sala.m.subir(sala.m.rudeus,sala.m.invocar(CARRO_SERRA,12.5,28.5,0,0).m)`);
    await J(`of.livro[0]=copiar(CARRO_DUPLA); reler(); fotografar(); sala.m.maqs.slice().forEach(o=>sala.m.recolher(o,true)); sala.m.invocar(of.livro[0],12.5,28.5,0,0); 1`); await roda('sobem os dois', 12, `(m,q)=>q.monta||B.senta()`, `sala.m.rudeus.monta&&sala.m.mine.monta`);
    await roda('horda de carro', 120, `(m,q)=>{ if(q.z>23) return B.ir(12.5,21,.5); if(!q.monta&&!m.maqs.length) B.chama(q.x,q.z-2); const v=m.vivos()[0]; if(q.monta&&v&&m.mana>40) sala.lancar(0,[v.x,v.z]); B.lutar(); }`, `PRO.marca&&PRO.marca.z<5`); await J(`if(sala.m.rudeus.monta) sala.m.descerDa(sala.m.rudeus); est.livro[1]={'1,0':'sopro','0,1':'ar'}; recompilar()`);
    await roda('o vento joga o Rudeus', 40, `(m,q)=>{ if(q.z>8.9&&B.ir(12.5,9.4,.3)&&!sala.pedido&&m.mana>14&&!q.noAr) { B.mira=sala.mira=[q.x,q.z]; sala.pedir(1); } }`, `sala.m.rudeus.z<6&&!sala.m.rudeus.noAr&&!sala.m.rudeus.queda`); await roda('a ponte desce', 10, `()=>B.ir(12.5,4.5,.2)`, `sala.m.ponte>0`);
    await roda('a pé não sai', 9, `()=>B.ir(12.5,.8,.2)`, `PRO.jaDisse.has('ape')&&!PRO.saindo`); await roda('de carro sai', 60, `(m,q)=>{ if(!m.maqs.length) return B.ir(12.5,11,.5)&&B.chama(12.5,13); if(!q.monta) return B.senta(); if(m.mine.monta) B.ir(12.5,.8,.2); }`, `PRO.saindo`);
    await J(`est.livro[1]={'1,0':'sopro','0,1':'agua','1,-1':'ar'}; recompilar()`);
  },
  async ({ J, roda }) => { await roda('dá para sair vivo', 150, nada, `PRO.saindo`, 8); },
  async ({ J, roda, certo }) => {
    await roda('pega o baú', 20, `()=>B.ir(13.5,4.7,.3)`, `temDe('placa')>=1`); await roda('ela entra', 45, `()=>B.ir(13.5,8)`, `sala.m.chefe&&sala.m.chefe.modo==='escolhe'&&!PRO.cena`); await roda('a Caldeira cai', 240, `B.chefe`, `sala.m.chefe.fim`, 20);
    await roda('pega o Relicário', 25, `m=>{const o=m.itens.find(o=>o.itens.relicario); if(o) B.ir(o.x,o.z,.3)}`, `temDe('relicario')===1`); await roda('sai', 40, `()=>B.ir(13.5,.8,.2)`, `PRO.saindo`); await dorme(1300); await certo('fim do prólogo', `/A caminho da vila/.test(document.querySelector('#entrada').innerText)`);
  },
];
const NOMES = ['portao', 'ferrovelho', 'canal', 'garagem', 'fuga', 'chefe'];

const provas = Object.fromEntries(SALAS.map((f, i) => [NOMES[i], async x => { await x.J(`B.gelo=true; PRO.novo(${i})`); await f(x); await x.resumo(); }]));
provas['chefe-sem-gelo'] = async x => { await x.J(`B.gelo=false; PRO.novo(5)`); await SALAS[5](x); await x.resumo(); };
provas.corrida = async x => { await x.J(`B.gelo=true; PRO.novo(0)`); for (let i = 0; i < 6; i++) { await SALAS[i](x); if (i < 5) await x.certo(`chega na sala ${i + 2}`, `PRO.n===${i + 1}&&!PRO.fechando`, 6000); } await x.resumo(); };
provas.teclado = async ({ J, certo, aperta, tecla, rato, clica, meio }) => {
  await clica(...await meio('#bNovo')); await certo('abre a história', `!document.querySelector('#historia').hidden`); for (let i = 0; i < 3; i++) { await dorme(250); await aperta('Enter'); } await certo('começa na primeira sala', `!PRO.parado&&PRO.n===0`);
  const z = await J('sala.m.rudeus.z'); await tecla('w'); await certo('W anda', `sala.m.rudeus.z<${z - .8}`); await tecla('w', 'keyUp'); await rato('mouseMoved', 480, 150); await rato('mousePressed', 480, 150, 'left'); await certo('clique bate', 'sala.m.rudeus.golpe>0'); await rato('mouseReleased', 480, 150, 'left'); await rato('mousePressed', 480, 150, 'right'); await certo('direito ergue o escudo', 'sala.m.rudeus.escudo'); await rato('mouseReleased', 480, 150, 'right');
  await aperta('z'); await certo('Z pede a magia', 'sala.m.mana<98'); await aperta('f'); await certo('F troca', 'sala.mine'); await aperta('Tab'); await dorme(200); await certo('Tab fechado antes da hora', `est.aba==='sala'`); await aperta('l'); await certo('L abre as salas', `PRO.parado&&!!document.querySelector('.salas')`);
};
provas.oficina = async ({ J, certo, aperta, tecla, rato, clica, meio }) => {
  await J(`PRO.novo(2); of.livro[0]=copiar(CARRINHO); reler(); fotografar(); 1`); await dorme(600); await aperta('Tab'); await certo('Tab abre a Oficina', `est.aba==='oficina'`); await dorme(700); await clica(...await meio('[data-parte="serra"]')); await certo('pega a Serra', `of.peca==='serra'`);
  const [x, y, w, h] = await J(`(()=>{const r=document.querySelector('#mesa').getBoundingClientRect();return [r.x,r.y,r.width,r.height]})()`); let p = null; for (let j = 5; j < 18 && !p; j++) for (let i = 4; i < 20 && !p; i++) { const X = x + w * i / 24, Y = y + h * j / 24; await rato('mouseMoved', X, Y); await dorme(25); if (await J(`(()=>{const v=previa();return !!v&&!v.erro})()`)) p = [X, Y]; } if (p) await clica(...p);
  await certo('encaixa com o mouse', `projetoTem('serra')`); await certo('a última peça sai da mão', `of.peca===null&&sobraPeca('serra')===0`); await aperta('t'); await certo('T volta', `est.aba==='sala'`); await dorme(300); await rato('mouseMoved', 560, 300); await tecla('1'); await certo('1 segura na mira', 'sala.mao===0'); await tecla('1', 'keyUp'); await certo('soltar chama', 'sala.m.maqs.length===1');
};
provas.salvar = async ({ J, certo, cmd, carrega }) => {
  await J(`PRO.novo(3); of.livro[0]=copiar(CARRO_DUPLA); ESTOQUE.tem.piloto=1; PRO.segredos.add('Ilhota'); PRO.salvar(); 1`); await cmd('Page.reload'); await dorme(1200); await carrega(); await certo('oferece continuar', `/A garagem/.test(document.querySelector('#bContinuar').innerText)`); await J(`document.querySelector('#bContinuar').click()`); await certo('volta com tudo', `PRO.n===3&&ESTOQUE.tem.piloto===1&&PRO.segredos.has('Ilhota')&&noProjeto(of.livro[0],'carona')===1`);
};

// ---------- rodar ----------
let falhas = 0; const fila = Object.keys(provas).filter(n => !so || n.includes(so)).sort((a, b) => (b === 'corrida') - (a === 'corrida'));
async function uma(nome) {
  const L = [], n = await abrir(), diz = (ok, t) => { if (!ok) falhas++; L.push(`${ok ? '  ok ' : '  XX '} ${t}`); return ok; }, onde = () => n.J(`JSON.stringify({sala:PRO.n,r:[sala.m.rudeus.x,sala.m.rudeus.z,sala.m.rudeus.vida].map(v=>Math.round(v*10)/10),vivos:sala.m.vivos().length,maqs:sala.m.maqs.map(o=>o.nome),fala:PRO.fala&&PRO.fala.t})`);
  const x = { ...n, meio: s => n.J(`(()=>{const r=document.querySelector('${s}').getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]})()`), certo: async (t, e, ms = 9000) => diz(await n.ate(e, ms), t),
    roda: async (t, seg, modo, ate, fatia = 60) => { let s = 0, ok = false; await n.J(`B.modo=${modo}; 1`); while (s < seg && !ok) { s += await n.J(`B.anda(${Math.min(fatia, seg - s)},()=>(${ate}))`) + .02; ok = await n.J(`!!(${ate})`); if (!ok) await dorme(520); } if (!diz(ok, `${t}, ${s.toFixed(0)} s${ok ? '' : ' ' + await onde()}`)) throw Error('parou aqui'); },
    resumo: async () => L.push('      ' + await n.J(`Math.round(PRO.tempo)+' s de jogo, '+PRO.quedas+' quedas, '+PRO.segredos.size+' segredos, conversas: '+PRO.jaDisse.size`)) };
  try { await provas[nome](x); } catch (e) { if (e.message !== 'parou aqui') diz(false, e.message.slice(0, 200)); } for (const e of n.erros) diz(false, 'erro na página: ' + e); n.fechar(); console.log(`${nome}\n${L.join('\n')}`);
}
await Promise.all(Array.from({ length: 4 }, async () => { while (fila.length) await uma(fila.shift()); })); console.log(falhas ? `\n${falhas} falhas` : '\nTudo certo.'); process.exit(falhas ? 1 : 0);
