// Regras das máquinas de guerra: peças, encaixe por face, espelho e projetos prontos. Sem tela.
// Projeto: { 'x,y,z': [tipo, dir, pai] }. x para a direita, y para cima, z = -1 é a frente. O pai é a peça em que ela foi presa.
const LADOS = [[0, 0, -1], [1, 0, 0], [0, 0, 1], [-1, 0, 0], [0, 1, 0], [0, -1, 0]]; // frente, direita, trás, esquerda, cima, baixo
const OPOSTO = [2, 3, 0, 1, 5, 4];
const NUCLEO = '0,0,0', LIMITE_CARGA = 30, CARGA_CAMPO = 60;
const passo3 = (k, d) => ler(k).map((v, i) => v + LADOS[d][i]).join(',');
const cabe3 = k => { const [x, y, z] = ler(k); return Math.abs(x) <= 2 && Math.abs(z) <= 2 && y >= 0 && y <= 3; };
const espelhar = k => { const [x, y, z] = ler(k); return `${-x || 0},${y},${z}`; };
const dirEspelho = d => (d === 1 ? 3 : d === 3 ? 1 : d);

// boca: a face da frente precisa ficar livre. deitada: em cima de outra peça, aponta para a frente em vez de para o céu.
const PARTES = {
  fornalha: { nome: 'Fornalha', carga: 0, vida: 110, massa: 2.2, faz: 'O coração a vapor. Tudo que se prende nela funciona. Se cair, a máquina explode.' },

  bloco: { grupo: 'corpo', nome: 'Bloco', carga: 1, vida: 60, massa: .7, faz: 'Dá forma e protege. Também atropela.' },
  placa: { grupo: 'corpo', nome: 'Blindagem', carga: 2, vida: 190, massa: 1.2, boca: true, faz: 'Aguenta muito, para tiro e varre inimigos pela frente.' },
  cabeca: { grupo: 'corpo', nome: 'Cabeça', carga: 3, vida: 80, massa: .8, faz: 'Olha sempre para o inimigo. O que estiver preso nela mira junto.' },
  rotor: { grupo: 'corpo', nome: 'Rotor', carga: 3, vida: 80, massa: .8, faz: 'Gira sem parar. O que estiver preso nele vira hélice.' },

  roda: { grupo: 'move', nome: 'Roda', carga: 1, vida: 60, massa: .5, chao: true, faz: 'Com rodas a máquina caça sozinha, ou você sobe e dirige.' },
  rojao: { grupo: 'move', nome: 'Rojão', carga: 3, vida: 50, massa: .6, boca: true, deitada: 2, faz: 'Arranque violento para o lado oposto da chama. Voa por cima de buraco.' },
  ventilador: { grupo: 'move', nome: 'Ventilador', carga: 3, vida: 55, massa: .7, boca: true, deitada: 0, faz: 'Sopra inimigos para longe e espalha o fogo deles. Devolve pedrada.' },

  serra: { grupo: 'perto', nome: 'Serra', carga: 3, vida: 80, massa: .8, boca: true, deitada: 0, faz: 'Corta sem parar tudo que encosta. Fatia de verdade.' },
  espinhos: { grupo: 'perto', nome: 'Espinhos', carga: 2, vida: 100, massa: .7, boca: true, faz: 'Quanto mais rápida a batida, maior o estrago.' },
  punho: { grupo: 'perto', nome: 'Punho', carga: 3, vida: 80, massa: 1, boca: true, deitada: 0, faz: 'Soca quem chega perto e manda para longe. Quebra parede rachada.' },
  mola: { grupo: 'perto', nome: 'Mola', carga: 2, vida: 60, massa: .5, boca: true, faz: 'Arremessa quem encosta, inimigo ou herói, para o alto e para a frente dela.' },

  repetidora: { grupo: 'longe', nome: 'Repetidora', carga: 4, vida: 55, massa: .8, boca: true, deitada: 0, faz: 'Virotes rápidos em linha reta.' },
  canhao: { grupo: 'longe', nome: 'Canhão', carga: 5, vida: 65, massa: 1.4, boca: true, deitada: 0, faz: 'Bala explosiva em arco. Passa por cima de muro e dá coice.' },
  emissor: { grupo: 'longe', nome: 'Lança-chamas', carga: 4, vida: 60, massa: .8, boca: true, deitada: 0, faz: 'Cospe fogo da fornalha. Com magia da Mine, cospe o elemento dela.' },
  bobina: { grupo: 'longe', nome: 'Bobina', carga: 4, vida: 50, massa: .8, faz: 'Raio que salta entre inimigos. Molhados conduzem longe.' },

  ima: { grupo: 'truque', nome: 'Ímã', carga: 4, vida: 60, massa: 1, faz: 'Puxa autômatos para perto. Ponha algo cruel ao lado.' },
  relicario: { grupo: 'truque', nome: 'Relicário', carga: 4, vida: 80, massa: .8, faz: 'Engole a magia da Mine e a repete. A arma encostada nele passa a dispará-la.' },
  barril: { grupo: 'truque', nome: 'Barril', carga: 2, vida: 25, massa: .7, faz: 'Explode numa batida forte, com fogo ou quando quebra.' },
};
const GRUPOS_P = [['corpo', 'Estrutura', 'dá forma'], ['move', 'Movimento', 'leva a briga'], ['perto', 'De perto', 'corta e esmaga'], ['longe', 'De longe', 'atira e queima'], ['truque', 'Truques', 'puxa e explode']];
const GIRAM = ['cabeca', 'rotor'], CORPO_A_CORPO = ['serra', 'espinhos', 'punho', 'mola', 'placa', 'barril', 'ima'], ATIRAM = ['repetidora', 'canhao', 'emissor', 'bobina'];

/** O que cada arma faz com a magia do Relicário encostado nela. */
const PASSA_MAGIA = {
  canhao: 'a bala abre a magia onde cair', punho: 'o soco solta a magia', serra: 'o corte solta a magia', espinhos: 'a batida solta a magia', mola: 'o arremesso solta a magia', repetidora: 'um virote em cada seis leva a magia',
  emissor: 'a magia sai na ponta do jato', bobina: 'a magia sai onde o raio termina', ventilador: 'sopra a magia para longe', rojao: 'solta a magia ao acender', placa: 'a pancada recebida solta a magia', barril: 'a explosão solta a magia em dobro',
};
const novoProjeto = () => ({ [NUCLEO]: ['fornalha', 0, null] });
const copiar = p => Object.fromEntries(Object.entries(p).map(([k, b]) => [k, [...b]]));
/** Direções em que a peça pode apontar, a melhor primeiro. `d` é a face em que ela foi presa. */
function direcoes(p, k, d, tipo) {
  const P = PARTES[tipo]; if (!P.boca) return [0];
  const ordem = d < 4 ? [d, 0, 1, 3, 2, 4] : P.deitada !== undefined ? [P.deitada, 0, 1, 2, 3, 4] : [4, 0, 1, 2, 3];
  return [...new Set(ordem)].filter(x => x !== OPOSTO[d] && !p[passo3(k, x)]);
}
const cargaDe = p => Object.values(p).reduce((s, b) => s + PARTES[b[0]].carga, 0);
function recusar(p, pai, d, tipo) {
  const k = passo3(pai, d), P = PARTES[tipo];
  if (!p[pai]) return 'Encaixe em uma peça da máquina.';
  if (!cabe3(k)) return 'Passou do tamanho máximo.';
  if (p[k]) return 'Já tem uma peça aqui.';
  if (P.chao && (ler(k)[1] > 0 || d === 4)) return 'Roda vai rente ao chão, do lado de uma peça de baixo.';
  for (const x of [0, 1, 2, 3, 4]) { const v = passo3(k, OPOSTO[x]), b = p[v]; if (b && PARTES[b[0]].boca && b[1] === x) return `Taparia a frente de ${PARTES[b[0]].nome}.`; }
  if (cargaDe(p) + P.carga > LIMITE_CARGA) return `Passou da Carga: ${cargaDe(p) + P.carga} de ${LIMITE_CARGA}.`;
  if (!direcoes(p, k, d, tipo).length) return 'Não sobra lado livre para apontar.';
  return null;
}
/** Prende `tipo` na face `d` da peça `pai`. Com espelho, repete do outro lado se couber. */
function prender(p, pai, d, tipo, dir, espelho = true) {
  const erro = recusar(p, pai, d, tipo); if (erro) return { erro };
  const q = copiar(p), k = passo3(pai, d), poss = direcoes(p, k, d, tipo), usa = poss.includes(dir) ? dir : poss[0];
  q[k] = [tipo, usa, pai]; const postas = [k], k2 = espelhar(k);
  if (espelho && k2 !== k) { const pai2 = espelhar(pai), d2 = dirEspelho(d), dir2 = dirEspelho(usa); if (q[pai2] && !recusar(q, pai2, d2, tipo) && direcoes(q, k2, d2, tipo).includes(dir2)) { q[k2] = [tipo, dir2, pai2]; postas.push(k2); } }
  return { p: q, postas };
}
/** Depois de perder peças: quem ficou órfão gruda no vizinho que ainda está preso à Fornalha. Devolve o que caiu. */
function firmar(q) {
  const preso = k => { for (let n = 0; k !== NUCLEO; n++) { if (!q[k] || n > 60) return false; k = q[k][2]; } return !!q[NUCLEO]; };
  for (let mudou = true; mudou;) {
    mudou = false;
    for (const k of Object.keys(q)) if (k !== NUCLEO && !q[q[k][2]]) for (const d of [5, 2, 1, 3, 0, 4]) {
      const v = passo3(k, d); if (!q[v] || !preso(v) || (PARTES[q[k][0]].boca && q[k][1] === d)) continue;
      q[k][2] = v; mudou = true; break;
    }
  }
  const caiu = Object.keys(q).filter(k => !preso(k)); const foi = caiu.map(k => [k, q[k]]); for (const k of caiu) delete q[k]; return foi;
}
function soltar3(p, k, espelho = true) {
  if (k === NUCLEO || !p[k]) return p; const q = copiar(p), t = q[k][0], k2 = espelhar(k); delete q[k];
  if (espelho && k2 !== k && q[k2] && q[k2][0] === t) delete q[k2]; firmar(q); return q;
}
function virar(p, k, espelho = true) {
  const b = p[k]; if (!b || !PARTES[b[0]].boca) return null;
  const q = copiar(p), d = LADOS.findIndex((_, i) => passo3(b[2], i) === k), ds = [0, 1, 2, 3, 4].filter(x => x !== OPOSTO[d] && !p[passo3(k, x)]); if (ds.length < 2) return null;
  q[k][1] = ds[(ds.indexOf(b[1]) + 1) % ds.length]; const k2 = espelhar(k); if (espelho && k2 !== k && q[k2] && q[k2][0] === b[0] && !q[passo3(k2, dirEspelho(q[k][1]))]) q[k2][1] = dirEspelho(q[k][1]); return q;
}
/** Cabeça ou Rotor de quem esta peça depende, ou null se é do chassi. */
function giraCom(p, k) { for (let v = p[k] && p[k][2], n = 0; v && n < 60; v = p[v] && p[v][2], n++) if (p[v] && GIRAM.includes(p[v][0])) return v; return null; }

/** Armas que tocam este Relicário e giram junto com ele. O que encosta, liga: a mesma regra do círculo da Mine. */
const ligasDe = (p, k) => [0, 1, 2, 3, 4, 5].map(d => passo3(k, d)).filter(v => p[v] && PASSA_MAGIA[p[v][0]] && giraCom(p, v) === giraCom(p, k));
/** Uma frase sobre o que o Relicário desta casa faz, conforme onde está. */
function leRelicario(p, k) {
  const L = ligasDe(p, k), g = giraCom(p, k); if (L.length) { const ts = [...new Set(L.map(v => p[v][0]))]; return { modo: 'arma', curto: 'alimenta ' + ts.map(t => PARTES[t].nome).join(' e '), texto: ts.map(t => `${PARTES[t].nome}: ${PASSA_MAGIA[t]}`).join('. ') + '.' }; }
  if (g) return p[g][0] === 'cabeca' ? { modo: 'cabeca', curto: 'mira sozinho', texto: 'Com a Cabeça: lança a magia mirando no inimigo.' } : { modo: 'rotor', curto: 'gira e lança', texto: 'Com o Rotor: solta a magia girando em volta.' };
  return { modo: 'solto', curto: 'lança em frente', texto: 'Sozinho: lança a magia para a frente. Encoste uma arma para ela disparar a magia.' };
}

/** Lados da Fornalha sem nenhuma peça na frente. É por ali que ela apanha. */
const fornalhaExposta = p => [0, 1, 2, 3].filter(d => !p[passo3(NUCLEO, d)]).length;

function lerMaquina(p) {
  const ks = Object.keys(p), n = {}; let massa = 0, vida = 0;
  for (const k of ks) { const t = p[k][0]; n[t] = (n[t] || 0) + 1; massa += PARTES[t].massa; vida += PARTES[t].vida; }
  const carga = cargaDe(p), rodas = n.roda || 0, vel = rodas ? velocidadeDe(massa, rodas) : 0, avisos = [];
  for (const k of ks) if (GIRAM.includes(p[k][0]) && !ks.some(q => p[q][2] === k)) avisos.push({ key: k, texto: `${PARTES[p[k][0]].nome} sem nada preso. Encaixe uma arma nela.` });
  if (ks.length === 1) avisos.push({ texto: 'Clique em uma face da Fornalha para encaixar a primeira peça.' });
  else if (rodas === 1) avisos.push({ texto: 'Uma roda só arrasta de lado. Ponha pelo menos duas.' });
  return { p, n, massa, vida, carga, rodas, vel, avisos, valido: ks.length > 1, nome: batizar(p, n) };
}
const velocidadeDe = (massa, rodas) => Math.max(2.4, Math.min(7, 2.6 + Math.min(rodas, 8) * 6.5 / massa));
const igual3 = (a, b) => { const k = Object.keys(a); return k.length === Object.keys(b).length && k.every(q => b[q] && a[q][0] === b[q][0] && a[q][1] === b[q][1]); };
function batizar(p, n) {
  const pronto = PROJETOS.find(q => igual3(q.p, p)); if (pronto) return pronto.nome;
  const base = n.roda ? 'Carro' : n.cabeca ? 'Torre' : n.rotor ? 'Pião' : 'Engenho', runa = n.relicario ? (base === 'Torre' ? ' rúnica' : ' rúnico') : '';
  const arma = ['canhao', 'emissor', 'bobina', 'repetidora', 'serra', 'punho', 'mola', 'espinhos', 'ventilador', 'barril', 'ima'].filter(t => n[t]).sort((a, b) => n[b] * PARTES[b].carga - n[a] * PARTES[a].carga);
  if (!arma.length) return runa ? base + runa : Object.keys(p).length > 1 ? (n.roda ? 'Carroça' : 'Barricada') : 'Vazio';
  return `${base} de ${PARTES[arma[0]].nome}${runa}`;
}
/** Uma frase por arma, com o que ela ganha de cada elemento da Mine. */
const COMBINA = [
  [['serra', 'espinhos', 'punho', 'canhao'], 'gelo', 'Inimigo congelado se estilhaça: dano triplo'],
  [['bobina'], 'agua', 'O raio salta por todos os molhados'],
  [['ventilador'], 'fogo', 'O vento passa o fogo de um para o outro'],
  [['mola', 'punho', 'ventilador'], 'vapor', 'Inimigo flutuando voa o dobro'],
  [['emissor'], 'gelo', 'Cospe frio e congela a fila inteira'],
  [['repetidora'], 'estilhacos', 'Os virotes atravessam'],
  [['canhao', 'barril'], 'explosao', 'Explosão bem maior'],
  [['serra', 'rojao', 'emissor'], 'raizes', 'Quem está preso não sai da frente'],
  [['roda', 'rojao'], 'ar', 'Empurrão: a máquina dispara para a frente'],
  [['fornalha'], 'fogo', 'Fornalha em brasa: tudo mais rápido por 6 s'],
  [['fornalha'], 'terra', 'Conserta e deixa a lataria dura por 10 s'],
];
/** O que cada FORMA de magia faz com cada peça. */
const COMBINA_FORMA = [
  [['ventilador'], 'sopro', 'O Ventilador transforma o Sopro em um bafo enorme'],
  [['bobina'], 'muro', 'Muro de Gelo ou de Água vira cerca elétrica'],
  [['ima'], 'dardo', 'O Ímã curva os Dardos até o inimigo'],
  [['espinhos', 'punho', 'rojao'], 'muro', 'Prense inimigos contra o Muro da Mine'],
  [['canhao', 'serra', 'repetidora', 'mola', 'emissor'], 'dardo', 'O Dardo carrega a arma que acertar'],
  [['roda'], 'selo', 'Passe por cima: o Selo estoura em quem o carro bater'],
  [['fornalha'], 'onda', 'A Onda ecoa em volta da máquina'],
];
/** Até quatro combos: o Relicário primeiro, depois as formas, e elementos para completar. Cada item traz `forma` ou `ef`. */
function combosDe(m) {
  const v = [], ks = Object.keys(m.p), r = ks.find(k => m.p[k][0] === 'relicario'); if (r) v.push({ rel: true, texto: leRelicario(m.p, r).texto });
  for (const [ts, forma, texto] of COMBINA_FORMA) if (v.length < 3 && !(r && ['selo', 'dardo'].includes(forma) && ts[0] !== 'ima') && ts.some(t => m.n[t]) && !v.some(q => q.forma === forma)) v.push({ forma, texto });
  for (const [ts, ef, texto] of COMBINA) if (v.length < 4 && ts.some(t => m.n[t]) && !v.some(q => q.ef === ef)) v.push({ ef, texto }); return v;
}

/** Monta um projeto em passos: [peça, face, tipo, direção]. Sempre com espelho. */
const montar3 = (...ps) => ps.reduce((p, [pai, d, t, dir]) => { const r = prender(p, pai, d, t, dir); if (r.erro) throw Error(`${t} em ${pai}/${d}: ${r.erro}`); return r.p; }, novoProjeto());
const F = 0, D = 1, T3 = 2, C = 4;
const PROJETOS = [
  { nome: 'Bombarda rúnica', nota: 'O Canhão atira a magia da Mine. Com gelo, as Repetidoras quebram o resto.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', F, 'placa'], ['0,0,-1', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,0', C, 'cabeca'], ['0,1,0', C, 'canhao'], ['0,2,0', C, 'relicario'], ['0,1,0', D, 'repetidora', F]) },
  { nome: 'Punho rúnico', nota: 'Um Relicário no meio de três punhos. Cada soco solta a magia guardada.', p: montar3(['0,0,0', F, 'relicario'], ['0,0,-1', F, 'punho'], ['0,0,-1', D, 'punho', D], ['0,0,0', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,1', T3, 'rojao'], ['0,0,0', C, 'bloco']) },
  { nome: 'Carrossel', nota: 'Dois Relicários no Rotor. A magia sai girando para todo lado.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', F, 'espinhos'], ['0,0,-1', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,0', C, 'rotor'], ['0,1,0', D, 'relicario']) },
  { nome: 'Torre rastreadora', nota: 'Fica parada e não perde ninguém de vista. Canhão e duas repetidoras na cabeça.', p: montar3(['0,0,0', C, 'bloco'], ['0,1,0', C, 'cabeca'], ['0,2,0', C, 'canhao'], ['0,2,0', D, 'repetidora', F], ['0,0,0', F, 'placa'], ['0,0,0', D, 'placa'], ['0,0,0', T3, 'placa']) },
  { nome: 'Fatiador', nota: 'Três serras e um rojão. Atravessa a multidão e volta.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', F, 'serra'], ['0,0,-1', D, 'roda'], ['0,0,0', D, 'bloco'], ['1,0,0', D, 'serra'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,1', T3, 'rojao'], ['0,0,0', C, 'bloco']) },
  { nome: 'Tanque dragão', nota: 'A cabeça gira com dois lança-chamas e um canhão em cima.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', F, 'placa'], ['0,0,-1', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,0', C, 'cabeca'], ['0,1,0', D, 'emissor', F], ['0,1,0', C, 'canhao']) },
  { nome: 'Pinball', nota: 'O ímã chama, as molas mandam embora. Melhor perto de um buraco.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', F, 'mola'], ['0,0,-1', D, 'roda'], ['0,0,0', D, 'mola'], ['0,0,0', T3, 'bloco'], ['0,0,1', T3, 'mola'], ['0,0,1', D, 'roda'], ['0,0,0', C, 'ima']) },
  { nome: 'Touro a jato', nota: 'Espinhos na frente, dois rojões atrás. A velocidade é a arma.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', D, 'bloco'], ['0,0,-1', F, 'espinhos'], ['1,0,-1', F, 'espinhos'], ['0,0,0', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,1', T3, 'rojao'], ['0,0,1', C, 'bloco'], ['0,1,1', T3, 'rojao']) },
  { nome: 'Liquidificador', nota: 'Rotor com quatro serras e um ímã. Não ponha a mão.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,0', C, 'rotor'], ['0,1,0', F, 'serra'], ['0,1,0', D, 'serra'], ['0,1,0', T3, 'serra'], ['0,1,0', C, 'ima']) },
  { nome: 'Muralha móvel', nota: 'Anda na frente da dupla, segura pedrada e atira por cima.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', D, 'bloco'], ['0,0,-1', F, 'placa'], ['1,0,-1', F, 'placa'], ['1,0,-1', C, 'repetidora', F], ['0,0,-1', C, 'ventilador', F], ['0,0,0', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda']) },
  { nome: 'Tempestade', nota: 'Três bobinas. Um Muro de Gelo da Mine por perto vira cerca elétrica.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', F, 'placa'], ['0,0,-1', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,0', C, 'bloco'], ['0,1,0', C, 'bobina'], ['0,1,0', D, 'bobina']) },
  { nome: 'Socador', nota: 'Três punhos lado a lado. Empurra a fila inteira para o buraco.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', D, 'bloco'], ['0,0,-1', F, 'punho'], ['1,0,-1', F, 'punho'], ['0,0,0', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,1', T3, 'rojao'], ['0,0,0', C, 'bloco'], ['0,1,0', C, 'repetidora', F]) },
  { nome: 'Fogueteiro', nota: 'Três barris na frente e um rojão atrás. Só volta em pedaços.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', F, 'barril'], ['0,0,-1', D, 'barril'], ['0,0,0', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,1', T3, 'rojao']) },
  { nome: 'Furacão', nota: 'Rotor com fogo de um lado e vento do outro. Cobre tudo em volta.', p: montar3(['0,0,0', F, 'placa'], ['0,0,0', D, 'placa'], ['0,0,0', T3, 'placa'], ['0,0,0', C, 'rotor'], ['0,1,0', F, 'emissor'], ['0,1,0', T3, 'emissor'], ['0,1,0', D, 'ventilador'], ['0,1,0', C, 'bobina']) },
  { nome: 'Escorpião', nota: 'Garras de serra na frente e canhão na cauda, que mira sozinho.', p: montar3(['0,0,0', F, 'bloco'], ['0,0,-1', D, 'bloco'], ['1,0,-1', F, 'serra'], ['0,0,0', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,1', C, 'bloco'], ['0,1,1', C, 'cabeca'], ['0,2,1', C, 'canhao']) },
];

if (typeof module !== 'undefined') Object.assign(module.exports, { ligasDe, leRelicario, PASSA_MAGIA, PARTES, PROJETOS, LADOS, LIMITE_CARGA, lerMaquina, prender, soltar3, virar, recusar, firmar, giraCom, novoProjeto, passo3, combosDe });
