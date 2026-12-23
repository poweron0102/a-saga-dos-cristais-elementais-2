//! Conduz os objetivos de uma fase: ondas, portões, pontos de retorno e chefes.
use super::{
    Progress, Sector,
    script::{After, Cinema},
    stages::{Goal, Stage, Then, Wave, stage},
    terrain::{self, Gate, Geyser, Phase, Plate, Totem, Weather},
};
use crate::game::{
    Tick, bosses,
    combat::Pulse,
    constructs::grid::BlockKind,
    decay,
    enemies::{BossKind, Enemy, Kind, spawn},
    heroes::{Hero, survival::Vitality},
    intent::ControlMode,
    maps::Terrain,
    persistence::Loadout,
    tutorial::Run,
};
use bevy::prelude::*;

pub fn plugin(app: &mut App) {
    app.add_systems(
        FixedUpdate,
        advance
            .in_set(Tick::Progress)
            .after(crate::game::tutorial::ProgressStep),
    );
}

type Party<'w, 's> = Query<'w, 's, (&'static Transform, &'static mut Vitality, &'static Hero)>;

#[allow(clippy::too_many_arguments)]
fn advance(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut run: ResMut<Run>,
    mut terrain: ResMut<Terrain>,
    mut weather: ResMut<Weather>,
    mut progress: ResMut<Progress>,
    mut cinema: ResMut<Cinema>,
    mode: Res<ControlMode>,
    gear: Res<Loadout>,
    mut heroes: Party,
    enemies: Query<&Enemy>,
    totems: Query<(&Totem, &Phase)>,
    plates: Query<(&Plate, &Phase)>,
    mut doors: Query<(Entity, &Gate, &Transform)>,
    mut geysers: Query<&mut Geyser>,
) {
    let Some(stage) = stage(run.room) else {
        return;
    };
    if run.cleared {
        return;
    }
    let dt = time.delta_secs();
    let step = &stage.steps[run.step];
    let leader = heroes
        .iter()
        .find(|(_, v, h)| mode.human(h.id) && v.downed.is_none())
        .or_else(|| heroes.iter().find(|(_, v, _)| v.downed.is_none()))
        .map(|(t, ..)| t.translation.xz());
    let Some(leader) = leader else {
        return;
    };
    // Respiro na entrada e depois de uma derrota: a onda espera a dupla avançar.
    if run.rest {
        let from = run.anchor.map_or(terrain.spawn, |a| a.1);
        run.rest = leader.distance(from) < if run.step == 0 { 5. } else { 1.5 };
    }
    if !run.started {
        run.started = true;
        run.wave = 0;
        run.hold = 0.;
        run.locks = match step.goal {
            Goal::Locks(m) => vec![false; m.len()],
            _ => vec![],
        };
        // Trancas pedem prisma. Avisa antes que alguém procure sem ter como.
        if matches!(step.goal, Goal::Locks(_))
            && !gear.advanced.iter().any(|g| g.has(BlockKind::CrystalPrism))
        {
            run.notify("Falta um prisma   •   Oficina (Tab / Select), modelo Prisma");
        }
        // Ponto de retorno: onde a dupla estava, se for chão firme.
        if run.step > 0
            && run.anchor.is_none_or(|a| a.0 != run.step)
            && terrain.fits(leader, 0.6)
            && terrain.tile_at(leader) != b'i'
        {
            run.anchor = Some((run.step, leader));
        }
    }
    let alive = enemies.iter().filter(|e| e.kind != Kind::Dummy).count();
    let done = match step.goal {
        Goal::Cross(row) => heroes
            .iter()
            .any(|(t, ..)| terrain.cell(t.translation.xz()).y <= row),
        Goal::Waves(waves) => {
            // A próxima onda entra quando resta um inimigo. Quem veio só, luta só.
            let crowd = run.wave > 0 && waves[run.wave - 1].iter().map(|w| w.1).sum::<u8>() > 1;
            if run.rest {
                false
            } else if run.wave < waves.len() && alive <= usize::from(crowd) {
                let last = run.step + 1 == stage.steps.len() && run.wave + 1 == waves.len();
                reinforce(
                    &mut commands,
                    &terrain,
                    &progress,
                    stage,
                    waves[run.wave],
                    leader,
                    run.wave == 0,
                    last,
                );
                run.wave += 1;
                false
            } else {
                run.wave == waves.len() && alive == 0
            }
        }
        Goal::Boss(kind) => {
            if run.wave == 0 {
                // Só desperta quando a dupla entra na arena.
                if terrain.cell(leader).y <= terrain.size.y - 6 {
                    run.wave = 1;
                    let at = match kind {
                        BossKind::Mare => terrain.marks(b'1').next().unwrap_or(Vec2::ZERO),
                        BossKind::Aurelia => Vec2::new(0., -7.),
                        _ => Vec2::new(0., -5.),
                    };
                    awaken(&mut commands, &progress, *mode, run.room, kind, at);
                    if progress.witness(&format!("chefe-{}", run.room)) {
                        cinema.play(super::script::boss_intro(kind, at), After::Nothing);
                    }
                }
                false
            } else {
                alive == 0
            }
        }
        Goal::Plates(_, hold) => {
            if terrain::solved(step.goal, run.step, &totems, &plates, &run) {
                run.hold += dt;
            } else {
                decay(&mut run.hold, dt * 1.5);
            }
            run.hold >= hold
        }
        goal => terrain::solved(goal, run.step, &totems, &plates, &run),
    };
    run.engaged = match step.goal {
        Goal::Waves(_) => run.wave > 0 && !done,
        Goal::Boss(_) => run.wave > 0 && !done,
        _ => alive > 0,
    };
    if !done {
        return;
    }
    match step.then {
        Then::Nothing => {}
        Then::Open(mark) => {
            for (id, gate, at) in &mut doors {
                if gate.0 == mark {
                    let cell = terrain.cell(at.translation.xz());
                    terrain.set(cell, b's');
                    Pulse::ring(&mut commands, at.translation.xz(), 1.8, 0x7dffc0);
                    commands.entity(id).despawn();
                }
            }
            run.notify("Passagem aberta");
        }
        Then::Calm(group) => {
            for mut g in &mut geysers {
                if g.group == group {
                    g.calm = true;
                }
            }
            run.notify("Gêiseres desligados");
        }
        Then::Wind(d) => {
            weather.wind = Some(d);
            run.notify("O vento mudou de direção");
        }
        Then::Drain => {
            terrain::drain(&mut terrain);
            run.drained = true;
            run.notify("A comporta abriu e o canal secou");
        }
    }
    run.step += 1;
    run.started = false;
    run.rest = false;
    if run.room == super::REACTOR && run.step + 1 == stage.steps.len() {
        for (at, mut v, _) in &mut heroes {
            if v.downed.is_none() {
                v.hp = v.max;
                Pulse::ring(&mut commands, at.translation.xz(), 2.4, 0x7dffc0);
            }
        }
        run.notify("As quatro cores curam a dupla");
    }
    if run.step < stage.steps.len() {
        return;
    }
    run.step = stage.steps.len() - 1;
    run.started = true;
    run.engaged = false;
    run.cleared = true;
    let room = run.room;
    let prize = progress.complete(room);
    run.notify(if prize > 0 {
        format!("Fase concluída   •   +{prize} Fragmentos")
    } else {
        "Fase concluída".into()
    });
    if let Goal::Boss(kind) = step.goal {
        let sector = Sector::of(room);
        let after = After::Room(super::VILLAGE);
        let key = format!("vitoria-{room}");
        if progress.witness(&key) {
            cinema.play(super::script::boss_defeat(kind, sector), after);
        } else {
            cinema.play(super::script::boss_again(kind), after);
        }
    }
}

/// Escala um inimigo pela fase e pelo progresso.
pub fn scaled(progress: &Progress, room: u8, kind: Kind, index: usize) -> Enemy {
    let mut e = Enemy::of(kind);
    let (hp, damage) = progress.threat(room);
    let hp = match kind {
        Kind::Boss(BossKind::Aurelia) => 1.,
        Kind::Boss(_) => hp,
        // As ondas da campanha duram um pouco mais que as do prólogo.
        _ => hp * 1.35,
    };
    // O bônus de dano da dupla entra aqui: menos vida em vez de contas em cada golpe.
    e.max = e.max * hp / progress.power();
    e.hp = e.max;
    e.power = damage;
    if !e.boss {
        e.affinity = match Sector::of(room) {
            Some(s) => Some(s.rune()),
            None if room >= super::REACTOR => Some(Sector::ALL[index % 4].rune()),
            None => None,
        };
    }
    e.arrive = 0.7;
    e.timer = 0.8 + 0.35 * (index % 4) as f32;
    e
}

fn awaken(
    commands: &mut Commands,
    progress: &Progress,
    mode: ControlMode,
    room: u8,
    kind: BossKind,
    at: Vec2,
) {
    let mut boss = scaled(progress, room, Kind::Boss(kind), 0);
    if mode == ControlMode::LocalCoop {
        boss.max *= 1.15;
        boss.hp = boss.max;
    }
    boss.arrive = 1.;
    boss.timer = 1.6;
    let id = spawn(commands, at, boss);
    commands.entity(id).insert(bosses::Mind::default());
}

fn reinforce(
    commands: &mut Commands,
    terrain: &Terrain,
    progress: &Progress,
    stage: &Stage,
    wave: Wave,
    leader: Vec2,
    first: bool,
    last: bool,
) {
    let mut list: Vec<(Kind, bool)> = wave
        .iter()
        .flat_map(|&(k, n)| (0..n).map(move |_| (k, false)))
        .collect();
    // Quem volta mais forte encontra um pouco mais de companhia na última onda.
    if last && Sector::of(stage.room).is_some() {
        match progress.count() {
            0 => {}
            1 => list.push((Kind::Automaton, false)),
            n => {
                list.push((Kind::Automaton, n >= 3));
                list.push((Kind::Shooter, false));
            }
        }
    }
    list.truncate(7);
    // Surge em pontos marcados, alcançáveis e a uma distância justa.
    let reach = terrain.reachable(leader);
    let marks: Vec<Vec2> = terrain.marks(b'e').filter(|p| reach.contains(p)).collect();
    // A primeira onda vem da frente, nunca pelas costas de quem acabou de chegar.
    let mut spots: Vec<Vec2> = marks
        .iter()
        .copied()
        .filter(|p| first && p.y < leader.y - 7. && p.distance(leader) < 26.)
        .collect();
    if spots.len() < 2 {
        spots = marks;
        spots.retain(|p| (4.5..15.).contains(&p.distance(leader)));
    }
    if spots.len() < 2 {
        spots.extend(
            reach
                .iter()
                .filter(|p| (5.5..10.).contains(&p.distance(leader))),
        );
    }
    if spots.is_empty() {
        spots.push(leader);
    }
    spots.sort_by(|a, b| {
        a.distance_squared(leader)
            .total_cmp(&b.distance_squared(leader))
    });
    let stride = (spots.len() / list.len().max(1)).max(1);
    for (i, (kind, elite)) in list.into_iter().enumerate() {
        let mut pos = spots[(i * stride) % spots.len()];
        if i * stride >= spots.len() {
            let nudge = Vec2::from_angle(i as f32 * 2.1) * 0.7;
            if terrain.fits(pos + nudge, 0.4) {
                pos += nudge;
            }
        }
        let mut e = scaled(progress, stage.room, kind, i);
        e.arrive += 0.12 * i as f32;
        if elite {
            e.elite = true;
            e.max *= 1.8;
            e.hp = e.max;
            e.power *= 1.2;
        }
        Pulse::ring(commands, pos, 1.4, 0xff5470);
        spawn(commands, pos, e);
    }
}
