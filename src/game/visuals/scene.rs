use super::art::{Shape::*, *};
use super::surfaces::Gloss;
use crate::game::{GameState, heroes::HeroId, settings::Settings};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Component)]
pub struct Title;
#[derive(Component)]
pub struct Orbit(u8);
#[derive(Component)]
pub struct Chest;
#[derive(Component)]
pub struct Door;
#[derive(Component)]
pub struct Receptor(pub usize);
#[derive(Component)]
pub struct Spark(Vec3);

pub(super) fn gear(p: &mut Painter, parent: At, center: Vec3, diameter: f32, c: u32) {
    let g = p.group(parent, center, Quat::IDENTITY);
    p.piece(g, Hoop, c, Vec3::ZERO, Vec3::splat(diameter));
    p.piece(g, Hoop, c, Vec3::ZERO, Vec3::splat(diameter * 0.87));
    for i in 0..32 {
        let a = i as f32 * TAU / 32.;
        let dir = v(a.cos(), a.sin(), 0.);
        p.part(
            g,
            Box,
            c,
            dir * diameter * 0.505,
            v(diameter * 0.048, diameter * 0.046, 0.04),
            roll(a),
        );
        if i % 4 == 0 {
            p.part(
                g,
                Box,
                c,
                dir * diameter * 0.456,
                v(diameter * 0.045, diameter * 0.045, 0.045),
                roll(a + 0.785),
            );
        }
    }
}

pub(super) fn sparks(p: &mut Painter, root: Entity, count: i32, spread: Vec2) {
    for i in 0..count {
        let seed = i as f32;
        let at = v(
            (seed * 9.137).sin() * spread.x,
            (seed * 3.18).cos() * 2. + 2.,
            (seed * 1.7).sin() * spread.y,
        );
        let e = p.solo(
            root,
            Orb,
            GLOW | 0xff983c,
            at,
            Vec3::splat(0.024 + (i % 5) as f32 * 0.007),
            Quat::IDENTITY,
        );
        p.commands.entity(e).insert(Spark(at));
    }
}

pub fn title(
    mut p: Painter,
    settings: Res<Settings>,
    mut materials: ResMut<Assets<Gloss>>,
    mut clear: ResMut<ClearColor>,
) {
    p.lamps.clear();
    p.art.tune(&mut materials, Some(DAY), &settings);
    clear.0 = Color::srgb(0.03, 0.05, 0.1);
    let root = p
        .commands
        .spawn((
            DespawnOnExit(GameState::MainMenu),
            Title,
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    let entity = root;
    let root = At::from(root);
    let base = v(0.46, 0., 0.);
    // Passarela suspensa e astrolábio na boca da forja.
    for (y, d, h, c) in [
        (-0.84, 5.7, 1., DARK),
        (-0.48, 6., 0.14, BRASS),
        (-0.33, 5.65, 0.11, AQUA | GLOW),
        (-0.2, 6., 0.21, IRON),
        (-0.085, 5.84, 0.15, 0x3b4a62),
    ] {
        p.part(root, Column, c, base + Vec3::Y * y, v(d, h, d), yaw(0.31));
    }
    for d in [3.77, 4.75, 5.24] {
        p.ring(
            root,
            if d < 4. { GOLD } else { BRASS },
            base + Vec3::Y * 0.004,
            d,
        );
    }
    for i in 0..32 {
        let a = i as f32 * TAU / 32.;
        p.part(
            root,
            Box,
            if i % 4 == 0 { GLOW | AQUA } else { GOLD },
            base + v(a.sin() * 2.13, 0., a.cos() * 2.13),
            v(0.082, 0.023, 0.22),
            yaw(a),
        );
    }
    let center = v(0.46, 0.84, -2.5);
    gear(&mut p, root, center, 4.15, 0xac6934);
    p.piece(
        root,
        Hoop,
        0xffab55 | GLOW,
        center + Vec3::Z * 0.01,
        Vec3::splat(3.52),
    );
    for (i, c) in [ORANGE, 0x4195ff, 0x48ec9a, 0xe8f9ff]
        .into_iter()
        .enumerate()
    {
        let e = p.node(root, Vec3::ZERO, Quat::IDENTITY);
        p.gem(e, c, Vec3::ZERO, 0.365);
        p.commands.entity(e.entity).insert(Orbit(i as u8));
    }
    for (id, x, angle) in [(HeroId::Rudeus, -0.4, -0.31), (HeroId::Mine, 1.34, 0.23)] {
        let home = v(x, 0., 0.14);
        p.commands.spawn((
            ChildOf(root.entity),
            Transform::from_translation(home).with_rotation(yaw(angle)),
            Visibility::default(),
            super::Look {
                lit: v(0.38, 0.33, 0.28),
                ..default()
            },
            super::title_cast::TitleHero::new(id, home, angle),
        ));
    }
    for i in -9i32..=9 {
        let x = i as f32 * 0.84;
        let h = 1.2 + ((i * i * 13 + 1) % 7) as f32 * 0.46;
        let y = -2.7 + h * 0.5;
        let at = v(x, y, -4. - (i % 3) as f32 * 0.17);
        p.piece(root, Column, 0x162037, at, v(0.95, h, 1.));
        for k in [0., -0.32] {
            p.piece(
                root,
                Column,
                0x34415b,
                at + Vec3::Y * (h * 0.5 + k),
                v(1.03, 0.12, 1.06),
            );
        }
        for k in 0..3 {
            p.piece(
                root,
                Box,
                if i % 3 == 0 { 0x236785 } else { 0x95503b },
                at + v((k - 1) as f32 * 0.18, h * 0.5 - 0.68, 0.485),
                v(0.087, 0.38, 0.077),
            );
        }
    }
    for sign in [-1., 1.] {
        for i in 0..3 {
            pipe(
                &mut p,
                root,
                base + v(sign * (2.65 + i as f32 * 0.55), -3.3, -2.2),
                4.7 + i as f32 * 0.68,
                0.5,
            );
        }
    }
    let count = 96 * p.settings.particles as i32 / 100;
    sparks(&mut p, entity, count, Vec2::new(9., 7.));
    p.flush();
}

pub(super) fn pipe(p: &mut Painter, root: At, at: Vec3, height: f32, d: f32) {
    p.piece(
        root,
        Column,
        BRASS,
        at + Vec3::Y * (height * 0.5),
        v(d, height, d),
    );
    for k in [0.14, 0.64, 0.9, 1.] {
        p.piece(
            root,
            Column,
            IRON,
            at + Vec3::Y * (height * k),
            v(d * 1.24, 0.16, d * 1.24),
        );
    }
    p.piece(
        root,
        Column,
        ORANGE | GLOW,
        at + Vec3::Y * (height - 0.12),
        v(d * 1.08, 0.084, d * 1.08),
    );
}

pub fn ambience(
    time: Res<Time>,
    mut gems: Query<(&Orbit, &mut Transform)>,
    mut sparks: Query<(&Spark, &mut Transform), Without<Orbit>>,
) {
    let t = time.elapsed_secs();
    for (i, mut tr) in &mut gems {
        let a = (i.0 as f32 - 1.5) * 0.465 + 0.085 * (t * 0.5).sin();
        tr.translation = v(
            0.46 + 2.26 * a.sin(),
            0.87 + 2.26 * a.cos() + 0.065 * (i.0 as f32 + t * 2.).sin(),
            -1.77,
        );
        tr.rotation = roll(-a) * yaw(t * 1.2);
    }
    for (s, mut tr) in &mut sparks {
        tr.translation.y = (s.0.y + t * 0.38).rem_euclid(5.) - 1.;
        tr.translation.x = s.0.x + 0.25 * (s.0.z + t).sin();
    }
}
