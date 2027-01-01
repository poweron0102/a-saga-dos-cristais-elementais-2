# Aurélia, a Arconte Prismática

Chefe final, modelada em código no Blender. Nada da Tripo entrou nela. Situação em 31/12/2026: **forma, pintura, expressões e movimentos prontos, esperando o Nathan aprovar**. Não está ligada no jogo.

| Arquivo | O que é |
|---|---|
| `aurelia.glb` | Modelo final, 27.134 triângulos, textura de 2048 com brilho próprio nos cristais. Três objetos: `AureliaCorpo`, `AureliaRosto` e `AureliaCoroa` |
| `aurelia.blend` | O mesmo, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `../tripo/aurelia/aurelia_animado.glb`, `clipes.json` | Modelo animado: 121 ossos (64 do pano), 29 formas de rosto, 31 movimentos, 11,7 MB |
| `vivo.py`, `vivo/` | Fontes das expressões, do esqueleto e dos movimentos |
| `fotos/movimentos.mp4`, `fotos/expressoes.mp4` | Tudo dentro do jogo, ao lado da Mine |
| `fotos/jogo_*.png` | Dentro do jogo: frente, os dois lados, costas e três do rosto |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas de frente, lado e costas |

Coincidência das silhuetas, medida no barro: 92,4% de frente, 94,4% de lado, 95,2% de costas e 87,8% do lado esquerdo. Na foto pintada os números são outros (92,7, 91,9 e 94,5%), porque o cabelo e o vestido têm quase a cor do fundo e o medidor os confunde com ele. Isso também derruba o lado esquerdo, onde o vestido aparece mais.

## Refazer

```
comum/rodar.sh aurelia <pasta> --tam 2048 --final          # 1 min; copie aurelia.glb e aurelia.blend da pasta
comum/vitrine.sh <pasta> aurelia/aurelia.glb frente lado lado_D costas rosto
comum/rodar.sh aurelia <pasta> --partes conferencia --barro --vistas ""     # folga e atravessamento entre as camadas
```

`partes/cabelo.py`: a massa de trás é uma peça só. `LIM` são as divisas entre as mechas, `FENDA` a altura em que cada divisa se abre, `PONTAS` onde cada mecha termina e `SULCOS` os sulcos rasos. `partes/manto.py`: o pano passa pelas curvas de `LINHAS`.

## Para o Nathan confirmar

- **Broche de ouro** prendendo o manto no peitoral. Não está nas quatro vistas; veio da ficha original, para mostrar o que segura o pano.
- **Lado E do manto** entra sob a ombreira, sem fecho à vista.
- **Cabelo mais acinzentado que a ficha** (#C5BFB3 na textura): a luz quente do jogo amarelava o platinado. Com isso ele se separa do vestido, que puxa para o lilás.
- **Violeta mais escuro que a ficha** (#57378A), porque o jogo clareia pano.
- **Pupila mais escura que na referência**, para o olhar se ler de longe.
- **Cristal azul e amarelo:** de frente e de lado as imagens discordam da posição. Segue a de frente, então de lado eles ficam mais perto do verde.

## Defeitos que sobraram

- De costas, no meio do cabelo, os sulcos são mais fracos que no desenho.
- As pregas do vestido são mais redondas que as da referência, e a barra não tem os degraus marcados do desenho.
- De lado, a ponta de trás do cabelo fica um pouco mais para fora que no desenho.
- O canto da mandíbula, atrás da orelha, tem um corte reto; o cabelo o cobre quase todo.
- Bem de perto há quinas retas nas pontas das mechas da frente.
- O manto encosta por dentro na ombreira (até 0,003) e na malha do ombro (até 0,008), onde não se vê.
- Os cristais são cascas de facetas soltas, para a quina ficar viva: o `conferir` mostra bordas abertas, mas não há fresta.

## Animação

```
comum/vivo.sh rosto aurelia <pasta>                      # expressões: rosto.blend
comum/vivo.sh corpo aurelia <pasta>                      # ossos, 31 movimentos, GLB e números; 2 min
comum/vivo.sh atravessa aurelia <pasta> saia coxa,canela,pe_ saia
comum/vivo.sh atravessa aurelia <pasta> manto antebraco_E,mao_E saia
TAM=480x640 comum/filmar.sh corpo <pasta> aurelia/fotos/movimentos.mp4 <pasta>/aurelia_animado.glb mine
TAM=480x640 comum/filmar.sh rosto <pasta> aurelia/fotos/expressoes.mp4 <pasta>/aurelia_animado.glb mine
```

- **`vivo.py`**: a sobrancelha triste sobe menos e a brava desce mais, porque ela já nasce triste; põe no lugar o dente do meio.
- **`vivo/corpo.json`**: ossos, pano, mechas, encaixes (`pega_D`, `pega_E`, `cinto`) e lista de movimentos. A coroa é objeto separado, preso na cabeça.
- **`vivo/pesos_extra.py`**: cabelo de trás em 5 correntes; o manto do ombro direito e a boca da manga seguem o braço; do forro do vestido fica só a faixa junto da bainha (`FORRO`), com material de um lado só, e a perna não tem malha acima de `COXA`. A malha do forro é grossa: dobrado, ele saía do vestido e fazia losangos cinza de sombra no pano.
- **`vivo/duras.py`**: ombreira e crista não entortam e giram só um pouco com o braço.
- **`vivo/clipes_extra.py`**: os movimentos. De joelhos, o pano se abre em rampa da cintura ao chão.

**Só dela (7):** `tecer`, `lancar`, `erguer`, `chamar`, `prender`, `ferida`, `rendida`. São gestos, sem regra de luta ligada. Impactos: `lancar` 0,40 s, `erguer` 0,74, `chamar` 0,80, `prender` 0,48, `usar` 0,55.

**Refeitos para ela (17):** `parada`, `andar`, as quatro corridas, `guarda`, `conversa`, `conversa_brava`, `apontar`, `usar`, `susto`, `pensar`, `triste`, `abatida`, `abatida_fica`, `levantar`.

**Da Mine (7):** com passo mais curto, `esquiva` (também com mergulho mais raso), `dano`, `empurrada`, `escorregar`, `cair`, `pousar`; sem mudança, `flutuar`.

| Medida | Pior caso | Limite |
|---|---|---|
| Malha esticada | 1,86 (`abatida`) | 2,6 |
| Pé no chão | −0,012 (`levantar`) | −0,035 |
| Emenda do laço | 0,0000 | 0,002 |
| Pernas através do vestido, pontos por lado | 35 e 41 (`correr_tras`), 21 e 25 (`andar`), 0 e 40 (`levantar`); 314 no total | 60 |
| Braço de metal através do manto | 0 em todos | perto de 0 |
| Mão no rosto ou no pescoço | 0 em todos | 0 |

As pernas contadas estão rentes ao pano por dentro. Medido pela câmera, em 6 ângulos: nenhum ponto de perna ou forro aparece por cima do vestido, nos 31 movimentos. O `atravessa` marca PULO em `dano`: é o golpe seco da Mine, corpo e pano juntos.

**Sobrou**

- A mecha da frente encosta no antebraço de metal (até 0,012) em alguns gestos.
- A mão encosta no cabelo de trás (até 0,015) em `escorregar`, `pousar` e `lancar`.
- De joelhos, o colo do vestido fica com dobras facetadas.
- Com as mãos na frente, a manga entra no vestido e no peitoral (até 0,035), por dentro.
- O braço é curto: em `chamar` a mão chega só à base da coroa.
- No começo do `levantar`, por 3 quadros, um risco de poucos pixels na dobra do joelho E.
- Não há osso próprio do indicador: `apontar` é de mão aberta.

**Para o Nathan decidir**

- `corada` e `terna` não coram o rosto (cor em 0). Combina com a palidez dela, mas dá para ligar.
- A coroa pode cair ou ser tirada em cena, por ser um objeto separado.

**Falta:** ligar no jogo. O jogo atual não conhece os sete gestos próprios em outros personagens; no vídeo, a Mine fica parada neles.
