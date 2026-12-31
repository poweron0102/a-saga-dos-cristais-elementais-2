# Dona Odete

Avó da taverna da vila, modelada em código no Blender. Nada da Tripo entrou nela. Situação em 31/12/2026: **forma, pintura, esqueleto, expressões e movimentos prontos**. Os movimentos esperam aprovação, e ela ainda não está ligada no jogo.

| Arquivo | O que é |
|---|---|
| `odete.glb` | Modelo final, 23.997 triângulos, textura de 2048. Dois objetos: `OdeteCorpo` e `OdeteRosto` |
| `odete.blend` | O mesmo, numa malha só, com o atributo `peca` por ponto e a lista `ob['pecas']` |
| `odete_caneca.glb`, `.blend` | Caneca de madeira com espuma, 2.964 triângulos, textura de 1024 |
| `fotos/contra_a_referencia.png` | Referência, modelo e silhuetas |
| `fotos/lado_a_lado.png` | Mine, Odete e Rudeus dentro do jogo |
| `fotos/jogo_*.png`, `fotos/caneca.png` | Dentro do jogo; a caneca inteira, no ateliê. Em `jogo_caneca.png` ela aparece meio enterrada, porque a origem é a asa |
| `../../tripo/odete/odete_animado.glb`, `clipes.json` | Modelo animado: 24.699 triângulos, 81 ossos, 29 formas de rosto, 32 movimentos |
| `vivo.py`, `vivo/` | Receita da animação |
| `fotos/movimentos.mp4`, `fotos/expressoes.mp4` | Tudo ao lado da Mine, dentro do jogo |

Silhuetas: 93,6% de frente, 93,5% de lado e 93,8% de costas. Na conta normal o `rodar.sh` mostra uns 89% de frente e de lado, porque o cabelo cinza se confunde com o fundo cinza da foto. Os números daqui foram medidos com o cabelo pintado de azul.

## Refazer

```
../comum/rodar.sh odete <pasta> --tam 2048 --final      # cerca de 1 minuto; copie odete.glb e odete.blend da pasta
../comum/rodar.sh odete <pasta> --partes caneca --tam 1024 --final --nome odete_caneca --vistas ""
../comum/vitrine.sh <pasta> odete.glb frente lado costas rosto
```

## Para o Nathan confirmar

- **Barra da saia quase reta.** No desenho ela sobe nas beiras em todas as vistas, o que não fecha em 3D. Aqui sobe só um pouco dos lados.
- **Alto da cabeça mais baixo que no desenho**, visto de lado (cerca de 0,012), para a faixa do coque aparecer de frente. As duas vistas se contradizem ali.
- **Olhos um pouco maiores que na referência**, para combinar com os da Mine e do Rudeus.
- **Alças do avental somem sob a gola:** a vista de costas não mostra nenhuma.
- **Vestido um pouco abaixo da ficha** (#853A36 e #9A4C39): a luz do jogo o clareia.

## O que outros personagens aproveitam

| Arquivo | O que copiar | Onde mexer |
|---|---|---|
| `partes/cabelo.py` | Cabelo em **ondas gordas de uma massa só** e coque com faixa | `ONDAS` (x, y, z, raio), `MASSA_C`, `MASSA_R`, `FRENTE`, `SULCOS`, `VOLTAS`; o eixo do coque está em `medidas.py` |
| `partes/maos.py` | **Braço nu e mão numa malha só**, sem emenda no pulso | `M.BRACO`, `BRACO_FORMA`, `ENGORDA` |
| `partes/placa.py` | `placa()` com `usa`, para recortes, como o decote do peitilho | Os argumentos |
| `partes/avental.py` | `na_saia()` assenta um pano na saia; laço de orelhas em gota, com a boca aberta | `ORELHA`, `INCLINA`, `BARRA`, `MEIA`, `FOLGA`, `BOLSO` |
| `partes/tronco.py` | Gola redonda, manga bufante e punho | `GOLA_FORA`, `GOLA_DENTRO`, `MANGA`, `PUNHO` |
| `partes/pernas.py` | Sapato de boneca com tira | `BOCA_Y`, `TIRA_Y` |

Se mudar as `ONDAS`, mude junto os três últimos `SULCOS` de cada lado: eles vão da faixa ao vão entre duas ondas. As voltas do coque estão em `VOLTAS`, uma linha por volta.

## Defeitos que sobraram

- Quinas retas na beira da gola, bem de perto.
- De lado, as pontas do laço e a parte de baixo da orelha ainda saem um pouco da silhueta. O laço fica a 0,0035 ou mais da saia.
- De lado, os dedos ficam mais abertos que no desenho.
- O peitilho chega a 0,0034 do vestido em 8 dos 860 pontos medidos; no resto passa de 0,004. A saia do avental fica a 0,006 ou mais.

## Animação

```
../comum/vivo.sh rosto odete <pasta>          # expressões
../comum/vivo.sh corpo odete <pasta>          # ossos, movimentos, GLB e conferência; 1 min 30 s
../comum/vivo.sh atravessa odete <pasta> saia coxa,canela,pe_ saia
../comum/filmar.sh corpo <pasta> <saida.mp4> <pasta>/odete_animado.glb mine
```

- **Forro da saia:** só fica a faixa junto da barra (`esconde` no `corpo.json`). O resto cruzava as dobras e fazia manchas escuras na saia em `abatida`.
- **`vivo.py`**: assenta a ponta do cílio na linha do olho fechado.
- **`vivo/corpo.json`**: ossos, saia de pano, encaixe da caneca (`pega_caneca`) e lista de movimentos.
- **`vivo/pesos_extra.py`**: osso próprio do indicador esquerdo, para `ralhar` e `apontar`.
- **`vivo/acessorios_extra.py`**: a caneca, que só aparece em `servir`.
- **`vivo/clipes_extra.py`**: os movimentos. Só dela: `servir`, `limpar_maos`, `ralhar`. Refeitos para ela: `parada`, `andar`, as corridas, `conversa`, `rir`, `pensar`, `comemorar`, `abatida`, `abatida_fica`, `levantar`, `reviver`, `susto`, `acenar`, `triste`. Da Mine, com passo mais curto ou mãos mudadas: `esquiva`, `empurrada`, `escorregar`, `usar`, `apontar`, `dar_de_ombros`, `pousar`, `conversa_brava`, `tedio`, `cair`, `dano`. Da Mine sem mudança: `guarda`.

Piores números: malha esticada 1,69 (`levantar`); pé 0,008 abaixo do chão (`reviver`); perna contra a saia 53 pontos em `empurrada` e 47 em `esquiva`, de 116 no total. No filme a perna não aparece. Mãos contra a saia: 26 pontos no total, no máximo 6 num movimento. Mãos contra cabeça e pescoço: nenhum ponto dentro, nos 32 movimentos; a menor folga é 0,0045 (`cair`).

A cabeça dela é larga e o queixo, baixo: mão de movimento da Mine que chega perto do rosto entra na pele. Afaste com `afasta()` e filme com `PERTO=6`.

**Sobrou:**

- Em `olhos_tedio`, o cílio de fora fica um pouco espetado.
- Parada, a boca é cerca de 9% mais estreita que a pintada.
- `corada` não muda a cor do rosto, só os olhos e a boca.

**Falta:** ligar no jogo. O jogo atual não conhece `servir`, `limpar_maos` nem `ralhar` em outros personagens; no vídeo, a Mine fica parada nesses três.
