// A fuga: a câmera corre na frente do carro olhando para trás. Rudeus dirige na direção da tela e Mine atira em quem vem atrás.
// O corredor é montado com trechos, na ordem em que a dupla passa por eles. As setas de latão no chão mostram o lado livre.
const TRECHOS = [
  ['reta', 24], ['seta>', 2], ['buraco<', 6], ['reta', 7], ['seta<', 2], ['buraco>', 6], ['reta', 6], ['barris', 5], ['reta', 6], ['rachada', 2], ['reta', 8], ['seta>', 2], ['raizes<', 3], ['reta', 5], ['ratos', 9], ['reta', 4], ['pilares', 7], ['reta', 7],
  ['volta', 1], ['seta<', 2], ['buraco>', 7], ['seta>', 3], ['buraco<', 7], ['reta', 6], ['setas', 2], ['meio', 7], ['reta', 5], ['barris', 5], ['reta', 3], ['ratos', 8], ['reta', 5], ['rachada', 2], ['reta', 6], ['seta<', 2], ['raizes>', 3], ['reta', 6],
  ['volta', 1], ['reta', 5], ['raizes<', 3], ['reta', 3], ['raizes>', 3], ['reta', 6], ['seta>', 2], ['buraco<', 5], ['seta<', 2], ['buraco>', 5], ['seta>', 2], ['buraco<', 5], ['reta', 6], ['ratos', 9], ['barris', 5], ['reta', 6], ['meio', 7], ['reta', 5], ['rachada', 2], ['reta', 6],
  ['volta', 1], ['seta>', 2], ['buraco<', 8], ['reta', 2], ['pilares', 7], ['reta', 5], ['seta<', 2], ['buraco>', 8], ['reta', 4], ['barris', 4], ['reta', 5], ['meio', 8], ['reta', 6], ['rachada', 2], ['reta', 16],
];
const ATRAS = 18, TAMANHO_FUGA = 1.55;
const LINHAS_FUGA = {
  reta: () => '#...........#', volta: () => '#.....V.....#', 'seta<': k => (k ? '#...........#' : '#.....<.....#'), 'seta>': k => (k ? '#...........#' : '#.....>.....#'), setas: k => (k ? '#...........#' : '#..<.....>..#'),
  'buraco<': () => '#      .....#', 'buraco>': () => '#.....      #', meio: () => '#....   ....#', rachada: () => '#CCCCCCCCCCC#', 'raizes<': () => '#RRRRRR.....#', 'raizes>': () => '#.....RRRRRR#',
  pilares: k => (k === 1 || k === 2 ? '#..##.......#' : k === 5 ? '#.......##..#' : '#...........#'), barris: k => ['#...........#', '#..E.....E..#', '#...........#', '#.....E.....#', '#...........#'][k], ratos: k => (k === 3 || k === 6 ? '#..1..1..1..#' : '#...........#'),
};
/** `<` e `>` são do ponto de vista do mapa. Na tela da fuga, que olha para trás, esquerda e direita se invertem. */
function mapaDaFuga() { const L = ['#...........#', '#.....r.m...#', ...Array(ATRAS).fill('#...........#'), '#############']; for (const [t, n] of TRECHOS) for (let k = 0; k < n; k++) L.unshift(LINHAS_FUGA[t](k)); return ['#############', ...L]; }

function carroDaFuga(m, z) {
  const i = Math.max(0, of.livro.findIndex(p => noProjeto(p, 'piloto') && noProjeto(p, 'carona') && noProjeto(p, 'roda') > 1)), { m: c } = m.invocar(of.livro[i], 6.5, z, 0, i);
  Object.assign(c, { fase: 'viva', y: 0, x: 6.5, z, nome: lidas[i].nome }); m.posicionar(c, 0); for (const h of m.herois) { Object.assign(h, { x: 6.5, z, caiu: 0, queda: 0, vida: 100, monta: null }); m.subir(h, c); } return c;
}

function* roteiroFuga(P, m) {
  const voltas = [m.h - ATRAS - 3, ...(m.marcas.V || []).map(c => c.z).sort((a, b) => b - a)]; let ponto = 0;
  const comecar = () => { for (const b of m.mobs) if (b.mob !== 'barril') b.morto = 1; m.avisos = []; m.filaMobs = []; for (const o of m.maqs.slice()) m.recolher(o, true); const c = m.carro = carroDaFuga(m, voltas[ponto] - 1); c.arranque = 1.2; if (m.chefe) m.chefe.morrer(); m.chefe = new Caldeira(m, 6.5, c.z + 10.5, 0); m.chefe.perseguir(c); sala.v.traseira = c; m.ratosFeitos = new Set(); sala.v.trocarCarro = true; };
  m.fuga = true; P.podeSair = () => false; P.cena = false; comecar(); P.aoCair = () => P.cortina(comecar, .25);
  yield .5; P.dizer('segura', 'M: Isso foi um trovão?', 'R: Estamos embaixo da terra.', 'M: ...', 'R: SEGURA!'); HUD.darDica('fuga', true); SOM.tocar('rugido', 1, .6);
  P.junto(function* () { yield () => m.chefe.boca.aberta > 0; P.grita('bocaFuga', 'R: O que ela está fazendo?', 'M: Abrindo a boca!', 'R: E você vai deixar?'); }); P.junto(function* () { yield () => m.chefe.engasgos > 0; P.grita('engoliu', 'M: Engoliu essa!'); });
  P.junto(function* () { yield () => m.carro.z < voltas[0] - 30; P.dizer('olhos', 'R: Eu olho pra frente, você olha pra trás!', 'M: Atrás está PIOR!'); }); P.junto(function* () { yield () => m.carro.z < voltas[1] + 27; P.grita('parede', 'M: Rudeus, parede. Rudeus. PAREDE!', 'R: É das rachadas!'); });
  P.junto(function* () { yield () => m.carro.z < voltas[1] - 12; P.dizer('sorrindo', 'M: Ela está sorrindo.', 'R: Máquina não sorri.', 'M: ESSA ESTÁ.'); }); P.junto(function* () { yield () => m.carro.z < voltas[2] - 8; P.dizer('atalho', 'R: Conheço um atalho!', 'M: Você nunca veio aqui!'); });
  while (m.carro.z > 9) {
    if (ponto < voltas.length - 1 && m.carro.z < voltas[ponto + 1]) { ponto++; const c = m.carro; for (let i = 0; i < 16; i++) m.depois(.2 + i * .09, () => { if (!c.fim) m.consertar(c); }); P.dizer('conserto', 'R: Segura o volante!', 'M: Eu?!', 'R: Só enquanto eu martelo!'); }
    for (const c of m.marcas[1] || []) if (!m.ratosFeitos.has(c) && m.carro.z - c.z < 13) { m.ratosFeitos.add(c); m.criarMob('rato', c.x, c.z, { nasce: .2 }); }
    for (const b of m.mobs) if (!b.parte && b.z > m.chefe.z - .5) { if (b.mob === 'barril') { if (!b.pavio) { b.pavio = 1; m.estourarBarril(b); } } else m.matar(b, 'explosao'); }
    yield () => true;
  }
  P.aoCair = null; P.grita('porta', 'R: PORTA, PORTA, PORTA!'); P.proxima();
}

Object.assign(Caldeira.prototype, {
  perseguir(c) { Object.assign(this, { fuga: c, tamanho: TAMANHO_FUGA, dist: 10.5, espera: 2.6, vez: 0, ang: 0 }); },
  /** Na fuga nada quebra nela, mas cada tiro que acerta a segura um pouco. */
  atrasar(b, dano) { this.dist = Math.min(13, this.dist + Math.min(.5, dano * .012)); this.tremor = .1; if (this.m.t > (b.som || 0)) { b.som = this.m.t + .15; this.m.ev('faisca', { x: b.x, y: b.y + .8, z: b.z - .4 }); this.m.ev('tinido', { x: b.x, z: b.z }); } return dano; },
  morrer() { this.fim = true; for (const b of this.partes) b.morto = 1; },
  passoFuga(dt) {
    const c = this.fuga, m = this.m; if (c.fim) { if (!this.avisou) { this.avisou = true; PRO.caiuTudo(); } return; } if (c.pane > 0) this.dist = Math.max(this.dist, 7); this.preso = Math.hypot(c.vx, c.vz) < 1.6 ? (this.preso || 0) + dt : 0; if (this.preso > 4 && !this.avisou) { this.avisou = true; PRO.caiuTudo(); }
    this.dist = limita(this.dist - dt * (Math.hypot(c.vx, c.vz) < 2.5 ? 3 : .42), 3.6, 13); this.x += (limita(c.x, 3, m.w - 3) - this.x) * Math.min(1, dt * 1.1); this.z += (c.z + this.dist - this.z) * Math.min(1, dt * 6); this.rodando = 7; this.ang = Math.sin(this.t * 3) * .05;
    for (const q of m.casas) if (q.j > this.z - 3 && q.j < this.z && (q.b === 'C' || q.b === 'R')) { if (q.b === 'C') m.quebrarParede(q); else m.cortarRaiz(q); }
    if (Math.random() < dt * 5) m.ev('poeira', { x: this.x, z: this.z - 3, f: .1 });
    if (this.dist < 4.4 && !(this.murro > 0)) { this.murro = 1; const o = this.bracos[0]; if (o) { o.estado = 'erguida'; o.x = c.x; o.z = c.z + 1; o.y = 2.8; m.depois(.28, () => { if (this.fim) return; o.y = .5; o.estado = 'cravada'; m.ev('pisao', { x: c.x, z: c.z + .6, r: 1.6 }); this.bater(c.x, c.z + .9, 34); this.dist = 8.5; m.depois(.35, () => { o.estado = 'solta'; this.murro = 0; }); }); } }
    if ((this.espera -= dt) > 0) return; if (this.vez++ % 3 !== 2) this.fogoNaPista(); else this.pedrada();
  },
  /** Amassa as peças do carro mais perto da pancada. */
  bater(x, z, quebra, n = 3) { const c = this.fuga; for (const b of c.blocos.slice().sort((p, q) => Math.hypot(p.x - x, p.z - z) - Math.hypot(q.x - x, q.z - z)).filter(b => !b.P.banco).slice(0, n)) if (!c.fim) this.m.ferirBloco(c, b, quebra); this.m.ev('dorHeroi', { h: this.m.rudeus, x: c.x, z: c.z, dano: quebra }); },
  fogoNaPista() {
    const c = this.fuga, m = this.m, x = limita(c.x, 2.6, m.w - 2.6); this.espera = 4.1; this.boca.aberta = 1.6; m.ev('bocaAbriu', { x: this.x, z: this.z });
    m.avisar({ dono: this, tipo: 'faixa', x, z: this.z, ang: 0, larg: 3.3, r: 30, dura: 1.5, mexe: a => { a.z = this.z - 1; }, fim: () => { this.boca.aberta = 0; m.ev('rojao', { x, y: 1, z: this.z }); let n = 0; const jorra = () => { if (this.fim || n++ > 4) return; m.ev('labaredaPista', { x, z: this.z, ate: c.z - 9 }); if (Math.abs(c.x - x) < 1.65 + .75 && !(this.queimou > m.t)) { this.queimou = m.t + 1; this.bater(c.x, c.z, 26); this.dist -= .8; } m.depois(.11, jorra); }; jorra(); } });
  },
  pedrada() {
    const c = this.fuga, m = this.m, o = this.bracos[0]; this.espera = 3.2; if (!o) return; o.estado = 'erguida'; o.y = 2.4; const alvo = { x: limita(c.x + c.vx * 1.2, 2, m.w - 2), z: c.z };
    const onde = () => [alvo.x, c.z + c.vz * .35]; m.ev('atirouPedra', { x: this.x, z: this.z - 1, dura: 1.35, para: onde });
    m.avisar({ dono: null, tipo: 'circulo', x: alvo.x, z: c.z, r: 1.6, dura: 1.35, mexe: a => { a.z = onde()[1]; }, fim: a => { o.estado = 'solta'; m.explodir(a.x, .5, a.z, 1.6, 40, 6); if (Math.hypot(c.x - a.x, c.z - a.z) < 1.6 + c.raio * .5) this.bater(a.x, a.z, 30); } });
  },
});
