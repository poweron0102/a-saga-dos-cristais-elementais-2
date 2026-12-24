# Pintura nova num personagem já animado

Feito com a Mine em 24/12/2026 e aprovado. Custou 15 créditos ("Sem costura" 10, PBR 5). Esqueleto, movimentos e expressões continuam valendo, porque **a malha não muda**, só a UV e a pintura.

Vale quando o rosto tem resolução baixa, a UV está picada ou há sombra pintada. Cor errada ou mancha se resolvem de graça com `corrigir`.

## Passos

1. **Malha de partida:** a mesma que entra no esqueleto, sem ossos, sem formas de rosto e sem acessórios. Na Mine não serviu o `original.glb` (18.062 triângulos), porque a etapa 1 dela tira sobras: foi o resultado dessa etapa (17.804).
2. **UV:** `pecas`, `cortar`, `conferir` ([3-uv](3-uv.md)). **Olhe a folha antes de entregar o FBX.** A primeira da Mine passou nos números com 260 retalhos e o Nathan recusou. A segunda ficou com 97.
3. **Tripo:** ele importa o FBX, texturiza e gera o PBR ([4-textura](4-textura.md)). Diga o preço antes.
4. **`voltou`:** se a malha ou a UV mudou, pare.
5. **`corrigir`:** acerte cores e traços ([5-corrigir](5-corrigir.md)). A pintura antiga fica na pasta como `velha.glb`, para o `traco` buscar os fios do cabelo. Antiga e nova precisam ter a mesma forma, não a mesma UV.
6. **Pôr no personagem:** `prototipos/tripo/mine/ferramentas/etapa1b_textura.py` casa os triângulos pela posição, troca UV e imagens e para se algum ficar sem par.

   `-- entrada.blend corrigida.glb saida.blend [objeto ...]`

   Os objetos são as partes do personagem no `.blend`; sem eles, usa os da Mine. Entra **antes** de rosto, ossos e movimentos.
7. **Rosto, ossos e movimentos:** rode de novo as etapas seguintes. A boca é repintada sobre a pele nova, por isso vem depois. Retoques de pintura feitos para a textura antiga precisam ser revistos: na Mine, os cílios e a sobrancelha.
8. **Comparar no jogo:** `filmar.sh` da skill animar-personagem com duas versões lado a lado: antiga e nova crua, depois nova crua e corrigida. Mostre o vídeo.
9. **Trocar no projeto só depois do "sim".** Guarde cópia do que sai. Rode `conferir` da animar-personagem, os testes e o clippy, e filme de novo com os arquivos já no lugar.

O exemplo que roda do começo ao fim é `prototipos/tripo/mine/gerar.sh`.

## Cores: acerte no jogo

A Tripo mostra o modelo num ambiente que reflete, então um bege com metal parece ouro. No jogo a tinta manda mais. O que funcionou:

- `skin.wesl` já espelha céu claro e chão escuro onde o mapa de metal é alto. Vale para todos os personagens, então não precisa mexer nele de novo.
- Mesmo assim o dourado precisa ser dourado na tinta. Na Mine: `[208, 154, 84]`. A primeira tentativa, mais saturada, virou amarelo de brinquedo.
- Mude pouco e compare com a imagem aprovada, uma peça por vez.
- "Remover iluminação" tira também o desenho dos fios do cabelo. `traco` com `forca` 0,6 traz de volta sem trazer a sombra.
- Se o Nathan disser que ficou melhor na Tripo, peça a imagem dela e use como alvo.
