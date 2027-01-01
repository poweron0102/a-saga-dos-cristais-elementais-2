# Proposta: HUD e controles no celular

Conceitos em imagem, para analisar antes de mexer no código. [index.html](index.html) mostra todos. Aberto no celular, cada tela fica no tamanho real, para pôr os polegares em cima.

Os fundos são fotos do jogo, com molduras e ícones de `assets/ui`. Nada do código foi alterado.

## Para você escolher: o arranjo

| | A: gaveta (sugestão) | B: duas rodas | C: um kit em cada lado |
|---|---|---|---|
| | ![A](svg/1a-luta-gaveta.svg) | ![B](svg/1b-luta-rodas.svg) | ![C](svg/1c-luta-dois-lados.svg) |
| Máquinas e magias | Um arco. Um botão troca entre as duas | Segurar abre uma roda | As 8 sempre à vista |
| Botões na direita | 8 | 5 | 7, e mais 4 na esquerda |
| Tela coberta na luta | 12,7% | 10,2%, com as rodas fechadas | 14% |
| Chamar máquina | Arrastar | Segurar, escolher, arrastar | Arrastar com a mão do direcional |
| Pedir magia | Virar o arco e tocar | Segurar e escolher | Tocar |
| Ponto fraco | Um toque a mais para trocar de kit | Não se vê o que está em espera | Para de andar para chamar máquina |

A HUD nova do computador cobre 9,5%, e lá não há botões.

## O que é igual nos três

- **Vida no alto.** Hoje os retratos ficam embaixo, onde vão os polegares. O grande é de quem você controla. **Tocar no pequeno troca de herói.**
- **O dedo não cobre a mira.** Você arrasta o botão, e a mira anda no mundo.
- **Mira ajudada.** Toque simples vai no inimigo mais perto. Tocar num inimigo o prende na mira.
- **Mesma regra da HUD:** o que não muda a próxima decisão some. No celular os botões não podem sumir de vez, então ficam pela metade.

## De tecla para toque

| Ação | Teclado | Celular |
|---|---|---|
| Andar | WASD | Direcional, que nasce onde o polegar esquerdo tocar |
| Martelo / escudo | Cliques | Botão grande / botão do escudo. Segurar mantém |
| Esquiva | Espaço | Botão com as setas |
| Mine: quatro magias | Cliques, E, R | Botão grande e três no arco. Arrastar mira |
| Rudeus pede magia | Z, X, C, V | Virar o arco |
| Magia na própria máquina | Shift | Mirar na máquina |
| Chamar máquina | Segurar 1 a 4 | Segurar a casa, arrastar e soltar |
| Girar / desistir na mira | R / clique direito | Botão à esquerda / soltar no X |
| Subir, descer, recolher | E, G | Aparecem ao lado da esquiva, só perto da máquina |
| Curar | H, segurar cura o outro | Frasco no retrato de quem está ferido |
| Trocar de herói | F | Tocar no retrato pequeno |
| Ver tudo | Q | Tocar no retrato grande |
| Oficina e Grimório | Tab | Livro, no alto à direita |
| Passar a fala | Enter | Tocar na fala |

## Telas

| Tela | O que mostra |
|---|---|
| [2](svg/2-explorar.svg) | Sem luta |
| [3](svg/3-mirar-maquina.svg) | Chamar máquina |
| [4](svg/4-mine-mirando.svg) | Mine congelando o rio |
| [5](svg/5-pedir-magia.svg) | Rudeus pede fogo na máquina |
| [6](svg/6-fuga.svg) | Fuga |
| [7](svg/7-chefe-e-perigo.svg) | Chefe e vida baixa |
| [8](svg/8-ver-tudo.svg) | Ver tudo |
| [9a](svg/9a-oficina-arrastar.svg), [9b](svg/9b-oficina-tocar.svg) | Oficina |
| [10](svg/10-grimorio.svg) | Grimório |
| [11](svg/11-medidas.svg) | Medidas em milímetros |
| [12](svg/12-camera.svg) | Câmera |

## Para você decidir

1. **Arranjo:** A, B ou C?
2. **Câmera mais perto** nas lutas a pé: o herói passa de 7 para 9,5 mm, mas se vê menos em volta. Sugiro sim.
3. **Curar pelo frasco no retrato** fica longe do polegar. Como a cura demora 24 s para voltar, acho que serve. Ou prefere um botão perto do martelo?
4. **Jogo a dois** num celular só não cabe. Fica de fora, ou só com controle físico?

## Refazer as imagens

`python3 prototipos/mobile/gerar.py` desenha tudo de novo. Mudar `PRINCIPAL`, `ARCO` ou as constantes ao lado muda todas as telas.
