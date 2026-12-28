# Rudeus

## Decisões do Nathan
- **Lenço vermelho e jaqueta sem bolsos nem botões** (24/12/2026). Muito detalhe não combina com este tipo de personagem, e o vermelho ajuda no contraste. Isto vale mais que a ficha 2D original.

## Arquivos
| Arquivo | O que é |
|---|---|
| `rudeus_uv.fbx` | O que foi para a Tripo |
| `rudeus_texturizado.glb` | O que voltou, intocado |
| `rudeus_corrigido.glb` | Manchas, tinta vazada e sobras corrigidas (`pecas.json` + `correcoes.json`) |
| `rudeus_pronto.glb` / `.blend` | Com olhos, sobrancelhas, mãos e a **primeira** boca. A atual entra depois, com `ferramentas/boca_nova.py` |
| `rudeus_animado.glb` | Com 34 ossos e 46 movimentos: a esquiva, os três golpes do martelo e o contra-ataque são próprios, os outros vieram da Mine. **Use este**, igual ao de `assets/modelos/` |
| `corpo.json`, `clipes.json` | Esqueleto e pesos; lista dos movimentos |
| `clipes_extra.py` | Movimentos próprios dele: esquiva, `golpe_1`, `golpe_2`, `golpe_3` e `contra` |
| `golpes.mp4` | O combo e o contra-ataque no jogo, em velocidade normal e na metade |
| `movimentos_rudeus_mine.mp4` | Os movimentos no jogo, ao lado da Mine (com a esquiva antiga) |
| `esquiva_antes_depois.mp4` | A esquiva nova ao lado da antiga |
| `cores/` | **Proposta de 24/12/2026, esperando o Nathan:** cores acertadas no jogo. `rudeus_cores.glb` é o `rudeus_animado.glb` só com a pintura trocada |

## Para quem for fazer o esqueleto
- A malha parada é a boca fechada. O sorriso aprovado é a forma `boca_sorrisao`. O GLB abre com todas em 0; até 27/12/2026 abria com ela em 1.
- São 29 formas, com os mesmos nomes da Mine, mais `boca_sorrisao`: `src/game/visuals/mine/face.rs` comanda este rosto sem mudança. Testado no jogo; vídeo em `expressoes_rudeus_mine.mp4`.
- Dentes, língua, íris e sobrancelhas se mexem pelas formas. Prenda tudo ao osso da cabeça.
- A luva era soldada ao braço e foi solta por dentro do cano. A ponta do braço vai no osso do antebraço; a luva, na mão, com o cano no antebraço.
- A mão girou 73° em volta do punho. O atributo `parte` no .blend marca cavidade (1), dentes de cima (2), de baixo (3) e língua (4).
- O GLB leva PNG de 2048, porque o jogo não lê JPEG. Os 4K estão no `.blend`.

## Esqueleto e movimentos
- Proposta de 24/12/2026, esperando o Nathan avaliar. Não está ligado no jogo.
- Os movimentos são os da Mine nas proporções dele, menos a esquiva. Faltam outros próprios: ferramentas, montar, jeito de parar e de correr.
- Sem ferramenta na mão, a direita espelha a esquerda ou descansa. Com ferramenta, use `mao_direita` no `corpo.json`.
- **Esquiva própria (24/12/2026):** o Nathan apontou os braços esticados para trás. Agora é corrida: direito à frente, esquerdo dobrado junto ao quadril.
- Só a esquiva foi refeita no GLB. Os outros 41 são de antes das correções da Mine no mesmo dia. Refazer tudo traz também as poses novas dela: confira antes de trocar.
- **Golpes e contra-ataque (27/12/2026):** só esses quatro foram gravados e enxertados no GLB, sem refazer os outros: `rodar.sh animar <pasta> novo.glb golpe_1 golpe_2 golpe_3 contra` e `python3 ferramentas/enxerta.py novo.glb rudeus_animado.glb saida.glb`. A mão direita usa o modo `ferramenta`. Os quatro ficam no fim de `mine/clips.rs`, porque a Mine não os tem.
- Ajoelhado, as mãos ficam um pouco acima do chão, como as da Mine.

## Boca nova (28/12/2026, aprovada)
- Interior e contorno finos do método novo, sem corado nem brilho no lábio, por decisão do Nathan. O sorrisão continua com as duas fileiras de dentes. Vídeo: `../../bocas/antes_depois.mp4`.
- Os 46 movimentos vieram do GLB anterior por `enxerta.py`, sem regravar. Fora da boca, malha, pesos e formas dos olhos são os mesmos.
- `movimentos_rudeus_mine.mp4`, `expressoes_rudeus_mine.mp4` e as outras imagens desta pasta ainda mostram a boca antiga.

## Cores (proposta)
- Couro menos laranja, cabelo mais dourado, lenço mais carmim, camisa mais creme, lentes mais vivas; jaqueta e calça um pouco mais escuras. Alvo: a imagem aprovada, julgada no jogo.
- Rosto e olhos ficaram de fora: `preparar.py` tem cores fixas de pele.
- Sem fios de cabelo pintados: `traco` precisa de uma pintura antiga da mesma malha, e ele não tem.
- **Se aprovado:** `cores/correcoes.json` substitui `correcoes.json`, e os cinco passos abaixo refazem o resto. Não copie o `cores/rudeus_cores.glb`: ele ainda tem a boca antiga.
- Trocar só a pintura, sem refazer movimentos: `python3 cores/trocar_pintura.py animado.glb cor.png saida.glb`. O `cor.png` é a imagem de cor de dentro do `modelo_pronto.glb`.

## Refazer
1. `.claude/skills/criar-tripo/scripts/rodar.sh corrigir rudeus_texturizado.glb <pasta com pecas.json e correcoes.json>`
2. `ferramentas/preparar.py`, no Blender: `-- rudeus_corrigido.glb <pasta com pecas.json>`
3. `ferramentas/boca_nova.py`, no Blender: `-- rudeus_pronto.blend rudeus_boca.blend`
4. `.claude/skills/animar-personagem/scripts/rodar.sh ossos rudeus_boca.blend <pasta com corpo.json e clipes_extra.py>` e `rodar.sh animar <pasta> novo.glb parada`
5. `python3 ferramentas/enxerta.py rudeus_animado.glb novo.glb saida.glb` traz os movimentos atuais. Copie a saída para `rudeus_animado.glb` e `assets/modelos/rudeus.glb`

## Registro
| Data | Etapa | Opções | Observação |
|---|---|---|---|
| 24/12/2026 | Forma | versão não anotada | Boca em bandeja rasa, palma para a frente |
| 24/12/2026 | Textura e PBR | nossa UV por FBX, Remover iluminação ligado, 4K | Manchas pequenas |
| 24/12/2026 | Esqueleto e movimentos | skill animar-personagem | Aprovado nos números; falta o Nathan ver |
| 24/12/2026 | Correção de cor | 11 ações `tom`, 0 crédito | Proposta em `cores/`; falta o Nathan aprovar |
| 28/12/2026 | Boca nova | `boca_nova.py`, 0 crédito | Aprovada por vídeo e no jogo |
