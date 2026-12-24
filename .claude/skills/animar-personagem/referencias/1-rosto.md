# Etapa 1: rosto que se mexe

Só para personagem que fala ou tem close. Depois da textura, porque a pintura é retocada junto.

**A imagem da Tripo não precisa sorrir.** A boca é refeita aqui, sem crédito, e ficou melhor que a que veio nos dois personagens. O Nathan aprovou assim a da Mine.

## Boca

`scripts/boca.py` serve para qualquer rosto. Recorta uma elipse na pele, faz dois lábios em anéis regulares, põe cavidade, dentes e língua, e repinta usando a pele em volta. A malha parada é a boca fechada.

```python
b = Boca(ob, pele, apagar, z0, larg, sobe, desce, nariz_z)  # ob sem shape keys, altura 1, frente em -Y
de = b.gravar()                                             # índice antigo de cada ponto; -1 é novo
b.preparar(mexe, queixo=...)                                # pele que acompanha, e quanto desce com o queixo
p = b.forma(larg, canto, cima, baixo, queda, bico, ...)     # posições de uma forma, alturas a partir de z0
b.pintar({'basecolor': ..., 'normal': ..., 'rm': ...})
```

- `pele` e `apagar` são máscaras por ponto. Em `apagar` entram os dentes, a língua e o interior velhos.
- Meça antes: `larg` ficou em 0,039 no Rudeus e 0,032 na Mine; o topo da boca aberta precisa de uns 0,010 livres até o nariz.
- A boca do Rudeus é a referência de qualidade aprovada. Exemplo completo, com as formas e os números: `prototipos/tripo/mine/ferramentas/etapa2b_boca.py`. No Rudeus, `prototipos/tripo/rudeus/ferramentas/preparar.py` aproveita os lábios que já existiam.

## Olhos e sobrancelhas

Também em `preparar.py`. As curvas `CIL` e `PAL` são lidas da malha do Rudeus: em outro personagem, meça de novo. O que deu problema e já está resolvido lá:

- **Pálpebra escura ao fechar:** a pele esticada fica plana. `acertar_luz` aponta a normal para fora no GLB.
- **Frestas brancas:** o branco do olho vaza na pele em volta. `sem_branco` limpa.
- **Pelos no cílio:** a tinta borrada estica junto. `tinta_cilio` refaz a borda.
- **Íris fantasma:** há uma cópia pintada atrás da íris. `branco` cobre.

## Nomes das formas

Use os mesmos em todos, e `src/game/visuals/mine/face.rs` funciona sem mudança: `piscar_E/D`, `olhos_riso/susto/tedio/brava/triste`, `olhar_E/D/cima/baixo`, `iris_pequena`, `sobr_brava/triste/alta/torta`, `fala_A/E/I/O/U`, `boca_sorriso/sorrisao/riso/triste/grito/dentes/bico/torta`.

## Conferir

- **O jogo não lê JPEG:** exporte as texturas em PNG, 2048 para cor e relevo, 1024 para metal.
- Abra no jogo antes de dizer que está pronto. A luz de lá mostra defeito que o Blender não mostra.
- Mostre **vídeo**, não foto: `scripts/filmar.sh rosto` passa por todas as expressões, 1,5 s cada.
- Confira se a boca fechada não deixa ver dente nem interior em nenhuma forma, também de lado.

## Entregar para o esqueleto

Grave o `.blend` com o atributo inteiro `peca` por ponto e a lista `ob['pecas']`, como no fim de `preparar.py`. É por ele que os ossos sabem o que é luva e o que é rosto.

## Mãos

Palma para a frente: `preparar.py` solta a luva por dentro do cano e gira a peça inteira em volta do punho.
