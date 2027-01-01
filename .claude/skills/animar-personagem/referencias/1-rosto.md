# Etapa 1: rosto que se mexe

Só para personagem que fala ou tem close. Depois da textura, porque a pintura é retocada junto.

**A imagem da Tripo não precisa sorrir.** A boca é sempre refeita aqui, sem crédito, e fica melhor que a que vem. O Nathan aprovou este método nos dois personagens em 28/12/2026: [vídeo](../../../../prototipos/bocas/antes_depois.mp4) e [de perto](../../../../prototipos/bocas/de_perto.png).

## Boca

O alvo: abertura em "D", fio escuro bem fino na borda, faixa branca de dentes em cima, língua arredondada em degradê de carmim para coral e fundo escuro. `scripts/boca.py` faz isso em qualquer rosto: recorta uma elipse na pele, costura os lábios em anéis, põe cavidade, dentes e língua, e repinta usando a pele em volta. A malha parada é a boca fechada.

```python
b = Boca(ob, pele, apagar, z0, larg, sobe, desce, nariz_z)  # ob sem shape keys, altura 1, frente em -Y
de = b.gravar()                                             # índice antigo de cada ponto; -1 é novo
b.preparar(mexe, queixo=...)                                # pele que acompanha, e quanto desce com o queixo
p = b.forma(larg, canto, cima, baixo, queda, bico, ...)     # posições de uma forma, alturas a partir de z0
b.pintar({'basecolor': ..., 'normal': ..., 'rm': ...})
```

Comece copiando o script do caso mais parecido:

| A boca que veio | Copie |
|---|---|
| Peça solta, com dentes e língua próprios | `prototipos/tripo/mine/ferramentas/etapa2b_boca.py` |
| Lábios na própria pele do rosto, aberta ou sorrindo | `prototipos/tripo/rudeus/ferramentas/boca_nova.py`: acha a dobra velha, alisa o vinco dos cantos e depois troca |

1. **Meça `z0`, `larg` e `nariz_z`.** `larg` ficou em 0,039 no Rudeus e 0,032 na Mine. O nariz fica uns 0,02 acima de `z0` e a ponta do queixo uns 0,04 abaixo.
2. **`pele` e `apagar` são máscaras por ponto.** Em `apagar` entram os dentes, a língua, os lábios e o interior velhos.
3. **Formas:** parta das do Rudeus, multiplicadas por `larg / 0,0393`, e ajuste olhando.
4. **Cor:** `corado` e `brilho` no lábio são decisão do Nathan para cada personagem. A Mine tem; o Rudeus não (`corado` com força 0 e `brilho=0`).

| Em `forma` | O que faz |
|---|---|
| `redonda`, `cheia` | Curva do lábio de cima e do de baixo. Riso: em cima quase reto (0,9), embaixo cheio (0,8) |
| `dente` | Sobe ou desce a ponta dos dentes de cima. Negativo mostra mais. Em O e U, positivo, para sumirem |
| `dc=0, db=0` | As duas fileiras fechadas: sorrisão do Rudeus e `boca_dentes`. Sem `db`, os de baixo se escondem |
| `dc=0` | Forma de boca fechada |
| `lingua` | Altura da língua na abertura. O padrão é 0,5; em O e U use 0,2, para o fundo escuro aparecer |

O que já deu problema e está resolvido em `boca.py`. Não desfaça:

- **Contorno grosso e marrom:** a parede do lábio fechava para dentro. Agora há um fio de malha e a parede abre para trás.
- **Borda serrilhada:** a boca tem uns 75 px na textura de 2048. A troca de cor cai na aresta da malha, não na pintura.
- **Fundo com mancha bege:** o `skin.wesl` soma brilho branco de sol até no fosco. A cavidade e o fio vão como metal no mapa, e o brilho segue a cor escura.
- **Vermelho aceso:** a luz do jogo clareia muito. As cores da língua e do fundo são de propósito bem mais escuras que as da referência. Calibre no jogo, não no Blender.
- **Dentes e língua furando a pele:** `_recolher` mede cada ponto por raio e recua quem passaria à frente.
- **Dentes invisíveis na câmera do jogo:** ela olha de cima. Os de cima ficam logo atrás do lábio.

## Olhos e sobrancelhas

Em `prototipos/tripo/rudeus/ferramentas/preparar.py`. As curvas `CIL` e `PAL` são lidas da malha do Rudeus: em outro personagem, meça de novo. O que deu problema e já está resolvido lá:

- **Pálpebra escura ao fechar:** a pele esticada fica plana. `acertar_luz` aponta a normal para fora no GLB.
- **Frestas brancas:** o branco do olho vaza na pele em volta. `sem_branco` limpa.
- **Pelos no cílio:** a tinta borrada estica junto. `tinta_cilio` refaz a borda.
- **Íris fantasma:** há uma cópia pintada atrás da íris. `branco` cobre.

## Nomes das formas

Use os mesmos em todos, e `src/game/visuals/mine/face.rs` funciona sem mudança: `piscar_E/D`, `olhos_riso/susto/tedio/brava/triste`, `olhar_E/D/cima/baixo`, `iris_pequena`, `sobr_brava/triste/alta/torta`, `fala_A/E/I/O/U`, `boca_sorriso/sorrisao/riso/triste/grito/dentes/bico/torta`.

## Corar

Não precisa de textura nova: o `skin.wesl` pinta as bochechas por cima da pele. Só a Mine cora hoje. Para outro personagem:

1. **Meça as bochechas na textura.** Desenhe o rosto de frente guardando a UV de cada ponto e leia três coisas: o meio do rosto em `u` e `v`, quanto cada bochecha se afasta dele em `v` e o raio dela. A bochecha fica logo abaixo do canto de fora do olho. O shader conta com o rosto deitado na UV, com a testa para o lado do `u` menor; se vier em pé, troque os eixos lá.
2. **Ponha uma linha em `CHEEKS`** (`src/game/visuals/mine.rs`) com o nome da malha do rosto e essas medidas. Quem não está lá não cora.
3. **Confira a 60 px, de cima e na luz da Forja**, e não de frente no Blender. Dali o que mais aparece é o véu sobre o nariz, e um rosa claro some no laranja: por isso a cor é forte e tem um pouco de luz própria.

Os humores que coram são `corada`, `emburrada` e `terna`. Quanto cada um cora e vira o rosto está em `shy`, em `face.rs`. A força vai por personagem em `Look::blush`, nos 4 bits que no cenário são o pontilhado. Quem vira a cabeça é `look_away`, em `view/actors.rs`, com os ossos `pescoco` e `cabeca`.

**Não crie outro bloco `uniform` no material:** o WebGL só garante 12 por desenho e o dos personagens já usa os 12. Junte o número novo num que já existe, como `cheeks` fez com `lit`.

## Conferir

- **O jogo não lê JPEG:** exporte as texturas em PNG, 2048 para cor e relevo, 1024 para metal.
- Abra no jogo antes de dizer que está pronto. A luz de lá mostra defeito que o Blender não mostra.
- Mostre **vídeo**, não foto: `scripts/filmar.sh rosto` passa por todas as expressões, 1,5 s cada.
- Filme também de lado, com `GIRO=0.6 filmar.sh rosto`, e com uma fala (`mine fala N`, em [4-jogo](4-jogo.md)).
- Fotografe cada forma da boca a **50% e a 100%**, de frente, a 45° e uns 20° de cima, que é a câmera do jogo. A fala passa pela metade do caminho, e é lá que os dentes sumiam.
- Confira se a boca fechada não deixa ver dente nem interior em nenhuma forma, também de lado.
- Longe da boca nada pode mudar: compare a malha e as outras formas com as de antes.

## Entregar para o esqueleto

Grave o `.blend` com o atributo inteiro `peca` por ponto e a lista `ob['pecas']`, como no fim de `preparar.py`. É por ele que os ossos sabem o que é luva e o que é rosto.

## Mãos

Palma para a frente: `preparar.py` solta a luva por dentro do cano e gira a peça inteira em volta do punho.
