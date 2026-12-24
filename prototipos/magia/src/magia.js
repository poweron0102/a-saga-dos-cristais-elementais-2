// Regras do círculo de magia: peças, casas, leitura e custo. Sem tela.
const VIZINHOS = [[1, 0], [1, -1], [0, -1], [-1, 0], [-1, 1], [0, 1]];
const FOCO = '0,0';
const casa = (q, r) => q + ',' + r;
const ler = k => k.split(',').map(Number);
const aoRedor = k => { const [q, r] = ler(k); return VIZINHOS.map(([a, b]) => casa(q + a, r + b)); };
const raioDe = k => { const [q, r] = ler(k); return Math.max(Math.abs(q), Math.abs(r), Math.abs(q + r)); };
function casas(raio) {
  const out = [];
  for (let r = -raio; r <= raio; r++) for (let q = -raio; q <= raio; q++)
    if (Math.abs(q + r) <= raio) out.push(casa(q, r));
  return out;
}

const PECAS = {
  fogo: { tipo: 'cristal', nome: 'Fogo', mana: 3, desc: 'Cristal. Alimenta toda forma em que encosta.' },
  agua: { tipo: 'cristal', nome: 'Água', mana: 3, desc: 'Cristal. Alimenta toda forma em que encosta.' },
  terra: { tipo: 'cristal', nome: 'Terra', mana: 3, desc: 'Cristal. Alimenta toda forma em que encosta.' },
  ar: { tipo: 'cristal', nome: 'Ar', mana: 3, desc: 'Cristal. Alimenta toda forma em que encosta.' },

  dardo: { tipo: 'forma', nome: 'Dardo', gen: 'o', mana: 6, desc: 'Voa reto até bater em algo.' },
  sopro: { tipo: 'forma', nome: 'Sopro', gen: 'o', mana: 8, desc: 'Um cone contínuo à frente, por meio segundo.' },
  onda: { tipo: 'forma', nome: 'Onda', gen: 'a', mana: 10, desc: 'Estoura em círculo no lugar onde nasce.' },
  muro: { tipo: 'forma', nome: 'Muro', gen: 'o', mana: 12, desc: 'Uma barreira atravessada na mira. Terra, Gelo e Raízes ficam sólidos.' },
  selo: { tipo: 'forma', nome: 'Selo', gen: 'o', mana: 7, desc: 'Fica no chão, na mira, até alguém pisar.' },
  orbita: { tipo: 'forma', nome: 'Órbita', gen: 'a', mana: 11, desc: 'Três esferas giram em volta de quem a recebeu.' },
  elo: { tipo: 'forma', nome: 'Elo', gen: 'o', mana: 7, desc: 'Prende a magia no Rudeus. O que vier depois sai dele.' },

  tocar: { tipo: 'gatilho', nome: 'Ao tocar', mana: 2, desc: 'Solta a próxima forma no ponto em que a anterior acertar.' },
  acabar: { tipo: 'gatilho', nome: 'Ao acabar', mana: 2, desc: 'Solta a próxima forma onde a anterior terminar.' },
  pulso: { tipo: 'gatilho', nome: 'Em pulsos', mana: 6, desc: 'Solta a próxima forma várias vezes, enquanto a anterior durar.' },

  ampliar: { tipo: 'glifo', nome: 'Ampliar', mana: 4, desc: 'Tudo fica maior.' },
  dividir: { tipo: 'glifo', nome: 'Dividir', mana: 6, desc: 'Uma forma vira três.' },
  ricochete: { tipo: 'glifo', nome: 'Ricochete', mana: 3, desc: 'Rebate em vez de parar.' },
  atravessar: { tipo: 'glifo', nome: 'Atravessar', mana: 4, desc: 'Passa pelo que acertar.' },
  acelerar: { tipo: 'glifo', nome: 'Acelerar', mana: 3, desc: 'Mais rápido, e pulsa no dobro do ritmo.' },
  eco: { tipo: 'glifo', nome: 'Eco', mana: 6, desc: 'Repete logo depois, mais fraco.' },
  rastro: { tipo: 'glifo', nome: 'Rastro', mana: 4, desc: 'Deixa o elemento no chão por onde passa.' },
  guiar: { tipo: 'glifo', nome: 'Guiar', mana: 3, desc: 'Faz curva até o alvo mais perto.' },
};

const EFEITOS = {
  arcano: { nome: 'Arcano', cor: '#e9b8ff', runas: [], corpo: 'fere pouco', cenario: [] },
  fogo: { nome: 'Fogo', cor: '#ff5626', runas: ['fogo'], corpo: 'queima', cenario: ['Queima raízes', 'Derrete gelo', 'Acende braseiro'] },
  agua: { nome: 'Água', cor: '#369fff', runas: ['agua'], corpo: 'molha e empurra de leve', cenario: ['Apaga fogo', 'Empurra de leve'] },
  terra: { nome: 'Terra', cor: '#8ce440', runas: ['terra'], corpo: 'atordoa', cenario: ['Banco de terra no rio, por 8 s'] },
  ar: { nome: 'Ar', cor: '#f1fffa', runas: ['ar'], corpo: 'empurra longe', cenario: ['Empurra Rudeus e alvos', 'Espalha fogo'] },
  vapor: { nome: 'Vapor', cor: '#becfff', runas: ['fogo', 'agua'], corpo: 'cega', cenario: ['Faz flutuar por 1,6 s', 'Derrete gelo'] },
  magma: { nome: 'Magma', cor: '#ff3215', runas: ['fogo', 'terra'], corpo: 'derrete armaduras', cenario: ['Vira pedra no rio, para sempre', 'Queima raízes', 'Acende braseiro'] },
  explosao: { nome: 'Explosão', cor: '#ffb32f', runas: ['fogo', 'ar'], corpo: 'arremessa', cenario: ['Quebra rocha rachada', 'Empurra muito', 'Queima raízes'] },
  gelo: { nome: 'Gelo', cor: '#51ffff', runas: ['agua', 'ar'], corpo: 'congela', cenario: ['Congela o rio por 10 s', 'Chão escorregadio'] },
  raizes: { nome: 'Raízes', cor: '#3cab57', runas: ['agua', 'terra'], corpo: 'prende no lugar', cenario: ['Ponte viva no rio', 'A ponte pega fogo'] },
  estilhacos: { nome: 'Estilhaços', cor: '#cb92ff', runas: ['terra', 'ar'], corpo: 'perfura e segue', cenario: ['Corta raízes', 'Quebra rocha rachada'] },
};
const FUSOES = {
  'agua+fogo': 'vapor', 'fogo+terra': 'magma', 'ar+fogo': 'explosao',
  'agua+ar': 'gelo', 'agua+terra': 'raizes', 'ar+terra': 'estilhacos',
};
function fundir(els) {
  const s = [...new Set(els)].sort();
  if (!s.length) return 'arcano';
  return s.length === 1 ? s[0] : FUSOES[s[0] + '+' + s[1]];
}

// O que cada glifo faz em cada forma. Ausente: não muda nada, e o menu avisa.
const GLIFO_EM = {
  ampliar: {
    dardo: 'mais largo, com impacto maior', sopro: 'cone mais longo e aberto', onda: 'alcança bem mais longe', muro: 'cinco blocos em vez de três',
    selo: 'armadilha maior', orbita: 'gira mais afastada', elo: 'alcança mais longe',
  },
  dividir: {
    dardo: 'três em leque', sopro: 'sopra para três lados', onda: 'três ondas à frente', muro: 'dois muros paralelos',
    selo: 'três selos em fila', orbita: 'seis esferas',
  },
  ricochete: { dardo: 'rebate duas vezes', selo: 'dispara duas vezes' },
  atravessar: { dardo: 'não para no primeiro alvo', sopro: 'passa por paredes', orbita: 'não se gasta ao acertar' },
  acelerar: { dardo: 'bem mais veloz', sopro: 'empurra com mais força', selo: 'arma na hora', orbita: 'gira mais rápido', elo: 'pulsa no dobro do ritmo', muro: 'pulsa no dobro do ritmo' },
  eco: { dardo: 'repete mais fraco', sopro: 'repete mais fraco', onda: 'repete mais fraca', muro: 'dura o dobro', selo: 'dura o dobro', orbita: 'dura o dobro', elo: 'dura o dobro' },
  rastro: { dardo: 'marca o chão no caminho', onda: 'o chão guarda o elemento', orbita: 'marca o chão ao girar', elo: 'Rudeus marca o chão ao andar' },
  guiar: { dardo: 'persegue o alvo mais perto' },
};

const QUANDO = { tocar: 'Quando tocar', acabar: 'Quando acabar', pulso: 'Em pulsos' };
const LIMITE = 60;

function titulo(no) {
  const p = PECAS[no.forma];
  if (no.efeito === 'arcano') return p.nome + (p.gen === 'a' ? ' Arcana' : ' Arcano');
  return `${p.nome} de ${EFEITOS[no.efeito].nome}` + (no.nivel > 1 ? ' ' + 'I'.repeat(no.nivel) : '');
}

/** Lê o círculo. Só existe uma regra: o que encosta, liga. */
function compilar(pecas) {
  const at = k => pecas[k] && PECAS[pecas[k]];
  const nos = {}, problemas = [], avisos = [];
  for (const k of Object.keys(pecas)) {
    if (at(k).tipo !== 'forma') continue;
    const no = { key: k, forma: pecas[k], cristais: [], glifos: [], inuteis: [], elos: [], ordem: -1, pais: 0 };
    for (const v of aoRedor(k)) {
      const p = at(v);
      if (!p) continue;
      if (p.tipo === 'cristal') no.cristais.push(v);
      if (p.tipo === 'glifo') (GLIFO_EM[pecas[v]][no.forma] ? no.glifos : no.inuteis).push(v);
    }
    const els = no.cristais.map(v => pecas[v]), distintos = new Set(els);
    no.briga = distintos.size > 2;
    no.efeito = no.briga ? 'arcano' : fundir(els);
    no.nivel = Math.max(1, Math.min(3, els.length - distintos.size + 1));
    if (no.briga) problemas.push({ key: k, texto: `Três elementos brigam em ${PECAS[no.forma].nome}. Deixe no máximo dois encostados.` });
    nos[k] = no;
  }
  const raiz = aoRedor(FOCO).filter(k => nos[k]);
  raiz.forEach(k => (nos[k].ordem = 0));
  let frente = raiz, n = 0;
  const usados = new Set();
  while (frente.length) {
    const prox = [];
    for (const k of frente) for (const g of aoRedor(k)) {
      if (!at(g) || at(g).tipo !== 'gatilho') continue;
      for (const f of aoRedor(g)) {
        const alvo = nos[f];
        if (!alvo || f === k || (alvo.ordem !== -1 && alvo.ordem !== n + 1)) continue;
        if (alvo.ordem === -1) { alvo.ordem = n + 1; prox.push(f); }
        nos[k].elos.push({ gatilho: g, tipo: pecas[g], filho: f });
        alvo.pais++;
        usados.add(g);
      }
    }
    frente = prox;
    n++;
  }
  const formas = Object.values(nos), vivos = formas.filter(f => f.ordem >= 0);
  for (const f of vivos) { f.cristais.forEach(k => usados.add(k)); f.glifos.forEach(k => usados.add(k)); usados.add(f.key); }
  if (!Object.keys(pecas).length) problemas.push({ key: FOCO, texto: 'Encoste uma forma na Mine para começar.' });
  else if (!raiz.length) problemas.push({ key: FOCO, texto: 'Nenhuma forma encosta na Mine. Sem isso nada sai.' });
  for (const f of formas) if (f.ordem < 0 && raiz.length)
    avisos.push({ key: f.key, texto: `${PECAS[f.forma].nome} está solta. Ponha um gatilho entre ela e outra forma.` });
  for (const k of Object.keys(pecas)) {
    if (usados.has(k) || at(k).tipo === 'forma') continue;
    const p = at(k), forma = aoRedor(k).map(v => nos[v]).find(Boolean);
    if (p.tipo === 'glifo' && forma) avisos.push({ key: k, texto: `${p.nome} não muda ${PECAS[forma.forma].nome}.` });
    else if (p.tipo === 'gatilho' && forma && forma.ordem >= 0) avisos.push({ key: k, texto: `"${p.nome}" ainda não solta nada. Encoste outra forma nele.` });
    else if (!forma) avisos.push({ key: k, texto: `${p.nome} não encosta em nenhuma forma.` });
  }
  const mana = [...usados].reduce((s, k) => s + PECAS[pecas[k]].mana, 0);
  if (mana > LIMITE) problemas.push({ key: FOCO, texto: `Passou do limite: ${mana} de ${LIMITE} de mana.` });
  const arvore = k => {
    const f = nos[k];
    return { key: k, forma: f.forma, efeito: f.efeito, nivel: f.nivel, glifos: new Set(f.glifos.map(g => pecas[g])), elos: f.elos.map(e => ({ key: e.gatilho, tipo: e.tipo, filho: arvore(e.filho) })) };
  };
  const raizes = raiz.map(arvore);
  return { nos, raizes, problemas, avisos, usados, mana, valido: !problemas.length, nome: raizes.length ? nomear(raizes) : 'Vazia' };
}

function nomear(raizes) {
  const curto = n => titulo(n);
  const a = raizes[0];
  let s = curto(a);
  if (a.elos.length) s += ' › ' + curto(a.elos[0].filho);
  if (raizes.length > 1) s = raizes.map(curto).join(' + ');
  return s;
}

/** O que muda se esta peça entrar nesta casa. Uma frase. */
function prever(pecas, key, peca) {
  const antes = compilar(pecas), depois = compilar({ ...pecas, [key]: peca }), p = PECAS[peca];
  const briga = depois.problemas.find(x => !antes.problemas.some(y => y.texto === x.texto));
  if (briga && Object.keys(pecas).length) return { ruim: true, texto: briga.texto };
  if (p.tipo === 'forma') {
    const no = depois.nos[key];
    if (no.ordem === 0) return { texto: `Encosta na Mine: ${titulo(no)} sai no clique.` };
    if (no.ordem > 0) {
      const pai = Object.values(depois.nos).find(f => f.elos.some(e => e.filho === key));
      return { texto: `${QUANDO[pai.elos.find(e => e.filho === key).tipo]} ${PECAS[pai.forma].nome}: solta ${titulo(no)}.` };
    }
    return { neutro: true, texto: `${p.nome} longe da Mine. Vai precisar de um gatilho no meio.` };
  }
  if (p.tipo === 'cristal') {
    const mudou = Object.values(depois.nos).filter(f => f.cristais.includes(key)).map(f => {
      const a = antes.nos[f.key];
      return a ? `${titulo(a)} vira ${titulo(f)}` : titulo(f);
    });
    return mudou.length ? { texto: mudou.join('. ') + '.' } : { neutro: true, texto: 'Nenhuma forma ao lado para alimentar.' };
  }
  if (p.tipo === 'glifo') {
    const f = Object.values(depois.nos).filter(f => f.glifos.includes(key));
    if (f.length) return { texto: f.map(x => `${PECAS[x.forma].nome}: ${GLIFO_EM[peca][x.forma]}`).join('. ') + '.' };
    const i = Object.values(depois.nos).find(f => f.inuteis.includes(key));
    return { neutro: true, texto: i ? `${p.nome} não muda ${PECAS[i.forma].nome}.` : 'Nenhuma forma ao lado para mudar.' };
  }
  const pai = Object.values(depois.nos).find(f => f.elos.some(e => e.gatilho === key));
  if (pai) return { texto: `Liga ${PECAS[pai.forma].nome} a ${pai.elos.filter(e => e.gatilho === key).map(e => titulo(depois.nos[e.filho])).join(' e ')}.` };
  const perto = aoRedor(key).map(v => depois.nos[v]).find(f => f && f.ordem >= 0);
  return { neutro: !perto, texto: perto ? `${QUANDO[peca]} ${PECAS[perto.forma].nome}, solta a forma que você encostar aqui.` : 'Encoste o gatilho numa forma que já funciona.' };
}

const MODELOS = [
  { nome: 'Dardo de Fogo', nota: 'O mais simples: uma forma e um cristal.', pecas: { '1,0': 'dardo', '0,1': 'fogo' } },
  { nome: 'Onda de Gelo', nota: 'Dois cristais na mesma forma se fundem.', pecas: { '1,0': 'onda', '0,1': 'agua', '1,-1': 'ar' } },
  { nome: 'Rajada', nota: 'Dois cristais iguais reforçam. Bom para lançar Rudeus.', pecas: { '1,0': 'sopro', '0,1': 'ar', '1,-1': 'ar' } },
  { nome: 'Trampolim', nota: 'Selo de Ar: quem pisa voa na direção em que você mirou.', pecas: { '1,0': 'selo', '0,1': 'ar', '1,-1': 'ar' } },
  { nome: 'Um cristal, duas formas', nota: 'O Ar do meio serve ao Dardo e à Onda ao mesmo tempo.', pecas: { '1,0': 'dardo', '1,1': 'agua', '1,-1': 'ar', '2,-1': 'tocar', '2,-2': 'onda', '1,-2': 'fogo' } },
  { nome: 'Fogo embrulhado', nota: 'Dardo de Terra atravessa a cachoeira e abre em chamas.', pecas: { '1,0': 'dardo', '1,1': 'terra', '2,-1': 'tocar', '2,-2': 'onda', '1,-2': 'fogo' } },
  { nome: 'Rudeus polar', nota: 'O Elo pulsa Gelo: ele congela o rio por onde anda.', pecas: { '1,0': 'elo', '1,-1': 'pulso', '1,-2': 'onda', '2,-2': 'agua', '0,-2': 'ar', '2,0': 'eco', '1,1': 'acelerar' } },
  { nome: 'Trilha de magma', nota: 'O Rastro larga Magma no caminho. No rio, vira pedra.', pecas: { '1,0': 'dardo', '0,1': 'fogo', '1,1': 'terra', '1,-1': 'rastro' } },
  { nome: 'Sentinela', nota: 'Um Selo parado que atira sozinho no alvo mais perto.', pecas: { '1,0': 'selo', '1,1': 'eco', '1,-1': 'pulso', '1,-2': 'dardo', '0,-1': 'guiar', '2,-2': 'ar', '0,-2': 'terra' } },
];

if (typeof module !== 'undefined') module.exports = { PECAS, EFEITOS, MODELOS, GLIFO_EM, QUANDO, LIMITE, FOCO, compilar, prever, casas, aoRedor, raioDe, titulo, casa, ler, fundir };
