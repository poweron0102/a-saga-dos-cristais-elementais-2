# A Saga dos Cristais Elementais 2

Jogo de ação e construção para uma ou duas pessoas. Rudeus, o artífice loiro, monta estruturas em blocos e protege a dupla. Mine, a tecelã de cabelo rosa, combina runas e energiza o que ele constrói. Numa única noite os cristais da cidade racharam, e os dois sobem até a Forja Velha, no alto da montanha, para descobrir por quê. O jogo usa Rust, Bevy 0.20, Avian 3D e Leafwing Input Manager.

A campanha vai do prólogo ao epílogo: um mapa contínuo de oito áreas com fuga e chefe, uma vila com oito moradores, quatro setores elementais com três fases e um chefe cada, e o Reator com a chefe final.

**O jogo está no meio de um redesenho.** O prólogo já usa as regras novas: mapa com altura, máquinas montadas peça a peça, magias em círculo e a HUD que some sozinha. A [história](docs/HISTORIA.md) também foi refeita, até o fim do prólogo. Depois dele vem a cidade nova: a dupla é recebida no portão, conta na taverna o que viu e faz três missões para os moradores. Ali a história para, numa tela de "continua", até o primeiro Veio existir. A vila e os quatro setores antigos, com as regras e as falas de antes, continuam no código, mas saíram do caminho de quem joga. O que falta está no [plano](docs/PLANO_REDESENHO.md).

## Rodar

Use uma toolchain Rust atualizada (`rustc >= 1.97.1`). No Ubuntu, Debian ou Zorin OS, instale as dependências do Bevy e o linker configurado para Linux x86-64.

```bash
sudo apt update
sudo apt install -y libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev clang mold
cargo run --release
```

Execute o comando na raiz do projeto. A primeira compilação pode levar mais de 15 minutos num notebook. **Para jogar, prefira `--release`.** Para programar, use `cargo run --features dev`, que compila mais rápido.

## Jogar o prólogo

**Novo jogo** pede a dificuldade (Leve, Normal ou Difícil, que dá para trocar na pausa) e conta a abertura. Segurar **Q**, ou o direcional para cima no controle, mostra os números e o botão de cada ação em cima dela. Os botões que aparecem são sempre os do aparelho em uso, com o desenho de cada marca: Xbox, PlayStation ou Nintendo.

A lista completa está em **Controles**, no menu principal, na pausa e nas opções: um desenho do controle ou do teclado, que acende conforme você aperta, com o que cada botão faz. Para sair dela com o controle, segure o botão de voltar.

Na tabela, os botões do controle são os do Xbox.

| Ação | Teclado e mouse | Controle |
|---|---|---|
| Andar e mirar | WASD e mouse | Alavancas. Sem mirar, o golpe e a magia procuram o alvo mais perto |
| Rudeus: martelo / escudo | Clique esquerdo / direito | RT / LT |
| Rudeus chama uma máquina | Segurar 1 a 4, mirar e soltar | Segurar RB, mirar e soltar. LB passa para a próxima |
| Girar / desistir, com a máquina na mira | R / clique direito | X / B |
| Mine: as quatro magias | Clique esquerdo, clique direito, E, R | RT, LT, RB, LB |
| Pedir ao parceiro (solo): com Rudeus, uma magia; com Mine, uma máquina | Z, X, C, V (com Shift, na própria máquina); segurar 1 a 4 | ← → escolhem, ↓ pede. A máquina se segura e solta |
| Esquiva. Com Rudeus, na hora em que o golpe chega, o escudo contra-ataca | Espaço | A |
| Subir e descer da máquina | E com Rudeus, C com Mine. Dentro dela, E desce | X |
| Recolher máquina | G | Segurar X, com Rudeus |
| Curar-se. Segurar cura o outro | H | B |
| Trocar de herói (solo) | F | Y |
| Oficina e Grimório, até no meio da luta | Tab | Select |
| Passar a fala | Enter | ↓ |
| Ver os botões e os números | Segurar Q | Segurar ↑ |
| Pausa | Esc | Start |

### No celular

O prólogo se joga com os dedos, na versão web aberta no celular. Os botões aparecem quando alguém toca na tela e somem quando se usa um controle ou o teclado: não há uma versão à parte.

| Ação | Toque |
|---|---|
| Andar | Polegar esquerdo, em qualquer lugar daquele lado da tela |
| Martelo, ou a primeira magia da Mine | Botão grande. Segurar repete |
| Lançar ou pedir uma magia | Tocar mira sozinho no alvo mais perto. Arrastar escolhe a direção, e soltar lança |
| Montar uma máquina | Arrastar o botão dela até o lugar e soltar. O outro polegar gira |
| Desistir da magia ou da máquina | Soltar em cima do X vermelho |
| Recolher uma máquina | Tocar no botão dela |
| Escudo, esquiva e cura | Os botões em volta do grande |
| Subir na máquina | Tocar no aviso em cima dela |
| Trocar de herói (solo) | Tocar no retrato menor |
| Ver nomes e números | Tocar no próprio retrato |
| Oficina e Grimório / pausa | Os botões no alto, à direita |

- **Oficina e Grimório.** Arraste a peça da esquerda até o lugar dela. Tocar numa peça já encaixada a escolhe, e **Virar** e **Tirar** valem para ela. Arrastar o fundo gira a bancada, e dois dedos aproximam.
- **Toque e controle a dois.** Um joga na tela e o outro com um controle bluetooth. Em **Quem é quem** cada um escolhe o herói com o próprio aparelho, e só aparecem na tela os botões de quem toca.

### Bom saber

- **No carro.** Sozinho e com a dupla a bordo, dirigir e lançar magia funciona igual com qualquer um dos dois: cliques, C e R no teclado, ou RT, LT, RB e LB no controle.
- **A dois.** Antes de começar, a tela **Quem é quem** diz qual aparelho joga com cada herói, e dá para trocar na pausa. Cada um só comanda o seu: no carro, quem joga com Rudeus dirige e quem joga com Mine lança. Se um controle desliga, o jogo pausa.
- **Oficina.** Com o mouse, escolha a peça na esquerda e clique numa face da máquina. Clique direito tira, R aponta, X liga o espelho, arrastar gira a vista. As peças são contadas: o que está numa máquina não está na outra.
- **Oficina e Grimório no controle.** Os botões são os mesmos nos dois. A alavanca esquerda leva o cursor para o lado que se aponta, e o direcional anda pelas peças. A encaixa, X tira (segurar limpa tudo), B larga a peça ou sai, Y vira, RT liga o espelho e LT desfaz. LB e RB trocam de projeto ou magia, a alavanca direita gira a vista, Select troca de aba e Start conclui. A dois, o menu é um só e os dois podem mexer.
- **Grimório.** A Mine fica no meio. A forma encosta nela, e os cristais encostam na forma. Dois cristais diferentes viram um terceiro elemento.
- **Mapa.** O prólogo é um mapa só, sem carregar nada entre as áreas: dá para voltar a pé e buscar o que ficou para trás, até a fuga.
- **Save.** Fica em `save/prologo.ron` e volta para o começo da área. Na cidade nada recomeça: fica tudo o que se ganhou, e a partida volta para a rua ou a sala em que parou. Começar um jogo novo guarda o anterior em `save/prologo.antigo.ron`, se ele já tinha chegado à cidade.

## Jogar da vila antiga em diante

Estas partes só abrem pelo laboratório, com `play 10`, até a cidade nova e os setores novos as substituírem.

- **Solo.** Alterne entre os heróis com F ou L3. A IA assume o parceiro: ela desvia, responde aos chefes, segura placas e se levanta sozinha depois de 12 s.
- **Cooperação local.** Com um controle conectado, Rudeus usa teclado e mouse e Mine usa o controle. Com dois controles, cada pessoa usa um.

Nos menus, use W/S, setas, direcional ou mouse. Confirme com Enter, Espaço ou A. No controle do Nintendo, quem confirma é o botão da direita, que lá é o A, e o de baixo volta.

| Ação | Teclado e mouse | Controle |
|---|---|---|
| Mover e mirar | WASD e setas ou mouse | Analógicos esquerdo e direito |
| Martelo / Projétil | J ou clique esquerdo | RT |
| Escudo / Área | K ou clique direito | LT |
| Implantar / Infusão, falar com moradores | E | RB |
| Esquiva | Espaço ou Shift esquerdo | A com Rudeus, LB com Mine |
| Cura. Segure para curar o aliado | Q | LB com Rudeus, direcional para cima com Mine |
| Reanimar por proximidade | Segurar C | Segurar R3 |
| Projeto de Rudeus | 1, 2, 3 | Direcional para esquerda, cima, direita |
| Girar holograma / desmontar estrutura na mira | R / H | Direcional para baixo / B |
| Fogo, Água, Terra, Ar | 1, 2, 3, 4 | A, B, X, Y |
| Trocar de herói (solo) | F | L3 |
| Oficina e Grimório, fora de combate | Tab | Select |
| Pausa, controles e opções | Esc ou F1 | Start |

**Ordens para a IA.** Z pede um ataque no ponto indicado, inclusive num totem. X pede construção ou proteção. V pede infusão ou apoio com balista. B chama o parceiro de volta. No controle, segure R3 e pressione RT, LT, RB ou o botão de esquiva.

**Afinidade.** Água vence Fogo, Fogo vence Ar, Ar vence Terra e Terra vence Água. A vantagem causa 1,5 vez o dano. Um elemento puro contra ele mesmo causa metade. Uma reação vale pela melhor das duas runas.

## Campanha

Só a primeira linha já é da história nova. Os outros nomes são os do jogo de hoje e podem mudar.

| Lugar | Fases | Chefe |
|---|---|---|
| Forja Velha, o prólogo | oito áreas num mapa só, com uma fuga de carro | A Caldeira |
| Fornalha Abissal, Fogo | Escadaria das Brasas, Câmara das Válvulas, Ponte dos Foles | Ignara, a Salamandra-Rainha |
| Aquedutos Submersos, Água | Cais Afogado, Salão das Comportas, Canal Invertido | Maré-Funda, o Leviatã |
| Catacumbas de Basalto, Terra | Galeria Rachada, Mina dos Ecos, Ossuário de Pedra | Bragão, o Colosso de Basalto |
| Torres do Ciclone, Ar | Pátio dos Moinhos, Ponte dos Ventos, Coroa da Tormenta | Zéfira, a Fênix da Tempestade |
| Reator do Grande Cristal | Convergência | Aurélia, a Arconte Prismática |

- **Setores em qualquer ordem.** Cada vitória devolve uma cor ao Grande Cristal, muda a vila e as falas, e libera uma peça para Rudeus e um glifo para Mine. O Reator abre com os quatro cristais.
- **Chefes.** Todos avisam no chão, em carmim, onde vão acertar. De tempos em tempos abrem uma janela com os ícones da runa que os atordoa. Com metade da vida, ganham um ataque combinado.
- **Vila.** Compre melhorias de Vida, Dano, Mana e Carga com Fragmentos, teste projetos nos bonecos e releia as Memórias encontradas nas fases.
- **Derrota.** A dupla volta ao último objetivo concluído. Fragmentos nunca se perdem.

## Oficina e Grimório da campanha

Tab abre a tela fora de combate. No solo, cada lado ocupa a tela inteira e G troca de aba. Em dupla, os dois aparecem juntos.

- **Oficina.** Clique num bloco da maquete 3D para encaixar a peça escolhida e use o botão direito para retirar. A barra mostra a Carga antes de encaixar. Um projeto com erro mostra o bloco culpado em vermelho e uma frase com o motivo. Ele vira rascunho e o campo usa a última versão válida.
- **Grimório.** Escolha a forma, o glifo e uma ou duas runas favoritas. Uma prévia animada mostra a magia final. A favorita é lançada quando nenhuma runa foi escolhida no combate.
- **Testar.** Na vila, T leva o projeto direto ao pátio de treino.

| Oficina | Mouse | Teclado | Controle |
|---|---|---|---|
| Mover / trocar camada | Apontar / roda | WASD / Q e E | Analógico / LT e RT |
| Escolher peça | Clique | 1 a 9 | LB e RB |
| Encaixar / retirar | Esquerdo / direito | Espaço / X ou Delete | A / X |
| Girar a vista | Arrastar o fundo | R | Y |
| Trocar projeto / carregar modelo pronto | Clique | P / M | Direcional esquerda e direita / cima |
| Desfazer | Botão | U ou Ctrl+Z | Direcional para baixo |
| Concluir | Botão | Enter | Start |

## Desempenho e opções

Na primeira execução o jogo mede a máquina e escolhe um dos cinco níveis: Mínimo, Baixo, Médio, Alto ou Ultra. No celular ele já começa no Baixo. Tudo pode ser ajustado em **Opções**, no menu ou na pausa, em quatro abas: idioma, de que marca são os botões do controle (automático, Xbox, PlayStation ou Nintendo), resolução do 3D (a interface continua nítida), sombras, antisserrilhado, brilho, partículas, luzes de magia, sincronia vertical, limite de quadros, tela cheia, contador de quadros, tremor, clarões e volumes.

Com o **Ajuste automático** ligado, a resolução do 3D baixa por conta própria quando o ritmo cai, por exemplo quando o notebook esquenta. Se ainda travar, reduza as **Sombras** e ponha a energia do sistema em modo de desempenho.

## Idiomas

O jogo está em português e inglês, do menu até o fim do prólogo. A vila e os setores, que ainda vão ser refeitos, continuam só em português. A primeira vez abre na língua do aparelho, e depois vale a que estiver em **Opções**.

## Arquivos salvos

Na web, ficam guardados no navegador. Fora dela, em `save/`, relativo à pasta de execução e fora do Git: `prologo.ron` (prólogo em andamento), `progresso.ron` (campanha), `loadout.ron` (projetos e Grimório) e `ajustes.ron` (opções). Apague um arquivo para voltar ao padrão dele.

## Desenvolvimento

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --features dev
cargo build --release
```

- **Testes.** Rodam sem janela. Os de campanha jogam cada fase do início ao fim. `cargo test --features dev -- --ignored --nocapture equilibrio` imprime a duração de ondas e chefes com os dois heróis no piloto automático.
- **Laboratório.** `CRISTAIS_LAB="play 10; wait 60; shot /tmp/a.png; bench 240" cargo run --features dev,lab` joga um roteiro sem janela, salva capturas e mede cada passe da GPU. Os comandos estão em [src/game/lab.rs](src/game/lab.rs). Com `CRISTAIS_LAB_LIVRE=1`, os quadros não esperam a placa de vídeo, e o `bench` mede como no jogo aberto. Ele nunca lê nem grava `save/`.
- **Outras telas no laboratório.** `CRISTAIS_LAB_SIZE=1800x810@2` desenha um celular de 900×405 com a tela duas vezes mais densa. `dedo 1 1482 590` encosta um dedo ali, em unidades da interface, repetir com outro lugar o arrasta, e `dedo 1 solta` o tira. `quem toque 0` joga a dois com o toque e o primeiro controle.
- **Prólogo no laboratório.** `prologo <área 1 a 8> [leve|normal|dificil] [robo] [dupla]` abre direto numa área, com o robô jogando se quiser. `filma ir <área> <x> <z>` leva a dupla a qualquer ponto do mapa, para ver uma emenda de perto. `filma ergue <área> <x> <z>` ergue a terra fofa dali, ou derruba a pedra em pé. `filma fala <nome>` toca uma conversa da tabela na hora, e `filma mirante <1 ou 2>` leva a dupla ao mirante do passo ou ao do fim, com a câmera já virando para o vale. `filma perto caldeira 11` e `filma fogo|beber|vapor|soco|investida|pulo|giro|mao` servem para filmar a Caldeira de perto.
- **Direto na cidade.** `CRISTAIS_CIDADE=1 cargo run --features dev,lab` abre o jogo no portão da cidade, sem mexer no save.
- **Cidade no laboratório.** `prologo cidade`, `prologo taverna`, `prologo oficina` ou `prologo porao` abre ali, com o que a dupla tem no fim do prólogo. Com `livre` no fim, a conversa de chegada já passou e as missões estão por pedir. `filma missoes <tico> <varga> <odete>` põe cada missão num ponto: 0 por pedir, 1 em andamento, 2 falta contar e 3 feita. `filma ir 21 <x> <z>` leva a dupla a qualquer ponto da cidade, e `filma perto dupla 92` a mostra inteira. `filma treino <1 a 5>` abre os alçapões do pátio, `filma cumpre <1 a 17>` cumpre um desafio com a faixa na tela, e `filma desafios 1 2 3` cumpre vários sem ela. `filma veios 1 2` solta o Veio do Fogo e o da Água (3 é Terra e 4 é Ar), e os bairros deles acendem. As plantas estão em [src/game/prologue/city/plans.rs](src/game/prologue/city/plans.rs), as construções em [src/game/prologue/view/town.rs](src/game/prologue/view/town.rs) e os interiores em [src/game/prologue/view/indoors.rs](src/game/prologue/view/indoors.rs). A cidade que se vê dos mirantes e no menu é essa mesma, reduzida: quem mexe nela não precisa refazer a vista.
- **Robô do prólogo.** `cargo test --features dev bot::tests` joga o mapa inteiro do começo ao fim nas três dificuldades. Com `-- --ignored outras_sortes`, joga mais 80 partidas com sortes diferentes, para achar quem trava no caminho.
- **Mapa gigante.** `CRISTAIS_BENCH=5 cargo run --release` abre o jogo num campo aberto com o prólogo inteiro repetido cinco vezes, sem mexer no save. No laboratório, `prologo bench 5` abre o mesmo mapa e `filma passeio 20` leva a dupla por ele a 20 blocos por segundo, para o `bench` medir o cenário entrando e saindo da memória. O mapa está em [src/game/prologue/bench.rs](src/game/prologue/bench.rs).
- **Protótipo de relevo.** `CRISTAIS_MAPA=1 cargo run --features lab` abre um mapa com altura para andar. Veja a [proposta](prototipos/relevo/PROPOSTA.md).
- **Menus e botões.** `python3 tools/menus.py` refaz as peças dos menus em `assets/ui/menu`, e `python3 tools/controles.py`, os controles e a folha de botões em `assets/ui/controles` (precisam de Pillow e do Rsvg, que o Ubuntu já traz). Um texto do jogo cita um botão com `{E|RB}`: antes da barra o do teclado, depois o do controle, que sai com o desenho da marca certa.
- **Figurantes.** `python3 tools/figurantes.py` refaz `assets/data/figurantes.ron`, com a roupa e as cores de cada um, a partir de `prototipos/blender/figurantes/`. Quem mora onde e o que diz está em [src/game/prologue/folk.rs](src/game/prologue/folk.rs), e as missões, em [src/game/prologue/city/story.rs](src/game/prologue/city/story.rs).
- **Estandartes.** `python3 tools/estandartes.py` costura os brasões de `prototipos/estandartes/` (feitos no Nano Banana Pro) e os põe na tira `assets/textures/superficies.png`, dois por camada.
- **Quadro de desafios.** `python3 tools/quadro.py` recorta os desenhos de `prototipos/quadro/` (também do Nano Banana Pro) e pinta a face do quadro do pátio, na última camada da mesma tira. O que cada desafio pede e paga está em [src/game/prologue/feats.rs](src/game/prologue/feats.rs), quando ele acontece, em [src/game/rules/feats.rs](src/game/rules/feats.rs), e os treinos, em [src/game/prologue/city/yard.rs](src/game/prologue/city/yard.rs).
- **Sons.** `python3 tools/sons.py` sintetiza de novo a trilha e os efeitos (precisa de numpy e ffmpeg).

### Textos e idiomas

Até o fim do prólogo, nenhum texto fica no código. Cada língua é uma tabela em [assets/idiomas](assets/idiomas), com duas partes: `textos`, que são os menus, a HUD, as peças e as magias, e `falas`, que são as conversas do roteiro.

- **Mudar um texto.** Edite a frase em cada tabela. Não precisa mexer em Rust.
- **Texto novo.** Ponha a chave em todas as tabelas e peça com `t!("menu.sair")`. Se a frase tem um lugar a preencher, `t!("quem.controle", n = 2)` preenche o `{n}`.
- **Conversa nova.** Ponha as falas na tabela e chame pelo nome no [roteiro](src/game/prologue/script.rs): `cx.say("chegada")`. Cada fala diz quem fala, o rosto e o gesto: `R grito/apontar: ...`.
- **Língua nova.** Copie `pt.ron` com outro nome, traduza, e acrescente a linha dela em `FILES`, no começo de [src/game/lang.rs](src/game/lang.rs). Ela já aparece nas Opções. As fontes cobrem o alfabeto latino; outra escrita pede outra fonte.
- **Vozes.** As gravações ficam em `assets/vozes/<língua>/`, feitas na ElevenLabs por [tools/dublagem.py](tools/dublagem.py) a partir da mesma tabela: o rosto da fala vira o tom da voz. Mudou um texto, rode `uv run --with numpy tools/dublagem.py --lingua pt`, que só refaz o que mudou; `--ver` mostra o custo antes e `--refazer chegada-0` pede outra tentativa. Fala sem gravação sai só no texto. `cargo test --features dev,lab voice` acha gravação de texto antigo.
- **Conferir.** `cargo test --features dev,lab lang` lista o que falta traduzir, o que sobra, chave repetida e fala com rosto ou gesto que não existe. Enquanto uma tabela está incompleta, o que falta sai em português.
- **Ver na tela.** No laboratório, `idioma en` troca a língua na hora.

### Versão web

```bash
rustup target add wasm32-unknown-unknown
python3 tools/web.py <pasta do index.html que abre o jogo>
```

O script compila com o perfil `web`, que troca um pouco de velocidade por um programa menor, encolhe as texturas dos heróis e copia tudo para a pasta da página, que fica no repositório do currículo. Ele precisa do `wasm-bindgen` na versão do `Cargo.lock`, do `wasm-opt` e do Pillow. É o mesmo programa em todo lugar: só mudam onde o progresso fica guardado e o botão de sair.

A lógica em [src/game](src/game) roda em passos de 60 Hz e não conhece modelos, telas nem sons. As regras novas ficam em [src/game/rules](src/game/rules), o roteiro e o mapa do prólogo em [src/game/prologue](src/game/prologue), e a tela dele em [src/game/prologue/view](src/game/prologue/view). Veja a [história](docs/HISTORIA.md), as [regras](docs/REGRAS.md), o [plano](docs/PLANO_REDESENHO.md) e a [arquitetura](docs/MVP_ARCHITECTURE.md). As fontes Gelasio e Space Grotesk acompanham a [licença SIL OFL](assets/fonts/OFL.txt).

Fica para depois: jogar a dois pela internet.
