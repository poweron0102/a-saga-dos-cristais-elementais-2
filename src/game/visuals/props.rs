//! Objetos vivos das fases: avisos de ataque, gêiseres, gelo, rochas, portões,
//! totens, placas, vento, moradores e portais da vila.
use super::{
    Look, Model,
    art::{Shape::*, *},
    creatures, foes, ground_shadow, motion,
    surfaces::*,
};
use crate::game::{
    campaign::{
        Progress, REACTOR, Sector,
        terrain::{Frost, Gate, Geyser, Memory, Phase, Plate, Relic, Rock, Totem, Weather},
        village::{Doorway, News, Npc, NpcId, news},
    },
    combat::tint,
    enemies::{BossKind, Enemy, Fallen, Kind},
    ground,
    hazards::{Area, Bolt, Strike},
    heroes::Hero,
    magic::{Effect, resolve_element},
    maps::Terrain,
    tutorial::{Lock, Run},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Vermelho reservado ao perigo. Nenhuma magia da dupla usa esta cor no chão.
pub const DANGER: u32 = 0xff2d55;
pub const SAFE: u32 = 0x54ffac;

/// Peças que mudam conforme o estado do objeto pai.
#[derive(Component, Clone, Copy)]
pub(super) enum Part {
    /// Miolo da marca, que cresce até o impacto.
    Fill,
    /// Anel que percorre marcas grandes ou vazadas.
    Sweep,
    Flame(f32),
    GeyserRim,
    GeyserWarn,
    GeyserCap,
    IceCrack,
    TotemLight,
    TotemHint,
    PlateOn,
    LockLight,
    Slab(u8),
    Ward,
    Water(bool),
    News(News),
    DoorOpen,
    Gale(f32),
}

fn flat() -> Quat {
    pitch(-FRAC_PI_2)
}

#[allow(clippy::type_complexity)]
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Fresh<'w, 's> {
    strikes: Query<'w, 's, (Entity, &'static Strike, &'static Transform), Added<Strike>>,
    bolts: Query<'w, 's, (Entity, &'static Bolt), Added<Bolt>>,
    geysers: Query<'w, 's, Entity, Added<Geyser>>,
    frosts: Query<'w, 's, Entity, Added<Frost>>,
    rocks: Query<'w, 's, (Entity, &'static Transform), Added<Rock>>,
    gates: Query<'w, 's, Entity, Added<Gate>>,
    totems: Query<'w, 's, (Entity, &'static Totem), Added<Totem>>,
    plates: Query<'w, 's, Entity, Added<Plate>>,
    locks: Query<'w, 's, (Entity, &'static Lock), (Added<Lock>, With<Phase>)>,
    memories: Query<'w, 's, Entity, Added<Memory>>,
    relics: Query<'w, 's, Entity, Added<Relic>>,
    npcs: Query<'w, 's, (Entity, &'static Npc), Added<Npc>>,
    doors: Query<'w, 's, (Entity, &'static Doorway), Added<Doorway>>,
    fallen: Query<'w, 's, (Entity, &'static Fallen), Added<Fallen>>,
    enemies: Query<'w, 's, (Entity, &'static Enemy), Added<Enemy>>,
}

pub(super) fn build(mut p: Painter, fresh: Fresh, run: Res<Run>, terrain: Res<Terrain>) {
    for (e, s, at) in &fresh.strikes {
        omen(&mut p, e, s);
        if s.cover_all() {
            shelters(&mut p, e, at.translation.xz(), &terrain);
        }
    }
    for (e, b) in &fresh.bolts {
        bolt(&mut p, e, b);
    }
    for e in &fresh.geysers {
        geyser(&mut p, e);
    }
    for e in &fresh.frosts {
        let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
        p.commands.entity(m.entity).insert(Part::IceCrack);
        p.piece(m, Box, 0xbfeaff | ICE, Vec3::Y * -0.2, v(1.98, 0.4, 1.98));
        p.piece(m, Box, 0xf2fdff, v(0.3, 0.006, 0.2), v(0.7, 0.012, 0.06));
        p.part(
            m,
            Box,
            0xf2fdff,
            v(-0.3, 0.006, -0.4),
            v(0.5, 0.012, 0.05),
            yaw(0.8),
        );
    }
    for (e, at) in &fresh.rocks {
        rock(&mut p, e, at.translation);
    }
    for e in &fresh.gates {
        gate(&mut p, e);
    }
    for (e, t) in &fresh.totems {
        totem(&mut p, e, t.effect);
    }
    for e in &fresh.plates {
        plate(&mut p, e);
    }
    for (e, l) in &fresh.locks {
        lock(&mut p, e, l.0, run.room);
    }
    for e in &fresh.memories {
        memory(&mut p, e);
    }
    for e in &fresh.relics {
        let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
        p.piece(
            m,
            Tube,
            0x8d86b4 | MARBLE,
            v(0., 0.14, 0.),
            v(1.7, 0.28, 1.7),
        );
        p.piece(m, Tube, GOLD, v(0., 0.32, 0.), v(1.3, 0.1, 1.3));
        for i in 0..3 {
            let a = i as f32 * TAU / 3.;
            p.part(
                m,
                Point,
                BRASS,
                v(a.sin() * 0.5, 0.66, a.cos() * 0.5),
                v(0.22, 0.8, 0.22),
                yaw(a) * pitch(-0.3),
            );
        }
        p.gem(m, 0xe6d4ff, v(0., 1.25, 0.), 0.86);
    }
    for (e, n) in &fresh.npcs {
        npc(&mut p, e, n.id);
    }
    for (e, d) in &fresh.doors {
        doorway(&mut p, e, *d);
    }
    for (e, f) in &fresh.fallen {
        let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
        foes::paint(&mut p, m, f.kind, f.affinity, f.elite);
        p.commands
            .entity(m.entity)
            .insert((Model(e), motion::Motion::default()));
    }
    for (e, enemy) in &fresh.enemies {
        match enemy.kind {
            Kind::Boss(BossKind::Bragao) => {
                for i in 0..3 {
                    let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
                    foes::slab(&mut p, m, i);
                    p.commands.entity(m.entity).insert(Part::Slab(i as u8));
                }
            }
            Kind::Boss(BossKind::Aurelia) => {
                for (i, c) in foes::PRISM.into_iter().enumerate() {
                    let orb = p.solo(
                        e,
                        Ball,
                        c | GLOW | GLASS,
                        Vec3::Y * 2.2,
                        Vec3::splat(4.4),
                        Quat::IDENTITY,
                    );
                    p.commands
                        .entity(orb)
                        .insert((Part::Ward, WardColor(i), Visibility::Hidden));
                }
            }
            _ => {}
        }
    }
    p.flush();
}

#[derive(Component)]
pub(super) struct WardColor(usize);

/// Marca no chão. A borda branca aparece sobre qualquer piso.
fn omen(p: &mut Painter, e: Entity, s: &Strike) {
    let (c, edge) = if s.ally {
        (s.effect.map_or(GOLD, tint), 0xfff2c8)
    } else {
        (DANGER, 0xffffff)
    };
    let base = v(0., 0.05, 0.);
    let turn = yaw((-s.dir.x).atan2(-s.dir.y));
    let fill = |p: &mut Painter, shape, at: Vec3, scale: Vec3, rot: Quat, part: Part| {
        let id = p.solo(e, shape, c | GLASS | GLOW, at, scale, rot);
        p.commands.entity(id).insert(part);
    };
    match s.area {
        Area::Circle(r) if r > 9. => {
            // Tudo é atingido, então tudo fica tingido. Um anel mede o tempo.
            p.solo(e, Disc, c | GLASS, base * 0.7, Vec3::splat(r * 2.), flat());
            fill(p, Hoop, base, Vec3::ONE, flat(), Part::Sweep);
            p.solo(e, Hoop, edge | GLOW, base, v(r * 2., r * 2., 1.), flat());
        }
        Area::Circle(r) => {
            fill(p, Disc, base, Vec3::splat(r * 2.), flat(), Part::Fill);
            p.solo(e, Disc, c | GLASS, base * 0.7, Vec3::splat(r * 2.), flat());
            p.solo(
                e,
                Hoop,
                edge | GLOW,
                base * 1.2,
                v(r * 2., r * 2., 1.),
                flat(),
            );
        }
        Area::Ring { inner, outer } => {
            p.solo(
                e,
                Band,
                c | GLASS | GLOW,
                base,
                v(outer * 2., outer * 2., 1.),
                flat(),
            );
            for r in [inner, outer] {
                p.solo(
                    e,
                    Hoop,
                    edge | GLOW,
                    base * 1.2,
                    v(r * 2., r * 2., 1.),
                    flat(),
                );
            }
            fill(p, Hoop, base * 1.4, Vec3::ONE, flat(), Part::Sweep);
        }
        Area::Cone { len, .. } => {
            let rot = turn * flat();
            p.solo(e, ConeArea, c | GLASS, base * 0.7, Vec3::splat(len), rot);
            fill(p, ConeArea, base, Vec3::splat(len), rot, Part::Fill);
            for s in [-1., 1.] {
                let d = turn * yaw(s * 0.75_f32.acos()) * Vec3::NEG_Z;
                p.solo(
                    e,
                    Box,
                    edge | GLOW,
                    base * 1.2 + d * len * 0.5,
                    v(0.07, 0.01, len),
                    turn * yaw(s * 0.75_f32.acos()),
                );
            }
        }
        Area::Line { len, half } => {
            let d = ground(s.dir, 0.);
            let mid = base + d * len * 0.5;
            p.solo(
                e,
                Box,
                c | GLASS,
                mid * v(1., 0.7, 1.),
                v(half * 2., 0.01, len),
                turn,
            );
            fill(p, Box, mid, v(half * 2., 0.01, len), turn, Part::Fill);
            for s in [-1., 1.] {
                let side = turn * Vec3::X * s * half;
                p.solo(e, Box, edge | GLOW, mid + side, v(0.08, 0.02, len), turn);
            }
            for k in [0., 1.] {
                p.solo(
                    e,
                    Box,
                    edge | GLOW,
                    base + d * len * k,
                    v(half * 2., 0.02, 0.08),
                    turn,
                );
            }
        }
    }
}

/// Cor de abrigo, longe de qualquer marca de perigo.
const SHELTER: u32 = 0x35f0d0;

/// Faixa segura atrás de cada pilar, na direção oposta à explosão.
fn shelters(p: &mut Painter, e: Entity, origin: Vec2, terrain: &Terrain) {
    let open = |c: IVec2| !crate::game::maps::solid(terrain.tile(c));
    for (at, tile) in terrain.cells() {
        let cell = terrain.cell(at);
        let pillar = tile == b'#'
            && [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
                .into_iter()
                .all(|d| open(cell + d));
        let d = at - origin;
        if !pillar || d.length() > 15. {
            continue;
        }
        let dir = d.normalize_or(Vec2::Y);
        let mid = d + dir * 3.;
        let turn = yaw((-dir.x).atan2(-dir.y));
        let mut slab = |at: Vec3, scale: Vec3, ink: u32| {
            p.solo(e, Box, ink, ground(mid, 0.075) + turn * at, scale, turn);
        };
        slab(Vec3::ZERO, v(1.6, 0.01, 4.), SHELTER | GLASS | GLOW);
        // Contorno e listras opacos: o ciano translúcido some sobre o carmim.
        for s in [-1., 1.] {
            slab(v(s * 0.8, 0.01, 0.), v(0.12, 0.02, 4.), SHELTER | GLOW);
            slab(v(0., 0.01, s * 2.), v(1.7, 0.02, 0.12), SHELTER | GLOW);
            slab(v(0., 0.01, s * 0.7), v(1., 0.02, 0.16), SHELTER | GLOW);
        }
    }
}

fn bolt(p: &mut Painter, e: Entity, b: &Bolt) {
    let c = b.rune.map_or(0xff7a5a, |r| tint(resolve_element(r, None)));
    if b.homing > 0. {
        // Tornado: anéis empilhados que giram fora de fase.
        for i in 0..5 {
            let d = 0.6 + i as f32 * 0.34;
            let ring = p.solo(
                e,
                Hoop,
                c | GLOW | GLASS,
                v(0., -0.9 + i as f32 * 0.45, 0.),
                v(d, d, 6.),
                flat(),
            );
            p.commands.entity(ring).insert(Part::Flame(i as f32));
        }
        p.solo(
            e,
            Halo,
            c | GLOW | GLASS,
            Vec3::ZERO,
            Vec3::splat(2.6),
            billboard(),
        );
        return;
    }
    p.solo(
        e,
        Orb,
        c | GLOW,
        Vec3::ZERO,
        Vec3::splat(b.size * 1.5),
        Quat::IDENTITY,
    );
    p.solo(
        e,
        Orb,
        DANGER | GLOW | GLASS,
        Vec3::ZERO,
        Vec3::splat(b.size * 2.3),
        Quat::IDENTITY,
    );
    p.solo(
        e,
        Halo,
        c | GLOW | GLASS,
        Vec3::ZERO,
        Vec3::splat(b.size * 5.),
        billboard(),
    );
    let back = -ground(b.dir, 0.);
    for i in 1..=2 {
        p.solo(
            e,
            Orb,
            c | GLOW | GLASS,
            back * 0.28 * i as f32,
            Vec3::splat(b.size * (1.2 - 0.35 * i as f32)),
            Quat::IDENTITY,
        );
    }
}

fn geyser(p: &mut Painter, e: Entity) {
    let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
    p.piece(
        m,
        Tube,
        0x6a5560 | ROCK,
        v(0., 0.02, 0.),
        v(1.72, 0.1, 1.72),
    );
    p.piece(m, Tube, IRON, v(0., 0.06, 0.), v(1.34, 0.08, 1.34));
    p.piece(m, Tube, 0x351d20, v(0., 0.085, 0.), v(1.1, 0.05, 1.1));
    for k in -1..=1 {
        p.piece(
            m,
            Box,
            IRON,
            v(k as f32 * 0.34, 0.12, 0.),
            v(0.09, 0.05, 1.12),
        );
    }
    // Três estados com três formas, não só três cores.
    let rim = p.solo(
        e,
        Hoop,
        0xff9a3c | GLOW,
        v(0., 0.13, 0.),
        v(1.5, 1.5, 1.),
        flat(),
    );
    p.commands.entity(rim).insert(Part::GeyserRim);
    let warn = p.solo(
        e,
        Disc,
        DANGER | GLOW | GLASS,
        v(0., 0.15, 0.),
        Vec3::ONE,
        flat(),
    );
    p.commands.entity(warn).insert(Part::GeyserWarn);
    for (i, c) in [0xff5a1e, 0xffb03a, 0xffe48a].into_iter().enumerate() {
        let fire = p.solo(e, Point, c | GLOW, Vec3::Y, v(1., 2., 1.), Quat::IDENTITY);
        p.commands.entity(fire).insert(Part::Flame(10. + i as f32));
    }
    let cap = p.node(e, Vec3::ZERO, Quat::IDENTITY);
    p.piece(
        cap,
        Tube,
        0xa9e4f2 | ICE,
        v(0., 0.13, 0.),
        v(1.22, 0.12, 1.22),
    );
    for i in 0..5 {
        let a = i as f32 * TAU / 5.;
        p.part(
            cap,
            Point,
            0xd8f6ff,
            v(a.sin() * 0.42, 0.28, a.cos() * 0.42),
            v(0.22, 0.36, 0.22),
            roll(-a.sin() * 0.5) * pitch(a.cos() * 0.5),
        );
    }
    p.commands
        .entity(cap.entity)
        .insert((Part::GeyserCap, Visibility::Hidden));
}

fn rock(p: &mut Painter, e: Entity, at: Vec3) {
    let seed = noise(at.x as i32 + 7, at.z as i32 + 3);
    let m = p.actor(e, Vec3::ZERO, yaw((seed % 7) as f32));
    let c = 0xb7a88c | ROCK;
    p.piece(m, Box, c, v(0., 0.62, 0.), v(1.46, 1.24, 1.4));
    p.part(m, Box, c, v(0.42, 0.42, 0.5), v(0.86, 0.84, 0.8), yaw(0.5));
    p.part(
        m,
        Box,
        c,
        v(-0.44, 0.36, -0.46),
        v(0.8, 0.72, 0.84),
        yaw(-0.4),
    );
    p.part(
        m,
        Box,
        c,
        v(-0.14, 1.32, 0.1),
        v(0.96, 0.4, 0.9),
        yaw(0.3) * roll(0.12),
    );
    // Rachaduras claras: diferencia do que não quebra.
    for (x, y, a, h) in [
        (0.1, 0.7, 0.5, 0.9),
        (-0.3, 0.5, -0.7, 0.6),
        (0.4, 1., -0.3, 0.5),
    ] {
        for back in [1., -1.] {
            p.part(
                m,
                Box,
                0xffd98a | GLOW,
                v(x, y, 0.71 * back),
                v(0.055, h, 0.03),
                roll(a),
            );
        }
    }
}

fn gate(p: &mut Painter, e: Entity) {
    let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
    p.piece(m, Box, IRON, v(0., 0.1, 0.), v(2., 0.2, 0.6));
    p.piece(m, Box, IRON, v(0., 2.1, 0.), v(2., 0.26, 0.5));
    for i in 0..5 {
        let x = -0.8 + i as f32 * 0.4;
        p.piece(m, Tube, STEEL, v(x, 1.1, 0.), v(0.15, 2., 0.15));
        p.piece(m, Point, BRASS, v(x, 2.4, 0.), v(0.2, 0.4, 0.2));
    }
    p.piece(m, Box, BRASS, v(0., 1.15, 0.), v(2., 0.16, 0.26));
    p.part(
        m,
        Box,
        ORANGE | GLOW,
        v(0., 1.15, 0.16),
        v(0.26, 0.26, 0.06),
        roll(0.785),
    );
}

fn totem(p: &mut Painter, e: Entity, effect: Effect) {
    let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
    p.piece(m, Box, 0x9d97b0 | SLATE, v(0., 0.16, 0.), v(1.3, 0.32, 1.3));
    p.piece(m, Skirt, 0x8a86a6 | BRICK, v(0., 0.74, 0.), v(1., 0.9, 1.));
    p.piece(m, Box, GOLD, v(0., 1.2, 0.), v(0.8, 0.12, 0.8));
    // Uma pedra por runa: a receita está no próprio objeto.
    let runes: Vec<u32> = effect
        .runes()
        .into_iter()
        .flatten()
        .map(|r| tint(resolve_element(r, None)))
        .collect();
    let n = runes.len() as f32;
    for (i, c) in runes.iter().enumerate() {
        let x = (i as f32 - (n - 1.) * 0.5) * 0.52;
        p.gem(m, *c, v(x, 1.62, 0.), 0.42);
    }
    let light = p.node(e, Vec3::ZERO, Quat::IDENTITY);
    let c = tint(effect);
    p.halo(light, c, v(0., 1.7, 0.), 4.6);
    p.piece(
        light,
        Tube,
        c | GLOW | GLASS,
        v(0., 3.2, 0.),
        v(0.7, 3.4, 0.7),
    );
    p.commands
        .entity(light.entity)
        .insert((Part::TotemLight, Visibility::Hidden));
    let hint = p.solo(e, Hoop, c | GLOW, v(0., 0.05, 0.), v(2.6, 2.6, 1.), flat());
    p.commands.entity(hint).insert(Part::TotemHint);
}

fn plate(p: &mut Painter, e: Entity) {
    let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
    p.piece(m, Box, IRON, v(0., 0.03, 0.), v(1.86, 0.06, 1.86));
    p.piece(m, Box, 0xc9b27c | PLATE, v(0., 0.07, 0.), v(1.6, 0.06, 1.6));
    p.ring(m, GOLD, v(0., 0.11, 0.), 1.3);
    p.part(
        m,
        Box,
        0xffe0a0 | GLOW,
        v(0., 0.105, 0.),
        v(0.4, 0.02, 0.4),
        yaw(0.785),
    );
    let on = p.node(e, Vec3::ZERO, Quat::IDENTITY);
    p.ring(on, SAFE | GLOW, v(0., 0.13, 0.), 1.5);
    p.part(
        on,
        Box,
        SAFE | GLOW,
        v(0., 0.12, 0.),
        v(0.46, 0.03, 0.46),
        yaw(0.785),
    );
    p.halo(on, SAFE, v(0., 0.4, 0.), 2.8);
    p.commands
        .entity(on.entity)
        .insert((Part::PlateOn, Visibility::Hidden));
}

fn lock(p: &mut Painter, e: Entity, index: usize, room: u8) {
    let c = if room >= REACTOR {
        foes::PRISM[index % 4]
    } else {
        Sector::of(room).map_or(AQUA, Sector::color)
    };
    // A tranca nasce a 1 unidade do chão.
    let m = p.actor(e, -Vec3::Y, Quat::IDENTITY);
    p.piece(m, Skirt, BRASS, v(0., 0.3, 0.), v(1.3, 0.6, 1.3));
    p.piece(m, Tube, IRON, v(0., 0.66, 0.), v(0.8, 0.16, 0.8));
    for i in 0..3 {
        let a = i as f32 * TAU / 3.;
        p.part(
            m,
            Point,
            GOLD,
            v(a.sin() * 0.44, 1.06, a.cos() * 0.44),
            v(0.18, 0.8, 0.18),
            yaw(a) * pitch(-0.3),
        );
    }
    p.gem(m, c, v(0., 1.35, 0.), 0.56);
    let light = p.node(e, Vec3::ZERO, Quat::IDENTITY);
    p.halo(light, SAFE, v(0., 0.35, 0.), 3.6);
    p.ring(light, SAFE | GLOW, v(0., -0.94, 0.), 1.9);
    p.commands
        .entity(light.entity)
        .insert((Part::LockLight, Visibility::Hidden));
}

fn memory(p: &mut Painter, e: Entity) {
    let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
    let f = p.pivot(m, v(0., 0.9, 0.), Joint::Float(0.));
    p.commands
        .entity(m.entity)
        .insert(motion::Motion::default());
    let page = p.group(f, v(0., 0.95, 0.), yaw(0.5) * roll(0.2));
    p.piece(page, Box, 0xffeccb, Vec3::ZERO, v(0.5, 0.66, 0.05));
    for s in [-1., 1.] {
        p.part(
            page,
            Tube,
            0xe4c088,
            v(0., s * 0.34, 0.),
            v(0.13, 0.66, 0.13),
            roll(FRAC_PI_2),
        );
    }
    for k in 0..3 {
        p.piece(
            page,
            Box,
            0x8a5fb4,
            v(0., 0.15 - k as f32 * 0.14, 0.035),
            v(0.32, 0.04, 0.01),
        );
    }
    p.halo(m, 0xc58cff, v(0., 0.95, 0.), 2.4);
    p.ring(m, 0xc58cff | GLOW, v(0., 0.04, 0.), 1.3);
}

fn npc(p: &mut Painter, e: Entity, id: NpcId) {
    let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
    creatures::paint(p, m, id.model());
    p.commands
        .entity(m.entity)
        .insert((Model(e), motion::Motion::default()));
    ground_shadow(p, e, 0.95);
    let top = if id == NpcId::Faisca { 2. } else { 2.75 };
    // "!" dourado para história nova, seta verde para melhoria ao alcance.
    let story = p.node(e, v(0., top, 0.), yaw(crate::game::camera::ANGLE));
    p.part(
        story,
        Point,
        GLOW | 0xffd257,
        v(0., 0.34, 0.),
        v(0.3, 0.56, 0.3),
        pitch(PI),
    );
    p.piece(
        story,
        Orb,
        GLOW | 0xffd257,
        v(0., -0.1, 0.),
        Vec3::splat(0.2),
    );
    p.halo(story, 0xffd257, v(0., 0.2, 0.), 1.1);
    let shop = p.node(e, v(0., top, 0.), yaw(crate::game::camera::ANGLE));
    p.piece(
        shop,
        Point,
        GLOW | SAFE,
        v(0., 0.28, 0.),
        v(0.46, 0.4, 0.46),
    );
    p.piece(shop, Box, GLOW | SAFE, v(0., -0.04, 0.), v(0.17, 0.3, 0.17));
    for (node, kind) in [(story, News::Story), (shop, News::Shop)] {
        p.commands
            .entity(node.entity)
            .insert((Part::News(kind), Visibility::Hidden));
    }
}

fn doorway(p: &mut Painter, e: Entity, door: Doorway) {
    let m = p.stage(e);
    let (c, wide) = match door {
        Doorway::Sector(s) => (s.color(), 1.5),
        Doorway::Reactor => (0xd8b4ff, 2.6),
    };
    // A soleira fica um pouco ao norte de onde a dupla para.
    let back = v(0., 0., -1.5);
    let tall = 3. + wide * 0.35;
    p.piece(
        m,
        Box,
        0x9a94a8 | SLATE,
        back + v(0., 0.1, 0.2),
        v(wide * 2. + 1., 0.2, 1.7),
    );
    for s in [-1., 1.] {
        let foot = back + v(s * wide, 0., 0.);
        p.piece(
            m,
            Box,
            0x8a86a0 | BRICK,
            foot + v(0., tall * 0.5, 0.),
            v(0.86, tall, 0.9),
        );
        p.piece(
            m,
            Box,
            GOLD,
            foot + v(0., tall - 0.2, 0.),
            v(1., 0.16, 1.04),
        );
        p.piece(m, Box, IRON, foot + v(0., 0.24, 0.), v(1.06, 0.44, 1.1));
        p.gem(m, c, foot + v(0., tall * 0.56, 0.52), 0.34);
    }
    p.piece(
        m,
        Box,
        0x9a94a8 | SLATE,
        back + v(0., tall + 0.24, 0.),
        v(wide * 2. + 1.1, 0.5, 1.),
    );
    let sign = back + v(0., tall + 0.98, 0.1);
    p.part(m, Box, BRASS, sign, v(0.92, 0.92, 0.2), roll(0.785));
    match door {
        Doorway::Sector(_) => {
            p.gem(m, c, sign + Vec3::Z * 0.2, 0.62);
        }
        Doorway::Reactor => {
            for (i, c) in foes::PRISM.into_iter().enumerate() {
                let x = (i as f32 - 1.5) * 0.72;
                p.gem(m, c, sign + v(x, 0., 0.25), 0.4);
            }
        }
    }
    p.lamp(m, back + v(0., 1.8, 1.2), c, 190000., 0.2);
    let open = p.node(e, back, Quat::IDENTITY);
    p.piece(
        open,
        Box,
        c | GLASS | GLOW,
        v(0., tall * 0.5, 0.),
        v(wide * 2. - 0.7, tall, 0.12),
    );
    p.halo(open, c, v(0., tall * 0.5, 0.5), wide * 3.);
    p.commands.entity(open.entity).insert(Part::DoorOpen);
    if door == Doorway::Reactor {
        // Fechado: barras. Somem quando os quatro cristais estão acesos.
        let bars = p.node(e, back, Quat::IDENTITY);
        for i in -4..=4 {
            p.piece(
                bars,
                Tube,
                IRON,
                v(i as f32 * 0.5, tall * 0.5, 0.2),
                v(0.18, tall, 0.18),
            );
        }
        for y in [0.7, tall * 0.7] {
            p.piece(
                bars,
                Box,
                BRASS,
                v(0., y, 0.2),
                v(wide * 2. - 0.5, 0.16, 0.26),
            );
        }
        p.commands.entity(bars.entity).insert(ReactorBars);
    }
}

#[derive(Component)]
pub(super) struct ReactorBars;

/// Traços de vento, reaproveitados a cada rajada.
pub(super) fn gale(p: &mut Painter, entity: Entity) {
    for i in 0..18 {
        let id = p.solo(
            entity,
            Box,
            0xeafcff | GLOW | GLASS,
            Vec3::ZERO,
            Vec3::ONE,
            Quat::IDENTITY,
        );
        p.commands
            .entity(id)
            .insert((Part::Gale(i as f32), Visibility::Hidden));
    }
}

/// Água e fundo seco do canal, trocados quando a comporta abre.
pub(super) fn canals(p: &mut Painter, root: At, terrain: &Terrain, floor: u32) {
    let cells: Vec<Vec2> = terrain
        .cells()
        .filter(|(_, t)| matches!(t, b'~' | b'i'))
        .map(|c| c.0)
        .collect();
    if cells.is_empty() {
        return;
    }
    for wet in [true, false] {
        let node = p.node(root, Vec3::ZERO, Quat::IDENTITY);
        for pos in &cells {
            let at = ground(*pos, 0.);
            if wet {
                p.piece(
                    node,
                    Box,
                    0x3f9fd4 | WATER | GLOW,
                    at - Vec3::Y * 0.42,
                    v(2., 0.1, 2.),
                );
            } else {
                p.piece(node, Box, floor, at - Vec3::Y * 0.12, v(2., 0.24, 2.));
                p.piece(
                    node,
                    Tube,
                    0x5fb6dc | GLASS,
                    at + v(0.2, 0.008, 0.1),
                    v(1.1, 0.01, 0.8),
                );
            }
        }
        p.commands.entity(node.entity).insert((
            Part::Water(wet),
            if wet {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        ));
    }
}

#[allow(clippy::type_complexity)]
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Owners<'w, 's> {
    strikes: Query<'w, 's, &'static Strike>,
    geysers: Query<'w, 's, &'static Geyser>,
    frosts: Query<'w, 's, &'static Frost>,
    totems: Query<'w, 's, (&'static Totem, &'static Phase)>,
    plates: Query<'w, 's, &'static Plate>,
    locks: Query<'w, 's, (&'static Lock, &'static Phase)>,
    enemies: Query<'w, 's, &'static Enemy>,
    npcs: Query<'w, 's, &'static Npc>,
    doors: Query<'w, 's, &'static Doorway>,
    heroes: Query<'w, 's, &'static Transform, (With<Hero>, Without<Part>)>,
    run: Res<'w, Run>,
    weather: Res<'w, Weather>,
    progress: Res<'w, Progress>,
    time: Res<'w, Time>,
}

type Parts<'a> = (
    &'a ChildOf,
    &'a Part,
    &'a mut Transform,
    &'a mut Visibility,
    Option<&'a WardColor>,
    Option<&'a mut Look>,
);

pub(super) fn update(
    own: Owners,
    mut parts: Query<Parts>,
    mut bars: Query<&mut Visibility, (With<ReactorBars>, Without<Part>)>,
) {
    let now = own.time.elapsed_secs();
    let show = |vis: &mut Mut<Visibility>, on: bool| {
        vis.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    };
    let wave = |rate: f32, phase: f32| (now * rate + phase).sin();
    for (parent, part, mut tr, mut vis, ward, mut look) in &mut parts {
        let id = parent.parent();
        match *part {
            Part::Fill => {
                let Ok(s) = own.strikes.get(id) else { continue };
                let k = (1. - s.left.max(0.) / s.total).clamp(0.02, 1.);
                match s.area {
                    Area::Line { len, half } => {
                        let d = ground(s.dir, 0.);
                        tr.translation = d * len * k * 0.5 + Vec3::Y * 0.055;
                        tr.scale = v(half * 2., 0.01, len * k);
                    }
                    Area::Circle(r) => tr.scale = Vec3::splat(r * 2. * k),
                    Area::Cone { len, .. } => tr.scale = Vec3::splat(len * k),
                    Area::Ring { .. } => {}
                }
            }
            Part::Sweep => {
                let Ok(s) = own.strikes.get(id) else { continue };
                let k = (1. - s.left.max(0.) / s.total).clamp(0.02, 1.);
                let d = match s.area {
                    Area::Ring { inner, outer } => 2. * (inner + (outer - inner) * k),
                    Area::Circle(r) => 2. * r * k,
                    _ => 1.,
                };
                tr.scale = v(d, d, 1.);
            }
            Part::Flame(i) if i >= 10. => {
                let Ok(g) = own.geysers.get(id) else { continue };
                let on = g.burning();
                show(&mut vis, on);
                if on {
                    let k = i - 10.;
                    // O miolo claro passa do topo da chama externa.
                    let h = (1.9 + k * 0.75) * (1. + 0.14 * wave(17., i * 2.));
                    let d = 1.3 - k * 0.42;
                    tr.scale = v(d, h, d);
                    tr.translation.y = h * 0.5;
                    tr.rotation = yaw(now * (3. + k));
                }
            }
            Part::Flame(i) => {
                tr.translation.x = 0.13 * wave(6., i);
                tr.translation.z = 0.13 * wave(7., i * 1.7 + 1.);
            }
            Part::GeyserRim => {
                if let Ok(g) = own.geysers.get(id) {
                    show(&mut vis, !g.idle());
                }
            }
            Part::GeyserWarn => {
                let Ok(g) = own.geysers.get(id) else { continue };
                let k = if g.burning() { 1. } else { g.warning() };
                show(&mut vis, k > 0.);
                tr.scale = Vec3::splat(1.9 * k.max(0.02));
            }
            Part::GeyserCap => {
                let Ok(g) = own.geysers.get(id) else { continue };
                show(&mut vis, g.idle());
                // Treme quando o gelo está para ceder.
                let shiver = if !g.calm && g.cooled < 1.6 { 0.05 } else { 0. };
                tr.translation = v(wave(43., 0.), 0., wave(37., 1.)) * shiver;
            }
            Part::IceCrack => {
                let Ok(f) = own.frosts.get(id) else { continue };
                let k = ((2.6 - f.left) / 2.6).clamp(0., 1.);
                tr.translation = v(wave(41., 0.) * 0.04, -0.12, wave(35., 2.) * 0.04) * k;
                if let Some(look) = &mut look
                    && k > 0.
                {
                    look.flash = 0.35 * k * (0.5 + 0.5 * wave(14., 0.));
                }
            }
            Part::TotemLight => {
                if let Ok((t, _)) = own.totems.get(id) {
                    show(&mut vis, t.lit);
                }
            }
            Part::TotemHint => {
                let Ok((t, phase)) = own.totems.get(id) else {
                    continue;
                };
                show(&mut vis, !t.lit && phase.0 == own.run.step);
                let d = 2.5 + 0.18 * wave(3.4, 0.) + t.denied;
                tr.scale = v(d, d, 1.);
                tr.translation.x = t.denied * wave(60., 0.) * 0.3;
            }
            Part::PlateOn => {
                if let Ok(plate) = own.plates.get(id) {
                    show(&mut vis, plate.pressed);
                }
            }
            Part::LockLight => {
                if let Ok((l, phase)) = own.locks.get(id) {
                    let lit = phase.0 < own.run.step
                        || own.run.cleared
                        || (phase.0 == own.run.step && own.run.locks.get(l.0) == Some(&true));
                    show(&mut vis, lit);
                }
            }
            Part::Slab(i) => {
                if let Ok(e) = own.enemies.get(id) {
                    show(&mut vis, i < e.plates);
                    tr.rotation = yaw(e.facing.x.atan2(e.facing.y));
                }
            }
            Part::Ward => {
                let (Ok(e), Some(c)) = (own.enemies.get(id), ward) else {
                    continue;
                };
                show(&mut vis, e.ward.is_some_and(|r| r as usize == c.0));
                tr.scale = Vec3::splat(4.3 + 0.12 * wave(4., 0.));
            }
            Part::Water(wet) => show(&mut vis, wet != own.run.drained),
            Part::News(kind) => {
                if let Ok(n) = own.npcs.get(id) {
                    show(&mut vis, news(n.id, &own.progress) == kind);
                    tr.translation.y = if n.id == NpcId::Faisca { 1.9 } else { 2.65 }
                        + 0.1 * wave(3.2, n.id as u8 as f32);
                }
            }
            Part::DoorOpen => {
                if let Ok(d) = own.doors.get(id) {
                    let on = *d != Doorway::Reactor || own.progress.open(REACTOR);
                    show(&mut vis, on);
                }
            }
            Part::Gale(i) => {
                let gust = own.weather.gust();
                let warn = own.weather.warning();
                let on = gust.is_some() || warn > 0.25;
                show(&mut vis, on);
                let (Some(wind), true) = (own.weather.wind, on) else {
                    continue;
                };
                let center = own.heroes.iter().map(|t| t.translation.xz()).sum::<Vec2>() * 0.5;
                let speed = if gust.is_some() { 21. } else { 6. };
                let along = (now * speed * (0.8 + 0.05 * i) + i * 5.3).rem_euclid(30.) - 15.;
                let across = (i * 7.7).rem_euclid(20.) - 10.;
                let at = center + wind * along + wind.perp() * across;
                let length = if gust.is_some() { 3.4 } else { 1.1 };
                tr.translation = ground(at, 0.5 + (i * 0.37).rem_euclid(1.8));
                tr.scale = v(0.05, 0.05, length);
                tr.rotation = yaw(wind.x.atan2(wind.y));
            }
        }
    }
    for mut vis in &mut bars {
        show(&mut vis, !own.progress.open(REACTOR));
    }
}
