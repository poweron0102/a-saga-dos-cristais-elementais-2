// As salas do prólogo: mapa e roteiro. Nada na tela diz o que fazer. Quem comenta o obstáculo são os dois.
const CARRINHO = montar3(['0,0,0', F, 'bloco'], ['0,0,0', D, 'roda'], ['0,0,-1', D, 'roda']);
const CARRO_SERRA = montar3(['0,0,0', F, 'bloco'], ['0,0,0', D, 'roda'], ['0,0,-1', D, 'roda'], ['0,0,-1', F, 'serra']);
const CARRO_DUPLA = montar3(['0,0,0', F, 'bloco'], ['0,0,0', D, 'roda'], ['0,0,0', T3, 'bloco'], ['0,0,1', D, 'roda'], ['0,0,-1', F, 'serra'], ['0,0,0', C, 'piloto'], ['0,0,1', C, 'carona']);
const FRIA = { piso: 0xa6bfdc, topo: 0x93a6d0, lado: 0x7f8fc0, fundo: 0x0a1424, ceu: 0x0a1424 }, FERRUGEM = { piso: 0xc9b3a6, topo: 0xb08d86, lado: 0x9a7480, fundo: 0x140e1c, ceu: 0x120d1a }, AQUATICA = { piso: 0x9cc4c8, topo: 0x7ba6b4, lado: 0x628ca4, fundo: 0x08161f, ceu: 0x07141d }, BRASA = { piso: 0xc49a90, topo: 0xa8706c, lado: 0x8f5560, fundo: 0x1a0a10, ceu: 0x16090f };
const projetoTem = (...ids) => of.livro.some(p => ids.every(id => noProjeto(p, id)));
const comDica = (rudeus, mine = rudeus) => HUD.darDica(sala.mine ? mine : rudeus, true);

const SALAS = [
  {
    nome: 'Portão da Forja', sobre: 'Prólogo', tema: FRIA, musica: 'aventura',
    mapa: [
      '#########f.....f#########', '##########.....##########', '##########GGGGG##########',
      '#.......................#', '#....3.............3....#', '#.......................#', '^...........4...........^', '^.....##.........##.....^', '^.....##.........##.....^', '^.......................^',
      '#........       ........#', '#..3.....       .....3..#', '#........       ........#',
      '^.......................^', '^....E.............E....^', '#.......................#', 'f.......................f', '#.......................#',
      '##########RRRRR##########', '##########RRRRR####....##', '##########RRRRRRRRRR.9.##', '##########RRRRR####....##', '##########RRRRR##########',
      '#.......................#', '#.......................#', '#....1.............1....#', '^.......................^',
      '^........       ........^', '^........       ........^', '^........       ........^',
      '^.......................^', '#...........1...........#', '#.......................#', 'f.......................f', '#.......................#', '#.......................#',
      '##########.....##########', '##########.r.m.##########', '##########.....##########', '#########################',
    ],
    *roteiro(P, m) {
      P.bau(m.marca('9'), { fogo: 1 }, { segredo: 'Canto das raízes', ao: () => P.dizer('fogo2', 'M: Um cristal de fogo solto! Isso não se acha em qualquer esquina.', 'R: Achou nessa.') });
      m.guardaRaiz = true; P.junto(P.guarda('a', [['automato', 3]], ['1'])); P.junto(P.guarda('b', [['automato', 4], ['lancador', 1]], ['3', '4']));
      yield 1.2; P.dizer('chegada', 'R: Só pra deixar claro: eu vou na frente.', 'M: Ótimo. Assim você acha as armadilhas primeiro.');
      yield 2.2; HUD.darDica('andar', true);
      P.junto(function* () { yield () => m.herois.some(h => h.z < 34.5); P.dizer('dormindo', 'M: Autômatos da guarda. Estão dormindo.', 'R: Que bom. Eu sou ótimo em acordar gente.'); });
      P.junto(function* () { yield () => m.mobs.some(b => b.turma === 'a' && !b.dorme); HUD.darDica('pe', true); });
      P.junto(function* () { yield () => m.tocados.espeto; P.dizer('espeto', 'M: Você mirou no espeto?', 'R: Claro que mirei.', 'M: Você nem viu o espeto.'); });
      P.junto(function* () { yield () => m.tocados.buraco; P.dizer('buraco', 'R: Olha só. O buraco faz metade do serviço.'); });
      yield () => !m.mobs.some(b => b.turma === 'a'); m.guardaRaiz = false; P.ganhou();
      P.marca = { x: 12.5, z: 22.5 }; const abriu = () => m.queimou || m.casas.filter(c => c.b === 'R').length < 24;
      P.junto(function* () { yield 4; if (!abriu()) comDica('pedir', 'lancar'); });
      yield* P.pista('raizes', abriu, [1, 'R: O portão virou jardim. Cortar isso vai levar o dia inteiro.', 'M: Raiz seca. Eu não acenderia nem uma vela perto disso.'], [13, 'R: ...Você anda com uma vela do tamanho do meu braço.', 'M: Isso se chama Dardo de Fogo. E eu só estou esperando você pedir.'], [18, 'M: Uma faísca numa ponta e ela corre até a outra. Raiz é assim.']);
      yield abriu; if (m.queimou) P.dizer('queimou', 'R: Avisa antes!', 'M: Avisei.'); yield () => !m.casas.some(c => c.fogo > 0); P.marca = null;
      P.junto(function* () { yield () => m.at(19, 20).b !== 'R'; P.dizer('canto', 'M: O fogo foi olhar aquele canto antes da gente.'); });
      P.junto(function* () { yield () => m.mobs.some(b => b.mob === 'lancador' && !b.dorme); P.dizer('pedrada', 'R: Aquele ali joga pedra.', 'M: Então devolve.'); if (!sala.mine) HUD.darDica('escudo', true); });
      yield () => !m.mobs.some(b => b.turma === 'b'); P.ganhou(); yield .5; m.abrir('G'); P.marca = { x: 12.5, z: 1 }; P.dizer('portao1', 'R: O portão abriu sozinho.', 'M: Ou alguém cansou de ouvir a gente bater.');
    },
  },
  {
    nome: 'O ferro-velho', tema: FERRUGEM, musica: 'aventura',
    mapa: [
      '#########f.....f#########', '##########.....##########', '##########CCCCC##########', '##########CCCCC##########',
      '#.......................#', '#..4.................4..#', '#.......................#', '^.......................^', '^.....##.........##.....^', '^.....##.........##.....^', '^.......................^', '#..4.................4..#', '#.......................#', 'f.......................f',
      '##########GGGGG##########', '##########.....##########',
      '#.......................#', '#.2...................2.#', '#.......................#', '#...........X...........#', '#.......................#', '#......i................#', '#.....................2.#', '#####...................#', '#.9.C...................#', '#####...................#', '#.......................#',
      '##########.....##########', '##########.r.m.##########', '##########.....##########', '#########################',
    ],
    *roteiro(P, m) {
      P.bau(m.marca('9'), { bloco: 2 }, { segredo: 'Nicho rachado', ao: () => P.dizer('bloco2', 'R: Dois blocos inteiros! Isso segura muita pancada.') });
      const x = m.marca('X'), velha = m.largar(CARRINHO, x.x, x.z, .25, 0); velha.nome = 'Carrinho'; P.marca = { x: x.x, z: x.z, y: 1.6 };
      yield () => m.perto(x, 7);
      yield* P.pista('velha', () => velha.fase === 'viva', [.4, 'R: Espera. Isso aqui é uma Fornalha das antigas.', 'M: Isso aqui é ferro-velho.', 'R: Ainda tem brasa lá dentro. Só precisa de incentivo.'], [13, 'M: Vai fazer carinho nela ou vai consertar?', 'R: Conserto é carinho. Com martelo.']);
      yield () => velha.fase === 'viva'; P.marca = null; Object.assign(ESTOQUE.tem, { fornalha: 9, bloco: temDe('bloco') + 1, roda: 4 }); of.livro[0] = copiar(CARRINHO); P.tem.oficina = true; reler(); fotografar();
      P.dizer('acordou', 'R: Bom dia!', 'M: Rudeus. Ela está olhando pra mim.'); yield 2.4; P.dizer('ratos', 'M: E o chão está se mexendo.', 'R: Ratos de corda! Deixa com ela.'); yield 1.6;
      P.junto(function* () { yield () => m.maqs[0] && m.inteireza(m.maqs[0]) < .6; P.dizer('roida', 'M: Estão comendo as rodas dela!', 'R: Então eu ponho de volta. É pra isso que serve martelo.'); });
      yield* P.luta([[['rato', 9]], [['rato', 12]]], ['2']); yield .8;
      P.dizer('faltacorte', 'R: Viu isso? Passou por cima de tudo!', 'M: Passou. Só não cortou nada.'); const serra = P.item(m.marca('i'), 'serra'); P.marca = { x: serra.x, z: serra.z, y: 1.4 };
      yield P.pego(serra); P.marca = null; P.dizer('serra', 'R: Uma serra! E a frente dela está vazia, coitada.', 'M: Você está falando de um carrinho.'); P.novaObra = true; yield 1.5; comDica('oficina');
      P.junto(function* () { yield () => sala.mine; HUD.darDica('andar', true); });
      yield () => projetoTem('serra') && est.aba === 'sala'; HUD.largarDica('oficina'); yield .6; m.abrir('G'); P.esperaMontar = true;
      P.dizer('ceu', 'R: Agora sim. Quando eu chamar, ela cai do céu. Sai de baixo.', 'M: Do céu. Claro. Por que não do céu?'); P.marca = { x: 12.5, z: 12 };
      yield () => m.herois.some(h => h.z < 13); P.marca = null; P.volta = { x: 12.5, z: 17.5 };
      yield* P.luta([[['rato', 10], ['automato', 4]], [['automato', 6], ['rato', 12]]], ['4']); P.esperaMontar = false;
      const furou = () => !m.casas.some(c => c.b === 'C' && c.j < 5); P.marca = { x: 12.5, z: 3.6, y: .8 };
      yield* P.pista('beco', furou, [1.2, 'M: Beco sem saída.', 'R: Parede rachada não é parede. É porta com preguiça.'], [12, 'R: Umas marteladas ou uma serra. O que chegar primeiro.']);
      yield furou; P.marca = { x: 12.5, z: 1 }; if (!P.segredos.has('Nicho rachado')) P.dizer('nicho', 'M: Tinha outra rachadura dessas perto da entrada, sabia?');
    },
  },
  {
    nome: 'O canal', tema: AQUATICA, musica: 'aventura',
    mapa: [
      '#########f.....f#########', '##########.....##########', '##########GGGGG##########',
      '#####...................#', '#.8.D.......5...........#', '#####...................#', '#......##.......##......#', '#......##.......##......#', '#...3..............3....#', '#.......................#', '#.....4.....4.....4.....#',
      '#~~~~~~~~~~~~~~~~~~~~~~~#', '#~~~~~~~~~~~~~~~~~~~~~~~#', '#~~~~~~~~~~~~~~~~~~~~~~~#', '#~~~~~~~~~~~~~~~~~~~~~~~#',
      '#................~~~~~~~#', '#..1.............~~~.9~~#', '#................~~~..~~#', '#...........i....~~~~~~~#', '#.......................#', '#..1.................1..#', '#.......................#', 'f.......................f', '#.......................#',
      '##########.....##########', '##########.r.m.##########', '##########.....##########', '#########################',
    ],
    *roteiro(P, m) {
      const i = m.marca('i'); P.bau(m.marca('9'), { agua: 1 }, { segredo: 'Ilhota', ao: () => P.dizer('agua2', 'M: Outro de água. O canal devolve o que leva.') }); P.bau(m.marca('8'), {}, { preso: true });
      const cristais = ['agua', 'terra', 'ar', 'sopro'].map((id, k) => P.item(i, id, 1, [-1.8, -.6, .6, 1.8][k]));
      P.junto(P.guarda('n', [['lancador', 2], ['automato', 3]], ['3', '4']));
      P.junto(function* () { yield () => m.perto({ x: 6, z: 4.5 }, 3.5) && !m.vivos().length; P.dizer('bobina', 'R: Porta de bobina. Sem raio, ela não abre.', 'M: Raio eu não faço.', 'R: Eu faço. Quando achar uma bobina.'); P.vistos.add('Porta de bobina'); });
      yield 1.6; P.dizer('fundo', 'R: Fundo. E armadura não boia.', 'M: Você também não.'); P.marca = { x: i.x, z: i.z, y: 1.4 };
      yield () => cristais.some(o => !m.itens.includes(o)); P.marca = null; yield () => cristais.every(o => !m.itens.includes(o)); P.tem.grimorio = true;
      P.dizer('quatro', 'M: Água, terra e ar. Quem larga isso no chão?', 'R: Quem saiu correndo.', 'M: Com o meu fogo são os quatro. E quando dois encostam na mesma magia, viram outra coisa.', 'R: Outra coisa boa?', 'M: Outra coisa.'); yield 3; if (!sala.mine) P.dizer('troca', 'M: Me dá um minuto com o livro.'); P.livro = true; HUD.darDica(sala.mine ? 'grimorio' : 'andar', true);
      P.junto(function* () { yield () => sala.mine; if (!P.abriuLivro) { yield .3; HUD.darDica('grimorio', true); } });
      const passou = () => m.herois.some(h => !h.caiu && !(h.queda > 0) && h.z < 11);
      P.junto(function* () { yield () => m.casas.some(c => c.over); const t = m.casas.find(c => c.over).over.tipo; if (t === 'gelo') P.dizer('gelo', 'M: Anda. Gelo não espera ninguém.'); if (t === 'terra') P.dizer('terra', 'R: Você fez um banco de areia.', 'M: De nada. Ele não dura.'); if (t === 'raiz') P.dizer('raiz', 'R: Essa ponte está viva?', 'M: Um pouco.'); if (t === 'pedra') P.dizer('pedra', 'R: Você derramou lava no rio.', 'M: E agora é uma calçada.'); });
      P.junto(function* () { yield () => m.rudeus.noAr && m.rudeus.z < 15 && !m.rudeus.monta; P.grita('voou', 'R: AAAAAH!', 'M: Funcionou!'); });
      yield* P.pista('rio', passou, [9, 'R: Dá pra endurecer um rio?', 'M: Dá pra fazer coisa pior com um rio. Eu só preciso de um jeito mais largo de jogar.'], [24, 'M: Água e vento, no mesmo sopro... isso esfria.', 'R: Esfria quanto?', 'M: Uns dez segundos de "quanto".'], [40, 'M: Ou terra. Ou raiz. O rio aceita quase tudo, ele não é exigente.']);
      yield passou; yield () => !m.mobs.some(b => b.turma === 'n'); P.ganhou(); P.volta = { x: 12.5, z: 9 }; yield .8;
      P.dizer('doOutroLado', 'M: Chegou mais gente. Do outro lado.', 'R: Autômato não nada. Estamos salvos.'); const antes = m.tocados.rio || 0;
      P.junto(function* () { yield 7; if ((m.tocados.rio || 0) > antes) return; P.dizer('isca', 'R: Eles ficam ali parados, olhando. Faz uma ponte pra eles.', 'M: Por que eu faria... ah.'); yield () => m.mobs.some(b => { const c = m.em(b.x, b.z); return c && c.b === '~'; }) || (m.tocados.rio || 0) > antes; yield .5; P.grita('derrete', 'R: Agora! Esquenta!'); });
      P.junto(function* () { yield () => (m.tocados.rio || 0) >= antes + 3; P.dizer('assustadora', 'R: Você é assustadora.', 'M: Obrigada.'); });
      yield* P.luta([[['automato', 9]]], ['1']); yield .6; const b = P.bau(m.marca('5'), { onda: 1 }, { ao: () => P.dizer('onda', 'M: Uma página do Conclave! Magia que sai para todos os lados.', 'R: Inclusive para o meu?', 'M: Principalmente.') }); P.marca = { x: b.x, z: b.z, y: 1 }; m.abrir('G'); yield P.pego(b); P.marca = { x: 12.5, z: 1 };
    },
  },
  {
    nome: 'A garagem', tema: FERRUGEM, musica: 'aventura',
    mapa: [
      '#########.......#######################', '########f.......f######################', '#########.......#######################', '#.......................###############', '#...........P...........###############', '#.......................###############',
      '#          bbb          ###############', '#          bbb          ###############', '#          bbb          ###############',
      '#.......................###############', '#.......................###############', '#..2.................2..###############', '^.......................###############', '^....##...........##....###############', '^....##....E.E....##....###############',
      '^.......................        ......#', '#.......................        ......#', '#.......................        ...7..#', '#.......................        ......#', '^.......................        ......#',
      '^....##...........##....###############', '^....##...........##....###############', '#.......................###############', '#..2.................2..###############', '#.......................###############',
      '##########HHHHH########################', '##########.....########################', '#.......................###############', '#.......................###############', '####....................###############', '#9.C........i...........###############', '####....................###############', '#.......................###############',
      '##########.....########################', '##########.r.m.########################', '##########.....########################', '#######################################',
    ],
    *roteiro(P, m) {
      P.bau(m.marca('9'), { placa: 2 }, { segredo: 'Atrás da parede', ao: () => P.dizer('placa', 'R: Blindagem! Isso vai na frente de quem eu gosto.', 'M: Da Fornalha.', 'R: ...Da Fornalha.') }); P.bau(m.marca('7'), {}, { preso: true });
      P.junto(function* () { yield () => m.herois.some(h => h.x > 18 && h.z > 14 && h.z < 21) && !m.vivos().length && !m.filaMobs.length; P.dizer('longe', 'R: Tá vendo aquele baú?', 'M: Estou vendo o buraco na frente dele.', 'R: Com um empurrão bem forte...', 'M: Um dia. Hoje não.'); P.vistos.add('Baú do outro lado'); });
      const b = P.bau(m.marca('i'), { piloto: 1, carona: 1, bloco: 1 }); P.marca = { x: b.x, z: b.z, y: 1 }; yield P.pego(b); P.marca = null;
      P.dizer('bancos', 'R: Um banco! De couro! Com mola!', 'M: São dois.', 'R: ...O outro é de carona.', 'M: Eu não vou a pé atrás dessa coisa.'); P.novaObra = true; yield 2.5; comDica('oficina');
      const pronto = () => projetoTem('piloto', 'carona') && est.aba === 'sala';
      yield* P.pista('semBanco', pronto, [22, 'M: Você colocou um lugar pra mim, não colocou?', 'R: Estou pensando onde.'], [30, 'R: Cada um no seu banco, em cima do carro. Não tem segredo.']);
      yield pronto; HUD.largarDica('oficina'); m.abrir('H'); P.esperaMontar = true; P.dizer('sobe', 'R: Banco do piloto, banco de carona. Sobe.', 'M: Isso tem cinto?', 'R: O que é cinto?');
      P.junto(function* () { yield () => m.rudeus.monta; P.esperaMontar = false; HUD.darDica('dirigir', true); });
      yield () => m.herois.some(h => h.z < 24.2); P.volta = { x: 12.5, z: 27.5 }; SOM.tocar('rugido', .5, .7); P.dizer('horda', 'M: Rudeus. Conta comigo: um, dois, três...', 'R: Para de contar e acende alguma coisa!');
      P.junto(function* () { yield 9; if (!m.maqs.some(o => o.ef)) P.dizer('tempera', 'M: Posso esquentar essa serra?', 'R: Pode. Só não esquenta o volante.'); });
      yield* P.luta([[['rato', 12], ['automato', 5]], [['automato', 8], ['lancador', 2], ['rato', 8]]], ['2']); P.volta = { x: 12.5, z: 11 }; P.esperaMontar = false;
      const baixou = () => m.ponte > 0; P.marca = { x: 12.5, z: 4.5, y: .8 };
      P.junto(function* () { yield () => m.rudeus.noAr && !m.rudeus.monta && m.rudeus.z < 10; P.grita('voo', 'R: AAAAAH! VOCÊ PODIA TER AVISADO!', 'M: Eu disse "confia"!'); });
      yield* P.pista('ponte', baixou, [1.5, 'R: A alavanca da ponte ficou do lado de lá. Genial.', 'M: Fica ali na beirada.', 'R: Por quê?', 'M: Confia.'], [16, 'M: Só preciso de vento. Vento puro, sem nada mais encostado nele.', 'R: E eu preciso saber pra quê.'], [22, 'R: Se eu abaixar o escudo, até uma brisa sua me derruba.', 'M: É mais ou menos esse o plano.']);
      yield baixou; P.dizer('baixou', 'R: Pronto. Agora passa todo mundo. Inclusive as rodas.'); P.marca = { x: 12.5, z: 1.4 };
      const juntos = () => m.rudeus.monta && m.mine.monta; P.junto(function* () { yield () => m.herois.some(h => h.z < 5) && !juntos(); P.dizer('ape', 'R: Esse corredor não acaba nunca. A pé, eu não vou.', 'M: Nem eu. Traz o carro.'); });
      P.podeSair = juntos;
    },
  },
  { nome: 'Corre', tema: BRASA, musica: 'chefe', fuga: true, mapa: null, roteiro: (P, m) => roteiroFuga(P, m) },
  {
    nome: 'Coração da Forja', tema: BRASA, musica: 'aventura', altura: 19,
    mapa: [
      '##########f.....f##########', '###########.....###########', '###########GGGGG###########', '#.........................#', '#............5............#', '#.........................#', '#.....##...........##.....#', '#.....##...........##.....#', '#.........................#',
      '#~~~...................~~~#', '#~~~...................~~~#', '#~~~...................~~~#', '#~~~...................~~~#', '#~~~...................~~~#', '#~~~...................~~~#', '#~~~...................~~~#', '#~~~...................~~~#',
      '#.........................#', '#.....##...........##.....#', '#.....##...........##.....#', '#.........................#', '#.........................#', '#.........................#',
      '###########CCCCC###########', '###########CCCCC###########', '###########.....###########', '###########.....###########', '###########.....###########', '###########################',
    ].map((l, j) => (j === 13 ? '#~~~.......r.m.........~~~#' : l)),
    *roteiro(P, m) {
      const bau = P.bau(m.marca('5'), { serra: 1, placa: 1 }), bate = f => { m.ev('poeira', { x: 13.5, z: 22, f }); m.ev('pisao', { x: 13.5, z: 24.5, r: .1 }); };
      yield .8; P.dizer('trancou', 'R: A porta segurou.', 'M: Por enquanto.'); P.junto(function* () { while (!m.chefe) { yield 3.4; if (!m.chefe) bate(.35); } });
      yield 3; P.dizer('minuto', 'R: Ela vai derrubar isso. A gente tem um minuto.', 'M: Então arruma essa lata. E eu arrumo o livro.'); P.marca = { x: bau.x, z: bau.z, y: 1 }; yield P.pego(bau); P.marca = null; P.novaObra = P.novaMagia = true; comDica('oficina', 'grimorio');
      yield 15; bate(.5); P.dizer('vem', 'M: Rudeus.', 'R: Eu ouvi.'); yield 1.6;
      P.faixas(true); P.olhar({ x: 13.5, z: 21 }); P.falas = []; yield .7; m.quebrarParede(m.at(13, 23)); m.ev('bum', { x: 13.5, y: 1, z: 23.5, r: 3 }); SOM.tocar('rugido', 1, .6); P.tocar('chefe');
      const C0 = m.chefe = new Caldeira(m, 13.5, 26.4, 0); C0.modo = 'chega'; C0.chega = function (dt) { this.rodando = 4; this.z -= 3.4 * dt; if (this.z < 19.5) { this.modo = 'escolhe'; this.espera = 1.2; } }; C0.recomecar = function () { Object.assign(this, { x: 13.5, z: 19.5, espera: 2, pressao: 0 }); this.boca.aberta = 0; for (const o of this.maos) o.estado = 'solta'; this.mudar('parada'); }; C0.parada = function () { if (this.tm > 20 || m.herois.some(h => h.z > 8.5)) this.mudar('escolhe', { espera: 1.2 }); };
      yield () => C0.modo !== 'chega'; HUD.titulo({ sobre: 'Guardião da Antecâmara', nome: 'Autômato Caldeira' }); yield 2; P.faixas(false); P.foco = null; P.volta = { x: 13.5, z: 6 };
      P.junto(function* () { yield () => C0.modo === 'bebe' && C0.chegou; P.dizer('bebendo', 'R: Ela parou pra beber água?', 'M: É uma caldeira. Sem água, ela derrete.', 'R: Com o braço enfiado no canal até o ombro...'); yield () => C0.bebeu >= 1; if (C0.jaPrendeu) return; P.dizer('bebeu', 'R: Bebeu tudo e ficou mais brava.', 'M: Então, na próxima, ela não tira o braço de lá.'); yield () => C0.bebeu >= 2; if (!C0.jaPrendeu) P.dizer('bebeu2', 'M: Já fiz um rio inteiro virar chão hoje. Um braço é fácil.'); });
      P.junto(function* () { yield () => C0.modo === 'presa'; P.grita('presa', 'M: Prendi! O braço, Rudeus, o braço!'); });
      P.junto(function* () { yield () => C0.maos.some(o => o.parte.som && !C0.jaPrendeu); yield 5; if (C0.bracos.length > 1 && !C0.jaPrendeu) P.dizer('braco', 'R: Esse braço é duro demais. Não faz nem cócega.'); });
      P.junto(function* () { yield () => C0.boca.aberta > 5 && C0.boca.n === 3; P.dizer('boca', 'M: Ela abriu a boca. Isso é falta de educação ou convite?'); });
      P.junto(function* () { yield () => C0.modo === 'tonta' && C0.dura > 3; P.dizer('tonta', 'R: Bateu a cabeça! A Fornalha está à mostra!'); });
      P.junto(function* () { yield () => C0.bracos.length === 1; P.dizer('umBraco', 'R: Um já foi!', 'M: Ela tem outro. E continua com sede.'); for (let i = 0; i < 8; i++) m.filaMobs.push({ t: i * .1, mob: 'rato', x: 13.5, z: 5 }); yield () => !C0.bracos.length; P.dizer('semBraco', 'M: Sem braço ela não bebe.', 'R: E sem beber, ela esquenta. Olha a Fornalha!'); for (let i = 0; i < 10; i++) m.filaMobs.push({ t: i * .1, mob: 'rato', x: i % 2 ? 4.5 : 22.5, z: 4.5 }); });
      P.junto(function* () { yield () => C0.modo === 'pane'; P.grita('pane', 'R: Ela vai explodir! CORRE!'); });
      yield () => C0.fim; P.tocar(null); for (const b of m.mobs) if (b.mob === 'rato') m.matar(b, 'explosao'); m.filaMobs = []; m.imortal = true; yield 1.6; P.falas = []; SOM.tocar('vitoria', .8, 1);
      const r = P.item({ x: limita(C0.x, 6, 21), z: limita(C0.z, 6, 20) }, 'relicario'); P.marca = { x: r.x, z: r.z, y: 1.4 }; P.dizer('dentro', 'M: Tinha uma coisa acesa dentro dela.'); yield P.pego(r); P.marca = null; P.novaObra = false;
      P.dizer('relicario', 'R: É um coração de máquina.', 'M: É um cofre de magia. Cabe uma inteira aqui dentro.', 'R: Então as duas coisas funcionam juntas.', 'M: Não conta pra ninguém.'); yield P.calou(); m.abrir('G'); P.marca = { x: 13.5, z: 1 }; P.fimDoPrologo = true;
    },
  },
];

/** O que a dupla já teria ao chegar em cada sala. Só para pular direto pelo menu de salas. */
const CHEGADA = [
  { tem: { fogo: 1, dardo: 1 }, livro: [{ '1,0': 'dardo', '0,1': 'fogo' }] },
  { tem: {} },
  { tem: { fornalha: 9, bloco: 1, roda: 4, serra: 1 }, obra: [CARRO_SERRA], abre: ['oficina'] },
  { tem: { agua: 1, terra: 1, ar: 1, sopro: 1, onda: 1 }, livro: [{ '1,0': 'dardo', '0,1': 'fogo' }, { '1,0': 'sopro', '0,1': 'agua', '1,-1': 'ar' }], abre: ['grimorio'] },
  { tem: { bloco: 2, piloto: 1, carona: 1 }, obra: [CARRO_DUPLA] },
  { tem: {} },
];
