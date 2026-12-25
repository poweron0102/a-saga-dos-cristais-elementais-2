//! O mesmo mapa com a tira de blocos 16 × 16. Aqui a textura é presa à face, e
//! não projetada no mundo: a grama escorre sempre do alto do bloco.
use super::{land::*, tiles::*};
use crate::game::visuals::{
    art::{Shape::*, *},
    scenery::toned,
    surfaces::*,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

/// Verde do capim, da folha e da trepadeira, que chegam em cinza.
const BLADE: u32 = 0x8ccb4c;
const FOLIAGE: [u32; 4] = [0x7fc04a, 0x96cf55, 0x5fae5a, 0xb4cc4c];

/// Solta no ar: pólen e fagulha.
#[derive(Component)]
pub struct Mote(Vec3, f32);
#[derive(Component)]
pub struct Butterfly(Vec3, f32);
#[derive(Component)]
pub struct Flap(f32);

fn block(layer: u32, tint: u32) -> Tile {
    Tile {
        layer,
        tint,
        cut: false,
    }
}

fn cut(layer: u32, tint: u32) -> Tile {
    Tile {
        layer,
        tint,
        cut: true,
    }
}

fn hash(c: IVec2, salt: i32) -> u32 {
    noise(c.x * 7 + salt * 131, c.y * 13 - salt * 17)
}

fn pick(list: &[u32], n: u32) -> u32 {
    list[n as usize % list.len()]
}

/// Topo de cada bloco. Só a pedra lisa e o que não tem sentido próprio gira.
fn lid(kind: Kind, c: IVec2, shore: bool) -> (u32, u32) {
    let n = hash(c, 1);
    let at = c.as_vec2();
    let turn = hash(c, 2) % 4;
    match kind {
        Kind::Grass if shore && drift(at, 3.1, 21) > 0.45 => (pick(&[SAND, SAND, GRAVEL], n), 0),
        Kind::Grass if drift(at, 3.7, 22) > 0.86 => (PODZOL_TOP, turn),
        Kind::Grass => (
            pick(&[GRASS_TOP, GRASS_TOP_1, GRASS_TOP_2, GRASS_TOP_3], n),
            turn,
        ),
        Kind::Dirt => {
            let mix = drift(at, 2.6, 23);
            let layer = if mix > 0.66 {
                GRAVEL
            } else if mix > 0.34 {
                COARSE_DIRT
            } else {
                pick(&[DIRT, DIRT1], n)
            };
            (layer, turn)
        }
        Kind::Cobble if n.is_multiple_of(7) => (MOSSY_COBBLESTONE, turn),
        Kind::Cobble => (pick(&[COBBLESTONE, COBBLESTONE1], n / 7), turn),
        Kind::Stone => {
            let layer = match n % 13 {
                0 => CRACKED_STONE_BRICKS,
                1 | 2 => MOSSY_STONE_BRICKS,
                3 => STONE_SLAB_TOP,
                4 => POLISHED_ANDESITE,
                _ => pick(&[STONE_BRICKS, STONE_BRICKS2, STONE_BRICKS4], n / 13),
            };
            (layer, 0)
        }
        Kind::Stair => (pick(&[STONE_BRICKS, STONE_BRICKS2, STONE_BRICKS4], n), 0),
        Kind::Mosaic => (
            if n.is_multiple_of(5) {
                DARK_PRISMARINE
            } else {
                PRISMARINE_BRICKS
            },
            0,
        ),
        Kind::Brick => (pick(&[STONE_SLAB_TOP, COBBLESTONE, COBBLESTONE1], n), 0),
        Kind::Rock => (
            pick(&[STONE, STONE1, STONE3, ANDESITE, MOSSY_COBBLESTONE], n),
            turn,
        ),
        Kind::Bed => (pick(&[GRAVEL, SAND, GRAVEL], n), turn),
        Kind::Ice => (ICE_THIN, turn),
        Kind::HardIce => (ICE_THICK, turn),
    }
}

/// Face lateral, contada em blocos a partir do alto.
fn side(kind: Kind, c: IVec2, deep: u32, face: i32, bare: bool) -> u32 {
    let n = hash(c + IVec2::splat(deep as i32 * 3), 5 + face);
    let bed = |n: u32| match n % 23 {
        0 => IRON_ORE,
        1..=4 => MOSSY_COBBLESTONE,
        5..=8 => ANDESITE,
        9 | 10 => COBBLESTONE,
        _ => pick(&[STONE, STONE1, STONE3], n / 23),
    };
    // Quanto de terra há antes da rocha.
    let soil = 2 + hash(c, 9) % 2;
    match kind {
        Kind::Grass if deep == 0 && !bare => GRASS_SIDE,
        Kind::Grass | Kind::Dirt if deep < soil => pick(&[DIRT, DIRT1, DIRT, COARSE_DIRT], n),
        Kind::Grass | Kind::Dirt | Kind::Rock | Kind::Bed => bed(n),
        Kind::Cobble => pick(&[COBBLESTONE, COBBLESTONE1, MOSSY_COBBLESTONE], n),
        Kind::Stair if deep == 0 => STONE_SLAB_SIDE,
        Kind::Brick if deep == 0 && n.is_multiple_of(9) => CHISELED_STONE_BRICKS,
        Kind::Stone | Kind::Stair | Kind::Mosaic | Kind::Brick => match n % 11 {
            0 | 1 => MOSSY_STONE_BRICKS,
            2 => CRACKED_STONE_BRICKS,
            _ => pick(&[STONE_BRICKS, STONE_BRICKS2, STONE_BRICKS4], n / 11),
        },
        Kind::Ice => ICE_THIN,
        Kind::HardIce => ICE_THICK,
    }
}

/// Um tom por bloco e manchas largas de cor, para a grama não virar tapete.
fn shade_of(kind: Kind, c: IVec2) -> u32 {
    let k = 0.93 + (hash(c, 3) % 8) as f32 * 0.01;
    let warm = drift(c.as_vec2(), 7.5, 24);
    match kind {
        Kind::Grass => {
            let part = |a: f32, b: f32| ((a + (b - a) * warm) * k * 255.).min(255.) as u32;
            part(0.8, 1.) << 16 | part(0.96, 0.97) << 8 | part(0.92, 0.7)
        }
        _ => toned(0xffffff, k),
    }
}

pub fn ground(p: &mut Painter, root: At, land: &Land, old_sun: bool) {
    let steps = [IVec2::NEG_Y, IVec2::X, IVec2::Y, IVec2::NEG_X];
    for (c, cell) in land.cells() {
        let (x, z) = (c.x as f32, c.y as f32);
        let near = |d: IVec2| land.get(c + d);
        let shore = !cell.wild
            && cell.top <= 0.
            && (-1..=1).any(|i| {
                (-1..=1).any(|j| near(IVec2::new(i, j)).is_some_and(|n| n.kind == Kind::Bed))
            });
        let (layer, turn) = lid(cell.kind, c, shore);
        let tint = shade_of(cell.kind, c);
        // Vizinho mais alto faz sombra no canto: só aí a face se divide.
        let nook = (-1..=1).any(|i| {
            (-1..=1).any(|j| near(IVec2::new(i, j)).is_some_and(|n| n.top > cell.top + 0.1))
        });
        p.pane(
            root,
            block(layer, tint),
            &Pane {
                corner: v(x, cell.top, z + 1.),
                right: Vec3::X,
                up: Vec3::NEG_Z,
                normal: Vec3::Y,
                uv: [Vec2::ZERO, Vec2::ONE],
                turn,
                cuts: if nook { 2 } else { 1 },
            },
        );
        for (d, step) in steps.into_iter().enumerate() {
            // A câmera nunca vê o norte, e o sol novo também não o alcança.
            if d == 0 && !old_sun {
                continue;
            }
            let under = near(step).map_or(VALLEY - 1., |n| n.top);
            let drop = cell.top - under;
            let (normal, right, corner) = match d {
                0 => (Vec3::NEG_Z, Vec3::NEG_X, v(x + 1., 0., z)),
                1 => (Vec3::X, Vec3::NEG_Z, v(x + 1., 0., z + 1.)),
                2 => (Vec3::Z, Vec3::X, v(x, 0., z + 1.)),
                _ => (Vec3::NEG_X, Vec3::Z, v(x, 0., z)),
            };
            let mut done = 0.;
            let mut deep = 0;
            while done < drop - 0.01 {
                let tall = (drop - done).min(1.);
                p.pane(
                    root,
                    block(
                        side(
                            cell.kind,
                            c,
                            deep,
                            d as i32,
                            layer == SAND || layer == GRAVEL,
                        ),
                        tint,
                    ),
                    &Pane {
                        corner: corner + Vec3::Y * (cell.top - done - tall),
                        right,
                        up: Vec3::Y * tall,
                        normal,
                        uv: [Vec2::ZERO, Vec2::new(1., tall)],
                        turn: 0,
                        cuts: 1,
                    },
                );
                done += 1.;
                deep += 1;
            }
        }
    }
}

/// Dois quadros cruzados, como planta de Minecraft. Recebe a luz do chão.
fn cross(p: &mut Painter, root: At, at: Vec3, tile: Tile, size: Vec2, a: f32, sway: f32) {
    if sway > 0. {
        p.sway(root, at, at + Vec3::Y * size.y, sway);
    }
    for k in 0..2 {
        let dir = yaw(a + k as f32 * FRAC_PI_2) * Vec3::X * size.x;
        p.pane(
            root,
            tile,
            &Pane {
                corner: at - dir * 0.5,
                right: dir,
                up: Vec3::Y * size.y,
                normal: Vec3::Y,
                uv: [Vec2::ZERO, Vec2::ONE],
                turn: 0,
                cuts: 1,
            },
        );
    }
    p.still();
}

/// Caixa com uma textura inteira por face: lados e topo.
fn boxed(p: &mut Painter, root: At, at: Vec3, size: Vec3, sides: Tile, top: Tile) {
    let h = size * 0.5;
    let tall = size.y.min(1.);
    for (normal, right, w, depth) in [
        (Vec3::X, Vec3::NEG_Z, size.z, h.x),
        (Vec3::Z, Vec3::X, size.x, h.z),
        (Vec3::NEG_X, Vec3::Z, size.z, h.x),
        (Vec3::NEG_Z, Vec3::NEG_X, size.x, h.z),
    ] {
        let mut y = 0.;
        while y < size.y - 0.01 {
            let step = (size.y - y).min(tall.max(1.));
            p.pane(
                root,
                sides,
                &Pane {
                    corner: at + normal * depth - right * (w * 0.5) + Vec3::Y * y,
                    right: right * w,
                    up: Vec3::Y * step,
                    normal,
                    uv: [
                        Vec2::ZERO,
                        Vec2::new(1., if size.y < 1. { 1. } else { step }),
                    ],
                    turn: 0,
                    cuts: 1,
                },
            );
            y += step;
        }
    }
    p.pane(
        root,
        top,
        &Pane {
            corner: at + v(-h.x, size.y, h.z),
            right: Vec3::X * size.x,
            up: Vec3::NEG_Z * size.z,
            normal: Vec3::Y,
            uv: [Vec2::ZERO, Vec2::ONE],
            turn: 0,
            cuts: 1,
        },
    );
}

/// Barris, caixas de ofício e fardos no lugar dos caixotes.
pub fn supplies(p: &mut Painter, root: At, at: Vec3, n: u32) {
    let plain = 0xffffff;
    for i in 0..n {
        let spot = at
            + match i {
                0 => Vec3::ZERO,
                1 => v(-1.02, 0., 0.2),
                _ => v(-0.46, 0.92, 0.1),
            };
        let g = p.group(root, spot, yaw(0.14 * i as f32 - 0.08));
        let kind = noise(at.x as i32 + i as i32, at.z as i32) % 5;
        let (sides, top) = match kind {
            0 => (CRAFTING_TABLE_FRONT, CRAFTING_TABLE_TOP),
            1 => (HAY_BLOCK_SIDE, HAY_BLOCK_TOP),
            _ => (BARREL_SIDE, BARREL_TOP),
        };
        let size = Vec3::splat(0.92);
        boxed(
            p,
            g,
            Vec3::ZERO,
            size,
            block(sides, plain),
            block(top, plain),
        );
    }
}

pub fn growth(p: &mut Painter, root: At, land: &Land, flat: bool) {
    // Clareiras de luta e o começo ficam sem planta alta.
    let open = [Vec2::new(24.5, 38.), Vec2::new(25., 17.)];
    for (c, cell) in land.cells() {
        let at = c.as_vec2() + 0.5;
        let top = v(at.x, cell.top, at.y);
        let n = hash(c, 31);
        let lush = drift(at, 6., 12);
        let turn = FRAC_PI_4 + (n % 5) as f32 * 0.12;
        let shift = v(
            (n % 7) as f32 * 0.05 - 0.15,
            0.,
            (n / 7 % 7) as f32 * 0.05 - 0.15,
        );
        let near_water = (-1..=1).any(|i| {
            (-1..=1).any(|j| {
                land.get(c + IVec2::new(i, j))
                    .is_some_and(|k| k.kind == Kind::Bed)
            })
        });
        if cell.kind == Kind::Bed && !flat && (13..39).contains(&c.x) && !cell.wild {
            let edge = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y]
                .into_iter()
                .any(|d| land.get(c + d).is_some_and(|k| k.kind == Kind::Grass));
            let pool = v(at.x, POOL, at.y);
            if edge && n.is_multiple_of(3) {
                let cane = cut(CUT_SUGAR_CANE, 0xffffff);
                cross(
                    p,
                    root,
                    pool - Vec3::Y * 0.1,
                    cane,
                    Vec2::splat(1.),
                    turn,
                    0.25,
                );
            } else if n.is_multiple_of(6) {
                lily(p, root, pool + Vec3::Y * 0.13 + shift, turn, n);
            }
            continue;
        }
        if cell.kind != Kind::Grass || flat && cell.top > 0.5 && !cell.wild {
            continue;
        }
        let bare = !cell.wild && near_water && drift(c.as_vec2(), 3.1, 21) > 0.45;
        let podzol = drift(c.as_vec2(), 3.7, 22) > 0.86;
        let calm = open.iter().any(|t| t.distance(at) < 3.4);
        let tint = toned(BLADE, 0.86 + (n % 9) as f32 * 0.017);
        let spot = top + shift;
        if bare {
            continue;
        }
        let far = cell.top < -5.;
        // O vale vê a planta de longe: metade basta.
        if far && n.is_multiple_of(2) {
            continue;
        }
        let one = Vec2::splat(1.);
        match n % 40 {
            0..=9 => cross(p, root, spot, cut(CUT_GRASS, tint), one, turn, 0.45),
            10..=12 if lush > 0.45 => {
                cross(p, root, spot, cut(CUT_FERN, tint), one, turn, 0.4);
            }
            13 | 14 if lush > 0.5 && !calm && !far => {
                // Capim alto e samambaia grande são dois andares da mesma planta.
                let (low, high) = if n.is_multiple_of(2) {
                    (CUT_TALL_GRASS_BOTTOM, CUT_TALL_GRASS_TOP)
                } else {
                    (CUT_LARGE_FERN_BOTTOM, CUT_LARGE_FERN_TOP)
                };
                cross(p, root, spot, cut(low, tint), one, turn, 0.2);
                let above = spot + Vec3::Y;
                p.sway(root, spot, spot + Vec3::Y * 2., 0.45);
                for k in 0..2 {
                    let dir = yaw(turn + k as f32 * FRAC_PI_2) * Vec3::X;
                    p.pane(
                        root,
                        cut(high, tint),
                        &Pane {
                            corner: above - dir * 0.5,
                            right: dir,
                            up: Vec3::Y,
                            normal: Vec3::Y,
                            uv: [Vec2::ZERO, Vec2::ONE],
                            turn: 0,
                            cuts: 1,
                        },
                    );
                }
                p.still();
            }
            15..=17 if drift(at, 4.4, 33) > 0.52 && !far => {
                // Cada canteiro tem a sua flor, em vez de tudo misturado.
                let bed = (drift(at, 9., 34) * 7.9) as u32;
                let flower = [
                    CUT_POPPY,
                    CUT_DANDELION,
                    CUT_OXEYE_DAISY,
                    CUT_CORNFLOWER,
                    CUT_AZURE_BLUET,
                    CUT_ALLIUM,
                    CUT_BLUE_ORCHID,
                ];
                let layer = pick(&flower, bed + u32::from(n.is_multiple_of(5)));
                cross(p, root, spot, cut(layer, 0xffffff), one * 0.9, turn, 0.35);
            }
            18 if !calm && !far => bush(p, root, top, n),
            19 if podzol || lush > 0.66 => {
                let layer = pick(&[CUT_RED_MUSHROOM, CUT_BROWN_MUSHROOM], n / 40);
                cross(p, root, spot, cut(layer, 0xffffff), one * 0.8, turn, 0.);
            }
            _ => {}
        }
        if !cell.wild {
            continue;
        }
        // Árvore só onde a copa não tapa a área de jogo.
        let deep = cell.top < -7.5;
        let back = at.x < 7. || at.y < -1.;
        if (deep || back) && lush > 0.38 && c.x.rem_euclid(4) == 1 && c.y.rem_euclid(4) == 2 {
            let nudge = IVec2::new((n % 3) as i32 - 1, (n / 3 % 3) as i32 - 1);
            let foot = land.get(c + nudge).map_or(cell.top, |k| k.top);
            if (foot - cell.top).abs() < 1.6 {
                let at = at + nudge.as_vec2();
                tree(p, root, v(at.x, foot, at.y), n, !deep);
            }
        }
    }
    vines(p, root, land);
}

fn lily(p: &mut Painter, root: At, at: Vec3, a: f32, n: u32) {
    let dir = yaw(a + n as f32) * Vec3::X * 0.95;
    let deep = yaw(a + n as f32) * Vec3::NEG_Z * 0.95;
    p.pane(
        root,
        cut(CUT_LILY_PAD, 0x86c254),
        &Pane {
            corner: at - (dir + deep) * 0.5,
            right: dir,
            up: deep,
            normal: Vec3::Y,
            uv: [Vec2::ZERO, Vec2::ONE],
            turn: 0,
            cuts: 1,
        },
    );
}

/// Arbusto: um bloco de folhas baixo, com folhas soltas em volta.
fn bush(p: &mut Painter, root: At, at: Vec3, n: u32) {
    let tint = toned(pick(&FOLIAGE, n / 7), 0.92);
    if n.is_multiple_of(4) {
        let berry = cut(CUT_SWEET_BERRY_BUSH_STAGE3, 0xffffff);
        cross(p, root, at, berry, Vec2::splat(1.15), FRAC_PI_4, 0.2);
        return;
    }
    let leaves = block(LEAVES, tint);
    boxed(p, root, at, v(0.8, 0.62, 0.8), leaves, leaves);
    cross(
        p,
        root,
        at,
        cut(CUT_OAK_LEAVES, tint),
        v(1.35, 0.95, 0.).xy(),
        0.6,
        0.15,
    );
}

/// Copa de cubos de folha. As faces de dentro não existem, e as de fora ganham
/// uma segunda pele furada, que quebra o contorno reto.
fn tree(p: &mut Painter, root: At, at: Vec3, n: u32, fluffy: bool) {
    let trunk = 3 + (n / 11 % 3) as i32;
    let hue = pick(&FOLIAGE, n / 5);
    let bark = block(OAK_LOG, 0xffffff);
    boxed(
        p,
        root,
        at,
        v(1., trunk as f32, 1.),
        bark,
        block(OAK_LOG_TOP, 0xffffff),
    );
    let crown = IVec3::new(0, trunk, 0);
    let wide = 2.2 + (n / 17 % 3) as f32 * 0.28;
    let full = |q: IVec3| {
        let d = q - crown;
        let r = wide - (d.y - 1).max(0) as f32 * 0.62 - f32::from(d.y < 0) * 0.5;
        let bite = noise(d.x * 5 + n as i32 % 97, d.z * 9 + d.y * 23).is_multiple_of(5);
        let edge = Vec2::new(d.x as f32, d.z as f32).length();
        (-1..=3).contains(&d.y) && r > 0. && edge < r + 0.2 && !(bite && edge > r - 0.6)
    };
    let faces = [
        (IVec3::Y, Vec3::X, Vec3::NEG_Z),
        (IVec3::X, Vec3::NEG_Z, Vec3::Y),
        (IVec3::Z, Vec3::X, Vec3::Y),
        (IVec3::NEG_X, Vec3::Z, Vec3::Y),
    ];
    p.sway(root, at + Vec3::Y, at + Vec3::Y * (trunk as f32 + 5.), 0.55);
    for y in trunk - 1..=trunk + 3 {
        for x in -3..=3 {
            for z in -3..=3 {
                let q = IVec3::new(x, y, z);
                if !full(q) {
                    continue;
                }
                let k = noise(x * 3 + n as i32 % 53, z * 7 + y * 11);
                // De baixo para cima a copa clareia.
                let light = 0.74 + (y - trunk + 1) as f32 * 0.075 + (k % 6) as f32 * 0.012;
                let tint = toned(hue, light.min(1.1));
                let middle = at + q.as_vec3() + Vec3::Y * 0.5;
                for (normal, right, up) in faces {
                    if full(q + normal) {
                        continue;
                    }
                    let normal = normal.as_vec3();
                    let mut skin = |tile: Tile, grow: f32, out: f32, turn: u32| {
                        p.pane(
                            root,
                            tile,
                            &Pane {
                                corner: middle + normal * (0.5 + out) - (right + up) * 0.5 * grow,
                                right: right * grow,
                                up: up * grow,
                                normal,
                                uv: [Vec2::ZERO, Vec2::ONE],
                                turn,
                                cuts: 1,
                            },
                        );
                    };
                    skin(block(LEAVES, tint), 1., 0., k % 4);
                    if fluffy && normal.x >= 0. {
                        skin(cut(CUT_OAK_LEAVES, toned(tint, 1.08)), 1.3, 0.14, k / 4 % 4);
                    }
                }
            }
        }
    }
    p.still();
}

/// Trepadeiras nas faces altas que a câmera vê.
fn vines(p: &mut Painter, root: At, land: &Land) {
    for (c, cell) in land.cells() {
        if matches!(
            cell.kind,
            Kind::Bed | Kind::Ice | Kind::HardIce | Kind::Dirt
        ) {
            continue;
        }
        let (x, z) = (c.x as f32, c.y as f32);
        for (step, normal, right, corner) in [
            (IVec2::X, Vec3::X, Vec3::NEG_Z, v(x + 1., 0., z + 1.)),
            (IVec2::Y, Vec3::Z, Vec3::X, v(x, 0., z + 1.)),
        ] {
            let under = land.get(c + step).map_or(VALLEY, |n| n.top);
            let drop = cell.top - under;
            let n = hash(c, 41 + step.x);
            if drop < 1.9 || drift(c.as_vec2(), 3.3, 42) < 0.56 || n.is_multiple_of(3) {
                continue;
            }
            let long = (1. + (n % 4) as f32).min(drop - 0.4);
            let top = corner + Vec3::Y * cell.top + normal * 0.05;
            p.sway(root, top, top - Vec3::Y * long.max(2.), 0.16);
            let mut done = 0.;
            while done < long {
                let tall = (long - done).min(1.);
                p.pane(
                    root,
                    cut(CUT_VINE, toned(0x86bc4c, 0.95 - done * 0.05)),
                    &Pane {
                        corner: top - Vec3::Y * (done + tall),
                        right,
                        up: Vec3::Y * tall,
                        normal,
                        uv: [Vec2::ZERO, Vec2::new(1., tall)],
                        turn: 0,
                        cuts: 1,
                    },
                );
                done += 1.;
            }
            p.still();
        }
    }
}

/// O que não é bloco: pedras roladas, acampamento, trilho, escada e bichos.
pub fn life(p: &mut Painter, root: At, land: &Land, flat: bool) {
    let y = |x: f32, z: f32| land.top(Vec2::new(x, z));
    for (x, z, d) in [
        (28.6, 36.2, 1.5),
        (29.6, 36.9, 0.8),
        (15.4, 35.6, 1.1),
        (36.4, 36.7, 1.3),
        (18.7, 29.3, 0.9),
        (31.3, 26.6, 1.4),
        (30.2, 27.3, 0.7),
        (12.4, 43.6, 1.2),
    ] {
        boulder(p, root, v(x, y(x, z), z), d);
    }
    if flat {
        return;
    }
    camp(p, root, v(32.4, y(32.4, 40.4), 40.4));
    // Trilho da mina, da porta de bobina até a ponte.
    for x in 9..12 {
        rail(p, root, v(x as f32 + 0.5, 5.02, 16.5), CUT_RAIL, 1);
    }
    rail(p, root, v(12.5, 5.02, 16.5), CUT_RAIL_CORNER, 3);
    for z in 17..24 {
        rail(p, root, v(12.5, 5.02, z as f32 + 0.5), CUT_RAIL, 0);
    }
    // Escada na face da torre dos lançadores e correntes na muralha.
    for (layer, x, z, from, to, east) in [
        (CUT_LADDER, 34., 15., y(34.5, 15.5), 6., false),
        (CUT_CHAIN, 23.6, 3., 7.6, 10.8, false),
        (CUT_CHAIN, 30.4, 3., 8.2, 10.8, false),
        (CUT_IRON_BARS, 19.4, 3., 5.6, 7.6, false),
        (CUT_IRON_BARS, 33.2, 3., 5.6, 7.6, false),
    ] {
        let (right, normal) = if east {
            (Vec3::NEG_Z, Vec3::X)
        } else {
            (Vec3::X, Vec3::Z)
        };
        p.pane(
            root,
            cut(layer, 0xffffff),
            &Pane {
                corner: v(x, from, z) + normal * 0.06,
                right,
                up: Vec3::Y * (to - from),
                normal,
                uv: [Vec2::ZERO, Vec2::new(1., to - from)],
                turn: 0,
                cuts: 1,
            },
        );
    }
    let count = 90 * p.settings.particles / 100;
    for i in 0..count as i32 {
        let n = noise(i * 7, 77);
        let ember = i % 3 == 0;
        let at = if ember {
            v(
                20. + (n % 130) as f32 * 0.1,
                3.5,
                3. + (n / 130 % 180) as f32 * 0.1,
            )
        } else {
            v(
                8. + (n % 300) as f32 * 0.1,
                0.4,
                12. + (n / 300 % 340) as f32 * 0.1,
            )
        };
        let ink = if ember { 0xff9a3c } else { 0xf4ffb0 };
        let mote = p.solo(
            root,
            Orb,
            GLOW | ink,
            at,
            Vec3::splat(0.05 + (n % 4) as f32 * 0.012),
            Quat::IDENTITY,
        );
        p.commands.entity(mote).insert(Mote(at, n as f32 * 0.013));
    }
    for (i, (x, z)) in [
        (20.5, 37.),
        (31.5, 38.5),
        (29.5, 28.),
        (17.5, 27.5),
        (34.5, 19.),
    ]
    .into_iter()
    .enumerate()
    {
        let at = v(x, y(x, z) + 1.1, z);
        let body = p.node(root, at, Quat::IDENTITY);
        p.commands
            .entity(body.entity)
            .insert(Butterfly(at, i as f32 * 1.9));
        let ink = [0xffb03a, 0x7fc8ff, 0xfff2b0, 0xff8fb8, 0xb58cff][i];
        p.piece(body, Box, DARK, Vec3::ZERO, v(0.035, 0.035, 0.2));
        for side in [-1., 1.] {
            let wing = p.node(body, Vec3::ZERO, Quat::IDENTITY);
            p.commands.entity(wing.entity).insert(Flap(side));
            p.piece(
                wing,
                Box,
                ink,
                v(side * 0.16, 0., -0.04),
                v(0.28, 0.02, 0.2),
            );
            p.piece(
                wing,
                Box,
                toned(ink, 0.8),
                v(side * 0.12, 0., 0.11),
                v(0.2, 0.02, 0.13),
            );
        }
    }
}

/// Pedra rolada: três esferas facetadas meio enterradas, com musgo em cima.
fn boulder(p: &mut Painter, root: At, at: Vec3, d: f32) {
    let g = p.group(root, at, yaw(at.x * 2.3));
    let stone = 0xc9c2b6 | ROCK;
    p.piece(g, Orb, stone, v(0., d * 0.24, 0.), v(d * 1.15, d * 0.86, d));
    p.piece(
        g,
        Orb,
        toned(stone, 0.9),
        v(d * 0.5, d * 0.12, d * 0.16),
        Vec3::splat(d * 0.56),
    );
    p.piece(
        g,
        Orb,
        0x8fbf55 | GRASS,
        v(-d * 0.05, d * 0.42, -d * 0.05),
        v(d * 0.9, d * 0.52, d * 0.78),
    );
}

/// Fogueira com dois troncos deitados e um fardo de feno.
fn camp(p: &mut Painter, root: At, at: Vec3) {
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let spot = at + v(a.cos() * 0.62, 0.08, a.sin() * 0.62);
        p.piece(root, Orb, 0xa9a49c | ROCK, spot, v(0.32, 0.28, 0.32));
    }
    for i in 0..3 {
        let turn = yaw(i as f32 * TAU / 6.);
        p.part(
            root,
            Box,
            0x8a5f48 | PLANK,
            at + Vec3::Y * 0.14,
            v(0.95, 0.17, 0.17),
            turn,
        );
    }
    for (c, d, h) in [(0xff6a24, 0.5, 0.9), (0xffc83e, 0.3, 0.6)] {
        p.piece(
            root,
            Point,
            GLOW | c,
            at + Vec3::Y * (0.2 + h * 0.5),
            v(d, h, d),
        );
    }
    p.halo(root, 0xff9238, at + Vec3::Y * 0.6, 3.2);
    p.lamp(root, at + Vec3::Y * 1.1, 0xff9440, 320000., 1.);
    let bark = block(OAK_LOG, 0xffffff);
    for (dx, dz, turn) in [(-0.2, -1.5, 0.1), (1.5, 0.3, 1.45)] {
        let log = p.group(root, at + v(dx, 0.3, dz), yaw(turn) * roll(FRAC_PI_2));
        let log = p.group(log, Vec3::NEG_Y * 0.8, Quat::IDENTITY);
        boxed(
            p,
            log,
            Vec3::ZERO,
            v(0.6, 1.6, 0.6),
            bark,
            block(OAK_LOG_TOP, 0xffffff),
        );
    }
    let (hay, top) = (
        block(HAY_BLOCK_SIDE, 0xffffff),
        block(HAY_BLOCK_TOP, 0xffffff),
    );
    let seat = p.group(root, at + v(-1.7, 0., 0.5), yaw(0.3));
    boxed(p, seat, Vec3::ZERO, v(0.96, 0.96, 0.96), hay, top);
}

fn rail(p: &mut Painter, root: At, at: Vec3, layer: u32, turn: u32) {
    p.pane(
        root,
        cut(layer, 0xffffff),
        &Pane {
            corner: at + v(-0.5, 0., 0.5),
            right: Vec3::X,
            up: Vec3::NEG_Z,
            normal: Vec3::Y,
            uv: [Vec2::ZERO, Vec2::ONE],
            turn,
            cuts: 1,
        },
    );
}

type Fliers<'w, 's> =
    Query<'w, 's, (&'static mut Transform, &'static Butterfly), (Without<Mote>, Without<Flap>)>;

pub fn drift_by(
    time: Res<Time>,
    mut motes: Query<(&mut Transform, &Mote)>,
    mut fliers: Fliers,
    mut wings: Query<(&mut Transform, &Flap), Without<Mote>>,
) {
    let t = time.elapsed_secs();
    for (mut tr, Mote(home, phase)) in &mut motes {
        let rise = (t * 0.35 + phase).rem_euclid(5.);
        // Sobe devagar e some no alto, encolhendo.
        let k = (rise / 5. * std::f32::consts::PI).sin();
        tr.translation = *home
            + v(
                (t * 0.5 + phase).sin() * 0.7,
                rise,
                (t * 0.37 + phase * 2.).cos() * 0.6,
            );
        tr.scale = Vec3::splat((0.07 * k).max(0.001));
    }
    for (mut tr, Butterfly(home, phase)) in &mut fliers {
        let a = t * 0.55 + phase;
        let path = |a: f32| {
            v(
                a.sin() * 1.7 + (a * 2.3).sin() * 0.5,
                (a * 3.1).sin() * 0.3,
                (a * 1.3).cos() * 1.3,
            )
        };
        let ahead = path(a + 0.05) - path(a);
        tr.translation = *home + path(a);
        tr.rotation = yaw(ahead.x.atan2(ahead.z));
    }
    for (mut tr, Flap(side)) in &mut wings {
        tr.rotation = roll(side * (0.35 + 0.75 * (t * 15.).sin()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lista de camadas e a imagem saem do mesmo script e andam juntas.
    #[test]
    fn every_tile_has_its_layer_in_the_strip() {
        let png = include_bytes!("../../../../assets/textures/blocos.png");
        let side = |at: usize| u32::from_be_bytes(png[at..at + 4].try_into().unwrap());
        assert_eq!((side(16), side(20)), (16, COUNT * 16));
    }
}
