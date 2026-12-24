---
name: animar-personagem
description: Dá vida a um personagem ou inimigo 3D já texturizado - expressões do rosto e boca que fala, esqueleto, pesos, movimentos (andar, correr, atacar, cair, conversar), cabelo e roupa que balançam, acessórios na mão, teste dentro do jogo e vídeo. Use quando pedirem para animar, riggar, pôr ossos, esqueleto, expressão, boca ou fala num modelo, criar ou mudar um movimento da Mine, do Rudeus ou de outro personagem, prender arma ou objeto num osso, consertar malha que estica ou pé que afunda, ou filmar um personagem no jogo.
---

# Animar personagem

Tudo é feito aqui, no Blender e no jogo. Não gasta crédito da Tripo. O modelo chega da skill `criar-tripo`, com textura e `pecas.json`. Dá para entrar em qualquer etapa: veja o que já existe na pasta do modelo e siga dali.

## Etapas

| # | O quê | Resultado | Leia |
|---|---|---|---|
| 1 | Rosto: boca, olhos, sobrancelhas, mãos | `.blend` com formas de rosto | [1-rosto](referencias/1-rosto.md) |
| 2 | Esqueleto e pesos | `corpo.json`, `ossos.blend` | [2-esqueleto](referencias/2-esqueleto.md) |
| 3 | Movimentos: aproveitar os da Mine e criar próprios | `animado.blend`, GLB | [3-movimentos](referencias/3-movimentos.md) |
| 4 | Acessórios | `acessorios_extra.py` | [2-esqueleto](referencias/2-esqueleto.md#acessórios) |
| 5 | Conferir: números e folhas de quadros | aprovado ou lista do que está ruim | abaixo |
| 6 | Pôr no jogo e filmar | vídeo para o Nathan aprovar | [4-jogo](referencias/4-jogo.md) |

Personagem sem fala nem close pula a etapa 1: use `rodar.sh separar`. Inimigo que não é bípede precisa de esqueleto próprio, porque estes scripts só fazem duas pernas e dois braços.

**A ordem importa.** O rosto mexe na malha e na pintura, então vem antes dos pesos. Textura nova da Tripo refaz tudo da etapa 1 em diante (veja `6-retexturizar` da skill criar-tripo), e por isso cada etapa é um script, nunca ajuste à mão no Blender.

## Ferramenta

Em `.claude/skills/animar-personagem/scripts/`:

```
rodar.sh separar  <modelo.glb> <pasta>             # só sem etapa de rosto; pasta com o pecas.json
rodar.sh ossos    <modelo.blend> <pasta>           # pasta com o corpo.json
rodar.sh animar   <pasta> <saida.glb|-> [mov ...]  # "-" não exporta; com nomes, faz só esses
rodar.sh conferir <pasta> [mov ...]
rodar.sh pano     <animado.blend> <peça> <ossos de dentro> <ossos do pano> [mov ...]
rodar.sh tudo     <modelo.blend> <pasta> <saida.glb>
filmar.sh corpo|rosto <pasta> <saida.mp4> <a.glb> [b.glb]
```

Comece copiando [exemplos/rudeus-corpo.json](exemplos/rudeus-corpo.json) e troque os números. O ciclo de ossos, animar e conferir leva uns 30 segundos com 42 movimentos. Trabalhe numa pasta temporária e copie só o resultado para `prototipos/tripo/<nome>/`.

## Conferir

`rodar.sh conferir` reprova peso errado, malha esticada, pé dentro do chão e laço que não fecha. Os limites vêm da Mine, que foi aprovada: ela estica no máximo 2,41, o Rudeus 2,57, e o limite é 2,6.

**Depois abra todas as folhas `movimentos_N.png`.** São oito quadros por movimento, de frente e de lado. Os números não veem mão atravessando o corpo, joelho para o lado errado nem pose sem graça.

| O que apareceu | Onde mexer |
|---|---|
| Estica na axila ou na virilha | `alisar_mais`, e as medidas `topo`, `virilha`, `fundo` da calça |
| Estica onde uma peça dura toca uma mole | A dura vira `braco`, `perna` ou `tronco`, para dobrar junto |
| Pé no chão errado | `sola`: os pontos de baixo da bota |
| Mão dentro da barriga | `tronco`: a cápsula que empurra a mão para fora |
| Cabelo ou lenço atravessa | `bate_em`, `limite` e `mola` da corrente |
| Braço fura a capa, ou perna fura a saia | O pano segue o osso de baixo: [2-esqueleto](referencias/2-esqueleto.md#roupa-larga-sobre-braço-e-perna) |

## Regras

- **Rosto e movimento se aprovam por vídeo**, nunca por foto. Se houver outro personagem pronto, os dois saem lado a lado fazendo a mesma coisa.
- **Use os mesmos nomes** de ossos, movimentos e formas de rosto da Mine. É isso que deixa o código do jogo servir para todos.
- **O jogo só abre PNG.** `animar` converte e trava se sobrar JPEG. O Blender abre os dois, então só o jogo mostra esse defeito.
- **Não mexa no modelo de outra conversa.** Os arquivos da Mine em `prototipos/tripo/mine/ferramentas/` são lidos por estes scripts. Mudar um movimento lá muda todos os personagens: para um só, use `clipes_extra.py`.
- Não mude o visual para facilitar a animação. Avise antes.
- Anote na `ficha.md` do modelo o que foi feito e o que falta.
