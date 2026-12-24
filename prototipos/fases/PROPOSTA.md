# Proposta: fases com a magia e o arsenal novos

Do tutorial à Aurélia, já com as decisões de 23/12/2026. O prólogo está jogável em [prologo.html](../prologo/prologo.html), com o texto dele em [prologo/PROPOSTA.md](../prologo/PROPOSTA.md). O resto ainda é texto, e o código do jogo não mudou. A ordem de implementação está no [plano](../../docs/PLANO_REDESENHO.md). Parte de [magia](../magia/PROPOSTA.md), [arsenal](../arsenal/PROPOSTA.md) e [HUD](../hud/PROPOSTA.md). Compara com as fases que estão hoje em `src/game/campaign/stages.rs`.

Marcas usadas abaixo: **[tem]** já funciona em algum protótipo ou no jogo. **[novo]** precisa ser criado.

## O que quebra

| Hoje | Problema |
|---|---|
| 7 etapas de tranca prismática | O Prisma deixou de existir |
| 12 etapas de totem | Pedem um elemento exato: chave e fechadura |
| 10 etapas de placa | Funcionam, mas uma máquina parada em cima resolve todas |
| Tutorial, salas 2 e 3 | Ensinam prisma, infusão e grade 3×3×3. Nada disso continua |
| Janela dos chefes | Pede a runa certa do começo ao fim. Agora cada parte tem o seu jeito |
| Escudo da Aurélia | Cai com feixe no prisma |
| 1 a 6 inimigos por onda | A arena chama de 8 a 28. Com 4, uma máquina acaba antes de começar |
| Tamanho das salas | Cerca de metade do chão da arena, na escala do herói. Um carro não faz curva |
| Uma frase de instrução por etapa | A HUD nova não tem texto |

**Fica:** história, nomes, vila, 13 memórias, setores em qualquer ordem, 3 fases e 1 chefe por setor. Também ficam gêiseres, pedras do teto, vento e esvaziar canal, que já existem no jogo.

## As regras

1. **Obstáculo é material.** Rio, rocha, raiz, lava e vão reagem ao que você tem.
2. **O caminho principal só pede o que a dupla já ganhou.** Pode ser difícil e pode exigir máquina, carona ou gelo, desde que qualquer rota até ali já tenha dado isso de forma obrigatória. Como a ordem dos setores é livre, vale o que veio do prólogo e o que o próprio setor já entregou.
3. **Cada setor tem pelo menos dois caminhos que só abrem com algo de outro setor.** Eles aparecem na primeira visita e recompensam a volta.
4. **O terreno é arma.** O que atrapalha a dupla também mata inimigo. Cada setor traz uma arma dessas.
5. **Cada fase tem uma ideia só.** Ela aparece sem perigo, depois com inimigos, depois virada do avesso.
6. **A novidade vem no começo do setor.** A fase 1 dá as peças, as outras ensinam, o chefe cobra.
7. **Ninguém explica.** Quem comenta o obstáculo são os dois, na conversa. A fala fica mais clara se a dupla demora.

### Régua dos vãos

Medida no motor do arsenal com [medir.mjs](medir.mjs). O teste para em 11 casas.

| Atravessa | Casas |
|---|---|
| Esquiva | 2 |
| Dardo de Ar, Dardo de Explosão, Selo de Ar | 3 |
| Sopro de Ar no Rudeus, Mola | 5 |
| Carro empurrado por magia de Ar | 4 a 6 |
| Ventilador | 6 |
| Carro com Rojão | 6 a 11 |

Daí sai a medida das fases: **até 3** no prólogo, **até 4** no caminho principal, **5 e 6** onde o setor já deu a peça, **8 ou mais** só em segredo.

### O rio deixa de ser barreira

Um Dardo de Magma com Rastro faz 9 casas de ponte permanente por 16 de mana. Um Lança-chamas temperado com Gelo constrói a própria ponte enquanto anda. Então o rio não pode ser a tranca da fase. Ele vale mais como arma: derreter o gelo debaixo de 8 autômatos afundou os 8.

## O que se ganha, e quando

| Etapa | Rudeus | Mine | Inimigo novo |
|---|---|---|---|
| **Prólogo** | Bloco, Roda, Serra, Blindagem, **Banco do piloto**, **Banco de carona** | 1 cristal de cada, Dardo, Sopro, Onda. 7 casas | Autômato, Rato, Lançador |
| **Fim do prólogo** | Relicário | Ao tocar, Ao acabar. 19 casas | |
| **Fogo** | Lança-chamas, Barril, Rojão | Selo, Rastro, Dividir | Pavio curto |
| **Água** | Bobina, Ímã | Elo, Em pulsos | Escudeiro |
| **Terra** | Punho, Espinhos, Canhão | Muro, Atravessar, Ricochete | Golem |
| **Ar** | Ventilador, Mola, Rotor | Órbita, Guiar | Vespa |
| **Só na loja da vila** | **Cabeça, Repetidora** | **Ampliar, Acelerar, Eco** | |

- **Gatilho só depois do prólogo.** Com 7 casas toda forma encosta na Mine e sai no clique, então o gatilho não liga nada.
- **Inimigo vencido se espalha.** Fechou o setor do Fogo, o Pavio curto aparece nos outros. A dificuldade sobe sem fixar a ordem.
- **Cada cristal** aumenta a Carga: 14 por projeto no prólogo, até 30. Em campo, o dobro. O círculo de 37 casas vem no segundo cristal.
- **Projetos prontos:** nenhum dos 15 cabe nas peças do prólogo, então ele monta a primeira máquina junto com o jogador. Os que usam Cabeça ou Repetidora agora dependem da loja.
- **Sentinela sai.** O protótipo não tem, e o papel dela fica com o Escudeiro.

### Estoque contado

- **Tudo tem quantidade.** A conta é uma só para as quatro magias e os quatro projetos. Com 3 cristais de fogo, usar 2 numa magia e 1 em outra deixa zero para a terceira. **[tem]**
- **O que não acaba:** a Fornalha, que é uma por máquina, e as formas da Mine, que ela aprende.
- **De onde vem mais:** baús escondidos nas fases e a loja. Cada setor paga um punhado do próprio elemento.
- **A loja vende duas coisas:** quantidade (cristal, Bloco, Roda) e força (as peças da última linha da tabela). O preço sobe a cada compra da mesma peça.

### Caminhos que pedem outro setor

| Onde | O que fecha | O que abre | De onde vem |
|---|---|---|---|
| Prólogo | Porta de bobina **[tem]** | Bobina, ou raio | Água |
| Prólogo | Baú do outro lado, vão de 8 **[tem]** | Carro com Rojão | Fogo |
| Fogo | Sacada alta demais | Mola | Ar |
| Fogo | Parede de basalto inteiro | Punho ou Canhão | Terra |
| Água | Comporta soldada, precisa de fogo contínuo | Lança-chamas | Fogo |
| Água | Moinho seco, precisa de vento contínuo | Ventilador | Ar |
| Terra | Cofre com porta de bobina | Bobina | Água |
| Terra | Fenda de 8 | Carro com Rojão | Fogo |
| Ar | Baú de ferro numa ilha solta | Ímã | Água |
| Ar | Balança que só desce com peso de rocha | Muro de Terra | Terra |

## Prólogo: Antecâmara da Forja

Jogável. Seis salas: pátio dos autômatos, ferro-velho, canal, garagem, fuga e a Caldeira. Detalhes em [prologo/PROPOSTA.md](../prologo/PROPOSTA.md).

## Fornalha Abissal: o fogo anda sozinho

**Arma do setor:** reação em cadeia. Raiz seca leva fogo até barril. **[novo: hoje a raiz queima e o barril não estoura]**. Lava mata quem cai e vira pedra com Água, Gelo ou Terra. **[novo]**

1. **Escadaria das Brasas.** A dupla sobe e a horda rola barris e Pavios curtos escada abaixo. Martelo, escudo e vento mandam tudo de volta. No topo está o estoque deles: basta uma faísca.
2. **Câmara das Válvulas.** Três caldeiras alimentam os gêiseres, em qualquer ordem. Esfriar desliga. Quebrar desliga e derrama lava. Aquecer demais explode, abre um atalho e leva quem estiver perto. Os gêiseres lançam inimigo, herói e carro para o alto.
3. **Ponte dos Foles.** Foles gigantes sopram fogo ao longo da ponte, em ritmo. Dá para avançar atrás da Blindagem ou passar entre dois sopros de Rojão. O último fole gira, e aí o fogo é da dupla.

**Chefe: Ignara.** Quem fica perto dela esquenta. A máquina acelera, depois começa a perder peça, e frio resolve. Partes: três placas nas costas e a cauda. **As placas só soltam em brasa:** ela esquenta sozinha antes da Supernova, e um choque de frio nessa hora racha a placa. Na Supernova vale qualquer cobertura, até uma máquina. O piso afunda na lava aos poucos, e a Mine o refaz.

## Aquedutos Submersos: a correnteza leva

**Arma do setor:** água que arrasta e molha. O que cai no rio vai embora. Molhado conduz raio. **[correnteza e enchente: novo]**

1. **Cais Afogado.** Escudeiros fecham a única ponte e Lançadores atiram das ilhotas. De frente é ruim. Congele outro caminho e chegue por trás, ou jogue todos na água.
2. **Salão das Comportas.** O fundo do salão é uma vala. Fechar a comporta esvazia, e a briga desce para lá. O melhor jeito de vencer é atrair a horda para o fundo e **abrir a comporta**. A comporta é um objeto pesado: martelo, pancada de carro ou gelo a emperram.
3. **Canal Invertido.** A segunda **fuga**: o carro desce o canal seco com a enchente e a Maré-Funda atrás. A Mine congela a onda para ganhar tempo. Usa a fuga do prólogo e substitui a balsa, que era o item mais arriscado.

**Chefe: Maré-Funda.** Ela troca de poço e puxa máquinas para a água. Congelar um poço fecha a saída e força o próximo. Ela engole o que estiver na frente, então dê um carro cheio de barris. O Ímã serve de anzol. Partes: duas barbatanas e a mandíbula. **A barbatana só cede fora da água:** congele o poço quando ela estiver saindo, e fica presa na borda.

## Catacumbas de Basalto: toda parede é porta

**Arma do setor:** desabamento. Rocha rachada abre com martelo, rojão, punho, serra, canhão, barril ou explosão. **[tem]**

1. **Galeria Rachada.** Quase tudo quebra. Você abre o seu caminho, e o Golem abre o dele até você. **[Golem quebrar parede: novo]**
2. **Mina dos Ecos.** Barulho derruba o teto. Canhão e barril derrubam pedra onde estouram, Serra e Repetidora não. Então ou você luta quieto, ou usa o barulho para esmagar o Golem.
3. **Ossuário de Pedra.** Uma **bola de pedra gigante** precisa chegar ao portão do fim. Martelo, Punho, carro e vento empurram. Ladeira abaixo ela passa por cima da horda, e os inimigos tentam pará-la. **[bola: novo]**

**Chefe: Bragão.** Ele agarra a máquina mais perto e a atira em vocês. Uma isca barata faz ele perder a vez. Partes: três placas e os dois braços. **O braço só cede com a mão cheia:** se a máquina que ele agarrou explodir ali, a mão abre. O braço que cai vira cobertura, e um pilar derrubado em cima dele vale mais que qualquer arma.

## Torres do Ciclone: o chão acaba

**Arma do setor:** a beirada. O vento empurra todo mundo. Peso segura, escudo ancora. **[o vento já move herói e inimigo, mas no jogo ninguém cai da beirada e a máquina não sai do lugar]**

1. **Pátio dos Moinhos.** As pás de um moinho giram rente ao chão e varrem quem estiver ali. Qualquer vento acelera ou inverte: Sopro, Ventilador ou a própria rajada.
2. **Ponte dos Ventos.** Uma pista de saltos. No caminho principal, vãos de 3 e 4. Em segredo, de 8 a 11. As ilhas são pequenas, com inimigos na beira.
3. **Coroa da Tormenta.** Um anel em volta do abismo, com o vento girando. É sumô: três ondas em que quase ninguém morre de dano.

**Chefe: Zéfira.** Ela voa: só Cabeça, tiro alto, Dardo guiado ou pena devolvida alcançam. O Ímã a puxa para baixo. **A asa só cede cravada:** no mergulho, ela prende em Muro, Espinhos ou pilar. Cada asa perdida a deixa mais tempo no chão. A tempestade leva máquina leve.

## Reator: Convergência

Uma plataforma desce pelo Reator e para em quatro andares. Cada andar mistura dois setores: lava com enchente, bola de pedra com vento, desabamento com rio, fogo com rajada. No último, duas máquinas inimigas ao mesmo tempo. Substitui as nove etapas de hoje, que passeiam por quatro alas. Depois da Aurélia, a última **fuga**: o Reator fecha atrás do carro.

## Aurélia

Ela é artífice e tecelã ao mesmo tempo. A luta mostra isso com os sistemas do jogador.

1. **A mão que forja.** Ela pilota uma máquina com peças dos quatro setores. É a Caldeira do prólogo, agora de verdade.
2. **A mão que tece.** A máquina cai e ela luta a pé, com as formas que a Mine conhece. O círculo aparece no chão antes de cada magia, então quem montou magia sabe ler o que vem. O terreno troca de setor a cada quarto de vida.
3. **As duas.** Ela chama **uma cópia da máquina que você mais usou, com a sua magia no Relicário**. Você precisa saber o ponto fraco da própria criação.
4. **O fim.** Ela entra em pane, como qualquer máquina. O último golpe não é um ataque: Rudeus conserta com o martelo e Mine com Terra. O diálogo de hoje já diz isso: "Um conserta. A outra canta."

## Chefes: uma regra para todos

- **Chefe tem partes.** A parte amassa, fica em brasa e cai, como nas máquinas. Cada parte perdida tira um ataque.
- **Não há runa certa para o chefe todo**, mas uma parte pode ter um jeito próprio de ser atingida. O modelo é a Caldeira: o braço é duro, até ela enfiá-lo no canal para beber. Congelou ali, ele cede.
- **A chance se anuncia.** O chefe repete o gesto, e os dois comentam na segunda vez.
- **Sempre há um segundo jeito, mais lento.** Quem não percebeu o truque ainda vence.
- **Cada chefe pune um hábito.** Ignara, encostar. Maré, ficar na margem. Bragão, uma máquina só. Zéfira, máquina leve e baixa. Aurélia, projeto com ponto fraco.
- **Meta de dificuldade:** a luta precisa aguentar Bombarda e Muralha juntas, com a Mine recarregando.

## Vila

- O pátio de treino vira a arena do protótipo: chamar inimigos e testar projetos.
- **As 17 Façanhas** ficam num quadro do Tico, com o desenho do que fazer. Resolve a pergunta que ficou aberta na HUD. Cada uma paga Fragmentos.

## O que precisa ser criado

| Peça do jogo | Usada em | Situação |
|---|---|---|
| Máquina inimiga em partes | Caldeira, Reator, Aurélia | **[tem]** no prólogo, com ataques próprios. Falta uma que use as armas do jogador, para a Aurélia |
| Bancos e carona | Todo o jogo | **[tem]** |
| Fuga com câmera para trás | Prólogo, Água, fim | **[tem]** |
| Estoque contado | Todo o jogo | **[tem]**. Falta a loja |
| Correnteza e enchente | Água, Reator | **[novo]**. Enchente é o inverso do canal que esvazia |
| Lava | Fogo, Reator | **[novo]**. Variação do rio |
| Bola de pedra | Terra, Reator | **[novo]**. O jogo já usa `avian3d`, mas hoje nenhum corpo rola solto |
| Serra e martelo cortam raiz, raiz acende barril | Todo o jogo | **[tem]** |

Risco técnico: as fases do jogo rodaram bem com até 6 inimigos por onda. É preciso medir com 25 inimigos e duas máquinas no Rust antes de desenhar todas.

## Decidido em 23/12/2026

- Chefes em partes, e uma parte pode ter um jeito específico de ser atingida.
- Máquinas inimigas, com a Aurélia usando a cópia da sua e o fim por conserto.
- Bancos são peças. Sem o banco, ninguém sobe.
- Fase de fuga no estilo Crash Twinsanity.
- Progressão por setor, com as peças mais fortes só na loja.
- Estoque contado e compartilhado.
- O caminho principal pode exigir o que já foi dado. Pelo menos dois caminhos por setor pedem algo de outro.
- Tutorial sem instrução escrita, só conversa.

## Em aberto

1. As fugas do Canal Invertido e do fim, e a tabela dos caminhos entre setores, são sugestões.
2. O que vai para a loja além de Cabeça e Repetidora.
3. Qual setor vem depois do prólogo. Sugestão: Aquedutos.
