# Proposta: oficina a vapor do Rudeus

Protótipo jogável: [oficina.html](oficina.html). Abra no navegador, sem instalar nada. Tem três abas: Oficina, o Grimório novo da Mine e uma sala em que os dois jogam juntos. O código do jogo não foi alterado.

## O problema hoje

- **Montar não é construir.** A peça funciona em qualquer lugar da grade. Basta encostar e somar Carga.
- **As peças só servem para briga.** Balista, morteiro, bobina, escudo e cura olham para inimigos. Nenhuma mexe em água, rocha, vento ou portão.
- **O prisma é chave e fechadura.** Só existe porque há uma tranca que pede prisma.

## O que vem do Create

| Create | Aqui |
|---|---|
| Motor a vapor preso a uma caldeira | **Fornalha** é o núcleo, **Motor** troca vapor por giro |
| Eixos, engrenagens e canos que passam por dentro de blocos revestidos | **Ferro** leva um tubo ou um eixo por dentro |
| [Ventilador](https://github.com/Creators-of-Create/Create/wiki/Encased-Fan) que empurra e trata o que passa, conforme o que está na frente dele | **Ventilador** e **Bocal** levam o elemento da Mine |
| Roda d'água, broca, pistão | Iguais em espírito |
| Construções que andam | **Rodas**: a construção inteira se move |
| Óculos do engenheiro | De perto, Rudeus vê por dentro e lê a pressão |

Ficou de fora o que é fábrica: receita, esteira, estoque e conta de rotação por minuto.

## A regra

**Encostar prende. Para funcionar, a energia precisa de caminho.**

É o par da regra da Mine ("o que encosta, liga"). Ela combina por vizinhança, ele por percurso.

| | Vapor | Giro |
|---|---|---|
| Sai de | Fornalha | Motor, Roda d'água |
| Anda por | tubo | eixo |
| Curva | livre, e se divide | só com Engrenagem |
| Leva magia? | sim, pelo Frasco | não |
| Move | Pistão, Bocal, Canhão | Ventilador, Broca, Rodas, Passarela, Acoplador |

- Cada bloco leva **uma** ligação. É isso que faz o espaço importar.
- A Fornalha faz **4** de vapor. Pedir mais não quebra nada, só deixa tudo lento.
- O **Câmbio** dobra o giro e o gasto do que vier depois.
- No alto, ventilador e canhão passam por cima de parede. Broca, rodas e passarela só funcionam no chão. Isso dá motivo para usar os três andares.
- Perder a Fornalha derruba tudo, como o núcleo de hoje.

## Mine e as máquinas

A magia entra por onde bater e vai para a **peça mais perto que sabe usá-la**. Uma magia, um efeito.

| Magia | Na construção |
|---|---|
| Fogo, Magma | Dobra o vapor. **O terceiro fogo seguido estoura a Fornalha** |
| Explosão | Estoura na hora |
| Água | Gira a Roda d'água. Sem boca nem roda, apaga o fogo |
| Gelo | Enche a boca de gelo. Sem boca, trava tudo na posição em que está |
| Ar | Gira o Ventilador sem gastar vapor |
| Vapor | Pressão extra por 6 s |
| Terra | Conserta e reforça |
| Raízes | Prende no chão |
| Estilhaços | Tempera a boca |

"Boca" é Ventilador, Bocal, Canhão, Broca ou Frasco. O **Frasco** guarda a magia por 30 s e tempera todos os tubos que saem dele.

Rudeus também participa: o martelo atiça a Fornalha e conserta. Infundido pela Mine, passa o elemento para a peça que bater.

## Cenário

O mundo passa a ter as mesmas energias das máquinas: rio que gira roda, tomada que recebe giro, caixote que afunda e vira passagem. **Nenhum obstáculo pede uma peça.** Ele pede passagem, giro, peso ou calor.

| Obstáculo da sala | Saídas que funcionam |
|---|---|
| Rio | Quebra-gelo, Passarela, caixotes empurrados até a água, ou só a Mine |
| Muralha | Giro na tomada (do rio ou da fornalha), broca na rocha, fornalha estourada |
| Abismo | Ser arremessado pelo Ventilador, Passarela |
| Praça | Torre, Dragão, jogar os autômatos no abismo com vento |

Dá para emendar: congelar a tomada segura o portão aberto, e congelar o rio para a roda e fecha o portão.

### Por setor

- **Fogo:** gêiser dá vapor de graça a um tubo encostado nele. Lava atiça a Fornalha sozinha, e também a estoura.
- **Água:** correnteza gira rodas. Comportas mudam o nível, e com ele quais rodas giram.
- **Terra:** túnel com broca. Teto que cede com fornalha estourada. Placas aceitam caixote.
- **Ar:** rajada gira Ventilador como moinho. Correntes de vento em sequência carregam a dupla.
- **Reator:** mecanismos que pedem duas construções ligadas por Acoplador.

## Interface

- **Planta explodida:** os três andares aparecem abertos e com o interior à vista. Nada fica escondido.
- **Um gesto só para ligar:** arrastar de bloco em bloco. O tipo sai da peça de origem, Ferro entra sozinho no vazio e a curva do eixo vira Engrenagem. Repetir o gesto apaga.
- **Ao vivo:** a construção já roda ao lado, com um cenário escolhido pelas peças dela. Dá para lançar as magias da Mine nela ali mesmo.
- **Leitura em frase:** "Fornalha › Motor › Broca", o que ela faz e o que falta.
- **Holograma:** mostra o alcance no chão, em vermelho quando a roda não acha água ou o acoplador não acha a tomada. Encaixa sozinho se o ponto certo está a uma casa.
- **Sozinho:** `Shift` + número pede uma magia à Mine sem trocar de herói. Jogando com ela, o número pede uma construção ao Rudeus.

Controle, no jogo: direcional escolhe o projeto, RT monta, X gira, Y abre a válvula. Na Oficina, segurar RT e andar passa a ligação. O protótipo só tem teclado e mouse.

## O que acontece com as peças de hoje

| Hoje | Vira |
|---|---|
| Núcleo | Fornalha |
| Mini-balista, Morteiro | Canhão, e Canhão no alto |
| Prisma | Frasco |
| Bobina | Ventilador |
| Escudo de Campo | Vento desvia projétil (ainda não está no protótipo) |
| Vaporizador | Bocal com Vida, se esse cristal entrar para a Mine. Até lá, fica como peça a vapor |
| Ferro, Aço Arcano | Continuam, e levam ligação |

Liberação sugerida: Fornalha, Motor, Ferro, Engrenagem, Ventilador e Canhão no **prólogo**, com um andar. Rodas e Acoplador na **vila**. Frasco e Bocal no **Fogo**, Roda d'água e Passarela na **Água**, Broca e Aço no de **Terra**, Câmbio e Pistão no **Ar**.

## O que muda no código, depois de aprovado

1. `constructs/grid.rs`: peças novas, ligações no projeto e a divisão de energia. O arquivo `obra.js` já traz essa regra isolada da tela.
2. `constructs/mod.rs`: uma função por máquina no lugar do `match` de `operate`, e a construção passa a andar.
3. `campaign/terrain.rs`: caixote, tomada, portão e água corrente, na mesma tabela de materiais da magia nova.
4. `campaign/stages.rs`: as etapas de tranca prismática e de totem viram obstáculos com mais de uma saída.
5. `ui/config`: planta explodida no lugar da maquete.
6. Tutorial, IA, escudo da Aurélia (hoje cai com feixe refratado) e `default_blueprints.ron` acompanham.

Deve entrar **junto com a magia nova**, porque as duas dependem da mesma tabela de elemento sobre material.

## Para você decidir

1. **Ligação à mão ou automática?** O protótipo exige arrastar. A alternativa é ligar sozinho o que encosta e deixar o arraste para os casos difíceis.
2. **Fornalha que estoura:** é uma boa arma ou vai irritar quando a Mine errar a conta?
3. **Construção que anda:** só para a frente, como está, ou Rudeus deve poder subir e dirigir?
4. **Fornalha obrigatória?** Hoje a Roda do rio funciona sem. Dá para exigir Fornalha em tudo.
5. **Carga:** 24 por projeto e 36 em campo. No jogo, manter também a Sucata ou ficar com um número só?

## Editar o protótipo

O código fica em `src/`. Magia, mundo, desenho e Grimório vêm de `../magia`, então mudar lá e remontar atualiza os dois. As magias salvas também são as mesmas.

- `node prototipos/oficina/montar.mjs` gera o `oficina.html`.
- `node prototipos/oficina/testar.mjs` prova que os obstáculos da sala têm as saídas acima.
