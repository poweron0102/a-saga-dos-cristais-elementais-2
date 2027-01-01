use super::{
    GameState, PlayState, Tick,
    campaign::{
        Progress, VILLAGE, next,
        stages::{Goal, VILLAGE_PLAN, stage},
        terrain::{self, Weather},
        village,
    },
    combat::{Layer, Pulse},
    constructs::{CargaPool, ConstructRoot, Workshop},
    decay,
    enemies::{Enemy, spawn_enemy},
    ground,
    heroes::{Hero, spawn_duo, survival::Vitality},
    intent::ControlMode,
    maps::{self, Terrain},
    persistence::Loadout,
};
use avian3d::prelude::*;
use bevy::prelude::*;

pub const CHEST: Vec2 = Vec2::new(0., 2.);
pub const PLATE: Vec2 = Vec2::ZERO;
pub const LOCKS: [Vec2; 2] = [Vec2::new(-3.5, -4.8), Vec2::new(3.5, -4.8)];

#[derive(Component)]
pub struct RoomEntity;

#[derive(Component)]
pub struct Lock(pub usize);

#[derive(Component)]
pub struct Salvage(pub f32);

#[derive(Resource, Default)]
pub struct Run {
    pub room: u8,
    pub pending: Option<u8>,
    pub engaged: bool,
    pub wave_done: bool,
    pub cleared: bool,
    pub locks: Vec<bool>,
    pub infused: bool,
    pub upgraded: bool,
    pub configured: bool,
    pub plate: bool,
    /// Aviso e objetivos citam botões entre chaves: `{Tab|select}`. Só a HUD os lê.
    pub note: String,
    pub note_time: f32,
    pub elapsed: f32,
    /// Objetivo atual nas fases da campanha. Também é o ponto de retorno.
    pub step: usize,
    pub started: bool,
    /// A dupla acabou de chegar. A onda espera ela se mover.
    pub rest: bool,
    pub wave: usize,
    pub hold: f32,
    /// Passo e lugar em que a dupla volta depois de cair.
    pub anchor: Option<(usize, Vec2)>,
    pub drained: bool,
}

impl Run {
    pub fn notify(&mut self, text: impl Into<String>) {
        self.note = text.into();
        self.note_time = 2.3;
    }

    pub fn can_configure(&self) -> bool {
        self.room >= 2 && !self.engaged && self.pending.is_none()
    }

    pub fn playing_state(&self) -> PlayState {
        if self.engaged {
            PlayState::InCombat
        } else {
            PlayState::Exploring
        }
    }

    pub fn title(&self) -> &'static str {
        match self.room {
            1 => "Pátio de treino",
            2 => "Câmara dos prismas",
            3 => "Oficina de ferro",
            4 => "Coração da forja",
            VILLAGE => "Cidadela-Forja",
            room => stage(room).map_or("", |s| s.name),
        }
    }

    /// Recomeça a fase desde a entrada, sem o ponto de retorno.
    pub fn restart(&mut self) {
        self.step = 0;
        self.anchor = None;
        self.pending = Some(self.room);
    }

    pub fn objective(
        &self,
        gear: &Loadout,
        prism: bool,
        ballista: bool,
        mode: ControlMode,
    ) -> String {
        use super::{
            constructs::grid::{BlockKind::*, ConstructGrid},
            heroes::HeroId::*,
        };
        // No controle, cada projeto é um lado do direcional.
        let slot = |kind| {
            let i = gear.starter.iter().position(|g| g.has(kind));
            ["{1|esquerda}", "{2|cima}", "{3|direita}"][i.unwrap_or(0)]
        };
        let hero = |id| match (id, mode.human(id)) {
            (Rudeus, true) => "Rudeus",
            (Mine, true) => "Mine",
            (Rudeus, false) => "{F|L3} para Rudeus",
            (Mine, false) => "{F|L3} para Mine",
        };
        if let Some(stage) = stage(self.room).filter(|_| !self.cleared) {
            let step = &stage.steps[self.step];
            let hint = step.hint;
            if let Goal::Locks(marks) = step.goal {
                let project = gear.advanced.iter().position(|g| g.has(CrystalPrism));
                return match project {
                    // Um prisma esquecido noutra ala não serve para as quatro.
                    _ if prism && marks.len() > 3 => {
                        "Leve o prisma ao centro e dispare nele. Um só acende as quatro cores."
                            .into()
                    }
                    _ if prism => format!(
                        "{}   ·   Dispare no prisma. Se o feixe não alcança, mude-o de lugar.",
                        hero(Mine)
                    ),
                    Some(i) => {
                        format!("{}   ·   Prisma no projeto {}. {hint}", hero(Rudeus), i + 1)
                    }
                    None => {
                        "Falta um prisma   ·   Abra a Oficina {Tab|select} e carregue o modelo."
                            .into()
                    }
                };
            }
            return hint.strip_prefix("Mine: ").map_or_else(
                || hint.into(),
                |rest| format!("{}   ·   {rest}", hero(Mine)),
            );
        }
        match self.room {
            VILLAGE => "Converse com os moradores e escolha um portal.".into(),
            _ if self.cleared => "Passagem aberta! Siga a luz verde até o portal.".into(),
            1 if !self.engaged => "Avance até o círculo central para começar o treino.".into(),
            1 => "Derrote os autômatos. Esquive-se quando o chão ficar vermelho.".into(),
            2 if !self.configured => {
                "Abra a Oficina com {Tab|select} e confirme seus projetos.".into()
            }
            2 if self.locks != [true; 2] && !prism => format!(
                "{}   ·   Selecione o prisma {} e implante {{E|RB}} no centro.",
                hero(Rudeus),
                slot(CrystalPrism)
            ),
            2 if self.locks != [true; 2] => format!(
                "{}   ·   Dispare um projétil no prisma para acender as duas trancas.",
                hero(Mine)
            ),
            2 if !self.infused && !ballista => format!(
                "{}   ·   Selecione a balista {} e implante {{E|RB}} em um espaço livre.",
                hero(Rudeus),
                slot(MiniBallista)
            ),
            2 if !self.infused => format!(
                "{}   ·   Mire na balista e use {{E|RB}} Infusão.",
                hero(Mine)
            ),
            3 if !self.upgraded => {
                "Aproxime-se do baú dourado para liberar o ferro e os glifos.".into()
            }
            3 if !self.configured
                && gear.advanced.iter().any(ConstructGrid::armored)
                && gear.book.glyphs.iter().all(Option::is_none) =>
            {
                "{Tab|select}   ·   Falta equipar um glifo no Grimório.".into()
            }
            3 if !self.configured
                && gear.book.glyphs.iter().any(Option::is_some)
                && !gear.advanced.iter().any(ConstructGrid::armored) =>
            {
                "{Tab|select}   ·   Encaixe ferro num projeto com balista ou prisma.".into()
            }
            3 if !self.configured => {
                "Abra a Oficina com {Tab|select} e confira o ferro e o glifo. Depois, salve.".into()
            }
            3 if !self.engaged && !self.plate => {
                let index = gear.advanced.iter().position(|g| g.armored()).unwrap_or(0);
                format!(
                    "{}   ·   Implante o projeto {} com ferro no centro da placa.",
                    hero(Rudeus),
                    index + 1
                )
            }
            3 if !self.engaged => format!(
                "{}   ·   Aproxime-se da placa e lance uma magia de Área.",
                hero(Mine)
            ),
            4 if !self.engaged => {
                "Prepare suas estruturas e avance até o centro para despertar a Caldeira.".into()
            }
            4 => "Desvie das marcas vermelhas. Use Água ou Gelo no superaquecimento.".into(),
            _ => "Derrote os autômatos restantes.".into(),
        }
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct ProgressStep;

pub struct TutorialPlugin;
impl Plugin for TutorialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Run>()
            .init_resource::<Terrain>()
            .add_systems(OnEnter(GameState::Playing), start)
            .add_systems(OnExit(GameState::Playing), clear_room)
            .add_systems(
                FixedUpdate,
                enter_room.before(Tick::Intents).run_if(super::simulating),
            )
            .add_systems(
                FixedUpdate,
                progress.in_set(ProgressStep).in_set(Tick::Progress),
            );
    }
}

fn start(
    mut run: ResMut<Run>,
    mut mode: ResMut<ControlMode>,
    mut chosen: ResMut<super::intent::Chosen>,
    progress: Res<Progress>,
) {
    *run = Run {
        pending: Some(if progress.tutorial { VILLAGE } else { 1 }),
        ..default()
    };
    mode.reset();
    *chosen = default();
}

fn clear_room(mut commands: Commands, items: Query<Entity, With<RoomEntity>>) {
    for e in &items {
        commands.entity(e).despawn();
    }
}

#[allow(clippy::too_many_arguments)]
fn enter_room(
    mut commands: Commands,
    items: Query<Entity, With<RoomEntity>>,
    mut run: ResMut<Run>,
    mut shop: ResMut<Workshop>,
    mut pool: ResMut<CargaPool>,
    mut terrain: ResMut<Terrain>,
    mut weather: ResMut<Weather>,
    progress: Res<Progress>,
) {
    let Some(room) = run.pending.take() else {
        return;
    };
    // Repetir a mesma fase volta ao último objetivo alcançado.
    let (step, anchor) = if room == run.room && !run.cleared {
        (run.step, run.anchor)
    } else {
        (0, None)
    };
    for e in &items {
        commands.entity(e).despawn();
    }
    let elapsed = if room == 1 { 0. } else { run.elapsed };
    *run = Run {
        room,
        upgraded: room >= 4,
        configured: room >= 4,
        locks: if room == 2 { vec![false; 2] } else { vec![] },
        elapsed,
        step,
        anchor,
        rest: stage(room).is_some(),
        ..default()
    };
    *shop = Workshop {
        scrap: if room == 1 { 8 } else { shop.scrap.max(24) },
        ..default()
    };
    *pool = CargaPool::with(progress.charge());
    *weather = default();
    let campaign = stage(room);
    *terrain = Terrain::new(
        room,
        match campaign {
            Some(s) => s.plan,
            None if room == VILLAGE => VILLAGE_PLAN,
            None => maps::tutorial(room),
        },
    );
    let at = match room {
        1 => Vec2::new(0., 10.6),
        2 | 3 => Vec2::new(0., 4.8),
        4 => Vec2::new(0., 8.),
        _ => anchor.map_or(terrain.spawn, |a| a.1),
    };
    if let Some(stage) = campaign {
        terrain::populate(
            &mut commands,
            &mut terrain,
            &mut weather,
            &progress,
            stage,
            step,
        );
    } else if room == VILLAGE {
        village::populate(&mut commands);
    }
    spawn_duo(&mut commands, &terrain, &progress, at);
    for (pos, tile) in terrain.cells() {
        if tile == b'c' {
            commands.spawn((
                RoomEntity,
                Salvage(32.),
                Visibility::default(),
                Transform::from_translation(ground(pos, 0.)),
                Collider::cuboid(0.95, 2., 0.95),
                Layer::Environment.layers(),
            ));
        } else if maps::solid(tile) && !matches!(tile, b'D' | b'E' | b'R') {
            // Portões e rochas têm colisor próprio, que some com eles.
            commands.spawn((
                RoomEntity,
                Transform::from_translation(ground(pos, 0.)),
                RigidBody::Static,
                Collider::cuboid(2., 4., 2.),
                Layer::Environment.layers(),
            ));
        }
    }
    let edge = terrain.half() + Vec2::splat(0.5);
    for (pos, size) in [
        (Vec2::X, Vec3::new(1., 3., edge.y * 2. + 1.)),
        (Vec2::Y, Vec3::new(edge.x * 2. + 1., 3., 1.)),
    ] {
        for sign in [-1., 1.] {
            commands.spawn((
                RoomEntity,
                Transform::from_translation(ground(pos * edge * sign, 0.)),
                RigidBody::Static,
                Collider::cuboid(size.x, size.y, size.z),
                Layer::Environment.layers(),
            ));
        }
    }
    if room == 2 {
        for (i, pos) in LOCKS.into_iter().enumerate() {
            commands.spawn((
                RoomEntity,
                Lock(i),
                Transform::from_translation(ground(pos, 1.)),
                Collider::sphere(0.65),
                Sensor,
                Layer::Sensor.layers(),
            ));
        }
    }
    commands.spawn((
        RoomEntity,
        Arena,
        Transform::default(),
        Visibility::default(),
    ));
}

#[derive(Component)]
pub struct Arena;

pub fn engage(commands: &mut Commands, run: &mut Run) {
    if run.engaged || run.cleared {
        return;
    }
    run.engaged = true;
    let wave: &[(f32, f32)] = match run.room {
        1 => &[(-3., -2.), (3., -2.), (0., -5.)],
        2 => &[(-4., -4.), (4., -4.), (0., -5.)],
        3 => &[(-6., -4.), (6., -4.), (5., 4.), (-5., 4.), (0., -6.)],
        _ => &[(0., -3.5)],
    };
    for &(x, z) in wave {
        spawn_enemy(commands, Vec2::new(x, z), run.room);
    }
}

#[allow(clippy::too_many_arguments)]
fn progress(
    mut commands: Commands,
    mut run: ResMut<Run>,
    time: Res<Time<Fixed>>,
    mut state: ResMut<NextState<PlayState>>,
    current: Res<State<PlayState>>,
    heroes: Query<(&Transform, &Vitality), With<Hero>>,
    enemies: Query<&Enemy>,
    roots: Query<(&Transform, &ConstructRoot)>,
    terrain: Res<Terrain>,
    mode: Res<ControlMode>,
    mut save: ResMut<Progress>,
) {
    // Vários ticks podem ocorrer antes de o Bevy aplicar a mudança de estado.
    if run.room == 4 && run.cleared {
        return;
    }
    let dt = time.delta_secs();
    let second = run.elapsed as u32;
    run.elapsed += dt;
    if run.elapsed as u32 != second {
        save.seconds += 1;
    }
    decay(&mut run.note_time, dt);
    if heroes.iter().all(|(_, v)| v.downed.is_some())
        || (*mode == ControlMode::LocalCoop && heroes.iter().any(|(_, v)| v.downed == Some(0.)))
    {
        state.set(PlayState::Defeat);
        return;
    }
    let near = |pos: Vec2, r: f32| {
        heroes
            .iter()
            .any(|(t, v)| v.downed.is_none() && t.translation.xz().distance(pos) < r)
    };
    if run.cleared && near(terrain.gate, 1.65) && heroes.iter().all(|(_, v)| v.downed.is_none()) {
        run.pending = Some(next(run.room));
        return;
    }
    if run.room >= VILLAGE {
        // As fases da campanha seguem em `campaign::director`.
    } else if !run.cleared && !run.engaged {
        match run.room {
            1 | 4 if heroes.iter().any(|(t, _)| t.translation.z < 2.2) => {
                engage(&mut commands, &mut run)
            }
            2 if !run.wave_done && run.locks == [true; 2] => engage(&mut commands, &mut run),
            3 if !run.upgraded && near(CHEST, 1.65) => {
                run.upgraded = true;
                run.notify("Baú aberto   •   Grade 3×3×3, ferro, vaporizador e glifos");
                Pulse::ring(&mut commands, CHEST, 2., 0xffca58);
            }
            3 if run.upgraded && run.configured => {
                run.plate = roots.iter().any(|(t, b)| {
                    t.translation.xz().distance(PLATE) < 1.1 && b.assembly <= 0. && b.grid.armored()
                });
            }
            _ => {}
        }
    } else if run.engaged && enemies.is_empty() {
        run.engaged = false;
        run.wave_done = true;
        if run.room == 4 {
            run.cleared = true;
            save.complete(4);
            state.set(PlayState::TutorialComplete);
            return;
        }
        run.cleared = run.room != 2 || run.infused;
        if !run.cleared {
            run.notify("Falta infundir a mini-balista")
        }
    }
    if run.room == 2 && run.locks == [true; 2] && !run.engaged && run.infused {
        run.cleared = true;
    }
    let desired = run.playing_state();
    if *current.get() != desired {
        state.set(desired);
    }
}
