# Regras do jogo

Só regras e números. A história está em [HISTORIA.md](HISTORIA.md), a ordem do que falta fazer no [plano](PLANO_REDESENHO.md) e os comandos no [README](../README.md). Quando este documento e o plano discordarem, vale o plano. Números conferidos no código em 28/12/2026, menos os marcados como medidos.

O jogo tem hoje **dois conjuntos de regras**. O prólogo usa o novo. A vila, que os menus já chamam de cidade, e os setores ainda usam o antigo, até serem refeitos.

Marcas: **[decidido]** você confirmou. **[sugestão]** é proposta minha e pode mudar.

## 1. Valem no jogo de hoje, do prólogo ao fim dele

O que já está escrito em outro lugar:

| Assunto | Onde |
|---|---|
| Magia em círculo, um verbo por elemento, magia no rio, máquinas, HUD, mapas com altura | [plano, seção 3](PLANO_REDESENHO.md#3-o-que-está-decidido) |
| As oito áreas, o martelo em três golpes, os segredos, a fuga e a Caldeira | [plano, situação](PLANO_REDESENHO.md#o-prólogo-num-mapa-só) |
| Dificuldades | [plano, seção 2](PLANO_REDESENHO.md#fácil-demais-falta-seletor-de-dificuldade). No Difícil, a Caldeira da fuga ficou 40% mais rápida, e não 50% |
| Comandos, jogo a dois, Oficina, Grimório e save | [README](../README.md#jogar-o-prólogo) |

O que só está no código, em `src/game/rules/`:

- **Vida:** 100 para cada um. Sem inimigo por perto há 2 s, e fora da luta da Caldeira, a dupla recupera 14 por segundo. Vencer uma luta devolve 35 na hora.
- **Cair:** quem chega a zero se levanta sozinho em 6 s, com 45 de vida. O parceiro a até 2 blocos acelera isso em 2,5 vezes, e a cura levanta na hora. Se os dois estiverem no chão ao mesmo tempo, a dupla volta ao último ponto de retorno, inteira, e a luta recomeça da primeira leva.
- **Cura:** 45 de vida, em si ou no outro, a qualquer distância. Espera de 24 s.
- **Cair no abismo ou na água:** tira 15 de vida, nunca mata, e devolve ao último chão firme.
- **Mana:** 100, com 15 de volta por segundo. Uma magia custa no máximo 60.
- **Levas:** a próxima entra quando restam dois inimigos ou menos.
- **A dois:** uma câmera só, que mantém os dois na tela. A tela não se divide.

## 2. Valem só na vila e nos setores, que ainda vão ser refeitos

O código está em `src/game/campaign`, `bosses.rs`, `enemies.rs`, `hazards.rs`, `constructs/` e `magic/`. Distâncias em unidades do jogo: uma casa do mapa mede 2.

### Heróis

| | Rudeus | Mine |
|---|---|---|
| Vida | 140 | 100 |
| Ataque | Martelo: 36, ou 53 infundido. Conserta 25 por bloco e apressa a montagem | Projétil 27, Área 43 |
| Defesa | Escudo barra 75 a 80% do dano. Nos primeiros 0,25 s apara: fere e trava quem bateu, e devolve projétil | |
| Recurso | Carga e Sucata | Mana: 100, com 10 por segundo |

- **Esquiva:** 0,19 s sem sofrer dano, uma a cada 1,25 s.
- **Cura:** 45% da vida máxima, em si ou no outro a até 6. Espera de 14 s.
- **Reanimar:** segurar o botão por 1,2 s ao lado de quem caiu. Ele volta com **10% da vida** e 2,5 s sem sofrer dano. Sozinho, o parceiro do computador se levanta depois de 12 s, com 30%.
- **Derrota:** os dois no chão ou, no jogo a dois, um deles caído por 20 s. A dupla volta ao último objetivo concluído.
- A Oficina e o Grimório só abrem fora de combate.

### Afinidade

Água vence Fogo, Fogo vence Ar, Ar vence Terra, Terra vence Água. A vantagem causa 1,5 vez o dano. Um elemento puro contra ele mesmo causa metade. Uma reação leva a vantagem se uma das duas runas a tiver.

### Magia da Mine

Uma ou duas runas, em qualquer ordem, e uma de três formas: **Projétil** (9 de mana), **Área** em volta dela, com raio 3,4 (24) e **Infusão** (18), que carrega por 12 s uma estrutura ou o martelo.

| Runas | Efeito | O que faz |
|---|---|---|
| Fogo | Fogo | Queima por 2,5 s |
| Água | Água | Empurra pouco e esfria |
| Terra | Terra | Prende por 0,6 s |
| Ar | Ar | Empurra longe |
| Fogo + Água | Vapor | Nuvem de 3 s que fere e faz o inimigo errar a mira |
| Fogo + Terra | Magma | Poça de 3 s, e a armadura fica derretida por 5 s |
| Fogo + Ar | Explosão | Área com empurrão forte |
| Água + Ar | Gelo | Congela por 1,8 s |
| Água + Terra | Raízes | Prende por 2 s |
| Terra + Ar | Estilhaços | Atravessa inimigos e ignora escudo |

Cada forma aceita um glifo: Ricochete e Ampliar desde o começo, os outros quatro com os setores.

### Construções do Rudeus

Grade 3×3×3. Cada projeto tem **um Núcleo**, na camada de baixo, e todas as peças ligadas a ele pelas faces. Bloco quebrado sai sozinho, e sem o Núcleo tudo cai.

| Peça | Carga | Sucata | Vida | O que faz |
|---|---|---|---|---|
| Núcleo | 0 | 1 | 80 | Sustenta o projeto |
| Ferro | 1 | 1 | 140 | Blindagem |
| Aço Arcano | 2 | 3 | 320 | Blindagem pesada |
| Prisma | 3 | 2 | 45 | Reparte a magia em dois feixes e acende tranca |
| Vaporizador | 4 | 3 | 60 | Cura 9 a cada 3 s, até 3,3 |
| Bobina | 4 | 4 | 60 | Empurra a cada 1,9 s, até 3,6 |
| Mini-balista | 5 | 4 | 55 | Atira a cada 0,72 s, até 10 |
| Escudo de Campo | 5 | 5 | 70 | Absorve projétil a até 2,6, e sofre metade do dano dele |
| Morteiro | 6 | 6 | 60 | 46 em área a cada 2,7 s, entre 3,5 e 12,5. Não acerta quem voa |

- **Carga:** teto de 16 em campo, mais 2 por cristal e 1 por melhoria. Passou do teto, a estrutura mais antiga é desmontada e devolve metade da Sucata.
- **Sucata:** a fase começa com pelo menos 24. Cada inimigo caído dá 3, cada caixote 5 e cada acerto do martelo 1. Com pouca, volta 1 por segundo.
- Infundida com Água ou Gelo, uma peça sofre só 15% do dano de fogo.

### Fases

Cada setor tem três fases e um chefe, em sequência. Os setores se abrem em qualquer ordem, e o Reator pede os quatro cristais. Os nomes estão no [README](../README.md#campanha).

- Uma fase é uma fila de objetivos: atravessar, totens, trancas, placas, ondas ou chefe. A mecânica do setor aparece segura na primeira fase, combinada na segunda e sob pressão na terceira.
- Na chegada há um respiro. A primeira onda só surge, sempre à frente, quando alguém avança.
- A onda seguinte entra quando resta um inimigo.

| Objeto | Regra |
|---|---|
| Totem | Acende com o elemento ou a reação exata que está gravada nele |
| Tranca prismática | Só acende com feixe repartido num Prisma, a até 20 e sem parede no meio |
| Placa | Aceita herói ou estrutura. Todas ao mesmo tempo, pelo tempo pedido |

### Terreno

| Setor | O que faz | Como lidar |
|---|---|---|
| Fogo | Gêiser, em ciclo de 4 s: 1,2 s de aviso e 1 s de fogo. Tira 18 da dupla e 40 de inimigo | Água ou Gelo o desliga por 8 s |
| Água | Canal fundo, que não se atravessa | Gelo congela um trecho por 10 s. Fogo, Magma e Explosão derretem. Quem está em cima: inimigo que não voa morre, estrutura quebra, herói perde 10 e volta à margem |
| Terra | Rocha rachada fecha o caminho. Na Mina dos Ecos, uma pedra do teto mira quem joga a cada 6 s, com 1,2 s de aviso: tira 25 da dupla e 120 de inimigo | Explosão ou Estilhaços quebram a rocha de uma vez, o martelo em três golpes |
| Ar | Rajada de 1 s a cada 6 s, com 1,2 s de aviso. Não derruba ninguém da beirada | O escudo do Rudeus ancora. Bloco ou parede do lado do vento protege. Chefe e Golem não saem do lugar |

### Inimigos

| Tipo | Vida | Dano | Papel | Onde aparece |
|---|---|---|---|---|
| Autômato | 120 | 15 | Corpo a corpo | Todos |
| Lançador | 75 | 12 | Mantém distância e atira devagar | Todos |
| Vespa | 40 | 10 | Investida curta em linha, voa sobre vãos | Fogo, Ar e Reator |
| Sentinela | 100 | não ataca | Cura os outros, 8 por segundo, e foge | Água e Reator |
| Golem | 340 | 24 | Lento, pisão em volta. A frente barra 42% do dano: dê a volta, ou use Magma ou Estilhaços | As três fases da Terra, a terceira dos outros setores e o Reator |

- Nos setores, a vida deles é 1,35 vez a da tabela, e todos têm o elemento do setor.
- **Para a ordem ser livre,** cada cristal ganho, até três, aumenta a vida de todos em 10% e o dano em 8%. A última onda ganha um Autômato e, a partir de dois cristais, também um Lançador. Com três, o Autômato vem de elite: 1,8 vez a vida e 1,2 vez o dano.
- No Reator valem 1,4 vez a vida e 1,3 vez o dano, seja qual for a conta. Na chefe final só o dano aumenta.

### Chefes

Todos marcam no chão, em carmim, onde vão acertar. Golpe grande tira de 30 a 36, pequeno de 12 a 18, e a Supernova 45. Com metade da vida ganham uma combinação nova. No jogo a dois têm 15% a mais de vida.

**Janela.** Ignara, Maré-Funda e Zéfira abrem uma depois de cada três ataques: 5 s na primeira vez, 4 s nas outras e 3,5 s na segunda metade da luta. A runa certa tira 120, atordoa por 4 s e faz o dano valer 1,8 vez. Perder a janela ainda deixa o chefe ofegante por 1,5 s, com o dano valendo 1,2 vez.

| Chefe | Vida | Ataques | Na segunda metade | Como abrir |
|---|---|---|---|---|
| **Ignara** (Fogo) | 10.500 | Sopro em cone, cinco brasas, investida | A investida deixa rastro de fogo | Janela: ela incha para a Supernova. Serve Água, ou reação com Água. Sem isso, só escapa quem está atrás de pilar ou estrutura |
| **Maré-Funda** (Água) | 9.500 | Seis faixas com uma livre, três bolhas, mordida. Troca de poço | Duas rodadas de faixas seguidas | Janela: cabeça fora d'água. Serve Gelo, Terra, ou reação com Terra |
| **Bragão** (Terra) | 10.500 | Pisão, punho em linha, quatro rochas que viram cobertura por 14 s | O pisão ganha um anel em volta | Não tem janela. São três placas, e cada uma corta 20% do dano. Ar, ou reação com Ar, arranca uma a cada dois acertos, e qualquer outro golpe a cada dez. Sem nenhuma, fica atordoado por 4 s. As placas voltam 20 s depois |
| **Zéfira** (Ar) | 9.000 | Cinco penas em leque, dois tornados que perseguem, mergulho. Voa fora do alcance do martelo | Dois mergulhos emendados | Janela: asas abertas. Serve Fogo, Terra, Raízes, ou reação com Fogo. Aparar três penas também a derruba, por 3 s |
| **Aurélia** (final) | 21.000 | Muda de elemento a cada quarto de vida (Fogo, Ar, Terra, Água) e usa os ataques dos outros quatro, mais um feixe que parede e estrutura barram | No último quarto, mistura os outros elementos | Não tem janela. O escudo deixa passar 15% do dano. Cai com a runa que vence a cor atual, com seis golpes de magia, com feixe no prisma antigo da arena ou sozinho, depois de 15 s |

**Duração, medida antes do redesenho** e não repetida desde então: com os dois heróis no piloto automático, de 73 a 97 s para os quatro primeiros e cerca de 120 s para a final. Gente leva perto do dobro. Para medir de novo: `cargo test --features dev,lab -- --ignored --nocapture equilibrio`.

### Recompensas e moeda

| Setor | Peça do Rudeus | Glifo da Mine |
|---|---|---|
| Fogo | Morteiro | Dividir: três projéteis mais fracos. A Área solta quatro em cruz |
| Água | Escudo de Campo | Eco: a magia se repete mais fraca. A Infusão dura 24 s |
| Terra | Aço Arcano | Atravessar: perfura inimigos e ignora escudo |
| Ar | Bobina | Acelerar: projétil mais rápido e recarga mais curta |

| Fragmentos | Quanto |
|---|---|
| Vespa, Autômato, Lançador, Sentinela, Golem | 1, 2, 2, 3 e 5. Elite vale o dobro |
| Caixote | 2 |
| Memória, uma por fase, 13 no total | 10 |
| Primeira conclusão das três fases e do chefe | 40, 50, 60 e 90 |
| Reator e chefe final | 100 e 300 |

Quatro melhorias, com três níveis cada, a **60, 120 e 200** Fragmentos. O primeiro nível de Carga é de graça. Cair não tira Fragmentos.

| Melhoria | Por nível |
|---|---|
| Vida | 10% a mais para os dois |
| Dano | 10% a mais em tudo. Por dentro, os inimigos nascem com menos vida |
| Mana | 15 a mais, e 1,5 a mais por segundo |
| Carga | 1 a mais |

## 3. Decididas para as fases que vêm

Substituem a seção 2 quando a vila e os setores forem refeitos. Os nomes de lugares e chefes são os do código de hoje e podem mudar com a história. O que sai do jogo antigo está no [plano](PLANO_REDESENHO.md#o-que-sai-do-jogo-atual).

### Regras de toda fase

1. **Obstáculo é material.** Rio, rocha, raiz, lava e vão reagem ao que a dupla tem.
2. **O caminho principal só pede o que a dupla já ganhou. [decidido]** Pode exigir máquina, carona ou gelo, se qualquer rota até ali já tiver dado isso. Como a ordem dos setores é livre, vale o que veio do prólogo e do próprio setor.
3. **Cada setor tem pelo menos dois caminhos que só abrem com algo de outro setor. [decidido]** Aparecem na primeira visita e recompensam a volta.
4. **O terreno é arma.** O que atrapalha a dupla também mata inimigo.
5. **Cada fase tem uma ideia só.** Aparece sem perigo, depois com inimigos, depois virada do avesso.
6. **A novidade vem no começo do setor.** A primeira fase dá as peças, as outras ensinam, o chefe cobra.
7. **Ninguém explica. [decidido]** Quem comenta o obstáculo são os dois, na conversa, e a fala fica mais clara se a dupla demora.

### O carrinho e o Relicário

Decidido em 31/12/2026.

**No jogo:**

- **Sem ninguém no banco, o carro caça sozinho. [decidido]** O arremesso no martelo, o chamado de volta, a derrapagem e o pular fora foram testados no [protótipo](../prototipos/carrinho/PROPOSTA.md) e **recusados**.
- **Ele escolhe um inimigo e fica nele**, procura um caminho em que cabe, para e vira no lugar quando o alvo está ao lado, e só dá ré se travar. Não passa por cima da dupla nem de barril, freia antes de buraco e não persegue ninguém a mais de 15 passos da dupla.
- **Em paz ele segue a dupla** e para perto dela. Se não há caminho, por causa de degrau alto, rio ou vão estreito, espera onde está.
- **Magia não entra no carro, [decidido]** nem o vento o empurra: ela escorre. O que ela faz nos inimigos continua valendo quando o carro bate: congelado estilhaça.
- **Só o Relicário guarda magia. [decidido]** Fica presa a parte que vinha **depois** do nível que o acertou: num Dardo que solta uma Onda, fica a Onda. O nível que bateu se gasta, então magia de um nível só some e nada fica.
- **No prólogo ele não funciona. [decidido]** A dupla o pega antes da fuga, mas só tem magia de um nível. Os gatilhos vêm da biblioteca do Conclave, na cidade.

**Ainda fora do jogo:**

- **Cabeça encostada numa roda [decidido]** faz o carro obedecer a um alvo marcado.
- **O Relicário é um pente de quatro. [sugestão]** Cada magia que a Mine lança ocupa um lugar, e a primeira que entra é a primeira que sai. Hoje ele guarda uma só, com vários usos.
- **A magia sai quando o carro faz alguma coisa. [decidido]** Encostado na Serra, no corte, e na Placa, na pancada: isso já funciona. Faltam a Roda, em rastro, e a Fornalha, que banha o carro inteiro.
- **Não se vende na cidade. [decidido]** Só se acha.

### Régua dos vãos

Medida com [medir.mjs](../prototipos/fases/medir.mjs) no protótipo do navegador, que conta em **passos**. No jogo, um passo mede um bloco e meio (`SCALE`, em `src/game/rules/land.rs`). A coluna em blocos é conta, não medição: confira no jogo antes de desenhar uma fase em cima dela.

| O que atravessa | Passos | Blocos |
|---|---|---|
| Esquiva | 2 | 3 |
| Dardo de Ar, Dardo de Explosão, Selo de Ar | 3 | 4 |
| Sopro de Ar no Rudeus, Mola | 5 | 7 |
| Ventilador | 6 | 9 |
| Carro com Rojão | 6 a 11 | 9 a 16 |

Daí a medida das fases, em passos: até 3 no prólogo, até 4 no caminho principal, 5 e 6 onde o setor já deu a peça, 8 ou mais só em segredo.

**Rio não serve de tranca.** Um Dardo de Magma com Rastro faz nove casas de ponte que não acaba, por uns 22 de mana com a receita de hoje. O rio vale mais como arma: derreter o gelo debaixo de uma horda a afunda inteira.

### O que se ganha, e quando

**As coisas mais fortes só se acham**, em abrigos da Aurélia e em lugares escondidos no caminho dos Veios. **[decidido]** em 01/01/2027; antes elas ficavam só na loja. A quantidade abaixo, os abrigos, os desenhos e as receitas também estão **[decididos]**. As regras de todas essas peças e magias já existem em `src/game/rules/`, mas só as do prólogo são entregues hoje.

Formas e Fornalhas à parte, tudo é contado. Por isso gatilhos e glifos vêm em pares, e armas também, para o espelho da Oficina.

| Prólogo | O que se ganha |
|---|---|
| **Rudeus** | Uma Fornalha, 3 Blocos, 4 Rodas, Serra, os dois bancos, Relicário. Nos segredos, mais 2 Rodas, 3 Blocos e 3 Blindagens |
| **Mine** | Começa com Dardo, Onda e um cristal de Fogo. Acha os outros três cristais e o Sopro. Nos segredos, mais um de Fogo, um de Ar e um de Água. Círculo de 7 casas |
| **Inimigos** | Autômato, Rato, Lançador |

**Missões da cidade**

| Veios | Missão | Prêmio |
|---|---|---|
| 0 | Tico, a Faísca | 2 Rodas e um desenho do Tobias, o **Touro a jato**, achado no porão |
| 0 | Varga, o casaco | Blindagem e **2 Espinhos** |
| 0 | Odete, a sopa | 2 cristais do que a Mine tem menos (no empate, sorteio entre os empatados) e **2 Barris** |
| 1 | Íris, a canção | **2 Guiar**, mais mana e uma receita |
| 1 | Selênio, a biblioteca | **2 Ao tocar, 2 Ao acabar**, círculo de 19 casas e 3 receitas |
| 1 | Brasa, o depósito | **Segunda Fornalha**, 4 Rodas, 2 Blocos e mais dano |
| 2 | O relógio da torre | 2 Rodas, **2 Em pulsos, 2 Repetidoras e um segundo Relicário**, na sala trancada do alto |
| 2 | Nilo, o barco | 2 Blocos e **um Ímã** |
| 2 | Varga, os ratos | 2 cristais do que a Mine tem menos, 2 Blindagens e um desenho |
| 3 | Odete, a mesa | Uma Serra e mais vida |
| 3 | Tico, o carrinho | Blindagem, **2 Molas** e um desenho |

**Setores**

| | Fase 1 | Fase 2 | Fase 3 | Segredos | Inimigo novo |
|---|---|---|---|---|---|
| **Fogo** | 2 Lança-chamas, Selo | 2 Rastro | 2 Rojões | Lança-chamas, Rojão, 2 Barris | Pavio curto |
| **Água** | 2 Bobinas, Elo | 2 Dividir | Ímã | Bobina, 2 Molas, Em pulsos | Escudeiro |
| **Terra** | 2 Punhos, Muro | 2 Atravessar | Canhão | Punho, Canhão, 2 Espinhos | Golem |
| **Ar** | 2 Ventiladores, Órbita | Rotor | 2 Ricochete | 2 Serras, Ventilador, Rotor | Vespa |

- **Toda fase paga também:** 2 Blocos na primeira, 2 Rodas na segunda e 2 cristais do setor na terceira.
- **São seis segredos por setor:** os três da tabela, um com 2 cristais, um com um desenho do Tobias e um com uma receita da Aurélia.
- **Todo guardião solto deixa** 3 cristais do elemento dele e 2 Blindagens, feitas dos ferros que o prendiam. Também aumenta a Carga.
- **Toda estrada até um Veio tem três baús:** 2 Blocos, 2 Rodas e 2 cristais do que a Mine tem menos.

**Abrigos da Aurélia**

Um escondido na estrada de cada Veio. Foi onde ela dormiu e estudou nesses anos. A porta tem a marca e só abre com os dois juntos: Rudeus gira a engrenagem enquanto a Mine acende a runa. Dentro há uma página do diário dela e um desenho do Tobias.

Na Forja Velha não há nada para achar: a dupla só volta lá para a luta final. **[decidido]**

| Abrigo | Rudeus | Mine |
|---|---|---|
| Estrada do Fogo | **Terceira Fornalha** | 2 Ampliar |
| Estrada da Água | 2 Cabeças | 2 Eco |
| Estrada da Terra | **Quarta Fornalha** e mais um Relicário | |
| Estrada do Ar | 2 Repetidoras | 2 Acelerar |

**Desenhos e receitas.** Os desenhos já estão no jogo, no fim da estante da Oficina; o primeiro é o Touro a jato. As receitas ainda não. São papéis que a dupla acha e que montam sozinhos uma máquina ou uma magia, se houver as peças. Os 15 desenhos são os [projetos prontos](../prototipos/arsenal/PROPOSTA.md) do protótipo: 3 na cidade, 4 nos abrigos das estradas e 8 nos setores. As receitas são 12: 4 na cidade e 8 nos setores.

**A conta fecha.** Com tudo isso dá para montar qualquer um dos 15 desenhos, e quaisquer dois ao mesmo tempo, sem comprar nada.

**Sem loja e sem moeda. [decidido]** Hoje a vila antiga vende só melhorias de Vida, Dano, Mana e Carga, pagas com Fragmentos que os inimigos soltam. O prólogo não tem moeda nenhuma. As peças não se gastam, só ficam ocupadas, e por isso não há o que repor. No lugar da loja:

- **Vida, Mana e Dano** continuam com três níveis cada. O primeiro vem das missões da Odete, da Íris e da Brasa.
- **O quadro de desafios do pátio de treino [decidido]** tem as 17 Façanhas, e cada uma dá um prêmio. A divisão é **[sugestão]**:

| Desafios | Prêmio |
|---|---|
| 8 | Uma arma repetida: 3 Punhos, 3 Serras, um Lança-chamas e uma Bobina |
| 6 | Os outros níveis de Vida, Mana e Dano |
| 3 | Mais Carga: 2 por carro e 4 no total |

Quanto vale cada nível **[sugestão]**: Vida, 10% a mais para os dois; Mana, 15 a mais, e 1,5 a mais por segundo; Dano, 10% a mais em tudo.

**De onde vem a Carga. [sugestão]** O prólogo tem limite de 16 por carro e 32 no total. Cada guardião solto soma 2 por carro e 4 no total, o que dá 24 e 48. Os três desafios completam **30 por carro e 60 no total**. Com os guardiões dá para montar 9 dos 15 desenhos. Os outros seis, mais pesados, pedem os desafios.

- **Gatilho só depois do prólogo.** Com 7 casas toda forma encosta na Mine e sai no clique, então o gatilho não liga nada.
- **Um projeto de carrinho por Fornalha. [decidido]** O prólogo dá uma. A segunda é a da Brasa, na cidade. A terceira e a quarta ficam escondidas em dois setores, para quem explora. **[decidido]** Seriam os abrigos do Fogo e da Terra. **[sugestão]**
- **Inimigo vencido se espalha.** Fechou o setor do Fogo, o Pavio curto aparece nos outros. A dificuldade sobe sem fixar a ordem.
- **O círculo de 37 casas** vem com o segundo guardião.
- **Hordas:** a arena do protótipo chama de 8 a 28 inimigos por onda, contra 1 a 6 nos setores de hoje. Com 4, uma máquina acaba a luta antes de ela começar. As salas precisam de cerca do dobro do chão, para um carro fazer curva.

**Estoque.** Tudo é contado, e a conta é uma só **[decidido]**. Não acabam a Fornalha, uma por máquina, e as formas da Mine. Vem mais de missões, fases, baús escondidos, abrigos e desafios.

### Caminhos que pedem outro setor

Os dois do prólogo já estão no jogo, fechados. O resto é **[sugestão]**.

| Onde | O que fecha | O que abre | De onde vem |
|---|---|---|---|
| Prólogo, canal | Porta de bobina | Bobina, ou raio | Água |
| Prólogo, garagem | Baú do outro lado de um vão de 10 blocos | Carro com Rojão | Fogo |
| Fogo | Sacada alta demais | Mola | Água ou cidade |
| Fogo | Parede de basalto inteiro | Punho ou Canhão | Terra |
| Água | Comporta soldada, que pede fogo contínuo | Lança-chamas | Fogo |
| Água | Moinho seco, que pede vento contínuo | Ventilador | Ar |
| Terra | Cofre com porta de bobina | Bobina | Água |
| Terra | Fenda de 8 passos | Carro com Rojão | Fogo |
| Ar | Baú de ferro numa ilha solta | Ímã | Água ou cidade |
| Ar | Balança que só desce com peso de rocha | Muro de Terra | Terra |

### A arma e as fases de cada setor

As ideias de fase são **[sugestão]**, ainda só em texto.

| Setor | A arma | Fase 1 | Fase 2 | Fase 3 |
|---|---|---|---|---|
| **Fogo** | Reação em cadeia: raiz seca leva o fogo até o barril. Lava mata quem cai e vira pedra com Água, Gelo ou Terra | A horda rola barris e Pavios curtos escada abaixo. Martelo, escudo e vento mandam de volta. No topo está o estoque deles | Três caldeiras alimentam os gêiseres, em qualquer ordem. Esfriar desliga, quebrar derrama lava, aquecer demais explode e abre um atalho. Gêiser lança inimigo, herói e carro | Foles sopram fogo na ponte, em ritmo. Dá para ir atrás da Blindagem ou passar de Rojão entre dois sopros. O último gira, e o fogo passa a ser da dupla |
| **Água** | O que cai no rio vai embora. Molhado conduz raio | Escudeiros fecham a única ponte e Lançadores atiram das ilhotas. Congele outro caminho, ou jogue todos na água | Fechar a comporta esvazia a vala, e a briga desce para lá. O melhor é atrair a horda e abrir a comporta | Segunda fuga: o carro desce o canal seco com a enchente e a chefe atrás. A Mine congela a onda para ganhar tempo |
| **Terra** | Desabamento. Rocha rachada abre com martelo, rojão, punho, serra, canhão, barril ou Explosão | Quase tudo quebra. A dupla abre o caminho dela, e o Golem abre o dele | Barulho derruba o teto: Canhão e Barril sim, Serra e Repetidora não. Lute quieto, ou use o barulho para esmagar o Golem | Uma bola de pedra gigante precisa chegar ao portão. Martelo, Punho, carro e vento a empurram, e ela passa por cima da horda |
| **Ar** | A beirada. O vento empurra todo mundo, peso segura e escudo ancora | As pás de um moinho varrem o chão. Qualquer vento as acelera ou inverte | Pista de saltos: vãos de 3 e 4 passos no caminho, de 8 a 11 em segredo | Um anel em volta do abismo, com o vento girando. É sumô: quase ninguém morre de dano |

**O lugar final é a Forja Velha**, pelo outro lado da montanha, e não mais o Reator. Abre com três Veios soltos: o quarto cofre a Aurélia leva, numa perseguição de carro com a câmera para a frente. **[decidido]** Veja a [história](HISTORIA.md#9-a-revelação-no-quarto-veio).

**Só a luta final acontece ali. [decidido]** A plataforma que descia por quatro andares sai. A fuga de carro depois da chefe também: a perseguição já faz esse papel.

### Chefes

- **Chefe tem partes. [decidido]** A parte amassa, fica em brasa e cai, como nas máquinas. Cada parte perdida tira um ataque.
- **Não há runa certa para o chefe todo, [decidido]** mas uma parte pode ter um jeito próprio de ser atingida. O modelo é a Caldeira.
- **A chance se anuncia.** O chefe repete o gesto, e os dois comentam na segunda vez.
- **Sempre há um segundo jeito, mais lento.** Quem não percebeu o truque ainda vence.
- **Cada chefe pune um hábito.**
- **Meta de dificuldade:** a luta aguenta os projetos Bombarda e Muralha juntos, com a Mine recarregando.

O jeito de cada um é **[sugestão]** *(desatualizado em relação a [HISTORIA.md](HISTORIA.md#os-guardiões), onde só caem os ferros/grilhões; o formato final será definido durante a gameplay dos chefes)*:

| Chefe | Pune | Partes | Quando a parte cede |
|---|---|---|---|
| **Ignara** | Encostar: quem fica perto esquenta. A máquina acelera, depois perde peça, e frio resolve | Três placas nas costas e a cauda | Em brasa. Ela esquenta sozinha antes da Supernova, e um choque de frio nessa hora racha a placa. Contra a Supernova vale qualquer cobertura, até uma máquina. O piso afunda na lava aos poucos, e a Mine o refaz |
| **Maré-Funda** | Ficar na margem: ela puxa máquinas para a água | Duas barbatanas e a mandíbula | Fora da água. Congelado quando ela sai, o poço a prende na borda. Ela engole o que estiver na frente, inclusive um carro cheio de barris, e o Ímã serve de anzol |
| **Bragão** | Uma máquina só: ele agarra a mais perto e a atira na dupla | Três placas e os dois braços | Com a mão cheia. Se a máquina que ele agarrou explode ali, a mão abre. Uma isca barata faz ele perder a vez. O braço que cai vira cobertura |
| **Zéfira** | Máquina leve e baixa: a tempestade a leva | As duas asas | Cravada. No mergulho ela prende em Muro, Espinhos ou pilar. No ar, só alcançam Cabeça, tiro alto, Dardo guiado e pena devolvida. O Ímã a puxa para baixo |

**A luta final [decidido]** usa os sistemas de quem joga: a chefe pilota uma máquina, depois luta a pé com as formas que a Mine conhece, depois chama uma **cópia da máquina que a dupla mais usou, com a magia dela no Relicário**. Termina num conserto, e não num golpe: Rudeus com o martelo e Mine com Terra. O terreno muda de setor a cada quarto de vida **[sugestão]**.

### Vila

- O pátio de treino vira a arena do protótipo: chamar inimigos e testar projetos.
- As 17 Façanhas do [arsenal](../prototipos/arsenal/PROPOSTA.md) ficam num quadro, com o desenho do que fazer, e cada uma paga um prêmio, como está em [O que se ganha](#o-que-se-ganha-e-quando) **[decidido]**.

#### O pátio de treino
Está no jogo desde 02/01/2027. Tudo daqui até o fim da seção é **[sugestão]**.

**O quadro.** O prêmio vem na hora, uma vez só, em qualquer lugar do jogo depois da conversa da taverna. Só conta o que a dupla faz, a pé, na magia ou dirigindo: um carro sem ninguém briga sozinho, mas não cumpre desafio.

| Desafio | O que fazer | Prêmio | Já dá? |
|---|---|---|---|
| Buraco adentro | Jogar alguém no abismo | Serra | Sim |
| Espetado | Jogar alguém nos espetos | Vida | Sim |
| Boliche | Acertar um inimigo com outro | Serra | Sim |
| De volta | Devolver com o escudo uma pedrada, e acertar alguém | Vida | Sim |
| Reação em cadeia | Fazer um barril estourar outro | Dano | Sim |
| Estilhaçou | Quebrar um inimigo congelado | Mana | Sim |
| Labareda | Passar com o vento o fogo de um inimigo para outro | Mana | Sim |
| Linha de corte | Dirigindo, derrubar três no corte em dois segundos | Serra | Sim |
| Pouso ruim | Derrotar alguém só com a queda. No plano ninguém morre do tombo: é preciso a altura da muralha | Dano | Sim |
| Por um triz | Salvar com o martelo uma máquina prestes a explodir | Carga | Sim |
| Última viagem | Deixar uma máquina explodir no meio de três inimigos | Carga | Sim |
| Repeteco | Vencer alguém com a magia que a máquina lança | Carga | Depois da biblioteca |
| Bafo de dragão | Passar um Sopro da Mine por um Ventilador | Lança-chamas | Falta a regra do Ventilador |
| Cerca elétrica | Erguer um Muro de Gelo perto de uma Bobina | Bobina | Falta a regra da Bobina e a do Muro |
| Curto-circuito | Acertar três molhados com o mesmo raio | Punho | Falta a regra da Bobina |
| Bigorna | Prensar alguém contra um Muro da Mine | Punho | Falta a regra do Muro |
| Carona | Passar o carro por um Selo e bater em alguém | Punho | Falta a regra do Selo |

Nenhum dos onze que já dão paga arma de setor. Os outros aparecem no quadro com cadeado e com o que falta.

**Os treinos.** O sargento abre os alçapões, e a HUD mostra a leva e o tempo. O melhor tempo de cada treino fica no save. Quantos saem depende da dificuldade.

| Treino | Levas, no Fácil |
|---|---|
| Aquecimento | 4 autômatos |
| Enxame | 12 ratos; 14 ratos |
| Pedrada | 3 lançadores e 2 autômatos; 4 lançadores |
| Patrulha | 6 autômatos e 1 lançador; 6 autômatos e 2 lançadores |
| Tudo de uma vez | 5 autômatos e 8 ratos; 3 lançadores e 5 autômatos; 12 ratos, 6 autômatos e 2 lançadores |

Quem passa 2,5 s fora do pátio encerra o treino. A muralha em cima dele conta como dentro. Cair num treino não é derrota: a dupla levanta do lado de fora, sem contar como queda da história.

### O que ainda precisa ser criado

| Peça do jogo | Para | Situação |
|---|---|---|
| Máquina inimiga que usa as armas da dupla | Reator e luta final | Falta. A Caldeira tem ataques próprios |
| Correnteza e enchente | Água e Reator | Falta. Enchente é o inverso do canal que esvazia |
| Lava que mata e vira pedra | Fogo e Reator | Falta. No prólogo ela é só cenário |
| Bola de pedra | Terra e Reator | Falta. Nenhum corpo rola solto hoje |
| Pavio curto, Escudeiro, Golem e Vespa nas regras novas | Os quatro setores | Falta |
| Golem que quebra parede | Terra | Falta |
| Rajada que move máquina e derruba da beirada | Ar | Falta. A dos setores de hoje só empurra herói e inimigo |
| Quadro de desafios | Vila | Feito, à espera do aval. Seis desafios esperam peça, forma ou a biblioteca |

Ficam para depois de tudo: jogo a dois pela internet e trilha orquestral.

## 4. Desempenho medido na vila e nos setores

Até 23/12/2026, antes do redesenho, no laboratório em `--release`, numa Radeon 610M, com a placa de vídeo esperada a cada quadro. É um cenário pessimista. O custo dos mapas com altura está na [proposta de relevo](../prototipos/relevo/PROPOSTA.md#6-desempenho-no-seu-notebook).

| Cena | Quadros por segundo |
|---|---|
| Fases e chefes, 1280×720, Médio | 69 a 101 |
| Vila, 1280×720, Médio | 81 |
| Oficina aberta, 1280×720 | 122 |
| Vila, 1920×1080, do Mínimo ao Ultra | 75, 54, 56, 42 e 31 |

Vale para qualquer medição nesse notebook:

- CPU e placa de vídeo dividem a mesma energia. Quentes, a CPU cai de 4,2 para 2 GHz e a placa alterna entre 533 e 1900 MHz. A mesma cena varia até 25% de uma execução para outra. **Compare sempre alternando A e B na mesma execução.**
- O código do jogo custava 0,3 ms por quadro, e o passo fixo 1,2 ms. O resto era custo do motor.
- Um material só e malhas fundidas, de 3500 para 200 a 570, baixaram o desenho do cenário de 27 a 34 ms para cerca de 2,5 ms.
- Cada câmera 3D ativa custa de 3 a 7 ms. Por isso a maquete da Oficina só é desenhada quando muda.
- Testado sem ganho: `NoIndirectDrawing` e trocar o mapa de tons.
