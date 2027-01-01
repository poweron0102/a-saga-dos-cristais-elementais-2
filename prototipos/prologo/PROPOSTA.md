# Prólogo jogável: protótipo do navegador

Abra [prologo.html](prologo.html) no navegador, sem instalar nada. É um arquivo só, com som e música. Usa a [magia](../magia/PROPOSTA.md), o [arsenal](../arsenal/PROPOSTA.md) e a [HUD](../hud/PROPOSTA.md) dos outros protótipos, que não foram alterados. O código do jogo também não. As regras das outras fases estão em [REGRAS.md](../../docs/REGRAS.md#3-decididas-para-as-fases-que-vêm). Os nomes e as falas daqui são os da história antiga; a de hoje está em [HISTORIA.md](../../docs/HISTORIA.md).

- `L` abre a lista de salas, para pular direto. Cada sala começa com o que a dupla já teria ali.
- `Q`, segurado, mostra os comandos do momento. `Enter` passa a fala. `M` liga e desliga o som.
- O progresso fica salvo no começo de cada sala.

## As seis salas

| Sala | O que se aprende | Como, sem ninguém explicar |
|---|---|---|
| **1. Portão da Forja** | Martelo, escudo, pedir magia | Os guardas dormem ao lado de espetos e de um buraco: o primeiro golpe já arremessa. Raiz seca fecha a saída |
| **2. O ferro-velho** | Máquina, conserto, Oficina | Um carrinho apagado acorda com três marteladas e atropela ratos. Só depois a Oficina abre, com ele pronto e a frente vazia. A Serra acabou de cair no chão |
| **3. O canal** | Grimório, mistura de cristais, terreno como arma | Quatro casas de água no caminho. Gelo, Terra, Raízes e Magma passam. Depois chegam nove autômatos do lado de lá, e eles também andam no gelo |
| **4. A garagem** | Bancos, dirigir, carona | O baú tem os dois bancos. Com os dois sentados, o clique vira magia da Mine. No fim, só o vento leva o Rudeus até a alavanca |
| **5. Corre** | Tudo junto, correndo | A fuga. Cerca de um minuto |
| **6. Coração da Forja** | Chefe em partes | O Autômato Caldeira |

![A conversa no lugar da instrução](telas/conversa.jpg)

**A conversa vai ficando mais clara.** Nas raízes, a Mine começa com "eu não acenderia nem uma vela perto disso". Aos 13 segundos sem solução, ela fala no Dardo de Fogo. Quem resolve antes nunca ouve a dica. O relógio para durante a luta e durante as falas.

**O que ainda aparece na tela:** só o ícone da tecla, na primeira vez que ela serve.

## A fuga

![A fuga](telas/fuga.jpg)

- Câmera para trás. `A` e `D` seguem o lado da tela, e o clique é da Mine.
- Usa **a máquina que o jogador montou**. Se ela perde rodas, anda menos.
- A Caldeira abre a boca antes de cuspir fogo. Magia ali dentro cancela o fogo e a atrasa. Qualquer tiro nela segura um pouco.
- As setas de latão no chão mostram o lado livre antes do buraco aparecer.
- Cada anel de latão no chão é um ponto de volta, e ali o Rudeus conserta o carro sem parar.

## A Caldeira

![O braço preso no gelo](telas/braco-preso.jpg)

| Parte | Como cai |
|---|---|
| **Braços** | Duros. A Caldeira precisa beber, e enfia o braço no canal até o ombro. Congele ou enraíze a água nessa hora, e ele fica preso e vulnerável |
| **Boca** | Só quando abre. Magia lá dentro cancela o fogo |
| **Placa** | Pancada comum |
| **Fornalha** | Coberta pela placa e pelos braços. Sem os braços, fica aberta |

A investida contra a parede deixa a Caldeira tonta. Sem congelar nada também se vence, mas demora o dobro: cerca de 110 segundos contra 52, com o robô jogando.

## O que é novo no sistema

- **Banco do piloto e banco de carona** são peças. Vão em cima de outra, um de cada por máquina. Sem o banco, ninguém sobe.
- **Estoque contado**, um só para as quatro magias e os quatro projetos. O número em cada peça é quanto sobra e quanto existe. Formas da Mine não acabam, porque ela aprendeu.
- **Segredos:** quatro para achar, com cristal de fogo, cristal de água, blocos e Blindagem.
- **Dois caminhos fechados**, que só abrem com algo de outro setor: a porta de bobina no canal e o baú do outro lado do vão na garagem. O resumo do fim conta os que a dupla viu.
- **Falta de propósito:** Cabeça, Repetidora e runas não aparecem. Vão para a loja.

## O que foi testado

`node testar.mjs`, cerca de um minuto. Um robô joga o prólogo inteiro de uma vez, do primeiro guarda à porta de saída, e depois cada sala separada. Outras provas usam teclado e mouse: andar, bater, trocar de herói, encaixar a Serra na Oficina, chamar a máquina, salvar e continuar.

**O que o robô não diz:** se é divertido, se a dica chega na hora certa e se a dificuldade está boa para gente. Ele desvia rápido demais e nunca erra a mira.

## Aprovado em 23/12/2026

Este protótipo não será mais alterado. Dois pontos ficam para o jogo, com a solução no [plano](../../docs/PLANO_REDESENHO.md):

1. **O Grimório não abre na luta do chefe.** Quem desmontou a magia de gelo para soprar o Rudeus na garagem não consegue refazê-la contra a Caldeira.
2. **Está fácil no geral.** O jogo precisa de um seletor de dificuldade.

Para mexer: edite `src/` e rode `node montar.mjs`. Mapas, falas e ordem dos acontecimentos ficam em `src/salas.js`. A pista da fuga fica em `src/fuga.js`.
