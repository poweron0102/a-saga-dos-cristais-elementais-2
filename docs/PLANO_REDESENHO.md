# Plano: levar o redesenho para o jogo

Junta o que foi decidido nas conversas de magia, construções, HUD, fases e relevo com os protótipos de cada uma, e diz em que ordem isso entra no código em Rust. Escrito em 23/12/2026. **Atualizado em 24/12/2026** com o relevo dos mapas, a mira em 3D e as travessias de magia no rio. **Em 25/12/2026 o prólogo inteiro (etapas 0 a 5) entrou no jogo**, no ramo `redesenho-prologo`, e espera você jogar e aprovar.

Quando este plano e outro documento discordarem, vale este plano. [REGRAS.md](REGRAS.md) tem as regras da vila e dos setores de hoje e as decididas para as fases que vêm. [MVP_ARCHITECTURE.md](MVP_ARCHITECTURE.md) descreve a base técnica. A história e as falas foram refeitas em 28/12/2026 e estão em [HISTORIA.md](HISTORIA.md).

Marcas: **[decidido]** você confirmou. **[sugestão]** é minha e pode mudar.

## Situação em 25/12/2026

| Etapa | Situação |
|---|---|
| 0 a 5, até o fim do prólogo | No jogo. Regras em `src/game/rules/`, mapa e roteiro em `src/game/prologue/`, tela em `src/game/prologue/view/`. O robô joga o mapa inteiro nas três dificuldades |
| 6 | Começou em 01/01/2027: a cidade nova está no jogo, com os moradores, a chegada, as três missões de antes do 1º Veio, o pátio de treino e o quadro de desafios. Falta o seu aval |
| 7 a 9 | Não começaram. Os setores ainda usam as regras, a HUD e os modelos antigos |

**Diferente do que o plano previa:**
- O código novo ficou em pastas próprias, e não por cima dos arquivos da tabela da seção 5. Assim o jogo antigo continua inteiro da vila em diante até a troca.
- As perguntas 1, 2, 3 e 8 da seção 8 seguiram a sugestão: o Grimório abre na luta e pausa, a cura fica em `H`, a dica da primeira vez é ícone com tecla, e no canal do prólogo só gelo frágil e raízes atravessam. Dá para mudar.
- Na Oficina e no Grimório, o painel "Ao vivo" dos protótipos, com a simulação rodando, não entrou. No lugar há um cartão com a peça ou a runa escolhida.
- A Caldeira segue o que você pediu depois do protótipo: sem pernas, anda com os braços, cospe fogo de perto pela barriga, bebe com a mão em forma de canudo, solta vapor bem mais longe (desde 27/12, pela mão, ver abaixo) e, com uma mão, anda devagar aos pulinhos. Fogo, água e vapor usam as partículas e a água do jogo.

### O prólogo num mapa só

**[decidido]** Acabaram os níveis com teleporte: o prólogo é um mapa contínuo, do portão ao coração da Forja, e os elementos da Mine ficam espalhados, cada um num lugar que combina com ele. O resto desta parte é **[sugestão]**, para você vetar jogando.

| Área | O que a Mine acha | Como se passa para a próxima |
|---|---|---|
| 1. O portão | já vem com Fogo | o portão da abertura, com as raízes que o Fogo queima e a escada atrás dele |
| 2. A pedreira, nova | **Terra**, e o Grimório abre | a estrada afundou em cima de terra fofa: Terra ergue cada trecho de volta |
| 3. O ferro-velho | | a rachadura do beco dá na estrada que sobe a serra |
| 4. O passo dos ventos, novo | **Ar** e a forma Sopro | o vento gira o moinho, que abre a porta para a escadaria |
| 5. O canal | **Água**, numa nascente, e um Bloco | portão do canal |
| 6. A garagem | | porta de carga: só abre com o peso do carro e dos dois |
| 7. A fuga | | o túnel desce até a lava, e a Caldeira irrompe da boca dele |
| 8. O coração da Forja | | |

- **A caverna de magma não precisou ficar separada.** O túnel da garagem entra na montanha, e a câmera gira dentro dele.
- **Regras novas:** Terra ergue terra fofa e Explosão quebra rocha, como martelo, serra e barril (ver "Um verbo por elemento", na seção 3). Ar gira moinho. Inimigo de onda que foi parar onde não há caminho volta por um portal depois de 8 s, para a luta não ficar presa.
- **Martelo em três golpes:** segurar ou clicar no tempo emenda. A batida (10) trava ou deixa tonto, com 30% de chance para cada; a varrida (12) pega em arco e faz as duas coisas em 90% das vezes; a marretada (28) pega em área e arremessa em 80%. Parar 0,6 s volta ao primeiro, e esquivar não. Esquiva apertada até 0,2 s antes do golpe chegar vira contra-ataque com o escudo: arremessa quem atacou e devolve pedra. Regras em `src/game/rules/hammer.rs`.
- **Segredos:** agora são sete. Os novos são "Poço da pedreira", "Beirada do passo" e "Pedra bamba". Dá para voltar a pé e buscar todos até entrar na porta de carga.
- **Save** guarda a área. O antigo, de seis salas, abre na área equivalente.

**Falta para a prova da etapa 5:** você jogar e aprovar. Jogo a dois e controle físico só foram testados pelo laboratório.

### A fuga e a luta da Caldeira, revistas em 27/12/2026

**[decidido]** depois de você jogar. Os números são **[sugestão]**.

- **Câmera da fuga:** o carro fica no meio da tela, ela no alto, e a metade de baixo é caminho.
- **Pista:** pelo menos 9 blocos entre dois buracos de lados opostos, setas pintadas bem antes de cada aperto. O carro raspa na beirada, desvia de pilar e nunca para.
- **Mine na pista:** só **Terra**, que ergue o trecho afundado. Sem ela, sobra uma beirada estreita. Gelo e fogo não abrem caminho ali. Ela também quebra no ar a pedra arremessada.
- **Ataques na fuga:** três brasas cuspidas pela barriga e a pedra, sempre com o lugar marcado à frente. Sem vapor.
- **O dano da fuga vale:** tudo entra na placa da barriga, que é um quarto da vida. É o limite de 25%, e ela chega à luta do jeito que ficou.
- **Fogo é da barriga, vapor é da mão.** Uma mão bebe no canal e a outra varre a arena com o jato. Do lado do canudo ele não chega. Vapor gasta água: fora do canal ela solta só o que guardou.
- **Sem um braço,** o vapor sai pelo ombro, e ela gira o corpo para apontar. **Sem os dois,** não há mais água: só o fogo da barriga e as labaredas dos ombros, que a fazem rodar pela arena. Bateu num pilar, fica tonta.
- **Movimento:** ela rodeia a dupla, troca de canal para beber, ganhou um pulo que cai em área e escolhe o golpe pela distância, sem repetir o último.
- **Aviso:** todo ataque trava a mira de 0,72 s (Difícil) a 1 s (Leve) antes de bater, com brilho, som e marca do tamanho exato do golpe.
- **Vida no topo:** o retrato dela, que perde as peças, e uma barra em quatro quartos: placa, braço, braço e Fornalha. As camadas do retrato saem de `tools/retrato_caldeira.py`.

### Os controles, refeitos em 27/12/2026

**[decidido]** Só no prólogo, por enquanto. A vila e os setores seguem com o mapa antigo. A tabela completa está no [README](../README.md#jogar-o-prólogo).

- **Cada controle só comanda o próprio herói.** Sozinho, o que o parceiro faz se pede pelo direcional: ← → escolhem a magia ou a máquina, ↓ faz o pedido. Com conversa no ar, ↓ passa a fala.
- **No carro, sozinho,** dirigir e lançar magia funciona igual com os dois heróis. A dois, um dirige e o outro lança.
- **A dois, um menu só:** Oficina e Grimório continuam compartilhados. Antes de começar, a tela "Quem é quem" diz qual aparelho joga com cada herói.
- **Na tela, só os botões do aparelho de quem os lê.**

**[sugestão]** para você vetar jogando:

- Sem inclinar a alavanca da mira, a magia procura o inimigo por perto e depois o bloco à frente que reage a ela. Sem nada em volta, o pedido do Rudeus vai no martelo dele, e a magia lançada do carro vai nas armas do carro.
- Com a Caldeira bebendo, gelo e raízes lançados pelo controle vão na mão que está na água, a única que eles prendem.
- O Dardo mirado num bloco à vista acerta esse bloco, mesmo atrás de uma pedra baixa, e o que mergulha numa beirada para no chão antes de cair para fora. Vale também no mouse.
- Descer do carro, sozinho, leva os dois.
- Controle desligado pausa o jogo, e outro controle pode tomar o lugar dele.

## 1. De onde vem cada parte

| Parte | Protótipo | Texto | Conversa | Situação |
|---|---|---|---|---|
| Magia da Mine | [grimorio.html](../prototipos/magia/grimorio.html) | [magia](../prototipos/magia/PROPOSTA.md) | Reformular sistema de magia | Usada em todos os protótipos seguintes |
| Máquinas do Rudeus | [arsenal.html](../prototipos/arsenal/arsenal.html) | [arsenal](../prototipos/arsenal/PROPOSTA.md) | Reformular construção do Rudeus | Aprovado |
| Carrinho em campo e Relicário em pente | [carrinho.html](../prototipos/carrinho/carrinho.html) | [carrinho](../prototipos/carrinho/PROPOSTA.md) | 31/12/2026 | **Jogabilidade recusada em 31/12/2026.** Fica só como histórico. No lugar, o carro voltou a caçar sozinho, com uma cabeça nova (ver [as regras](REGRAS.md#o-carrinho-e-o-relicário)) |
| HUD | [hud.html](../prototipos/hud/hud.html) | [hud](../prototipos/hud/PROPOSTA.md) | Redesign da HUD | Aprovada |
| Prólogo, bancos, estoque, fuga, chefe em partes | [prologo.html](../prototipos/prologo/prologo.html) | [prologo](../prototipos/prologo/PROPOSTA.md) | Ajuste de fases para Mine e Rudeus | **Aprovado em 23/12/2026** |
| Relevo dos mapas, mira em 3D e contorno | na engine: `CRISTAIS_MAPA=1 cargo run --features lab` | [relevo](../prototipos/relevo/PROPOSTA.md) | 24/12/2026 | **Aprovado em 24/12/2026** |
| Setores, Reator e Aurélia | não tem | [regras](REGRAS.md#3-decididas-para-as-fases-que-vêm) | Ajuste de fases para Mine e Rudeus | Regras decididas, fases em texto |

`prototipos/oficina` foi rejeitado e fica só como histórico.

**Se dois protótipos discordam, vale o mais novo.** O prólogo já junta os outros três, então ele é a referência de como tudo se sente na mão. O de relevo manda no visual, na câmera e na altura.

**Três regras deste plano mudam o que os protótipos do navegador fazem**, porque foram decididas depois deles: altura do chão, roda que não sobe bloco e o que cada magia faz no rio (receita, duração e peso). Estão na seção 3.

## 2. Anotado depois de jogar o prólogo

O protótipo não será mais alterado. Os dois pontos entram direto no jogo.

### Grimório trancado no chefe

**O que aconteceu:** para soprar o Rudeus na garagem, você desmontou a magia de gelo. Na luta da Caldeira precisou dela de novo, e o Grimório não abria.

**Causa:** os menus ficam fechados durante qualquer luta. No chefe só abrem depois que a dupla cai. Com um cristal de cada, a garagem obriga a desmontar justamente a magia que o chefe pede.

**No jogo [sugestão]:**
1. Grimório e Oficina abrem a qualquer momento fora da fuga e das cenas, inclusive no chefe, com o jogo pausado.
2. Para não virar truque, o que foi mexido durante a luta volta em espera: 3 s para magia, a espera normal para máquina.
3. Teste automático: chegar à Caldeira sem a magia de gelo, montá-la durante a luta e prender o braço.

Isso muda a regra antiga, de configurar só fora de combate, que ainda vale na vila e nos setores.

### Fácil demais, falta seletor de dificuldade

**[decidido]** O jogo terá seletor. **[sugestão]** de como:

| | Leve | Normal | Difícil |
|---|---|---|---|
| Referência | o protótipo como está | acima do protótipo | para quem domina as montagens |
| Dano na dupla | 100% | 140% | 190% |
| Vida dos inimigos e das partes | 100% | 125% | 150% |
| Inimigos por leva | 100% | 120% | 140% |
| Aviso vermelho no chão | 100% do tempo | 85% | 70% |
| Estrago nas máquinas | Leve | Normal | Pesado |
| Caldeira na fuga | como está | aproxima 25% mais rápido | aproxima 50% mais rápido |

- Escolhe ao começar e troca quando quiser, no menu de pausa. O padrão é Normal.
- **Não muda:** vãos, enigmas, estoque, segredos, recompensas e falas.
- Os números são ponto de partida. Quem decide é você jogando a etapa 5.

## 3. O que está decidido

### Magia
- Quatro magias prontas, um botão cada. Acabou escolher runa antes de atacar.
- Construir é encaixar no círculo: **o que encosta, liga**. Formas, cristais, gatilhos e glifos.
- O elemento age sobre o material do cenário: rio, raiz, rocha, vento, terra fofa.
- Cristais são contados, e a conta é uma só para as quatro magias.

### Um verbo por elemento
Decidido em 26/12/2026, porque na pedreira a Terra quebrava uma pedra e a ponte aparecia em outro lugar.

| Magia | O que faz no cenário |
|---|---|
| Fogo | queima e derrete |
| Água | apaga e molha |
| Ar | empurra e gira |
| **Terra** | **ergue terra fofa** **[decidido]** |
| **Explosão** (Fogo + Ar) | **quebra rocha** **[decidido]** |
| Estilhaços (Terra + Ar) | corta raízes, não quebra rocha **[sugestão]** |
| Magma (Fogo + Terra) | vira pedra, não quebra rocha **[sugestão]** |

- **Terra fofa** é um material com cara própria: escura, com torrões, brotos verdes e pedaços do calçamento tortos em cima. Só ela sobe, o trecho inteiro de uma vez, com quem estiver nela, e fica no alto para sempre. Basta 1 cristal. **[decidido]** que é só ela, e não qualquer chão de terra.
- **Na pedreira:** a escada da cava cedeu, e a Terra a devolve. É a primeira vez, pequena e sem queda. Depois vem a estrada afundada, com três trechos da mesma terra.
- **Pedra que tomba:** pedra alta, inclinada sobre o vão e rachada no pé. Quebrou o pé, ela tomba e vira passarela. A do passo dos ventos fica **fora do caminho principal** **[decidido]** e leva ao baú "Pedra bamba", com 1 cristal de Ar **[sugestão]**.

### Teste de todo enigma
**[sugestão]** Um enigma só entra se passar nos cinco:
1. O que se acerta é o que muda, e no mesmo lugar.
2. O material reage igual no jogo inteiro, e como na vida real.
3. Dá para ver o que o lugar era antes de quebrar.
4. A primeira vez é pequena e sem perigo.
5. A solução cabe numa frase sem "aí o jogo...".

### Magia no rio
Cada casa de rio atingida muda e passa a dar para pisar. **[decidido]**

| Magia | Cristais na forma | O que aparece | Quanto dura | A pé | Veículo |
|---|---|---|---|---|---|
| **Gelo frágil** | 1 Água + 1 Ar | Bloco de gelo | 10 s, ou até o fogo derreter | passa | **quebra** |
| **Gelo duro** | 2 Água + 2 Ar | Bloco de gelo | 20 s, ou até o fogo derreter | passa | **passa** |
| **Terra** | 2 Terra | Banco de areia | 8 s | passa | **atola:** entra e fica preso, sem atravessar |
| **Raízes** | 1 Água + 1 Terra | Ponte viva | Não acaba, mas pega fogo | passa | **quebra** |
| **Magma** | 2 Fogo + 2 Terra | Pedra | Não acaba | passa | **passa** |

- **Gelo em forma de bloco**, de 1 × 1. As placas de seis lados dos protótipos do navegador saem.
- **[sugestão]** Os detalhes que faltavam:
  - Receita menor que a da tabela não muda o rio: 1 Terra, ou 1 Fogo + 1 Terra. A magia continua valendo contra inimigos.
  - 2 Água + 1 Ar, ou o contrário, continua gelo frágil.
  - Dá para saber qual gelo é só de olhar: o frágil é claro, fino e com trincas; o duro é azul fechado e sem trinca. A textura atual, com trincas de seis lados, é trocada.
  - O que quebra estala antes de ceder, e aí a máquina cai na água. Golem também quebra.
  - Quando o banco de areia some, a máquina atolada cai na água. Sopro de Ar ou um empurrão a tira antes disso.
- **O que cabe no prólogo:** só gelo frágil e raízes. O círculo de 7 casas aceita 2 cristais por forma, e o prólogo dá 1 de Ar e 1 de Terra. Gelo duro e Magma no rio pedem o círculo de 19 casas e mais cristais. Como cada um usa 4 do estoque, levar um deles é abrir mão de outra magia.

### Máquinas
- Combate primeiro. Fornalha no centro, peça gruda em peça, **encaixou, funciona**. Sem tubo e sem eixo.
- Projeto salvo cai do céu: segurar `1` a `4`, soltar monta.
- Cada peça amassa, fica em brasa e cai. Sem a Fornalha, a máquina entra em pane e explode.
- Relicário guarda a magia inteira. A forma da magia age em qualquer máquina, e a máquina muda a magia. **Mudou em 31/12/2026:** magia só entra na máquina pelo Relicário (ver [as regras](REGRAS.md#o-carrinho-e-o-relicário)).
- Banco do piloto e banco de carona são peças. Sem banco, ninguém sobe.
- Peças são contadas, e a conta é uma só para os quatro projetos.
- **Roda sobe meia laje e não sobe um bloco.** Escada de lajes e rampa são rota de máquina. Barranco de um bloco é só para quem está a pé.

### HUD
- Um kit por canto, vida em volta do retrato, teclas só ao segurar `Q`.
- Título por 2,75 s, kits somem 6 s depois da última ação.
- Ícone com número em vez de texto. A lista de comandos do `Q` é a exceção.

### Fases
- Tutorial sem instrução escrita. Quem comenta o obstáculo são os dois.
- Chefes em partes, e uma parte pode ter um jeito próprio de ser atingida.
- Máquinas inimigas. Aurélia usa uma cópia da sua, e o fim é um conserto.
- Fuga com a câmera para trás.
- Peças chegam por setor e pelas missões da cidade. As mais fortes só se acham, nos abrigos da Aurélia. A lista está nas [regras](REGRAS.md#o-que-se-ganha-e-quando).
- O caminho principal pode exigir o que já foi dado. Cada setor tem pelo menos dois caminhos que pedem algo de outro.

### Mapas com altura
- Referência visual: Minecraft Dungeons. Ninguém pula. Até 1 bloco se sobe andando, e de 1,5 para cima é parede.
- Quantidade de relevo: a do protótipo.
- **[decidido]** O jogo continua com a textura pintada de hoje. A de blocos em pixel (Pixel Perfection) foi testada e recusada. O protótipo de relevo ainda abre com ela; a tecla `4` mostra a pintada, que é a que vale.
- **Há caminhos por onde veículo não passa:** barranco de um bloco, gelo frágil, raízes e banco de areia.
- **Queda de até 3 blocos não machuca a dupla.** Inimigo arremessado do alto sofre dano.
- Câmera com perspectiva leve, no lugar da ortográfica.
- O inimigo na mira ganha contorno, e a mira vale em qualquer altura: conta o corpo, não o chão atrás dele.
- **[sugestão]** O sol passa para a esquerda da tela, para cada degrau ter um lado claro e outro escuro, como no protótipo.
- **[sugestão]** Acima de 3 blocos a beirada segura quem anda.
- **[sugestão]** As regras de montagem e a mira no controle estão na [proposta](../prototipos/relevo/PROPOSTA.md), seções 3 e 4. As principais: o mapa sobe para longe da câmera, a arena é quase plana e nada alto fica do lado de cá da luta.

### O que sai do jogo atual
Fila de runas, os três tipos fixos de lançamento, Prisma, trancas prismáticas, totens, grade 3×3×3, Mini-balista, Vaporizador, Sentinela, janela com runa certa nos chefes e frase de instrução por etapa. A grade 5×5×5, que estava prevista, também sai.

### O que fica
Vila, 13 memórias, setores em qualquer ordem, músicas e sons, modelos e texturas, opções gráficas, ajuste automático de resolução e jogo a dois no mesmo computador.

**A história não fica.** Do começo ao fim do prólogo vale [HISTORIA.md](HISTORIA.md). As cenas, as falas e o texto das memórias da vila em diante ainda contam a antiga e serão refeitos.

## 4. Onde o jogo e os protótipos batem de frente

| Conflito | Proposta [sugestão] |
|---|---|
| `Q` é a cura no jogo e "ver tudo" na HUD nova | `Q` vê tudo. A cura vai para `H`, e segurar cura o aliado |
| Os protótipos não têm a cura dos heróis, que você decidiu no começo do projeto | Mantém, com recarga longa. A recuperação fora de luta do prólogo continua |
| Carga: 16 no prólogo, 30 no arsenal | 16 por projeto e 32 em campo no prólogo. Cada cristal de setor aumenta, até 30 e 60 |
| Sucata, que hoje paga a construção | Sai. O estoque já limita. Perder a máquina custa só tempo |
| Melhoria "Carga" na forja da vila | Vira venda de peças |
| Câmera lenta ao mirar máquina, com dois jogadores | Tempo normal no jogo a dois |
| Fuga com dois jogadores | Um dirige, o outro atira. É o que ela já pede |
| Casa do mapa: 2 unidades no jogo, 1 nos protótipos | Passa a 1. Todas as medidas testadas usam essa escala |
| Os protótipos do navegador são planos | A altura entra por cima. Salas, caminhos, falas e segredos aprovados não mudam |
| Projeto salvo cai do céu, então um caminho só a pé não barra a máquina: a dupla sobe e chama outra lá em cima | A máquina só cai onde cabe inteira, num chão do mesmo nível e que aguente o peso. Onde a máquina não deve chegar, a passagem e o que vem depois são estreitos |
| O caminho principal às vezes pede máquina, como na garagem e na fuga | Ali sempre existe rota de lajes. Barranco e travessias que não aguentam veículo fecham só atalhos e caminhos secundários |
| Lança-chamas temperado com Gelo faz a própria ponte enquanto anda | Com gelo frágil, a máquina quebra a ponte que acabou de fazer. Só vale com gelo duro, e a máquina precisa andar antes dos 20 s |
| Nos protótipos a máquina passa em qualquer travessia, e Terra e Magma pedem menos cristais | Vale a tabela "Magia no rio", na seção 3 |
| Controle: nenhum protótipo tem | Desenhado na etapa 4. A magia já tem proposta: RT, LT, RB e Y |

## 5. Como construir

**Trabalhar num ramo separado.** O jogo atual continua funcionando em `main` até o prólogo novo ficar pronto. No meio do caminho o ramo não terá os setores antigos.

**Portar as regras, não reinventar.** As regras dos protótipos estão separadas da tela e já foram testadas na mão. Elas passam para Rust como funções puras, e a tela é refeita com os modelos do jogo.

**Provar que ficou igual.** Um script roda casos nos protótipos e grava o resultado: magias compiladas, encaixes aceitos e recusados, velocidade e Carga de máquinas. Os testes em Rust leem esses arquivos e comparam. Ficam fora da comparação, porque mudaram de propósito, as travessias do rio e tudo que depende de altura. Esses ganham testes próprios.

**Altura desde a primeira linha.** A etapa 1 já troca a casa de 2 para 1 unidade e refaz o terreno. Hoje 7 arquivos prendem todo mundo na altura zero, e mexer neles uma vez só sai mais barato.

**Duas plantas por mapa**, do mesmo tamanho: uma com o tipo da casa, como hoje, e outra com a altura contada em meias lajes.

**Física própria, como no protótipo.** O texto do arsenal sugeria usar o `avian3d` para as máquinas. Mudei de ideia: o jogo desligou essa parte por desempenho, e a física que você aprovou é a do protótipo, um corpo por máquina. O `avian3d` continua só para consultas de colisão.

**Toda máquina e toda magia têm dono desde o primeiro dia.** Dupla, inimigo ou peça. É isso que permite a Caldeira, a Aurélia e o Relicário sem refazer nada.

**Dificuldade é um recurso único**, lido por inimigos, chefes, avisos e máquinas. Nada de número solto pelo código.

### De arquivo para arquivo

| Protótipo | Destino no jogo |
|---|---|
| `magia/src/magia.js` | `magic/mod.rs`, regras do círculo |
| `magia/src/mundo.js` | `combat.rs`, formas e gatilhos, e `campaign/terrain.rs`, tabela de elemento por material |
| `arsenal/src/maquina.js` | `constructs/grid.rs`, encaixe por face |
| `arsenal/src/batalha.js` | `constructs/mod.rs`, `enemies.rs` e `heroes/mod.rs` |
| `arsenal/src/encanto.js` | módulo novo `constructs/encanto.rs` |
| `arsenal/src/pecas3d.js` | `visuals/models.rs` |
| `arsenal/src/montagem.js`, `magia/src/tela.js` | `ui/config.rs` e `ui/config/view.rs` |
| `hud/src/hud.js` | `ui/hud.rs` |
| `prologo/src/pecas.js` | módulo novo `estoque.rs` e `persistence.rs` |
| `prologo/src/caldeira.js` | `bosses.rs` |
| `prologo/src/diretor.js`, `salas.js` | `campaign/director.rs`, `campaign/stages.rs` e `campaign/script.rs`. `tutorial.rs` deixa de ser um caso à parte |
| `prologo/src/fuga.js` | módulo novo `campaign/fuga.rs` e `camera.rs` |
| `visuals/relief/land.rs`, já em Rust | `maps.rs`: altura, degrau, queda e tabuleiro de ponte |
| `visuals/relief/paint.rs`, já em Rust | `visuals/dungeon.rs` |
| `visuals/relief.rs` e `outline.wesl`, já em Rust | `camera.rs`, `intent.rs` (mira) e `visuals/mod.rs` (contorno) |

## 6. As etapas

Cada etapa termina com algo que dá para jogar ou ver, e com os testes passando.

### Etapa 0: preparar
- Guardar no git o protótipo de relevo e esta versão do plano. Os outros protótipos já estão salvos.
- Criar o ramo e o script que grava os casos de comparação.
- **Prova de desempenho** no seu notebook, **em cima do mapa com relevo**: 25 inimigos e 2 máquinas de blocos simples na tela, 1280×720 no Médio. A meta é 60 quadros por segundo.
- Antes da prova, aliviar a paisagem fora da área de jogo. Só o mapa, sem horda nem HUD, já leva de 15,5 a 17 ms por quadro, e o limite é 16,7 ms.

**Pronto quando:** a prova passa, ou sabemos quantos inimigos cabem. O resultado limita o tamanho das hordas de todas as fases.

### Etapa 1: o mundo reage
- Casa de 1 unidade **com altura**: degrau, escada de lajes, barranco, queda e ponte com passagem por baixo.
- Abismo, espeto, rio, raiz, rocha rachada e barril.
- Câmera e sol do protótipo de relevo.
- Inimigos acham caminho subindo e descendo.
- **Avisos vermelhos que se dobram sobre os degraus.** É a parte visual que ainda não foi testada, então vem primeiro.
- Inimigos com peso, arremesso, queda e estados. Entram Rato, Escudeiro e Pavio curto.
- Recurso de dificuldade.

**Pronto quando:** numa sala de teste, o Rudeus joga um autômato no espeto, no buraco e do alto de um mirante, e um aviso no meio da escada se lê bem.

### Etapa 2: a magia da Mine
- Regras do círculo, sete formas, três gatilhos, oito glifos, seis fusões.
- Quatro botões, e a Mine controlada pelo jogo escolhendo entre as quatro.
- Tabela única de elemento sobre material.
- As cinco travessias do rio, com as receitas e durações da seção 3. Quem quebra ou atola é o peso, então a regra já fica pronta para as máquinas da etapa 3.
- Mira em 3D com mouse e controle, e contorno no alvo.

**Pronto quando:** as magias de comparação dão o mesmo resultado do protótipo, dá para congelar o rio, queimar raiz e soprar o Rudeus, e um Dardo acerta um Lançador 3 blocos acima.

### Etapa 3: as máquinas do Rudeus
- Encaixe por face, física, Fornalha, 18 peças do arsenal, os dois bancos, piloto e carona.
- Quebra, pane, conserto e recolher.
- Roda na laje, parada no barranco de um bloco, rojão que salta barranco e queda da máquina.
- Peso sobre as travessias: gelo frágil e raízes quebram, areia atola, gelo duro e pedra seguram.
- A máquina chamada só cai onde cabe, no mesmo nível.
- Relicário e as combinações com a magia. **Entra depois da etapa 2 porque depende dela.**

**Pronto quando:** os 15 projetos do arsenal vencem a mesma briga dos testes de lá, um carro sobe a escada de lajes e para no barranco, e o mesmo carro afunda no gelo frágil e nas raízes, atola na areia e atravessa o gelo duro e a pedra.

### Etapa 4: menus, HUD e estoque
- Oficina e Grimório novos, com contagem de peças e abertura durante a luta.
- HUD nova, com arcos no chão e tempos num lugar só.
- Save novo, com o antigo guardado à parte. Projetos antigos não têm como ser convertidos.
- Comandos de controle.

**Pronto quando:** você monta, testa e luta sem ler nenhum texto na tela.

### Etapa 5: o prólogo inteiro
- As seis salas do protótipo, com as mesmas falas, segredos e dois caminhos fechados, agora com planta de alturas. Em 25/12/2026 viraram um mapa só, com duas áreas novas (ver a situação, no começo). Em 28/12/2026 as falas passaram a ser as de [HISTORIA.md](HISTORIA.md). "O canal" parte do protótipo de relevo.
- Da garagem até o fim da fuga, rota de lajes o tempo todo, para o carro passar.
- A fuga e a Caldeira em partes.
- Seletor de dificuldade e as correções da seção 2.
- O robô do protótipo vira teste automático, nas três dificuldades.

**Pronto quando:** você joga e aprova. **É a parada mais importante do plano.** Só depois disso o ramo substitui o jogo atual em `main`.

### Etapa 6: a cidade
**Começou em 01/01/2027. [decidido]** A cidade é nova e usa as regras do prólogo. A ordem:

1. **Em blocos simples, para andar e vetar.** Feito e aprovado em 01/01/2027: a cidade inteira por fora, a taverna, a oficina fechada e o porão dela. **[decidido]**
2. **Visual.** Feito em 01/01/2027, à espera do aval: casas, guildas, torre, cristais partidos, interiores e o céu com as serras atrás da praça. A cidade está apagada, e cada bairro acende com o Veio dele: Fogo a noroeste, Água a sudoeste, Terra a sudeste e Ar a nordeste. Só a taverna tem luz desde o começo.
3. **Moradores e chegada.** Feito em 01/01/2027, à espera do aval: do portão até a separação. Os oito moradores têm modelo próprio. Os figurantes são montados na hora, com as peças de [figurantes.ron](../assets/data/figurantes.ron), que sai da [ficha deles](../prototipos/blender/figurantes/ficha.md) por `tools/figurantes.py`.
4. **As três missões de antes do 1º Veio,** com os prêmios. Feito em 01/01/2027, à espera do aval. Com as três prontas vem a tela de "continua". As falas curtas e as de passagem são **[sugestão]** e estão na [história](HISTORIA.md#falas-curtas-da-cidade-sugestão).
5. **Pátio de treino e quadro de desafios.** Feito em 02/01/2027, à espera do aval. O pátio fica entre a muralha do sul e a rua, a oeste do portão. Tem um abismo no meio, estacas de dois lados, seis barris e quatro alçapões, de onde saem os autômatos que os guardas trouxeram da montanha. A escada da muralha sobe de dentro dele, e lá de cima se joga alguém para a queda derrubar. O sargento solta cinco treinos, e o quadro ao lado mostra os 17 desafios. Os prêmios e os treinos estão nas [regras](REGRAS.md#o-pátio-de-treino).

- **Sem vozes ainda.** As falas da cidade saem só no texto até serem aprovadas e gravadas.
- **A sopa esfria em 58 s** no Normal, 93 s no Fácil e 46 s no Difícil. Se esfriar, a Odete esquenta de novo, e nada se perde. **[sugestão]**
- **A oficina fechada só abre com a missão do Tico.** As patas da Faísca brilham no chão até a porta. **[sugestão]**
- **Seis interiores. [decidido]** Taverna, oficina e porão agora; biblioteca e depósito depois do 1º Veio; torre depois do 2º. Ao porão só se desce por dentro da oficina, nunca direto da rua. A tela escurece na porta, sem carregar nada.
- **Ninguém cai para fora do mapa.** A estrada por onde a dupla chega continua até sumir de vista, e uma parede que não se vê segura quem tenta voltar. **[decidido]**
- **Povoado de fora do muro. [decidido]** O morro da cidade desce do portão para o sul em patamares, com colinas dos dois lados, casinhas de aldeões e uma horta. Ali só há moradores com conversa de passagem, nada para fazer.
- **Torre e guildas altas, na proporção da vista da montanha. [decidido]** Na praça a câmera vira para a torre e mostra ela inteira, entre as duas guildas. O Conclave é largo e é um prédio só: corpo comprido, pórtico de colunas no meio e a cúpula em cima dele. **[decidido]** Depois a vista do prólogo é que se adapta à cidade de verdade: feito em 01/01/2027, nos dois mirantes e no menu.
- **Toda saída leva a algum lugar que se vê.** A do Fogo entra num túnel na encosta, a da Água acompanha o rio para o sul, e as da Terra e do Ar seguem pelas colinas. **[sugestão]**
- **As quatro saídas ficam fechadas** e a história para num "continua" até o primeiro setor novo existir. **[decidido]** A vila e os setores antigos saíram do caminho de quem joga, mas ficam no código até lá.
- **Encolher os modelos para a web** fica para a etapa de otimização. **[decidido]**

O que ainda entra aqui:
- As falas da vila são reescritas: as de hoje contam a história antiga e citam prisma, runa e sucata.

**Pronto quando:** dá para sair do prólogo, fazer as três missões e testar um projeto no pátio.

### Etapa 7: os quatro setores
Um por vez, cada um com 3 fases, chefe em partes e dois caminhos que pedem outro setor. Gelo duro e Magma no rio são bons candidatos para esses caminhos: levam o carro a um lugar visto cedo, e só se alcança depois.

| Ordem [sugestão] | Setor | Por quê |
|---|---|---|
| 1 | Aquedutos | Reaproveita rio, gelo e a fuga |
| 2 | Fornalha | Lava é variação do rio. Fogo em cadeia já existe |
| 3 | Torres | Vento e abismo já existem. O chefe voador é o desafio |
| 4 | Catacumbas | A bola de pedra é o item mais novo |

Como o jogador escolhe a ordem, cada setor é testado como primeiro e como último.

**Pronto quando:** você aprova cada setor antes de eu começar o próximo.

### Etapa 8: Reator, Aurélia e fim
*(Desatualizado: o Reator e a plataforma de quatro andares deram lugar à perseguição e luta final na Forja Velha; ver [HISTORIA.md](HISTORIA.md#9-a-revelação-no-quarto-veio) e [REGRAS.md](REGRAS.md#a-arma-e-as-fases-de-cada-setor).)*
- Plataforma com quatro andares, cada um misturando dois setores.
- Aurélia pilotando, tecendo e com a cópia da sua máquina. Fim por conserto.

**Pronto quando:** a cópia funciona com qualquer projeto válido, não só com os prontos.

### Etapa 9: acabamento
- Equilíbrio nas três dificuldades, com gente jogando.
- Jogo a dois e controle físico, que nunca foram testados com gente.
- Desempenho de todas as fases e versão para Windows, com teste num Windows de verdade.
- Atualizar REGRAS e HISTORIA.

## 7. Riscos

| Risco | O que fazer |
|---|---|
| Horda pesada demais para o notebook | Medido na etapa 0, antes de desenhar fases. O mapa com relevo e a textura pintada gasta cerca de 2,4 ms a mais de placa de vídeo que a sala 1 de hoje. O quadro inteiro chega a 18 ms, acima dos 16,7 ms de 60 quadros. **Otimizar o mapa vem antes da horda** |
| Altura atrapalhar a leitura da luta | Arena quase plana, avisos dobrados no chão e contorno no alvo. Conferido na etapa 1, antes das fases |
| Jogador não saber por onde o carro passa | Escada e rampa têm sempre a mesma cara, e barranco também. Conferido com você na etapa 3 |
| A sensação mudar ao sair do navegador | Mesmos números, casos de comparação e você testando nas etapas 2, 3 e 5 |
| O ramo ficar longo sem nada jogável | Sala de teste a partir da etapa 1 |
| Mine controlada pelo jogo resolver o enigma sozinha | Regra do prólogo: ela só age no obstáculo quando você pede |
| Fases dos setores só existem em texto | Sala simples, sem arte, para você jogar antes de eu decorar |

## 8. Falta você decidir

Nada aqui impede as etapas 0 a 2. O número diz quando preciso da resposta.

1. **Grimório no meio da luta** abre pausando, como na seção 2? (etapa 4)
2. **Cura dos heróis** continua, em `H`? (etapa 4)
3. **Dicas da primeira vez:** ícone com a tecla, como no prólogo, ou tecla com nome, como na lista do `Q`? (etapa 4)
4. **Façanhas:** resolvido em 01/01/2027. Ficam num quadro no pátio de treino, e cada uma dá um prêmio.
5. **Setores:** testo as salas novas direto no jogo, sem arte, ou você prefere um protótipo no navegador antes, como até aqui? Sugiro direto no jogo, porque as peças já vão existir. (etapa 7)
6. **Loja:** resolvido em 01/01/2027. Não há loja nem moeda. As peças fortes só se acham, e o quadro de desafios dá o resto.
7. **Segundo cristal de Ar**, que libera o gelo duro: resolvido. Vem do segredo do passo, no prólogo, e das Torres.
8. **Canal do prólogo:** na versão aprovada, Terra e Magma também atravessavam. Com as receitas novas, só gelo frágil e raízes, e as falas do banco de areia e da calçada de lava ficam para depois. Tudo bem, ou o prólogo ganha mais um cristal de Terra para manter a areia? Sugiro deixar só os dois. (etapa 5)
