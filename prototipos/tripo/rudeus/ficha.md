# Rudeus

## Decisões do Nathan
- **Lenço vermelho e jaqueta sem bolsos nem botões** (24/12/2026). Muito detalhe não combina com este tipo de personagem, e o vermelho ajuda no contraste. Isto vale mais que a ficha 2D original.

## Arquivos
| Arquivo | O que é |
|---|---|
| `rudeus_uv.fbx` | O que foi para a Tripo |
| `rudeus_texturizado.glb` | O que voltou, intocado |
| `rudeus_corrigido.glb` | Manchas, tinta vazada e sobras corrigidas (`pecas.json` + `correcoes.json`) |
| `rudeus_pronto.glb` / `.blend` | Com boca, olhos, sobrancelhas e mãos prontos para o esqueleto |
| `rudeus_animado.glb` | Com 34 ossos e os 42 movimentos trazidos da Mine. **Use este** |
| `corpo.json`, `clipes.json` | Esqueleto e pesos; lista dos movimentos |
| `movimentos_rudeus_mine.mp4` | Os movimentos no jogo, ao lado da Mine |

## Para quem for fazer o esqueleto
- A malha parada é a boca fechada. O sorriso aprovado é a forma `boca_sorrisao`, e o GLB já abre com ela em 1. Zere antes de usar outra.
- São 29 formas, com os mesmos nomes da Mine, mais `boca_sorrisao`: `src/game/visuals/mine/face.rs` comanda este rosto sem mudança. Testado no jogo; vídeo em `expressoes_rudeus_mine.mp4`.
- Dentes, língua, íris e sobrancelhas se mexem pelas formas. Prenda tudo ao osso da cabeça.
- A luva era soldada ao braço e foi solta por dentro do cano. A ponta do braço vai no osso do antebraço; a luva, na mão, com o cano no antebraço.
- A mão girou 73° em volta do punho. O atributo `parte` no .blend marca cavidade (1), dentes de cima (2), de baixo (3) e língua (4).
- O GLB leva PNG de 2048, porque o jogo não lê JPEG. Os 4K estão no `.blend`.

## Esqueleto e movimentos
- Proposta de 24/12/2026, esperando o Nathan avaliar. Não está ligado no jogo.
- Os movimentos são os da Mine nas proporções dele. Faltam os próprios: ferramentas, montar, jeito de parar e de correr.
- Sem ferramenta na mão, a direita espelha a esquerda ou descansa. Com ferramenta, use `mao_direita` no `corpo.json`.
- Ajoelhado, as mãos ficam um pouco acima do chão, como as da Mine.

## Refazer
1. `.claude/skills/criar-tripo/scripts/rodar.sh corrigir rudeus_texturizado.glb <pasta com pecas.json e correcoes.json>`
2. `ferramentas/preparar.py`, no Blender: `-- rudeus_corrigido.glb <pasta com pecas.json>`
3. `.claude/skills/animar-personagem/scripts/rodar.sh tudo rudeus_pronto.blend <pasta com corpo.json> rudeus_animado.glb`

## Registro
| Data | Etapa | Opções | Observação |
|---|---|---|---|
| 24/12/2026 | Forma | versão não anotada | Boca em bandeja rasa, palma para a frente |
| 24/12/2026 | Textura e PBR | nossa UV por FBX, Remover iluminação ligado, 4K | Manchas pequenas |
| 24/12/2026 | Esqueleto e movimentos | skill animar-personagem | Aprovado nos números; falta o Nathan ver |
