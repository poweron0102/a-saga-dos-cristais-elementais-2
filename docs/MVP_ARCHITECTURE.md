# A Saga dos Cristais Elementais 2 — Arquitetura Técnica do MVP (Tutorial)

> **Stack:** Rust (edition 2024) + Bevy 0.20  
> **Documento de Design:** [GDD.md](./GDD.md)  
> **Escopo:** MVP jogável do Tutorial (4 salas, `1×2×1` → `3×3×3`, magias básicas, Tela Dividida Oficina/Grimório, Solo + IA e Co-op Local)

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

> **Nota:** `Cargo.toml` só receberá essas dependências quando iniciarmos o **Marco 1** da implementação.

---

## 2. Estrutura de Módulos e Plugins (`src/game/`)

Cada domínio do jogo é isolado em um **Plugin do Bevy**, mantendo as regras de negócio (matriz de blocos, cálculo de Carga, reações elementais, cura/revive) desacopladas da renderização para que possam ser validadas via testes headless (`cargo test` com `MinimalPlugins`).

```text
src/
├── main.rs                    # Inicialização da janela, DefaultPlugins e GamePlugin
└── game/
    ├── mod.rs                 # GamePlugin: registra estados e todos os sub-plugins
    ├── state.rs               # GameState e PlayState (SubStates)
    ├── intent.rs              # PlayerIntent, ActionMap (leafwing) e ControlMode (Solo/LocalCoop)
    ├── camera.rs              # Câmera 3D isométrica compartilhada (ponto médio + zoom dinâmico)
    ├── heroes/
    │   ├── mod.rs             # Spawn de Rudeus e Mine, atributos e visual base
    │   ├── rudeus.rs          # Martelo, Escudo/Parry, Dash, Sucata, Injetor de Vapor, Deploy
    │   ├── mine.rs            # Fila de 1-2 runas, 3 Formas, Mana, Encantamento de Restauração
    │   ├── survival.rs        # Vida, Estado Abatido, Revive (10%), cura própria e altruísta
    │   └── companion_ai.rs    # IA básica do parceiro no modo Solo + 4 pings táticos
    ├── constructs/
    │   ├── mod.rs             # Recurso global de Carga, deploy/desmontagem FIFO
    │   ├── grid.rs            # ConstructGrid (matriz 3D densa), Blueprint e validações puras
    │   ├── blocks.rs          # Catálogo de peças (Core, Mini-Balista, Cristal/Prisma, Ferro, Vaporizador)
    │   └── runtime.rs         # Destruição localizada por bloco, disparo da Balista, propagação elemental
    ├── magic/
    │   ├── mod.rs             # Pipeline de lançamento (Runas + Forma + Glifos)
    │   ├── reactions.rs       # Tabela pura: 4 Runas + 6 Reações Elementais
    │   └── grimoire.rs        # Glifos Modificadores (Ricochete, Ampliar) equipados por Forma
    ├── combat/
    │   ├── mod.rs             # Dano elemental, knockback, status (Gelo, Lama, Vapor, Choque Térmico)
    │   └── layers.rs          # PhysicsLayer do avian3d (Hero, Enemy, ConstructBlock, Projectile, ...)
    ├── enemies/
    │   ├── mod.rs             # Autômato básico de treino/combate
    │   └── boiler_boss.rs     # Autômato Caldeira (3 padrões telegrafados + janela Superaquecimento)
    ├── tutorial/
    │   ├── mod.rs             # Definição das 4 salas, portas, cristais-tranca e baú do 3×3×3
    │   └── prompts.rs         # Orientações contextuais (incluindo sinergia obrigatória no 1×2×1)
    ├── persistence.rs         # Salvar/carregar blueprints e loadout do Grimório em RON
    └── ui/
        ├── mod.rs
        ├── hud.rs             # HUD essencial (HP, Abatido, Cooldown cura, Carga, Sucata, Runas)
        └── config_menu.rs     # Tela Dividida fora de combate: Oficina 3D (esq.) | Grimório (dir.)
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
        ├── ConfigMenu         # Tela Dividida ativa (pausa simulação da arena)
        └── TutorialComplete   # Encerramento do MVP (jogar novamente / menu)
```

### Separação de Schedules
- **`FixedUpdate` (60 Hz):** movimentação, física (`avian3d`), ataques corpo a corpo, projéteis, cooldowns de cura/skills, IA do parceiro, lógica da Mini-Balista, padrões do *Autômato Caldeira* e transições de sala.
- **`Update`:** tradução de input (`leafwing-input-manager` → `PlayerIntent`), câmera compartilhada, animações visuais/partículas, preview 3D da Oficina e UI.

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

### Tela Dividida (`Oficina | Grimório`)
- Disponível apenas em `PlayState::Exploring` (bloqueada em `PlayState::InCombat` com aviso sutil no HUD).
- Layout UI 50% / 50% independente:
  - **Esquerda (Oficina de Rudeus):** uma `Camera3d` dedicada em uma `RenderLayers` separada renderiza o grid 3D rotacionável (`1×2×1` / `3×3×3`) para um `RenderTarget::Image`, exibido em um `ImageNode` dentro do painel esquerdo. O jogador navega pelo cursor 3D `(x, y, z)`, adiciona/remove blocos, escolhe o slot rápido e vê em tempo real **Carga**, **Sucata** e **HP Total**.
  - **Direita (Grimório de Mine):** seleção de cada uma das 3 Formas (`Projétil`, `Área`, `Infusão`), encaixe dos Glifos desbloqueados (`Ricochete`, `Ampliar`) e guia visual das 6 reações elementais.
- Cada metade possui botão independente de **"Pronto"** no Co-op Local (no Solo, um único botão fecha a tela).

---

## 9. Visuais no MVP, Persistência (RON) e Testes

### Visuais Estilizados (Prontos para `.glb`)
- No MVP do Tutorial, heróis, blocos, cristais, inimigos e salas serão construídos com **malhas 3D procedurais / primitivas estilizadas** em paleta arcanopunk (bronze, ferro escuro, vidro/cristais emissivos por elemento, vapor), iluminação direcional com sombras e **telegrafias claras no chão** (faixas e cones de aviso para o boss).
- O spawn visual fica encapsulado em módulos/fábricas dedicadas para que modelos `.glb` (glTF) substituam as primitivas depois sem tocar na lógica ECS.

### Persistência (`persistence.rs`)
- `assets/data/default_blueprints.ron`: projetos iniciais de Rudeus (`1×2×1` com Balista e `1×2×1` com Cristal/Prisma).
- `assets/data/default_grimoire.ron`: configuração inicial da Mine.
- `ConstructGrid` e `GrimoireLoadout` derivam `Serialize`/`Deserialize`, permitindo salvar/carregar personalizações do jogador em arquivo `.ron`.

### Estratégia de Testes Automatizados (`cargo test`)
Os seguintes núcleos serão cobertos por testes unitários/integração headless (sem janela):
1. `ConstructGrid`: indexação da matriz 3D, validação de `Core` único em `y = 0`, conectividade 6-vizinhos, limites `1×2×1` vs `3×3×3` e round-trip de serialização RON.
2. `CargaPool`: reserva de Carga no deploy e desmontagem FIFO da estrutura mais antiga ao exceder o teto.
3. `magic::reactions`: matriz completa das 4 runas puras + 6 reações elementais.
4. `heroes::survival`: transição para Abatido, revive com exatamente 10% de HP e cooldown da cura própria vs. altruísta.
5. `tutorial`: progressão de estados das 4 salas e bloqueio da Tela Dividida durante `PlayState::InCombat`.

---

## 10. Roadmap de Implementação do MVP (5 Marcos)

| Marco | Entregável Jogável | Critério de Pronto |
|---|---|---|
| **M1 — Base 3D, Câmera e Input** | Arena 3D de teste com Rudeus e Mine se movendo sob câmera isométrica compartilhada | Solo (com troca de herói em 1 botão) + Co-op Local funcionando via `leafwing-input-manager` → `PlayerIntent`; física básica `avian3d` ativa |
| **M2 — Combate, Magias e Sobrevivência** | Combate completo base entre a dupla e autômatos de teste | Martelo/Escudo/Dash, 4 Runas + 6 Reações + 3 Formas, Estado Abatido (revive 10%), *Injetor de Vapor* e *Encantamento de Restauração* (próprio + aliado) e IA básica no Solo |
| **M3 — Construções Modulares e Sinergia** | Deploy de projetos `1×2×1` e `3×3×3` com destruição localizada e sinergia elemental | `ConstructGrid` (matriz 3D), `CargaPool`, `Core`, `Mini-Balista`, `Cristal/Prisma`, `Bloco de Ferro`, `Vaporizador Curativo`; feixe redirecionado no Prisma e torreta infundida |
| **M4 — Tela Dividida (Oficina \| Grimório) e HUD** | Customização simultânea fora de combate + HUD completo | Preview 3D rotacionável na Oficina via `RenderTarget`, edição de blocos no grid, encaixe de Glifos (`Ricochete`, `Ampliar`), salvamento RON e bloqueio em combate |
| **M5 — Tutorial Completo (4 Salas) + Boss** | MVP jogável do início ao fim (~5–10 min) | Salas 1 a 4 conectadas, passo obrigatório de interação `1×2×1` + magia, upgrade `3×3×3`, *Autômato Caldeira* com 3 padrões + choque térmico e suíte `cargo test` verde |
