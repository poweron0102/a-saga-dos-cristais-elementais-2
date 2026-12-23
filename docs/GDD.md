# A Saga dos Cristais Elementais 2 — Game Design Document (GDD)

> **Stack:** Rust + Bevy 0.20  
> **Status:** campanha completa jogável, do prólogo ao epílogo. Fases, chefes, vila e recompensas estão em [CAMPANHA.md](CAMPANHA.md)

---

## 1. Visão Geral e High Concept

**A Saga dos Cristais Elementais 2** é um **Action-Adventure Dungeon Crawler 3D isométrico estilizado (low-poly)** focado em cooperação assimétrica entre dois protagonistas: **Rudeus** (o Artífice/Construtor) e **Mine** (a Tecelã de Runas/Maga).

Enquanto **Mine** combina runas elementais em tempo real e personaliza feitiços no seu Grimório (inspirado em *Magicka* e *Ars Nouveau*), **Rudeus** monta livremente suas próprias torretas e estruturas em bloquinhos (inspirado em um *Robocraft* estático) usando peças desbloqueadas por Blueprints, implantando seus projetos em arenas, puzzles e lutas contra bosses.

### Pilares de Design
- **Aventura e Dungeons em primeiro lugar:** exploração, puzzles cooperativos, arenas de combate e bosses memoráveis (referências: *Death's Door* e *Minecraft Dungeons*). Sem defesa passiva de vila.
- **Simetria de Customização:** ambos constroem seu próprio arsenal — Mine monta magias com Glifos; Rudeus monta estruturas em blocos com Blueprints.
- **Sinergia Ativa na Mesma Tela:** câmera 3D isométrica compartilhada (sem tela dividida durante o gameplay), incentivando combos diretos entre construções e elementos.
- **Acessível em qualquer configuração:** jogável em **Solo (1 jogador + IA com troca livre)**, **Co-op Local (2 jogadores no mesmo PC)** e **Co-op Online (Host/Client)**.

---

## 2. Mundo, Lore e Protagonistas

### Cenário — Fantasia Arcanopunk
A aventura se passa na **Cidadela-Forja**, uma metrópole construída sobre quatro grandes **Veios de Cristais Elementais** (Fogo, Água, Terra e Ar). Historicamente, a cidadela é dividida entre duas guildas rivais:
- **Ordem dos Artífices:** mestres das engrenagens, forjas, vapor e engenharia de precisão.
- **Conclave das Runas:** guardiões dos grimórios, da tecelagem elemental e dos rituais cristalinos.

Quando os quatro Veios Elementais entram em colapso simultâneo, os autômatos antigos enlouquecem e Guardiões ancestrais despertam nas profundezas. Forçados a deixar a rivalidade de lado, dois jovens prodígios de cada lado precisam descer juntos pelos setores da cidadela para estabilizar os Cristais.

### Os Protagonistas
- **Rudeus (O Artífice):** loiro de óculos de artífice, guerreiro de vanguarda e engenheiro tático. Empunha martelo pesado e escudo, coleta sucata em combate e projeta construções modulares movidas a **Carga**.
- **Mine (A Tecelã de Runas):** conjuradora de cabelo rosa, ágil e versátil. Combina runas elementais em tempo real para criar reações explosivas, controlar o terreno, resolver puzzles e potencializar as criações de Rudeus.

---

## 3. Mecânicas Principais

### 3.1 Rudeus — Combate e Construção Modular (*Robocraft* Estático)

#### Combate Direto
- **Martelo:** ataques corpo a corpo pesados que geram **Sucata** ao atingir inimigos e quebrar objetos do cenário. Também serve para **reparar blocos danificados** e **acelerar a montagem** de estruturas recém-implantadas.
- **Escudo / Parry:** bloqueio direcional com janela de aparar.
- **Dash de Impacto:** esquiva rápida para reposicionamento.

#### Construção em Bloquinhos (Oficina → Combate)
Para unir liberdade criativa com combate ágil, o fluxo é dividido em dois momentos:
1. **Na Oficina (fora de combate):** Rudeus monta livremente projetos em um **grid 3D de bloquinhos** e salva em **slots de acesso rápido** (ex.: 2 a 3 projetos prontos).
2. **Na Dungeon (em combate ou puzzles):** seleciona o slot, posiciona o holograma no chão (rotacionável em 90°) e implanta o projeto pronto com 1 botão.

#### Regras do Grid e Progressão
- **Evolução do tamanho do grid:**
  - **`1×2×1` (Tutorial — 2 blocos de altura):** base obrigatória com o **Núcleo (*Core*)** e 1 espaço no topo onde Rudeus encaixa ou uma **Mini-Balista** (torreta básica) ou um **Cristal / Prisma Condutor** para interagir diretamente com as magias da Mine.
  - **`3×3×3` (Fim do tutorial / início da campanha):** libera barricadas blindadas, torres com proteção frontal, prismas elevados e molas.
  - **`5×5×5` (Meio/Fim da campanha):** fortalezas compactas com blindagem em camadas, condutores elementais, múltiplas armas, base giratória e suporte.
- **Bloco Núcleo (*Core*):** toda construção exige exatamente 1 Core. Se o Core for destruído, toda a estrutura colapsa — incentivando blindar o Core de forma inteligente.
- **Destruição localizada por bloco:** inimigos danificam primeiro os blocos atingidos. A blindagem frontal pode ser destruída enquanto as armas protegidas atrás continuam operando.

#### Balanceamento: Recurso **Carga** (Teto Global em Campo)
- Cada peça encaixada tem um custo de **Carga** (ex.: bloco de ferro = `1 Carga`, mini-balista = `5 Carga`, cristal/prisma = `3 Carga`).
- Rudeus possui um **teto global de Carga ativa em campo** (que aumenta ao longo da campanha).
- Isso permite escolher taticamente entre **várias estruturas pequenas** espalhadas pela arena (ex.: 2 prismas + 1 mola) ou **uma fortaleza pesada** concentrada.
- Implantar uma nova estrutura além do teto desmonta automaticamente a mais antiga (devolvendo parte da sucata).
- Estruturas maiores também custam mais **Sucata** e levam ligeiramente mais tempo para finalizar a montagem.

#### Categorias de Peças (Desbloqueadas por Blueprints)
- **Chassi & Blindagem:** `Núcleo (Core)`, `Bloco de Madeira / Ferro / Aço Arcano`, `Rampa / Meia-Parede`, `Bloco Condutor` (propaga energia/elementos entre blocos conectados).
- **Armas & Ação:** `Mini-Balista` (tiro rápido), `Canhão / Morteiro` (área), `Lança-Chamas` (curto alcance), `Bobina Repulsora` (empurrão em área), `Bloco de Mola` (impulso para inimigos ou aliados).
- **Sinergia Elemental:** `Prisma Refrator` (redireciona/multiplica feitiços da Mine), `Receptor Elemental` (absorve um elemento da Mine e infunde armas conectadas), `Base Giratória` (rotaciona 360° tudo acima dela).
- **Suporte:** `Escudo de Campo`, `Vaporizador Curativo` (aura/pulsos de cura para aliados próximos), `Reciclador de Sucata`.

---

### 3.2 Mine — Tecelagem de Runas (*Magicka* + *Ars Nouveau*)

#### Combinação em Tempo Real
Mine possui acesso às **4 Runas Elementais** (**Fogo, Água, Terra, Ar**). Em combate, ela enfileira **1 ou 2 runas** e dispara usando **3 Formas de Lançamento**:
1. **Projétil / Feixe:** disparo direcionado (ótimo para precisão, chefes e ativar Prismas).
2. **Área / Nova:** efeito de terreno ao redor ou no ponto alvo.
3. **Infusão:** encanta o martelo/escudo de Rudeus, aplica proteção ou **energiza blocos/estruturas** dele.

#### Reações Elementais (Combinação de 2 Runas)
| Combinação | Reação | Efeito Principal |
|---|---|---|
| Fogo + Água | **Vapor** | Nuvem densa que reduz precisão inimiga + dano contínuo |
| Fogo + Terra | **Magma** | Poça lenta de alto dano que derrete armaduras |
| Fogo + Ar | **Explosão** | Impacto instantâneo em área + forte empurrão |
| Água + Ar | **Gelo** | Congela inimigos / cria travessias e trava mecanismos |
| Água + Terra | **Lama / Raízes** | Imobiliza inimigos pesados no lugar |
| Terra + Ar | **Estilhaços** | Perfura escudos e atravessa múltiplos alvos |

#### Progressão: Grimório (*Ars Nouveau*)
Ao explorar as dungeons, Mine desbloqueia **Glifos Modificadores** (*Ricochete, Dividir, Atravessar, Atrasar, Eco, Ampliar*) que podem ser encaixados nas suas 3 formas base no Grimório, alterando o comportamento dos seus feitiços (ex.: Projétil com *Ricochete*, Área com *Ampliar*, Infusão com *Eco*).

---

### 3.3 Sinergia Ativa (Combate e Puzzles)
- **Torreta Elemental:** Mine aplica *Infusão* em um *Receptor Elemental* (ou diretamente na torreta básica) → as armas conectadas passam a disparar tiros daquele elemento/reação.
- **Rede de Prismas:** Rudeus posiciona estruturas com *Prismas Refratores* → Mine dispara um feixe que rebate, se divide ou acerta alvos protegidos/trancas simultâneas em puzzles.
- **Martelo Infundido:** Mine infunde *Magma* ou *Explosão* no martelo de Rudeus para liberar golpes carregados elementais.
- **Cobertura Resfriada:** Rudeus ergue uma parede de blocos contra rajadas de fogo de um boss enquanto Mine aplica *Água* para impedir que a blindagem derreta.

---

### 3.4 Tela Dividida de Configuração (Oficina | Grimório)
- Pode ser aberta **em qualquer lugar fora de combate** (bloqueada apenas enquanto houver inimigos engajados na arena).
- A tela se divide em duas metades independentes para que ambos configurem suas builds ao mesmo tempo no co-op local:
  - **Esquerda — Oficina de Rudeus:** preview 3D rotacionável do grid atual (`1×2×1` / `3×3×3` / `5×5×5`), seletor de slots de projeto, paleta de peças desbloqueadas e resumo de **Carga**, **Sucata** e **Vida Total**.
  - **Direita — Grimório de Mine:** encaixe de Glifos Modificadores nas formas de lançamento, receitas favoritas e guia rápido das reações elementais.
- No **Co-op**, cada lado tem um botão independente de **"Pronto"**. No **Solo**, o jogador alterna livremente entre as duas metades.

---

### 3.5 Sobrevivência, Estado Abatido e Cura
- **Estado Abatido (Revive):** ao chegar a 0 de vida, o personagem cai temporariamente. O parceiro pode se aproximar e reanimá-lo; o personagem retorna ao combate com **10% de vida**.
- **Cura Recarregável (estilo *Minecraft Dungeons*):** ambos possuem um botão dedicado de cura com recarga por tempo (cooldown visível no HUD).
  - **Uso próprio:** toque rápido recupera uma fatia da própria vida.
  - **Uso altruísta:** segurar o botão (ou acionar voltado/próximo ao parceiro) **gasta a própria carga de cura no aliado** — essencial para salvar quem acabou de reviver com 10% de HP.
  - **Identidades distintas:**
    - **Mine:** *Encantamento de Restauração* (efeito arcano luminoso).
    - **Rudeus:** *Injetor de Vapor* (dispositivo mecânico-alquímico).
- **Cura adicional de classe:** Rudeus pode embutir o bloco *Vaporizador Curativo* nas suas construções (gastando Carga); Mine pode desbloquear/combinar feitiços extras de suporte/regeneração no Grimório.

---

## 4. Estrutura da Campanha (Visão Completa)

1. **Tutorial — Antecâmara da Forja:** apresenta os dois protagonistas, combate básico, curas, primeiras runas, a interação obrigatória entre magia e construção no grid `1×2×1` e a evolução para `3×3×3`, encerrando com o mini-boss *Autômato Caldeira*.
2. **Hub — Cidadela-Forja:** área segura onde ficam a Ordem dos Artífices e o Conclave das Runas, bonecos de treino para testar torretas/feitiços e acesso aos 4 setores.
3. **4 Dungeons Elementais:**
   - **Fornalha Abissal (Fogo):** caldeiras, plataformas sobre magma, válvulas de pressão, autômatos superaquecidos.
   - **Aquedutos Submersos (Água):** comportas, turbinas hidráulicas, correntezas, áreas congeláveis.
   - **Catacumbas de Basalto (Terra):** minas de cristal, pilares destrutíveis, golens de rocha.
   - **Torres do Ciclone (Ar):** moinhos suspensos, pontes aéreas, correntes de vento e bobinas.
4. **Ato Final — Reator do Grande Cristal:** clímax onde os quatro elementos convergem e testam todas as sinergias aprendidas.

---

## 5. Modos de Jogo, Câmera e Controles

### Câmera Compartilhada
- Câmera **3D isométrica estilizada** (projeção ortográfica ou perspectiva de FOV reduzido) acompanhando o ponto médio entre Rudeus e Mine.
- Zoom dinâmico suave conforme a dupla se afasta e limite de distância confortável para manter ambos sempre visíveis (sem tela dividida em gameplay).
- Transparência suave (*fade/dither*) automática caso um personagem passe atrás de uma construção ou parede alta.

### Modos Suportados e Arquitetura de Input
Para evitar retrabalho entre modos, ambos os personagens são controlados pela mesma abstração de intenção (`PlayerIntent`), alimentada por três fontes intercambiáveis:
- **Solo (1P + IA):** o jogador controla um personagem e alterna entre Rudeus e Mine com **1 botão**, podendo enviar **4 pings táticos** para a IA (*Combar aqui*, *Construir/Proteger*, *Infundir*, *Seguir*).
- **Co-op Local:** 2 jogadores no mesmo PC (Teclado+Mouse + Gamepad, ou 2 Gamepads).
- **Co-op Online:** 1 Host autoritativo + 1 Cliente (projetos de blocos serializados como grid compacto).

### Mapeamento Inicial de Controles (Referência)
| Ação | Rudeus (Gamepad / Teclado+Mouse) | Mine (Gamepad / Teclado+Mouse) |
|---|---|---|
| Mover | Analógico Esq. / `WASD` | Analógico Esq. / `WASD` |
| Mirar | Analógico Dir. / Setas ou mouse | Analógico Dir. / Setas ou mouse |
| Ação Principal | `RT` ou `X` / `J` ou clique esq. (Martelo) | `RT` / `J` ou clique esq. (Lançar Projétil) |
| Ação Secundária | `LT` / `K` ou clique dir. (Escudo / Parry) | `LT` / `K` ou clique dir. (Lançar Área) |
| Habilidade Especial | `RB` / `E` (Implantar Projeto) | `RB` / `E` (Lançar Infusão) |
| Selecionar / Runas | `D-Pad` / `1-3` (Trocar Slot de Projeto) | `A / B / X / Y` ou `1-4` (Enfileirar Runas: Fogo, Água, Terra, Ar) |
| Dash / Esquiva | `A` / `Espaço` ou `Shift esq.` | `LB` / `Espaço` ou `Shift esq.` |
| Cura (Toque: si / Segurar: aliado) | `LB` / `Q` (*Injetor de Vapor*) | `D-Pad Cima` / `Q` (*Encantamento de Restauração*) |
| Oficina / Grimório (fora de combate) | `Select/View` / `Tab` | `Select/View` / `Tab` |
| Pausar e consultar comandos | `Start` / `Esc` ou `F1` | `Start` / `Esc` ou `F1` |
| Trocar Personagem (Solo) | `L3` / `F` | `L3` / `F` |

*(Os atalhos exatos de Teclado+Mouse e Gamepad serão refinados com testes práticos no protótipo.)*

---

## 6. Escopo do MVP — Tutorial Jogável

O primeiro grande marco jogável é um **MVP completo do Tutorial (~5 a 10 minutos)**, focado exclusivamente nas **magias básicas**, **torretas básicas (`1×2×1` → `3×3×3`)** e na validação da diversão cooperativa em **Solo (+ IA básica)** e **Co-op Local**.

### Conteúdo Fechado do MVP
- **Personagens:** Rudeus e Mine jogáveis em 3D isométrico (modelos low-poly / primitivas estilizadas com ótima leitura visual).
- **Peças de Rudeus (Blueprints do Tutorial):**
  1. `Núcleo (Core)` — base obrigatória (posição inferior no `1×2×1`).
  2. `Mini-Balista` — arma de disparo contínuo para encaixar no topo/chassi (`5 Carga`).
  3. `Cristal / Prisma Condutor` — peça-chave de sinergia para encaixar no topo/chassi; redireciona, divide ou energiza feitiços da Mine (`3 Carga`).
  4. `Bloco de Ferro` — blindagem básica desbloqueada junto com o `3×3×3` (`1 Carga`).
  5. `Vaporizador Curativo` — bloco de suporte/cura em área (`4 Carga`, desbloqueado antes do encontro final ou como recompensa do tutorial).
- **Magias de Mine (Básico do Tutorial):**
  - 4 Runas base (`Fogo`, `Água`, `Terra`, `Ar`) com efeitos puros + reações elementais (`Vapor`, `Magma`, `Explosão`, `Gelo`, `Lama/Raiz`, `Estilhaços`).
  - 3 Formas base (`Projétil`, `Área`, `Infusão`).
  - 2 Glifos Modificadores iniciais no Grimório (`Ricochete` e `Ampliar`).
- **Curas e Revive:** Estado Abatido com revive em **10% de vida** + *Injetor de Vapor* (Rudeus) e *Encantamento de Restauração* (Mine) com cooldown e opção de curar o aliado.
- **Tela Dividida (Oficina | Grimório):** funcional fora de combate para alternar a peça superior do `1×2×1`, evoluir para o `3×3×3` e equipar os glifos da Mine.
- **HUD Essencial do MVP:** vida + estado Abatido + recarga da cura (ambos); **Carga** (`usada / máxima`) + Sucata + slot ativo (Rudeus); fila de runas ativas + Mana (Mine); aviso sutil quando em combate bloqueia a Oficina/Grimório.

### Fluxo das 4 Salas do Tutorial
1. **Sala 1 — Combate Básico e Sobrevivência:** movimentação na câmera compartilhada, martelo/escudo/dash de Rudeus, runas individuais de Mine, encontro leve com 2–3 autômatos básicos e prática das curas (*Injetor de Vapor* / *Encantamento de Restauração*, em si mesmo e no aliado).
2. **Sala 2 — Grid `1×2×1` e Interação Obrigatória com a Magia de Mine:**
   - Rudeus desbloqueia a **Oficina (`1×2×1`)** com `Núcleo` na base e aprende a encaixar no topo a `Mini-Balista` **ou** o `Cristal / Prisma Condutor`.
   - **Passo obrigatório de sinergia:** o tutorial ensina explicitamente as duas interações fundamentais:
     1. Rudeus implanta um `1×2×1` com `Cristal / Prisma` no topo → Mine dispara um feitiço nele para redirecionar/dividir o disparo e ativar dois cristais-tranca que abrem a passagem.
     2. Em um breve combate na sala, Rudeus implanta o `1×2×1` com `Mini-Balista` → Mine aplica **Infusão** (ou combinação de 2 runas) para energizar a torreta com dano elemental.
3. **Sala 3 — Evolução para `3×3×3`, Tela Dividida e Puzzle Cooperativo:** a dupla coleta um baú que libera o **grid `3×3×3`**, o `Bloco de Ferro` (blindagem) e os glifos iniciais (`Ricochete` / `Ampliar`). Eles abrem a **Tela Dividida (Oficina | Grimório)** fora de combate ao mesmo tempo, montam uma estrutura `3×3×3` (ex.: blindagem na frente + Mini-Balista/Cristal) e superam uma sala mista de puzzle + emboscada.
4. **Sala 4 — Mini-Boss: Autômato Caldeira:** arena fechada contra um autômato arcanopunk de forja com 3 padrões bem telegrafados:
   - *Investida de Pistão:* corrida em linha reta telegrafada no chão (testa esquiva, blindagem frontal e posicionamento).
   - *Rajada de Calor:* cone de fogo frontal (testa cobertura com blocos e resfriamento/reação com Água).
   - *Superaquecimento (Janela de Sinergia):* o boss abre a caldeira central; atingir com **Água / Gelo** (diretamente ou via **Cristal / Prisma** / torreta infundida) causa choque térmico e o atordoa, abrindo janela de alto dano — além de colocar à prova o gerenciamento de **Carga**, o revive com **10% de vida** e a cura altruísta.

### Explicitamente Fora do MVP (Próximas Fases)
Já entregues na campanha: vila da Cidadela-Forja, quatro setores, Reator, Morteiro, Escudo de Campo, Aço Arcano e Bobina.

Continuam pendentes:
- Multiplayer Online (Host/Client) — *mas a separação `PlayerIntent` → Simulação já nasce preparada no código*.
- Expansão para grid `5×5×5`, Base Giratória e Mola.
- Trilha sonora orquestral. A atual é sintetizada por `tools/sons.py`.
