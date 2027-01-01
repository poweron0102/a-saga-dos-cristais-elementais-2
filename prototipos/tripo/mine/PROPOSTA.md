# Mine em 3D: acessórios, movimentos e rosto

Protótipo dentro da engine. O jogo normal não muda: tudo fica atrás de `--features lab`.

```
CRISTAIS_MINE=1 cargo run --features lab
```

| Tecla | O que faz |
|---|---|
| WASD, Espaço | Anda, esquiva |
| 1 a 7 | As sete formas de magia (dardo, sopro, onda, muro, selo, órbita, elo) |
| H, E, K | Cura, usa, leva dano |
| T | Próxima fala, com balão e boca sincronizada (12 falas do prólogo) |
| C | Câmera de conversa ou de jogo |
| ← → | Passa pelos 42 movimentos |
| ↑ ↓ | Passa pelas 18 expressões |

Vídeos: [ação](telas/acao.mp4), [conversa](telas/conversa.mp4), [outros movimentos](telas/outros.mp4). Correção de saia, capa, livro e mãos, antes e depois: [os 42](telas/correcoes.mp4) e [de lado](telas/correcoes-lado.mp4).

## O que existe

- **UV e pintura novas**, aprovadas em 24/12/2026: de 1.276 pedaços para 97, textura refeita na Tripo e cores acertadas aqui. Veja [retextura](retextura/LEIA.md).
- **Boca nova**, com lábios, dentes e língua. Refeita em 28/12/2026: fio fino, língua em degradê, corado e brilho no lábio ([vídeo](../../bocas/antes_depois.mp4)).
- **Acessórios**: cajado, Grimório fechado, preso à cintura por duas tiras de couro com fivela, e Grimório aberto na mão.
- **Esqueleto**: 132 ossos. A capa e a saia são pano simulado, que bate no corpo e não o atravessa. O cabelo balança e se mexe com o vento.
- **42 movimentos**: andar e correr em todas as direções, as sete magias, esquiva, dano, vento, queda, gelo, flutuar no Vapor, abatida e reviver, carona, livro e gestos de conversa. Correndo, a magia usa só a parte de cima do corpo.
- **Rosto**: 28 formas que se misturam em 18 expressões, mais piscar, olhar e fala.
- **Fala**: a boca segue o texto do balão, letra por letra. Não precisa de áudio.

## O que mudou na aparência

- A sobrancelha ganhou um rosa mais firme. Na pintura original ela sumia, e sem ela a expressão não se lê.
- Borrões em volta dos olhos, dos dentes e dentro da boca foram limpos.
- Duas tiras soltas ao lado da gola, sobra da geração, saíram.

## Limites

- Na câmera de jogo o rosto fica pequeno demais para ler a expressão. Ela rende na câmera de conversa.
- O contorno do corpo que o pano usa foi medido nesta malha. Malha nova pede medir de novo (`ferramentas/tecido.py`).
- As magias têm só o gesto. Os efeitos continuam os do redesenho em `prototipos/magia`.
- Medido no computador do Nathan com outra tarefa rodando, o custo ficou perto de 1 ms a mais por quadro. Vale repetir com a máquina livre.

## Para decidir

O visual foi aprovado em 24/12/2026. Falta:

1. Os movimentos estão aprovados?
2. Nas conversas, a câmera chega perto ou um retrato 3D dela aparece no balão?

## Refazer o modelo

`./gerar.sh` refaz tudo a partir de `original.glb` (malha) e `texturizada.glb` (UV e pintura). `./gerar.sh 4` refaz só os movimentos. `ferramentas/conferir_roupa.py etapas/mine.blend` lista o que atravessa o quê em cada movimento. Os scripts estão em `ferramentas/`, e os arquivos do Blender de cada etapa saem em `etapas/`, fora do git.
