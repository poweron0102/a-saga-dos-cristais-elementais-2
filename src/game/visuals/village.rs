//! Cidadela-Forja: casas, fonte, cristal, cais e pátio de treino.
use super::{
    Occluder,
    art::{Joint, Shape::*, *},
    dungeon::{brazier, round_tree, tree},
    foes::PRISM,
    motion::Motion,
    surfaces::*,
};
use crate::game::maps::Terrain;
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const TIMBER: u32 = 0x7a4a34;
const CREAM: u32 = 0xf3e4c6;

struct House {
    at: Vec2,
    /// Largura e profundidade.
    size: Vec2,
    tall: f32,
    wall: u32,
    roof: u32,
    trim: u32,
}

/// Cor de cada cristal conforme o progresso. A fonte acompanha a história.
#[derive(Component)]
pub(super) struct GreatGem(pub usize);

pub(super) fn paint(p: &mut Painter, root: At, terrain: &Terrain) {
    let forge = House {
        at: Vec2::new(-12., -6.),
        size: Vec2::new(5.2, 4.8),
        tall: 2.7,
        wall: 0xb9a79a | BRICK,
        roof: 0x5e6a86 | ROOF,
        trim: TIMBER,
    };
    house(p, root, &forge, |p, h, front| {
        // Forja aberta: boca de fogo, bigorna e chaminé.
        p.piece(
            h,
            Box,
            0x6a5560 | BRICK,
            front + v(-1.2, 0.85, 0.15),
            v(1.9, 1.7, 0.7),
        );
        p.piece(
            h,
            Box,
            0xff8a35 | GLOW,
            front + v(-1.2, 0.62, 0.48),
            v(1.1, 0.8, 0.12),
        );
        p.halo(h, 0xff8a35, front + v(-1.2, 0.7, 0.8), 2.8);
        p.piece(h, Box, 0x6a5560 | BRICK, v(-1.5, 4.6, -0.6), v(1., 3., 1.));
        p.piece(h, Box, IRON, v(-1.5, 6.1, -0.6), v(1.2, 0.2, 1.2));
        p.piece(
            h,
            Box,
            0xff7a2a | GLOW,
            v(-1.5, 6.2, -0.6),
            v(0.7, 0.06, 0.7),
        );
        sign(p, h, front + v(1.9, 2.3, 0.5), GOLD, |p, s| {
            p.piece(s, Box, IRON, v(0., 0.1, 0.06), v(0.44, 0.2, 0.08));
            p.piece(s, Box, TIMBER, v(0., -0.1, 0.06), v(0.08, 0.34, 0.06));
        });
    });
    p.lamp(root, v(-13., 1., -2.9), 0xff8a35, 300000., 1.);
    let anvil = v(-9.4, 0., -2.6);
    p.piece(
        root,
        Tube,
        PLANK | 0x9a6538,
        anvil + Vec3::Y * 0.24,
        v(0.7, 0.48, 0.7),
    );
    p.piece(root, Box, IRON, anvil + Vec3::Y * 0.62, v(0.9, 0.28, 0.42));
    p.part(
        root,
        Point,
        IRON,
        anvil + v(0.62, 0.64, 0.),
        v(0.3, 0.4, 0.26),
        roll(-FRAC_PI_2),
    );
    for (x, z) in [(-14.6, -2.8), (-14.2, -2.2)] {
        barrel(p, root, v(x, 0., z), 0x8a5a3a);
    }

    // Torre do Conclave.
    let at = v(12., 0., -6.);
    let tower = p.actor(root, at, Quat::IDENTITY);
    p.commands.entity(tower.entity).insert(Occluder {
        scenery_height: 6.,
        reach: 3.2,
        ..default()
    });
    p.piece(
        tower,
        Tube,
        0x8f86ac | SLATE,
        v(0., 0.2, 0.),
        v(6., 0.4, 6.),
    );
    p.piece(
        tower,
        Tube,
        0xd9d0e8 | PLASTER,
        v(0., 2.4, 0.),
        v(4.8, 4.4, 4.8),
    );
    for (y, d) in [(0.6, 5.1), (3.2, 5.), (4.6, 5.2)] {
        p.piece(tower, Tube, 0x6f5aa0, v(0., y, 0.), v(d, 0.26, d));
    }
    p.piece(
        tower,
        Skirt,
        0x6a4fae | ROOF,
        v(0., 5.6, 0.),
        v(6.2, 1.8, 6.2),
    );
    p.piece(tower, Point, 0x7d5fc4, v(0., 7.4, 0.), v(4., 2.4, 4.));
    p.gem(tower, 0xc77dff, v(0., 9.1, 0.), 0.8);
    for i in 0..5 {
        let a = -0.9 + i as f32 * 0.55;
        let w = p.group(tower, Vec3::ZERO, yaw(a));
        if i != 1 {
            p.piece(w, Box, TIMBER, v(0., 2.4, 2.36), v(0.72, 1.24, 0.12));
            p.piece(w, Box, 0xffd98a | GLOW, v(0., 2.4, 2.4), v(0.5, 1., 0.1));
        } else {
            door(p, w, v(0., 0., 2.42), 0x6f5aa0);
        }
    }
    p.lamp(root, v(12.6, 1.6, -2.6), 0xd0a0ff, 210000., 0.);
    for (i, c) in PRISM.into_iter().enumerate() {
        let a = i as f32 * 0.5 - 0.3;
        let s = at + v(a.sin() * 4.1, 0., a.cos() * 4.1);
        p.piece(
            root,
            Box,
            0x8f86ac | SLATE,
            s + Vec3::Y * 0.35,
            v(0.4, 0.7, 0.4),
        );
        p.gem(root, c, s + Vec3::Y * 0.95, 0.3);
    }

    let tavern = House {
        at: Vec2::new(-14., 8.),
        size: Vec2::new(5.4, 5.2),
        tall: 2.9,
        wall: CREAM | PLASTER,
        roof: 0xc9603f | ROOF,
        trim: TIMBER,
    };
    house(p, root, &tavern, |p, h, front| {
        // Toldo listrado e placa de caneca.
        for i in 0..6 {
            let c = if i % 2 == 0 { 0xf6ead2 } else { 0xd8432b };
            p.part(
                h,
                Box,
                c,
                front + v(-1.5 + i as f32 * 0.42, 2.02, 0.42),
                v(0.42, 0.08, 1.1),
                pitch(0.4),
            );
        }
        sign(p, h, front + v(2., 2.4, 0.5), GOLD, |p, s| {
            p.piece(
                s,
                Tube,
                0xf2b84a,
                v(-0.04, -0.03, 0.08),
                v(0.28, 0.32, 0.12),
            );
            p.piece(s, Ball, 0xffffff, v(-0.04, 0.17, 0.08), v(0.32, 0.16, 0.14));
        });
        p.piece(
            h,
            Box,
            0x8a8f9c | BRICK,
            v(1.7, 4.4, -1.2),
            v(0.8, 2.2, 0.8),
        );
    });
    p.lamp(root, v(-13., 1.6, 11.6), 0xffc070, 240000., 0.3);
    for (x, z) in [(-10.4, 12.), (-8.2, 12.8)] {
        table(p, root, v(x, 0., z));
    }
    barrel(p, root, v(-16.6, 0., 11.3), 0x9a5a34);

    crystal(p, root);
    dock(p, root);
    yard(p, root);
    // Lampiões do caminho, bancos e canteiros.
    for (x, z) in [
        (-4.8, -6.4),
        (4.8, -6.4),
        (-5.4, 7.2),
        (5.4, 7.2),
        (-2.8, 13.2),
        (2.8, 13.2),
    ] {
        lamp_post(p, root, v(x, 0., z));
    }
    for (x, z, a) in [(-3.8, 6.4, 0.5), (3.4, -4.6, 0.)] {
        bench(p, root, v(x, 0., z), a);
    }
    for (x, z) in [
        (-7.4, -9.2),
        (7.6, -9.2),
        (-6.8, 3.9),
        (6.8, 4.1),
        (-3.4, 14.8),
        (3.6, 15.),
    ] {
        flowers(p, root, v(x, 0., z));
    }
    brazier(p, root, v(-3.6, 0., -10.4), 0.3);
    brazier(p, root, v(3.6, 0., -10.4), 1.9);
    // Muralha e telhados distantes dão tamanho à cidade.
    let half = terrain.half();
    for i in -7..=7 {
        let seed = noise(i + 31, 5);
        let x = i as f32 * 3.6;
        let h = 2.2 + (seed % 5) as f32 * 0.6;
        let z = -half.y - 3.4 - (seed % 3) as f32 * 0.8;
        p.piece(
            root,
            Box,
            0xe6d8bc | PLASTER,
            v(x, h * 0.5 - 0.6, z),
            v(3., h + 1.2, 2.6),
        );
        let c = [0xc9603f, 0x5e6a86, 0x6a4fae][(seed % 3) as usize] | ROOF;
        p.part(
            root,
            Wedge,
            c,
            v(x, h + 0.75, z),
            v(3., 1.5, 3.5),
            yaw(FRAC_PI_2),
        );
        p.piece(
            root,
            Box,
            0xffd98a | GLOW,
            v(x + 0.6, h * 0.55, z + 1.32),
            v(0.42, 0.52, 0.06),
        );
        p.piece(
            root,
            Box,
            0xffd98a | GLOW,
            v(x - 0.7, h * 0.55, z + 1.32),
            v(0.42, 0.52, 0.06),
        );
    }
    for s in [-1., 1.] {
        for i in -9..=9 {
            let seed = noise(i + 9, (s * 7.) as i32);
            let at = v(s * (half.x + 1.6), 0., i as f32 * 2.4);
            p.column(
                root,
                (0x86c870 | GRASS, 0x8d7a62 | ROCK),
                at,
                2.6,
                [true; 4],
            );
            if seed.is_multiple_of(2) {
                round_tree(p, root, at, seed);
            } else {
                tree(p, root, at, seed);
            }
        }
    }
}

fn house(p: &mut Painter, root: At, h: &House, extra: impl FnOnce(&mut Painter, At, Vec3)) {
    let g = p.actor(root, crate::game::ground(h.at, 0.), Quat::IDENTITY);
    p.commands.entity(g.entity).insert(Occluder {
        scenery_height: h.tall + 2.2,
        reach: h.size.x * 0.5 + 0.7,
        ..default()
    });
    let (w, d, t) = (h.size.x, h.size.y, h.tall);
    p.piece(
        g,
        Box,
        0x8a8790 | BRICK,
        v(0., 0.22, 0.),
        v(w + 0.3, 0.44, d + 0.3),
    );
    p.piece(g, Box, h.wall, v(0., t * 0.5 + 0.3, 0.), v(w, t, d));
    let top = t + 0.3;
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            p.piece(
                g,
                Box,
                h.trim,
                v(sx * w * 0.5, t * 0.5 + 0.3, sz * d * 0.5),
                v(0.26, t, 0.26),
            );
        }
        p.piece(
            g,
            Box,
            h.trim,
            v(0., top - 0.12, sx * d * 0.5),
            v(w + 0.2, 0.24, 0.24),
        );
        p.piece(
            g,
            Box,
            h.trim,
            v(sx * w * 0.5, top - 0.12, 0.),
            v(0.24, 0.24, d + 0.2),
        );
    }
    // Telhado de duas águas com a cumeeira em X.
    let rise = d * 0.42;
    p.part(
        g,
        Wedge,
        h.roof,
        v(0., top + rise * 0.5, 0.),
        v(d + 1.1, rise, w + 1.),
        yaw(FRAC_PI_2),
    );
    p.piece(
        g,
        Box,
        h.trim,
        v(0., top + rise, 0.),
        v(w + 1.2, 0.16, 0.24),
    );
    for s in [-1., 1.] {
        p.part(
            g,
            Wedge,
            h.wall,
            v(s * w * 0.5, top + rise * 0.42, 0.),
            v(d * 0.94, rise * 0.86, 0.14),
            yaw(FRAC_PI_2),
        );
    }
    let front = v(0., 0., d * 0.5);
    door(p, g, front + v(0.35, 0., 0.06), h.trim);
    for x in [-1.55, 1.75] {
        if x < 0. && h.wall & (31 << LAYER_SHIFT) == BRICK {
            continue;
        }
        window(p, g, front + v(x, 1.65, 0.04), Quat::IDENTITY, h.trim);
    }
    for z in [-0.9, 0.9] {
        window(p, g, v(w * 0.5 + 0.04, 1.7, z), yaw(FRAC_PI_2), h.trim);
    }
    extra(p, g, front);
}

fn door(p: &mut Painter, g: At, at: Vec3, trim: u32) {
    p.piece(g, Box, trim, at + v(0., 1.05, 0.), v(1.26, 2.1, 0.16));
    p.piece(
        g,
        Box,
        PLANK | 0xb97a48,
        at + v(0., 1., 0.07),
        v(0.98, 1.86, 0.1),
    );
    p.piece(g, Ball, GOLD, at + v(0.32, 1., 0.15), Vec3::splat(0.13));
    p.piece(
        g,
        Box,
        0x9a94a8 | SLATE,
        at + v(0., 0.1, 0.45),
        v(1.5, 0.2, 0.8),
    );
}

fn window(p: &mut Painter, g: At, at: Vec3, rot: Quat, trim: u32) {
    let w = p.group(g, at, rot);
    p.piece(w, Box, trim, Vec3::ZERO, v(0.96, 1.02, 0.1));
    p.piece(w, Box, 0xffd98a | GLOW, Vec3::Z * 0.05, v(0.74, 0.8, 0.06));
    p.piece(w, Box, trim, Vec3::Z * 0.09, v(0.07, 0.8, 0.04));
    p.piece(w, Box, trim, Vec3::Z * 0.09, v(0.74, 0.07, 0.04));
    p.piece(
        w,
        Box,
        PLANK | 0x9a6538,
        v(0., -0.6, 0.14),
        v(1., 0.2, 0.26),
    );
    for (i, c) in [0xff8fa6, 0xffd257, 0xff8fa6].into_iter().enumerate() {
        p.piece(
            w,
            Orb,
            c,
            v((i as f32 - 1.) * 0.28, -0.44, 0.17),
            Vec3::splat(0.17),
        );
    }
}

fn sign(p: &mut Painter, h: At, at: Vec3, frame: u32, art: impl FnOnce(&mut Painter, At)) {
    p.piece(h, Box, IRON, at + v(0., 0.42, -0.24), v(0.07, 0.07, 0.6));
    let s = p.group(h, at, Quat::IDENTITY);
    p.piece(s, Box, PLANK | 0xa8713f, Vec3::ZERO, v(0.72, 0.66, 0.08));
    for y in [-0.33, 0.33] {
        p.piece(s, Box, frame, v(0., y, 0.), v(0.8, 0.07, 0.12));
    }
    art(p, s);
}

fn barrel(p: &mut Painter, root: At, at: Vec3, c: u32) {
    p.piece(
        root,
        Tube,
        PLANK | c,
        at + Vec3::Y * 0.42,
        v(0.68, 0.84, 0.68),
    );
    for y in [0.16, 0.68] {
        p.piece(root, Tube, IRON, at + Vec3::Y * y, v(0.73, 0.08, 0.73));
    }
}

fn table(p: &mut Painter, root: At, at: Vec3) {
    p.piece(
        root,
        Tube,
        PLANK | 0xb97a48,
        at + Vec3::Y * 0.62,
        v(1.3, 0.12, 1.3),
    );
    p.piece(root, Tube, TIMBER, at + Vec3::Y * 0.3, v(0.2, 0.6, 0.2));
    for a in [0.4, 2.5, 4.6f32] {
        let s = at + v(a.sin(), 0., a.cos());
        p.piece(
            root,
            Tube,
            PLANK | 0x9a6538,
            s + Vec3::Y * 0.2,
            v(0.44, 0.4, 0.44),
        );
    }
    p.piece(
        root,
        Tube,
        0xf2b84a,
        at + v(0.2, 0.78, 0.1),
        v(0.2, 0.24, 0.2),
    );
    p.piece(
        root,
        Ball,
        0xffffff,
        at + v(0.2, 0.91, 0.1),
        v(0.22, 0.12, 0.22),
    );
    p.piece(
        root,
        Tube,
        CREAM,
        at + v(-0.28, 0.7, -0.1),
        v(0.42, 0.05, 0.42),
    );
}

fn bench(p: &mut Painter, root: At, at: Vec3, a: f32) {
    let b = p.group(root, at, yaw(a));
    p.piece(b, Box, PLANK | 0xb97a48, v(0., 0.42, 0.), v(1.5, 0.1, 0.5));
    p.piece(
        b,
        Box,
        PLANK | 0xa8713f,
        v(0., 0.8, -0.24),
        v(1.5, 0.34, 0.08),
    );
    for s in [-1., 1.] {
        p.piece(b, Box, IRON, v(s * 0.6, 0.3, 0.), v(0.1, 0.6, 0.46));
    }
}

fn lamp_post(p: &mut Painter, root: At, at: Vec3) {
    p.piece(root, Tube, IRON, at + Vec3::Y * 0.12, v(0.5, 0.24, 0.5));
    p.piece(root, Tube, IRON, at + Vec3::Y * 1.2, v(0.13, 2.2, 0.13));
    p.piece(root, Tube, GOLD, at + Vec3::Y * 2.26, v(0.36, 0.09, 0.36));
    p.piece(
        root,
        Ball,
        0xffdf96 | GLOW,
        at + Vec3::Y * 2.52,
        v(0.34, 0.42, 0.34),
    );
    p.part(
        root,
        Point,
        IRON,
        at + Vec3::Y * 2.86,
        v(0.5, 0.3, 0.5),
        Quat::IDENTITY,
    );
    p.halo(root, 0xffcf7a, at + Vec3::Y * 2.52, 1.9);
    p.lamp(root, at + Vec3::Y * 2.4, 0xffcf7a, 130000., 0.15);
}

fn flowers(p: &mut Painter, root: At, at: Vec3) {
    p.piece(
        root,
        Box,
        0x9a94a8 | SLATE,
        at + Vec3::Y * 0.12,
        v(1.5, 0.24, 1.),
    );
    p.sway(root, at + Vec3::Y * 0.2, at + Vec3::Y * 0.6, 0.6);
    p.piece(
        root,
        Box,
        0x4f9e5f | LEAF,
        at + Vec3::Y * 0.3,
        v(1.3, 0.2, 0.8),
    );
    for i in 0..7 {
        let n = noise(at.x as i32 + i, at.z as i32);
        let c = [0xff8fa6, 0xffd257, 0xb58cff, 0xffffff][(n % 4) as usize];
        let x = (i as f32 - 3.) * 0.19;
        let z = ((n >> 3) % 7) as f32 * 0.09 - 0.27;
        p.piece(root, Orb, c, at + v(x, 0.5, z), Vec3::splat(0.2));
    }
    p.still();
}

/// Grande Cristal no centro da praça, sobre a fonte.
fn crystal(p: &mut Painter, root: At) {
    p.piece(
        root,
        Tube,
        0xa9a2b8 | SLATE,
        v(0., 0.1, 0.),
        v(6.2, 0.2, 6.2),
    );
    p.piece(
        root,
        Tube,
        0xbdb6cc | SLATE,
        v(0., 0.34, 0.),
        v(5.4, 0.5, 5.4),
    );
    p.piece(
        root,
        Tube,
        0x6fd0ff | WATER | GLOW,
        v(0., 0.58, 0.),
        v(4.8, 0.04, 4.8),
    );
    p.piece(
        root,
        Tube,
        0xa9a2b8 | SLATE,
        v(0., 0.9, 0.),
        v(2.2, 1.1, 2.2),
    );
    p.piece(
        root,
        Tube,
        0x8d86a4 | SLATE,
        v(0., 1.48, 0.),
        v(2.4, 0.14, 2.4),
    );
    p.piece(root, Tube, GOLD, v(0., 1.36, 0.), v(2.5, 0.08, 2.5));
    let rig = p.actor(root, Vec3::ZERO, Quat::IDENTITY);
    p.commands.entity(rig.entity).insert((
        Motion::default(),
        Occluder {
            scenery_height: 4.6,
            reach: 1.8,
            ..default()
        },
    ));
    let core = p.pivot(rig, v(0., 3.2, 0.), Joint::Float(0.));
    let tall = p.nest(core, v(0., 3.3, 0.), Quat::IDENTITY, v(1., 1.7, 1.));
    for s in [-1., 1.] {
        p.part(
            tall,
            Point,
            0x9fe9ff | GLOW,
            v(0., s * 0.62, 0.),
            v(1.5, 1.24, 1.5),
            if s < 0. {
                pitch(PI) * yaw(PI)
            } else {
                Quat::IDENTITY
            },
        );
    }
    p.halo(core, 0x9fe9ff, v(0., 3.3, 0.), 7.);
    // Quatro cristais menores acendem quando cada chefe cai.
    for (i, c) in PRISM.into_iter().enumerate() {
        let a = i as f32 * FRAC_PI_2 + 0.4;
        let at = v(a.sin() * 2., 1.1, a.cos() * 2.);
        p.piece(
            root,
            Tube,
            0xa9a2b8 | SLATE,
            at * v(1., 0.6, 1.),
            v(0.5, 0.9, 0.5),
        );
        p.part(
            root,
            Point,
            0x5a6278,
            at + Vec3::Y * 0.5,
            v(0.42, 0.7, 0.42),
            yaw(a),
        );
        let lit = p.node(root, at + Vec3::Y * 0.62, Quat::IDENTITY);
        p.gem(lit, c, Vec3::ZERO, 0.56);
        p.commands
            .entity(lit.entity)
            .insert((GreatGem(i), Visibility::Hidden));
        // Bicas da fonte, entre os cristais menores.
        let out = v((a + 0.78).sin(), 0., (a + 0.78).cos());
        super::liquids::jet(
            p,
            root,
            out * 1.12 + Vec3::Y * 1.36,
            out * 1.15 + Vec3::Y * 0.75,
            0.74,
        );
    }
    p.lamp(root, v(0., 4.2, 0.), 0x9fe9ff, 260000., 0.);
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        p.part(
            root,
            Box,
            BRASS,
            v(a.sin() * 3.7, 0.015, a.cos() * 3.7),
            v(0.16, 0.03, 0.8),
            yaw(a),
        );
    }
    p.ring(root, BRASS, v(0., 0.02, 0.), 8.6);
}

fn dock(p: &mut Painter, root: At) {
    let boat = p.group(root, v(-20.4, -0.5, 5.6), yaw(0.25));
    p.piece(boat, Box, PLANK | 0xa8713f, v(0., 0., 0.), v(1.3, 0.4, 2.6));
    for s in [-1., 1.] {
        p.part(
            boat,
            Box,
            0x3f7d9c,
            v(s * 0.7, 0.24, 0.),
            v(0.14, 0.44, 2.8),
            roll(-s * 0.25),
        );
        p.part(
            boat,
            Wedge,
            PLANK | 0xa8713f,
            v(0., 0.1, s * 1.5),
            v(1.2, 0.7, 0.5),
            yaw(0.),
        );
    }
    p.piece(
        boat,
        Box,
        PLANK | 0xb97a48,
        v(0., 0.3, 0.2),
        v(1.2, 0.08, 0.4),
    );
    for (x, z) in [(-20., 1.2), (-20., 3.8), (-16.8, 0.8)] {
        p.piece(root, Tube, TIMBER, v(x, 0.2, z), v(0.3, 1.5, 0.3));
        p.piece(root, Tube, 0xe9d6a6, v(x, 0.7, z), v(0.38, 0.16, 0.38));
    }
    barrel(p, root, v(-15.2, 0., 0.7), 0x5f8a9c);
    let basket = v(-15., 0.2, 4.2);
    p.piece(root, Tube, 0xd9a860, basket, v(0.7, 0.4, 0.7));
    for (x, a) in [(-0.12, 0.3), (0.12, -0.5)] {
        p.part(
            root,
            Ball,
            0x7fc4e8,
            basket + v(x, 0.24, 0.),
            v(0.2, 0.14, 0.46),
            yaw(a),
        );
    }
}

/// Pátio de treino: cerca baixa, alvo e suporte de armas.
fn yard(p: &mut Painter, root: At) {
    let (x0, x1, z0, z1) = (9.2, 19., 3.2, 12.8);
    let post = |p: &mut Painter, at: Vec3| {
        p.piece(root, Box, TIMBER, at + Vec3::Y * 0.4, v(0.2, 0.8, 0.2));
        p.piece(root, Box, GOLD, at + Vec3::Y * 0.83, v(0.26, 0.08, 0.26));
    };
    for i in 0..5 {
        let k = i as f32 / 4.;
        post(p, v(x0 + (x1 - x0) * k, 0., z0));
        post(p, v(x1, 0., z0 + (z1 - z0) * k));
    }
    for y in [0.32, 0.62] {
        p.piece(
            root,
            Box,
            PLANK | 0xa8713f,
            v((x0 + x1) * 0.5, y, z0),
            v(x1 - x0, 0.1, 0.1),
        );
        p.piece(
            root,
            Box,
            PLANK | 0xa8713f,
            v(x1, y, (z0 + z1) * 0.5),
            v(0.1, 0.1, z1 - z0),
        );
    }
    p.ring(root, 0xd8432b, v(14.6, 0.02, 9.2), 3.2);
    let rack = v(11.6, 0., 4.);
    p.piece(
        root,
        Box,
        PLANK | 0x9a6538,
        rack + Vec3::Y * 0.7,
        v(1.8, 0.12, 0.2),
    );
    for s in [-1., 1.] {
        p.piece(
            root,
            Box,
            TIMBER,
            rack + v(s * 0.8, 0.5, 0.),
            v(0.14, 1., 0.3),
        );
    }
    for i in 0..4 {
        let x = -0.54 + i as f32 * 0.36;
        p.part(
            root,
            Tube,
            STEEL,
            rack + v(x, 0.8, 0.12),
            v(0.07, 1.4, 0.07),
            pitch(-0.14),
        );
        p.part(
            root,
            Point,
            STEEL,
            rack + v(x, 1.6, 0.01),
            v(0.16, 0.3, 0.16),
            pitch(-0.14),
        );
    }
}

pub(super) fn gems(
    progress: Res<crate::game::campaign::Progress>,
    mut gems: Query<(&GreatGem, &mut Visibility)>,
) {
    for (g, mut vis) in &mut gems {
        vis.set_if_neq(if progress.crystals[g.0] {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}
