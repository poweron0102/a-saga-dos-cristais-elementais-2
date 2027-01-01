//! Cenário das fases: terreno, vegetação, construções e luz assada.
use super::{
    Occluder,
    art::{Shape::*, *},
    scene::{self, Chest, Door, Receptor},
    surfaces::*,
};
use crate::game::{
    campaign::{REACTOR, THRONE, VILLAGE, terrain::Weather},
    ground,
    heroes::Hero,
    intent::ControlMode,
    maps::{Terrain, walkable},
    settings::Settings,
    tutorial::{Arena, CHEST, LOCKS, Run},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

#[derive(Component)]
pub struct Flame(f32);
/// Pás de moinho: orientação de repouso e ritmo próprio.
#[derive(Component)]
pub(super) struct Sail(Quat, f32);
#[derive(Component)]
pub(super) struct Portal;
#[derive(Component)]
pub(super) struct Guide;

pub(super) fn guide(
    run: Res<Run>,
    mode: Res<ControlMode>,
    time: Res<Time>,
    terrain: Res<Terrain>,
    heroes: Query<(&Hero, &Transform), Without<Guide>>,
    mut arrows: Query<(&ChildOf, &mut Transform, &mut Visibility), With<Guide>>,
) {
    for (parent, mut tr, mut visible) in &mut arrows {
        let Ok((h, at)) = heroes.get(parent.parent()) else {
            continue;
        };
        let from = at.translation.xz();
        if !mode.human(h.id) || !run.cleared || from.distance(terrain.gate) < 2.25 {
            visible.set_if_neq(Visibility::Hidden);
            continue;
        }
        let dir = terrain.heading(from, terrain.gate);
        visible.set_if_neq(Visibility::Inherited);
        tr.translation = ground(dir * (1.58 + 0.11 * (time.elapsed_secs() * 5.).sin()), 0.15);
        tr.rotation = yaw(dir.x.atan2(dir.y));
    }
}

pub fn flicker(time: Res<Time>, mut flames: Query<(&mut Transform, &Flame)>) {
    let t = time.elapsed_secs();
    for (mut tr, f) in &mut flames {
        let fire = (t * 9. + f.0).sin() * 0.12 + (t * 16.3 + f.0 * 2.).sin() * 0.08;
        tr.scale.y = 0.85 * (0.94 + fire);
        tr.rotation = roll((t * 5. + f.0).sin() * 0.19) * yaw(t * 2. + f.0);
    }
}

pub(super) fn animate(
    time: Res<Time>,
    run: Res<Run>,
    weather: Res<Weather>,
    mut sails: Query<(&mut Transform, &Sail)>,
    mut spin: Local<(f32, f32)>,
    mut gates: Query<&mut Visibility, With<Portal>>,
) {
    // As pás ganham velocidade na rajada e a perdem aos poucos.
    let (turn, speed) = &mut *spin;
    let wanted = if weather.gust().is_some() {
        5.
    } else {
        1.1 + weather.warning()
    };
    let dt = time.delta_secs();
    *speed += (wanted - *speed) * (dt * if wanted > *speed { 4. } else { 0.8 }).min(1.);
    *turn += *speed * dt;
    for (mut tr, sail) in &mut sails {
        tr.rotation = sail.0 * roll(*turn * sail.1);
    }
    for mut gate in &mut gates {
        gate.set_if_neq(if run.cleared {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Biome {
    Court,
    Vault,
    Foundry,
    Heart,
    Embers,
    Tide,
    Basalt,
    Cyclone,
    Reactor,
    Village,
}

pub struct Theme {
    pub biome: Biome,
    pub stone: u32,
    pub path: u32,
    pub wall: u32,
    pub side: u32,
    pub grass: u32,
    pub crystal: u32,
    pub bed: u32,
    pub wood: bool,
    pub mood: Mood,
}

fn rgb(c: u32, k: f32, a: f32) -> Vec4 {
    let [r, g, b, _] = color(c).to_linear().to_f32_array();
    Vec4::new(r * k, g * k, b * k, a)
}

pub fn theme(room: u8) -> Theme {
    let base = Theme {
        biome: Biome::Court,
        stone: 0x8d9a92 | SLATE,
        path: 0xc4b59c | COBBLE,
        wall: 0x5f7a7c | BRICK,
        side: 0x4a5f66 | BRICK,
        grass: 0x5fa86e | GRASS,
        crystal: 0x49edcb,
        bed: 0x3d9cc4 | WATER | GLOW,
        wood: true,
        mood: Mood {
            sky: rgb(0xa9c4ff, 0.72, 1.),
            earth: rgb(0x5a5a80, 0.9, 0.),
            sun: rgb(0xffe9c8, 1.25, 0.),
            abyss: rgb(0x0b2438, 1., 0.3),
            level: 0.,
        },
    };
    match room {
        1 => base,
        2 => Theme {
            biome: Biome::Vault,
            stone: 0x8880b4 | SLATE,
            path: 0xb7a3cf | MARBLE,
            wall: 0x615f94 | BRICK,
            side: 0x4d4a7c | BRICK,
            crystal: 0xbd74ff,
            bed: 0x3a74d0 | WATER | GLOW,
            wood: false,
            mood: Mood {
                sky: rgb(0x9fa8ff, 0.66, 1.),
                earth: rgb(0x54428a, 1., 0.),
                sun: rgb(0xd9d2ff, 1.02, 0.),
                abyss: rgb(0x0d1140, 1., 0.3),
                level: 0.,
            },
            ..base
        },
        3 => Theme {
            biome: Biome::Foundry,
            stone: 0x878b9e | PLATE,
            path: 0xc79c82 | SLATE,
            wall: 0x6b6684 | BRICK,
            side: 0x565268 | BRICK,
            crystal: 0x55ffbc,
            bed: 0x46a4a0 | WATER | GLOW,
            mood: Mood {
                sky: rgb(0xa8b6e0, 0.66, 1.),
                earth: rgb(0x6a4a4a, 1., 0.),
                sun: rgb(0xffdcb8, 1.12, 0.),
                abyss: rgb(0x0c2024, 1., 0.3),
                level: 0.,
            },
            ..base
        },
        VILLAGE => Theme {
            biome: Biome::Village,
            stone: 0xc9b795 | SLATE,
            path: 0xd9c6a0 | COBBLE,
            wall: 0x9b93a0 | BRICK,
            side: 0x8d7a62 | ROCK,
            grass: 0x86c870 | GRASS,
            crystal: 0x7fe6ff,
            bed: 0x4fb0dc | WATER | GLOW,
            wood: true,
            mood: Mood {
                sky: rgb(0xbcd2ff, 0.78, 1.),
                earth: rgb(0x7a6a70, 0.9, 0.),
                sun: rgb(0xffe2ae, 1.4, 0.),
                abyss: rgb(0x14405c, 1., 0.22),
                level: 0.,
            },
        },
        10..=13 => Theme {
            biome: Biome::Embers,
            stone: 0x92807f | SLATE,
            path: 0xb98f7c | COBBLE,
            wall: 0x70525a | BRICK,
            side: 0x6b4a48 | ROCK,
            crystal: 0xff7a35,
            bed: 0xffffff | MAGMA | GLOW,
            wood: false,
            mood: Mood {
                sky: rgb(0xb79cc4, 0.6, 1.),
                earth: rgb(0xd0522a, 0.85, 0.),
                sun: rgb(0xffcfa0, 1.05, 0.),
                abyss: rgb(0x7c2208, 1., 0.18),
                level: 0.,
            },
            ..base
        },
        20..=23 => Theme {
            biome: Biome::Tide,
            stone: 0x93b4b8 | SLATE,
            path: 0xb9d4cf | MOSAIC,
            wall: 0x5b8d9c | BRICK,
            side: 0x44707f | BRICK,
            grass: 0x5fae98 | GRASS,
            crystal: 0x5fd8ff,
            bed: 0x2f86c4 | WATER | GLOW,
            wood: false,
            mood: Mood {
                sky: rgb(0x93ccf4, 0.7, 1.),
                earth: rgb(0x2f6f86, 1., 0.),
                sun: rgb(0xdff6ff, 1.05, 0.),
                abyss: rgb(0x06283c, 1., 0.3),
                level: 0.,
            },
        },
        30..=33 => Theme {
            biome: Biome::Basalt,
            stone: 0xb3aa94 | SLATE,
            path: 0xc9ba94 | COBBLE,
            wall: 0x857a70 | BASALT,
            side: 0x6d6258 | ROCK,
            grass: 0x8aa04f | GRASS,
            crystal: 0xb8ec5c,
            bed: 0x3d382f | ROCK,
            wood: true,
            mood: Mood {
                sky: rgb(0xb8b6a6, 0.6, 1.),
                earth: rgb(0x5c5a34, 1., 0.),
                sun: rgb(0xffeebc, 1.05, 0.),
                abyss: rgb(0x14160c, 1., 0.34),
                level: 0.,
            },
        },
        40..=43 => Theme {
            biome: Biome::Cyclone,
            stone: 0xd6dee4 | MARBLE,
            path: 0xe9dcb8 | MARBLE,
            wall: 0xaebfce | BRICK,
            side: 0x93a8bb | BRICK,
            grass: 0x9fd3b0 | GRASS,
            crystal: 0xd4fff2,
            bed: 0xcfe6f7 | PLASTER,
            wood: false,
            mood: Mood {
                sky: rgb(0xcfe2ff, 0.8, 1.),
                earth: rgb(0x8fb0cc, 0.9, 0.),
                sun: rgb(0xfff6e0, 1.2, 0.),
                abyss: rgb(0xa8cbe6, 0.9, 0.42),
                level: 0.,
            },
        },
        REACTOR | THRONE => Theme {
            biome: Biome::Reactor,
            stone: 0x8d86b4 | SLATE,
            path: 0xc3b0dc | MOSAIC,
            wall: 0x5f5890 | BRICK,
            side: 0x4c4676 | PLATE,
            crystal: 0xd8b4ff,
            bed: 0x7f5ae0 | WATER | GLOW,
            wood: false,
            mood: Mood {
                sky: rgb(0xb3a6ff, 0.66, 1.),
                earth: rgb(0x6a3fa0, 1., 0.),
                sun: rgb(0xf2dcff, 1.05, 0.),
                abyss: rgb(0x1c0c48, 1., 0.26),
                level: 0.,
            },
            ..base
        },
        _ => Theme {
            biome: Biome::Heart,
            stone: 0x7d728c | SLATE,
            path: 0xa58594 | SLATE,
            wall: 0x5d5474 | BRICK,
            side: 0x6d4a52 | BRICK,
            crystal: 0xff6943,
            bed: 0xffffff | MAGMA | GLOW,
            wood: false,
            mood: Mood {
                sky: rgb(0x9a9ce0, 0.6, 1.),
                earth: rgb(0xb4452a, 0.9, 0.),
                sun: rgb(0xffc9a4, 0.98, 0.),
                abyss: rgb(0x8a2408, 1., 0.2),
                level: 0.,
            },
            ..base
        },
    }
}

/// Altura do topo de cada tipo de célula. Vazio não tem topo.
pub fn height(tile: u8, seed: u32) -> f32 {
    match tile {
        b'~' | b'i' => -0.36,
        b'D' | b'E' | b'R' | b'o' | b'h' => 0.,
        _ if walkable(tile) => 0.,
        b'#' => 0.86 + (seed % 4) as f32 * 0.48,
        b't' => 0.65 + ((seed >> 4) % 11) as f32 * 0.062,
        _ => 0.32,
    }
}

fn seed_at(pos: Vec2) -> u32 {
    noise(pos.x as i32 + 43, pos.y as i32 + 61)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn rooms(
    mut p: Painter,
    rooms: Query<(Entity, &Arena), Added<Arena>>,
    terrain: Res<Terrain>,
    settings: Res<Settings>,
    mut materials: ResMut<Assets<Gloss>>,
    mut clear: ResMut<ClearColor>,
) {
    for (entity, _) in &rooms {
        let theme = theme(terrain.room);
        p.lamps.clear();
        let mut mood = theme.mood;
        mood.earth.w = if theme.biome == Biome::Cyclone {
            1.4
        } else {
            1.
        };
        p.art.tune(&mut materials, Some(mood), &settings);
        let a = theme.mood.abyss;
        clear.0 = Color::linear_rgb(a.x * 0.6, a.y * 0.6, a.z * 0.6);
        // Escurece o chão ao pé de paredes e as laterais que descem ao abismo.
        let map = terrain.clone();
        p.shade(move |at, n| {
            if n.y > 0.6 {
                let mut near = 0f32;
                for d in [
                    Vec2::X,
                    Vec2::NEG_X,
                    Vec2::Y,
                    Vec2::NEG_Y,
                    Vec2::ONE * 0.7,
                    Vec2::NEG_ONE * 0.7,
                    Vec2::new(0.7, -0.7),
                    Vec2::new(-0.7, 0.7),
                ] {
                    let q = at.xz() + d * 0.75;
                    let c = map.center(map.cell(q));
                    let rise = height(map.tile_at(q), seed_at(c)) - at.y;
                    near += (rise * 0.8).clamp(0., 1.);
                }
                1. - near * 0.085
            } else {
                (1.02 + at.y * 0.1).clamp(0.62, 1.05)
            }
        });
        paint(&mut p, entity, &terrain, &theme);
        p.flush();
    }
}

fn arena(room: u8) -> bool {
    room > 10 && room % 10 == 3 || room == THRONE
}

fn ringed(r: f32) -> bool {
    (5.4..7.5).contains(&r) || (11.4..13.4).contains(&r)
}

fn paint(p: &mut Painter, entity: Entity, terrain: &Terrain, theme: &Theme) {
    let root = p.stage(entity);
    let half = terrain.half();
    let molten = theme.bed & (31 << LAYER_SHIFT) == MAGMA;
    // O leito do vale fica abaixo dos cais e das pontes.
    let reach = ((half + 8.) / 5.).ceil().as_ivec2();
    for i in -reach.x..=reach.x {
        for j in -reach.y..=reach.y {
            let at = v(i as f32 * 5., -2.45, j as f32 * 5.);
            p.piece(root, Box, theme.bed, at, v(5., 0.12, 5.));
            if molten && (i + j) % 2 == 0 {
                p.lamp(root, at + Vec3::Y * 1.3, 0xff5a1a, 300000., 0.4);
            }
        }
    }
    if molten {
        super::liquids::boil(p, root, terrain, -2.38);
    }
    for (pos, tile) in terrain.cells() {
        let at = ground(pos, 0.);
        let seed = seed_at(pos);
        let pick = |n: u32| ((seed >> n) % 11) as f32 / 10.;
        if tile == b'.' {
            if seed.is_multiple_of(7) {
                let h = 0.75 + pick(1) * 1.2;
                p.column(
                    root,
                    (theme.wall, theme.side),
                    at - Vec3::Y * (2.45 - h),
                    h,
                    [true; 4],
                );
            }
            continue;
        }
        if tile == b'=' {
            bridge(p, root, terrain, theme, pos);
            continue;
        }
        if matches!(tile, b'~' | b'i') {
            continue;
        }
        let walk = walkable(tile);
        let height = height(tile, seed);
        let top = at + Vec3::Y * height;
        let open = [Vec2::NEG_Y, Vec2::X, Vec2::Y, Vec2::NEG_X].map(|d| {
            let q = pos + d * 2.;
            let other = terrain.tile_at(q);
            matches!(other, b'.' | b'=' | b'~' | b'i')
                || self::height(other, seed_at(q)) < height - 0.01
        });
        let shade = 0x050505 * (seed % 4);
        let face = match tile {
            b'r' | b'@' | b'D' | b'E' => theme.path,
            b'g' | b't' | b'h' => theme.grass,
            b'#' => theme.wall,
            // Arena de chefe: anéis de outra pedra dão escala e centro ao piso.
            b's' if arena(terrain.room) && ringed(pos.length()) => theme.path,
            _ => theme.stone,
        };
        p.column(root, (face - shade, theme.side), top, height + 2.5, open);
        match tile {
            b't' | b'#' | b'*' => {
                let group = p.actor(root, at, Quat::IDENTITY);
                p.commands.entity(group.entity).insert(Occluder {
                    scenery_height: height
                        + match tile {
                            b't' => 4.3,
                            b'*' => 2.1,
                            _ => 1.9,
                        },
                    ..default()
                });
                let top = Vec3::Y * height;
                match tile {
                    b't' if theme.biome == Biome::Village && !seed.is_multiple_of(3) => {
                        round_tree(p, group, top, seed);
                    }
                    b't' => tree(p, group, top, seed),
                    b'*' => crystals(p, group, top, theme.crystal, seed),
                    _ => rampart(p, group, top, theme, seed),
                }
            }
            b'g' => meadow(p, root, top, seed),
            b'f' => brazier(p, root, top, pick(1) * TAU),
            b'r' if seed.is_multiple_of(5) && pos.length() > 3. => {
                for x in [-0.83, 0.83] {
                    p.part(
                        root,
                        Box,
                        BRASS,
                        at + v(x, 0.005, 0.),
                        v(0.19, 0.024, 0.19),
                        yaw(FRAC_PI_4),
                    );
                }
            }
            _ => {}
        }
        if walk && pos.length() > 2.5 && tile != b'g' {
            for k in 0..seed % 3 {
                let spot = at + v(pick(k + 6) * 1.8 - 0.9, 0.02, pick(k + 11) * 1.8 - 0.9);
                let c = if matches!(theme.biome, Biome::Court | Biome::Village) {
                    0x9fa85a
                } else {
                    theme.wall & 0xffffff
                };
                p.part(root, Box, c, spot, v(0.14, 0.056, 0.09), yaw(k as f32));
            }
        }
    }
    super::liquids::canals(p, root, terrain, theme.stone);
    super::props::gale(p, entity);
    if theme.biome == Biome::Village {
        super::village::paint(p, root, terrain);
    } else {
        horizon(p, root, terrain, theme);
        if terrain.room <= 4 || matches!(terrain.room % 10, 3) || terrain.room == THRONE {
            altar(p, root, terrain, theme);
        }
        portal(p, root, theme, terrain.gate);
    }
    let count = 84 * p.settings.particles as i32 / 100;
    scene::sparks(p, entity, count, half + 3., &[0xff983c]);
}

fn bridge(p: &mut Painter, root: At, terrain: &Terrain, theme: &Theme, pos: Vec2) {
    let at = ground(pos, 0.);
    let wood = theme.wood;
    let base = if wood { PLANK | 0xc68a5c } else { theme.path };
    // Pranchas atravessam o caminho: gira quando a ponte corre em X.
    let along_x = !walkable(terrain.tile_at(pos + Vec2::Y * 2.))
        && !walkable(terrain.tile_at(pos - Vec2::Y * 2.));
    let deck = p.group(root, at, yaw(if along_x { FRAC_PI_2 } else { 0. }));
    p.piece(deck, Box, base, v(0., -0.12, 0.), v(1.98, 0.24, 2.));
    let edge = if wood { 0x734535 } else { theme.wall };
    for side in [-1., 1.] {
        let x = 0.91 * side;
        p.piece(
            deck,
            Box,
            if wood { 0x5b3a38 } else { IRON },
            v(x, -0.3, 0.),
            v(0.16, 0.42, 2.),
        );
        let beside = if along_x {
            Vec2::Y * -side
        } else {
            Vec2::X * side
        };
        if !terrain.fits(pos + beside * 2., 0.1) {
            p.piece(deck, Box, edge, v(x, 0.05, 0.), v(0.3, 1.45, 0.3));
            p.piece(deck, Box, BRASS, v(x, 0.72, 0.), v(0.38, 0.1, 0.38));
            p.piece(deck, Box, GOLD, v(x, 0.82, 0.), v(0.23, 0.1, 0.23));
            for y in [0.22, 0.52] {
                p.piece(
                    deck,
                    Box,
                    if wood { 0x8c5a3c } else { IRON },
                    v(x, y, 0.),
                    v(0.09, 0.09, 2.),
                );
            }
        }
    }
}

/// Silhuetas da margem distante preenchem o enquadramento nas bordas.
fn horizon(p: &mut Painter, root: At, terrain: &Terrain, theme: &Theme) {
    let edge = terrain.half() + 3.;
    for s in [-1., 1.] {
        for along_z in [true, false] {
            let span = if along_z { edge.y } else { edge.x } + 2.;
            let n = (span / 2.).ceil() as i32;
            for i in -n..=n {
                let seed = noise(i + 14, (s * 3.) as i32 + i32::from(along_z) * 7);
                let h = (seed % 7) as f32 * 0.46 + if s < 0. { 2. } else { 0. };
                let pos = if along_z {
                    v(s * edge.x, 0., i as f32 * 2.)
                } else {
                    v(i as f32 * 2., 0., s * edge.y)
                };
                let top = pos + Vec3::Y * (h - 1.5);
                p.column(root, (theme.wall, theme.side), top, h + 1.2, [true; 4]);
                match theme.biome {
                    Biome::Court => tree(p, root, top, seed),
                    Biome::Tide if i % 4 == 0 => {
                        // Nas margens laterais a coluna vizinha cobre o pé da queda, menos
                        // na última.
                        falls(p, root, terrain, pos, h, !along_z || i == n);
                    }
                    Biome::Basalt | Biome::Reactor if i % 3 == 0 => {
                        crystals(p, root, top, theme.crystal, seed);
                    }
                    Biome::Cyclone if i % 3 == 0 => mill(p, root, top, seed, along_z),
                    Biome::Heart | Biome::Embers if i % 3 == 0 => {
                        for k in 0..8 {
                            p.part(
                                root,
                                Hoop,
                                IRON,
                                pos + Vec3::Y * (k as f32 * 0.66),
                                v(0.51, 0.84, 0.12),
                                yaw(k as f32 * FRAC_PI_2),
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

pub fn tree(p: &mut Painter, root: At, at: Vec3, seed: u32) {
    let h = 1.45 + (seed % 6) as f32 * 0.32;
    let hue = 0x020401 * (seed % 7);
    let root = p.group(root, at, yaw((seed % 4) as f32 * FRAC_PI_2));
    p.sway(root, Vec3::Y * (h * 0.35), Vec3::Y * (h + 1.7), 1.);
    p.piece(
        root,
        Box,
        0x8a5a4a | PLANK,
        v(0., h * 0.5, 0.),
        v(0.6, h, 0.6),
    );
    for (offset, d, tall, c) in [
        (v(0., 0., 0.), 2.7, 1.1, 0x2f7f6c),
        (v(-0.54, 0.62, 0.38), 1.96, 1.05, 0x3c9676),
        (v(0.74, 0.24, -0.31), 1.8, 1.1, 0x3f9a74),
        (v(0.16, 1.2, 0.), 1.5, 1., 0x5cb688),
    ] {
        p.piece(
            root,
            Box,
            (c + hue) | LEAF,
            Vec3::Y * h + offset,
            v(d, tall, d * 0.88),
        );
    }
    for i in 0..3 {
        let len = 0.3 + ((seed >> i) % 4) as f32 * 0.17;
        let x = (i - 1) as f32 * 0.7;
        p.piece(
            root,
            Box,
            0x4fa572,
            v(x, h - 0.5 - len * 0.5, 1.13),
            v(0.1, len, 0.08),
        );
        p.piece(
            root,
            Box,
            0x6cc07e,
            v(x + 0.05, h - 0.5 - len, 1.15),
            v(0.2, 0.14, 0.11),
        );
    }
    p.still();
}

/// Copa redonda da vila, mais leve que os pinheiros em blocos do pátio.
pub fn round_tree(p: &mut Painter, root: At, at: Vec3, seed: u32) {
    let h = 1.2 + (seed % 5) as f32 * 0.22;
    let root = p.group(root, at, yaw(seed as f32));
    p.sway(root, Vec3::Y * (h * 0.35), Vec3::Y * (h + 1.9), 1.);
    let hue = 0x030200 * (seed % 6);
    p.piece(
        root,
        Tube,
        0x8a5a4a | PLANK,
        v(0., h * 0.5, 0.),
        v(0.42, h, 0.42),
    );
    for (x, y, z, d, c) in [
        (0., 0.62, 0., 2.05, 0x4f9e5f),
        (0.6, 0.3, 0.42, 1.3, 0x62b268),
        (-0.62, 0.4, 0.2, 1.35, 0x58a862),
        (0.1, 1.3, -0.1, 1.3, 0x7cc774),
    ] {
        p.piece(
            root,
            Ball,
            (c + hue) | LEAF,
            v(x, h + y, z),
            v(d, d * 0.86, d),
        );
    }
    p.still();
}

/// Queda-d'água na margem distante: corre pelo alto da coluna e cai no leito.
fn falls(p: &mut Painter, root: At, terrain: &Terrain, pos: Vec3, h: f32, open: bool) {
    let (top, bed) = (h - 1.46, -2.36);
    let fall = super::liquids::Cascade {
        foot: pos + v(0., bed, 1.),
        wide: 1.3,
        high: top - bed,
        run: 1.7,
    };
    fall.sheets(p, root);
    if open {
        super::liquids::splash(p, root, terrain, fall);
    }
    for s in [-1., 1.] {
        let at = pos + v(s * 0.83, top + 0.05, 0.15);
        p.piece(root, Box, IRON, at, v(0.32, 0.4, 1.7));
    }
    let back = pos + v(0., top + 0.05, -0.75);
    p.piece(root, Box, IRON, back, v(1.98, 0.4, 0.3));
}

/// Moinho de vento das torres. Nas margens laterais ele olha para o lado, para
/// as pás não atravessarem as colunas vizinhas.
fn mill(p: &mut Painter, root: At, top: Vec3, seed: u32, sideways: bool) {
    let turn = yaw(if sideways { FRAC_PI_2 } else { 0. });
    let tower = p.group(root, top, turn);
    p.piece(
        tower,
        Skirt,
        0xe9e2d0 | PLASTER,
        Vec3::Y * 1.1,
        v(1.5, 2.2, 1.5),
    );
    p.piece(tower, Point, 0x4f86a8, Vec3::Y * 2.6, v(1.7, 1., 1.7));
    p.piece(tower, Box, IRON, v(0., 1.9, 0.75), v(0.14, 0.14, 0.7));
    let rest = turn * roll(seed as f32);
    let hub = p.node(root, top + turn * v(0., 1.9, 1.1), rest);
    let pace = 0.85 + (seed % 5) as f32 * 0.07;
    p.commands.entity(hub.entity).insert(Sail(rest, -pace));
    p.piece(hub, Orb, GOLD, Vec3::ZERO, Vec3::splat(0.3));
    for i in 0..4 {
        let blade = p.group(hub, Vec3::ZERO, roll(i as f32 * FRAC_PI_2));
        p.piece(blade, Box, 0xf6f1e4, v(0.18, 0.9, 0.), v(0.42, 1.5, 0.05));
        p.piece(blade, Box, 0x8a5a4a, v(0., 0.9, 0.), v(0.08, 1.7, 0.08));
    }
}

pub fn meadow(p: &mut Painter, root: At, at: Vec3, seed: u32) {
    for j in 0..5 {
        let n = noise(seed as i32, j);
        let base = at
            + v(
                (n % 17) as f32 * 0.11 - 0.9,
                0.,
                ((n >> 4) % 17) as f32 * 0.11 - 0.9,
            );
        let h = 0.16 + ((n >> 8) % 8) as f32 * 0.045;
        p.sway(root, base, base + Vec3::Y * h, 0.45 + h);
        for s in [-1., 1.] {
            p.part(
                root,
                Wedge,
                if s < 0. { 0x9ad066 } else { 0x5fb872 },
                base + v(s * 0.06, h * 0.45, 0.),
                v(0.11, h, 0.08),
                roll(-s * 0.32),
            );
        }
        if n.is_multiple_of(4) {
            let c = if j % 2 == 0 { 0xffc64a } else { 0xff8fa6 };
            p.piece(
                root,
                Orb,
                c,
                base + Vec3::Y * (h + 0.04),
                v(0.17, 0.12, 0.17),
            );
        }
    }
    p.still();
}

pub fn pillar(p: &mut Painter, root: At, at: Vec3, stone: u32, h: f32) {
    let flat = stone & 0xffffff;
    for (y, d, tall, c) in [
        (h * 0.5, 1.12, h, stone),
        (0.24, 1.5, 0.48, IRON),
        (h - 0.25, 1.32, 0.16, BRASS),
        (h, 1.46, 0.3, flat | SLATE),
    ] {
        p.piece(root, Box, c, at + Vec3::Y * y, v(d, tall, d));
    }
}

/// Cano de latão com cintas de ferro.
fn pipe(p: &mut Painter, root: At, at: Vec3, height: f32, d: f32) {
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

/// Topo das muralhas, com variações por bioma.
fn rampart(p: &mut Painter, root: At, top: Vec3, theme: &Theme, seed: u32) {
    match theme.biome {
        Biome::Foundry => pipe(p, root, top, 1.1 + ((seed >> 3) % 11) as f32 * 0.18, 0.96),
        Biome::Court => meadow(p, root, top, seed),
        Biome::Village => {
            p.piece(
                root,
                Box,
                0xd9c6a0 | SLATE,
                top + Vec3::Y * 0.05,
                v(2.1, 0.26, 2.1),
            );
            for s in [-1., 1.] {
                p.piece(
                    root,
                    Box,
                    theme.wall,
                    top + v(s * 0.62, 0.42, 0.),
                    v(0.62, 0.6, 1.9),
                );
            }
        }
        Biome::Embers if seed.is_multiple_of(4) => {
            pipe(p, root, top, 1.2 + ((seed >> 3) % 9) as f32 * 0.16, 0.8);
        }
        Biome::Tide => {
            p.piece(
                root,
                Box,
                theme.stone,
                top + Vec3::Y * 0.02,
                v(2.05, 0.22, 2.05),
            );
            if seed.is_multiple_of(4) {
                p.piece(root, Tube, IRON, top + Vec3::Y * 0.5, v(1.1, 0.9, 1.1));
                p.piece(
                    root,
                    Tube,
                    0x8fdcff | GLOW,
                    top + Vec3::Y * 0.97,
                    v(0.8, 0.06, 0.8),
                );
            }
        }
        Biome::Cyclone if seed.is_multiple_of(3) => {
            p.piece(
                root,
                Box,
                theme.stone,
                top + Vec3::Y * 0.02,
                v(2.05, 0.22, 2.05),
            );
            p.piece(root, Tube, 0x8a5a4a, top + Vec3::Y * 1.2, v(0.1, 2.4, 0.1));
            let mast = top + v(0.15, 2.1, 0.);
            p.flutter(root, mast, mast + Vec3::X * 1.35);
            for k in 0..3 {
                let c = if k % 2 == 0 { 0xf6f1e4 } else { 0x5fb8c4 };
                p.part(
                    root,
                    Box,
                    c,
                    top + v(0.42 + 0.44 * k as f32, 2.1 - 0.05 * k as f32, 0.),
                    v(0.46, 0.5 - 0.1 * k as f32, 0.05),
                    yaw(0.12 * k as f32),
                );
            }
            p.still();
        }
        _ => {
            p.piece(
                root,
                Box,
                theme.stone,
                top + Vec3::Y * 0.02,
                v(2.05, 0.22, 2.05),
            );
            if seed.is_multiple_of(3) {
                pillar(p, root, top, theme.wall, 1.5);
            }
        }
    }
}

pub fn brazier(p: &mut Painter, root: At, at: Vec3, phase: f32) {
    pillar(p, root, at, 0x8a87a4 | BRICK, 0.7);
    let center = at + Vec3::Y * 0.95;
    p.part(root, Skirt, BRASS, center, v(0.99, 0.52, 0.99), pitch(PI));
    p.piece(root, Tube, IRON, center + Vec3::Y * 0.26, v(1.1, 0.14, 1.1));
    p.piece(
        root,
        Tube,
        GLOW | 0xff7a2a,
        center + Vec3::Y * 0.31,
        v(0.86, 0.1, 0.86),
    );
    flames(p, root, center, phase);
    p.halo(root, 0xff8935, center + Vec3::Y * 0.6, 3.4);
    p.lamp(root, center + Vec3::Y * 0.77, 0xff8935, 335000., 1.);
}

/// Três línguas de fogo que tremem, com o pé em `at`.
pub fn flames(p: &mut Painter, root: At, at: Vec3, phase: f32) {
    for i in 0..3 {
        let base = at + v((i - 1) as f32 * 0.19, if i == 1 { 0.82 } else { 0.56 }, 0.);
        let fire = p.solo(
            root,
            Point,
            GLOW | if i == 1 { 0xffda49 } else { 0xff5a1e },
            base,
            v(0.48, 0.85, 0.46),
            Quat::IDENTITY,
        );
        p.commands.entity(fire).insert(Flame(phase + i as f32));
    }
}

pub fn crystals(p: &mut Painter, root: At, at: Vec3, c: u32, seed: u32) {
    for i in -1..=1 {
        let size = if i == 0 { 0.92 } else { 0.55 };
        let spot = at + v(i as f32 * 0.55, size, 0.);
        let turn = yaw((seed % 4) as f32) * roll(-0.46 * i as f32);
        let gem = p.nest(root, spot, turn, v(1., 1.92, 1.));
        for sign in [-1., 1.] {
            p.part(
                gem,
                Point,
                c | GLOW,
                v(0., sign * size * 0.39, 0.),
                v(size, size * 0.78, size),
                if sign < 0. {
                    pitch(PI) * yaw(PI)
                } else {
                    Quat::IDENTITY
                },
            );
        }
    }
    p.halo(root, c, at + Vec3::Y * 1.1, 3.6);
    p.lamp(root, at + Vec3::Y * 1.7, c, 245000., 0.);
}

fn altar(p: &mut Painter, root: At, terrain: &Terrain, theme: &Theme) {
    let c = theme.crystal;
    // Laços concêntricos e bússola de latão gravada na pedra. Na arena de chefe
    // ficam só os escuros: latão ali se confunde com marca de golpe.
    let arena = arena(terrain.room);
    for (d, ink, y) in [
        (5.28, IRON, 0.011),
        (5.08, BRASS, 0.014),
        (4.58, IRON, 0.012),
        (2.48, BRASS, 0.015),
    ] {
        if !arena || ink == IRON {
            p.ring(root, ink, v(0., y, 0.), d);
        }
    }
    if arena {
        p.lamp(root, v(0., 3., 0.), c, 175000., 0.);
        return;
    }
    for i in 0..16 {
        let a = i as f32 * TAU / 16.;
        let axis = v(a.sin(), 0., a.cos());
        if i % 4 == 0 {
            for (d, ink, y, h) in [(0.59, IRON, 0.016, 0.036), (0.27, c | GLOW, 0.04, 0.024)] {
                p.part(
                    root,
                    Box,
                    ink,
                    axis * 2.4 + Vec3::Y * y,
                    v(d, h, d),
                    yaw(a + FRAC_PI_4),
                );
            }
        } else {
            p.part(
                root,
                Box,
                GOLD,
                axis * 2.4 + Vec3::Y * 0.022,
                v(0.07, 0.027, 0.33),
                yaw(a),
            );
        }
    }
    p.lamp(root, v(0., 3., 0.), c, 175000., 0.);
    match terrain.room {
        2 => {
            for a in [0., FRAC_PI_4] {
                let seal = p.group(root, Vec3::ZERO, yaw(a));
                for side in [-1., 1.] {
                    p.piece(
                        seal,
                        Box,
                        BRASS,
                        v(side * 1.55, 0.018, 0.),
                        v(0.053, 0.014, 3.15),
                    );
                    p.piece(
                        seal,
                        Box,
                        BRASS,
                        v(0., 0.018, side * 1.55),
                        v(3.15, 0.014, 0.053),
                    );
                }
            }
            p.ring(root, GLOW | c, v(0., 0.04, 0.), 2.17);
            for (i, at) in LOCKS.into_iter().enumerate() {
                p.piece(root, Skirt, BRASS, ground(at, 0.3), v(1.3, 0.6, 1.3));
                let gem = p.node(root, ground(at, 1.23), Quat::IDENTITY);
                p.gem(gem, c, Vec3::ZERO, 0.76);
                p.commands.entity(gem.entity).insert(Receptor(i));
                p.lamp(root, ground(at, 1.5), c, 125000., 0.);
            }
        }
        3 => {
            for side in [-1., 1.] {
                for x in [3.22, 3.88] {
                    p.piece(
                        root,
                        Box,
                        BRASS,
                        v(side * x, 0.027, 0.),
                        v(0.11, 0.054, 9.8),
                    );
                }
                for k in -8..=8 {
                    p.piece(
                        root,
                        Box,
                        IRON,
                        v(side * 3.55, 0.014, k as f32 * 0.57),
                        v(1.04, 0.042, 0.17),
                    );
                }
            }
            p.ring(root, GLOW | c, v(0., 0.04, 0.), 2.17);
            let chest = p.node(root, ground(CHEST, 0.), Quat::IDENTITY);
            for h in [0.3, 0.7] {
                p.piece(
                    chest,
                    Box,
                    PLANK | 0xc47a46,
                    v(0., h, 0.),
                    v(1.35, 0.47, 0.91),
                );
            }
            for x in [-0.5, 0., 0.5] {
                p.piece(chest, Box, GOLD, v(x, 0.5, 0.), v(0.12, 0.97, 0.96));
            }
            p.gem(chest, 0xffdc60, v(0., 1.4, 0.), 0.41);
            p.lamp(root, ground(CHEST, 2.), 0xffac35, 160000., 0.);
            p.commands.entity(chest.entity).insert(Chest);
        }
        _ => {}
    }
}

pub fn portal(p: &mut Painter, root: At, theme: &Theme, gate: Vec2) {
    let at = ground(gate, 0.) - Vec3::Z * 0.8;
    for sign in [-1., 1.] {
        let foot = at + Vec3::X * sign * 2.;
        pillar(p, root, foot, theme.wall, 3.65);
        p.gem(root, theme.crystal, foot + v(0., 2.1, 0.66), 0.44);
        p.piece(
            root,
            Box,
            theme.stone,
            foot + v(-sign * 0.4, 3.32, 0.),
            v(1.35, 0.58, 1.15),
        );
    }
    p.piece(
        root,
        Box,
        theme.wall,
        at + Vec3::Y * 3.94,
        v(5.82, 0.76, 1.32),
    );
    p.part(
        root,
        Box,
        BRASS,
        at + v(0., 3.88, 0.68),
        v(1., 1., 0.24),
        roll(FRAC_PI_4),
    );
    let door = p.node(root, at, Quat::IDENTITY);
    for i in -3..=3 {
        p.piece(
            door,
            Box,
            PLANK | 0xa75c3c,
            v(i as f32 * 0.39, 1.59, 0.),
            v(0.37, 3.2, 0.3),
        );
    }
    for y in [0.52, 2.62] {
        p.piece(door, Box, IRON, v(0., y, 0.), v(2.84, 0.16, 0.44));
    }
    p.gem(door, ORANGE, v(0., 1.48, 0.32), 0.67);
    p.commands.entity(door.entity).insert(Door);
    let open = p.node(root, at, Quat::IDENTITY);
    let c = 0x39ff9e;
    p.piece(
        open,
        Box,
        GLASS | GLOW | c,
        v(0., 1.55, 0.),
        v(2.82, 3.3, 0.16),
    );
    p.halo(open, c, v(0., 1.6, 0.4), 6.);
    p.commands
        .entity(open.entity)
        .insert((Portal, Visibility::Hidden));
}
