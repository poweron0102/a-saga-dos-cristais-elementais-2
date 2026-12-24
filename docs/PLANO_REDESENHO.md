# Plano: levar o redesenho para o jogo

Junta o que foi decidido nas conversas de magia, construções, HUD e fases com os protótipos de cada uma, e diz em que ordem isso entra no código em Rust. Escrito em 23/12/2026. **Nada daqui foi implementado ainda.**

Quando este plano e um documento antigo discordarem, vale este plano. [GDD.md](GDD.md), [CAMPANHA.md](CAMPANHA.md) e [MVP_ARCHITECTURE.md](MVP_ARCHITECTURE.md) descrevem o jogo de hoje.

Marcas: **[decidido]** você confirmou. **[sugestão]** é minha e pode mudar.

## 1. De onde vem cada parte

| Parte | Protótipo | Texto | Conversa | Situação |
|---|---|---|---|---|
| Magia da Mine | [grimorio.html](../prototipos/magia/grimorio.html) | [magia](../prototipos/magia/PROPOSTA.md) | Reformular sistema de magia | Usada em todos os protótipos seguintes |
| Máquinas do Rudeus | [arsenal.html](../prototipos/arsenal/arsenal.html) | [arsenal](../prototipos/arsenal/PROPOSTA.md) | Reformular construção do Rudeus | Aprovado |
| HUD | [hud.html](../prototipos/hud/hud.html) | [hud](../prototipos/hud/PROPOSTA.md) | Redesign da HUD | Aprovada |
| Prólogo, bancos, estoque, fuga, chefe em partes | [prologo.html](../prototipos/prologo/prologo.html) | [prologo](../prototipos/prologo/PROPOSTA.md) | Ajuste de fases para Mine e Rudeus | **Aprovado em 23/12/2026** |
| Setores, Reator e Aurélia | não tem | [fases](../prototipos/fases/PROPOSTA.md) | Ajuste de fases para Mine e Rudeus | Regras decididas, fases em texto |

`prototipos/oficina` foi rejeitado e fica só como histórico.

**Se dois protótipos discordam, vale o mais novo.** O prólogo já junta os outros três, então ele é a referência de como tudo se sente na mão.

## 2. Anotado depois de jogar o prólogo

O protótipo não será mais alterado. Os dois pontos entram direto no jogo.

### Grimório trancado no chefe

**O que aconteceu:** para soprar o Rudeus na garagem, você desmontou a magia de gelo. Na luta da Caldeira precisou dela de novo, e o Grimório não abria.

**Causa:** os menus ficam fechados durante qualquer luta. No chefe só abrem depois que a dupla cai. Com um cristal de cada, a garagem obriga a desmontar justamente a magia que o chefe pede.

**No jogo [sugestão]:**
1. Grimório e Oficina abrem a qualquer momento fora da fuga e das cenas, inclusive no chefe, com o jogo pausado.
2. Para não virar truque, o que foi mexido durante a luta volta em espera: 3 s para magia, a espera normal para máquina.
3. Teste automático: chegar à Caldeira sem a magia de gelo, montá-la durante a luta e prender o braço.

Isso muda a regra antiga do GDD, de configurar só fora de combate.

### Fácil demais, falta seletor de dificuldade

**[decidido]** O jogo terá seletor. **[sugestão]** de como:

| | Leve | Normal | Difícil |
|---|---|---|---|
| Referência | o protótipo como está | acima do protótipo | para quem domina as montagens |
| Dano na dupla | 100% | 140% | 190% |
| Vida dos inimigos e das partes | 100% | 125% | 150% |
| Inimigos por leva | 100% | 120% | 140% |
| Aviso vermelho no chão | 100% do tempo | 85% | 70% |
| Estrago nas máquinas | Leve | Normal | Pesado |
| Caldeira na fuga | como está | aproxima 25% mais rápido | aproxima 50% mais rápido |

- Escolhe ao começar e troca quando quiser, no menu de pausa. O padrão é Normal.
- **Não muda:** vãos, enigmas, estoque, segredos, recompensas e falas.
- Os números são ponto de partida. Quem decide é você jogando a etapa 5.

## 3. O que está decidido

### Magia
- Quatro magias prontas, um botão cada. Acabou escolher runa antes de atacar.
- Construir é encaixar no círculo: **o que encosta, liga**. Formas, cristais, gatilhos e glifos.
- O elemento age sobre o material do cenário: rio, raiz, rocha, vento.
- Cristais são contados, e a conta é uma só para as quatro magias.

### Máquinas
- Combate primeiro. Fornalha no centro, peça gruda em peça, **encaixou, funciona**. Sem tubo e sem eixo.
- Projeto salvo cai do céu: segurar `1` a `4`, soltar monta.
- Cada peça amassa, fica em brasa e cai. Sem a Fornalha, a máquina entra em pane e explode.
- Relicário guarda a magia inteira. A forma da magia age em qualquer máquina, e a máquina muda a magia.
- Banco do piloto e banco de carona são peças. Sem banco, ninguém sobe.
- Peças são contadas, e a conta é uma só para os quatro projetos.

### HUD
- Um kit por canto, vida em volta do retrato, teclas só ao segurar `Q`.
- Título por 2,75 s, kits somem 6 s depois da última ação.
- Ícone com número em vez de texto. A lista de comandos do `Q` é a exceção.

### Fases
- Tutorial sem instrução escrita. Quem comenta o obstáculo são os dois.
- Chefes em partes, e uma parte pode ter um jeito próprio de ser atingida.
- Máquinas inimigas. Aurélia usa uma cópia da sua, e o fim é um conserto.
- Fuga com a câmera para trás.
- Peças chegam por setor. Cabeça, Repetidora e runas mais fortes, só na loja da vila.
- O caminho principal pode exigir o que já foi dado. Cada setor tem pelo menos dois caminhos que pedem algo de outro.

### O que sai do jogo atual
Fila de runas, os três tipos fixos de lançamento, Prisma, trancas prismáticas, totens, grade 3×3×3, Mini-balista, Vaporizador, Sentinela, janela com runa certa nos chefes e frase de instrução por etapa. A grade 5×5×5 prevista no GDD também sai.

### O que fica
História, nomes, vila, 13 memórias, setores em qualquer ordem, músicas e sons, modelos e texturas, opções gráficas, ajuste automático de resolução e jogo a dois no mesmo computador.

## 4. Onde o jogo e os protótipos batem de frente

| Conflito | Proposta [sugestão] |
|---|---|
| `Q` é a cura no jogo e "ver tudo" na HUD nova | `Q` vê tudo. A cura vai para `H`, e segurar cura o aliado |
| Os protótipos não têm a cura dos heróis, que você decidiu no começo do projeto | Mantém, com recarga longa. A recuperação fora de luta do prólogo continua |
| Carga: 16 no prólogo, 30 no arsenal | 16 por projeto e 32 em campo no prólogo. Cada cristal de setor aumenta, até 30 e 60 |
| Sucata, que hoje paga a construção | Sai. O estoque já limita. Perder a máquina custa só tempo |
| Melhoria "Carga" na forja da vila | Vira venda de peças |
| Câmera lenta ao mirar máquina, com dois jogadores | Tempo normal no jogo a dois |
| Fuga com dois jogadores | Um dirige, o outro atira. É o que ela já pede |
| Casa do mapa: 2 unidades no jogo, 1 nos protótipos | Passa a 1. Todas as medidas testadas usam essa escala |
| Controle: nenhum protótipo tem | Desenhado na etapa 4. A magia já tem proposta: RT, LT, RB e Y |

## 5. Como construir

**Trabalhar num ramo separado.** O jogo atual continua funcionando em `main` até o prólogo novo ficar pronto. No meio do caminho o ramo não terá os setores antigos.

**Portar as regras, não reinventar.** As regras dos protótipos estão separadas da tela e já foram testadas na mão. Elas passam para Rust como funções puras, e a tela é refeita com os modelos do jogo.

**Provar que ficou igual.** Um script roda casos nos protótipos e grava o resultado: magias compiladas, encaixes aceitos e recusados, velocidade e Carga de máquinas. Os testes em Rust leem esses arquivos e comparam.

**Física própria, como no protótipo.** O texto do arsenal sugeria usar o `avian3d` para as máquinas. Mudei de ideia: o jogo desligou essa parte por desempenho, e a física que você aprovou é a do protótipo, um corpo por máquina. O `avian3d` continua só para consultas de colisão.

**Toda máquina e toda magia têm dono desde o primeiro dia.** Dupla, inimigo ou peça. É isso que permite a Caldeira, a Aurélia e o Relicário sem refazer nada.

**Dificuldade é um recurso único**, lido por inimigos, chefes, avisos e máquinas. Nada de número solto pelo código.

### De arquivo para arquivo

| Protótipo | Destino no jogo |
|---|---|
| `magia/src/magia.js` | `magic/mod.rs`, regras do círculo |
| `magia/src/mundo.js` | `combat.rs`, formas e gatilhos, e `campaign/terrain.rs`, tabela de elemento por material |
| `arsenal/src/maquina.js` | `constructs/grid.rs`, encaixe por face |
| `arsenal/src/batalha.js` | `constructs/mod.rs`, `enemies.rs` e `heroes/mod.rs` |
| `arsenal/src/encanto.js` | módulo novo `constructs/encanto.rs` |
| `arsenal/src/pecas3d.js` | `visuals/models.rs` |
| `arsenal/src/montagem.js`, `magia/src/tela.js` | `ui/config.rs` e `ui/config/view.rs` |
| `hud/src/hud.js` | `ui/hud.rs` |
| `prologo/src/pecas.js` | módulo novo `estoque.rs` e `persistence.rs` |
| `prologo/src/caldeira.js` | `bosses.rs` |
| `prologo/src/diretor.js`, `salas.js` | `campaign/director.rs`, `campaign/stages.rs` e `campaign/script.rs`. `tutorial.rs` deixa de ser um caso à parte |
| `prologo/src/fuga.js` | módulo novo `campaign/fuga.rs` e `camera.rs` |

## 6. As etapas

Cada etapa termina com algo que dá para jogar ou ver, e com os testes passando.

### Etapa 0: preparar
- Guardar os protótipos e este plano no git. **Hoje a pasta `prototipos/` não está salva em nenhum commit.**
- Criar o ramo e o script que grava os casos de comparação.
- **Prova de desempenho** no seu notebook: 25 inimigos e 2 máquinas de blocos simples na tela, 1280×720 no Médio. A meta é 60 quadros por segundo.

**Pronto quando:** a prova passa, ou sabemos quantos inimigos cabem. O resultado limita o tamanho das hordas de todas as fases.

### Etapa 1: o mundo reage
- Casa de 1 unidade, abismo, espeto, rio, raiz, rocha rachada, ponte e barril.
- Inimigos com peso, arremesso, queda e estados. Entram Rato, Escudeiro e Pavio curto.
- Recurso de dificuldade.

**Pronto quando:** numa sala de teste, o Rudeus joga um autômato no espeto e no buraco.

### Etapa 2: a magia da Mine
- Regras do círculo, sete formas, três gatilhos, oito glifos, seis fusões.
- Quatro botões, e a Mine controlada pelo jogo escolhendo entre as quatro.
- Tabela única de elemento sobre material.

**Pronto quando:** as magias de comparação dão o mesmo resultado do protótipo, e dá para congelar o rio, queimar raiz e soprar o Rudeus.

### Etapa 3: as máquinas do Rudeus
- Encaixe por face, física, Fornalha, 18 peças do arsenal, os dois bancos, piloto e carona.
- Quebra, pane, conserto e recolher.
- Relicário e as combinações com a magia. **Entra depois da etapa 2 porque depende dela.**

**Pronto quando:** os 15 projetos do arsenal vencem a mesma briga dos testes de lá.

### Etapa 4: menus, HUD e estoque
- Oficina e Grimório novos, com contagem de peças e abertura durante a luta.
- HUD nova, com arcos no chão e tempos num lugar só.
- Save novo, com o antigo guardado à parte. Projetos antigos não têm como ser convertidos.
- Comandos de controle.

**Pronto quando:** você monta, testa e luta sem ler nenhum texto na tela.

### Etapa 5: o prólogo inteiro
- As seis salas, com as mesmas falas, segredos e dois caminhos fechados.
- A fuga e a Caldeira em partes.
- Seletor de dificuldade e as correções da seção 2.
- O robô do protótipo vira teste automático, nas três dificuldades.

**Pronto quando:** você joga e aprova. **É a parada mais importante do plano.** Só depois disso o ramo substitui o jogo atual em `main`.

### Etapa 6: a vila
- Loja de cristais, blocos e peças fortes, paga em Fragmentos.
- Pátio de treino com hordas para testar projetos.
- Falas da vila que citam prisma, runa ou sucata são reescritas.

**Pronto quando:** dá para sair do prólogo, comprar algo e testar no pátio.

### Etapa 7: os quatro setores
Um por vez, cada um com 3 fases, chefe em partes e dois caminhos que pedem outro setor.

| Ordem [sugestão] | Setor | Por quê |
|---|---|---|
| 1 | Aquedutos | Reaproveita rio, gelo e a fuga |
| 2 | Fornalha | Lava é variação do rio. Fogo em cadeia já existe |
| 3 | Torres | Vento e abismo já existem. O chefe voador é o desafio |
| 4 | Catacumbas | A bola de pedra é o item mais novo |

Como o jogador escolhe a ordem, cada setor é testado como primeiro e como último.

**Pronto quando:** você aprova cada setor antes de eu começar o próximo.

### Etapa 8: Reator, Aurélia e fim
- Plataforma com quatro andares, cada um misturando dois setores.
- Aurélia pilotando, tecendo e com a cópia da sua máquina. Fim por conserto.

**Pronto quando:** a cópia funciona com qualquer projeto válido, não só com os prontos.

### Etapa 9: acabamento
- Equilíbrio nas três dificuldades, com gente jogando.
- Jogo a dois e controle físico, que nunca foram testados com gente.
- Desempenho de todas as fases e versão para Windows, com teste num Windows de verdade.
- Atualizar GDD e CAMPANHA.

## 7. Riscos

| Risco | O que fazer |
|---|---|
| Horda pesada demais para o notebook | Medido na etapa 0, antes de desenhar fases |
| A sensação mudar ao sair do navegador | Mesmos números, casos de comparação e você testando nas etapas 2, 3 e 5 |
| O ramo ficar longo sem nada jogável | Sala de teste a partir da etapa 1 |
| Mine controlada pelo jogo resolver o enigma sozinha | Regra do prólogo: ela só age no obstáculo quando você pede |
| Fases dos setores só existem em texto | Sala simples, sem arte, para você jogar antes de eu decorar |

## 8. Falta você decidir

Nada aqui impede as etapas 0 a 3. O número diz quando preciso da resposta.

1. **Grimório no meio da luta** abre pausando, como na seção 2? (etapa 4)
2. **Cura dos heróis** continua, em `H`? (etapa 4)
3. **Dicas da primeira vez:** ícone com a tecla, como no prólogo, ou tecla com nome, como na lista do `Q`? (etapa 4)
4. **Façanhas:** a explicação fica num quadro do Tico na vila, na pausa, ou saem? (etapa 6)
5. **Setores:** testo as salas novas direto no jogo, sem arte, ou você prefere um protótipo no navegador antes, como até aqui? Sugiro direto no jogo, porque as peças já vão existir. (etapa 7)
6. **Loja:** o que mais entra além de Cabeça e Repetidora? A sugestão atual é Ampliar, Acelerar e Eco. (etapa 6)
