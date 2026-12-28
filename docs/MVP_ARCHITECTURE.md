# A Saga dos Cristais Elementais 2 — Arquitetura Técnica

> **Stack:** Rust (edition 2024) + Bevy 0.20  
> **Regras do jogo:** [REGRAS.md](./REGRAS.md)  
> **História:** [HISTORIA.md](./HISTORIA.md)  
> **Escopo:** nasceu para o MVP do tutorial e hoje cobre a vila e os setores. As seções 4 a 7 e 10 descrevem a base do MVP, que continua valendo ali. O prólogo tem código próprio, descrito no [plano](./PLANO_REDESENHO.md).

---

## 1. Dependências e Plugins Escolhidos (Compatíveis com Bevy 0.20)

Para acelerar o desenvolvimento do MVP sem reinventar sistemas complexos, a arquitetura adota crates maduras e compatíveis com **Bevy 0.20**:

| Crate | Versão alvo | Papel na Arquitetura |
|---|---|---|
| `bevy` | `0.20` | Engine ECS, renderização 3D, UI, estados e áudio |
| `avian3d` | `0.8` | Física 3D nativa em ECS: colisões, `CollisionLayers`, sensores de sala/puzzle, `SpatialQuery` (raycasts para feixes de Prisma, linha de visão de torretas e posicionamento no chão) |
| `leafwing-input-manager` | `0.22` | Mapeamento ergonômico de ações para Teclado+Mouse e múltiplos Gamepads (Solo e Co-op Local) |
| `serde` | `1` (`derive`) | Serialização de blueprints de blocos, presets do Grimório e dados de fase |
| `ron` | `0.12` | Formato legível para salvar/carregar projetos da Oficina, configurações do Grimório e dados das salas do Tutorial |

> As dependências estão em [Cargo.toml](../Cargo.toml). Os controles e o fluxo jogável estão no [README](../README.md).

---

## 2. Estrutura de Módulos e Plugins (`src/game/`)

`SimulationPlugin` reúne as regras (combate, blocos, magia, fases, chefes, IA) e roda nos testes com `MinimalPlugins`. `GamePlugin` acrescenta câmera, modelos, telas e som. A simulação não conhece nenhum deles.

```text
src/
├── main.rs                # Janela, plugins do Bevy, taxa de quadros e laboratório opcional
└── game/
    ├── mod.rs             # GameState, PlayState, SimulationPlugin e GamePlugin
    ├── intent.rs          # PlayerIntent, ações do leafwing, ControlMode, ordens e assistências
    ├── maps.rs            # Terrain: células, navegação, marcas do mapa
    ├── combat.rs          # Projéteis, áreas, afinidade, totens, prismas, estado dos inimigos
    ├── hazards.rs         # Strike: todo golpe com aviso no chão, de inimigos e aliados
    ├── enemies.rs         # Cinco tipos de inimigo, chegada, escolha de alvo
    ├── bosses.rs          # Cinco chefes: ciclo de ataques, janela de sinergia, segunda fase
    ├── tutorial.rs        # Run: sala atual, passos, derrota e as quatro salas do prólogo
    ├── campaign/
    │   ├── mod.rs         # Progress, Sector, Upgrade e gravação automática
    │   ├── stages.rs      # Mapas e passos das 13 fases, arenas e vila, em dados
    │   ├── director.rs    # Executa os passos: ondas, placas, trancas, chefes, pontos de retorno
    │   ├── terrain.rs     # Gêiseres, gelo, rochas, estalactites, rajadas, portões
    │   ├── village.rs     # Moradores, portais, bonecos de treino
    │   └── script.rs      # Falas, cenas e Memórias
    ├── constructs/        # grid.rs (matriz, validação, catálogo de peças) e blocos em campo
    ├── magic/             # Runas, reações, formas e glifos
    ├── heroes/            # Atributos, sobrevivência e companion_ai.rs
    ├── persistence.rs     # Projetos, rascunhos e Grimório em RON
    ├── settings.rs        # Opções e predefinições gráficas
    ├── display.rs         # Tela, limite de quadros e medição da primeira execução
    ├── camera.rs          # Câmera, enquadramento de cenas e chefes, qualidade de imagem
    ├── sound.rs           # Trilha com transições e efeitos
    ├── lab.rs             # Capturas e medições sem janela (feature `lab`)
    ├── tests.rs           # Testes de integração do prólogo e da campanha
    ├── ui/                # menu, options, hud, config (Oficina e Grimório), panels, story
    └── visuals/           # art (malhas), surfaces e gloss.wesl (material), foes, creatures,
                           # dungeon, village, props, motion, effects
```

---

## 3. Estados de Jogo e Schedules

### Máquina de Estados
```text
GameState
├── MainMenu
└── Playing
    └── PlayState (SubStates)
        ├── Exploring          # Fora de combate: permite abrir Oficina | Grimório
        ├── InCombat           # Arena engajada: bloqueia Oficina | Grimório
        ├── ConfigMenu         # Oficina | Grimório (pausa a simulação)
        ├── Scene              # Cena ou diálogo
        ├── Panel              # Loja, portal, Reator e créditos
        ├── Paused             # Pausa manual, inclusive em combate
        ├── Defeat             # Voltar ao último objetivo ou à vila
        └── TutorialComplete   # Encerramento da fase
```

Só `Exploring` e `InCombat` avançam a simulação. O passo fixo segue a ordem `Tick::{Intents, Heroes, Builds, Enemies, Impacts, Progress}`.

### Separação de Schedules
- **`PreUpdate`** converte os comandos do Leafwing em `PlayerIntent` antes do passo fixo. Ataque, defesa, especial e esquiva aceitam toques até 150 ms antes do fim da recarga.
- **`FixedUpdate` (60 Hz):** movimentação, física (`avian3d`), ataques corpo a corpo, projéteis, cooldowns de cura/skills, IA do parceiro, lógica da Mini-Balista, padrões do *Autômato Caldeira* e transições de sala.
- **`Update`:** câmera compartilhada, animações visuais/partículas, preview 3D da Oficina e UI.

---

## 4. Input Desacoplado (`PlayerIntent`) e Modos de Jogo

Nenhum sistema de gameplay lê teclado ou controle diretamente. Todos consomem o componente **`PlayerIntent`** anexado a Rudeus e Mine:

```rust
#[derive(Component, Default, Debug, Clone)]
pub struct PlayerIntent {
    pub move_axis: Vec2,
    pub aim_dir: Vec2,
    pub primary_action: bool,       // Rudeus: Martelo | Mine: Projétil
    pub secondary_action: bool,     // Rudeus: Escudo  | Mine: Área
    pub special_action: bool,       // Rudeus: Deploy  | Mine: Infusão
    pub dash: bool,
    pub heal_self: bool,            // Toque rápido
    pub heal_ally: bool,            // Segurar botão (cura altruísta)
    pub rune_or_slot: Option<u8>,   // Rudeus: Slot 0..2 | Mine: Runa 0..3
    pub rotate_preview: i8,         // Rotação 90° do holograma de deploy
    pub ping: Option<TacticalPing>, // Modo Solo (4 pings para IA)
}
```

### Provedores Intercambiáveis
1. **Solo (`ControlMode::Solo { active: HeroId }`):** `leafwing-input-manager` preenche o `PlayerIntent` do herói ativo; `companion_ai` preenche o do parceiro. Trocar de personagem (`F` / `L3`) apenas alterna `active`.
2. **Co-op Local (`ControlMode::LocalCoop`):** cada herói possui seu próprio `InputMap` (ex.: Teclado+Mouse para P1 e Gamepad para P2, ou 2 Gamepads).
3. **Co-op Online (pós-MVP):** o cliente envia apenas o `PlayerIntent` e comandos de edição de blueprint para o Host autoritativo — sem reescrever a simulação.

---

## 5. Modelo de Dados das Construções (*Robocraft* Estático)

### Matriz 3D Densa (`ConstructGrid`)
Como o grid tem tamanho pequeno e bem limitado (**`1×2×1`** = 2 células, **`3×3×3`** = 27 células, **`5×5×5`** = 125 células), cada projeto usa uma **matriz 3D densa** armazenada em vetor contíguo (`Vec<Option<BlockCell>>`), em vez de `HashMap`:

- Acesso direto `O(1)` via `index(x, y, z) = x + width * (z + depth * y)`.
- Zero custo de hashing, localidade de cache excelente e ordem de iteração determinística (ideal para testes, serialização RON e sincronização futura em rede).

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConstructGrid {
    pub size: UVec3,                     // (1, 2, 1) -> (3, 3, 3) -> (5, 5, 5)
    pub cells: Vec<Option<BlockCell>>,   // len == size.x * size.y * size.z
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BlockCell {
    pub kind: BlockKind,
    pub yaw_steps: u8, // 0..3 (rotação em passos de 90°)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockKind {
    Core,               // Obrigatório em y = 0 (exatamente 1)
    MiniBallista,       // 5 Carga
    CrystalPrism,       // 3 Carga (sinergia direta com feitiços da Mine)
    IronBlock,          // 1 Carga (blindagem — desbloqueado com 3×3×3)
    HealingVaporizer,   // 4 Carga (aura de cura — desbloqueado no fim do tutorial)
}
```

### Validação Pura do Projeto
Antes de salvar/implantar um `ConstructBlueprint`, uma função pura valida:
1. **Core único:** existe exatamente 1 `BlockKind::Core` na base (`y == 0`).
2. **Conectividade:** todos os blocos preenchidos estão conectados ao `Core` por faces adjacentes (BFS 6-vizinhos na matriz).
3. **Limites desbloqueados:** `size` respeita o limite atual do jogador (`1×2×1` inicialmente, evoluindo para `3×3×3` na Sala 3).
4. **Resumo calculado:** `total_carga`, `scrap_cost` e `total_hp` derivados do catálogo estático (`BlockSpec`).

### Representação em Campo (ECS + `avian3d`)
Ao implantar um projeto na arena:
- Spawna uma entidade pai **`ConstructRoot`** (`Transform`, `ConstructMeta { carga_cost, deployed_at }`, referência à matriz lógica).
- Para cada célula preenchida na matriz, spawna uma entidade filha **`ConstructBlock`** com:
  - `GridCoord(UVec3)`
  - `Health` individual (destruição localizada)
  - `Collider::cuboid(...)` na camada `PhysicsLayer::ConstructBlock`
  - `ElementalInfusion` (opcional, quando energizada por Mine)
- **Colapso:** se um `IronBlock` zera o HP, apenas ele é removido; se o `Core` zera o HP, `ConstructRoot` e todos os blocos restantes colapsam.
- **Teto global de Carga:** o recurso `CargaPool { used, max }` acompanha a Carga em campo. Se um novo deploy ultrapassar `max`, o sistema desmonta as estruturas mais antigas (FIFO) devolvendo parte da Sucata até caber no teto.

---

## 6. Sistema de Magia, Reações e Sinergia

### Reações Puras (`magic/reactions.rs`)
- Mine mantém uma fila de até **2 runas** (`SmallVec` / array `[Option<Rune>; 2]`).
- Uma função pura `resolve_element(r1: Rune, r2: Option<Rune>) -> ElementalEffect` mapeia os 4 efeitos puros e as **6 combinações** (*Vapor, Magma, Explosão, Gelo, Lama/Raiz, Estilhaços*).
- Ao lançar, a magia combina: `ElementalEffect` + `CastForm` (`Projectile`, `Area`, `Infusion`) + lista de `ModifierGlyph` equipados para aquela forma no `GrimoireLoadout` (`Ricochete`, `Ampliar`).

### Fluxos de Sinergia no MVP
1. **Feixe/Projétil → `CrystalPrism`:** quando um projétil da Mine atinge um `ConstructBlock` do tipo `CrystalPrism`, o prisma consome/absorve o disparo e emite novos feixes redirecionados (ou divididos em 2 ângulos) usando `SpatialQuery` do `avian3d` — resolvendo puzzles de cristais-tranca (Sala 2) e atingindo pontos fracos/flancos em combate.
2. **`Infusion` → `MiniBallista` / `ConstructRoot`:** quando Mine lança `Infusion` em uma construção (ou em um bloco conectado ao `Core`), o `ElementalInfusion` propaga pela matriz conectada da estrutura por alguns segundos, fazendo a `MiniBallista` disparar virotes com o elemento/reação atual (ex.: *Água/Gelo* para causar choque térmico no *Autômato Caldeira*).

---

## 7. Sobrevivência, Estado Abatido e Curas Assimétricas

Ambos os heróis compartilham os mesmos componentes mecânicos com identidades distintas:

- **`Vitality`:** `hp`, `max_hp`, `state: Alive | Downed { timer }`.
- **Revive (10% HP):** quando um herói está `Downed`, o parceiro entra em um sensor de proximidade e mantém a interação por curto intervalo; ao concluir, o aliado retorna com `hp = max_hp * 0.10`.
- **`RechargeHeal` (estilo *Minecraft Dungeons*):**
  - `kind: HealIdentity` (`SteamInjector` para Rudeus | `RestorationCharm` para Mine)
  - `cooldown_timer: Timer`
  - **Toque rápido (`heal_self`):** cura o próprio usuário e inicia o cooldown.
  - **Segurar (`heal_ally`):** consome o próprio cooldown para curar o aliado (dentro do alcance ou direcionado a ele) — crítico após um revive com 10% de vida.
- **Suporte extra de classe:** bloco `HealingVaporizer` (emite pulsos de cura em área periodicamente para aliados próximos).

---

## 8. Física (`avian3d`), Câmera Compartilhada e Tela Dividida

### Camadas de Colisão (`PhysicsLayer`)
- `Environment` (paredes, chão, portas, pilares)
- `Hero` (Rudeus e Mine — não bloqueiam um ao outro para evitar travamento em corredores)
- `Enemy` (Autômatos e *Autômato Caldeira*)
- `ConstructBlock` (blocos sólidos das construções — bloqueiam inimigos/projéteis e recebem hits individuais)
- `Projectile` (feitiços da Mine, virotes da Balista, ataques inimigos)
- `Sensor` (gatilhos de sala, cristais-tranca, área de revive, baú de upgrade)

### Câmera 3D Isométrica Compartilhada (`camera.rs`)
- Projeção isométrica estilizada (perspectiva com FOV baixo ~30° ou ortográfica) acompanhando suavemente o **ponto médio** entre Rudeus e Mine.
- **Zoom dinâmico:** afasta suavemente conforme a distância entre a dupla cresce, com limite máximo confortável para manter os dois sempre legíveis sem tela dividida no gameplay.

### Plantas e navegação

As plantas são grades de caracteres. As do prólogo ficam em `maps.rs` e as da campanha em `campaign/stages.rs`. Uma célula equivale a duas unidades de mundo. `Terrain` guarda o estado atual de cada célula, então gelo, rochas quebradas e portões abertos mudam ao mesmo tempo a colisão, o caminho da IA, o holograma e o desenho. Os vãos bloqueiam movimento e implantação, mas deixam projéteis passarem. Um teste confere que toda fase tem linha de visão para os prismas e caminho até a saída.

O atlas de ícones usa células de 128 px. Para atualizar o PNG após editar o SVG, execute `gdk-pixbuf-thumbnailer -s 1024 assets/ui/icons.svg assets/ui/icons.png`.

### Tela Dividida (`Oficina | Grimório`)
- Disponível apenas em `PlayState::Exploring` (bloqueada em `PlayState::InCombat` com aviso sutil no HUD).
- No solo, uma metade por vez em tela cheia. No co-op local, 50% / 50%:
  - **Esquerda (Oficina de Rudeus):** uma `Camera3d` dedicada em uma `RenderLayers` separada renderiza o grid 3D rotacionável (`1×2×1` / `3×3×3`) para um `RenderTarget::Image`, exibido em um `ImageNode` dentro do painel esquerdo. O jogador navega pelo cursor 3D `(x, y, z)`, adiciona/remove blocos, escolhe o slot rápido e vê em tempo real **Carga**, **Sucata** e **HP Total**.
  - **Direita (Grimório de Mine):** seleção de cada uma das 3 Formas (`Projétil`, `Área`, `Infusão`), encaixe dos Glifos desbloqueados (`Ricochete`, `Ampliar`) e guia visual das 6 reações elementais.
- Cada metade possui botão independente de **"Pronto"** no Co-op Local (no Solo, um único botão fecha a tela).

---

## 9. Visuais no MVP, Persistência (RON) e Testes

### Visuais e desempenho
O alvo é vídeo integrado (Radeon 610M). O gargalo inicial era o passe opaco: milhares de malhas com o material padrão e dezenas de luzes.

- **Um material para tudo.** `Gloss` (`visuals/gloss.wesl`) usa cor por vértice, uma textura em camadas projetada pelo mundo e luz calculada uma vez. Estados como dano, gelo e transparência viajam num inteiro por instância (`MeshTag`), sem trocar de material.
- **Malhas fundidas.** `visuals/art.rs` monta cada articulação de personagem e cada trecho de cenário numa malha só. As lâmpadas do cenário são assadas nos vértices e personagens recebem a mesma luz avaliada na CPU.
- **Luz dinâmica só em magias**, com teto configurável.
- **Escala de resolução.** Abaixo de 100% o 3D vai para uma textura menor e a interface continua na resolução nativa.
- **Modelos em código.** Heróis, moradores, inimigos e chefes são fábricas em `visuals/`. Trocar um deles por `.glb` não toca na simulação.

### Persistência (`persistence.rs`)
- `assets/data/default_blueprints.ron`: projetos iniciais de Rudeus (`1×2×1` com Balista e `1×2×1` com Cristal/Prisma).
- `assets/data/default_grimoire.ron`: configuração inicial da Mine.
- `save/loadout.ron` guarda projetos, rascunhos e Grimório. `save/progresso.ron` guarda a campanha (`campaign/mod.rs`) e `save/ajustes.ron` as opções (`settings.rs`). Arquivo ausente ou inválido volta ao padrão.

### Estratégia de Testes Automatizados (`cargo test`)
Os seguintes núcleos serão cobertos por testes unitários/integração headless (sem janela):
1. `ConstructGrid`: indexação da matriz 3D, validação de `Core` único em `y = 0`, conectividade 6-vizinhos, limites `1×2×1` vs `3×3×3` e round-trip de serialização RON.
2. `CargaPool`: reserva de Carga no deploy e desmontagem FIFO da estrutura mais antiga ao exceder o teto.
3. `magic::reactions`: matriz completa das 4 runas puras + 6 reações elementais.
4. `heroes::survival`: transição para Abatido, revive com exatamente 10% de HP e cooldown da cura própria vs. altruísta.
5. `tutorial`: progressão de estados das 4 salas e bloqueio da Tela Dividida durante `PlayState::InCombat`.
6. `campaign`: cada fase do início ao fim, ponto de retorno após derrota, feixe refratado, gelo que derrete, loja e portais.
7. `equilibrio` e `equilibrio_das_ondas` (ignorados por padrão): duração de ondas e chefes com piloto automático.

---

## 10. Roadmap de Implementação do MVP (5 Marcos)

| Marco | Entregável Jogável | Critério de Pronto |
|---|---|---|
| **M1 — Base 3D, Câmera e Input** | Arena 3D de teste com Rudeus e Mine se movendo sob câmera isométrica compartilhada | Solo (com troca de herói em 1 botão) + Co-op Local funcionando via `leafwing-input-manager` → `PlayerIntent`; física básica `avian3d` ativa |
| **M2 — Combate, Magias e Sobrevivência** | Combate completo base entre a dupla e autômatos de teste | Martelo/Escudo/Dash, 4 Runas + 6 Reações + 3 Formas, Estado Abatido (revive 10%), *Injetor de Vapor* e *Encantamento de Restauração* (próprio + aliado) e IA básica no Solo |
| **M3 — Construções Modulares e Sinergia** | Deploy de projetos `1×2×1` e `3×3×3` com destruição localizada e sinergia elemental | `ConstructGrid` (matriz 3D), `CargaPool`, `Core`, `Mini-Balista`, `Cristal/Prisma`, `Bloco de Ferro`, `Vaporizador Curativo`; feixe redirecionado no Prisma e torreta infundida |
| **M4 — Tela Dividida (Oficina \| Grimório) e HUD** | Customização simultânea fora de combate + HUD completo | Preview 3D rotacionável na Oficina via `RenderTarget`, edição de blocos no grid, encaixe de Glifos (`Ricochete`, `Ampliar`), salvamento RON e bloqueio em combate |
| **M5 — Tutorial Completo (4 Salas) + Boss** | MVP jogável do início ao fim (~5–10 min) | Salas 1 a 4 conectadas, passo obrigatório de interação `1×2×1` + magia, upgrade `3×3×3`, *Autômato Caldeira* com 3 padrões + choque térmico e suíte `cargo test` verde |
