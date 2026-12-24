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

Saia e capa grande não cabem aqui. Veja `ossos.py` e `medir_saia.py` da Mine: aro de ossos em volta da cintura, seguindo as coxas. Meça o quanto a perna aparece **pela câmera do jogo** (42° para baixo, em 8 direções), não de frente.

## Roupa larga sobre braço e perna

Capa curta e saia se resolvem fazendo **o pano girar junto com o osso que está embaixo**, e a mola balança em torno dessa pose. Exemplo em `repouso()` de `prototipos/tripo/mine/ferramentas/boneco.py`: `CAPA_SEGUE`, `CAPA_MAX` e, na mesma função, a saia com a coxa.

- A frente da capa segue 75% do giro do braço, o lado 100%, e para em 55°: acima disso o pano escorrega do braço.
- Braço solto junto do corpo não conta, senão puxa o pano para dentro.
- **Não empurre o pano para fora do braço por colisão.** Foi testado: parou de furar, mas a capa virou babado e dava pulos de um quadro para o outro.

Meça antes e depois, com o mesmo comando:

`rodar.sh pano prototipos/tripo/mine/etapas/mine.blend 4 ombro_,braco_,antebraco_ capa_`

- `fura` só compara versões: braço que sai pela abertura da frente também conta. Na Mine foi de 1905 para 1366, e parada, de 28 para 0.
- `tranco` mostra pulo. Pano e corpo altos juntos é um golpe rápido (`dardo`, `carona_lancar`); só o pano alto é defeito.
- Depois olhe parada, guarda, conversa, esquiva e queda no vídeo. Consertar o furo e criar um pulo é pior que o furo.

## Acessórios

`encaixes` são ossos que não deformam nada: `pega_D`, `pega_E`, `cinto`, cada um com `[pai, cabeça, cauda]`. Objeto preso a encaixe troca de mão, some ou cai sem mexer no corpo.

Copie [exemplos/acessorios_extra.py](../exemplos/acessorios_extra.py) para a pasta de trabalho. `rodar.sh ossos` chama `montar` sozinho. As formas vêm de `acessorios.py` da Mine: `torno` gira um perfil, `tubo` segue uma linha, `caixa` tem quina, e a cor é uma palavra da paleta. Desenhe a partir da arte do jogo.

- Origem do objeto no punho, cabo ao longo de Z.
- Confira a altura da pegada: a ponta do cajado entrava no chão.
- Peça que se transforma, como o livro que abre, usa forma (`shape key`).

## Limites do jogo

- No máximo **4 ossos por ponto**. O script corta o resto.
- Não junte duas malhas do mesmo personagem sem motivo: o rosto separado do corpo é útil, mais que isso pesa.
