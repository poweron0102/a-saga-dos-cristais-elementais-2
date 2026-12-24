# Proposta: círculo de magia da Mine

Protótipo jogável: [grimorio.html](grimorio.html). Abra no navegador, sem instalar nada. O código do jogo não foi alterado.

## O problema hoje

- **Lançar:** duas teclas de runa e depois o ataque. São três ações para uma magia.
- **Construir:** 3 formas fixas com 1 glifo cada. É um formulário, enquanto a Oficina do Rudeus é uma grade em que se monta de verdade.
- **Cenário:** as 12 etapas de totem da campanha pedem um elemento exato. É chave e fechadura. O terreno só reage a gelo, fogo, explosão e frio, em casos isolados, e o vento da Mine não move o Rudeus.

## O que vem da versão 1

| Versão 1 (Unity) | Proposta |
|---|---|
| Magia é uma corrente: cada impacto solta o próximo estágio | Mantido, e agora também solta **ao acabar** e **em pulsos** |
| Só solta o próximo estágio ao acertar um ser vivo | Solta em qualquer coisa: parede, raiz, água, Rudeus |
| Corrente reta de 5 estágios | Círculo de casas hexagonais, com ramos |
| Shot, Orbit, Rune, Jessie, Self e Hand | Dardo, Órbita, Selo, glifo Guiar, Elo. Novos: Sopro, Onda e Muro |
| 3 magias prontas, um botão cada | 4 magias prontas, um botão cada |
| Fogo, água e terra em contadores de +5 e -5. Misturar só muda a cor e soma o dano | Cristais que se fundem ao encostar na mesma forma |

## A regra

**O que encosta, liga.** Não existe outra.

- **Forma** encostada na Mine sai no clique.
- **Cristal** alimenta toda forma em que encosta. Dois diferentes se fundem (as seis reações atuais continuam). Dois iguais reforçam. Três diferentes brigam, e o menu acusa.
- **Glifo** muda toda forma em que encosta.
- **Gatilho** entre duas formas faz a primeira soltar a segunda.

A construção vem do espaço. Um cristal bem colocado serve a duas formas e economiza mana. Mal colocado, contamina a vizinha. O círculo cresce como a grade do Rudeus: 7 casas no prólogo, 19 na campanha, 37 no final. O limite é a mana, como a Carga é o dele.

## Lançar

| Magia | Teclado e mouse | Controle |
|---|---|---|
| 1 | Clique esquerdo | RT |
| 2 | Clique direito | LT |
| 3 | E | RB |
| 4 | R | Y |

A, B e X ficam livres no controle. A Infusão deixa de ser um botão: toda magia que toca o Rudeus ou uma estrutura dele a infunde, e o Elo garante o acerto.

## Magia e cenário

O elemento age sobre o material, não sobre um objeto que pede aquele elemento. Assim cada obstáculo aceita mais de uma solução.

| Efeito | No protótipo | Proposto para o jogo |
|---|---|---|
| Fogo | Queima raízes em cadeia, derrete gelo, acende braseiro | Acende pavios, aquece caldeiras |
| Água | Apaga fogo | Enche tanques, gira rodas d'água |
| Terra | Banco temporário no rio, muro sólido | Peso para placas, sombra de vento |
| Ar | Empurra Rudeus, Mine e alvos, espalha fogo | Gira moinhos, move balsas e caixotes |
| Vapor | Faz flutuar por 1,6 s, derrete gelo | Move pistões e elevadores |
| Magma | Vira pedra permanente no rio, queima raízes | Derrete grades de metal |
| Explosão | Quebra rocha rachada, empurra muito, queima raízes | Derruba pilares para virar ponte |
| Gelo | Congela o rio por 10 s, deixa o chão escorregadio | Trava engrenagens, congela cachoeiras para escalar |
| Raízes | Ponte viva no rio, que pega fogo | Segura placas, amarra plataformas |
| Estilhaços | Corta raízes, quebra rocha rachada | Corta cordas de pontes e contrapesos |

O Rudeus participa por escolha: escudo erguido ancora, escudo baixo deixa o vento levar.

## Puzzles por setor

- **Água:** congelar o rio dá 10 s. O Rudeus com um Elo pulsando Gelo abre o próprio caminho e a Mine corre atrás.
- **Fogo:** o canal de lava vira ponte com Água. Uma ponte de raízes também serve, mas queima se um gêiser disparar.
- **Terra:** a rocha rachada abre com Explosão ou martelo. O fogo segue as raízes até um pavio fora do alcance da mira.
- **Ar:** Selo de Ar como trampolim, chão congelado para o empurrão render mais, Muro de Terra contra a rajada.
- **Reator:** cortinas que apagam um elemento. Só passa o que estiver embrulhado em outra forma, como na cachoeira do protótipo.

## O que muda no código, depois de aprovado

1. `magic/`: `RuneQueue`, `Favorite` e `CastForm` dão lugar ao círculo e à sua leitura. `resolve_element` continua igual.
2. `combat.rs`: um executor de formas e gatilhos no lugar dos três casos fixos de `cast`.
3. `campaign/terrain.rs`: uma tabela única de efeito sobre material no lugar dos casos de `splashes`.
4. `ui/config`: o Grimório novo, com os mesmos comandos da Oficina.
5. `intent.rs`, IA da Mine, tutorial, janelas dos chefes e `loadout.ron` acompanham. A IA escolhe entre as 4 magias pelo elemento.

## Para você decidir

1. **Contaminação:** o cristal alimentar todas as vizinhas é divertido ou irrita? A alternativa é o cristal apontar para uma forma só.
2. **Peças:** à vontade, com limite de mana (como no protótipo), ou contadas, como no inventário da versão 1?
3. **Quantidade:** 4 magias bastam, ou cabe uma segunda página?
4. **Cura:** na versão 1 o elemento negativo curava. No protótipo não há cura. Se quiser, entra como um quinto cristal, de Vida.

## Editar o protótipo

O código fica em `src/` e as imagens em `assets/`. `node prototipos/magia/montar.mjs` gera o `grimorio.html`. As magias montadas ficam salvas no navegador.
