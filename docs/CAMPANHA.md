# Campanha completa: design

Complementa o [GDD](GDD.md). Tudo aqui está no jogo.

## 1. Arco

1. **Prólogo, Antecâmara da Forja** (4 salas). Termina com o Autômato Caldeira.
2. **Vila da Cidadela-Forja** (hub). A dupla conhece os moradores, melhora equipamento e escolhe um setor.
3. **Quatro setores**, em qualquer ordem. Cada um tem 3 fases e 1 chefe.
4. **Reator do Grande Cristal** (abre com os quatro cristais): 1 fase de convergência e o chefe final.
5. **Epílogo** na vila restaurada.

História: os quatro Veios foram drenados por **Aurélia, a Arconte Prismática**, fundadora esquecida que era artífice e tecelã ao mesmo tempo. As duas guildas apagaram o nome dela quando se separaram. Ela quer refundir os cristais num só e recomeçar a cidade do zero. Rudeus (Ordem) e Mine (Conclave) provam, jogando juntos, que a união é possível sem apagar ninguém.

## 2. Fases

Ao entrar, a dupla tem um respiro: a primeira onda só surge, sempre à frente, quando alguém avança. A onda seguinte entra quando resta um inimigo. Cair devolve a dupla ao último objetivo.

Cada fase é uma sequência de objetivos: `Totens`, `Prismas`, `Placas`, `Ondas`, `Chefe`. O mapa é uma grade de caracteres. A mecânica do setor aparece segura na fase 1, combinada na 2 e sob pressão na 3.

| Setor | Fase 1 | Fase 2 | Fase 3 | Chefe |
|---|---|---|---|---|
| **Fornalha Abissal** (Fogo) | Escadaria das Brasas | Câmara das Válvulas | Ponte dos Foles | **Ignara, a Salamandra-Rainha** |
| **Aquedutos Submersos** (Água) | Cais Afogado | Salão das Comportas | Canal Invertido | **Maré-Funda, o Leviatã** |
| **Catacumbas de Basalto** (Terra) | Galeria Rachada | Mina dos Ecos | Ossuário de Pedra | **Bragão, o Colosso de Basalto** |
| **Torres do Ciclone** (Ar) | Pátio dos Moinhos | Ponte dos Ventos | Coroa da Tormenta | **Zéfira, a Fênix da Tempestade** |
| **Reator** | Convergência | | | **Aurélia, a Arconte Prismática** |

### Mecânica de terreno por setor
- **Fogo, gêiseres:** placas que avisam e soltam fogo em ciclo. Água ou Gelo esfria a placa por 8 s.
- **Água, canais:** água funda não é caminhável. Gelo (Água + Ar) congela um trecho por 10 s e abre passagem.
- **Terra, rocha rachada:** bloqueia o caminho. Quebra com martelo, Explosão ou Estilhaços. Estalactites caem com aviso no chão.
- **Ar, rajadas:** o vento empurra a cada poucos segundos, com aviso. Escudo de Rudeus ancora. Blocos fazem sombra de vento.

### Objetos de puzzle
- **Totem rúnico:** acende quando recebe o elemento ou a reação gravada nele (ícone e cor visíveis).
- **Tranca prismática:** só acende por feixe refratado num prisma.
- **Placa de pressão:** aceita um herói ou uma estrutura. Duas placas distantes pedem estrutura.

## 3. Inimigos

Ciclo de afinidade: Água apaga Fogo, Fogo consome Ar, Ar desgasta Terra, Terra represa Água. Vantagem causa 1,5x, mesmo elemento causa 0,5x.

| Tipo | Papel | Aparece |
|---|---|---|
| Autômato | corpo a corpo básico | todos |
| Lançador | mantém distância e atira projétil lento e desviável | todos, tingido pelo setor |
| Golem | lento, blindado, pisão em anel | Terra, Reator e elites |
| Vespa | investidas curtas em linha | Ar, Fogo |
| Sentinela | cura e protege os outros, foge | Água, Reator |

## 4. Chefes

Todos avisam no chão, em carmim, onde vão acertar. Com 50% de vida ganham uma combinação nova. A cada três ataques abrem uma **janela de sinergia**: os ícones da runa certa aparecem sobre o chefe, com o tempo que resta. A runa que vence o setor sempre serve. Acertar atordoa por 4 s e multiplica o dano por 1,8. Perder a janela ainda deixa o chefe ofegante por um instante.

- **Ignara (Fogo):** sopro em cone, chuva de brasas, investida. *Janela:* ela incha para a Supernova. Água ou Gelo atordoa. Sem isso, só se escapa atrás dos pilares, onde o chão mostra a faixa segura.
- **Maré-Funda (Água):** troca de poço, varre a arena com faixas, cospe bolhas e morde. *Janela:* cabeça fora d'água, com Gelo, Terra ou Raízes.
- **Bragão (Terra):** pisão, punho em linha, chuva de rochas que viram cobertura. *Janela:* cada uma das três placas de pedra corta 20% do dano. Ar, Explosão e Estilhaços as arrancam rápido. O martelo também, devagar.
- **Zéfira (Ar):** voa fora do alcance do martelo. Penas em leque, tornados que perseguem, mergulho. *Janela:* asas abertas, com Terra, Raízes ou Fogo. Aparar três penas também a derruba.
- **Aurélia (final):** troca de elemento a cada 25% de vida e usa ataques dos outros quatro. O escudo prismático cai com a runa que vence a cor atual, com seis golpes infundidos ou com um feixe refratado no prisma antigo da arena.

Duração com piloto automático perfeito nos dois heróis: 73 a 97 s para os quatro guardiões e cerca de 120 s para Aurélia sem melhorias. Gente leva perto do dobro.

## 5. Vila

Praça com fonte e o Grande Cristal apagado, que recupera uma cor por setor vencido. Forja da Ordem, torre do Conclave, taverna, cais, horta, pátio de treino com bonecos. Quatro portais de setor e o portão do Reator.

| Morador | Papel | Função |
|---|---|---|
| **Mestra Brasa** | forja, Ordem dos Artífices | melhora Carga máxima |
| **Arquimago Selênio** | Conclave das Runas | melhora Mana |
| **Dona Odete** | taverna | melhora Vida |
| **Capitã Varga** | guarda dos portões | melhora Dano, orienta sobre setores |
| **Tico** | aprendiz, criança | dicas de construção no pátio de treino |
| **Nilo** | pescador | dicas de reações |
| **Íris** | barda | guarda as Memórias (colecionáveis) e a história |
| **Faísca** | raposa de cristal | mascote, reage ao progresso |

Falas mudam conforme os cristais recuperados. Moeda: **Fragmentos** (inimigos, caixotes, primeira conclusão de fase). Quatro melhorias com três níveis cada.

## 6. Recompensas

| Setor | Peça de Rudeus | Glifo de Mine |
|---|---|---|
| Fogo | Morteiro (área, alcance mínimo) | Dividir (três projéteis, área em pétalas) |
| Água | Escudo de Campo (absorve projéteis próximos) | Eco (repete a magia mais fraca) |
| Terra | Aço Arcano (blindagem de 320) | Atravessar (perfura) |
| Ar | Bobina Repulsora (empurra em pulsos) | Acelerar (recarga e projétil mais rápidos) |

Grade 3x3x3 desde o prólogo. A 5x5x5 ficou para depois. Carga máxima sobe 2 por cristal, além da melhoria na forja.

## 7. Oficina e Grimório

- **Solo mostra um lado por vez**, em tela cheia, com abas Oficina e Grimório. Co-op local mantém a divisão.
- **Oficina:** maquete 3D grande no centro com clique direto no bloco (esquerdo encaixa, direito remove), paleta com ícones e ficha da peça, barra de Carga que mostra o custo antes de encaixar, problemas do projeto escritos ao lado do bloco culpado, modelos prontos para carregar.
- **Grimório:** roda das quatro runas em que duas escolhas mostram a reação, descrição em frase única do que a magia final faz, glifos clicáveis por forma, prévia animada.
- **Testar agora:** na vila, atalho direto para o pátio de treino.

## 8. Diálogos e cenas

- Caixa inferior com retrato, nome e texto progressivo. Enter, E ou A avança, segurar Esc pula.
- Cenas no motor: faixas pretas, câmera com enquadramentos, falas e cartão de nome. Toda cena pode ser pulada e não repete após vista.
- Cenas previstas: abertura, chegada à vila, apresentação e derrota de cada chefe, Reator, epílogo.

## 9. Desempenho

Medido no laboratório em release, numa Radeon 610M, com a GPU esperada a cada quadro. É um cenário pessimista.

| Cena | Antes | Agora |
|---|---|---|
| Fases e chefes, 1280x720, Médio | 16 fps | 69 a 101 fps |
| Vila, 1280x720, Médio | não existia | 81 fps |
| Oficina aberta, 1280x720 | não medido | 122 fps |
| Vila, 1920x1080, do Mínimo ao Ultra | não existia | 75, 54, 56, 42 e 31 fps |

O passe opaco caiu de 27 a 34 ms para cerca de 2,5 ms, e as malhas de 3500 para 200 a 570.

O que pesa para interpretar medições:
- CPU e GPU dividem a mesma energia. Quentes, a CPU cai de 4,2 para 2 GHz e a GPU alterna entre 533 e 1900 MHz. A mesma cena varia até 25% entre execuções. Compare sempre alternando A e B na mesma execução.
- O código do jogo em `Update` custa cerca de 0,3 ms por quadro e o passo fixo, 1,2 ms. O resto é custo fixo do motor.
- Cada câmera 3D ativa custa de 3 a 7 ms, por isso a maquete da Oficina só é desenhada quando muda.
- Testado e descartado, sem ganho: `NoIndirectDrawing` e trocar o mapa de tons.
