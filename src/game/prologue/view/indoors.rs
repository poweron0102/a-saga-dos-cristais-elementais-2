//! O que há dentro das casas da cidade: a taverna, a oficina fechada e o porão dela. Cada
//! função mobília uma sala inteira, com o zero no canto noroeste dela, como na planta.
use super::town::{self, Arms, barrel, spot};
use crate::game::visuals::{
    art::{Shape::*, *},
    scenery::*,
    surfaces::*,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

const OAK: u32 = 0x8a6244 | PLANK;
const BEAM: u32 = 0x5c4232 | PLANK;
const PALE: u32 = 0xb08a60 | PLANK;
const IRONY: u32 = 0x3c3f48;

/// Barrotes nas duas paredes altas, e um rodapé de tábua.
fn panelled(p: &mut Painter, g: At, (wide, deep): (f32, f32), tall: f32, board: u32) {
    let north = spot(p, g, v(0., 0., 1.));
    let west = p.group(g, v(1., 0., 0.), yaw(FRAC_PI_2));
    // Na do oeste, `x` cresce para o norte: a parede vai de `-deep` a zero.
    for (f, from, to) in [(north, 1., wide - 1.), (west, 1. - deep, -1.)] {
        let (middle, long) = ((from + to) / 2., to - from);
        p.piece(f, Box, board, v(middle, 0.62, 0.05), v(long, 1.24, 0.1));
        p.piece(f, Box, BEAM, v(middle, 1.3, 0.08), v(long, 0.14, 0.18));
        p.piece(
            f,
            Box,
            BEAM,
            v(middle, tall - 0.16, 0.1),
            v(long, 0.3, 0.24),
        );
        let n = (long / 3.).round().max(1.) as i32;
        for i in 0..=n {
            let x = from + long * i as f32 / n as f32;
            p.piece(f, Box, BEAM, v(x, tall / 2., 0.1), v(0.28, tall, 0.24));
        }
    }
}

/// Mesa de tábuas sobre cavaletes, com um banco comprido de cada lado. Corre de norte a sul.
fn table(p: &mut Painter, g: At, at: Vec3, (wide, long): (f32, f32), benches: bool) {
    let t = spot(p, g, at);
    for i in 0..3 {
        let x = (i as f32 - 1.) * wide / 3.;
        let c = toned(OAK, 0.94 + 0.06 * i as f32);
        p.piece(t, Box, c, v(x, 0.98, 0.), v(wide / 3. - 0.03, 0.13, long));
    }
    for z in [-1., 1.] {
        let z = z * (long / 2. - 0.5);
        p.piece(t, Box, BEAM, v(0., 0.86, z), v(wide - 0.2, 0.12, 0.2));
        for s in [-1., 1.] {
            p.part(
                t,
                Box,
                BEAM,
                v(s * wide * 0.27, 0.44, z),
                v(0.17, 0.92, 0.17),
                roll(s * 0.22),
            );
        }
    }
    p.piece(t, Box, BEAM, v(0., 0.4, 0.), v(0.12, 0.12, long - 1.));
    if !benches {
        return;
    }
    for s in [-1., 1.] {
        let x = s * (wide / 2. + 0.55);
        p.piece(t, Box, PALE, v(x, 0.5, 0.), v(0.5, 0.1, long - 0.3));
        for z in [-1., 0., 1.] {
            let at = v(x, 0.24, z * (long / 2. - 0.6));
            p.piece(t, Box, BEAM, at, v(0.4, 0.46, 0.14));
        }
    }
}

fn mug(p: &mut Painter, g: At, at: Vec3) {
    p.piece(
        g,
        Tube,
        0x9a7a54 | PLANK,
        at + Vec3::Y * 0.15,
        v(0.24, 0.3, 0.24),
    );
    p.piece(g, Tube, 0xe9dcc0, at + Vec3::Y * 0.3, v(0.22, 0.05, 0.22));
    p.piece(
        g,
        Box,
        0x7a5c40,
        at + v(0.15, 0.15, 0.),
        v(0.08, 0.16, 0.06),
    );
}
pub fn bowl(p: &mut Painter, g: At, at: Vec3, soup: bool) {
    let side = [(0.1, 0.), (0.26, 0.16), (0.22, 0.16)];
    p.lathe(g, 0xa98a68, at, Quat::IDENTITY, 10, &side);
    let c = if soup { 0xc98a42 } else { 0x7a6048 };
    p.piece(g, Tube, c, at + Vec3::Y * 0.12, v(0.44, 0.04, 0.44));
}
/// Vela acesa num pires, e a luz dela.
fn candle(p: &mut Painter, g: At, at: Vec3) {
    p.piece(g, Tube, BRASS, at + Vec3::Y * 0.03, v(0.3, 0.06, 0.3));
    p.piece(g, Tube, 0xeadfc4, at + Vec3::Y * 0.18, v(0.12, 0.28, 0.12));
    p.piece(
        g,
        Point,
        0xffb84a | GLOW,
        at + Vec3::Y * 0.42,
        v(0.11, 0.22, 0.11),
    );
    p.halo(g, 0xff9a3c, at + Vec3::Y * 0.42, 1.2);
    p.lamp(g, at + Vec3::Y * 0.9, 0xffb070, 52000., 0.8);
}
fn stool(p: &mut Painter, g: At, at: Vec3) {
    p.piece(g, Tube, PALE, at + Vec3::Y * 0.52, v(0.6, 0.12, 0.6));
    for k in 0..3 {
        let a = k as f32 * TAU / 3. + 0.5;
        let foot = v(a.sin() * 0.19, 0.24, a.cos() * 0.19);
        p.piece(g, Box, BEAM, at + foot, v(0.1, 0.48, 0.1));
    }
}
/// Prateleira na parede do norte, com o que `fill` puser em cada lugar dela.
fn shelf(
    p: &mut Painter,
    g: At,
    at: Vec3,
    long: f32,
    step: f32,
    mut fill: impl FnMut(&mut Painter, At, Vec3, u32),
) {
    p.piece(g, Box, OAK, at, v(long, 0.1, 0.5));
    for s in [-1., 1.] {
        let at = at + v(s * (long / 2. - 0.3), -0.2, -0.08);
        p.part(g, Box, BEAM, at, v(0.1, 0.44, 0.1), pitch(0.6));
    }
    let n = (long / step) as i32;
    for i in 0..n {
        let x = -long / 2. + step * (i as f32 + 0.5);
        let seed = noise(i + (at.x * 3.) as i32, (at.y * 9.) as i32);
        fill(p, g, at + v(x, 0.05, 0.02), seed);
    }
}
fn bottle(p: &mut Painter, g: At, at: Vec3, seed: u32) {
    let c = [0x5f7a5a, 0x8a5a3c, 0x54687c, 0xa08a50][seed as usize % 4];
    let h = 0.3 + (seed >> 4) as f32 % 3. * 0.06;
    let body = [
        (0.11, 0.),
        (0.11, h * 0.6),
        (0.045, h * 0.8),
        (0.045, h + 0.1),
    ];
    p.lathe(g, c, at, Quat::IDENTITY, 8, &body);
}

// ---------- taverna ----------
/// A sala da Odete. O fogão a lenha esquenta todo mundo: a Ordem senta a oeste, o Conclave
/// a leste, e a mesa do meio está vazia.
pub fn inn(p: &mut Painter, g: At) {
    panelled(p, g, (20., 14.), 4., 0x7c573e | PLANK);
    // A lareira de pedra, com o fogão de ferro na boca dela.
    let h = spot(p, g, v(10., 0., 2.));
    let stone = 0xa08d7e | BRICK;
    p.piece(h, Box, stone, v(0., 2.2, -0.45), v(4.3, 4.4, 1.2));
    p.piece(h, Box, BEAM, v(0., 2.5, 0.24), v(4.8, 0.34, 0.5));
    p.piece(h, Box, 0x6a5a50 | SLATE, v(0., 0.08, 0.9), v(4.6, 0.16, 2.));
    let s = spot(p, h, v(0., 0.14, 0.78));
    p.piece(s, Box, IRONY | PLATE, v(0., 0.62, 0.), v(2.7, 0.9, 1.15));
    p.piece(s, Box, 0x2c2e36, v(0., 1.12, 0.), v(2.9, 0.12, 1.3));
    for x in [-1.2, 1.2] {
        for z in [-0.45, 0.45] {
            p.piece(s, Box, BRASS, v(x, 0.1, z), v(0.16, 0.22, 0.16));
        }
    }
    p.piece(s, Box, BRASS, v(0., 0.64, 0.59), v(1.2, 0.72, 0.08));
    p.piece(
        s,
        Box,
        0xff8a2c | GLOW,
        v(0., 0.64, 0.62),
        v(0.98, 0.5, 0.08),
    );
    for k in -2..=2 {
        let x = k as f32 * 0.2;
        p.piece(s, Box, IRONY, v(x, 0.64, 0.68), v(0.06, 0.54, 0.05));
    }
    p.piece(s, Tube, IRONY | PLATE, v(-0.9, 2.3, -0.3), v(0.5, 2.4, 0.5));
    for y in [1.3, 2.9] {
        p.piece(s, Tube, BRASS, v(-0.9, y, -0.3), v(0.62, 0.12, 0.62));
    }
    // O panelão de sopa.
    let pot = [
        (0.34, 0.),
        (0.5, 0.2),
        (0.48, 0.56),
        (0.54, 0.6),
        (0.4, 0.58),
    ];
    p.lathe(
        s,
        0x4a4c54 | PLATE,
        v(0.3, 1.18, 0.),
        Quat::IDENTITY,
        12,
        &pot,
    );
    p.piece(s, Tube, 0xc98a42, v(0.3, 1.7, 0.), v(0.82, 0.04, 0.82));
    p.part(
        s,
        Box,
        PALE,
        v(0.5, 2., -0.06),
        v(0.07, 0.9, 0.07),
        roll(-0.4),
    );
    p.piece(
        s,
        Tube,
        0xa9623c | PLATE,
        v(1.08, 1.3, 0.2),
        v(0.44, 0.3, 0.44),
    );
    p.halo(s, 0xff8a3c, v(0., 0.7, 0.9), 3.6);
    p.lamp(s, v(0., 1.1, 1.5), 0xff9a58, 360000., 0.7);
    p.lamp(s, v(0., 2.4, 1.8), 0xffc890, 170000., 0.4);
    // Panelas e alho pendurados na trave.
    for (k, x) in [-1.9, -1.4, 1.4, 1.9].into_iter().enumerate() {
        let c = [0xa9623c, 0xe0d5c0, 0x6d7488, 0xa9623c][k] | if k == 1 { 0 } else { PLATE };
        let at = v(x, 1.95, 0.5);
        p.piece(h, Box, IRONY, at + Vec3::Y * 0.26, v(0.04, 0.3, 0.04));
        p.part(h, Tube, c, at, v(0.42, 0.12, 0.42), pitch(FRAC_PI_2));
    }
    // O balcão, as prateleiras atrás dele e os barris de um lado.
    let b = spot(p, g, v(15.5, 0., 3.5));
    p.piece(b, Box, OAK, v(0., 0.5, 0.), v(4.9, 1., 0.8));
    p.piece(b, Box, PALE, v(0., 1.06, 0.06), v(5.2, 0.14, 1.1));
    for i in -2..=2 {
        let x = i as f32 * 1.1;
        p.piece(b, Box, BEAM, v(x, 0.5, 0.42), v(0.12, 1., 0.08));
    }
    for x in [-1.9, -1.5, 0.9] {
        mug(p, b, v(x, 1.13, 0.1));
    }
    bowl(p, b, v(0., 1.13, 0.05), true);
    bowl(p, b, v(0.45, 1.13, -0.1), false);
    candle(p, b, v(2.1, 1.13, 0.));
    for (y, full) in [(2., true), (2.8, false)] {
        shelf(p, g, v(14.8, y, 1.34), 3.4, 0.34, |p, g, at, n| {
            if full {
                mug(p, g, at);
            } else {
                bottle(p, g, at, n);
            }
        });
    }
    for (x, y) in [(17.4, 0.55), (18.4, 0.55), (17.9, 1.4)] {
        let lie = pitch(FRAC_PI_2);
        p.part(
            g,
            Tube,
            0x8a5f42 | PLANK,
            v(x, y, 1.8),
            v(0.94, 1.2, 0.94),
            lie,
        );
        for z in [1.5, 2.1] {
            p.part(g, Tube, IRON, v(x, y, z), v(0.98, 0.1, 0.98), lie);
        }
        p.piece(g, Box, BRASS, v(x, y - 0.2, 2.5), v(0.1, 0.12, 0.24));
    }
    // A mesa da Ordem, a do Conclave e a do meio.
    table(p, g, v(5., 0., 7.), (1.7, 5.8), true);
    table(p, g, v(15., 0., 8.5), (1.7, 4.8), true);
    table(p, g, v(10., 0., 7.), (1.7, 1.8), false);
    for (x, z) in [(9.3, 5.4), (10.7, 5.4)] {
        stool(p, g, v(x, 0., z));
    }
    for (i, (x, z)) in [
        (4.6, 5.),
        (5.4, 5.8),
        (4.5, 7.2),
        (5.4, 8.),
        (4.7, 9.2),
        (14.6, 7.),
        (15.4, 7.9),
        (14.6, 9.),
        (15.4, 10.1),
    ]
    .into_iter()
    .enumerate()
    {
        let at = v(x, 1.05, z);
        if i % 3 == 1 {
            mug(p, g, at);
        } else {
            bowl(p, g, at, i % 2 == 0);
        }
    }
    for at in [v(5., 1.05, 6.5), v(15., 1.05, 8.4), v(10., 1.05, 7.)] {
        candle(p, g, at);
    }
    // Os panos de cada guilda na parede, um longe do outro.
    let north = spot(p, g, v(0., 0., 1.16));
    for (x, arms) in [
        (2.6, Arms::Forge),
        (4.6, Arms::Anvil),
        // Entre a lareira e a prateleira, sem encostar em nenhuma.
        (12.48, Arms::Conclave),
    ] {
        let wide = if x > 12. { 0.62 } else { 1. };
        town::banner(p, north, v(x, 3.45, 0.), wide, arms, false);
    }
    let west = p.group(g, v(1.14, 0., 0.), yaw(FRAC_PI_2));
    let hub = spot(p, west, v(-5., 2.6, 0.1));
    cog(p, hub, 1.5, 0.5, (BRONZE, TARNISH));
    for z in [8.6, 11.2] {
        // Janelas do oeste, com o fim do dia lá fora.
        let w = spot(p, west, v(-z, 2.4, 0.06));
        p.piece(w, Box, BEAM, Vec3::ZERO, v(1.5, 1.5, 0.12));
        p.piece(w, Box, 0x6f84a4, Vec3::Z * 0.05, v(1.24, 1.24, 0.1));
        p.piece(w, Box, BEAM, Vec3::Z * 0.1, v(0.08, 1.24, 0.06));
        p.piece(w, Box, BEAM, Vec3::Z * 0.1, v(1.24, 0.08, 0.06));
    }
    // Lenha do fogão, e o capacho da porta.
    let pile = spot(p, g, v(7.2, 0., 2.2));
    town::logs(p, pile, 7);
    p.piece(g, Box, 0x8a4a3c, v(10., 0.03, 11.8), v(2.6, 0.06, 1.5));
    for s in [-1., 1.] {
        let at = v(10. + s * 1.18, 0.04, 11.8);
        p.piece(g, Box, 0xc9a45c, at, v(0.12, 0.06, 1.4));
    }
    barrel(p, g, v(1.9, 0., 2.), 0x7a5444);
    barrel(p, g, v(2.8, 0., 1.8), 0x8a5f42);
}

// ---------- oficina ----------
/// Papel preso na parede, com o risco de uma máquina.
fn drawing(p: &mut Painter, f: At, at: Vec3, size: Vec2, tilt: f32, wheel: f32) {
    let d = p.group(f, at, roll(tilt));
    p.piece(
        d,
        Box,
        0xb9ad94 | PLASTER,
        Vec3::ZERO,
        v(size.x, size.y, 0.03),
    );
    let ink = 0x4a5a78;
    let face = pitch(FRAC_PI_2);
    for (x, r) in [(-size.x * 0.2, wheel), (size.x * 0.24, wheel * 0.6)] {
        let at = v(x, -size.y * 0.06, 0.);
        p.part(d, Tube, ink, at + Vec3::Z * 0.006, v(r, 0.03, r), face);
        let inner = v(r - 0.08, 0.03, r - 0.08);
        p.part(d, Tube, 0xb9ad94, at + Vec3::Z * 0.01, inner, face);
    }
    for (y, k) in [(0.3, 0.7), (0.38, 0.5), (-0.38, 0.8)] {
        let at = v(0., size.y * y, 0.02);
        p.piece(d, Box, ink, at, v(size.x * k, 0.03, 0.02));
    }
}

/// Teia de aranha num canto: fios que saem dele e três voltas.
fn cobweb(p: &mut Painter, g: At, corner: Vec3, turn: f32, size: f32) {
    let w = p.group(g, corner, yaw(turn));
    let c = 0x8d93a4;
    let ray = |k: i32| {
        let a = k as f32 * FRAC_PI_2 / 3.;
        v(a.cos(), -a.sin(), 0.)
    };
    for k in 0..4 {
        let way = ray(k) * size;
        let lean = Quat::from_rotation_arc(Vec3::X, way.normalize());
        p.part(w, Box, c, way / 2., v(size, 0.02, 0.02), lean);
    }
    for r in [0.35, 0.6, 0.85] {
        for k in 0..3 {
            let (a, b) = (ray(k) * size * r, ray(k + 1) * size * r);
            let lean = Quat::from_rotation_arc(Vec3::X, (b - a).normalize());
            let long = a.distance(b);
            p.part(w, Box, c, (a + b) / 2., v(long, 0.016, 0.016), lean);
        }
    }
}

/// A oficina do casal, parada há trezentos anos. Metade da bancada é de engrenagem, metade
/// é de cristal, e no meio há uma máquina que ninguém terminou.
pub fn atelier(p: &mut Painter, g: At) {
    panelled(p, g, (17., 13.), 4., 0x6a5648 | PLANK);
    let gray = |c: u32| town::mixed(c, 0x8a8a92, 0.3);
    // A bancada do fundo: a dele e a dela, no mesmo tampo.
    let b = spot(p, g, v(5., 0., 2.));
    p.piece(b, Box, gray(OAK), v(0., 0.98, 0.), v(6.2, 0.16, 1.9));
    for x in [-2.8, 0., 2.8] {
        p.piece(b, Box, BEAM, v(x, 0.46, 0.), v(0.24, 0.9, 1.6));
    }
    p.piece(b, Box, gray(BEAM), v(0., 0.3, -0.1), v(5.6, 0.1, 1.5));
    for (x, z, d) in [(-2.5, -0.2, 0.9), (-1.8, 0.3, 0.55), (-1.2, -0.3, 0.7)] {
        let hub = p.group(b, v(x, 1.12, z), pitch(-FRAC_PI_2));
        cog(p, hub, d, 0.4, (gray(BRONZE), gray(TARNISH)));
    }
    for (x, z, s, c) in [
        (1.1, -0.3, 0.5, 0x6f8fb0),
        (1.6, 0.1, 0.34, 0xa07a98),
        (2.1, -0.4, 0.62, 0x7fa08a),
        (2.5, 0.2, 0.3, 0x9aa0b4),
    ] {
        let body = [(0.2, 0.), (0.26, 0.3), (0., 1.)].map(|(r, y)| (r * s * 1.4, y * s));
        let at = v(x, 1.06, z);
        p.lathe(b, c | ICE, at, roll(0.1) * yaw(x), 6, &body);
    }
    p.part(
        b,
        Box,
        STEEL,
        v(-0.3, 1.1, 0.4),
        v(0.9, 0.06, 0.12),
        yaw(0.5),
    );
    p.part(
        b,
        Box,
        gray(PALE),
        v(0.2, 1.1, 0.2),
        v(0.12, 0.1, 0.7),
        yaw(-0.3),
    );
    p.piece(
        b,
        Box,
        0xb9ad94 | PLASTER,
        v(0.35, 1.08, -0.3),
        v(0.8, 0.03, 0.6),
    );
    // Na parede, os desenhos dos dois.
    let north = spot(p, g, v(0., 0., 1.2));
    for (x, y, size, tilt, wheel) in [
        (2.3, 2.5, Vec2::new(1.3, 1.), 0.05, 0.5),
        (3.9, 2.7, Vec2::new(1., 1.3), -0.07, 0.4),
        (5.6, 2.45, Vec2::new(1.5, 1.1), 0.03, 0.62),
        (7.2, 2.7, Vec2::new(0.9, 1.1), -0.12, 0.34),
    ] {
        drawing(p, north, v(x, y, 0.), size, tilt, wheel);
    }
    shelf(p, g, v(13., 2.7, 1.36), 3.6, 0.45, |p, g, at, n| {
        if n.is_multiple_of(3) {
            bottle(p, g, at, n);
        } else if n % 3 == 1 {
            let hub = spot(p, g, at + Vec3::Y * 0.24);
            cog(p, hub, 0.42, 0.3, (gray(BRONZE), gray(TARNISH)));
        } else {
            p.piece(g, Box, 0x6a5a68, at + Vec3::Y * 0.2, v(0.16, 0.4, 0.34));
            p.piece(
                g,
                Box,
                0x586a72,
                at + v(0.18, 0.18, 0.),
                v(0.14, 0.36, 0.34),
            );
        }
    });
    // A bancada do oeste: morsa, latas e um relógio aberto.
    let w = spot(p, g, v(1.5, 0., 7.5));
    p.piece(w, Box, gray(OAK), v(0.1, 0.98, 0.), v(1.3, 0.14, 5.2));
    for z in [-2.3, 0., 2.3] {
        p.piece(w, Box, BEAM, v(0.1, 0.46, z), v(1., 0.9, 0.2));
    }
    p.piece(w, Box, IRONY | PLATE, v(0.3, 1.26, -1.7), v(0.5, 0.4, 0.6));
    p.piece(w, Box, STEEL, v(0.62, 1.34, -1.7), v(0.16, 0.3, 0.5));
    for (z, c) in [(-0.4, 0x8a5a44), (0.1, 0x5f7a80), (0.6, 0x8d7a50)] {
        p.piece(w, Tube, c, v(0., 1.24, z), v(0.3, 0.4, 0.3));
    }
    let hub = p.group(w, v(0.2, 1.12, 1.6), pitch(-FRAC_PI_2));
    cog(p, hub, 0.8, 0.3, (gray(BRONZE), gray(TARNISH)));
    // A máquina pela metade: o chassi com três rodas, e a quarta encostada.
    let m = p.group(g, v(7.5, 0., 7.), yaw(0.14));
    for s in [-1., 1.] {
        p.piece(m, Box, gray(BEAM), v(0., 0.62, s * 0.62), v(3., 0.2, 0.2));
        p.piece(m, Box, gray(BEAM), v(s * 1.2, 0.62, 0.), v(0.2, 0.2, 1.4));
    }
    for (x, z) in [(-1.05, 0.9), (1.05, 0.9), (-1.05, -0.9)] {
        let hub = spot(p, m, v(x, 0.5, z));
        p.part(
            hub,
            Tube,
            0x4a4440,
            Vec3::ZERO,
            v(1., 0.24, 1.),
            pitch(FRAC_PI_2),
        );
        p.part(
            hub,
            Tube,
            gray(BRONZE),
            Vec3::ZERO,
            v(0.6, 0.3, 0.6),
            pitch(FRAC_PI_2),
        );
    }
    p.part(
        m,
        Tube,
        0x4a4440,
        v(1.9, 0.46, -0.4),
        v(1., 0.24, 1.),
        roll(1.2),
    );
    p.piece(
        m,
        Box,
        gray(0x7a6a5c) | PLATE,
        v(-0.3, 1.05, 0.),
        v(1.5, 0.7, 1.),
    );
    p.piece(m, Box, 0x2b2a30, v(-0.3, 1.1, 0.52), v(0.7, 0.4, 0.06));
    p.piece(
        m,
        Tube,
        gray(0xa9764a) | PLATE,
        v(0.1, 1.8, -0.2),
        v(0.3, 1., 0.3),
    );
    let hub = spot(p, m, v(-0.3, 1.12, 0.6));
    cog(p, hub, 0.5, 0.3, (gray(BRONZE), gray(TARNISH)));
    // O lençol que a cobria escorregou para um lado.
    for (x, y, z, sx, sy, lean) in [
        (0.9, 1.02, 0., 1.1, 0.06, -0.2),
        (1.5, 0.62, 0.1, 0.06, 0.9, 0.16),
        (1.72, 0.1, 0.3, 0.9, 0.08, 0.05),
    ] {
        p.part(
            m,
            Box,
            0xa39e9c | PLASTER,
            v(x, y, z),
            v(sx, sy, 1.5),
            roll(lean),
        );
    }
    // O alçapão aberto: a tampa encostada na mureta, com a argola.
    let lid = p.group(g, v(15.1, 0.9, 5.), roll(-0.34));
    for i in 0..4 {
        let z = -1.4 + 0.93 * i as f32;
        let c = toned(gray(OAK), 0.92 + 0.05 * (i % 2) as f32);
        p.piece(lid, Box, c, v(0., 0., z), v(0.12, 1.8, 0.9));
    }
    p.piece(lid, Box, IRONY, v(-0.08, 0.3, 0.), v(0.08, 0.12, 3.4));
    p.part(
        lid,
        Tube,
        BRASS,
        v(-0.12, -0.3, 0.),
        v(0.4, 0.06, 0.4),
        roll(FRAC_PI_2),
    );
    // Uma fresta entre as tábuas da janela deixa passar um pouco de luz.
    p.lamp(g, v(8., 2.4, 9.6), 0xc4cfe4, 420000., 0.);
    p.lamp(g, v(4., 2.6, 4.), 0xa9b8d8, 300000., 0.);
    p.lamp(g, v(12.6, 1.6, 6.), 0xffb070, 120000., 0.);
    cobweb(p, g, v(1.1, 3.7, 1.3), 0., 1.5);
    cobweb(p, g, v(15.9, 3.7, 1.3), TAU / 2., 1.2);
    barrel(p, g, v(10.2, 0., 1.9), gray(0x7a5c48));
    barrel(p, g, v(11.1, 0., 2.1), gray(0x6a5448));
}

// ---------- porão ----------
/// O porão da oficina: estantes, a arca, o lampião antigo na mesa e, num canto, os panos em
/// que a Faísca se esconde do frio.
pub fn vault(p: &mut Painter, g: At) {
    let gray = |c: u32| town::mixed(c, 0x80849a, 0.28);
    // A mesa do fundo, com o lampião e o desenho.
    let b = spot(p, g, v(4.5, 0., 1.6));
    p.piece(b, Box, gray(OAK), v(0., 0.98, 0.), v(5.2, 0.14, 1.2));
    for x in [-2.3, 0., 2.3] {
        p.piece(b, Box, BEAM, v(x, 0.46, 0.), v(0.2, 0.92, 1.));
    }
    let north = spot(p, g, v(0., 0., 1.06));
    drawing(p, north, v(4.5, 2.3, 0.), Vec2::new(1.7, 1.2), 0.04, 0.66);
    drawing(p, north, v(6.3, 2.1, 0.), Vec2::new(0.9, 1.), -0.1, 0.36);
    for (x, c) in [(-1.9, 0x6a5a68), (-1.7, 0x586a72), (-1.48, 0x7a5a48)] {
        p.piece(b, Box, c, v(x, 1.3, -0.2), v(0.17, 0.5, 0.4));
    }
    // Uma vela que ninguém acende há trezentos anos.
    p.piece(b, Tube, gray(BRASS), v(1.9, 1.08, 0.1), v(0.3, 0.06, 0.3));
    p.piece(b, Tube, 0xb4ac9c, v(1.9, 1.18, 0.1), v(0.12, 0.16, 0.12));
    // O lampião antigo, com um cristal no lugar do pavio.
    let l = spot(p, g, v(8., 0., 2.));
    p.piece(l, Box, gray(OAK), v(0., 0.4, -0.2), v(1., 0.8, 1.));
    let top = spot(p, l, v(0., 1.24, -0.2));
    for y in [-0.38, 0.34] {
        p.piece(top, Tube, gray(BRASS), v(0., y, 0.), v(0.52, 0.12, 0.52));
    }
    for k in 0..4 {
        let side = p.group(top, Vec3::ZERO, yaw(k as f32 * FRAC_PI_2 + FRAC_PI_4));
        p.piece(side, Box, gray(BRASS), v(0., 0., 0.22), v(0.05, 0.7, 0.05));
    }
    let body = [(0.08, -0.28), (0.13, -0.1), (0., 0.26)];
    p.lathe(top, 0x8fa0b8 | ICE, Vec3::ZERO, yaw(0.3), 6, &body);
    // Estante do oeste.
    for x in [1.2, 2.2] {
        for z in [3.4, 6.4] {
            p.piece(g, Box, BEAM, v(x, 1.3, z), v(0.14, 2.6, 0.14));
        }
    }
    for (y, seed) in [(0.5, 3), (1.3, 5), (2.1, 9)] {
        p.piece(g, Box, gray(OAK), v(1.7, y, 4.9), v(1.1, 0.1, 3.2));
        for i in 0..5 {
            let n = noise(i, seed);
            let at = v(1.7, y + 0.05, 3.7 + i as f32 * 0.6);
            match n % 4 {
                0 => bottle(p, g, at, n),
                1 => p.piece(
                    g,
                    Box,
                    gray(0x8a6a4a) | PLANK,
                    at + Vec3::Y * 0.2,
                    v(0.7, 0.4, 0.46),
                ),
                2 => p.piece(
                    g,
                    Tube,
                    gray(0x7a5a48),
                    at + Vec3::Y * 0.18,
                    v(0.4, 0.36, 0.4),
                ),
                _ => {}
            }
        }
    }
    // O ninho de panos.
    let n = spot(p, g, v(3., 0., 7.9));
    for (x, z, sx, sz, c, turn) in [
        (0., 0., 1.9, 1.4, 0x6a5a68, 0.2),
        (-0.3, 0.1, 1.4, 1.1, 0x8a6a58, -0.5),
        (0.2, -0.1, 1., 0.8, 0xa08a72, 0.7),
    ] {
        let y = 0.06 + (1.9 - sx) * 0.12;
        p.part(
            n,
            Box,
            c | PLASTER,
            v(x, y, z),
            v(sx, 0.12, sz),
            yaw(turn) * roll(0.04),
        );
    }
    for k in 0..7 {
        let a = k as f32 / 7. * TAU;
        let at = v(a.sin() * 0.86, 0.16, a.cos() * 0.62);
        let c = toned(0x7a6a72, 0.85 + 0.06 * (k % 3) as f32);
        p.part(n, Pill, c, at, v(0.5, 0.8, 0.5), yaw(a) * roll(FRAC_PI_2));
    }
    // A arca, os barris e o que sobrou de uma roda.
    let c = p.group(g, v(12.1, 0., 5.9), yaw(-FRAC_PI_2));
    p.piece(c, Box, gray(OAK), v(0., 0.42, 0.), v(1.7, 0.8, 0.95));
    p.piece(c, Box, gray(BEAM), v(0., 0.9, 0.), v(1.8, 0.2, 1.05));
    for x in [-0.6, 0.6] {
        p.piece(c, Box, IRONY, v(x, 0.5, 0.), v(0.14, 1.04, 1.1));
    }
    p.piece(c, Box, BRASS, v(0., 0.72, 0.52), v(0.26, 0.3, 0.08));
    barrel(p, g, v(12.3, 0., 1.9), gray(0x7a5c48));
    barrel(p, g, v(12.2, 0., 2.9), gray(0x6a5448));
    barrel(p, g, v(11.4, 0., 1.8), gray(0x8a6a50));
    // A escada clareia com a luz que desce da oficina.
    p.lamp(g, v(10., 2.6, 9.), 0xb4c2e0, 480000., 0.);
    p.lamp(g, v(5., 2.2, 5.), 0x93a4cc, 260000., 0.);
    cobweb(p, g, v(1.1, 3.2, 1.2), 0., 1.3);
    cobweb(p, g, v(12.9, 3.2, 1.2), TAU / 2., 1.5);
}
