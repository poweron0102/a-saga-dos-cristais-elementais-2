//! Peças das máquinas do Rudeus, com o feitio do arsenal aprovado. Cada peça cabe
//! num cubo de lado 1, com o centro na origem e a frente em -Z.
use super::art::{Shape::*, *};
use crate::game::rules::parts::{Key, Part, Plan, SIDES, UP, beside};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const FERRO: u32 = 0x7386a6;
const ESCURO: u32 = 0x3a4468;
const NAVY: u32 = 0x4c5f86;
const TINTA: u32 = 0x232a44;
const LATAO: u32 = 0xffc65f;
const LATAO2: u32 = 0xd9963f;
const COBRE: u32 = 0xd9824a;
const COBRE2: u32 = 0xa85c38;
const ACO: u32 = 0xc3d0e6;
const MADEIRA: u32 = 0xa8744c;
const MADEIRA2: u32 = 0x7a4630;
/// As tábuas do caixote, uma de cada tom.
const TABUAS: [u32; 3] = [0xb98556, MADEIRA, 0xb07a4e];
const VERMELHO: u32 = 0xe2503c;
const BRASA: u32 = 0xff8a2a;

/// Peça que gira sozinha. O valor é o eixo e quantos radianos por segundo, ou por
/// bloco andado quando `rolls`.
#[derive(Component, Clone, Copy)]
pub struct Whirl {
    pub axis: Vec3,
    pub speed: f32,
    pub rolls: bool,
}

/// Anel em volta do eixo Y local de `turn`.
fn hoop(p: &mut Painter, g: At, c: u32, at: Vec3, r: f32, thick: f32, turn: Quat) {
    let d = (r + thick) * 2.;
    p.part(g, Tube, c, at, v(d, thick * 2., d), turn);
}

fn drum(p: &mut Painter, g: At, c: u32, at: Vec3, r: f32, h: f32, turn: Quat) {
    p.part(g, Tube, c, at, v(r * 2., h, r * 2.), turn);
}

/// Quem está preso em cada face da peça, na ordem de `SIDES`.
#[derive(Clone, Copy, Default)]
pub struct Links([Option<Part>; 6]);

impl Links {
    pub fn of(plan: &Plan, key: Key) -> Self {
        let Some(me) = plan.get(key) else {
            return Self::default();
        };
        Self(std::array::from_fn(|d| {
            let k = beside(key, d as u8);
            let it = plan.get(k)?;
            let pair = (me.part, it.part);
            // Dois caixotes vizinhos viram um só, e o Relicário liga no que encosta.
            let tied = me.on == Some(k)
                || it.on == Some(key)
                || pair == (Part::Block, Part::Block)
                || me.part == Part::Reliquary && it.part.relays().is_some();
            tied.then_some(it.part)
        }))
    }
    /// O vizinho do lado `to`.
    fn at(&self, to: Vec3) -> Option<Part> {
        let d = SIDES.iter().position(|s| toward(*s).dot(to) > 0.5)?;
        self.0[d]
    }
    fn crate_at(&self, to: Vec3) -> bool {
        self.at(to) == Some(Part::Block)
    }
}

fn toward(k: Key) -> Vec3 {
    Vec3::from_array(k.map(f32::from))
}

const AXES: [Vec3; 3] = [Vec3::X, Vec3::Y, Vec3::Z];

/// Caixote de tábuas com cantoneiras de ferro. Do lado de outro caixote a madeira
/// continua e a cantoneira some: os dois viram uma caixa comprida, com uma cinta.
fn crate_box(p: &mut Painter, g: At, links: &Links) {
    const S: f32 = 0.49;
    const BAR: f32 = 0.1;
    // Até onde a madeira vai de cada lado.
    let reach = |to: Vec3, free: f32| if links.crate_at(to) { 0.5 } else { free };
    let span = |axis: Vec3, free: f32| {
        let (a, b) = (reach(-axis, free), reach(axis, free));
        (axis * (b - a) / 2., axis * (a + b))
    };
    let [x, y, z] = AXES.map(|a| span(a, 0.42));
    p.piece(g, Box, MADEIRA2, x.0 + y.0 + z.0, x.1 + y.1 + z.1);
    for (k, face) in AXES.into_iter().enumerate() {
        for s in [-1., 1.] {
            let out = face * s;
            if links.crate_at(out) {
                continue;
            }
            // Nos lados as tábuas são deitadas; em cima e embaixo vão da frente para trás.
            let (along, across) = match k {
                0 => (Vec3::Z, Vec3::Y),
                1 => (Vec3::Z, Vec3::X),
                _ => (Vec3::X, Vec3::Y),
            };
            let (mid, long) = span(along, 0.45);
            for (i, c) in TABUAS.into_iter().enumerate() {
                let off = across * (i as f32 - 1.) * 0.29;
                let size = long + across * 0.265 + face * 0.06;
                p.piece(g, Box, c, out * 0.435 + mid + off, size);
            }
        }
    }
    for k in 0..3 {
        let (a, b, c) = (AXES[k], AXES[(k + 1) % 3], AXES[(k + 2) % 3]);
        for sb in [-1., 1.] {
            for sc in [-1., 1.] {
                let (b, c) = (b * sb, c * sc);
                if links.crate_at(b) || links.crate_at(c) {
                    continue;
                }
                let edge = (b + c) * (S - BAR / 2.);
                let (mid, long) = span(a, S);
                let wide = (b + c).abs() * BAR;
                p.piece(g, Box, FERRO, edge + mid, long + wide);
            }
        }
    }
    // Um rebite de latão em cada quina que sobrou.
    for i in 0..8 {
        let s = |bit: usize| if i >> bit & 1 == 0 { -1. } else { 1. };
        let corner = v(s(0), s(1), s(2));
        if AXES.iter().all(|a| !links.crate_at(*a * corner)) {
            p.piece(g, Box, LATAO, corner * 0.44, Vec3::splat(0.13));
        }
    }
    // A cinta na emenda. Só um dos dois a desenha.
    for a in AXES.into_iter().filter(|a| links.crate_at(*a)) {
        for b in AXES.into_iter().filter(|b| *b != a) {
            let c = Vec3::ONE - a - b;
            for s in [-1., 1.] {
                if links.crate_at(b * s) {
                    continue;
                }
                let at = a * 0.5 + b * s * 0.475;
                p.piece(g, Box, ESCURO, at, a * 0.17 + b * 0.07 + c * 0.99);
                for t in [-0.3, 0.3] {
                    let bolt = a * 0.09 + b * 0.05 + c * 0.09;
                    p.piece(g, Box, LATAO, at + b * s * 0.035 + c * t, bolt);
                }
            }
        }
    }
}

/// Flange aparafusada na peça que segura. `to` é o lado dela.
fn flange(p: &mut Painter, g: At, to: Vec3, wide: f32) -> At {
    let j = p.group(g, Vec3::ZERO, Quat::from_rotation_arc(Vec3::Y, to));
    p.piece(j, Box, ESCURO, Vec3::Y * 0.475, v(wide, 0.09, wide));
    p.piece(
        j,
        Box,
        FERRO,
        Vec3::Y * 0.42,
        v(wide * 0.74, 0.06, wide * 0.74),
    );
    let k = wide * 0.4;
    for (x, z) in [(-k, -k), (k, -k), (-k, k), (k, k)] {
        p.piece(j, Tube, LATAO, v(x, 0.42, z), v(0.11, 0.06, 0.11));
    }
    j
}

/// O que prende a arma ou o banco na máquina, no espaço da casa, sem o giro da peça.
/// `back` é para onde ficam as costas dela.
pub fn mount(p: &mut Painter, g: At, part: Part, to: Vec3, back: Vec3) {
    match part {
        Part::Block | Part::Furnace | Part::Wheel => {}
        Part::Driver | Part::Rider => {
            flange(p, g, to, 0.8);
        }
        Part::Reliquary | Part::Barrel => {
            // Quatro garras abraçam a base.
            let j = flange(p, g, to, 0.84);
            for i in 0..4 {
                let a = p.group(j, Vec3::ZERO, yaw(i as f32 * FRAC_PI_2 + PI / 4.));
                p.part(
                    a,
                    Box,
                    FERRO,
                    v(0., 0.33, 0.43),
                    v(0.12, 0.26, 0.07),
                    pitch(0.25),
                );
            }
        }
        _ => {
            let j = flange(p, g, to, 0.72);
            // Presa por baixo ou de lado, a arma ganha um pé.
            if back.dot(to) < 0.5 {
                p.piece(j, Tube, FERRO, Vec3::Y * 0.27, v(0.3, 0.36, 0.3));
                p.piece(j, Tube, LATAO2, Vec3::Y * 0.36, v(0.38, 0.07, 0.38));
            }
        }
    }
}

/// Raio da roda. Duas em casas vizinhas quase se tocam, sem se atravessar.
pub const TIRE: f32 = 0.49;
/// Quanto a roda fica abaixo da própria casa. A lataria não arrasta no chão.
pub const DROP: f32 = 0.12;

/// Pneu, aro e raios, com o eixo em X.
fn tire(p: &mut Painter, g: At, rolls: bool) {
    let side = roll(FRAC_PI_2);
    let w = p.node(g, Vec3::ZERO, Quat::IDENTITY);
    p.commands.entity(w.entity).insert(Whirl {
        axis: Vec3::X,
        speed: if rolls { -1. } else { 0. },
        rolls: true,
    });
    drum(p, w, TINTA, Vec3::ZERO, TIRE - 0.04, 0.28, side);
    drum(p, w, MADEIRA, Vec3::ZERO, 0.35, 0.31, side);
    drum(p, w, LATAO, Vec3::ZERO, 0.12, 0.4, side);
    for i in 0..4 {
        p.part(
            w,
            Box,
            LATAO2,
            Vec3::ZERO,
            v(0.34, 0.68, 0.08),
            pitch(i as f32 * PI / 4.),
        );
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        p.part(
            w,
            Box,
            ESCURO,
            v(0., a.cos() * (TIRE - 0.045), a.sin() * (TIRE - 0.045)),
            v(0.3, 0.09, 0.1),
            pitch(a),
        );
    }
}

/// Roda presa à máquina. `to` é o lado da peça que a segura, com o eixo em X: pelo
/// eixo ela encosta na lataria, de resto pende de um garfo.
pub fn wheel(p: &mut Painter, g: At, to: Vec3, rolls: bool) {
    let side = roll(FRAC_PI_2);
    if to.x.abs() > 0.5 {
        let s = to.x.signum();
        drum(p, g, ACO, v(s * 0.34, 0., 0.), 0.08, 0.4, side);
        // Mancal aparafusado na lataria e um feixe de molas que segura o eixo.
        p.piece(g, Box, ESCURO, v(s * 0.49, DROP, 0.), v(0.08, 0.56, 0.5));
        p.piece(g, Box, FERRO, v(s * 0.44, 0.02, 0.), v(0.14, 0.26, 0.28));
        for (y, z) in [(-0.2, -0.2), (-0.2, 0.2), (0.2, -0.2), (0.2, 0.2)] {
            let at = v(s * 0.445, y + DROP, z);
            p.part(g, Tube, LATAO, at, v(0.09, 0.05, 0.09), side);
        }
        for (i, long) in [0.44, 0.64, 0.84].into_iter().enumerate() {
            let y = 0.16 + i as f32 * 0.055;
            p.piece(g, Box, ACO, v(s * 0.4, y, 0.), v(0.13, 0.04, long));
        }
        p.piece(g, Box, LATAO2, v(s * 0.4, 0.2, 0.), v(0.16, 0.22, 0.1));
        let hub = p.group(g, v(s * 0.2, 0., 0.), Quat::IDENTITY);
        return tire(p, hub, rolls);
    }
    drum(p, g, ACO, Vec3::ZERO, 0.06, 0.56, side);
    let turn = Quat::from_rotation_arc(Vec3::Y, to);
    let arm = p.group(g, Vec3::ZERO, turn);
    for s in [-1., 1.] {
        p.piece(arm, Box, FERRO, v(s * 0.24, 0.25, 0.), v(0.07, 0.6, 0.13));
    }
    p.piece(arm, Box, FERRO, v(0., 0.53, 0.), v(0.55, 0.07, 0.34));
    tire(p, g, rolls);
}

/// A peça, já virada. `links` conta quem está preso em cada lado dela.
pub fn part(p: &mut Painter, g: At, part: Part, links: &Links) {
    let side = roll(FRAC_PI_2);
    match part {
        Part::Furnace => {
            p.piece(g, Box, ESCURO, v(0., -0.31, 0.), v(1., 0.38, 1.));
            p.piece(g, Box, LATAO2, v(0., -0.11, 0.), v(1.04, 0.08, 1.04));
            drum(p, g, COBRE, v(0., 0.1, 0.), 0.44, 0.44, Quat::IDENTITY);
            hoop(p, g, LATAO, v(0., 0.03, 0.), 0.43, 0.04, Quat::IDENTITY);
            hoop(p, g, LATAO, v(0., 0.23, 0.), 0.42, 0.04, Quat::IDENTITY);
            p.piece(g, Skirt, COBRE2, v(0., 0.38, 0.), v(0.84, 0.15, 0.84));
            drum(p, g, LATAO, v(0., 0.46, 0.), 0.16, 0.08, Quat::IDENTITY);
            for i in 0..4 {
                let turn = yaw(i as f32 * FRAC_PI_2);
                let side = p.group(g, Vec3::ZERO, turn);
                if let Some(it) = links.at(turn * Vec3::Z) {
                    if it != Part::Wheel {
                        steam_pipe(p, side);
                    }
                    continue;
                }
                p.piece(side, Box, TINTA, v(0., -0.31, 0.49), v(0.56, 0.29, 0.06));
                for x in [-0.16, 0., 0.16] {
                    p.piece(
                        side,
                        Box,
                        BRASA | GLOW,
                        v(x, -0.31, 0.52),
                        v(0.1, 0.17, 0.04),
                    );
                }
            }
            if links.0[UP as usize].is_some() {
                // Quatro colunas levam o andar de cima até a base.
                for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                    p.piece(
                        g,
                        Box,
                        FERRO,
                        v(x * 0.43, 0.21, z * 0.43),
                        v(0.11, 0.58, 0.11),
                    );
                    p.piece(
                        g,
                        Box,
                        LATAO,
                        v(x * 0.43, -0.02, z * 0.43),
                        v(0.16, 0.08, 0.16),
                    );
                }
            } else {
                drum(p, g, ESCURO, v(0., 0.6, 0.), 0.12, 0.36, Quat::IDENTITY);
                drum(p, g, LATAO, v(0., 0.8, 0.), 0.15, 0.1, Quat::IDENTITY);
            }
        }
        Part::Block => crate_box(p, g, links),
        Part::Plate => {
            // Dois braços e uma travessa seguram a chapa.
            for s in [-1., 1.] {
                p.piece(g, Box, FERRO, v(s * 0.24, 0., 0.1), v(0.12, 0.22, 0.66));
                p.part(
                    g,
                    Box,
                    ESCURO,
                    v(s * 0.24, 0.2, -0.04),
                    v(0.1, 0.1, 0.5),
                    pitch(-0.6),
                );
            }
            p.piece(g, Box, ESCURO, v(0., 0., 0.3), v(0.62, 0.3, 0.14));
            p.piece(g, Box, ACO, v(0., 0., -0.28), v(1.08, 1.06, 0.16));
            for s in [-1., 1.] {
                p.piece(g, Box, LATAO2, v(0., s * 0.47, -0.3), v(1.12, 0.14, 0.2));
                p.piece(g, Box, FERRO, v(s * 0.28, 0., -0.39), v(0.16, 0.8, 0.06));
                for x in [-0.46, 0., 0.46] {
                    p.piece(g, Orb, LATAO, v(x, s * 0.3, -0.38), Vec3::splat(0.1));
                }
            }
        }
        Part::Wheel => {
            drum(p, g, ACO, Vec3::ZERO, 0.07, 0.6, side);
            tire(p, g, true);
        }
        Part::Saw => {
            // Caixa do motor, dois braços que seguram o disco e a capa que cobre o fundo dele.
            p.piece(g, Box, NAVY, v(0., 0., 0.3), v(0.54, 0.44, 0.24));
            p.piece(g, Box, LATAO2, v(0., 0., 0.19), v(0.4, 0.3, 0.06));
            for s in [-1., 1.] {
                p.piece(g, Box, FERRO, v(0., s * 0.12, -0.1), v(0.17, 0.07, 0.74));
                p.piece(g, Tube, LATAO, v(0., s * 0.17, -0.42), v(0.24, 0.05, 0.24));
            }
            for i in 0..7 {
                let a = (i as f32 - 3.) * 0.36;
                let at = v(a.sin() * 0.76, 0., -0.42 + a.cos() * 0.76);
                let hood = p.group(g, at, yaw(a));
                p.piece(hood, Box, VERMELHO, v(0., 0., 0.05), v(0.31, 0.24, 0.07));
                for s in [-1., 1.] {
                    p.piece(
                        hood,
                        Box,
                        VERMELHO,
                        v(0., s * 0.1, -0.08),
                        v(0.27, 0.05, 0.26),
                    );
                }
            }
            let w = p.node(g, v(0., 0., -0.42), Quat::IDENTITY);
            p.commands.entity(w.entity).insert(Whirl {
                axis: Vec3::Y,
                speed: 24.,
                rolls: false,
            });
            drum(p, w, ACO, Vec3::ZERO, 0.56, 0.06, Quat::IDENTITY);
            drum(p, w, FERRO, Vec3::ZERO, 0.3, 0.1, Quat::IDENTITY);
            drum(p, w, LATAO, Vec3::ZERO, 0.13, 0.2, Quat::IDENTITY);
            for i in 0..12 {
                let a = i as f32 * TAU / 12.;
                p.part(
                    w,
                    Wedge,
                    if i % 2 == 0 { 0xe9f1ff } else { ACO },
                    v(a.cos() * 0.62, 0., a.sin() * 0.62),
                    v(0.2, 0.3, 0.06),
                    yaw(-a - 0.7) * pitch(FRAC_PI_2),
                );
            }
        }
        Part::Driver => {
            // Banco de couro com encosto, volante e pedal.
            p.piece(g, Box, ESCURO, v(0., -0.44, 0.), v(0.9, 0.12, 0.9));
            drum(p, g, ACO, v(0., -0.3, 0.12), 0.09, 0.22, Quat::IDENTITY);
            p.piece(g, Box, 0xa8483a, v(0., -0.15, 0.12), v(0.66, 0.16, 0.6));
            p.part(
                g,
                Box,
                0xa8483a,
                v(0., 0.16, 0.42),
                v(0.62, 0.56, 0.14),
                pitch(-0.14),
            );
            p.piece(g, Box, LATAO, v(0., 0.46, 0.47), v(0.66, 0.08, 0.16));
            p.part(
                g,
                Tube,
                FERRO,
                v(0., -0.1, -0.34),
                v(0.08, 0.6, 0.08),
                pitch(0.5),
            );
            let wheel = p.node(g, v(0., 0.14, -0.24), pitch(-0.75));
            for i in 0..10 {
                let a = i as f32 * TAU / 10.;
                p.part(
                    wheel,
                    Box,
                    MADEIRA2,
                    v(a.cos() * 0.2, 0., a.sin() * 0.2),
                    v(0.06, 0.06, 0.14),
                    yaw(-a),
                );
            }
            p.piece(wheel, Box, LATAO, Vec3::ZERO, v(0.38, 0.04, 0.05));
            p.piece(wheel, Tube, LATAO, Vec3::ZERO, v(0.12, 0.08, 0.12));
        }
        Part::Rider => {
            p.piece(g, Box, ESCURO, v(0., -0.44, 0.), v(0.9, 0.12, 0.9));
            drum(p, g, ACO, v(0., -0.3, 0.), 0.09, 0.22, Quat::IDENTITY);
            p.piece(g, Box, 0xd8659c, v(0., -0.15, 0.), v(0.7, 0.18, 0.66));
            p.part(
                g,
                Box,
                0xd8659c,
                v(0., 0.14, 0.34),
                v(0.66, 0.5, 0.14),
                pitch(-0.14),
            );
            p.piece(g, Box, LATAO, v(0., 0.4, 0.38), v(0.7, 0.08, 0.16));
            for s in [-1., 1.] {
                p.piece(g, Box, LATAO2, v(s * 0.4, 0.02, -0.02), v(0.07, 0.07, 0.56));
                p.piece(
                    g,
                    Box,
                    LATAO2,
                    v(s * 0.4, -0.14, -0.28),
                    v(0.07, 0.36, 0.07),
                );
            }
        }
        Part::Reliquary => {
            drum(p, g, ESCURO, v(0., -0.41, 0.), 0.47, 0.18, Quat::IDENTITY);
            hoop(p, g, LATAO, v(0., -0.31, 0.), 0.44, 0.05, Quat::IDENTITY);
            drum(p, g, LATAO2, v(0., -0.27, 0.), 0.25, 0.14, Quat::IDENTITY);
            drum(p, g, ESCURO, v(0., 0.42, 0.), 0.38, 0.14, Quat::IDENTITY);
            hoop(p, g, LATAO, v(0., 0.35, 0.), 0.38, 0.05, Quat::IDENTITY);
            p.piece(g, Point, LATAO, v(0., 0.54, 0.), v(0.28, 0.16, 0.28));
            for i in 0..4 {
                let a = i as f32 * FRAC_PI_2 + PI / 4.;
                drum(
                    p,
                    g,
                    LATAO2,
                    v(a.cos() * 0.4, 0., a.sin() * 0.4),
                    0.045,
                    0.7,
                    Quat::IDENTITY,
                );
            }
            for s in [-1., 1.] {
                p.part(
                    g,
                    Point,
                    0xff98c5 | GLOW,
                    v(0., 0.02 + s * 0.15, 0.),
                    v(0.42, 0.3, 0.42),
                    if s < 0. { pitch(PI) } else { Quat::IDENTITY },
                );
            }
            p.halo(g, 0xff98c5, Vec3::Y * 0.02, 1.3);
            // Um fio de luz para cada peça que ele alimenta.
            for (k, it) in SIDES.into_iter().zip(links.0) {
                if it.is_none_or(|it| it.relays().is_none()) {
                    continue;
                }
                let j = p.group(g, Vec3::ZERO, Quat::from_rotation_arc(Vec3::Y, toward(k)));
                p.piece(
                    j,
                    Tube,
                    0xff98c5 | GLOW,
                    Vec3::Y * 0.36,
                    v(0.11, 0.34, 0.11),
                );
                p.piece(j, Tube, LATAO, Vec3::Y * 0.46, v(0.32, 0.1, 0.32));
            }
        }
        Part::Barrel => barrel(p, g),
        // As outras peças chegam com os setores. Até lá, uma caixa de latão.
        _ => {
            crate_box(p, g, &Links::default());
            p.piece(g, Box, LATAO2, Vec3::ZERO, Vec3::splat(0.92));
        }
    }
}

/// Cano de vapor da caldeira até a peça do lado, que fica em +Z.
fn steam_pipe(p: &mut Painter, g: At) {
    let lay = pitch(FRAC_PI_2);
    p.part(g, Tube, COBRE, v(0., 0.12, 0.46), v(0.24, 0.16, 0.24), lay);
    p.part(g, Tube, LATAO, v(0., 0.12, 0.48), v(0.36, 0.08, 0.36), lay);
    // A base encosta no vizinho por uma chapa com rebites.
    p.piece(g, Box, FERRO, v(0., -0.31, 0.49), v(0.74, 0.3, 0.05));
    for x in [-0.28, 0.28] {
        p.part(g, Tube, LATAO, v(x, -0.31, 0.5), v(0.12, 0.06, 0.12), lay);
    }
}

/// Barril de pólvora, no tamanho de um bloco.
pub fn barrel(p: &mut Painter, g: At) {
    drum(p, g, VERMELHO, Vec3::ZERO, 0.36, 0.94, Quat::IDENTITY);
    drum(p, g, VERMELHO, Vec3::ZERO, 0.41, 0.34, Quat::IDENTITY);
    for y in [-0.36f32, -0.14, 0.14, 0.36] {
        let r = if y.abs() > 0.2 { 0.36 } else { 0.405 };
        hoop(p, g, TINTA, v(0., y, 0.), r, 0.03, Quat::IDENTITY);
    }
    for i in 0..4 {
        let turn = yaw(i as f32 * FRAC_PI_2);
        p.part(
            g,
            Box,
            LATAO,
            turn * v(0., 0., 0.42),
            v(0.22, 0.22, 0.04),
            turn * roll(PI / 4.),
        );
    }
    drum(p, g, LATAO, v(0., 0.52, 0.), 0.05, 0.16, Quat::IDENTITY);
}
