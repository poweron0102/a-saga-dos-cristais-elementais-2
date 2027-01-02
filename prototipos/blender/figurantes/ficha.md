# Figurantes

Gente comum da cidade, em peças que encaixam num esqueleto só. Modelados em código no Blender, sem Tripo. Situação em 01/01/2027: **aprovado pelo Nathan em 01/01/2027**, com os dois retoques pedidos (braços e cabelo) já feitos. Ainda não está ligado no jogo.

| Arquivo | O que é |
|---|---|
| `figurantes_animado.glb` | Todas as peças sobrepostas: 39 objetos `<grupo>__<variante>`, 67 ossos, 19 movimentos, uma textura PNG de 2048 |
| `combos.json` | Cores por grupo, o que combina com o quê e 26 pessoas prontas. Sai de `ferramentas/combos.py` |
| `clipes.json` | Duração, laço, velocidade e `abre` (abaixo) de cada movimento |
| `figurantes.blend` | O mesmo do GLB, com os movimentos |
| `fotos/` | `folha_combos.png`, `camera_do_jogo.png`, `movimentos.mp4`, `retoques.png` (antes e depois) |

## As peças

| Grupo | Variantes |
|---|---|
| rosto (4) | `moca`, `moco`, `velho`, `velha`, cada um com pescoço, olhos e sobrancelhas |
| cabelo (9) | `raspado`, `curto`, `coque`, `repartido` (o coque sem o coque, para usar embaixo de capuz e lenço), `chanel`, `rabo`, `calvo`, `cacheado`, `ondulado` |
| barba (3) | `cheia`, `bigode`, `cavanhaque` |
| chapeu (6) | `gorro`, `boina`, `lenco`, `capuz`, `elmo`, `oculos` |
| tronco (6) | `camisa` (com colete), `casaco`, `avental`, `tunica`, `couraca`, `sueter`. As mãos vêm no tronco |
| pernas (4) | `calca`, `calca_bota_alta`, `saia`, `tunica`. O calçado vem junto |
| extra (7) | `cachecol`, `xale`, `capa`, `luvas`, `bolsa`, `avental_pano` e `sopa` (tigela e colher: **só mostrar em `sentada_comer`**) |

**Material = região que se pinta:** `pele`, `cabelo`, `pano1`, `pano2`, `couro`, `metal`; `fixo` não muda. A textura é quase branca, e a cor entra multiplicando.

**Formas:** `largo` em tronco, pernas, extras e na gola do capuz; `sopa` não tem. Nos rostos: `piscar_E`, `piscar_D`, `olhos_riso`, `olhos_susto`, `sobr_alta`, `sobr_triste`, `boca_sorriso`, `boca_riso`, `boca_triste`, `fala_A`. As barbas têm as quatro da boca: o jogo precisa mandar o mesmo valor para elas.

**No `combos.json`, `por_peca`** troca a cor de uma região só numa peça (calça de outra cor que o colete). `altura` e `cabeca` são a escala do boneco e do osso `cabeca`; criança usa 0,70 e 1,17.

**Braço de quem é largo ou leva bolsa (o jogo precisa fazer):** depois do movimento, `braco_E.rotation = Quat::from_rotation_z(radianos(abre[0] * (largo + extra[0]))) * braco_E.rotation` e, no D, o mesmo com `abre[1]`, `extra[1]` e **ângulo negativo**; `abre` é do movimento, no `clipes.json`, e `extra` é a soma de `combina.braco_abre_por_extra` do `combos.json` (só a bolsa, `[1.5, 0]`). Na passagem entre dois movimentos, misture o `abre` junto. Sem isso, a mão de quem é largo entra no corpo.

**Cabelo:** o material `cabelo` tem rugosidade 1 e metal 0,7 de propósito. O `skin.wesl` soma um brilho branco do sol, e é o metal que o tinge com a cor do fio.

## Medidas para o cenário

- **Altura do assento: 0,165 da altura do boneco.** No jogo, com o tamanho da Mine (2,36), são **0,39 de altura**. O tampo acaba uns 0,10 (0,24 no jogo) à frente do quadril, para a roupa cair; os pés ficam no chão.
- O banco precisa de uns 0,40 de largura por pessoa (0,95 no jogo).
- Encaixes para objeto na mão: ossos `pega_D` e `pega_E`.

## Refazer

```
./fig.sh montar   <pasta>                     # malha, pintura e formas; 25 s
./fig.sh corpo    <pasta> [mov ...]           # ossos, pesos e movimentos; 50 s
./fig.sh exporta  <pasta>                     # GLB, .blend e contagem de triângulos
./fig.sh pessoa   <pasta> todas               # um GLB por pessoa, tirado do completo, para a vitrine
./fig.sh conferir <pasta> viajante            # números e folhas de quadros de uma pessoa
./fig.sh atravessa <pasta> sentada:.3         # pontos de uma peça que furam a de cima, em todas as pessoas
./fig.sh folga    <pasta> todas andar,parada    # distância da mão ao corpo, em milésimos da altura
./fig.sh poses    <pasta> x.png --quem lavadeira,copista --mov sentada:.3,andar:.2    # ateliê, rápido
ferramentas/folha_jogo.sh <pasta> x.png 9 -20,0.6,0 lavadeira copista    # dentro do jogo, com o nome
ferramentas/filme.sh <pasta> x.mp4 viajante arquivista
```

Para ver só a forma: `./fig.sh montar <pasta> --rapido --fotos 'rosto__moca+cabelo__coque+tronco__camisa+pernas__saia/0.5' --vistas 'frente|34|34c'`.

## Acrescentar uma peça

1. Escreva uma função em `partes/<grupo>.py` e ponha o nome dela em `construir()`. O nome da função é a variante. Cada pedaço leva a região em `mat` (`por('pano1', [...])`).
2. Assente nas medidas comuns (`medidas.py`): chapéu por fora de `CABELO_ESP`, roupa de cima por fora de `TRONCO`, pano comprido por fora de `MOLDE`, perna por dentro dele. `largo` sai sozinho; manga, punho, mão e luva engordam em volta do braço, pelo começo do nome do pedaço (`partes/largo.py`).
3. Pedaço com nome novo precisa de uma regra de peso em `vivo/corpo.json`. O que passa por cima dos ombros copia o peso de baixo, em `vivo/pesos_extra.py`.
4. Diga em `ferramentas/combos.py` com o que combina, ponha numa pessoa e rode `atravessa` e `conferir`.

Mudou só cor ou pessoa: `python3 ferramentas/combos.py`, sem refazer o resto.

## Movimentos

Todos próprios, em `vivo/clipes_extra.py`; só o passo de andar e correr usa a marcha da Mine. Em pé: `parada`, `andar`, `correr`, `conversa`, `conversa_brava`, `rir`, `susto`, `pensar`, `comemorar`, `acenar`, `triste`, `tedio`, `apontar`, `dar_de_ombros`, `frio`, `frio_maos`. No banco: `sentada`, `sentada_comer`, `sentada_conversa`.

- A simulação do pano usa uma peça invisível, o `molde`, que não vai para o GLB. Uma simulação serve para saia, túnica, casaco e avental.
- Ao sentar, a roupa dos lados e de trás fica recolhida até o banco e a da frente passa o joelho (fim de `clipes_extra.py`).
- As curvas são enxugadas na exportação (`ferramentas/exportar.py`): de 141 mil chaves para 39 mil, com erro de até 0,0016 no giro e 0,0005 no lugar.

## O que falta ou ficou duvidoso

- **Capa da guarda:** em alguns movimentos um ou outro ponto da ombreira ou da manga aparece por cima da capa, no ombro. Xale e gola do capuz têm o mesmo, bem menos. De longe não se vê.
- **Capa, bolsa e ponta do cachecol não balançam:** seguem o corpo. Só o rabo de cavalo tem mola, e saia, túnica, casaco e avental são pano simulado.
- **Comemorar:** o braço é curto para a cabeça grande; as mãos chegam à altura das orelhas, e não acima da cabeça.
- **Barba cheia** acaba em ponta perto da orelha, de lado.
- **Correr, gente larga:** a mão passa até 0,013 por dentro da largura da roupa, como antes dos retoques: ela cruza na frente do corpo. Em `tedio`, a mão na cintura encosta na roupa.
- **Quem leva bolsa** anda com o braço E mais aberto que o D, para a mão passar por fora dela.
- **Comemorar** começa e acaba com os braços mais abertos que `parada`, porque nele o `abre` é zero; a passagem entre os dois disfarça.
- **Boina e capuz** ainda têm um brilho claro do sol, mais fraco: são pano, e não foram mexidos.
- Sentado, o pano de trás termina reto sobre o banco. Sem banco embaixo, vê-se a roupa suspensa.
- Cada rosto tem uma cor de olho só, porque `fixo` não muda.
- As normais da forma `largo` estão no GLB; as contas de `atravessa` (até uns 13 pontos por pessoa e pose) são quase todas da cintura, escondidas pela barra.
- Depois dos retoques, `conferir` passou sem FALHOU nem OLHE, nos 19 movimentos, em viajante, leitora, ferreiro e menina, e `atravessa` rodou nas 26 pessoas em dez poses. Antes deles, tinha passado também em arquivista, lenhador, padeira, guarda_da_muralha e sargento.
- Nada foi testado trocando peça e cor dentro do jogo: as fotos usam um GLB por pessoa, tirado do completo por `ferramentas/pessoa.py`, que aplica `largo`, `abre` e as cores como o jogo deve fazer.
- Não abra muitos GLBs de pessoa de uma vez na vitrine: 26 passaram de 5 GB de memória. `folha_jogo.sh` abre quatro por vez.
