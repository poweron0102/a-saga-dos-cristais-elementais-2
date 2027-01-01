# Nilo do zero

Velho pescador da vila, modelado em código no Blender. Nada de gerador 3D entrou na malha nem na pintura. Situação em 31/12/2026: **forma, pintura, rosto e 33 movimentos prontos, esperando o Nathan aprovar**. Não está ligado no jogo; aparece no `cargo elenco`.

| Arquivo | O que é |
|---|---|
| `nilo.glb` | Modelo final, 23.532 triângulos, textura de 2048. Três objetos: `NiloCorpo`, `NiloRosto` e `NiloChapeu` |
| `nilo_vara.glb` | Vara de pescar, à parte, 3.356 triângulos, textura de 1024. Dois objetos: `NiloVara` e `NiloLinha` (linha solta e boia) |
| `nilo.blend`, `nilo_vara.blend` | Os mesmos, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas: coincidem 94,9% de frente, 94,7% de lado e 95,1% de costas |
| `fotos/lado_a_lado.png` | Mine, Nilo e Rudeus dentro do jogo |
| `fotos/jogo_*.png` | Dentro do jogo. `jogo_camera` tem o ângulo da câmera do jogo (42 graus); `jogo_de_cima` é a vista `jogo` da vitrine, mais alta (54) |
| `fotos/vara.png` | A vara no Blender |
| `../../tripo/nilo/nilo_animado.glb`, `clipes.json` | O modelo animado, com a vara dentro: 37 ossos, 29 formas de rosto, 33 movimentos, 8,7 MB |
| `fotos/movimentos.mp4`, `fotos/expressoes.mp4` | Dentro do jogo, ao lado da Mine |

## Refazer

```
comum/rodar.sh nilo <pasta> --tam 2048 --final                                     # cerca de 45 s; grava nilo.glb e nilo.blend na pasta
comum/rodar.sh nilo <pasta> --partes vara --tam 1024 --final --nome nilo_vara      # a vara
comum/rodar.sh nilo <pasta> --partes conferencia --barro --vistas ""               # mede a folga da cabeça no chapéu e até que ângulo os olhos aparecem
comum/vitrine.sh <pasta> <pasta>/nilo.glb frente lado costas rosto rosto_lado jogo
```

## Para o Nathan confirmar

- **Chapéu mais inclinado que no desenho:** 16,5 graus; a vista de lado tem 13. Com 12, os olhos quase sumiam na vista `jogo`. Agora o meio do olho só some com a câmera acima de 58 graus. Muda em `CHAPEU`, nas medidas.
- **Olho de lado:** o desenho de lado põe o olho mais para trás. O modelo segue a frente, então de perfil ele aparece mais estreito.
- **Costeleta:** a frente a mostra mais larga que o lado. Ficou no meio das duas.
- **Cinco dedos**, como os outros personagens. O desenho de lado mostra três e o polegar.
- **Cabeça careca embaixo do chapéu:** o cabelo é uma coroa que acaba dentro da aba. Sem o chapéu, a cabeça é fechada, mas a beira de cima do cabelo é reta.
- **Cores abaixo da ficha** (azul, couro, bota, palha, faixa): a luz do jogo as clareia e esquenta.

## O que outros personagens aproveitam

| Arquivo | O que copiar | Onde mexer |
|---|---|---|
| `partes/rosto.py` | **Olho de botão** com anéis para piscar, **nariz de bola** com anéis próprios e cabeça fechada em toda a volta | `M.OLHO`, `BRILHO`, `NARIZ`, `PONTE`, `NARIZ_CONTORNO` |
| `partes/bigode.py` | `massa()`: bigode e sobrancelha gordos, com sulcos | `BIGODE`, `SOBRANCELHA`, `SULCOS_*` |
| `partes/cabelo.py` | **Coroa de cabelo** entre a costeleta e a nuca, com beira redonda | `FRENTE`, `BARRA`, `SULCOS`, `espessura` |
| `partes/chapeu.py` | Chapéu de aba com forro e trançado largo | `CONTORNO`, `FAIXA`, `TRANCA_LARGA` |
| `partes/jardineira.py` | Peito, **alças que cruzam em X**, cinto e fivela | `PEITO`, `ALCA_FRENTE`, `ALCA_TRAS`, `CRUZA`, `FIVELA` |
| `partes/pernas.py` | **Bota de borracha** de cano alto com a calça por dentro | `SOLA`, `PE`, `CANO` |

## Defeitos que sobraram

- De perfil bem de perto, o canto de dentro do olho mostra um degrauzinho escuro, a parede do buraco.
- Visto de três quartos, o nariz ainda é um pouco pontudo, menos bola que no desenho de frente.
- De perto há quinas retas no contorno da ponta da sobrancelha e do bigode, da costeleta e das alças no ombro.
- A sombra deixa o cabelo um pouco lilás visto de costas. É a luz da vitrine: a textura é creme-acinzentada.
- As mechas de trás ainda são um pouco paralelas.
- Com a vara em pé, a linha e a boia ficam na frente dela, vista de frente. Inclinada na mão, separam.

## Animação

```
comum/entregar.sh nilo <pasta>                                        # refaz tudo dos fontes e grava os dois vídeos; SO_MODELO=1 pula os vídeos
comum/vivo.sh rosto nilo <pasta> [formas]                             # só o rosto (15 s)
comum/vivo.sh corpo nilo <pasta> pescar lancar                        # só alguns movimentos, na mesma pasta do rosto (20 s)
SO="pescar rir" GIRO=70 comum/filmar.sh corpo <pasta> <saida.mp4> <pasta>/nilo_animado.glb
```

| Fonte | O que tem |
|---|---|
| `vivo.py` | Rosto: o botão que se achata quando a pálpebra desce, a tira escura do olho fechado, o olhar que move o botão inteiro e o bigode que acompanha a boca |
| `vivo/corpo.json` | Juntas, regras das peças, chapéu com osso próprio e a corrente da vara |
| `vivo/clipes_extra.py` | Movimentos dele e o empurrão que tira a mão da barriga, da cabeça e da aba |
| `vivo/acessorios_extra.py` | Vara e linha, com peso nos ossos `vara1`, `ponta1` a `ponta3` e `linha1` |
| `vivo/pesos_extra.py` | Indicador da mão E com osso próprio, para apontar |

**Próprios do Nilo (19):** `parada`, `andar`, `correr`, `correr_tras`, `correr_E`, `correr_D`, `conversa` (mede o peixe), `rir`, `ajeitar_chapeu`, `pescar`, `lancar`, `fisgar`, `guarda`, `abatida`, `abatida_fica`, `levantar`, `reviver`, `comemorar` e `acenar`. A mão solta dos gestos da Mine também é dele.
**Da Mine, com a mão corrigida:** `cair`, `esquiva`, `susto`, `pensar`, `apontar`, `conversa_brava`, `pousar`. **Da Mine, sem mudança:** `dano`, `empurrada`, `escorregar`, `usar`, `tedio`, `dar_de_ombros`, `triste`.

O que saber antes de mexer:

- **O braço é curto** (0,71 do da Mine) e a aba é larga. A mão só alcança a aba atrás e do lado, com a cabeça tombada e o ombro erguido. Em `ajeitar_chapeu` ela é presa ao ponto da aba quadro a quadro (`na_aba`), e a palma olha para a frente: virada para a cabeça, o antebraço dá meia volta num quadro.
- **Medidas das poses:** `n(x, y, z)` é o lugar do pulso E no corpo dele. A mão direita é o clipe `direita`, escrito em espelho.
- **Vara:** `vara()` recebe o rumo no mundo, não no peito; assim o tronco dobra sem levar a ponta ao chão. A linha tem 0,52 da ponta ao fundo da boia: com a ponta abaixo de z 0,54 a boia entra no chão.
- **Vara e linha têm peso nos ossos**, em vez de presas num encaixe, para a vareta vergar. Só aparecem em `pescar`, `lancar` e `fisgar` (`mostra`); `pega_D` e `pega_E` ficam livres.

Falta ou ficou por decidir:

- Quando o jogo mistura um movimento sem vara com `pescar`, a vara cresce da mão durante a passagem, porque `mostra` encolhe o osso.
- Não há peixe na linha: em `fisgar` a boia fica esticada para a frente, no ar.
- `ajeitar_chapeu`: o alto da manga entra 0,04 no maxilar, atrás da orelha. Não aparece de frente, de lado nem de costas.
- De joelhos, as pontas dos dedos afundam até 0,03 na calça.
- Com a cabeça baixa (`abatida`, `triste`), a aba cobre os olhos na câmera do jogo.
