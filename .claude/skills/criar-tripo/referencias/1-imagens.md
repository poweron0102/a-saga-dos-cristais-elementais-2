# Etapa 1: imagem de referência

O que estiver nesta imagem aparece em todas as etapas seguintes: a Tripo copia.

## Fazer

1. Leia a ficha original do personagem e separe em duas listas: o que identifica o personagem (cabelo, cores principais, acessório marcante) e o detalhe miúdo (bolsos, botões, costuras). O miúdo pode sair: ele prefere poucos detalhes e cores que contrastem.
2. **Pergunte quem gera a frente**, toda vez que for gerar ou refazer uma imagem:
   - **Você, aqui:** script de imagens do usuário (instruções no CLAUDE.md dele), com `-r` para cada referência. Gasta a cota dele, então gere uma por vez.
   - **Ele, no Nano Banana do navegador:** economiza a cota. Entregue, prontos para copiar, o prompt inteiro, os caminhos das imagens a anexar **na ordem certa**, a proporção e a pasta onde salvar.

   Nos dois casos: ficha original primeiro, depois uma imagem já aprovada do jogo; 3:4 para personagem, 1:1 para objeto, 2K; salvar em `prototipos/tripo/<nome>/imagens`.
3. Compare com a ficha, lado a lado, e meça as cores principais. Mostre a ele a imagem **e o que mudou**, para ele escolher. Anote na ficha o que ele preferir.
4. **Com a frente aprovada, faça as 4 vistas.** A Tripo faz de graça a partir da frente (múltiplas vistas). Confira se elas concordam entre si: no Rudeus, a ponta do lenço aparece nas laterais e some nas costas.

## Personagem que vai ser animado

| Peça | Peça assim | Por quê |
|---|---|---|
| Pose | A-pose simétrica, braços retos a 45°, pernas afastadas | Vão livre evita que a Tripo grude braço e corpo |
| Mãos | **Palma para baixo, virada para a coxa**, dedos retos e um pouco separados, polegar solto | É a pose neutra do pulso. A Mine está assim. O Rudeus saiu com a palma para a frente, e a luva teve de ser girada 73° no Blender |
| Boca | A que combina com o personagem: sorriso ou fechada | **A boca é sempre refeita no Blender** (etapa 7), então ela não decide nada aqui. Testado: a Mine, de boca fechada, e o Rudeus, de sorriso, chegaram à mesma qualidade. Só deixe espaço: o nariz e a ponta do queixo longe da boca, sem barba, máscara ou gola por cima dela. Nunca gaste crédito refazendo um modelo por causa da boca |
| Olhos | Abertos, olhando para a frente | Piscar e olhar são feitos depois |
| Sobrancelhas | Visíveis e com cor que contraste, se o desenho permitir | A expressão depende delas. As da Mine sumiram na pintura |
| Acessórios | Mãos vazias. Cajado, livro e arma são modelos à parte | Senão grudam na mão |
| Luz | Uniforme, sem brilho nem sombra forte pintada, sem contorno preto | Tudo isso pode ir parar na textura |

Boca e mãos vêm de dois modelos só, e o modo de geração deles não foi anotado. Trate como ponto de partida e registre o resultado de cada novo personagem na ficha.

Cabelo comprido, saia e capa encostando no corpo **não** se corrigem no desenho. Isso se resolve no 3D.

## Prompt de personagem

Escreva em inglês, troque o que está entre `<>` e apague o que não servir.

```text
Redesign the character from the FIRST image as a chibi 3D game character. Use the SECOND image only as the reference for style, proportions and framing: they must look like they belong to the same game. Do not include the character from the second image.
KEEP EXACTLY FROM THE FIRST IMAGE: <cabelo, olhos, cada peça de roupa com cor em hex, só os detalhes que ele quiser manter>.
PROPORTIONS: total height exactly 2.5 heads. Very big round head, small compact body, short thick arms and legs, oversized hands with short thick fingers and a separate thumb, big chunky feet.
POSE: strict symmetrical A-pose, facing the camera. Arms straight, 45 degrees away from the body, clear empty gap between arms and torso. Relaxed neutral hands: palms facing down toward the thighs, fingers straight and slightly apart, thumb apart. Hands empty. Legs slightly apart, feet flat pointing forward.
FACE: <calm closed mouth as a simple line | confident smile>, eyes open looking forward, eyebrows clearly visible and not covered by hair.
STYLE: stylized low-poly fantasy action game asset, like a smooth hand-painted toy figure. Chunky volumes, strong simple silhouette readable from far away, few large details, flat saturated colors. No black outlines, no line art, no photorealism, no thin cables, no tiny details.
IMAGE: one single character, full body, centered, margin on all sides, straight-on view, no perspective distortion. Flat even lighting with no strong highlights and no painted shadows, no cast shadow. Plain solid light gray background. No text, labels, extra views, pedestal, weapons or effects.
```

## Objeto, inimigo ou chefe

- Mesmos blocos STYLE e IMAGE. Troque POSE e FACE por: `VIEW: slight three-quarter front view, every part clearly separated.`
- Inimigo que o jogo pinta por setor: peça as chapas em cinza-claro liso.
- **Chefe em partes:** aprove primeiro o chefe montado. Depois peça uma folha `exploded parts sheet`, 3:2 em 4K, com uma peça por célula, encaixes e bocas como buracos fundos, e recorte aqui. Gere só um lado do que é espelhado. Tubos, placas e parafusos saem melhor em código.

## Antes de seguir

Um objeto inteiro com margem; vãos entre braços, corpo e pernas; mãos vazias; sem texto, sombra ou contorno preto; tudo que identifica o personagem presente, na cor certa; legível reduzido a 150 pixels.
