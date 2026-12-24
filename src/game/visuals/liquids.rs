//! Peças soltas que dão vida aos líquidos: bolhas de magma, respingos de queda,
//! jatos da fonte e o canal que seca. São só enfeite e nada aqui toca na
//! simulação.
use super::{
    art::{Shape::*, *},
    surfaces::{WATER, noise},
};
use crate::game::{camera, ground, heroes::Hero, maps::Terrain, tutorial::Run};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

const PULL: f32 = 4.3;

#[derive(Component)]
pub(super) struct Drip {
    at: Vec3,
    life: f32,
    phase: f32,
    size: f32,
    act: Act,
}

enum Act {
    /// Gota que sai de `at` com esta velocidade e cai.
    Drop(Vec3),
    /// Anel que se abre na superfície.
    Ring,
    /// Bolha que incha até estourar, perto do fim do ciclo.
    Dome,
    /// Clarão macio sob a bolha. Sem contorno, para não lembrar o aviso dos
    /// gêiseres.
    Glow,
    /// Gota do estouro. Fica escondida até lá.
    Burst(Vec3),
}

/// Fração do ciclo em que a bolha aparece e em que ela estoura.
const SWELL: f32 = 0.32;
const POP: f32 = 0.8;

fn drip(p: &mut Painter, root: At, shape: Shape, c: u32, d: Drip) {
    let turn = match d.act {
        Act::Ring | Act::Glow => Quat::from_rotation_x(-FRAC_PI_2),
        _ => Quat::IDENTITY,
    };
    let e = p.solo(root.entity, shape, c | GLOW, d.at, Vec3::splat(0.001), turn);
    p.commands.entity(e).insert(d);
}

/// Se a câmera, sempre no mesmo ângulo, enxerga um ponto do leito. O que fica
/// atrás de plataformas e muralhas não vale uma peça animada.
fn seen(terrain: &Terrain, at: Vec2, level: f32) -> bool {
    let toward = camera::relative(Vec2::NEG_Y);
    let edge = terrain.half() + 2.;
    (1..14).all(|i| {
        let far = i as f32 * 0.5;
        let q = at + toward * far;
        let ray = level + far * camera::TILT.tan();
        let out = q.abs() - edge;
        let top = if out.max_element() > 2. {
            level
        } else if out.max_element() > 0. {
            1.5
        } else {
            match terrain.tile_at(q) {
                b'.' => level,
                tile => super::dungeon::height(tile, 0),
            }
        };
        ray >= top
    })
}

/// Bolhas espalhadas pelo magma que aparece na tela, dentro e fora do mapa.
pub(super) fn boil(p: &mut Painter, root: At, terrain: &Terrain, level: f32) {
    let half = terrain.half();
    let reach = (half / 2.).ceil().as_ivec2() + 3;
    let open: Vec<Vec2> = (-reach.x..=reach.x)
        .flat_map(|x| (-reach.y..=reach.y).map(move |z| IVec2::new(x, z).as_vec2() * 2.))
        .filter(|q| {
            let out = (q.abs() - half).max_element();
            // A faixa entre 2 e 4 unidades é a silhueta da margem distante.
            let free = if out > 0. {
                !(1.5..4.5).contains(&out)
            } else {
                terrain.tile_at(*q) == b'.'
            };
            free && seen(terrain, *q, level)
        })
        .collect();
    if open.is_empty() {
        return;
    }
    let count = (open.len() / 2).min(44) * p.settings.particles as usize / 100;
    for i in 0..count {
        let seed = noise(i as i32, 71);
        let life = 2.5 + (seed % 17) as f32 * 0.11;
        let make = |act, size| Drip {
            at: ground(open[(seed as usize / 17) % open.len()], level),
            life,
            phase: (seed % 101) as f32 / 101.,
            size,
            act,
        };
        let size = 0.8 + (seed % 7) as f32 * 0.08;
        drip(p, root, Ball, 0xf06a08, make(Act::Dome, size));
        drip(p, root, Halo, 0xff5410 | GLASS, make(Act::Glow, size * 3.4));
        for k in 0..2 {
            let a = (seed % 63) as f32 * 0.1 + k as f32 * PI;
            let throw = v(a.sin() * 0.9, 2.3 + k as f32 * 0.35, a.cos() * 0.9);
            drip(p, root, Orb, 0xffa030, make(Act::Burst(throw), 0.15));
        }
    }
}

/// Gotas e anéis no pé de uma queda-d'água.
pub(super) fn splash(p: &mut Painter, root: At, terrain: &Terrain, at: Vec3, width: f32) {
    if seen(terrain, at.xz(), at.y) {
        spray(p, root, at, width);
    }
}

pub(super) fn spray(p: &mut Painter, root: At, at: Vec3, width: f32) {
    let drops = 9 * p.settings.particles / 100;
    for i in 0..drops {
        let k = i as f32 / drops as f32;
        let side = (k * 7.7).sin();
        drip(
            p,
            root,
            Orb,
            0xd8f6ff,
            Drip {
                at: at + Vec3::X * side * width * 0.45,
                life: 0.62 + 0.16 * (k * 5.).fract(),
                phase: (k * 3.7).fract(),
                size: 0.11,
                act: Act::Drop(v(side * 0.8, 1.5 + (k * 9.).fract(), 0.5 + k)),
            },
        );
    }
    for i in 0..3 {
        drip(
            p,
            root,
            Hoop,
            0xbfeaff | GLASS,
            Drip {
                at: at + v(0., 0.04, 0.2),
                life: 1.5,
                phase: i as f32 / 3.,
                size: width * 1.45,
                act: Act::Ring,
            },
        );
    }
}

/// Jato em arco: filete translúcido parado, gotas compridas correndo por ele e
/// anéis onde ele cai. `fall` é a altura entre a saída e a superfície.
pub(super) fn jet(p: &mut Painter, root: At, from: Vec3, speed: Vec3, fall: f32) {
    let life = (speed.y + (speed.y * speed.y + 2. * PULL * fall).sqrt()) / PULL;
    let along = |t: f32| from + speed * t - Vec3::Y * (0.5 * PULL * t * t);
    const STEPS: u32 = 7;
    for i in 0..STEPS {
        let (a, b) = (
            along(life * i as f32 / STEPS as f32),
            along(life * (i + 1) as f32 / STEPS as f32),
        );
        let d = b - a;
        p.part(
            root,
            Box,
            0xa6e4ff | GLOW | GLASS,
            (a + b) * 0.5,
            v(0.11, 0.11, d.length()),
            Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z)),
        );
    }
    for i in 0..8 {
        // Espaço e tamanho desiguais, para ler como água e não como contas.
        let k = noise(i, 5) % 10;
        drip(
            p,
            root,
            Orb,
            if i % 2 == 0 { 0xe4faff } else { 0xa9e2fb },
            Drip {
                at: from,
                life,
                phase: (i as f32 + k as f32 * 0.07) / 8.,
                size: 0.075 + k as f32 * 0.005,
                act: Act::Drop(speed),
            },
        );
    }
    for i in 0..2 {
        drip(
            p,
            root,
            Hoop,
            0xdff8ff | GLASS,
            Drip {
                at: along(life) + Vec3::Y * 0.03,
                life: 1.1,
                phase: i as f32 / 2.,
                size: 0.72,
                act: Act::Ring,
            },
        );
    }
}

/// Canal que seca quando a comporta abre: a água baixa e o piso sobe em faixas.
#[derive(Component)]
pub(super) struct Sluice {
    /// Posição da faixa de piso. Sem ela, é a lâmina de água.
    row: Option<f32>,
    clock: f32,
    delay: f32,
}

/// Tempo que a água leva para baixar, e cada faixa para subir.
const EBB: f32 = 1.8;
const RISE: f32 = 0.65;

pub(super) fn canals(p: &mut Painter, root: At, terrain: &Terrain, floor: u32) {
    let cells: Vec<Vec2> = terrain
        .cells()
        .filter(|(_, t)| matches!(t, b'~' | b'i'))
        .map(|c| c.0)
        .collect();
    if cells.is_empty() {
        return;
    }
    let mut rows: Vec<f32> = cells.iter().map(|c| c.y).collect();
    rows.sort_by(f32::total_cmp);
    rows.dedup();
    for row in std::iter::once(None).chain(rows.into_iter().map(Some)) {
        let node = p.node(root, Vec3::ZERO, Quat::IDENTITY);
        for pos in cells.iter().filter(|c| row.is_none_or(|z| c.y == z)) {
            let at = ground(*pos, 0.);
            if row.is_none() {
                p.piece(
                    node,
                    Box,
                    0x3f9fd4 | WATER | GLOW,
                    at - Vec3::Y * 0.42,
                    v(2., 0.1, 2.),
                );
            } else {
                p.piece(node, Box, floor, at - Vec3::Y * 0.2, v(2., 0.4, 2.));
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
            Sluice {
                row,
                clock: 0.,
                delay: 0.,
            },
            if row.is_none() {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            },
        ));
    }
}

/// A simulação libera o piso na hora. Por isso as faixas perto da dupla sobem
/// primeiro.
pub(super) fn ebb(
    time: Res<Time>,
    run: Res<Run>,
    heroes: Query<&Transform, (With<Hero>, Without<Sluice>)>,
    mut parts: Query<(&mut Sluice, &mut Transform, &mut Visibility)>,
) {
    if !run.drained {
        return;
    }
    for (mut part, mut tr, mut vis) in &mut parts {
        if part.clock > part.delay + EBB + RISE {
            continue;
        }
        if part.clock == 0.
            && let Some(row) = part.row
        {
            let near = heroes
                .iter()
                .map(|t| (t.translation.z - row).abs())
                .fold(20., f32::min);
            part.delay = 0.55 + near * 0.07;
        }
        part.clock += time.delta_secs();
        let on = if part.row.is_some() {
            let k = ((part.clock - part.delay) / RISE).clamp(0., 1.);
            tr.translation.y = -1.7 * (1. - k).powi(3);
            k > 0.
        } else {
            let k = (part.clock / EBB).clamp(0., 1.);
            tr.translation.y = -1.6 * k * k * (3. - 2. * k);
            k < 1.
        };
        vis.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

pub(super) fn animate(time: Res<Time>, mut drips: Query<(&Drip, &mut Transform)>) {
    let now = time.elapsed_secs();
    for (d, mut tr) in &mut drips {
        let turn = now / d.life + d.phase;
        let k = turn.fract();
        // A cada ciclo a bolha nasce em outro ponto da mesma célula.
        let wander = || {
            let n = noise(turn as i32, (d.phase * 1000.) as i32);
            v(
                (n % 13) as f32 / 10. - 0.6,
                0.,
                (n / 13 % 13) as f32 / 10. - 0.6,
            )
        };
        let arc = |speed: Vec3, t: f32| speed * t - Vec3::Y * (0.5 * PULL * t * t);
        let (at, scale) = match d.act {
            Act::Drop(speed) => {
                let t = k * d.life;
                let going = speed - Vec3::Y * (PULL * t);
                tr.rotation = Quat::from_rotation_arc(Vec3::Z, going.normalize_or(Vec3::Z));
                let slim = d.size * (1. - 0.45 * k);
                (d.at + arc(speed, t), v(slim, slim, slim * 2.4))
            }
            Act::Ring => (d.at, Vec3::splat(d.size * k.sqrt())),
            Act::Dome => {
                let grow = ((k - SWELL) / (POP - SWELL)).clamp(0., 1.);
                let grow = if k > POP { 0. } else { grow.sqrt() };
                let wobble = 1. + 0.08 * (now * 11. + d.phase * 9.).sin();
                (d.at + wander(), v(grow, grow * 0.9 * wobble, grow) * d.size)
            }
            Act::Glow => {
                let rise = ((k - SWELL) / (POP - SWELL)).clamp(0., 1.);
                let fade = ((1. - k) / (1. - POP)).clamp(0., 1.);
                (
                    d.at + wander() + Vec3::Y * 0.1,
                    Vec3::splat(d.size * rise * fade),
                )
            }
            Act::Burst(speed) => {
                let after = ((k - POP) / (1. - POP)).clamp(0., 1.);
                let live = if k > POP { 1. - 0.6 * after } else { 0. };
                (
                    d.at + wander() + arc(speed, (k - POP).max(0.) * d.life * 1.7),
                    Vec3::splat(d.size * live),
                )
            }
        };
        tr.translation = at;
        // Escala zero quebraria a matriz de normais.
        tr.scale = scale.max(Vec3::splat(0.0005));
    }
}
