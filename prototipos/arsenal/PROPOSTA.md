# Proposta: arsenal do Rudeus

Protótipo jogável: [arsenal.html](arsenal.html). Abra no navegador, sem instalar nada. Tem Oficina, o Grimório novo da Mine e uma arena de combate. Substitui a ideia de [oficina](../oficina/PROPOSTA.md). O código do jogo não foi alterado.

![Arena](telas/arena.png)

## O que mudou

| Oficina anterior | Agora |
|---|---|
| Tubo e eixo passados à mão | Nada para ligar. **Encaixou, funciona** |
| Máquinas para resolver a sala | Máquinas para destruir inimigos. O obstáculo é consequência |
| Construção fixa, com botão | Máquina com física: anda, bate, dá coice, perde peça, explode |
| Montar era outra tela | Projeto salvo cai do céu no meio da luta |

## O que vem de cada jogo

| Referência | Aqui |
|---|---|
| **TotK**, Cabeça de Construto | **Cabeça** mira sozinha. O que estiver preso nela mira junto |
| **TotK**, Autobuild | Segurar `1` a `4` deixa tudo lento e mostra o fantasma. Soltar monta |
| **Besiege** | Peça gruda em peça por qualquer face, com espelho. Peso e velocidade viram dano. O que quebra cai de verdade |
| **Scrap Mechanic** | Rotor, punho a pistão, mola e hordas que pedem projetos diferentes |

## A regra

A **Fornalha a vapor** é o coração. Tudo que se prende nela, direta ou indiretamente, funciona. Se ela cai, a máquina explode.

Existe **um número só**, a Carga: 30 por projeto e 60 em campo. Passou de 60, a máquina mais antiga volta para a mochila.

Há duas peças que mudam as outras:

- **Cabeça:** tudo que se prende nela aponta para o inimigo.
- **Rotor:** tudo que se prende nele vira hélice.

Serra na Cabeça persegue. Serra no Rotor vira liquidificador. Lança-chamas no Rotor vira furacão. É daí que vêm as combinações malucas.

![Oficina](telas/oficina.png)

## Peças

| Grupo | Peças (Carga) |
|---|---|
| Estrutura | Bloco 1, Blindagem 2, Cabeça 3, Rotor 3 |
| Movimento | Roda 1, Rojão 3, Ventilador 3 |
| De perto | Serra 3, Espinhos 2, Punho 3, Mola 2 |
| De longe | Repetidora 4, Canhão 5, Lança-chamas 4, Bobina 4 |
| Truques | Ímã 4, Relicário 4, Barril 2 |

Sem piloto, a máquina com rodas caça sozinha e não cai em buraco. Com `E`, Rudeus sobe e dirige: o mouse mira a Cabeça, o clique atira, `Espaço` solta o rojão. O carro freia sozinho na beirada, e só o rojão passa do limite.

São 15 projetos prontos. Três são rúnicos: Bombarda rúnica, Punho rúnico e Carrossel. Os outros: Torre rastreadora, Fatiador, Tanque dragão, Pinball, Touro a jato, Liquidificador, Muralha móvel, Tempestade, Socador, Fogueteiro, Furacão e Escorpião.

## O que quebra a máquina

![Pavios curtos prestes a estourar ao lado do Punho rúnico](telas/quebra.png)

Cada peça tem vida própria. Ela **amassa**, depois fica **em brasa e tremendo**, e então **cai**, levando junto o que só se apoiava nela. A máquina continua lutando com o que sobrou.

| O que ataca | Como quebra | Como evitar |
|---|---|---|
| Pavio curto | Corre, pisca e estoura três ou quatro peças de uma vez | Matar longe, congelar, soprar. Morto no meio dos amigos, estoura neles. Virote ricocheteia nele |
| Golem | Arranca a peça mais próxima a cada pisão | Sair de perto quando ele ergue os braços |
| Rato | Rói as rodas | Área: serra, fogo, rotor |
| Lançador | Mira nas armas e na Cabeça | Ventilador devolve, Blindagem segura |
| Vespa | Pica as peças de cima | Cabeça com mira |
| Escudeiro | O escudo gasta a Serra | Punho, ou vir por trás |
| Você mesmo | Bater em parede a toda, Barril perto demais, abismo | Espinhos e Punho batem sem se ferir |

Perder peça muda a máquina: sem uma roda ela puxa para o lado, sem a Cabeça nada mira.

**A Fornalha é o coração.** Sem ela a máquina entra em **pane**: 2,4 s de arrancada antes de explodir. Dá para jogá-la na horda e pular, ou salvar com uma martelada. Quem fica a bordo se machuca. A Oficina avisa quando a Fornalha está exposta.

### Consertar e refazer

- **Martelo do Rudeus:** cura as três peças piores e recoloca as que caíram. Pilotando não dá para consertar, então é uma escolha.
- **Terra da Mine:** recupera metade da vida de todas as peças.
- **Chamar de novo** traz a mesma máquina, com os estragos.
- **Recolher** custa de 1,5 a 13,5 s, conforme o estrago. **Perder** custa 14 s.

A horda cresce com a Carga em campo, e gelo repetido no mesmo inimigo perde força. No painel da arena dá para testar o estrago em Leve, Normal e Pesado.

## Com a magia da Mine

A máquina guarda a **magia inteira** da Mine, com forma, gatilhos e glifos, e a dispara do jeito dela. Cada magia nova do Grimório vira também uma arma nova na Oficina.

### Relicário

Peça de 4 de Carga. Mire na máquina e peça uma magia: ele guarda e repete de 4 a 8 vezes. Magia barata rende mais usos. A regra é a mesma do círculo da Mine: **o que encosta, liga**.

| Relicário encostado em | O que acontece |
|---|---|
| Canhão | A bala abre a magia onde cair |
| Repetidora | Um virote em cada seis leva a magia |
| Punho, Serra, Espinhos, Mola | O golpe solta a magia no inimigo |
| Lança-chamas, Bobina | A magia sai na ponta do jato ou no fim do raio |
| Ventilador, Rojão | Sopra a magia para longe, ou a solta ao acender |
| Blindagem, Barril | Solta ao apanhar, ou em dobro na explosão |
| Nenhuma arma, na Cabeça | Lança mirando |
| Nenhuma arma, no Rotor | Lança girando para todo lado |
| Nenhuma arma, no corpo | Lança para a frente |

Quando esvazia, a Mine enche de novo sozinha com a última magia que você escolheu para aquele projeto. Trocar de magia no meio da luta troca a arma.

### A forma da magia, em qualquer máquina

| Forma | Na máquina |
|---|---|
| Dardo | Carrega a arma que acertar: o próximo golpe vale 2,5 vezes e estoura o elemento |
| Onda | Tempera todas as máquinas em volta, e cada uma ecoa uma onda menor |
| Órbita | Mirada na máquina, gira em volta dela |
| Selo | O carro passa por cima, leva junto e ele estoura em quem bater |
| Muro | Vira bigorna: prensar alguém nele vale 2,4 vezes. Um aríete rápido quebra o Muro e os cacos voam. Aqui ele e o Selo nascem na mira, até 14 casas |
| Elo | Por 6 s, as magias da Mine saem da máquina |

Magia que bate na máquina sem querer só enche Relicário **vazio**. Para trocar a que está guardada, mire na máquina.

### A máquina muda a magia

- **Ventilador:** um Sopro que o alcança sai do outro lado quase com o dobro do alcance.
- **Bobina:** Muro de Gelo, Água ou Vapor por perto vira cerca elétrica.
- **Ímã:** curva os Dardos até o inimigo.

### O elemento, como antes

A máquina atingida também leva o elemento por 12 s: Fogo acelera, Terra conserta, Ar empurra para a frente, Gelo muda o Lança-chamas. Nos inimigos valem gelo e golpe (dano triplo), água e Bobina, fogo e Ventilador.

A eletricidade vem da **Bobina**, porque a magia da Mine não tem esse elemento. O martelo do Rudeus conserta e atiça a máquina.

Nenhum inimigo exige um elemento certo.

## Arena

Seis ondas em dois pátios, com abismo, espetos nas paredes, muretas e barris.

| Inimigo | O que ele pede |
|---|---|
| Autômato | Qualquer coisa |
| Rato, em bando | Área: serra, rotor, fogo |
| Escudeiro | Vir por trás, por cima, ou arrancar o escudo no soco |
| Lançador | Blindagem, ou Ventilador para devolver a pedra |
| Vespa, voa | Cabeça com mira |
| Pavio curto | Matar longe, ou mandar de volta |
| Golem | Queda, espeto, canhão, gelo com aríete |

Entre os pátios há dois obstáculos, e nenhum exige uma peça certa:

- **Parede rachada:** cai com rojão, punho, serra, canhão ou barril.
- **Vão:** um carro com rojão voa por cima. Uma mola ou um ventilador jogam o herói para o outro lado.

As 17 **Façanhas** no canto (bafo de dragão, cerca elétrica, bigorna, boliche) dão ideias do que tentar.

## No jogo, depois de aprovado

| Peça de hoje | Vira |
|---|---|
| Núcleo | Fornalha |
| Mini-balista | Repetidora |
| Morteiro | Canhão |
| Bobina | Bobina, com raio que salta |
| Escudo de Campo | Blindagem, e Ventilador contra projétil |
| Prisma | Relicário |
| Vaporizador | Sai. Terra e martelo consertam |
| Ferro, Aço Arcano | Bloco e Blindagem |

1. `constructs/grid.rs` troca a grade atual pelo encaixe por face. As regras estão isoladas da tela em `src/maquina.js`, e as da magia nas máquinas em `src/encanto.js`.
2. `constructs/mod.rs` passa a ter um corpo físico por máquina. O jogo já usa `avian3d`, que faz isso melhor que a física simples do protótipo.
3. Inimigos ganham peso, queda, arremesso e os estados da magia nova.
4. `campaign/stages.rs`: as etapas do prisma dão lugar a parede rachada e vão. O escudo da Aurélia, que hoje cai com feixe refratado, precisa de outra fraqueza.
5. A Oficina nova entra em `ui/config`.

Deve entrar **junto com a magia nova**, porque as máquinas lançam as formas dela. No motor da magia, isso só pede que o dono de uma forma possa ser uma peça.

Em co-op, a câmera lenta não funciona para os dois ao mesmo tempo. Sugestão: tempo normal, e o fantasma aparece para a dupla.

## Para você decidir

1. **Máquina caça sozinha** quando ninguém dirige, como está, ou só anda com o Rudeus em cima?
2. **Estrago:** Leve, Normal ou Pesado? É o número que mais muda o ritmo da luta.
3. **Custo:** perder uma máquina custa só tempo (14 s). No jogo, custa também Sucata?
4. **Fogo amigo:** só o Barril e a máquina que explode com você a bordo ferem a dupla. Serra, canhão e fogo não. A Mola arremessa todo mundo. Está bom assim?
5. **Liberação das peças:** por setor, ou todas cedo, com a Carga crescendo?
6. **Relicário:** a Mine enche sozinha quando esvazia, como está, ou só quando você pede?

## Editar o protótipo

O código fica em `src/`. Magia, mundo e Grimório vêm de `../magia`, e as magias salvas são as mesmas nos dois.

- `node prototipos/arsenal/montar.mjs` gera o `arsenal.html`.
- `node prototipos/arsenal/testar.mjs` prova que os 15 projetos vencem uma briga, que cada forma de magia funciona com cada arma, que as máquinas quebram e se consertam e que os obstáculos têm as saídas acima. Aceita um filtro, como `testar.mjs runa`.
