# Texturizar a Mine de novo na Tripo

Use **`mine_uv2`**. A `mine_uv` é a primeira versão, que o Nathan recusou em 24/12/2026: 260 retalhos, com o cabelo picado. A nova tem 97, com o cabelo de fora quase inteiro, e saiu da skill criar-tripo com o `pecas.json` daqui. A malha é a mesma: 17.804 triângulos. O esqueleto, os movimentos e as expressões continuam valendo.

1. Importe **`mine_uv2.fbx`** (não o GLB). Gire até ela ficar de frente e deixe **Usar UV Original ligado**.
2. Em Smart UV, a ocupação deve dar perto de **68%**. Se der menos de 1%, pare: a UV se perdeu. Não clique em Desdobrar UV.
3. Textura: múltiplas vistas com as 4 imagens de `vistas/`, **Remover iluminação ligado**, 4K. Preço visto em 24/12/2026: 20.
4. PBR: 5. Exporte em GLB e salve aqui como `mine_texturizada.glb`.

Se o botão mostrar outro preço, pare e avise.

## Voltou da Tripo em 24/12/2026

Modo "Sem costura" (10) e PBR (5). **Aprovada pelo Nathan e já no projeto.**

- `mine_texturizada.glb`: como veio.
- `../texturizada.glb`: cores, mancha lilás, cílios e fios do cabelo acertados. É o que o `gerar.sh` usa. Refaz com `rodar.sh corrigir mine_texturizada.glb <pasta>`, da skill criar-tripo; a pasta precisa de `pecas.json`, `correcoes.json` e uma cópia de `../original.glb` com o nome `velha.glb`.
- `mine_final.mp4`: no jogo, ao lado do Rudeus, já com os arquivos do projeto.

O que mudou no projeto: `assets/modelos/mine.glb`; etapas 1b (textura) e 2b (boca) no `gerar.sh`; a capa acompanha o braço (`boneco.py`); expressão `sorrisao` (`face.rs`); reflexo de metal em `skin.wesl`, que vale para todos os personagens.

O passo a passo para outros personagens está em `6-retexturizar`, na skill criar-tripo.
