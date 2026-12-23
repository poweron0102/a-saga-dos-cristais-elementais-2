//! Chefes da campanha. Ciclo comum: três ataques marcados no chão, depois uma
//! janela de sinergia. Com metade da vida, cada um ganha uma combinação.
use super::{
    Tick,
    combat::{Pulse, slide},
    constructs::Workshop,
    decay,
    enemies::{BossKind, Enemy, Kind, Pattern},
    ground,
    hazards::{Area, Bolt, Strike},
    heroes::{Hero, survival::Vitality},
    magic::Rune,
    maps::Terrain,
};
use avian3d::prelude::SpatialQuery;
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Component, Default)]
pub struct Mind {
    turn: u32,
    /// Janelas oferecidas e perdidas. As primeiras duram mais.
    pub windows: u32,
    pub missed: u32,
    second: bool,
    /// Investida em curso: direção e velocidade.
    rush: Vec2,
    dives: u8,
    clock: f32,
    quarter: u8,
    seed: u32,
}

impl Mind {
    fn roll(&mut self) -> f32 {
        self.seed = super::visuals::surfaces::noise(self.seed as i32 + 17, self.turn as i32 + 5);
        (self.seed % 1000) as f32 / 1000.
    }
}

/// Avisos para as camadas de cena e som.
#[derive(Message, Clone, Copy, Debug, PartialEq)]
pub enum BossCue {
    Phase,
    Window,
    Missed,
}

pub fn plugin(app: &mut App) {
    app.add_message::<BossCue>().add_systems(
        FixedUpdate,
        act.in_set(Tick::Enemies).after(super::enemies::EnemySteps),
    );
}

/// Ordem dos elementos de Aurélia, um por quarto de vida.
const CYCLE: [Rune; 4] = [Rune::Fire, Rune::Air, Rune::Earth, Rune::Water];

#[allow(clippy::too_many_arguments)]
fn act(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    spatial: SpatialQuery,
    terrain: Res<Terrain>,
    mut shop: ResMut<Workshop>,
    mut cues: MessageWriter<BossCue>,
    mut bosses: Query<(Entity, &mut Enemy, &mut Mind, &mut Transform), Without<Hero>>,
    heroes: Query<(&Transform, &Vitality), With<Hero>>,
) {
    use Pattern::*;
    let dt = time.delta_secs();
    for (id, mut enemy, mut mind, mut t) in &mut bosses {
        let e = &mut *enemy;
        let m = &mut *mind;
        let Kind::Boss(kind) = e.kind else {
            continue;
        };
        if e.hp <= 0. || e.arrive > 0. {
            continue;
        }
        e.frozen = 0.;
        let pos = t.translation.xz();
        let alive: Vec<Vec2> = heroes
            .iter()
            .filter(|(_, v)| v.downed.is_none())
            .map(|(t, _)| t.translation.xz())
            .collect();
        let Some(&prey) = alive
            .iter()
            .min_by(|a, b| a.distance_squared(pos).total_cmp(&b.distance_squared(pos)))
        else {
            continue;
        };
        let to = prey - pos;
        let dir = to.try_normalize().unwrap_or(e.facing);
        decay(&mut e.timer, dt);
        m.clock += dt;
        if !m.second && e.hp < e.max * 0.5 {
            m.second = true;
            shop.scrap += 12;
            if e.pattern == Hunt {
                e.timer = 1.5;
            }
            cues.write(BossCue::Phase);
            Pulse::ring(&mut commands, pos, 6., 0xffe2a0);
        }
        if kind == BossKind::Aurelia {
            let quarter = 4 - ((e.hp / e.max * 4.).ceil() as u8).clamp(1, 4);
            if e.affinity.is_none() || quarter != m.quarter {
                m.quarter = quarter;
                m.clock = 0.;
                e.affinity = Some(CYCLE[quarter as usize]);
                e.ward = e.affinity;
                e.ward_hits = 0;
                Pulse::ring(&mut commands, pos, 4., 0xffffff);
            }
            // O escudo volta só na troca de cor, e cede sozinho em 15 s.
            if e.ward.is_some() && m.clock > 15. {
                e.ward = None;
                e.stun(3.);
            }
        }
        if kind == BossKind::Bragao && e.plates == 0 && e.pattern != Stunned {
            if m.clock > 20. {
                e.plates = 3;
                m.clock = 0.;
                Pulse::ring(&mut commands, pos, 3., 0x9fd060);
            }
        } else if kind == BossKind::Bragao && e.plates > 0 {
            m.clock = 0.;
        }
        if kind == BossKind::Zefira && e.parried >= 3 {
            e.parried = 0;
            e.stun(3.);
        }
        let rest = if m.second { 1.2 } else { 1.7 };
        match e.pattern {
            Stunned | Tired => {
                if e.timer == 0. {
                    e.pattern = Hunt;
                    e.timer = rest * 0.6;
                    e.airborne = kind == BossKind::Zefira;
                }
                continue;
            }
            Open => {
                e.facing = dir;
                if e.timer == 0. {
                    m.missed += 1;
                    cues.write(BossCue::Missed);
                    if kind == BossKind::Zefira {
                        Strike::new(Area::Circle(12.), 0.4, 12.)
                            .element(Some(Rune::Air))
                            .hits(10., 0.)
                            .pushing(3.5)
                            .spawn(&mut commands, pos);
                    }
                    e.pattern = Tired;
                    e.timer = 1.5;
                }
                continue;
            }
            Charge => {
                let step = m.rush * dt;
                let next = if e.airborne {
                    let next = pos + step;
                    if next.abs().cmplt(terrain.half() - 2.).all() {
                        next
                    } else {
                        pos
                    }
                } else {
                    slide(&spatial, &terrain, pos, step, 0.9)
                };
                t.translation = ground(next, 0.);
                if e.timer == 0. {
                    if kind == BossKind::Zefira && m.second && m.dives == 0 {
                        // Segundo mergulho emendado.
                        m.dives = 1;
                        dive(&mut commands, id, e, m, next, prey);
                    } else {
                        m.dives = 0;
                        let landed = kind == BossKind::Zefira;
                        e.airborne = false;
                        e.pattern = if landed { Tired } else { Hunt };
                        e.timer = if landed { 2. } else { rest };
                    }
                }
                continue;
            }
            Cast => {
                if e.timer == 0. {
                    if m.rush != Vec2::ZERO {
                        e.pattern = Charge;
                        e.timer = 0.5;
                    } else {
                        release(&mut commands, id, e, m, kind, pos, prey);
                        e.pattern = Hunt;
                        e.timer = rest;
                    }
                }
                continue;
            }
            _ => {}
        }
        // Reposicionamento entre ataques.
        e.facing = dir;
        let slow = if e.roots > 0. { 0.4 } else { 1. };
        match kind {
            BossKind::Ignara if to.length() > 4.5 => {
                let next = super::enemies::walk(&spatial, &terrain, pos, prey, dt * 2. * slow, 1.1);
                t.translation = ground(next, 0.);
            }
            BossKind::Bragao if to.length() > 3. => {
                let next =
                    super::enemies::walk(&spatial, &terrain, pos, prey, dt * 1.3 * slow, 1.1);
                t.translation = ground(next, 0.);
            }
            BossKind::Zefira | BossKind::Aurelia => {
                // Flutua em volta do centro, a uma distância legível.
                let a = m.clock * if kind == BossKind::Zefira { 0.55 } else { 0.32 };
                let goal = Vec2::from_angle(a) * Vec2::new(6.5, 5.) - Vec2::Y;
                let step = (goal - pos).clamp_length_max(dt * 3.4 * slow);
                t.translation = ground(pos + step, 0.);
            }
            _ => {}
        }
        if e.timer > 0. {
            continue;
        }
        m.turn += 1;
        m.rush = Vec2::ZERO;
        let bragao = kind == BossKind::Bragao;
        let warded = kind == BossKind::Aurelia;
        if m.turn.is_multiple_of(4) && !bragao && !warded {
            e.pattern = Open;
            e.timer = match m.windows {
                0 => 5.,
                _ if m.second => 3.5,
                _ => 4.,
            };
            m.windows += 1;
            cues.write(BossCue::Window);
            if kind == BossKind::Ignara {
                Strike::new(Area::Circle(17.), e.timer, 45. * e.power)
                    .by(id)
                    .element(Some(Rune::Fire))
                    .hits(60., 0.)
                    .covered()
                    .spawn(&mut commands, pos);
            }
            continue;
        }
        let turn = if m.turn % 4 == 0 { m.turn / 4 } else { m.turn };
        match kind {
            BossKind::Ignara => match turn % 4 {
                1 => breath(&mut commands, id, e, pos, dir),
                2 => embers(&mut commands, id, e, m, &alive, 5, Rune::Fire, false),
                _ => {
                    m.rush = dir * 22.;
                    Strike::new(
                        Area::Line {
                            len: 12.,
                            half: 1.5,
                        },
                        1.2,
                        36. * e.power,
                    )
                    .by(id)
                    .toward(dir)
                    .element(Some(Rune::Fire))
                    .hits(85., 0.)
                    .spawn(&mut commands, pos);
                    if m.second {
                        for k in 1..=3 {
                            Strike::new(Area::Circle(1.2), 1.3 + 0.2 * k as f32, 18. * e.power)
                                .element(Some(Rune::Fire))
                                .hits(30., 0.)
                                .lasting(3.)
                                .spawn(&mut commands, pos + dir * 3.4 * k as f32);
                        }
                    }
                    e.pattern = Cast;
                    e.timer = 1.2;
                }
            },
            BossKind::Mare => match turn % 4 {
                1 => {
                    lanes(&mut commands, id, e, m, &terrain, prey, 1.5);
                    if m.second {
                        lanes(&mut commands, id, e, m, &terrain, prey, 2.6);
                    }
                }
                2 => {
                    e.pattern = Cast;
                    e.timer = 0.9;
                }
                _ => {
                    bite(&mut commands, id, e, prey);
                    // Depois da mordida, mergulha e troca de poço.
                    let pools: Vec<Vec2> = b"123"
                        .iter()
                        .flat_map(|&c| terrain.marks(c).collect::<Vec<_>>())
                        .collect();
                    if m.turn.is_multiple_of(2) && !pools.is_empty() {
                        let i = (m.turn / 2) as usize % pools.len();
                        Pulse::ring(&mut commands, pos, 3., 0x5fc4ff);
                        t.translation = ground(pools[i], 0.);
                        e.arrive = 1.4;
                    }
                }
            },
            BossKind::Bragao => match turn % 3 {
                1 => stomp(&mut commands, id, e, pos, m.second),
                2 => {
                    Strike::new(
                        Area::Line {
                            len: 9.,
                            half: 1.25,
                        },
                        1.1,
                        36. * e.power,
                    )
                    .by(id)
                    .toward(dir)
                    .element(Some(Rune::Earth))
                    .hits(85., 0.)
                    .spawn(&mut commands, pos);
                    e.pattern = Cast;
                    e.timer = 1.1;
                }
                _ => embers(&mut commands, id, e, m, &alive, 4, Rune::Earth, true),
            },
            BossKind::Zefira => match turn % 4 {
                1 | 2 => {
                    e.pattern = Cast;
                    e.timer = 1.1;
                }
                _ => dive(&mut commands, id, e, m, pos, prey),
            },
            BossKind::Aurelia => {
                let last = m.quarter == 3;
                let school = if last && m.turn.is_multiple_of(2) {
                    CYCLE[(m.turn / 2) as usize % 3]
                } else {
                    CYCLE[m.quarter as usize]
                };
                if m.turn.is_multiple_of(3) {
                    Strike::new(
                        Area::Line {
                            len: 15.,
                            half: 0.8,
                        },
                        1.3,
                        36. * e.power,
                    )
                    .by(id)
                    .toward(dir)
                    .hits(60., 0.)
                    .covered()
                    .spawn(&mut commands, pos);
                    e.pattern = Cast;
                    e.timer = 1.3;
                    m.dives = 2;
                } else {
                    match school {
                        Rune::Fire if m.turn % 2 == 0 => breath(&mut commands, id, e, pos, dir),
                        Rune::Fire => {
                            embers(&mut commands, id, e, m, &alive, 5, Rune::Fire, false);
                        }
                        Rune::Earth if m.turn % 2 == 0 => {
                            stomp(&mut commands, id, e, pos, true);
                        }
                        Rune::Earth => {
                            embers(&mut commands, id, e, m, &alive, 4, Rune::Earth, false);
                        }
                        Rune::Water => lanes(&mut commands, id, e, m, &terrain, prey, 1.5),
                        Rune::Air => {
                            e.pattern = Cast;
                            e.timer = 1.1;
                            m.dives = 0;
                        }
                    }
                }
            }
            BossKind::Caldeira => {}
        }
    }
}

/// O que sai no fim do preparo, para os ataques de projétil.
fn release(
    commands: &mut Commands,
    id: Entity,
    e: &mut Enemy,
    m: &mut Mind,
    kind: BossKind,
    pos: Vec2,
    prey: Vec2,
) {
    let aim = (prey - pos).try_normalize().unwrap_or(e.facing);
    let fan = |commands: &mut Commands, n: i32, spread: f32, speed: f32, damage: f32, rune| {
        for i in 0..n {
            let a = (i as f32 - (n - 1) as f32 * 0.5) * spread;
            let d = Vec2::from_angle(a).rotate(aim);
            Bolt::fire(commands, id, pos + d * 1.6, d, speed, damage, Some(rune));
        }
    };
    match kind {
        BossKind::Mare if m.turn % 4 == 2 => fan(commands, 3, 0.3, 5., 18. * e.power, Rune::Water),
        BossKind::Zefira if m.turn % 4 == 1 => fan(commands, 5, 0.24, 8., 15. * e.power, Rune::Air),
        BossKind::Zefira if m.turn % 4 == 2 => {
            for s in [-1., 1.] {
                let d = Vec2::from_angle(s * 0.9).rotate(aim);
                Bolt::chase(
                    commands,
                    id,
                    pos + d * 1.6,
                    d,
                    12. * e.power,
                    Some(Rune::Air),
                );
            }
        }
        BossKind::Aurelia if m.dives == 0 && e.affinity == Some(Rune::Air) => {
            fan(commands, 5, 0.24, 8., 15. * e.power, Rune::Air);
        }
        _ => {}
    }
    m.dives = 0;
}

fn breath(commands: &mut Commands, id: Entity, e: &mut Enemy, pos: Vec2, dir: Vec2) {
    Strike::new(
        Area::Cone {
            len: 7.5,
            cos: 0.766,
        },
        1.3,
        36. * e.power,
    )
    .by(id)
    .toward(dir)
    .element(Some(Rune::Fire))
    .hits(52., 0.)
    .covered()
    .spawn(commands, pos);
    e.pattern = Pattern::Cast;
    e.timer = 1.3;
}

/// Impactos espalhados perto dos heróis. Com `rubble`, viram cobertura.
#[allow(clippy::too_many_arguments)]
fn embers(
    commands: &mut Commands,
    id: Entity,
    e: &mut Enemy,
    m: &mut Mind,
    prey: &[Vec2],
    count: u32,
    rune: Rune,
    rubble: bool,
) {
    for i in 0..count {
        let target = prey[i as usize % prey.len()];
        let spread = if (i as usize) < prey.len() {
            0.
        } else {
            2.2 + m.roll() * 1.8
        };
        let at = target + Vec2::from_angle(m.roll() * TAU) * spread;
        let mut s = Strike::new(Area::Circle(1.3), 1.15 + 0.14 * i as f32, 18. * e.power)
            .by(id)
            .element(Some(rune))
            .hits(30., 0.);
        s.rubble = rubble;
        s.spawn(commands, at);
    }
    e.pattern = Pattern::Cast;
    e.timer = 1.1;
}

fn stomp(commands: &mut Commands, id: Entity, e: &mut Enemy, pos: Vec2, double: bool) {
    let rune = Some(Rune::Earth);
    Strike::new(Area::Circle(3.4), 1.2, 36. * e.power)
        .by(id)
        .element(rune)
        .hits(60., 0.)
        .pushing(1.5)
        .spawn(commands, pos);
    if double {
        Strike::new(
            Area::Ring {
                inner: 3.6,
                outer: 6.6,
            },
            2.1,
            30. * e.power,
        )
        .by(id)
        .element(rune)
        .hits(40., 0.)
        .spawn(commands, pos);
    }
    e.pattern = Pattern::Cast;
    e.timer = if double { 2.1 } else { 1.2 };
}

/// Ondas em faixas com um vão seguro perto de um herói.
fn lanes(
    commands: &mut Commands,
    id: Entity,
    e: &mut Enemy,
    m: &mut Mind,
    terrain: &Terrain,
    prey: Vec2,
    delay: f32,
) {
    const N: i32 = 6;
    let half = terrain.half();
    let width = half.x * 2. / N as f32;
    let mine = (((prey.x + half.x) / width) as i32).clamp(0, N - 1);
    let side = if m.roll() < 0.5 { -1 } else { 1 };
    let safe = if (0..N).contains(&(mine + side)) {
        mine + side
    } else {
        mine - side
    };
    for i in (0..N).filter(|i| *i != safe) {
        let x = -half.x + (i as f32 + 0.5) * width;
        Strike::new(
            Area::Line {
                len: half.y * 2.,
                half: width * 0.5 - 0.32,
            },
            delay,
            30. * e.power,
        )
        .by(id)
        .toward(Vec2::Y)
        .element(Some(Rune::Water))
        .hits(24., 0.)
        .spawn(commands, Vec2::new(x, -half.y));
    }
    e.pattern = Pattern::Cast;
    e.timer = delay;
}

fn bite(commands: &mut Commands, id: Entity, e: &mut Enemy, prey: Vec2) {
    Strike::new(Area::Circle(2.4), 1.1, 36. * e.power)
        .by(id)
        .element(Some(Rune::Water))
        .hits(60., 0.)
        .spawn(commands, prey);
    e.pattern = Pattern::Cast;
    e.timer = 1.1;
}

fn dive(commands: &mut Commands, id: Entity, e: &mut Enemy, m: &mut Mind, pos: Vec2, prey: Vec2) {
    let dir = (prey - pos).try_normalize().unwrap_or(e.facing);
    e.facing = dir;
    m.rush = dir * 20.;
    Strike::new(
        Area::Line {
            len: 10.,
            half: 1.25,
        },
        1.2,
        36. * e.power,
    )
    .by(id)
    .toward(dir)
    .element(Some(Rune::Air))
    .hits(60., 0.)
    .spawn(commands, pos);
    e.pattern = Pattern::Cast;
    e.timer = 1.2;
}
