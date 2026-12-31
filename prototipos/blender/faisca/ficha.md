# Faísca do zero

Raposa de cristal, mascote da vila, modelada em código no Blender. Nada de gerador 3D entrou na malha nem na pintura. Situação em 31/12/2026: **forma e pintura prontas, com uma rodada de correção feita (raiz da orelha e bochecha de lado), vistas pelo Nathan, que pediu esta etapa; rosto, esqueleto e movimentos prontos, esperando ele aprovar os vídeos**. Não está ligada no jogo.

| Arquivo | O que é |
|---|---|
| `faisca.glb` | Modelo final, 13.931 triângulos (limite 14 mil), textura de 2048 com mapa de brilho. Três objetos: `FaiscaCorpo` (10.055), `FaiscaRosto` (3.672) e `FaiscaCristais` (204) |
| `faisca.blend` | O mesmo, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `fotos/jogo_*.png` | Dentro do jogo: frente, lado, costas, rosto, rosto de lado, rosto por trás e a câmera de cima |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas: coincidem 89,6% de frente, 92,6% de lado e 94,5% de costas |

De frente a conta perde porque a referência mostra a cauda bem acima da cabeça (veja abaixo). O branco pintado também é quase da cor do fundo da foto, e o programa conta como furo: na primeira versão, em barro, deu 90,9%, 93,1% e 96,5%.

## Altura sugerida no jogo

**Metade da altura de um adulto, contando as orelhas** (0,50; de 0,45 a 0,55 funciona). O alto da cabeça fica em 0,79 da altura dela, ou seja, perto de 0,40 do adulto. Na vitrine ela aparece do tamanho de gente, porque lá todo modelo é ampliado.

## Refazer

```
comum/rodar.sh faisca <pasta> --tam 2048 --final        # 1 minuto; grava faisca.glb e faisca.blend na pasta
comum/vitrine.sh <pasta> <pasta>/faisca.glb frente lado costas rosto:-20,3,0 rosto_lado:35,3,0 rosto_costas:160,3,0
```

As vistas de rosto prontas da vitrine chegam perto demais para ela; use as de cima. Os volumes ficam guardados na pasta de saída (`.*.npz`): repetir na mesma pasta é mais rápido.

## Como é feita

- `cabeca.py`: um volume macio medido por raios que saem do centro. A malha é uma grade com 4 anéis em volta de cada olho, mais a parede da pálpebra. O desenho do branco está em `BRANCO_Z` (de frente) e `BRANCO_Y` (atrás da bochecha).
- `orelhas.py`: concha com cavidade de verdade, em 17 anéis (`ORELHA`, `VOLTA`). Os 5 primeiros são a raiz: uma aba que nasce rente à pele e sobe em curva (`EMENDA`, `ABA`, `BORDA`, `PE_BORDA`). Ela mede a pele da cabeça: mexeu na cabeça, a orelha se ajusta. O tufo está em `TUFO`.
- `corpo.py`, `peito.py`, `cauda.py`: volumes. Pontas do peito em `CAMADA` e `LADO`; da cauda em `PONTAS`.
- `cristais.py`: cada faceta tem os próprios pontos, por isso a quina é viva.

## Para o Nathan confirmar

- **Altura da cauda.** De frente, a referência põe a ponta em 0,95 da altura; de lado e de costas, em 0,74. Segui o lado e as costas, que concordam entre si. De frente só aparece a pontinha branca atrás da cabeça, e o cristal de cima some.
- **Quatro cristais:** um na testa e três na cauda (um na frente e um de cada lado), como nas vistas.
- **Cristal um pouco mais azul que a ficha** (#30E0E4), para se destacar do pelo turquesa.
- **Sobrancelhas** em relevo branco, sem o contorno do desenho. **Dois risquinhos nas duas bochechas**; na vista de frente o lado direito dela tem só um.
- **Branco e turquesa abaixo da ficha**: a luz do jogo os clareia. O azul leva um pouco de metal (`AZUL_METAL`), senão o sol o deixa leitoso.
- **Almofadas azul-acinzentadas** nas patas: a referência não mostra a sola.

## Defeitos que sobraram

- A aba da orelha é uma peça à parte, assentada na pele: bem de perto, o fim dela embaixo da orelha mostra uma linha fina, um pouco irregular. A borda branca de dentro ainda encontra a cabeça em quina.
- De lado, o tufo da orelha parece uma peça lisa: as três pontas só se leem de frente.
- As pontas do peito são mais grossas e menos numerosas que no desenho, e as de baixo quase se juntam numa barra só.
- As pontas da cauda são rasas; de costas, uma delas aparece como uma gotinha. O azul da base também sobe menos que no desenho.
- Exatamente de lado, a ponta turquesa da bochecha ainda aparece como um volume macio, com um vinco leve junto do branco. As pontas ficaram um pouco mais abertas que na referência, vistas de frente.
- O olho afina embaixo quando visto de lado, porque acompanha o focinho.
- Bem de perto há quinas retas no contorno do alto da cabeça, das orelhas e da bochecha branca.

## Animação

Tudo é próprio: nenhum movimento vem da Mine, porque ela é a única de quatro patas. Os fontes estão em `vivo/`.

| Arquivo | O que é |
|---|---|
| `../../tripo/faisca/faisca_animado.glb` e `clipes.json` | O modelo animado: 14.345 triângulos, 29 ossos, 18 movimentos, 28 formas de rosto, 4,3 MB. É dali que o `cargo elenco` o mostra |
| `fotos/movimentos.mp4`, `fotos/movimentos_lado.mp4` | Todos os movimentos dentro do jogo, de frente e de lado |
| `fotos/expressoes.mp4` | As 21 expressões do jogo |
| `vivo/rosto_faisca.py` | Pálpebras, olhar, sobrancelhas e a boca que abre |
| `vivo/juntas.py`, `ossos_faisca.py` | Lista de ossos e pesos |
| `vivo/quadrupede.py` | A pose de quatro patas: alvo das patas, cauda, orelhas, molas |
| `vivo/clipes_faisca.py` | Os movimentos |
| `vivo/mover_faisca.py`, `ver_faisca.py` | Grava, mede e exporta; folha grande de poucos movimentos |

```
vivo/vivo.sh rosto <pasta>                        # 25 s; expressões e folhas rosto_N.png
vivo/vivo.sh corpo <pasta> [mov ...]              # 15 s; ossos, movimentos e conferir
vivo/vivo.sh glb   <pasta>                        # tudo e <pasta>/faisca_animado.glb
vivo/vivo.sh ver   <pasta> 7 "-90,4" correr:0-13  # quadros grandes, no ângulo pedido
PERTO=2 TAM=480x640 comum/filmar.sh rosto <pasta> <saida.mp4> <pasta>/faisca_animado.glb      # mais perto, a legenda tapa a boca
```

- **Boca:** corte na linha do "w" pintado; parada, é a aprovada. O focinho de cima fica, a mandíbula desce, e atrás há um saco escuro com a língua. Escuro e língua usam um canto livre da textura. Isso somou 414 triângulos aos 13.931 do modelo.
- **Formas que faltam:** `boca_dentes` (ela não tem dentes; o jogo ignora a forma que falta, então "esforço" sai de boca fechada).
- **Olhar:** só o brilho e o claro de baixo andam dentro do botão; a beira do olho não se mexe.
- **Ossos:** pernas da frente são `braco`, `antebraco`, `mao`; as de trás, `coxa`, `canela`, `pe`. No jogo, "pernas" pelo nome são só as de trás: misturar corrida com outro gesto não serve para ela, porque as da frente ficariam com o gesto.
- **A cabeça também anda** (curva de lugar no osso `cabeca`), para o focinho chegar ao chão em `cheirar`, `deitar` e `abatida_fica`. Os outros personagens só têm isso no quadril.
- **Cristais:** objeto `FaiscaCristais`, ainda com o material do corpo; para mudar a cor, o jogo precisa dar a ele um material próprio. Os três da cauda vão inteiros no osso `cauda3`, o da testa na cabeça.
- **`velocidade`** (alturas dela por segundo): andar 0,2151, correr 1,2319. No jogo, multiplique pelo tamanho dela.

### Medidas da última rodada

`conferir` sem nenhum `OLHE` nem `FALHOU`. O que mais estica é `dano` (2,44; limite 2,6), depois `abatida_fica` (2,43) e `deitar` (2,36). Todo laço fecha em 0,0000 e nenhuma sola passa do chão. A pata no apoio foge no máximo 0,002 por segundo em `andar` e 0,019 em `correr`.

### Defeitos da animação

- No `comemorar` e na `esquiva` a pata gira ou escorrega perto de 0,015 no quadro em que toca o chão.
- Deitada e dormindo, o tufo do peito entra até 0,017 no chão. Sentada, a cauda entra 0,008.
- Dormindo, a cauda encosta na bochecha, não no nariz: a cabeça é grande demais para ela dar a volta. Ali ela afunda até 0,014 no pelo.
- No galope, a dobra do cotovelo da frente fica amassada por uns três quadros, quando a pata recolhe.
- `susto`: ela arqueia e ergue a cauda, mas o pelo não se arrepia de verdade.
- Não há passagem de pé para sentada, deitada ou abatida: o jogo mistura uma pose na outra.
- `deitar` e `abatida_fica` precisam da expressão de olhos fechados (`serena` ou `sono`), que o jogo escolhe à parte. O latido de `chamar` também: `grito` nos instantes 0,24 e 0,52.
