// Regras da Oficina: peças, ligações por dentro dos blocos e divisão da energia. Sem tela.
// Um projeto é { blocos: { 'x,y,z': [tipo, dir] }, fios: { 'a|b': 'v' | 'g' } }.
// x cresce para a direita, y é o andar, z = 0 é a frente. 'v' é vapor (tubo), 'g' é giro (eixo).
const DIRS = [[0, 0, -1], [1, 0, 0], [0, 0, 1], [-1, 0, 0], [0, 1, 0], [0, -1, 0]];
const OPOSTO = [2, 3, 0, 1, 5, 4];
const LADO = 3, CARGA = 24, VAPOR = 4, MINIMO = .3;
const viz = (k, d) => { const p = ler(k); return p.map((v, i) => v + DIRS[d][i]).join(','); };
const dentro = (k, andares = 3) => { const [x, y, z] = ler(k); return x >= 0 && z >= 0 && y >= 0 && x < LADO && z < LADO && y < andares; };
const entre = (a, b) => DIRS.findIndex((_, d) => viz(a, d) === b);
const fio = (a, b) => (a < b ? a + '|' + b : b + '|' + a);

const BLOCOS = {
  fornalha: { grupo: 'fonte', nome: 'Fornalha', fam: 'v', carga: 3, vida: 80, desc: `O coração. Faz ${VAPOR} de vapor sem parar. Fogo da Mine dobra.` },
  roda: { grupo: 'fonte', nome: "Roda d'água", fam: 'g', carga: 2, vida: 50, boca: true, base: true, desc: 'De frente para água corrente, dá 3 de giro de graça.' },
  motor: { grupo: 'fonte', nome: 'Motor', fam: 'm', carga: 2, vida: 60, desc: 'Troca vapor por giro. Entra tubo, sai eixo.' },

  ferro: { grupo: 'dentro', nome: 'Ferro', fam: null, carga: 1, vida: 140, desc: 'Carcaça e blindagem. Leva um tubo ou um eixo reto por dentro.' },
  engrenagem: { grupo: 'dentro', nome: 'Engrenagem', fam: 'g', carga: 1, vida: 50, desc: 'Faz o eixo virar esquina, subir ou se dividir.' },
  cambio: { grupo: 'dentro', nome: 'Câmbio', fam: 'g', carga: 2, vida: 50, desc: 'Dobra o giro do que vier depois. E o gasto também.' },
  frasco: { grupo: 'dentro', nome: 'Frasco', fam: 'v', carga: 2, vida: 45, desc: 'Guarda uma magia da Mine e solta no vapor que passa por ele.' },

  pistao: { grupo: 'vapor', nome: 'Pistão', fam: 'v', carga: 2, vida: 90, gasto: 1, boca: true, desc: 'Soca 2 casas à frente. Empurra caixote, arremessa gente.' },
  bocal: { grupo: 'vapor', nome: 'Bocal', fam: 'v', carga: 3, vida: 55, gasto: 2, boca: true, desc: 'Leque curto de vapor. Quem passa por ele flutua.' },
  canhao: { grupo: 'vapor', nome: 'Canhão', fam: 'v', carga: 4, vida: 60, gasto: 2, boca: true, desc: 'Atira no alvo à frente. No alto, passa por cima de parede.' },

  ventilador: { grupo: 'giro', nome: 'Ventilador', fam: 'g', carga: 3, vida: 55, gasto: 2, boca: true, desc: 'Corredor de vento de 5 casas. Empurra tudo e leva magia junto.' },
  broca: { grupo: 'giro', nome: 'Broca', fam: 'g', carga: 3, vida: 90, gasto: 2, boca: true, base: true, desc: 'Fura rocha, raiz, caixote e autômato.' },
  rodas: { grupo: 'giro', nome: 'Rodas', fam: 'g', carga: 2, vida: 70, gasto: 1, boca: true, base: true, atras: true, desc: 'A construção inteira anda para a frente das rodas.' },
  passarela: { grupo: 'giro', nome: 'Passarela', fam: 'g', carga: 3, vida: 70, gasto: 1, boca: true, base: true, desc: 'Desenrola 4 casas de ponte. Sem giro, recolhe.' },
  acoplador: { grupo: 'giro', nome: 'Acoplador', fam: 'g', carga: 1, vida: 50, gasto: 2, boca: true, base: true, desc: 'Entrega o giro à tomada de um mecanismo ou a outra construção.' },
};
const GRUPOS = [['fonte', 'Energia', 'de onde vem'], ['dentro', 'Por dentro', 'por onde passa'], ['vapor', 'Movidas a vapor', 'tubo'], ['giro', 'Movidas a giro', 'eixo']];
const BOCAS = ['frasco', 'bocal', 'canhao', 'ventilador', 'broca'];
const TRAVAM = ['pistao', 'rodas', 'passarela', 'acoplador', 'engrenagem', 'cambio', 'motor', 'roda'];
const CENARIO = {
  roda: ['Rio gira a roda', 'Rio congelado para a roda'], pistao: ['Empurra caixote', 'Arremessa heróis'],
  bocal: ['Faz flutuar por 1,6 s', 'Derrete gelo'], canhao: ['Quebra rocha rachada'],
  ventilador: ['Arremessa por cima do abismo', 'Empurra caixote até o rio', 'Espalha fogo nas raízes'], broca: ['Fura rocha e raiz'],
  rodas: ['Anda sobre gelo e ponte'], passarela: ['Ponte no rio e no abismo'], acoplador: ['Abre portões'],
};

const clonar = p => ({ blocos: Object.fromEntries(Object.entries(p.blocos).map(([k, b]) => [k, [...b]])), fios: { ...p.fios } });
const ligacoes = (p, k) => DIRS.map((_, d) => ({ dir: d, para: viz(k, d) })).map(l => ({ ...l, tipo: p.fios[fio(k, l.para)] })).filter(l => l.tipo);
/** Que energia o bloco carrega: 'v', 'g', 'm' (motor, os dois) ou null (Ferro vazio). */
function familia(p, k) {
  const b = p.blocos[k]; if (!b) return null;
  const f = BLOCOS[b[0]].fam; if (f) return f;
  const l = ligacoes(p, k)[0]; return l ? l.tipo : null;
}
const nomeEm = (p, k) => BLOCOS[p.blocos[k][0]].nome;

/** Para onde a peça aponta quando entra: a primeira direção livre, começando pela frente. */
function dirBoa(p, k, tipo) {
  if (!BLOCOS[tipo].boca || BLOCOS[tipo].atras) return 0;
  const ordem = tipo === 'roda' ? [1, 3, 0, 2] : [0, 1, 3, 2], livre = d => !p.blocos[viz(k, d)];
  if (tipo === 'roda') return ordem.find(d => !dentro(viz(k, d)) && livre(d)) ?? 0;
  return ordem.find(livre) ?? 0;
}
function recusa(p, k, tipo) {
  if (BLOCOS[tipo].base && ler(k)[1] > 0) return `${BLOCOS[tipo].nome} só funciona no andar de baixo.`;
  if (tipo === 'fornalha' && Object.entries(p.blocos).some(([q, b]) => b[0] === 'fornalha' && q !== k)) return 'Cada construção tem uma Fornalha só.';
  return null;
}
function porBloco(p, k, tipo, dir) {
  const q = clonar(p); tirarBloco(q, k, true);
  q.blocos[k] = [tipo, dir ?? dirBoa(q, k, tipo)];
  return q;
}
function tirarBloco(p, k, aqui) {
  const q = aqui ? p : clonar(p); delete q.blocos[k];
  for (const f of Object.keys(q.fios)) if (f.split('|').includes(k)) delete q.fios[f];
  return q;
}
function girarBloco(p, k) {
  const b = p.blocos[k]; if (!b || !BLOCOS[b[0]].boca) return null;
  const q = clonar(p), usados = BLOCOS[b[0]].atras ? [] : ligacoes(p, k).map(l => l.dir);
  for (let i = 1; i < 4; i++) { const d = (b[1] + i) % 4; if (!usados.includes(d)) { q.blocos[k][1] = d; return q; } }
  return null;
}

/** Passa uma ligação do bloco `a` para o vizinho `b`. Ferro entra sozinho no vazio e vira Engrenagem na curva do eixo. */
function ligar(p, a, b, mao) {
  const d = entre(a, b); if (d < 0 || !p.blocos[a]) return { erro: '' };
  const q = clonar(p), notas = [];
  if (!q.blocos[b]) { q.blocos[b] = ['ferro', 0]; notas.push('Ferro entrou para levar a ligação.'); }
  const fa = familia(q, a), fb = familia(q, b);
  const t = fa === 'm' ? (fb && fb !== 'm' ? fb : 'g') : fb === 'm' ? fa || 'v' : fa || fb || mao;
  if (!t) return { erro: 'Comece a ligação na Fornalha, no Motor ou numa máquina.' };
  if (fa === 'm' && fb === 'm') return { erro: 'Um Motor não alimenta outro Motor.' };
  for (const [k, f] of [[a, fa], [b, fb]]) if (f && f !== 'm' && f !== t) {
    if (q.blocos[k][0] === 'ferro') return { erro: `Este Ferro já leva ${f === 'v' ? 'um tubo' : 'um eixo'}. Cada bloco leva uma ligação só.` };
    return { erro: t === 'v' || fa === 'v' ? `${nomeEm(q, k === a ? b : k)} quer giro, não vapor. Passe por um Motor antes.` : `${nomeEm(q, k)} quer vapor, não giro. Puxe um tubo da Fornalha.` };
  }
  for (const [k, lado] of [[a, d], [b, OPOSTO[d]]]) {
    const bl = q.blocos[k]; if (!BLOCOS[bl[0]].boca || BLOCOS[bl[0]].atras || bl[1] !== lado) continue;
    const usados = ligacoes(q, k).map(l => l.dir), novo = [OPOSTO[lado], 0, 1, 3, 2].find(x => x !== lado && !usados.includes(x) && !q.blocos[viz(k, x)]);
    if (novo === undefined) return { erro: `A frente de ${nomeEm(q, k)} precisa ficar livre.` };
    bl[1] = novo; notas.push(`${nomeEm(q, k)} virou para abrir a frente.`);
  }
  q.fios[fio(a, b)] = t;
  if (t === 'g') for (const k of [a, b]) if (q.blocos[k][0] === 'ferro') {
    const ds = ligacoes(q, k).map(l => l.dir);
    if (ds.length > 2 || (ds.length === 2 && ds[0] !== OPOSTO[ds[1]])) { q.blocos[k] = ['engrenagem', 0]; notas.push('Eixo não faz curva: o Ferro virou Engrenagem.'); }
  }
  return { p: q, tipo: t, nota: notas.pop() };
}
function desligar(p, a, b) { const q = clonar(p); delete q.fios[fio(a, b)]; return q; }

/** Divide a energia. `est` é o estado em campo: vapor, turbo, giro extra por peça, magia nos frascos e peças travadas. */
function fluxo(o, est = {}) {
  const S = est.vapor ?? (o.fornalha ? VAPOR : 0), teto = est.turbo ? 2 : 1, extra = est.extra || {}, travado = est.travado || new Set();
  const r = {}; for (const k in o.blocos) r[k] = { forca: 0, tem: null, ef: null, mult: 1, de: null };
  const gasto = k => BLOCOS[o.blocos[k][0]].gasto || 0;
  let pedeV = 0; const motores = [];
  if (o.fornalha) {
    const f = [o.fornalha], foi = new Set(f); r[o.fornalha].tem = 'v';
    while (f.length) {
      const k = f.shift(), t = o.blocos[k][0];
      if (t === 'motor') motores.push(k);
      pedeV += t !== 'motor' && BLOCOS[t].fam === 'v' ? gasto(k) : 0;
      for (const l of o.lig[k]) if (l.tipo === 'v' && !foi.has(l.para)) { foi.add(l.para); r[l.para] = { ...r[l.para], tem: 'v', de: k, ef: (t === 'frasco' && est.frascos && est.frascos[k]) || r[k].ef }; f.push(l.para); }
    }
  }
  const redes = [], visto = new Set();
  for (const s of [...motores, ...Object.keys(extra).filter(k => extra[k] > 0)]) {
    if (visto.has(s) || travado.has(s)) continue;
    const rede = { nos: [], motor: false, extra: 0, pede: 0 }, f = [s]; visto.add(s);
    while (f.length) {
      const k = f.shift(), t = o.blocos[k][0], q = r[k];
      if (travado.has(k) && t !== 'motor') { if (!gasto(k)) continue; }
      rede.nos.push(k); if (motores.includes(k)) rede.motor = true;
      if (t !== 'motor') q.tem = 'g';
      rede.extra += extra[k] || 0; rede.pede += t === 'motor' ? 0 : gasto(k) * q.mult;
      for (const l of o.lig[k]) if (l.tipo === 'g' && !visto.has(l.para)) { visto.add(l.para); r[l.para].de = k; r[l.para].mult = q.mult * (t === 'cambio' ? 2 : 1); f.push(l.para); }
    }
    redes.push(rede); if (rede.motor) pedeV += Math.max(0, rede.pede - rede.extra);
  }
  const razao = pedeV ? S / pedeV : S ? 9 : 0, corta = f => (f < MINIMO ? 0 : Math.min(3, f));
  for (const k in o.blocos) if (r[k].tem === 'v') r[k].forca = corta(Math.min(teto, razao));
  for (const n of redes) {
    const resto = n.motor ? Math.max(0, n.pede - n.extra) : 0, f = n.pede ? Math.min(n.motor ? teto : 1, (n.extra + resto * razao) / n.pede) : n.extra || (n.motor && S) ? 1 : 0;
    for (const k of n.nos) if (o.blocos[k][0] !== 'motor') r[k].forca = corta(f * r[k].mult);
  }
  return { r, faz: S, pede: pedeV, razao };
}

/** Lê o projeto: o que está ligado, o que falta e quanto custa. */
function lerObra(p, limite = CARGA) {
  const chaves = Object.keys(p.blocos), problemas = [], avisos = [];
  const o = { blocos: p.blocos, fios: p.fios, lig: Object.fromEntries(chaves.map(k => [k, ligacoes(p, k)])), problemas, avisos };
  const de = t => chaves.filter(k => p.blocos[k][0] === t), N = k => nomeEm(p, k);
  o.fornalha = de('fornalha')[0] || null; o.rodas = de('roda');
  o.carga = chaves.reduce((s, k) => s + BLOCOS[p.blocos[k][0]].carga, 0);
  o.maquinas = chaves.filter(k => BLOCOS[p.blocos[k][0]].gasto);
  o.fl = fluxo(o, { extra: Object.fromEntries(o.rodas.map(k => [k, 3])) });
  if (!chaves.length) problemas.push({ texto: 'Comece pela Fornalha. É dela que sai a energia.' });
  else {
    if (!o.fornalha && !o.rodas.length) problemas.push({ texto: "Falta uma fonte: Fornalha ou Roda d'água." });
    const base = chaves.filter(k => ler(k)[1] === 0);
    if (!base.length) problemas.push({ key: chaves[0], texto: 'Alguma peça precisa tocar o chão, no andar 1.' });
    const f = [o.fornalha || base[0] || chaves[0]], foi = new Set(f);
    while (f.length) { const k = f.shift(); for (let d = 0; d < 6; d++) { const n = viz(k, d); if (p.blocos[n] && !foi.has(n)) { foi.add(n); f.push(n); } } }
    const solta = chaves.find(k => !foi.has(k));
    if (solta) problemas.push({ key: solta, texto: `${N(solta)} está solta. Encoste em outra peça.` });
    if (o.carga > limite) problemas.push({ texto: `Passou ${o.carga - limite} da Carga. Tire alguma peça.` });
  }
  for (const k of chaves) {
    const [t, d] = p.blocos[k], B = BLOCOS[t], q = o.fl.r[k];
    if (B.gasto && !q.tem) avisos.push({ key: k, texto: B.fam === 'v' ? `${B.nome} está sem vapor. Arraste um tubo da Fornalha até ${genero(t)}.` : `${B.nome} está sem giro. Arraste um eixo do Motor até ${genero(t)}.` });
    else if (t === 'motor' && !q.tem) avisos.push({ key: k, texto: 'O Motor está sem vapor. Arraste da Fornalha até ele.' });
    if (B.boca && !B.atras && p.blocos[viz(k, d)]) avisos.push({ key: k, texto: `A frente de ${B.nome} está tampada por ${N(viz(k, d))}. Gire com R.` });
  }
  if (!problemas.length && !o.maquinas.length) avisos.push({ texto: 'Sem máquina, isto só serve de bomba.' });
  if (o.fl.pede > VAPOR) avisos.push({ texto: `Pede ${o.fl.pede} de vapor e a Fornalha faz ${VAPOR}. Roda a ${Math.round(VAPOR / o.fl.pede * 100)}% até Mine atiçar o fogo.` });
  o.valido = !problemas.length; o.nome = nomeObra(o);
  return o;
}
const mesmo = (a, b) => Object.keys(a.blocos).length === Object.keys(b.blocos).length && Object.keys(a.fios).length === Object.keys(b.fios).length && Object.entries(a.blocos).every(([k, v]) => b.blocos[k] && b.blocos[k].join() === v.join()) && Object.keys(a.fios).every(k => b.fios[k]);
const genero = t => (['broca', 'rodas', 'passarela'].includes(t) ? (t === 'rodas' ? 'elas' : 'ela') : 'ele');
function nomeObra(o) {
  const pronto = PROJETOS.find(q => mesmo(q.p, o)); if (pronto) return pronto.nome;
  const n = {}; for (const k of o.maquinas) { const t = o.blocos[k][0]; n[t] = (n[t] || 0) + 1; }
  const s = Object.entries(n).map(([t, q]) => (q > 1 ? q + '× ' : '') + BLOCOS[t].nome);
  return s.length ? s.join(' + ') : o.fornalha ? 'Panela de pressão' : 'Vazio';
}
function rotaDe(o, k) { const r = []; for (let q = o.fl.r[k].de; q && r.length < 30; q = o.fl.r[q].de) r.unshift(BLOCOS[o.blocos[q][0]].nome); return r; }

/** O que muda se esta peça entrar nesta casa. Uma frase. */
function preverBloco(p, k, tipo, dir) {
  const nao = recusa(p, k, tipo); if (nao) return { ruim: true, texto: nao };
  const B = BLOCOS[tipo], q = porBloco(p, k, tipo, dir), o = lerObra(q), d = q.blocos[k][1];
  if (o.carga > CARGA) return { ruim: true, texto: `Passa ${o.carga - CARGA} da Carga.` };
  if (o.problemas.some(x => x.key === k)) return { neutro: true, texto: `${B.nome} longe das outras peças. Vai ficar solta.` };
  if (B.boca && !B.atras && p.blocos[viz(k, d)]) return { ruim: true, texto: `${nomeEm(p, viz(k, d))} tampa a frente. Gire com R.` };
  if (tipo === 'fornalha') return { texto: 'O vapor sai daqui. Depois, arraste daqui até uma máquina.' };
  if (tipo === 'roda') return { texto: `Aponta para ${['a frente', 'a direita', 'trás', 'a esquerda'][d]}. Precisa de rio desse lado.` };
  if (B.gasto || tipo === 'motor') return { texto: `${B.nome} entra aqui. Falta ${B.fam === 'g' ? 'puxar um eixo' : 'puxar um tubo'} até ${genero(tipo)}.` };
  return { texto: `${B.nome} entra aqui. Arraste uma ligação por dentro.` };
}

const obra = (blocos, fios) => ({ blocos: Object.fromEntries(blocos.map(([k, t, d = 0]) => [k, [t, d]])), fios: Object.fromEntries(fios.map(([a, b, t]) => [fio(a, b), t])) });
const chassi = nariz => obra(
  [['1,0,0', nariz], ['1,0,1', 'engrenagem'], ['1,0,2', 'rodas'], ['1,1,1', 'motor'], ['1,1,2', 'fornalha']],
  [['1,1,2', '1,1,1', 'v'], ['1,1,1', '1,0,1', 'g'], ['1,0,1', '1,0,0', 'g'], ['1,0,1', '1,0,2', 'g']]);
const PROJETOS = [
  { nome: 'Soprador', nota: 'O mais simples: fornalha, motor e ventilador em linha.', p: obra([['1,0,0', 'ventilador'], ['1,0,1', 'motor'], ['1,0,2', 'fornalha']], [['1,0,2', '1,0,1', 'v'], ['1,0,1', '1,0,0', 'g']]) },
  { nome: 'Quebra-gelo', nota: 'Com Gelo no ventilador, congela o rio à frente e anda por cima.', p: chassi('ventilador') },
  { nome: 'Tatu', nota: 'O mesmo chassi com broca no nariz. Abre túnel na rocha.', p: chassi('broca') },
  { nome: 'Roda do rio', nota: 'Sem fornalha: o rio gira o portão. Se congelar, para.', p: obra([['1,0,0', 'acoplador'], ['1,0,1', 'engrenagem'], ['2,0,1', 'roda', 1]], [['1,0,0', '1,0,1', 'g'], ['1,0,1', '2,0,1', 'g']]) },
  { nome: 'Ponte a vapor', nota: 'Quatro casas de ponte enquanto a válvula estiver aberta.', p: obra([['1,0,0', 'passarela'], ['1,0,1', 'motor'], ['1,0,2', 'fornalha']], [['1,0,2', '1,0,1', 'v'], ['1,0,1', '1,0,0', 'g']]) },
  { nome: 'Dragão', nota: 'O frasco tempera três bocais. Pede 6 de vapor: atice o fogo.', p: obra([['1,0,2', 'fornalha'], ['1,0,1', 'frasco'], ['1,0,0', 'bocal'], ['0,0,1', 'bocal', 3], ['2,0,1', 'bocal', 1]], [['1,0,2', '1,0,1', 'v'], ['1,0,1', '1,0,0', 'v'], ['1,0,1', '0,0,1', 'v'], ['1,0,1', '2,0,1', 'v']]) },
  { nome: 'Torre', nota: 'Canhão no alto atira por cima de parede. O Ferro cobre a Fornalha.', p: obra([['1,0,1', 'fornalha'], ['1,1,1', 'frasco'], ['1,2,1', 'canhao'], ['1,0,0', 'ferro'], ['0,0,1', 'ferro'], ['2,0,1', 'ferro']], [['1,0,1', '1,1,1', 'v'], ['1,1,1', '1,2,1', 'v']]) },
  { nome: 'Aríete', nota: 'Um tubo se divide em três pistões. Empurra de parede a parede.', p: obra([['1,0,1', 'fornalha'], ['0,0,1', 'ferro'], ['2,0,1', 'ferro'], ['0,0,0', 'pistao'], ['1,0,0', 'pistao'], ['2,0,0', 'pistao']], [['1,0,1', '1,0,0', 'v'], ['1,0,1', '0,0,1', 'v'], ['1,0,1', '2,0,1', 'v'], ['0,0,1', '0,0,0', 'v'], ['2,0,1', '2,0,0', 'v']]) },
  { nome: 'Carrinho-bomba', nota: 'Anda até encostar. Três fogos na fornalha e ela estoura.', p: obra([['1,0,0', 'fornalha'], ['1,0,1', 'motor'], ['1,0,2', 'rodas']], [['1,0,0', '1,0,1', 'v'], ['1,0,1', '1,0,2', 'g']]) },
];

if (typeof module !== 'undefined') Object.assign(module.exports, { BLOCOS, PROJETOS, DIRS, lerObra, fluxo, ligar, desligar, porBloco, tirarBloco, girarBloco, recusa, preverBloco, viz, dentro });
