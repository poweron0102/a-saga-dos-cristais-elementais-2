# Etapa 6: conferir e corrigir

1. `voltou <glb da Tripo> <pasta com o modelo_uv.glb enviado e o pecas.json>`. Reprovou: não use o arquivo. A folga na UV é de 0,0003, porque a Tripo arredonda em passos de 1/4096.
2. `olhar` no GLB texturizado, para as linhas `SOBRA`. Olhe a pintura no Blender ou com vistas aproximadas e compare com a **imagem aprovada**, peça por peça. O que difere só da ficha 2D antiga não é defeito. Olhe também **por dentro e por baixo**: a tinta de uma peça costuma vazar para a vizinha onde as duas se encostam (25% do lenço do Rudeus estava com cor de outra peça).
3. Mostre a lista de defeitos ao usuário. Mudança de visual (cor de uma peça, bolso, botão) só com o pedido dele.
4. Escreva o `correcoes.json`, rode `corrigir` e abra `antes_depois.png`.
5. Confira se nada ao redor piorou, principalmente olhos e boca.

A saída é `modelo_corrigido.glb`. UV, normais, relevo e metal ficam idênticos; só mudam a cor das peças citadas e os vértices das sobras.

## correcoes.json

Lista de ações, aplicadas em ordem. Exemplo completo em `exemplos/rudeus-correcoes.json`, para usar com `exemplos/rudeus-pecas.json`.

| Ação | Campos | Faz |
|---|---|---|
| `tirar_cor` | `peca`, `de` (peças cuja tinta vazou), `certa` (peça de onde copiar; padrão, ela mesma), limites `x_min` a `z_max` | Troca a tinta invasora pela cor boa mais próxima |
| `recolorir` | `peca`, `cor` [r, g, b], `de` | Muda a tinta da peça inteira e guarda o claro e escuro |
| `tom` | `peca`, `de` e `para` [r, g, b], `fora` (lista de tintas que ficam), limites `x_min` a `z_max` | Muda uma tinta só, como o dourado da barra, e guarda o desenho. Tintas parecidas demais para o `fora`, como camisa creme e pescoço, separe pelos limites |
| `igualar` | `peca`, `raio`, `forca`, `luz` | Tira mancha larga, como um lado do cabelo mais lilás |
| `traco` | `peca`, `glb` (pintura antiga da mesma malha, na pasta de trabalho), `forca`, `raio` | Traz só o risco fino da antiga, como os fios do cabelo |
| `mancha` | `peca`, `vista`, `px`, `raio` | Preenche um círculo pequeno com a cor em volta. Vários círculos pequenos são melhores que um grande |
| `desenho` | `peca`, `vista`, `espelhar`, `formas` | Projeta bolso, costura ou botão na peça |
| `apagar_solto` | `em` [x, y, z] | Apaga uma lasca listada como `SOBRA solto` |
| `recolher_bico` | `em` [x, y, z] | Encolhe um bico listado como `SOBRA bico`, sem abrir buraco |

Formas do `desenho`: `{"linha": [[x, y], ...], "grossura", "tom", "fechada"}`, `{"poligono": [...], "tom"}`, `{"botao": [x, y], "raio", "cor"}`. `tom` multiplica a cor da peça (0,5 escurece). Aceita `cor` no lugar do `tom`, e `"so": "direto"` ou `"espelho"` para desenhar de um lado só. O que vem depois cobre o que veio antes.

Pixels e medidas seguem o `pecas.json`: foto de 900×900 da vista, modelo com altura 1.

`peca` pode ser uma lista. Exemplo com `tom`, `igualar` e `traco`: `exemplos/mine-correcoes.json`.

**Escolha as cores olhando no jogo, não na Tripo.** Lá o metal reflete o ambiente e um bege parece dourado. No jogo a tinta manda mais, e o mesmo bege fica fosco.

## Limites

- Desenho é só cor, sem relevo.
- Serve para GLB com uma malha e uma textura quadrada.
- Rosto torto, peça derretida ou textura toda errada não se corrigem aqui: volte à etapa certa e explique o custo.
