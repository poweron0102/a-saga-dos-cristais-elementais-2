// O que muda na Oficina e no Grimório: os dois bancos e o estoque contado.

// ---------- bancos ----------
Object.assign(PARTES, {
  piloto: { grupo: 'move', nome: 'Banco piloto', carga: 1, vida: 70, massa: .4, banco: true, senta: 'Rudeus dirige', faz: 'Rudeus senta aqui e dirige. Vai em cima de outra peça.' },
  carona: { grupo: 'move', nome: 'Banco carona', carga: 1, vida: 70, massa: .4, banco: true, senta: 'Mine vai junto', faz: 'Mine vai junto e lança magia daqui. Vai em cima de outra peça.' },
});
const assento = (cor, cor2, extra) => ({
  fixo: [
    [G.caixa(.86, .12, .86), K.escuro, 0, -.44, 0], ...rebites([[-.36, -.37, -.36], [.36, -.37, -.36], [-.36, -.37, .36], [.36, -.37, .36]]), [G.cil(.1, .14, .12, 8), K.aco, 0, -.34, .06],
    [G.caixa(.66, .15, .56), cor, 0, -.23, .06], [G.caixa(.7, .05, .6), cor2, 0, -.31, .06], [G.caixa(.66, .56, .13), cor, 0, .08, .36, .12], [G.caixa(.7, .09, .16), K.latao, 0, .38, .39, .12],
    ...[-.17, 0, .17].map(x => [G.caixa(.03, .48, .14), cor2, x, .08, .355, .12]), ...extra,
  ],
});
FEITIO.piloto = () => assento(K.verm, K.verm2, [[G.cil(.035, .035, .5, 6), K.ferro, 0, -.12, -.3, .7], [G.tor(.2, .035, 6, 16), K.latao, 0, .1, -.16, -.8], [G.cil(.06, .06, .05, 8), K.latao2, 0, .1, -.16, .75]]);
FEITIO.carona = () => assento(0xd8659c, 0x8d3f78, [-1, 1].flatMap(s => [[G.cil(.035, .035, .34, 6), K.latao, s * .4, -.2, -.22], [G.cil(.035, .035, .34, 6), K.latao, s * .4, -.2, .28], [G.cil(.035, .035, .56, 6), K.latao, s * .4, -.02, .03, RETO], [G.oct(.07), 0x74f9e9, s * .4, -.02, -.27]]));

// ---------- estoque ----------
/** Tudo que a dupla tem, contado. A conta vale para os quatro projetos e as quatro magias ao mesmo tempo. */
var ESTOQUE = { ligado: false, tem: {} };
const contar = (lista, id) => lista.reduce((s, x) => s + (x === id ? 1 : 0), 0);
const noProjeto = (p, id) => contar(Object.values(p).map(b => b[0]), id);
const temDe = id => ESTOQUE.tem[id] || 0;
/** Peças livres para este projeto: o total menos o que os outros projetos e ele mesmo já usam. */
const sobraPeca = (id, p = projeto()) => temDe(id) - of.livro.reduce((s, q, i) => s + (i === of.slot ? 0 : noProjeto(q, id)), 0) - noProjeto(p, id);
const sobraMagia = id => temDe(id) - est.livro.reduce((s, b) => s + contar(Object.values(visiveis(b)), id), 0);
/** Formas são aprendidas e não acabam. Cristais, gatilhos e glifos são objetos. */
const semLimite = id => PECAS[id] && PECAS[id].tipo === 'forma';

function recusar(p, pai, d, tipo) {
  const P = PARTES[tipo], abaixo = p[passo3(passo3(pai, d), 5)];
  if (P.banco && d !== 4) return 'O banco vai em cima de uma peça.';
  if (abaixo && PARTES[abaixo[0]].banco) return 'Aí em cima já senta alguém.';
  if (P.banco && Object.values(p).some(b => b[0] === tipo)) return 'Um banco desses por máquina.';
  if (ESTOQUE && ESTOQUE.ligado && sobraPeca(tipo, p) <= 0) return `${P.nome}: não sobrou nenhum.`;
  return recusarAntes(p, pai, d, tipo);
}
/** A dupla já tem cristais para este efeito? Serve para a Oficina só falar do que dá para fazer. */
const sabeEfeito = ef => temDe(ef) > 0 || Object.entries(FUSOES).some(([par, r]) => r === ef && par.split('+').every(id => temDe(id) > 0));
/** Trocar uma peça por outra igual não gasta nada, e a que sai volta para o estoque. */
function temCristal(k, id) {
  if (!ESTOQUE.ligado || semLimite(id) ? temDe(id) || !ESTOQUE.ligado : sobraMagia(id) > 0) { if (!semLimite(id) && sobraMagia(id) === 1 && est.peca === id) setTimeout(() => { if (est.peca === id && sobraMagia(id) <= 0) { est.peca = null; tudo(); } }); return true; }
  SOM.tocar('aviso', .3, 1.5);
  setTimeout(() => { const t = $('#tira'); t.className = 'erro'; t.innerHTML = `<b>${PECAS[id].nome}: não sobrou nenhum.</b><span>Os cristais são os mesmos para as quatro magias.</span>`; });
  return false;
}
const conhecidas = grupo => Object.keys(grupo).filter(id => temDe(id) > 0), listaMagia = () => conhecidas(PECAS), listaPecas = () => conhecidas(PARTES).filter(id => id !== 'fornalha');
const etiqueta = (id, livres) => `<i class="conta ${livres > 0 ? '' : 'zero'}">${livres}<small>/${temDe(id)}</small></i>`;

function paletaObra() {
  const c = lidas[of.slot].carga;
  $('#paletaO').innerHTML = GRUPOS_P.map(([g, n]) => {
    const L = listaPecas().filter(id => PARTES[id].grupo === g); if (!L.length) return '';
    return `<h3>${n}</h3><div>${L.map(id => { const b = PARTES[id], livres = sobraPeca(id); return `<button class="peca placa ${of.peca === id ? 'on' : ''} ${livres <= 0 || c + b.carga > LIMITE_CARGA ? 'caro' : ''}" data-parte="${id}" data-g="${g}" aria-pressed="${of.peca === id}"><img src="${ICO['p_' + id]}" alt="" draggable="false"><span>${b.nome}</span>${etiqueta(id, livres)}</button>`; }).join('')}</div>`;
  }).join('') || '<p class="vazio">Nenhuma peça ainda.</p>';
}
function paleta() {
  $('#paleta').innerHTML = [['cristal', 'Cristais'], ['forma', 'Formas'], ['gatilho', 'Gatilhos'], ['glifo', 'Glifos']].map(([t, n]) => {
    const L = listaMagia().filter(id => PECAS[id].tipo === t); if (!L.length) return '';
    return `<h3>${n}</h3><div>${L.map(id => { const livres = sobraMagia(id); return `<button class="peca placa ${est.peca === id ? 'on' : ''} ${!semLimite(id) && livres <= 0 ? 'caro' : ''}" data-peca="${id}" data-tipo="${t}" aria-pressed="${est.peca === id}"><img src="${ICO[id]}" alt="" draggable="false"><span>${PECAS[id].nome}</span>${semLimite(id) ? '' : etiqueta(id, livres)}</button>`; }).join('')}</div>`;
  }).join('');
}
