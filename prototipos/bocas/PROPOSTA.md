# Rosto e pipeline: o que aproveitar do Charakuru

Estudo de 28/12/2026. O item 1, a boca, foi aprovado e está no jogo. Os outros são propostas.

**Licença:** o [Charakuru](https://github.com/nanocle/Charakuru) proíbe redistribuir ou incorporar partes dele, e este repositório é público. Nenhum código, texto ou dado do kit pode entrar aqui. A boca nova parte só do nosso `boca.py`.

A boca bonita que motivou o estudo não faz parte do kit 2.0.0, que proíbe criar dentes e língua. Tudo indica que veio de um conserto à parte, mostrado pelo autor [no X](https://x.com/Dstudio_ai/status/2132516993626743005) em 28/12/2026, sem a técnica publicada.

## 1. Boca nova (no jogo desde 28/12/2026, na Mine e no Rudeus, 0 crédito)

![Riso e fala no jogo, hoje e com a boca nova](no_jogo.png)
![Sorrisão, riso, grito, espanto e fala, de perto](de_perto.png)

[Vídeo no jogo](antes_depois.mp4): hoje à esquerda, boca nova à direita.

| Antes | Agora |
|---|---|
| Parede do lábio fechava para dentro: anel marrom grosso | Um fio fino e depois a parede abre para trás da pele |
| Troca de cor desenhada na textura (a boca tem uns 75 px): serrilhado | Troca de cor na aresta da malha |
| Língua chapada, rosa claro | Língua arredondada, em degradê de carmim para coral |
| Fundo com mancha bege: o `skin.wesl` soma brilho de sol até em superfície fosca | Fundo marcado como metal, em que o brilho segue a cor escura |
| Dentes recuados: a câmera do jogo, de cima, não os via | Dentes logo atrás do lábio, acabando na linha dos cantos, também a 50% de força |
| Dentes de baixo sobrando no riso e no grito | Escondidos, menos nas formas que mostram os dentes |
| Lábio de cima e de baixo com a mesma curva | Curvas separadas (`redonda` e `cheia`) |
| Remendo de pele visível em volta da boca | Cor, relevo e aspereza vêm da pele vizinha |
| Dentes e língua podiam furar a pele | `_recolher` mede cada ponto e recua quem passaria à frente |

Decidido em 28/12/2026: o corado e o brilho no lábio ficam só na Mine. O Rudeus recebe o interior novo e o contorno fino.

Conferido contra os modelos do jogo: ossos e movimentos iguais nos dois (42 e 46, diferença 0,0). No Rudeus, malha, pesos e luz dos olhos também iguais fora da boca, e a textura só muda num retângulo de 155 x 73 px. O GLB dele passa a abrir com todas as formas em 0; antes abria com `boca_sorrisao` em 1.

O método está na skill `animar-personagem`, em `referencias/1-rosto.md` e `scripts/boca.py`. Refazer:

- Mine: `prototipos/tripo/mine/gerar.sh 2`.
- Rudeus: passos 3 a 5 de "Refazer" em `prototipos/tripo/rudeus/ficha.md`.

Voltar à boca anterior: `git checkout 398188a -- assets/modelos/mine.glb assets/modelos/rudeus.glb`.

## 2. Conferir o rosto como já se confere o corpo (0 crédito)

Folha automática com cada forma a 50% e a 100%, de frente, a 45° e da altura da câmera do jogo. Só isso já mostrou o remendo, os dentes que somem e o queixo. Os olhos dos dois passaram: não precisam mudar.

## 3. Tirar o mapa de relevo do GLB final (0 crédito)

`skin.wesl` não lê esse mapa. São 2,4 MB dos 16,0 da Mine e 2,7 dos 17,1 do Rudeus, baixados à toa na versão web.

## 4. Tripo Studio pelo MCP oficial

O [MCP](https://github.com/Tripo-Developer/Tripo-Studio-MCP) entra na conta pessoal do site, e não na carteira vazia da linha de comando. O agente envia, gera, baixa e confere, pedindo ok antes de cada passo pago. Lá não há "tentar novamente grátis": a primeira forma de um personagem continua melhor no site.

## 5. Referência de textura desenhada sobre a nossa malha

Antes de texturizar, fotografar a malha de frente e de costas e pintar por cima, usando as vistas aprovadas como guia de cor. A imagem passa a bater com a forma, e a tinta deve vazar menos para a peça vizinha (no Rudeus, 25% do lenço veio com cor errada). Gasta cota de imagem, não crédito. Ainda não testado aqui.

## 6. Cabeça gerada separada do corpo

Só para quem fala de perto e tem cabelo comprido. Resolve o cabelo grudado no corpo e dá mais malha e textura ao rosto. Pela tabela oficial, soma 15 créditos na versão HD 3.1 ou 100 na Smart Mesh P2.

## 7. Animação

- **Cabelo e lenço com mola ao vivo.** Hoje o balanço está gravado em cada movimento e não reage a parar, virar ou misturar dois movimentos. Saia e capa continuam no pano simulado, que é melhor que o do kit.
- **Sorriso de um olho só:** separar `olhos_riso` em E e D.
- **Movimento por texto da Tripo** (uns 20 créditos cada): vale um teste como rascunho para gestos de conversa.

## O que não compensa

- O caminho inteiro do kit: perto de 500 créditos por personagem pela tabela oficial, contra uns 125 do nosso, e modelos de 100 mil polígonos contra 18 mil triângulos.
- A deformação de boca dele: só estica a boca que veio da Tripo, sem dentes nem língua.
- Pesos copiados de um corpo pronto: as nossas regras por peça já funcionam em corpo chibi.
