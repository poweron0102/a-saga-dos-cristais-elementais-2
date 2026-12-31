# Arquimago Selênio

Arquimago do Conclave das Runas, morador da vila, modelado em código no Blender. Nada da Tripo entrou nele. Situação em 31/12/2026: **forma e pintura prontas; rosto, barba, túnica e runa aprovados na primeira revisão, ponta do capuz refeita depois dela**. **Tem esqueleto, 21 expressões e 32 movimentos, à espera de revisão.** Não está ligado no jogo.

| Arquivo | O que é |
|---|---|
| `selenio.glb` | Modelo final, 23.238 triângulos, textura de 2048. Dois objetos: `SelenioCorpo` e `SelenioRosto` |
| `selenio.blend` | O mesmo, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas: coincidem 94,1% de frente, 96,3% de lado e 93,5% de costas |
| `fotos/lado_a_lado.png` | Mine, Selênio e Rudeus dentro do jogo |
| `../../tripo/selenio/selenio_animado.glb` e `clipes.json` | O animado, para o jogo |
| `vivo.py` e `vivo/` | Rosto, esqueleto, pesos, pano solto e movimentos |
| `fotos/movimentos.mp4` e `fotos/expressoes.mp4` | Ao lado da Mine, dentro do jogo |
| `fotos/jogo_*.png` | Dentro do jogo: frente, lado, costas, rosto e rosto de lado e de costas |

## Refazer

```
../comum/rodar.sh selenio <pasta> --tam 2048 --final      # cerca de 1 minuto; copie selenio.glb e selenio.blend da pasta
../comum/vitrine.sh <pasta> selenio.glb frente lado costas rosto rosto_lado rosto_costas
../comum/rodar.sh selenio <pasta> --partes conferencia --barro --vistas ""      # mede as folgas da barba, do braço e das pernas
```

`capuz.py` para a montagem se a malha dobrar embaixo da ponta de trás (`conferir_dobra`). Se isso acontecer depois de mexer na `PONTA` ou no `smin`, aumente `FIM` ou comece os anéis da ponta mais adiante no eixo.

## Para o Nathan confirmar

- **Roxo abaixo da ficha** (#47366C no lugar de #5B4488): a luz do jogo clareia. Na tela ele fica perto da capa da Mine.
- **Runa um pouco maior e mais grossa que no desenho**, sem halo, para se ler de longe.
- **Olhos um pouco maiores que na referência**, para combinar com os da Mine e do Rudeus.
- **Sem orelhas:** o desenho mostra um pedacinho de pele atrás da costeleta; ali ficam a barba e a sombra do capuz.
- **Ponta do capuz mais larga e redonda que no desenho**, caída 0,015 para o lado esquerdo dele e com duas dobras atravessadas. Como no desenho, em V, ela lembrava uma cabeça de águia. De lado, a silhueta não mudou.
- **Pregas na túnica e vinco no meio do capuz**, atrás: o desenho é mais liso. Entraram para as costas não ficarem vazias.

## O que outros personagens aproveitam

| Arquivo | O que copiar | Onde mexer |
|---|---|---|
| `partes/barba.py` | **Barba comprida numa massa só**, com pontas recortadas | `NASCE`, `ACABA_E`, `ACABA_D`, `FRENTE`, `GROSSO`, `SULCOS` |
| `partes/capuz.py` | **Capuz erguido** com barra, avesso e ponta mole | `CAPUZ`, `FORA`, `DENTRO`, `PONTA`, `VINCOS` |
| `partes/runa.py` | Símbolo em relevo que brilha, assentado no pano | `ALTO`, `BAIXO`, `MEIA`, `LARGURA`, `ALTURA` |
| `partes/mangas.py` | Manga em sino, oca, com barra | `MANGA`, `PREGAS`, `COTOVELO` |
| `partes/tunica.py` | Túnica com pregas, barra e forro | `M.TUNICA`, `VALES`, `FAIXA_Z` |
| `partes/rosto.py` | Rosto com pálpebra da Varga e nariz de bola | `NARIZ`, `PONTE` |

## Defeitos que sobraram

- De costas, resta uma dobra leve à esquerda da ponta do capuz.
- A mão coincide menos que o resto: fica um pouco menor que a do desenho e os dedos são mais separados.
- A manga entra na túnica sem costura: a linha do encontro ainda aparece no ombro, vista de costas, só com menos sombra pintada. Fundir as duas malhas ali deixou a linha serrilhada e foi desfeito.
- De muito perto, a mecha de fora da barba mostra a beira do avesso como uma faixa cinza.
- A barra da túnica ondula mais que a do desenho, que é quase reta.
- Bem de perto há quinas leves no contorno da boca da manga e no fundo do capuz.
- A ponta da barba termina 0,01 mais à frente que na vista de lado.

## Animação

```
../comum/vivo.sh rosto selenio <pasta>       # expressões
../comum/vivo.sh corpo selenio <pasta>       # esqueleto, movimentos e números; exporta selenio_animado.glb
../comum/vivo.sh atravessa selenio <pasta> tunica coxa,canela,pe_ saia
TAM=480x640 ../comum/filmar.sh corpo <pasta> fotos/movimentos.mp4 <pasta>/selenio_animado.glb mine
```

**93 ossos**, 48 deles na túnica. `vivo/clipes_extra.py` tem as poses, em medida dele (`n(x, y, z)` é o lugar do pulso). `vivo/pano_solto.py` cuida do que balança:

- **Barba:** 3 ossos. Pende na vertical e passa por cima do peito, dos braços e das mãos. As costeletas ficam presas ao rosto; o resto desce com o queixo.
- **Mangas:** quatro varetas por boca caem com o peso, sem entrar no braço nem na túnica.
- **Mãos:** são empurradas para fora da túnica e do rosto. Nos clipes com `alisa = 1.` a mão esquerda também fica na frente da barba.
- **Ponta do capuz:** 1 osso. Capuz e runa seguem a cabeça.

**Partes escondidas:** o forro acima da barra e a coxa saem da malha (`esconde` no `corpo.json`). O forro cruzava as pregas e fazia manchas escuras na túnica, e o joelho aparecia por um quadro na passagem de `esquiva` para `correr`.

**Próprios dele:** `parada`, `andar`, `correr` (também de costas e para os lados), `conversa`, `cofiar`, `conjurar` (impacto em 0,95 s), `estudar`, `rir` (segura a barriga), `pensar`, `susto` e `apontar`. **Os outros são da Mine**, com a mão direita, os pés e os trancos adaptados.

**Piores números:** estica 2,42 em `abatida` (limite 2,6), pé 0,000 abaixo do chão, laços fecham em 0,0000. Na túnica, 11 pontos da perna para fora em `reviver`, 9 em `correr_E` e nenhum em `andar`, nas conversas e nos gestos (88 no total; eram 299 antes de `folga_pe` subir para 0,022).

**Sobrou:**

- Bem de perto, em `conjurar` aparecem pontinhos dourados dentro da manga e em `estudar` a barra da manga encosta na barba.
- `apontar` mira para a frente: visto de frente, o braço encurta e se lê pouco. De lado está claro.
- `corada` e `emburrada` não ficam vermelhas nele.
- `estudar` e `pensar` se parecem de frente; de lado, `estudar` está curvado.
- A Mine não tem `cofiar`, `conjurar` nem `estudar`: no vídeo ela fica parada nesses três.
- De joelhos, a barra da túnica entra um pouco no chão irregular do mapa.
- `vivo.sh mao` acusa até 0,060 no peito: é a barba, que passa na frente das mãos. `atravessa` só foi medido na túnica. Mangas e barba foram conferidas nos vídeos.
