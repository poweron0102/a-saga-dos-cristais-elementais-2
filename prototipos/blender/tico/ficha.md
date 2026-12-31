# Tico do zero

Menino aprendiz da vila, modelado em código no Blender. Nada de gerador 3D entrou na malha nem na pintura. Situação em 31/12/2026: **forma e pintura prontas; esqueleto, expressões e movimentos feitos, esperando o Nathan ver**. Não está ligado no jogo.

| Arquivo | O que é |
|---|---|
| `tico.glb` | Modelo final, 23.871 triângulos, textura de 2048. Três objetos: `TicoCorpo`, `TicoRosto` e `TicoOculos` |
| `tico.blend` | O mesmo, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `fotos/jogo_*.png` | Dentro do jogo: frente, lado, costas, rosto, rosto de lado, rosto por trás e a câmera de cima |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas: coincidem 94,5% de frente, 93,3% de lado e 94,1% de costas |
| `vivo.py`, `vivo/` | Fontes do rosto em movimento, do esqueleto e dos movimentos |
| `../../tripo/tico/tico_animado.glb` e `clipes.json` | O modelo animado, com 32 movimentos e 29 formas de rosto: `cargo elenco` o mostra |
| `fotos/sorriso_aprovado_e_animado.png` | A foto aprovada, à esquerda, e `boca_sorrisao` no jogo |
| `fotos/movimentos.mp4`, `fotos/expressoes.mp4` | Tudo ao lado da Mine, dentro do jogo |

## Refazer

```
comum/rodar.sh tico <pasta> --tam 2048 --final        # 1 a 1,5 min; grava tico.glb e tico.blend na pasta
comum/vitrine.sh <pasta> <pasta>/tico.glb frente lado costas rosto
```

A conta do cabelo leva uns 20 s e fica guardada na pasta de saída (`.cabelo_*.npz`): repetir na mesma pasta é bem mais rápido. Com `--barro` o cabelo sai mais grosso.

## Como o cabelo é feito

Um volume só (`partes/cabelo.py`): um miolo cheio e cerca de 65 mechas em chifre, somadas com emenda macia. Na franja o vale entre as mechas é fechado; atrás é macio (`emenda()`), porque vinco fino quebra o brilho. Para mudar uma mecha, mexa nos pontos dela em `lista()`: `solta` é a que aparece na silhueta, `deitada` a que corre rente à cabeça e só levanta a ponta.

## Decisões tomadas aqui, para o Nathan confirmar

- **Dentes numa faixa só**, sem o risco cinza do meio que a imagem de frente tem.
- **Cabelo pintado mais escuro que o pedido** (#67402A no lugar de #7A4A2A): a luz do jogo clareia e puxa para o laranja.
- **Cabelo mais fosco que o do Rudeus**: aspereza 0,76 e um quarto de metal (`CABELO_METAL`). Com a aspereza dele, 0,43, o sol virava mancha clara no castanho.
- **Pontas da testa e do alto dos lados deitadas**, varrendo para trás; na referência elas sobem mais. Em pé, liam como chifres. É por isso que a silhueta coincide um ponto a menos que na primeira versão.
- **Canto da boca** num triângulo escuro pequeno, em vez das manchas grandes da referência.
- **Franja um pouco mais curta que na referência**, para as sobrancelhas não sumirem na câmera do jogo.
- **Vista de lado:** a imagem tem a boca fechada; o modelo segue a de frente.
- **Cordão claro**, como nas vistas. Na ficha original ele é marrom-escuro.
- **Mãos sem unhas**, como na referência.

## Defeitos que sobraram

- De lado, o vão entre as pontas do topo do cabelo é mais cheio que no desenho, e a frente do alto da cabeça ficou mais baixa, sem a ponta que sobe na testa.
- As mechas viradas para a câmera mostram a ponta como um biquinho, de perto.
- Bem de perto há quinas retas no contorno dos aros, da orelha e das pontas do cabelo.
- De lado, a mão termina uns 0,02 acima da referência. As imagens discordam; segue a de frente.
- A sola é mais reta nos cantos que no desenho.
- O brilho do sol ainda deixa um filete claro na barra de trás do colete.

## Animação

```
P=$(mktemp -d); L=$(mktemp -d)
SEM_BOCA=1 comum/rodar.sh tico $L --tam 2048 --final     # o mesmo boneco sem a boca pintada; o interruptor está em partes/rosto.py e por padrão não muda nada
cp $L/tico.blend $P/liso.blend
ENTRADA=$P/liso.blend comum/vivo.sh rosto tico $P        # expressões: grava rosto.blend e as folhas
comum/vivo.sh corpo tico $P                              # esqueleto, 32 movimentos, GLB e números
comum/filmar.sh corpo $P tico/fotos/movimentos.mp4 $P/tico_animado.glb mine
POSE=conversa PERTO=5 comum/filmar.sh rosto $P tico/fotos/expressoes.mp4 $P/tico_animado.glb mine
```

O filme das expressões usa a pose de `conversa`: em `parada` o Tico olha em volta e o rosto sai do quadro. `comum/entregar.sh tico $P $L/tico.blend` faz tudo isso de uma vez.

**Números (`conferir`):** sem `FALHOU` nem `OLHE`. Pior estica 1,87 em `esquiva` (limite 2,6), pé 0,002 abaixo do chão em `pousar` e `reviver`, todo laço fecha em 0. Nenhuma expressão encosta nos óculos: a folga fica nos 0,0033 do rosto parado.

**Rosto (`vivo.py`)**
- A malha parada é um sorriso fechado. `boca_sorrisao` devolve a cara aprovada, pela mesma curva da boca pintada, com uma faixa só de dentes que acaba antes do canto.
- `boca_riso` e as falas são maiores que as dos adultos.
- Três ajustes sobre `comum/`, feitos aqui sem mexer lá: a arcada é mais estreita (a de fábrica saía pelo queixo), a cavidade é mais rasa (o pescoço passa por dentro da cabeça e batia nela) e o alcance da bochecha é maior (o canto sobe muito e dobrava).

**Esqueleto (`vivo/corpo.json`)**
- O cotovelo fica em (0,146, 0,020, 0,420), logo acima da dobra da manga, e não onde `medidas.py` diz. A dobra e o antebraço usam a mesma passagem: com o braço dobrado ele não fura a dobra.
- Óculos inteiros no osso da cabeça, no objeto `TicoOculos`. Barra da bermuda rígida na coxa; perna, meia e bota à parte.
- Cabelo na cabeça, com uma corrente leve no topete (limite de 8 graus).
- O indicador da mão E tem osso próprio (`vivo/pesos_extra.py`): é ele que empurra os óculos e aponta. Nos outros movimentos repete os dedos.

**Movimentos (`vivo/clipes_extra.py`)**, escritos nas medidas dele, não nas da Mine:
- Pedidos: `parada` (balança na ponta dos pés e olha em volta), `andar` saltitante, `correr` e as três corridas de lado e de costas, `conversa` com as duas mãos, `pular` (laço), `ajeitar_oculos`, `cocar_cabeca`.
- Refeitos porque a mão da Mine entrava no rosto, na barriga ou ficava no ar: `rir` (mãos na barriga), `susto`, `pensar` (dedo no queixo), `comemorar`, `acenar` (na ponta dos pés), `tedio` (bate o pé), `triste`, `apontar`, `abatida`, `abatida_fica`, `levantar`.
- Da Mine, sem mudar: `guarda`, `esquiva`, `dano`, `empurrada`, `escorregar`, `cair`, `pousar`, `reviver`, `usar`, `conversa_brava`, `dar_de_ombros`.

**O que sobrou**
- Os braços são curtos para a cabeça: para o dedo chegar à ponte dos óculos ele baixa a cabeça, e a franja tapa parte do rosto na câmera alta do jogo. A dobra da manga encosta 0,010 embaixo do queixo nessa hora; não aparece nos vídeos.
- Em `cocar_cabeca` os dedos entram 0,024 no cabelo, de propósito.
- Em `reviver` a manga direita entra 0,014 na coxa. Em `rir` a palma afunda 0,007 no colete.
- Com os braços para cima as mãos param na altura das orelhas.
