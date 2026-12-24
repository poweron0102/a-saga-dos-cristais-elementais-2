---
name: criar-tripo
description: Cria personagens, inimigos e objetos 3D com a Tripo, do desenho ao GLB pronto - imagem de referência, geração na Tripo gastando pouco crédito, separação de UV aqui no Blender, volta à Tripo para texturizar e correção de defeitos de pintura e malha. Use quando pedirem modelo, asset ou personagem 3D novo, prompt de imagem para a Tripo, ajuda com créditos ou opções da Tripo, trocar a textura de um personagem já animado, ou só uma das etapas, como separar, abrir ou refazer a UV (unwrap), marcar costuras, conferir ou corrigir um GLB que voltou texturizado.
---

# Criar com a Tripo

Você cuida dos prompts, da UV, das conferências e dos consertos. O usuário clica na Tripo, porque lá cada botão gasta crédito dele. Dá para entrar em qualquer etapa: veja o que já existe na pasta do modelo e siga dali.

## Etapas

| # | O quê | Quem | Créditos | Leia |
|---|---|---|---|---|
| 1 | Imagem de referência e as 4 vistas | **pergunte: você ou ele**; ele aprova | 0 | [1-imagens](referencias/1-imagens.md) |
| 2 | Forma sem textura, com a malha final | ele, na Tripo | 20 a 130 | [2-forma](referencias/2-forma.md) |
| 3 | Exame da forma: boca, mãos, sobras | você; **ele aprova** | 0 | [2-forma](referencias/2-forma.md) |
| 4 | Separar a UV e exportar FBX | você | 0 | [3-uv](referencias/3-uv.md) |
| 5 | Textura e PBR sobre a nossa UV | ele, na Tripo | 25 | [4-textura](referencias/4-textura.md) |
| 6 | Conferir o que voltou e corrigir | você | 0 | [5-corrigir](referencias/5-corrigir.md) |
| 7 | Rosto, esqueleto e movimentos | você; **ele aprova por vídeo** | 0 | skill `animar-personagem` |

**Personagem que já anda no jogo e só precisa de pintura nova:** siga [6-retexturizar](referencias/6-retexturizar.md). O esqueleto e os movimentos não se perdem.

**A ordem importa.** Malha final antes da UV, UV antes da textura. Na Mine a textura veio primeiro: o rosto foi pintado com metade da resolução do Rudeus, picado em 89 retalhos em vez de 15. Refazer a UV depois não devolve esse detalhe.

## Regras

- **Pergunte quem gera cada imagem, antes de gerar.** Você, com o script daqui, gasta a cota do projeto dele. Ele, no Nano Banana do navegador, não gasta. Sem resposta, não gere: entregue o prompt.
- **Crédito é escasso.** Antes de cada clique pago, diga o que clicar, as opções e o preço esperado, e espere o ok. Se o botão mostrar outro preço, ele para e avisa. Preço muda: confie no botão, não nesta skill.
- **Não mude o visual do personagem para facilitar o 3D.** Cabelo, roupa e silhueta são decisão dele. Pose, mão e expressão da referência podem mudar, porque a animação cuida disso depois. Avise antes.
- **O que ele aprovou na imagem vale mais que a ficha 2D antiga.** Diferença entre as duas se pergunta, não se corrige sozinho. No Rudeus, ele preferiu o lenço vermelho e a jaqueta sem bolsos: pouco detalhe e bom contraste combinam com este estilo.
- **Problema de imagem se resolve na imagem.** É de graça ou quase. Na Tripo o mesmo erro custa de 15 a 130.
- **Cor se julga no jogo**, filmando ao lado da versão anterior, e não na Tripo nem no Blender.
- **Nunca sobrescreva** o que veio da Tripo. Cada etapa gera arquivo novo.
- O programa `tripo` da linha de comando usa outra carteira, com saldo 0 em 24/12/2026. Os créditos dele estão no site (Studio). Não use o CLI sem pedir.

## Pasta e ficha

Tudo em `prototipos/tripo/<nome>/`. Crie `ficha.md` a partir de [modelo-ficha](referencias/modelo-ficha.md) na etapa 1 e atualize a cada etapa. Anote **modo, versão, opções ligadas e saldo antes e depois**: sem isso não dá para saber o que causou um defeito. Guarde também `pecas.json` e `correcoes.json`, que permitem refazer tudo.

## Ferramenta

`.claude/skills/criar-tripo/scripts/rodar.sh <passo> <modelo.glb> <pasta de trabalho>`

| Passo | Etapa | Faz |
|---|---|---|
| `olhar` | 3, 4 | Fotos com grade, corte do rosto, lista de sobras |
| `pecas` | 4 | Pinta cada peça de uma cor, a partir do `pecas.json` |
| `cortar` | 4 | Corta, encaixa e exporta GLB, FBX, OBJ e .blend |
| `conferir` | 4 | Reprova se a malha, a UV ou o FBX saírem errados |
| `voltou` | 6 | Reprova se a Tripo mexeu na malha ou na UV; mede a luz pintada |
| `corrigir` | 6 | Aplica o `correcoes.json` e gera antes e depois |

Cada passo leva menos de 1 minuto com 18 mil triângulos. Trabalhe numa pasta temporária e copie só o resultado para a pasta do modelo. **Sempre abra as imagens geradas**: os números não acusam corte feio nem pintura feia.
