//! Terreno que reage: gêiseres, gelo sobre a água, rochas, portões, vento e
//! pedras do teto. Também os objetos de quebra-cabeça.
use super::Progress;
use super::stages::{Goal, Peril, Stage};
use crate::game::{
    Tick,
    combat::{Layer, Pulse, tint},
    constructs::{ConstructBlock, ConstructRoot},
    decay,
    enemies::{Enemy, Kind},
    ground,
    hazards::{Area, Splash, Strike},
    heroes::{Hero, HeroId, survival::Vitality},
    intent::ControlMode,
    magic::{Effect, Rune},
    maps::{Terrain, solid, walkable},
    simulating,
    tutorial::{Lock, RoomEntity, Run},
};
use avian3d::prelude::*;
use bevy::prelude::*;

/// Passo da fase em que um objeto participa.
#[derive(Component, Clone, Copy)]
pub struct Phase(pub usize);

#[derive(Component)]
pub struct Totem {
    pub effect: Effect,
    pub lit: bool,
    /// Tremor curto quando recebe o elemento errado.
    pub denied: f32,
}

#[derive(Component)]
pub struct Plate {
    pub pressed: bool,
}

#[derive(Component)]
pub struct Gate(pub u8);

#[derive(Component)]
pub struct Rock {
    pub hp: f32,
    /// Rochas caídas somem sozinhas.
    pub left: f32,
}

#[derive(Component)]
pub struct Memory;

/// Prisma antigo no centro da Coroa Prismática. Não quebra nem gasta carga.
#[derive(Component)]
pub struct Relic;

/// Trecho congelado de canal. `left` infinito no canal que começa congelado.
#[derive(Component)]
pub struct Frost {
    pub cell: IVec2,
    pub left: f32,
}

#[derive(Component)]
pub struct Geyser {
    pub group: u8,
    clock: f32,
    pub cooled: f32,
    pub calm: bool,
}

pub const WARN: f32 = 1.2;
pub const FIRE: f32 = 1.;
const CYCLE: f32 = 4.;

impl Geyser {
    /// 0 a 1 durante o aviso.
    pub fn warning(&self) -> f32 {
        if self.idle() || self.clock >= WARN {
            0.
        } else {
            self.clock / WARN
        }
    }
    pub fn burning(&self) -> bool {
        !self.idle() && (WARN..WARN + FIRE).contains(&self.clock)
    }
    pub fn idle(&self) -> bool {
        self.calm || self.cooled > 0.
    }
}

/// Vento e desabamentos da fase.
#[derive(Resource, Default, Debug)]
pub struct Weather {
    pub wind: Option<Vec2>,
    pub rocks: bool,
    clock: f32,
}

const GUST: f32 = 6.;

impl Weather {
    /// 0 a 1 durante o aviso da rajada.
    pub fn warning(&self) -> f32 {
        if self.wind.is_some() && self.clock < WARN {
            self.clock / WARN
        } else {
            0.
        }
    }
    pub fn gust(&self) -> Option<Vec2> {
        self.wind
            .filter(|_| (WARN..WARN + 1.).contains(&self.clock))
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Weather>()
        .add_systems(
            FixedUpdate,
            (splashes, geysers, frost, rocks, weather, plates, memories)
                .chain()
                .after(Tick::Impacts)
                .before(Tick::Progress)
                .run_if(simulating),
        )
        .add_systems(
            FixedUpdate,
            rubble
                .after(Tick::Enemies)
                .before(Tick::Impacts)
                .run_if(simulating),
        );
}

/// Cria os objetos da fase. Portões de passos já vencidos nascem abertos.
pub fn populate(
    commands: &mut Commands,
    terrain: &mut Terrain,
    weather: &mut Weather,
    progress: &Progress,
    stage: &Stage,
    resume: usize,
) {
    use super::stages::Then;
    *weather = Weather {
        wind: match stage.peril {
            Peril::Wind(d) => Some(d),
            _ => None,
        },
        rocks: stage.peril == Peril::Rockfall,
        clock: 2.4,
    };
    let done = &stage.steps[..resume.min(stage.steps.len())];
    let mut calm = vec![];
    let mut drained = false;
    for step in done {
        match step.then {
            Then::Open(d) => {
                for p in terrain.marks(d).collect::<Vec<_>>() {
                    let c = terrain.cell(p);
                    terrain.set(c, b's');
                }
            }
            Then::Calm(g) => calm.push(g),
            Then::Wind(d) => weather.wind = Some(d),
            Then::Drain => drained = true,
            Then::Nothing => {}
        }
    }
    if drained {
        drain(terrain);
    }
    if stage.room == super::THRONE {
        terrain.set(terrain.size / 2, b'o');
        commands.spawn((
            RoomEntity,
            Relic,
            Visibility::default(),
            Transform::default(),
        ));
    }
    let cells: Vec<(Vec2, u8)> = terrain.cells().collect();
    for &(pos, tile) in &cells {
        let cell = terrain.cell(pos);
        match tile {
            b'D' | b'E' => {
                commands.spawn((
                    RoomEntity,
                    Gate(tile),
                    Visibility::default(),
                    Transform::from_translation(ground(pos, 0.)),
                    Collider::cuboid(2., 4., 2.),
                    Layer::Environment.layers(),
                ));
            }
            b'R' => {
                boulder(commands, pos, 90., f32::INFINITY);
            }
            b'v' | b'w' | b'x' => {
                geyser(commands, terrain, stage, pos, tile, calm.contains(&tile));
            }
            b'm' if !progress.memories.contains(&stage.room) => {
                commands.spawn((
                    RoomEntity,
                    Memory,
                    Visibility::default(),
                    Transform::from_translation(ground(pos, 0.)),
                ));
            }
            b'~' if stage.peril == Peril::Frozen => {
                terrain.set(cell, b'i');
                freeze(commands, cell, pos, f32::INFINITY);
            }
            _ => {}
        }
    }
    for (i, step) in stage.steps.iter().enumerate() {
        let at = |mark: u8| cells.iter().find(|c| c.1 == mark).map(|c| c.0);
        let past = i < resume;
        match step.goal {
            Goal::Totems(list) => {
                for &(mark, effect) in list {
                    let Some(pos) = at(mark) else { continue };
                    let cell = terrain.cell(pos);
                    terrain.set(cell, b'o');
                    commands.spawn((
                        RoomEntity,
                        Phase(i),
                        Totem {
                            effect,
                            lit: past,
                            denied: 0.,
                        },
                        Visibility::default(),
                        Transform::from_translation(ground(pos, 0.)),
                    ));
                }
            }
            Goal::Locks(marks) => {
                for (k, &mark) in marks.iter().enumerate() {
                    let Some(pos) = at(mark) else { continue };
                    let cell = terrain.cell(pos);
                    terrain.set(cell, b'o');
                    commands.spawn((
                        RoomEntity,
                        Phase(i),
                        Lock(k),
                        Visibility::default(),
                        Transform::from_translation(ground(pos, 1.)),
                        Collider::sphere(0.65),
                        Sensor,
                        Layer::Sensor.layers(),
                    ));
                }
            }
            Goal::Plates(marks, _) => {
                for &mark in marks {
                    let Some(pos) = at(mark) else { continue };
                    commands.spawn((
                        RoomEntity,
                        Phase(i),
                        Plate { pressed: past },
                        Visibility::default(),
                        Transform::from_translation(ground(pos, 0.)),
                    ));
                    if stage.hot.contains(&mark) {
                        geyser(commands, terrain, stage, pos, b'w', past);
                    }
                }
            }
            _ => {}
        }
    }
}

fn geyser(
    commands: &mut Commands,
    terrain: &Terrain,
    stage: &Stage,
    pos: Vec2,
    group: u8,
    calm: bool,
) {
    let cell = terrain.cell(pos);
    let offset = if stage.peril == Peril::Sweep {
        // A frente anda uma fileira a cada 0,45 s, do norte para o sul.
        cell.y as f32 * -0.45
    } else if cell.y % 2 == 0 {
        0.
    } else {
        CYCLE * 0.5
    };
    commands.spawn((
        RoomEntity,
        Geyser {
            group,
            clock: offset.rem_euclid(CYCLE),
            cooled: 0.,
            calm,
        },
        Visibility::default(),
        Transform::from_translation(ground(pos, 0.)),
    ));
}

fn boulder(commands: &mut Commands, pos: Vec2, hp: f32, left: f32) {
    commands.spawn((
        RoomEntity,
        Rock { hp, left },
        Visibility::default(),
        Transform::from_translation(ground(pos, 0.)),
        Collider::cuboid(1.8, 3.2, 1.8),
        Layer::Environment.layers(),
    ));
}

fn freeze(commands: &mut Commands, cell: IVec2, pos: Vec2, left: f32) {
    commands.spawn((
        RoomEntity,
        Frost { cell, left },
        Visibility::default(),
        Transform::from_translation(ground(pos, 0.)),
    ));
}

/// Canais viram piso. Usado quando a comporta abre.
pub fn drain(terrain: &mut Terrain) {
    for y in 0..terrain.size.y {
        for x in 0..terrain.size.x {
            let c = IVec2::new(x, y);
            if matches!(terrain.tile(c), b'~' | b'i') {
                terrain.set(c, b's');
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn splashes(
    mut commands: Commands,
    mut terrain: ResMut<Terrain>,
    mut run: ResMut<Run>,
    splashes: Query<(Entity, &Splash, &Transform)>,
    mut geysers: Query<(&mut Geyser, &Transform)>,
    mut frosts: Query<(Entity, &mut Frost)>,
    mut rocks: Query<(&mut Rock, &Transform)>,
    mut totems: Query<(&mut Totem, &Transform, &Phase)>,
) {
    for (id, s, at) in &splashes {
        let pos = at.translation.xz();
        let near = |p: Vec2| p.distance(pos) < s.radius + 0.7;
        if s.effect.cold() {
            for (mut g, t) in &mut geysers {
                if !g.calm && near(t.translation.xz()) {
                    g.cooled = 8.;
                }
            }
        }
        if s.effect == Effect::Ice {
            for (p, tile) in terrain.cells().collect::<Vec<_>>() {
                if !near(p) {
                    continue;
                }
                let cell = terrain.cell(p);
                if tile == b'~' {
                    terrain.set(cell, b'i');
                    freeze(&mut commands, cell, p, 10.);
                } else if tile == b'i' {
                    for (_, mut f) in &mut frosts {
                        if f.cell == cell && f.left.is_finite() {
                            f.left = 10.;
                        }
                    }
                }
            }
        }
        if matches!(s.effect, Effect::Fire | Effect::Magma | Effect::Blast) {
            for (_, mut f) in &mut frosts {
                if near(terrain.center(f.cell)) {
                    f.left = f.left.min(0.35);
                }
            }
        }
        if matches!(s.effect, Effect::Blast | Effect::Shards) {
            for (mut r, t) in &mut rocks {
                if near(t.translation.xz()) {
                    r.hp = 0.;
                }
            }
        }
        for (mut totem, t, phase) in &mut totems {
            if totem.lit || phase.0 != run.step || !near(t.translation.xz()) {
                continue;
            }
            if totem.effect == s.effect {
                totem.lit = true;
                Pulse::ring(&mut commands, t.translation.xz(), 2.2, tint(s.effect));
                run.notify(format!("Totem aceso   •   {}", s.effect.name()));
            } else {
                totem.denied = 0.5;
                run.notify(format!("Este totem pede {}", totem.effect.name()));
            }
        }
        commands.entity(id).despawn();
    }
}

fn geysers(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut geysers: Query<(&mut Geyser, &Transform)>,
    mut totems: Query<&mut Totem>,
) {
    let dt = time.delta_secs();
    for mut t in &mut totems {
        if t.denied > 0. {
            decay(&mut t.denied, dt);
        }
    }
    for (mut g, t) in &mut geysers {
        if g.calm {
            continue;
        }
        let before = g.clock;
        g.clock = (g.clock + dt) % CYCLE;
        let cold = g.cooled > 0.;
        decay(&mut g.cooled, dt);
        if !cold && before < WARN && g.clock >= WARN {
            Strike::new(Area::Circle(0.95), 0.01, 18.)
                .element(Some(Rune::Fire))
                .hits(30., 40.)
                .lasting(FIRE - 0.1)
                .spawn(&mut commands, t.translation.xz());
        }
    }
}

type Walkers<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        Option<&'static mut Vitality>,
        Option<&'static mut Enemy>,
    ),
    (Without<Frost>, Or<(With<Hero>, With<Enemy>)>),
>;

fn frost(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut terrain: ResMut<Terrain>,
    mut frosts: Query<(Entity, &mut Frost)>,
    mut bodies: Walkers,
    mut blocks: Query<&mut ConstructBlock>,
) {
    let dt = time.delta_secs();
    for (id, mut f) in &mut frosts {
        if terrain.tile(f.cell) != b'i' {
            commands.entity(id).despawn();
            continue;
        }
        f.left -= dt;
        if f.left > 0. {
            continue;
        }
        let cell = f.cell;
        terrain.set(cell, b'~');
        commands.entity(id).despawn();
        let center = terrain.center(cell);
        Pulse::ring(&mut commands, center, 1.1, 0x9ff2ff);
        for (mut t, life, enemy) in &mut bodies {
            if terrain.cell(t.translation.xz()) != cell {
                continue;
            }
            if let Some(mut e) = enemy {
                // Quem não voa afunda com o gelo.
                if !e.boss && !matches!(e.kind, Kind::Wasp) {
                    e.hp = 0.;
                }
            } else if let Some(mut life) = life {
                let shore = terrain
                    .cells()
                    .filter(|(_, tile)| walkable(*tile) && *tile != b'i')
                    .map(|(p, _)| p)
                    .min_by(|a, b| {
                        a.distance_squared(center)
                            .total_cmp(&b.distance_squared(center))
                    });
                if let Some(shore) = shore {
                    t.translation = ground(shore, 0.);
                }
                life.scorch(10.);
            }
        }
        for mut b in &mut blocks {
            if terrain.cell(b.pos) == cell {
                b.hp = 0.;
            }
        }
    }
}

/// Pedras arremessadas por Bragão viram cobertura por algum tempo.
fn rubble(
    mut commands: Commands,
    mut terrain: ResMut<Terrain>,
    strikes: Query<(&Strike, &Transform)>,
    bodies: Query<&Transform, Or<(With<Hero>, With<Enemy>)>>,
) {
    for (s, t) in &strikes {
        if !s.rubble || s.left > 0.02 || s.live() {
            continue;
        }
        let pos = terrain.center(terrain.cell(t.translation.xz()));
        let cell = terrain.cell(pos);
        if terrain.tile(cell) == b's'
            && !bodies
                .iter()
                .any(|b| b.translation.xz().distance(pos) < 1.7)
        {
            terrain.set(cell, b'R');
            boulder(&mut commands, pos, 60., 14.);
        }
    }
}

fn rocks(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut terrain: ResMut<Terrain>,
    mut rocks: Query<(Entity, &mut Rock, &Transform)>,
) {
    for (id, mut r, t) in &mut rocks {
        r.left -= time.delta_secs();
        if r.hp <= 0. || r.left <= 0. {
            let pos = t.translation.xz();
            let cell = terrain.cell(pos);
            terrain.set(cell, b's');
            Pulse::ring(&mut commands, pos, 1.8, 0xc9b48a);
            commands.entity(id).despawn();
        }
    }
}

type Blown<'a> = (
    &'a mut Transform,
    Option<&'a Hero>,
    Option<&'a Vitality>,
    Option<&'a Enemy>,
);

#[allow(clippy::too_many_arguments)]
fn weather(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    spatial: SpatialQuery,
    terrain: Res<Terrain>,
    mut weather: ResMut<Weather>,
    mode: Res<ControlMode>,
    mut bodies: Query<Blown, Or<(With<Hero>, With<Enemy>)>>,
    blocks: Query<&ConstructBlock>,
) {
    if weather.wind.is_none() && !weather.rocks {
        return;
    }
    let dt = time.delta_secs();
    let before = weather.clock;
    weather.clock = (weather.clock + dt) % GUST;
    if weather.rocks && weather.clock < before {
        // Mira quem está no controle, para a IA não puxar pedras à toa.
        let target = bodies
            .iter()
            .filter(|(_, h, v, _)| {
                h.is_some_and(|h| mode.human(h.id)) && v.is_some_and(|v| v.downed.is_none())
            })
            .map(|(t, ..)| t.translation.xz())
            .next();
        if let Some(p) = target {
            Strike::new(Area::Circle(1.5), WARN, 25.)
                .element(Some(Rune::Earth))
                .hits(60., 120.)
                .spawn(&mut commands, p);
        }
    }
    let Some(wind) = weather.gust() else {
        return;
    };
    for (mut t, hero, life, enemy) in &mut bodies {
        let pos = t.translation.xz();
        let anchored = hero.is_some_and(|h| h.shield && h.id == HeroId::Rudeus)
            || life.is_some_and(|v| v.downed.is_some())
            || enemy.is_some_and(|e| e.boss || matches!(e.kind, Kind::Golem));
        // Bloco ou parede logo a barlavento faz sombra de vento.
        let sheltered = blocks.iter().any(|b| {
            let d = pos - b.pos;
            (0. ..2.8).contains(&d.dot(wind)) && d.perp_dot(wind).abs() < 0.95
        }) || solid(terrain.tile_at(pos - wind * 2.));
        if anchored || sheltered {
            continue;
        }
        let next = crate::game::combat::slide(&spatial, &terrain, pos, wind * dt * 3.1, 0.36);
        t.translation = ground(next, 0.);
    }
}

fn plates(
    mut commands: Commands,
    run: Res<Run>,
    mut plates: Query<(&mut Plate, &Transform, &Phase)>,
    heroes: Query<(&Transform, &Vitality), With<Hero>>,
    roots: Query<(&Transform, &ConstructRoot)>,
) {
    for (mut plate, at, phase) in &mut plates {
        if phase.0 != run.step {
            continue;
        }
        let pos = at.translation.xz();
        let pressed = heroes
            .iter()
            .any(|(t, v)| v.downed.is_none() && t.translation.xz().distance(pos) < 1.05)
            || roots
                .iter()
                .any(|(t, r)| r.assembly <= 0. && t.translation.xz().distance(pos) < 1.35);
        if plate.pressed != pressed {
            plate.pressed = pressed;
            if pressed {
                Pulse::ring(&mut commands, pos, 1.3, 0x7dffc0);
            }
        }
    }
}

fn memories(
    mut commands: Commands,
    mut run: ResMut<Run>,
    mut progress: ResMut<Progress>,
    memories: Query<(Entity, &Transform), With<Memory>>,
    heroes: Query<&Transform, With<Hero>>,
) {
    for (id, at) in &memories {
        let pos = at.translation.xz();
        if heroes
            .iter()
            .any(|t| t.translation.xz().distance(pos) < 1.2)
        {
            let room = run.room;
            progress.memories.push(room);
            progress.fragments += 10;
            Pulse::ring(&mut commands, pos, 2., 0xcfa8ff);
            run.notify("Memória encontrada   •   Íris vai gostar disso   +10 Fragmentos");
            commands.entity(id).despawn();
        }
    }
}

/// Objetos do passo atual já resolvidos?
pub fn solved(
    goal: Goal,
    step: usize,
    totems: &Query<(&Totem, &Phase)>,
    plates: &Query<(&Plate, &Phase)>,
    run: &Run,
) -> bool {
    match goal {
        Goal::Totems(_) => totems.iter().filter(|t| t.1.0 == step).all(|t| t.0.lit),
        Goal::Plates(..) => plates.iter().filter(|p| p.1.0 == step).all(|p| p.0.pressed),
        Goal::Locks(_) => !run.locks.is_empty() && run.locks.iter().all(|l| *l),
        _ => false,
    }
}
