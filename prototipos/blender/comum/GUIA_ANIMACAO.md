# Guia: dar vida a um boneco do ateliê

Rosto que se mexe, esqueleto, movimentos e vídeo para os personagens de `prototipos/blender/<nome>/`. É a skill [animar-personagem](../../../.claude/skills/animar-personagem/SKILL.md) com o que muda para malha feita em código. **Leia a skill e as quatro referências dela primeiro**; aqui só está a diferença. O exemplo pronto é a Odete: `odete/vivo/corpo.json`.

## Ferramentas

```
comum/vivo.sh rosto     <nome> <pasta> [formas ...]    # 29 expressões, boca de verdade; folhas rosto_N.png (15 s)
comum/vivo.sh corpo     <nome> <pasta> [mov ...]       # esqueleto + movimentos + conferir; folhas movimentos_N.png
comum/vivo.sh glb       <nome> <pasta> [mov ...]       # movimentos e <pasta>/<nome>_animado.glb
comum/vivo.sh atravessa <nome> <pasta> <peça> coxa,canela,pe_ saia     # perna fora da saia; manga: braco,antebraco capa
comum/filmar.sh corpo   <pasta> <saida.mp4> <pasta>/<nome>_animado.glb [mine]      # dentro do jogo, sem compilar
comum/filmar.sh rosto   <pasta> <saida.mp4> <pasta>/<nome>_animado.glb [mine]
```

`vivo.sh` sem argumentos lista tudo. `SO="correr rir"` escolhe o que filmar; `GIRO=70` lado, `160` costas; `PERTO=7` aproxima; `ALTO=30` olha de cima.

- **Pasta de trabalho temporária** (no seu scratchpad). Os fontes ficam em `<nome>/vivo.py` e `<nome>/vivo/` e são copiados para a pasta a cada rodada.
- **Máquina:** todos esses comandos já entram na fila (2 por vez na máquina toda, prioridade baixa). Não rode Blender nem o jogo por fora dela, não compile nada (`cargo`, `filmar.sh` da skill) e não use mais de dois ao mesmo tempo.
- Trabalhe com 3 a 6 movimentos por vez (20 s). O conjunto inteiro só no fim.
- **Não edite o que está em `comum/`, na skill nem em `prototipos/tripo/mine/`.** Outros agentes usam ao mesmo tempo. Defeito de verdade em `comum/`: conserte com a menor mudança possível, sem mudar o comportamento de quem já funciona, e conte no relatório.

## 1. Rosto

`expressoes.py` lê a borda do olho, o fundo e a pele de `partes/rosto.py`, então quase tudo sai pronto. O que é do personagem vai em `<nome>/vivo.py`:

```python
ROSTO = dict(sobr=.7, bojo=.006, parada=(.030, .004), queixo_segue={'barba': 1.})   # chaves e padrões: PADRAO, no alto de expressoes.py
def formas(m, olhos, boca): ...     # opcional: ajusta deslocamentos dos olhos (olhos['piscar_E'], n x 3) e posições da boca (boca['fala_A'])
def limpar(m): ...                  # opcional: antes de recortar a boca
```

- A malha parada é a boca **fechada**, com a largura e a curva da boca pintada aprovada. Boca pintada maior que o recorte: monte antes uma versão sem ela na textura (um interruptor em `partes/rosto.py`, que por padrão não muda nada) e aponte com `ENTRADA=<arquivo.blend>`.
- Olhe as folhas em tamanho cheio. Cada expressão tem quatro quadros: metade da força, inteira, a 45° e de cima.
- O que procurar: íris ou branco furando a pálpebra, fresta no canto, cílio amassado, dente ou língua fora do lábio, sobrancelha entrando no cabelo ou no chapéu, linha velha da boca sobrando, risco ou mancha na pele em volta da boca.
- `corado` e `brilho` da boca ficam em 0: são decisão do Nathan.

## 2. Esqueleto

`corpo.json` como na skill, com estas diferenças:

- **`pecas` aceita o começo do nome:** `"manga"` vale para `manga_E` e `manga_D`; ganha a chave mais comprida. A lista de peças é `ob['pecas']`.
- **Pescoço separado:** cabeça, olhos, cílios e cabelo são `rigida` em `cabeca`; o pescoço é `tronco`. Se a cabeça abaixar e abrir fresta, veja a margem.
- **`panos`:** saia, túnica, manto e capa simulados, em qualquer personagem. Os campos estão no alto de `vivo_pano.py`. Na peça: `{"regra": "pano", "pano": "saia", "base": {"regra": "tronco"}}`. Acima do `topo` vale a regra de `base`, então uma túnica inteira pode ser uma peça só. **Todas as camadas do mesmo lugar usam o mesmo pano** (vestido, forro, avental, laço, manto): assim uma não fura a outra. Só existem os nomes `saia` e `capa`, porque o jogo separa as pernas do resto pelo nome do osso.
- **Peça com direito e avesso, ou chapa sobre pano:** o mesmo peso nos dois lados. As regras já fazem isso quando a regra é a mesma e os pontos são vizinhos.
- **`esconde`:** `{"forro": 0.150, "perna": 0.190}` tira as faces da peça acima dessa altura. Use em todo forro de saia ou túnica, e na coxa de quem usa roupa comprida: a malha grossa do forro cruza as dobras do pano e faz **manchas escuras** nele, que nenhum número acusa.
- **`objetos`:** `{"TicoOculos": ["aro", "ponte"]}` tira peças do corpo para um objeto próprio no GLB. O rosto se separa sozinho.
- **`mostra`:** `{"pega_caneca": ["servir"]}`: o osso (e o objeto preso nele) só aparece nesses movimentos; nos outros encolhe até sumir. Use um encaixe próprio e deixe `pega_D` e `pega_E` livres para o jogo.
- `pesos_extra.py` (`ajustar(pesos, malha, peça, nomes)`) é o último recurso.
- `tronco` são as cápsulas que empurram as mãos para fora do corpo. Com saia larga ou barriga, ponha mais de uma.

## 3. Movimentos

**Lista dos moradores** (sem magia nem livro, que são da Mine):

```
"movimentos": ["parada", "guarda", "andar", "correr", "correr_tras", "correr_E", "correr_D", "esquiva", "dano", "empurrada", "escorregar", "cair", "pousar", "abatida", "abatida_fica", "levantar", "reviver", "usar", "conversa", "conversa_brava", "tedio", "apontar", "dar_de_ombros", "rir", "susto", "pensar", "comemorar", "acenar", "triste"]
```

Além deles, **o jeito do personagem**, em `clipes_extra.py`: refaça `parada`, `andar` e `conversa` (o que mais se vê num morador) e crie os próprios. Poses nas medidas da Mine, com a mesma sintaxe. Nome próprio em minúsculas, sem acento, com `_`.

- O corpo da Mine é magro: em corpo largo confira mão na barriga, na saia e na manga.
- Braço esticado para baixo com o ombro caído, e não boneco de T. Mãos nunca espelhadas à risca por muito tempo: um lado respira diferente.
- Personagem velho não corre como criança. Mude ritmo, passo e inclinação do tronco nos que você refizer.

**O que o Nathan reprova** (ele mesmo olha, a 1/4 da velocidade, de lado e por trás): objeto que parece voar, braço em pose pouco natural, saia ou capa atravessada por braço, mão ou perna, mão que dá volta, objeto entrando na perna, cabelo ou pano parado durante a queda, acessório sem nada que o prenda.

## 4. Conferir

1. `vivo.sh corpo` sem nenhum `FALHOU` nem `OLHE`.
2. Abra **todas** as folhas `movimentos_N.png` (oito quadros por movimento, frente e lado). Os números não veem mão dentro do corpo.
3. `vivo.sh atravessa` para cada pano. Serve para comparar com a rodada anterior. Referência, na Odete: até uns 60 por lado, só em ajoelhar e mergulhar; perto de 0 em andar, conversar e nos gestos.
4. Filme no jogo e abra a `_folha.png`: frente, lado (`GIRO=70`) e costas (`GIRO=160`) de `parada andar correr conversa` e dos movimentos próprios. A luz do jogo mostra o que o Blender esconde.
5. Filme de perto (`PERTO=6 TAM=640x640`) todo movimento em que a mão chega ao rosto: `rir`, `pensar`, `susto` e os próprios. Nos da Mine, o dedo pode entrar na boca de quem tem o braço mais curto, e `conferir` não acusa. `vivo.sh mao <nome> <pasta>` mede isso. Barba e malha aberta dão alarme falso, até 0,060.
6. Filme também as passagens: `SO="esquiva correr dano correr abatida levantar"`. O jogo mistura dois movimentos por alguns quadros, e o joelho pode furar o pano só ali.

## 5. Entregar

`comum/entregar.sh <nome> <pasta>` refaz tudo dos fontes, confere, copia o modelo e grava os dois vídeos (`SO_MODELO=1` pula os vídeos). O Tico entra com o modelo montado sem a boca aberta, como diz a ficha dele. A Faísca tem ferramentas próprias em `faisca/vivo/`. Com todos entregues, `python3 comum/filme_elenco.py` junta os oito em `fotos/elenco_animado.mp4`.

| Onde | O quê |
|---|---|
| `prototipos/blender/<nome>/vivo.py`, `vivo/` | Fontes: `corpo.json`, `clipes_extra.py`, `acessorios_extra.py` e, se houver, `pesos_extra.py` |
| `prototipos/tripo/<nome>/<nome>_animado.glb` e `clipes.json` | O modelo animado. É dali que o `cargo elenco` o mostra ao Nathan |
| `prototipos/blender/<nome>/fotos/movimentos.mp4` | Todos os movimentos, ao lado da Mine (`TAM=480x640`) |
| `prototipos/blender/<nome>/fotos/expressoes.mp4` | As 21 expressões, ao lado da Mine |
| `prototipos/blender/<nome>/ficha.md` | Seção "Animação": comandos para refazer, o que é da Mine e o que é próprio, o que falta. Corrija o que a ficha antiga dizia do esqueleto |

Não ponha nada em `assets/`, não mexa em `src/` e não faça commit. A forma e a pintura já foram mostradas ao Nathan: não mude o visual para facilitar a animação.
