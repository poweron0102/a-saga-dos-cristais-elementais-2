//! Pinta a planta com as mesmas peças, texturas e luz assada do jogo.
use super::{blocks, land::*};
use crate::game::{
    enemies::Kind as Foe,
    magic::Rune,
    visuals::{
        art::{Shape::*, *},
        dungeon::{brazier, crystals, portal, theme},
        liquids::spray,
        scenery::*,
        surfaces::*,
    },
};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

fn faces(kind: Kind) -> (u32, u32, f32) {
    match kind {
        Kind::Grass => (MOSS | GRASS, EARTH | ROCK, 0.17),
        Kind::Dirt => (0xcb9a68 | PLASTER, EARTH | ROCK, 0.1),
        Kind::Cobble => (0xd6c3a2 | COBBLE, 0x9c8a78 | BRICK, 0.14),
        Kind::Stone => (0xb9c2b4 | SLATE, 0x7f8f8c | BRICK, 0.14),
        Kind::Stair => (0xd9d3bd | SLATE, 0xa39c8c | SLATE, 0.16),
        Kind::Mosaic => (0x9fd0c8 | MOSAIC, 0x7f8f8c | BRICK, 0.),
        Kind::Brick => (0xa9b3a8 | SLATE, 0x86938f | BRICK, 0.16),
        Kind::Rock => (0xa7a194 | ROCK, 0x8f887f | ROCK, 0.),
        Kind::Bed => (0x54808a | ROCK, 0x6f7d78 | ROCK, 0.),
        Kind::Ice => (0xcdf4ff | ICE, 0x9fdcf4 | ICE, 0.1),
        Kind::HardIce => (0x7fb4ec | ICE, 0x5f94d4 | ICE, 0.1),
    }
}

pub fn world(p: &mut Painter, entity: Entity, land: &Land, flat: bool, old_sun: bool) {
    let root = p.stage(entity);
    let pixel = p.art.pixel;
    water(p, root, flat);
    if pixel {
        blocks::ground(p, root, land, old_sun);
        blocks::growth(p, root, land, flat);
        blocks::life(p, root, land, flat);
    } else {
        ground(p, root, land, flat);
        growth(p, root, land, flat);
    }
    if !flat {
        bridge(p, root, land);
        overlook(p, root);
    }
    let y = |x: f32, z: f32| land.top(Vec2::new(x, z));
    // Portão, com o mesmo modelo das salas de hoje.
    let mut look = theme(1);
    look.wall = 0x86938f | BRICK;
    look.stone = 0xb9c2b4 | SLATE;
    let sill = p.group(root, v(26.5, y(26.5, 5.5), 4.4), Quat::IDENTITY);
    portal(p, sill, &look, Vec2::ZERO);
    for (x, z) in [
        (21.5, 6.5),
        (31.5, 6.5),
        (18.5, 13.5),
        (32.5, 21.5),
        (19.5, 28.5),
        (28.5, 28.5),
        (19.5, 47.5),
        (28.5, 47.5),
    ] {
        let at = p.nest(root, v(x, y(x, z), z), Quat::IDENTITY, Vec3::splat(0.72));
        brazier(p, at, Vec3::ZERO, x);
    }
    for (x, z, h) in [
        (19.5, 14.5, 3.4),
        (19.5, 19.5, 2.1),
        (30.5, 14.5, 1.3),
        (30.5, 20.5, 3.4),
        (22.5, 12.5, 2.8),
    ] {
        column(p, root, v(x, y(x, z), z), h);
    }
    for (x, z, n) in [
        (31.3, 17.6, 2),
        (18.6, 16.6, 1),
        (34.6, 41.5, 3),
        (33.4, 42.6, 1),
        (16.7, 37.4, 2),
        (29.4, 50.4, 2),
        (11.4, 21.4, 1),
    ] {
        let at = v(x, y(x, z), z);
        if pixel {
            blocks::supplies(p, root, at, n);
        } else {
            crates(p, root, at, n);
        }
    }
    chest(p, root, v(31.9, y(31.9, 31.9), 31.9));
    chest(p, root, v(9.9, y(9.9, 38.4), 38.4));
    for (x, z) in [(29.5, 25.5), (17.5, 25.5), (30.5, 37.5), (18.5, 43.5)] {
        torch(p, root, v(x, y(x, z), z));
    }
    // Porta de bobina, no paredão de oeste.
    coil(p, root, v(8.1, y(9.5, 16.5), 16.5), FRAC_PI_2);
}

fn ground(p: &mut Painter, root: At, land: &Land, flat: bool) {
    for (c, cell) in land.cells() {
        let at = c.as_vec2() + 0.5;
        // Ordem do Painter: norte, leste, sul, oeste.
        let drop = [IVec2::NEG_Y, IVec2::X, IVec2::Y, IVec2::NEG_X].map(|d| {
            let under = land.get(c + d).map_or(VALLEY - 1., |n| n.top);
            (cell.top - under).max(0.)
        });
        let (face, side, lip) = faces(cell.kind);
        // Cada bloco tem um tom, e a grade aparece sem precisar de linha.
        let k = 0.93 + (noise(c.x * 7, c.y * 13) % 16) as f32 * 0.009;
        // No jogo de hoje a paisagem de fora é sempre a mesma pedra.
        let k = if cell.wild && flat { k * 0.94 } else { k };
        let top = v(at.x, cell.top, at.y);
        // Barranco alto: terra em cima, pedra embaixo.
        let soil = 1.5 + (noise(c.x, c.y * 5) % 3) as f32 * 0.5;
        if matches!(cell.kind, Kind::Grass | Kind::Dirt) && drop.iter().any(|d| *d > soil + 0.6) {
            p.tower(
                root,
                (toned(face, k), toned(side, k)),
                top,
                0.5,
                drop.map(|d| d.min(soil)),
                lip,
            );
            let (face, side, _) = faces(Kind::Rock);
            p.tower(
                root,
                (toned(face, k), toned(side, k)),
                top - Vec3::Y * soil,
                0.5,
                drop.map(|d| (d - soil).max(0.)),
                0.,
            );
            continue;
        }
        p.tower(root, (toned(face, k), toned(side, k)), top, 0.5, drop, lip);
        // Cascalho e folhas caídas, como no chão das salas de hoje.
        let seed = noise(c.x + 5, c.y + 23);
        let ink = match cell.kind {
            Kind::Dirt => 0xb5895c,
            Kind::Stone | Kind::Cobble if !cell.wild => 0x9fa85a,
            _ => continue,
        };
        for i in 0..(seed % 7).saturating_sub(3) {
            let pick = |n: u32| ((seed >> (n + i * 3)) % 9) as f32 * 0.1 - 0.4;
            let d = 0.09 + (seed >> i & 3) as f32 * 0.03;
            p.part(
                root,
                Box,
                ink,
                top + v(pick(2), 0.02, pick(6)),
                v(d * 1.4, 0.06, d),
                yaw(i as f32 + seed as f32),
            );
        }
    }
}

fn water(p: &mut Painter, root: At, flat: bool) {
    let blue = 0x46b4d6 | WATER | GLOW;
    // Faixas de água, uma folha por trecho.
    let mut sheet = |x: f32, z: f32, w: f32, d: f32, y: f32| {
        p.piece(
            root,
            Box,
            blue,
            v(x + w * 0.5, y - 0.05, z + d * 0.5),
            v(w, 0.1, d),
        );
    };
    for i in 0..8 {
        sheet(8. + i as f32 * 4., 29., 4., 7., POOL);
    }
    if flat {
        return;
    }
    for i in 0..6 {
        sheet(LO.x as f32 + i as f32 * 4.35, 31., 4.35, 3., SPRING - 0.4);
    }
    // Cachoeira de cima e o ralo a leste, que despenca no vale.
    let mouth = SPRING - 0.42;
    for (x, top, foot, z0, z1) in [
        (8.12, mouth, POOL, 31., 34.),
        (40.1, POOL, VALLEY, 30., 35.),
    ] {
        let tall = top - foot;
        p.piece(
            root,
            Box,
            0x8fdcff | WATER | GLOW,
            v(x, foot + tall * 0.5, (z0 + z1) * 0.5),
            v(0.24, tall, z1 - z0),
        );
        for k in 0..7 {
            let z = z0 + 0.3 + (z1 - z0 - 0.6) * k as f32 / 6.;
            let d = 0.5 + (noise(k, 3) % 5) as f32 * 0.09;
            p.piece(
                root,
                Ball,
                0xe9fbff,
                v(x + 0.35, foot + 0.02, z),
                v(d * 1.2, d * 0.5, d),
            );
        }
    }
    for z in [31.5, 32.5, 33.5] {
        spray(p, root, v(8.7, POOL, z), 1.2);
    }
}

/// Ponte de madeira com guarda-corpo, estacas e folga para passar por baixo.
fn bridge(p: &mut Painter, root: At, land: &Land) {
    for (c, y) in &land.decks {
        let at = v(c.x as f32 + 0.5, *y, c.y as f32 + 0.5);
        let k = 0.9 + (noise(c.x, c.y * 3) % 9) as f32 * 0.022;
        p.piece(
            root,
            Box,
            toned(0xc68a5c | PLANK, k),
            at - Vec3::Y * 0.12,
            v(1.02, 0.24, 0.96),
        );
    }
    let (z0, z1, y) = (24., 37., 5.);
    let mid = (z0 + z1) * 0.5;
    for x in [12., 14.] {
        p.piece(
            root,
            Box,
            TIMBER | PLANK,
            v(x, y - 0.36, mid),
            v(0.24, 0.3, z1 - z0),
        );
        for h in [0.45, 0.85] {
            p.piece(root, Box, TIMBER, v(x, y + h, mid), v(0.1, 0.12, z1 - z0));
        }
        for i in 0..=6 {
            p.piece(
                root,
                Box,
                0x734535,
                v(x, y + 0.45, z0 + 0.1 + (z1 - z0 - 0.2) / 6. * i as f32),
                v(0.22, 1.2, 0.22),
            );
        }
        for z in [27.5, 32.5] {
            let foot = land.top(Vec2::new(x + 0.2, z));
            p.piece(
                root,
                Box,
                TIMBER | PLANK,
                v(x, (y + foot) * 0.5 - 0.3, z),
                v(0.42, y - foot, 0.42),
            );
        }
    }
    for z in [27.5, 32.5] {
        p.piece(
            root,
            Box,
            TIMBER | PLANK,
            v(13., y - 1.5, z),
            v(2.2, 0.26, 0.26),
        );
    }
}

fn growth(p: &mut Painter, root: At, land: &Land, flat: bool) {
    let taken: Vec<Vec2> = vec![Vec2::new(24.5, 38.), Vec2::new(25., 17.)];
    for (c, cell) in land.cells() {
        let at = c.as_vec2() + 0.5;
        let top = v(at.x, cell.top, at.y);
        let seed = noise(c.x + 311, c.y + 97);
        let lush = drift(at, 6., 12);
        if cell.kind == Kind::Grass && !taken.iter().any(|t| t.distance(at) < 2.) {
            let dense = if cell.wild { 3 } else { 4 };
            if seed.is_multiple_of(dense) || lush > 0.7 && seed.is_multiple_of(2) {
                tufts(p, root, top, seed);
            } else if seed % 17 == 3 && cell.top > VALLEY + 5. {
                bush(p, root, top, seed);
            }
        }
        if !cell.wild || cell.kind != Kind::Grass {
            if cell.kind == Kind::Bed && c.x < 40 && c.x > 12 && seed.is_multiple_of(19) && !flat {
                reeds(p, root, v(at.x, POOL - 0.1, at.y), seed);
            }
            continue;
        }
        // Árvore só onde a copa não tapa a área de jogo: morros a oeste e ao
        // norte, e o fundo do vale.
        let deep = cell.top < -4.;
        let back = at.x < 7. || at.y < -1.;
        if (deep || back) && lush > 0.38 && c.x.rem_euclid(4) == 1 && c.y.rem_euclid(4) == 2 {
            let nudge = v((seed % 3) as f32 - 1., 0., ((seed >> 3) % 3) as f32 - 1.);
            let spot = top + nudge;
            let foot = land.top(spot.xz());
            if (foot - cell.top).abs() < 1.6 {
                oak(p, root, v(spot.x, foot, spot.z), seed);
            }
        }
    }
}

/// O que se vê do alto: ruínas no vale e as engrenagens da Forja na muralha.
fn overlook(p: &mut Painter, root: At) {
    for (x, z, top, wide) in [
        (45.5, 21.5, -2.4, 2.4),
        (50.5, 28.5, -4.6, 2.4),
        (46.5, 40.5, -5.6, 2.6),
        (55.5, 34.5, -6.4, 2.4),
        (41.5, 51.5, -5., 2.2),
    ] {
        let tall = top - VALLEY + 1.;
        p.piece(
            root,
            Box,
            0x86938f | BRICK,
            v(x, top - tall * 0.5, z),
            v(wide, tall, wide),
        );
        p.piece(
            root,
            Box,
            0xb9c2b4 | SLATE,
            v(x, top, z),
            v(wide + 0.5, 0.5, wide + 0.5),
        );
        p.piece(
            root,
            Box,
            MOSS | GRASS,
            v(x - 0.2, top + 0.3, z),
            v(wide - 0.5, 0.2, wide),
        );
    }
    for (center, face, d, pace) in [
        (v(20.9, 9.3, 3.2), Quat::IDENTITY, 4.4, 0.25),
        (v(32., 9., 3.2), Quat::IDENTITY, 3.4, -0.34),
    ] {
        gear(p, root, center, face, d, pace);
    }
    crystals(p, root, v(37.4, 5., 17.4), 0x49edcb, 3);
}

/// Inimigos parados nos postos, em quatro alturas diferentes.
pub const POSTS: [(Vec2, Foe, Option<Rune>); 7] = [
    (Vec2::new(35.2, 13.1), Foe::Shooter, Some(Rune::Fire)),
    (Vec2::new(36.3, 18.4), Foe::Shooter, Some(Rune::Water)),
    (Vec2::new(22.4, 16.4), Foe::Automaton, Some(Rune::Earth)),
    (Vec2::new(23.4, 19.8), Foe::Automaton, None),
    (Vec2::new(29.6, 16.2), Foe::Automaton, Some(Rune::Air)),
    (Vec2::new(22.4, 25.4), Foe::Automaton, Some(Rune::Fire)),
    (Vec2::new(12.3, 20.6), Foe::Shooter, Some(Rune::Earth)),
];
