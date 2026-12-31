# Capitã Varga do zero

Guarda dos portões da vila, modelada em código no Blender. Situação em 31/12/2026: **forma e pintura prontas; rosto, aço e capa aprovados na primeira revisão, cabelo refeito depois dela; esqueleto, expressões e movimentos prontos, esperando revisão**. Não está ligada no jogo.

| Arquivo | O que é |
|---|---|
| `varga.glb` | Modelo final, 23.584 triângulos, textura de 2048. Dois objetos: `VargaCorpo` e `VargaRosto` |
| `varga.blend` | O mesmo, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `fotos/jogo_*.png` | Dentro do jogo: frente, lado, costas, rosto e rosto de lado e de costas |
| `vivo.py`, `vivo/` | Fontes da animação (veja "Animação") |
| `../../tripo/varga/varga_animado.glb`, `clipes.json` | Modelo animado: 7,3 MB, 69 ossos, 29 formas de rosto, 32 movimentos |
| `fotos/movimentos.mp4`, `fotos/expressoes.mp4` | No jogo, ao lado da Mine |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas: coincidem 96,6% de frente, 92,0% de lado e 96,4% de costas |

## Refazer

```
comum/rodar.sh varga <pasta> --tam 2048 --final          # 1 min; grava varga.glb e varga.blend na pasta
comum/vitrine.sh <pasta> <pasta>/varga.glb frente rosto
comum/rodar.sh varga <pasta> --partes conferencia --barro --vistas ""     # mede se a capa, o cabelo e a mão atravessam o resto
```

`partes/chapa.py` faz toda chapa de aço (friso, canto redondo, avesso) e também a capa. `sem_tampa_solta`, no mesmo arquivo, evita ilha minúscula de textura em cima de outra.

O cabelo tem duas partes: franja e mechas dos lados são peças soltas; da orelha para trás é uma peça só, `cabelo_massa`. Os sulcos dela estão em `SULCOS` e os cortes da barra em `PARTES_BARRA`, no alto de `massa()`.

## A vista de lado foi recentrada

`comum/referencias.py` mede o eixo pelo cano da bota, e a ponta da capa entrou nessa conta: o corpo ficou 0,05 à frente do eixo. `imagens/ref_lado.png` foi deslocada 100 pixels; a original é `ref_lado_original.png`. Rodar `referencias.py` de novo desfaz isso.

## Para o Nathan confirmar

- **Cicatrizes só na bochecha esquerda dela:** uma curta sob o olho e uma comprida até o queixo. A imagem de lado mostra uma no lado direito; foi ignorada.
- **Tirinhas de couro** prendem as placas do quadril ao cinto. Não estão na ficha: entraram para mostrar o que as segura.
- **Aço e panos pintados num tom diferente do da ficha**, porque a luz do jogo clareia e esquenta: o aço é #858C97 na textura para se aproximar de #9AA0A8 na tela.
- **Íris cinza-ardósia**, mais clara que na referência, para a pupila se ler.
- **Unhas só pintadas**, sem malha, para caber em 24 mil triângulos.

## Defeitos que sobraram

- O lado coincide menos (92,0%): a barra da capa segue a vista de costas, e a de lado a desenha mais alta atrás.
- A luz do jogo faz uma mancha amarelada no alto do cabelo, e riscos claros finos entre a franja e as mechas dos lados.
- As pontas da barra, atrás, são mais curtas e redondas que no desenho, e não há a pontinha virada para fora de cada lado.
- O contorno das ombreiras e da gola de aço mostra quinas retas bem de perto.
- Calça e botas puxam para o marrom na luz quente da vitrine, embora a textura seja cinza-azulada.
- A manga encosta na capa por dentro, até 0,0021, onde não se vê.

## Animação

```
comum/vivo.sh rosto varga <pasta>                        # expressões: rosto.blend
comum/vivo.sh corpo varga <pasta>                        # ossos, 32 movimentos, GLB e números
comum/vivo.sh atravessa varga <pasta> capa coxa,canela,pe_ capa
comum/vivo.sh atravessa varga <pasta> capa braco,antebraco,mao capa
TAM=480x640 comum/filmar.sh corpo <pasta> varga/fotos/movimentos.mp4 <pasta>/varga_animado.glb mine
```

- **Próprios dela (10):** `parada` (sentinela, mão no cinto), `andar` (marcha), `conversa`, `continencia` (punho no peito), `barrar`, `ordenar`, `guarda` (punhos altos), `abatida`, `abatida_fica` e `levantar` (mãos nas coxas: o braço dela não chega ao chão na pose da Mine).
- **Da Mine (22):** os outros. Nas quatro corridas o cotovelo abre e a mão volta menos, para o braço não cruzar a capa.
- **Aço:** nenhuma chapa entorta. Peitoral, gorjal e cinto são inteiros num osso. `vivo/duras.py` gira as ombreiras com o braço e abre as escarcelas com a coxa.
- **Capa:** pano simulado preso no peito até z 0,52, direito e avesso com o mesmo peso. As opções `pes` e `folga_pe` de `comum/vivo_pano.py` foram acrescentadas para ela: sem elas a bota fura a capa ao ajoelhar. Quem não usa `pes` não muda.
- **Mão E:** o indicador tem osso próprio, para apontar.
- **Rosto:** `vivo.py` sobe menos a sobrancelha, para não sumir na franja, e ajusta o olho de riso, para a cicatriz não esticar.

| Medida | Pior caso | Limite |
|---|---|---|
| Malha esticada | 2,12 (`comemorar`) | 2,6 |
| Pé no chão | 0,000 | −0,035 |
| Mão dentro do aço ou do cinto | 0,007 (`continencia`, na batida) | não aparecer |
| Emenda do laço | 0,0000 | 0,002 |
| Pernas através da capa, pontos por lado | 0 e 16 (`correr_D`), 6 e 0 (`correr_E`), 0 nos outros | 60 só ajoelhando |
| Braços através da capa | 7 e 7 (`andar`), até 4 nos outros | perto de 0 |

**Falta ou ficou por decidir**

- `correr_D`: a bota ainda encosta na beira da capa por dentro.
- De joelhos, as mãos ficam rente às coxas, sem apertar.
- Ela não tem arma: `guarda` é de punhos e não há golpe próprio.
