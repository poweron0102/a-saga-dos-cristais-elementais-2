# Relevo: mapas com altura

Protótipo **na engine do jogo**, com os modelos, as texturas e a luz de verdade. É a sala 3 do prólogo, "O canal", refeita com altura. Só o mapa: não há combate. O relevo foi **aprovado em 24/12/2026**. A textura de blocos (seção 8) foi testada depois e **recusada**: o jogo continua com a textura pintada.

```bash
CRISTAIS_MAPA=1 cargo run --features lab
```

| Tecla | O que faz |
|---|---|
| `WASD` | Anda com o Rudeus. Sobe degraus de até 1 bloco sozinho |
| `1` | Liga e desliga o relevo. Desligado, é o mesmo mapa com as regras de hoje |
| `2` / `3` | Câmera / luz: nova ou de hoje |
| `4` | Textura: blocos em pixel ou a pintada de antes |
| Mouse sobre um inimigo | Contorno do alvo e um disparo até ele |
| Roda do mouse | Aproxima e afasta |

Marcas: **[pedido]** veio de você. **[sugestão]** é minha e pode mudar.

## 1. O mesmo lugar, hoje e com relevo

| Regras de hoje | Com relevo |
|---|---|
| ![](telas/hoje.jpg) | ![](telas/relevo-luz-camera.jpg) |
| ![](telas/geral-hoje.jpg) | ![](telas/geral.jpg) |

Vídeo da entrada ao portão, 7,5 blocos de subida só andando: [caminhada.mp4](telas/caminhada.mp4).

**Por que está plano hoje:** todo chão andável fica na altura zero (`visuals/dungeon.rs:305`). Só muralha e árvore têm altura, e nelas ninguém pisa.

**O que mais pesou**, na ordem:

| Mudança | Efeito | Tela |
|---|---|---|
| **Relevo** | Quase tudo. Sozinho já muda a cara do jogo | [só relevo](telas/so-relevo.jpg) |
| **Sol pela esquerda** | Uma face do bloco clara e a outra escura. Hoje as duas ficam na sombra | [relevo e luz](telas/relevo-e-luz.jpg) |
| **Câmera com perspectiva leve** | O vale fica fundo, e o alto se move diferente do baixo ao andar | [os três](telas/relevo-luz-camera.jpg) |

## 2. Referências

| Imagem do Minecraft Dungeons | O que copiar |
|---|---|
| [Escada e passarela](https://store.steampowered.com/app/1672980/) (Jungle Awakens) | Escada de lajes, pilar descendo ao vale, névoa que esconde o fundo |
| [Alvo com contorno](https://store.steampowered.com/app/1672980/) (Jungle Awakens) | Linha vermelha fina na silhueta do inimigo, terra em degraus de meia laje |
| [Terraços](https://store.steampowered.com/app/1672982/) (Howling Peaks) | Três andares na mesma tela, borda dourada marcando cada nível |

Um aviso: [uma análise do Minecraft Dungeons II](https://news.instant-gaming.com/en/articles/22297-minecraft-dungeons-ii-review-lots-of-blocks-but-few-good-ideas) reclama que mal se percebe a altura do terreno. Relevo que não se lê vira parede invisível. Daí as regras abaixo.

## 3. Regras para montar mapas [sugestão]

1. **O mapa sobe para longe da câmera.** Degrau que desce para o fundo da tela some, porque a face dele fica do outro lado. Errei isso na primeira versão da clareira.
2. **Três medidas:** meia laje (0,5) e um bloco (1) se sobem andando. De 1,5 para cima é parede.
3. **Três níveis por tela**, com 2 blocos ou mais entre uma área e outra.
4. **Nenhuma borda reta.** Barranco e margem sempre serpenteiam.
5. **Arena de luta quase plana**, com no máximo meia laje. A altura fica em volta: mirante, torre, escadaria.
6. **Nada alto do lado de cá da luta**, para não tapar a dupla.
7. **Dá para passar por baixo.** A ponte do protótipo funciona nos dois andares.

![Ponte com passagem por baixo](telas/ponte.jpg)

## 4. Mira e contorno

![Alvo cinco blocos acima, com contorno](telas/mira.jpg)

**O problema:** hoje o cursor é projetado num plano fixo (`intent.rs:571`). Cada bloco de altura desloca a mira 1,1 bloco. Num Lançador 3 blocos acima, o tiro passaria a 3,4 blocos dele. Além disso, o tiro voa sempre a 1,12 do chão (`combat.rs:158`) e o acerto só conta a distância horizontal (`combat.rs:510`): um tiro no andar de baixo acertaria quem está em cima.

**Proposta:**

| Situação | Como funciona |
|---|---|
| Mouse em cima do inimigo **[pedido]** | Vale o corpo, não o chão atrás dele. Ganha o contorno, e o tiro sobe ou desce até o peito |
| Mouse no chão | A mira cai no ponto real do terreno, na altura dele |
| Controle | O analógico dá a direção. O alvo é o mais próximo dentro de um leque, em qualquer altura, e não fica pulando de um para outro |
| Sem alvo | O tiro segue reto e acompanha degraus de até 1 bloco |
| Parede no meio | O contorno fica cinza: você vê o alvo, mas o tiro não chega |
| Golpe de perto | Só acerta com até 1 bloco de diferença |
| Dois jogadores | Contorno na cor de cada um |

O contorno já funciona em qualquer modelo do jogo e custa só o alvo da vez.

## 5. O que a altura muda no resto

| Parte | Efeito |
|---|---|
| **Rudeus** | Jogar inimigo do mirante vira golpe. Combina com espeto e buraco |
| **Lançadores** | Ficam no alto. Dá motivo para escolher por onde subir |
| **Máquinas** | A física aprovada é de chão plano. **[decidido]** Roda sobe meia laje e não sobe um bloco, e há caminhos por onde veículo não passa. **[sugestão]** Rojão salta barranco |
| **Magia no chão** | Gelo, raiz e fogo se espalham por casas do mesmo nível, e descem degrau |
| **Avisos vermelhos** | Precisam se dobrar sobre os degraus. Círculo reto entraria no chão. É a parte visual mais delicada, e **ainda não foi testada** |
| **Segredos** | O baú do mirante sul só se alcança pela ponte, e dali se pula de volta. Um atalho natural |

## 6. Desempenho no seu notebook

Médio, 1280×720, tempo da placa de vídeo somando cena e sombra, duas medições de cada:

| | Sala 1 de hoje | Relevo pintado | Relevo em blocos |
|---|---|---|---|
| Placa de vídeo | 3,8 a 4,1 ms | 6,3 a 6,8 ms | 3,7 a 4,6 ms |
| Quadro inteiro | 11,7 a 13,1 ms | 15,5 a 18,4 ms | 13,4 ms |

O limite para 60 quadros é 16,7 ms, e aqui não há horda nem HUD. **O relevo pintado, que é o que vale, fica no limite ou passa dele.** Precisa ser otimizado antes de entrar no jogo. O em blocos é mais leve porque o cubo não tem quina arredondada e a face de trás, que a câmera nunca vê, não é desenhada. A paisagem fora da área de jogo ainda usa o mesmo detalhe do chão, então há mais para cortar.

## 7. Decidido em 24/12/2026

1. **Quantidade de relevo:** a do protótipo.
2. **Queda** de até 3 blocos não machuca a dupla. Inimigo arremessado do alto sofre dano.
3. **Roda** sobe meia laje e não sobe um bloco. Há caminhos por onde veículo não passa.
4. **Câmera** com perspectiva leve fica.
5. **Gelo das magias em blocos**, sem hexágono, e de dois tipos: o frágil, com 1 Água e 1 Ar, quebra sob veículo; o duro, com 2 e 2, aguenta. A tabela completa das travessias do rio está no plano, seção 3. Os dois já aparecem no protótipo, lado a lado no canal (seção 8).

Tudo isso já está no [plano](../../docs/PLANO_REDESENHO.md), com a etapa em que cada parte entra.

## 8. Textura em blocos (recusada)

**[decidido em 24/12/2026]** Você não gostou, e o jogo continua com a textura pintada. O protótipo fica como está, abrindo em blocos, só como registro. O resto desta seção descreve o teste.

O mesmo mapa com o **Pixel Perfection**, o pacote 16×16 escolhido na outra conversa. A tecla `4` troca entre os dois na hora.

| Pintada | Blocos |
|---|---|
| ![](telas/clareira-pintada.jpg) | ![](telas/clareira-blocos.jpg) |
| ![](telas/praca-pintada.jpg) | ![](telas/praca-blocos.jpg) |
| ![](telas/floresta-pintada.jpg) | ![](telas/floresta-blocos.jpg) |
| ![](telas/geral-pintada.jpg) | ![](telas/geral-blocos.jpg) |

Vídeo da entrada ao portão: [caminhada-blocos.mp4](telas/caminhada-blocos.mp4).

**O que não é cubo [sugestão]:**

| Grupo | Peças |
|---|---|
| Plantas | Capim, samambaia, flores, cogumelos, trepadeira, vitória-régia e cana na margem |
| Árvores | Tronco e copa em blocos, com folhas soltas nas bordas para não virar caixote |
| Objetos | Barris, bancada, feno, fogueira, trilho, escada de mão, correntes e grades |
| Movimento | Borboletas, pólen e brasas |

**Os dois gelos** se distinguem pela textura: o frágil é claro e trincado, o duro é azul e liso. A trinca segue de um bloco ao outro, sem desenho de floco.

![Gelo duro e gelo frágil no canal](telas/gelo.jpg)

**Ajustes meus sobre o pacote:** clareei as peças, esfriei a pedra, que ficava rosada nesta luz, tingi a grama e desenhei a trinca do gelo.

**O que ainda destoa:** a dupla, os inimigos, os baús e as máquinas continuam com o modelo liso de antes.

**Licença (CC BY-SA 4.0):** pode ser usado, inclusive em jogo vendido, com três obrigações:

1. Crédito ao autor, Hugh "XSSheep" Rutland, na tela de créditos do jogo, que já existe e ainda não tem essa linha.
2. Dizer que as texturas foram modificadas.
3. A imagem derivada, `blocos.png`, fica na mesma licença. O código e o resto da arte não são afetados.

O texto do crédito está em [CREDITOS.md](../../assets/textures/CREDITOS.md).

## 9. Arquivos

- `src/game/visuals/relief/land.rs`: planta e regra de degrau, com testes de que se chega ao portão, aos mirantes e à torre.
- `src/game/visuals/relief/paint.rs`: pintura e objetos comuns às duas texturas.
- `src/game/visuals/relief/blocks.rs`: versão em blocos, plantas e vida.
- `tools/blocos.py`: monta `assets/textures/blocos.png` e `relief/tiles.rs` a partir do pacote.
- `src/game/visuals/relief.rs`: câmera, caminhada e alvo. `outline.wesl` é o contorno.

Tudo isso só compila com `--features lab` e não entra no jogo normal.
