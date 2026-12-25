//! Peças das máquinas do Rudeus, com o feitio do arsenal aprovado. Cada peça cabe
//! num cubo de lado 1, com o centro na origem e a frente em -Z.
use super::art::{Shape::*, *};
use crate::game::rules::parts::Part;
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

fn frame(p: &mut Painter, g: At, c: u32) {
    let (s, e) = (0.49f32, 0.12f32);
    let h = s - e / 2.;
    for a in [-1., 1.] {
        for b in [-1., 1.] {
            p.piece(g, Box, c, v(0., a * h, b * h), v(s * 2., e, e));
            p.piece(g, Box, c, v(a * h, 0., b * h), v(e, s * 2., e));
            p.piece(g, Box, c, v(a * h, b * h, 0.), v(e, e, s * 2.));
            for d in [-1., 1.] {
                let k = s - 0.055;
                p.piece(g, Box, LATAO, v(a * k, b * k, d * k), Vec3::splat(0.15));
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
        // Mancal na lataria, na altura do eixo.
        p.piece(g, Box, FERRO, v(s * 0.5, DROP / 2., 0.), v(0.1, 0.34, 0.34));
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

/// `chimney`: a Fornalha só mostra a chaminé quando nada está em cima dela.
pub fn part(p: &mut Painter, g: At, part: Part, chimney: bool) {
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
                let side = p.group(g, Vec3::ZERO, yaw(i as f32 * FRAC_PI_2));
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
            if chimney {
                drum(p, g, ESCURO, v(0., 0.6, 0.), 0.12, 0.36, Quat::IDENTITY);
                drum(p, g, LATAO, v(0., 0.8, 0.), 0.15, 0.1, Quat::IDENTITY);
            }
        }
        Part::Block => {
            p.piece(g, Box, MADEIRA, Vec3::ZERO, Vec3::splat(0.86));
            for s in [-0.2, 0.2] {
                p.piece(g, Box, MADEIRA2, v(0., s, 0.), v(0.88, 0.03, 0.88));
                p.piece(g, Box, MADEIRA2, v(s, 0., 0.), v(0.03, 0.88, 0.88));
            }
            frame(p, g, FERRO);
        }
        Part::Plate => {
            p.piece(g, Box, ESCURO, v(0., 0., 0.2), Vec3::splat(0.5));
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
            p.piece(g, Box, NAVY, v(0., 0., 0.28), v(0.62, 0.62, 0.4));
            for s in [-1., 1.] {
                p.piece(g, Box, VERMELHO, v(0., s * 0.26, 0.24), v(0.7, 0.14, 0.5));
            }
            p.piece(g, Box, FERRO, v(0., 0., -0.05), v(0.22, 0.34, 0.5));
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
        }
        Part::Barrel => barrel(p, g),
        // As outras peças chegam com os setores. Até lá, uma caixa de latão.
        _ => {
            p.piece(g, Box, LATAO2, Vec3::ZERO, Vec3::splat(0.8));
            frame(p, g, FERRO);
        }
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
