# Etapa 2: esqueleto, pesos e acessórios

Tudo sai do `corpo.json`. O modelo tem altura 1, pés em z = 0 e frente em -Y. O lado **E** é o esquerdo do personagem, em +X. Só se escreve o lado E: o D é espelho.

## Medir as juntas

1. `rodar.sh separar` imprime a caixa de cada peça. Ela já dá cintura, punho, topo da bota e ombro.
2. Ache o centro de cada junta cortando a malha: média dos pontos da peça numa fatia fina de z ou de x. O osso passa pelo **meio** do volume, não pela frente da roupa.
3. Cotovelo e joelho ficam um pouco **fora da reta** entre as pontas, para o lado em que dobram. Reta perfeita não tem para onde dobrar.

`juntas` precisa de: `quadril, coluna, peito, pescoco, cabeca, topo`; `ombro, braco, cotovelo, pulso, dedos, dedos2, ponta, polegar, polegar_ponta`; `coxa, joelho, tornozelo, pe_ponta`. `palma` é para onde a palma olha com o personagem parado.

## Regra de cada peça

Toda peça do `pecas.json` precisa de uma regra em `pecas`, senão o script para e diz qual falta.

| Regra | Para | Campos |
|---|---|---|
| `rigida` | Óculos, orelha, cinto, fivela, barra | `osso`; `{s}` vira o lado |
| `cabeca` | Rosto cujo pescoço some na gola | `margem`, `atras_de` (só o que está atrás desse y segue o pescoço) |
| `tronco` | Camisa, vestido até a cintura | |
| `perna` | Calça, bota, perna nua | `topo` e `virilha`: onde a coxa começa a mandar e em quanto; `meio`: largura da passagem entre as pernas; `fundo`: z em que elas se separam |
| `braco` | Braço, luva, punho | `ossos` da fila, `polegar` |
| `manga` | Jaqueta: tronco e braço na mesma peça | `raio` em volta do braço, `tronco_x`, `axila_z`, `ossos` |
| `fixa_e_solta` | Cabelo, lenço, capa, rabo | `base` (osso ou `tronco`), `correntes` |

Depois das regras, o peso é alisado entre vizinhos. A peça dura não muda, mas puxa a mole que encosta nela. Foi o que resolveu a calça rasgando no cinto. `alisar_mais` repete o alisamento em volta de uma junta: `[[ponto], raio, vezes]`. Axila e virilha sempre precisam.

## Peças que balançam

Cada item de `soltas` é uma corrente: `pontos`, `pai`, `raio` da malha que ela pega e `par` para ter os dois lados.

- `mola: [força, freio]`: 120 e 11 para pano, 300 e 16 para cabelo espetado, que só treme.
- `limite`: quantos graus sai do lugar. `vento`: quanto a corrida empurra.
- `pende`: de 0 a 1, puxa para baixo. Cabelo comprido precisa: sem isso ele fica duro quando a cabeça abaixa.
- `bate_em`: cápsulas do corpo que a corrente não atravessa.

Saia e capa não cabem aqui: use o pano simulado, na seção seguinte.

## Roupa larga sobre braço e perna

Capa e saia são **pano simulado**: uma grade de pontos com fio que não estica, empurrada para fora por pernas, braços e tronco. Os ossos do pano são nós dessa grade. Exemplo completo na Mine, em `prototipos/tripo/mine/ferramentas/`:

- `ossos.medir` tira a grade da própria malha e grava `medidas.json`; `Pesos.pano` pesa cada ponto entre os quatro nós mais próximos.
- `tecido.py` simula. `COXA`, `CANELA`, `BRACO`, `ANTE`, `BACIA` e `TRONCO` são o contorno do corpo: meça de novo para outro personagem.
- `poses.gravar` leva o corpo de pé até a primeira pose antes de gravar, senão a saia nasce debaixo das pernas de quem está sentado.
- O lado por onde o ponto sai do corpo é escolhido (`saida`). Empurrar pelo caminho mais curto joga o pano para dentro das pernas.
- Coxa muito erguida: o pano deita em cima dela (`no_colo`). Sentada precisa de `assento` no movimento, a altura do banco.
- Vento para cima quase não vale para a saia, e a frente da capa não passa da gola.
- O que fica escondido debaixo do pano pode afinar um pouco (`ossos.afinar`). Acaba com os pontinhos de pele.
- Não volte para um osso por gomo com regra de ângulo: atravessava a perna, e o braço furava a capa em toda corrida.

Meça antes e depois com `conferir_roupa.py` da Mine. Ele acha braço fora da capa, coxa fora da saia, mão na saia, cajado no corpo, mão que dá volta e tranco do pano, com o segundo de cada um. Os números de `mão` contam também a mão embaixo da barra: confirme na foto.

## Mãos, cajado e objetos no cinto

- `poses.posar` afasta a mão da saia, da coxa e do livro, e inclina o cajado para ele passar por fora do corpo.
- `punho_firme` escolhe como a mão envolve o cabo olhando o movimento inteiro. Quadro a quadro, a mão dava uma volta quando o braço alinhava com o cajado.
- Objeto no cinto segue a **pele da saia**, não o quadril, e precisa de tira visível até a cintura. Preso só ao quadril, parece que voa.

## Acessórios

`encaixes` são ossos que não deformam nada: `pega_D`, `pega_E`, `cinto`, cada um com `[pai, cabeça, cauda]`. Objeto preso a encaixe troca de mão, some ou cai sem mexer no corpo.

Copie [exemplos/acessorios_extra.py](../exemplos/acessorios_extra.py) para a pasta de trabalho. `rodar.sh ossos` chama `montar` sozinho. As formas vêm de `acessorios.py` da Mine: `torno` gira um perfil, `tubo` segue uma linha, `caixa` tem quina, e a cor é uma palavra da paleta. Desenhe a partir da arte do jogo.

- Origem do objeto no punho, cabo ao longo de Z.
- Confira a altura da pegada: a ponta do cajado entrava no chão.
- Peça que se transforma, como o livro que abre, usa forma (`shape key`).

## Limites do jogo

- No máximo **4 ossos por ponto**. O script corta o resto.
- Não junte duas malhas do mesmo personagem sem motivo: o rosto separado do corpo é útil, mais que isso pesa.
