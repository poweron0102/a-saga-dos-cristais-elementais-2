//! Construtos inimigos: autômatos dos setores, Bragão e Aurélia. A frente é +Z.
use super::{
    art::{Joint, Shape::*, *},
    creatures, models,
    surfaces::*,
};
use crate::game::{
    combat::tint,
    enemies::{BossKind, Kind},
    magic::{Rune, resolve_element},
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const SIDES: [f32; 2] = [-1., 1.];

/// Cor de brilho de um inimigo conforme a afinidade.
pub fn accent(rune: Option<Rune>) -> u32 {
    rune.map_or(0xff3d16, |r| tint(resolve_element(r, None)))
}

pub fn paint(p: &mut Painter, m: At, kind: Kind, rune: Option<Rune>, elite: bool) {
    let c = accent(rune);
    let mut crown = m;
    match kind {
        Kind::Automaton => crown = p.automaton(m, rune.map(|_| (plate(rune), c))),
        Kind::Shooter => shooter(p, m, plate(rune), c),
        Kind::Golem => golem(p, m, plate(rune), c),
        Kind::Wasp => wasp(p, m, plate(rune), c),
        Kind::Sentry => sentry(p, m, plate(rune), 0x7dffc0),
        Kind::Dummy => dummy(p, m),
        Kind::Boss(BossKind::Caldeira) => models::caldeira(p, m),
        Kind::Boss(BossKind::Bragao) => bragao(p, m),
        Kind::Boss(BossKind::Aurelia) => aurelia(p, m),
        Kind::Boss(BossKind::Ignara) => creature(p, m, "ignara"),
        Kind::Boss(BossKind::Mare) => creature(p, m, "mare"),
        Kind::Boss(BossKind::Zefira) => creature(p, m, "zefira"),
    }
    if elite {
        // Coroa de latão: lê-se de longe como "este aqui é mais forte".
        let y = match kind {
            Kind::Golem => 2.5,
            Kind::Automaton => 1.79,
            _ => 1.95,
        };
        p.piece(crown, Tube, GOLD, v(0., y, 0.), v(0.62, 0.14, 0.62));
        for i in 0..5 {
            let a = i as f32 * TAU / 5.;
            p.piece(
                crown,
                Point,
                GOLD,
                v(a.sin() * 0.27, y + 0.2, a.cos() * 0.27),
                v(0.16, 0.34, 0.16),
            );
        }
    }
}

fn creature(p: &mut Painter, m: At, name: &str) {
    let known = creatures::paint(p, m, name);
    debug_assert!(known, "modelo {name}");
}

/// Chapa pintada na cor do setor.
fn plate(rune: Option<Rune>) -> u32 {
    match rune {
        None => 0xa9734d,
        Some(Rune::Fire) => 0xa8513a,
        Some(Rune::Water) => 0x3f7d9c,
        Some(Rune::Earth) => 0x7c8a4c,
        Some(Rune::Air) => 0xb9c6d6,
    }
}

/// Lançador: corpo fino, um olho só e um canhão no lugar do braço direito.
pub fn shooter(p: &mut Painter, m: At, plate: u32, c: u32) {
    for s in SIDES {
        let leg = p.pivot(m, v(s * 0.2, 0.6, 0.), Joint::Leg(s));
        p.part(
            leg,
            Tube,
            STEEL,
            v(s * 0.24, 0.42, -0.04),
            v(0.13, 0.5, 0.13),
            pitch(0.25),
        );
        p.part(
            leg,
            Tube,
            IRON,
            v(s * 0.25, 0.16, 0.),
            v(0.17, 0.34, 0.17),
            pitch(-0.3),
        );
        p.piece(
            leg,
            Box,
            plate,
            v(s * 0.25, 0.06, 0.08),
            v(0.26, 0.12, 0.42),
        );
    }
    p.piece(m, Skirt, IRON, v(0., 0.72, 0.), v(0.66, 0.3, 0.58));
    p.piece(m, Pill, plate, v(0., 1.02, 0.), v(1.24, 0.72, 1.12));
    p.piece(m, Tube, GOLD, v(0., 0.88, 0.), v(0.6, 0.07, 0.56));
    let head = p.pivot(m, v(0., 1.36, 0.), Joint::Head);
    p.piece(head, Ball, STEEL, v(0., 1.52, 0.), v(0.62, 0.5, 0.6));
    p.piece(head, Ball, plate, v(0., 1.62, -0.05), v(0.66, 0.42, 0.62));
    p.part(
        head,
        Tube,
        DARK,
        v(0., 1.5, 0.26),
        v(0.34, 0.14, 0.34),
        pitch(FRAC_PI_2),
    );
    p.part(
        head,
        Tube,
        c | GLOW,
        v(0., 1.5, 0.335),
        v(0.21, 0.04, 0.21),
        pitch(FRAC_PI_2),
    );
    p.halo(head, c, v(0., 1.5, 0.42), 0.7);
    p.part(
        head,
        Tube,
        STEEL,
        v(0.24, 1.88, -0.1),
        v(0.045, 0.42, 0.045),
        roll(-0.25),
    );
    p.piece(head, Ball, c | GLOW, v(0.295, 2.1, -0.1), Vec3::splat(0.11));
    // Braço fino à esquerda, canhão à direita.
    let arm = p.pivot(m, v(-0.36, 1.12, 0.), Joint::Arm(-1.));
    p.piece(arm, Ball, plate, v(-0.38, 1.12, 0.), Vec3::splat(0.26));
    p.piece(arm, Tube, STEEL, v(-0.42, 0.9, 0.05), v(0.11, 0.4, 0.11));
    p.piece(arm, Ball, IRON, v(-0.43, 0.68, 0.09), Vec3::splat(0.2));
    p.piece(m, Ball, plate, v(0.4, 1.12, 0.), Vec3::splat(0.34));
    let gun = p.group(m, v(0.48, 0.98, 0.2), pitch(FRAC_PI_2));
    p.piece(gun, Tube, IRON, v(0., 0.1, 0.), v(0.32, 0.72, 0.32));
    p.piece(gun, Tube, GOLD, v(0., -0.14, 0.), v(0.38, 0.1, 0.38));
    p.piece(gun, Tube, BRASS, v(0., 0.42, 0.), v(0.4, 0.13, 0.4));
    let muzzle = p.pivot(m, v(0.48, 0.98, 0.69), Joint::Vent);
    p.piece(
        muzzle,
        Ball,
        c | GLOW,
        v(0.48, 0.98, 0.69),
        v(0.24, 0.24, 0.1),
    );
}

/// Golem: muralha andante, com um escudo que só cobre a frente.
pub fn golem(p: &mut Painter, m: At, plate: u32, c: u32) {
    let rock = 0x9a93a0 | ROCK;
    for s in SIDES {
        let leg = p.pivot(m, v(s * 0.4, 0.62, 0.), Joint::Leg(s));
        p.piece(leg, Box, rock, v(s * 0.42, 0.44, 0.), v(0.46, 0.44, 0.5));
        p.piece(leg, Box, IRON, v(s * 0.43, 0.17, 0.06), v(0.6, 0.34, 0.76));
        p.piece(leg, Box, plate, v(s * 0.43, 0.3, 0.38), v(0.4, 0.2, 0.16));
        let arm = p.pivot(m, v(s * 0.88, 1.56, 0.), Joint::Arm(s));
        p.piece(arm, Ball, plate, v(s * 0.9, 1.62, 0.), v(0.78, 0.72, 0.8));
        p.piece(arm, Tube, GOLD, v(s * 0.92, 1.36, 0.), v(0.56, 0.09, 0.56));
        p.piece(arm, Box, rock, v(s * 0.98, 1.08, 0.05), v(0.42, 0.52, 0.44));
        p.piece(arm, Box, IRON, v(s * 1., 0.66, 0.12), v(0.64, 0.52, 0.66));
        p.piece(arm, Box, plate, v(s * 1., 0.66, 0.46), v(0.5, 0.36, 0.06));
    }
    p.piece(m, Skirt, IRON, v(0., 0.86, 0.), v(1.16, 0.4, 0.96));
    p.piece(m, Box, rock, v(0., 1.36, -0.02), v(1.34, 0.86, 0.98));
    p.piece(m, Box, plate, v(0., 1.42, 0.46), v(1.06, 0.7, 0.14));
    p.piece(m, Box, plate, v(0., 1.76, -0.08), v(1.2, 0.2, 0.9));
    for s in SIDES {
        p.piece(m, Point, rock, v(s * 0.36, 2.02, -0.34), v(0.34, 0.5, 0.34));
    }
    let vent = p.pivot(m, v(0., 1.4, 0.55), Joint::Vent);
    p.part(
        vent,
        Box,
        c | GLOW,
        v(0., 1.4, 0.55),
        v(0.24, 0.24, 0.06),
        roll(0.785),
    );
    p.halo(m, c, v(0., 1.4, 0.62), 1.1);
    let head = p.pivot(m, v(0., 1.86, 0.2), Joint::Head);
    p.piece(head, Box, IRON, v(0., 2.02, 0.2), v(0.62, 0.42, 0.5));
    p.piece(head, Box, plate, v(0., 2.2, 0.16), v(0.68, 0.12, 0.56));
    for s in SIDES {
        p.piece(
            head,
            Box,
            c | GLOW,
            v(s * 0.15, 2.01, 0.46),
            v(0.13, 0.08, 0.03),
        );
    }
    // O escudo mostra de onde o golpe não passa.
    let shield = p.group(m, v(0., 1.05, 0.98), Quat::IDENTITY);
    p.piece(shield, Box, IRON, Vec3::ZERO, v(1.7, 1.5, 0.14));
    p.piece(
        shield,
        Box,
        plate | PLATE,
        v(0., 0., 0.05),
        v(1.5, 1.3, 0.12),
    );
    for s in SIDES {
        p.piece(
            shield,
            Box,
            GOLD,
            v(s * 0.62, 0., 0.13),
            v(0.09, 1.34, 0.05),
        );
        p.piece(shield, Box, GOLD, v(0., s * 0.52, 0.13), v(1.3, 0.08, 0.05));
    }
    p.part(
        shield,
        Box,
        c | GLOW,
        v(0., 0., 0.13),
        v(0.3, 0.3, 0.05),
        roll(0.785),
    );
}

/// Vespa mecânica. O corpo já nasce no ar.
pub fn wasp(p: &mut Painter, m: At, plate: u32, c: u32) {
    let body = p.pivot(m, v(0., 0.95, 0.), Joint::Float(0.));
    let at = |y: f32, z: f32| v(0., 0.95 + y, z);
    p.piece(body, Ball, plate, at(0.05, 0.12), v(0.5, 0.46, 0.52));
    p.piece(body, Ball, IRON, at(0.02, 0.44), v(0.42, 0.38, 0.36));
    for s in SIDES {
        p.piece(
            body,
            Ball,
            c | GLOW,
            v(s * 0.13, 1., 0.57),
            v(0.14, 0.18, 0.12),
        );
        p.part(
            body,
            Tube,
            STEEL,
            v(s * 0.1, 1.22, 0.52),
            v(0.035, 0.3, 0.035),
            pitch(0.5) * roll(-s * 0.4),
        );
        for (k, z) in [(0., 0.22), (1., 0.02)] {
            p.part(
                body,
                Tube,
                STEEL,
                v(s * 0.24, 0.72, z),
                v(0.045, 0.34, 0.045),
                roll(s * 0.5) * pitch(0.3 - k * 0.5),
            );
        }
    }
    p.halo(body, c, at(0.05, 0.62), 0.7);
    let tail = p.pivot(body, at(0., -0.1), Joint::Tail(0.));
    for (i, (z, d)) in [(-0.24, 0.42), (-0.48, 0.38), (-0.7, 0.28)]
        .into_iter()
        .enumerate()
    {
        let ink = if i == 1 { GOLD } else { plate };
        p.piece(
            tail,
            Ball,
            ink,
            at(-0.04 * i as f32, z),
            v(d, d * 0.95, 0.32),
        );
    }
    p.part(
        tail,
        Point,
        c | GLOW,
        at(-0.12, -0.96),
        v(0.14, 0.4, 0.14),
        pitch(-FRAC_PI_2),
    );
    for s in SIDES {
        let wing = p.pivot(body, v(s * 0.16, 1.2, 0.05), Joint::Wing(s));
        for (z, len) in [(0.1, 0.92), (-0.2, 0.66)] {
            p.part(
                wing,
                Box,
                0xcfeeff,
                v(s * (0.16 + len * 0.5), 1.22, z),
                v(len, 0.025, 0.26),
                yaw(s * (z * 1.4)),
            );
        }
    }
}

/// Sentinela: lanterna flutuante que cura as outras máquinas.
pub fn sentry(p: &mut Painter, m: At, plate: u32, c: u32) {
    let body = p.pivot(m, v(0., 1.15, 0.), Joint::Float(1.3));
    p.piece(body, Skirt, plate, v(0., 1.5, 0.), v(0.72, 0.34, 0.72));
    p.piece(body, Tube, GOLD, v(0., 1.33, 0.), v(0.76, 0.09, 0.76));
    p.piece(body, Ball, c | GLOW, v(0., 1.08, 0.), v(0.46, 0.52, 0.46));
    p.halo(body, c, v(0., 1.08, 0.), 2.1);
    for i in 0..4 {
        let a = i as f32 * FRAC_PI_2 + 0.785;
        p.piece(
            body,
            Tube,
            IRON,
            v(a.sin() * 0.31, 1.07, a.cos() * 0.31),
            v(0.06, 0.52, 0.06),
        );
    }
    p.piece(body, Tube, GOLD, v(0., 0.8, 0.), v(0.68, 0.09, 0.68));
    p.part(
        body,
        Point,
        plate,
        v(0., 0.56, 0.),
        v(0.5, 0.42, 0.5),
        pitch(PI),
    );
    p.piece(body, Ball, GOLD, v(0., 1.74, 0.), Vec3::splat(0.16));
    // Cruz de reparo: diferencia da lanterna do cenário.
    for (w, h) in [(0.3, 0.1), (0.1, 0.3)] {
        p.piece(body, Box, 0xf2fff8 | GLOW, v(0., 1.08, 0.25), v(w, h, 0.03));
    }
    let ring = p.pivot(body, v(0., 1.08, 0.), Joint::Spin(1.6));
    for i in 0..3 {
        let a = i as f32 * TAU / 3.;
        p.part(
            ring,
            Box,
            GOLD,
            v(a.sin() * 0.72, 1.08, a.cos() * 0.72),
            v(0.34, 0.12, 0.05),
            yaw(a),
        );
    }
}

/// Boneco do pátio de treino.
pub fn dummy(p: &mut Painter, m: At) {
    let straw = 0xe2bd72;
    for a in [0., FRAC_PI_2] {
        p.part(
            m,
            Box,
            PLANK | 0xa8713f,
            v(0., 0.1, 0.),
            v(1.05, 0.16, 0.2),
            yaw(a),
        );
    }
    p.piece(
        m,
        Tube,
        PLANK | 0x9a6538,
        v(0., 0.6, 0.),
        v(0.16, 1.1, 0.16),
    );
    p.piece(m, Pill, straw, v(0., 1.05, 0.), v(1.2, 0.86, 1.06));
    p.piece(m, Tube, 0xb5432f, v(0., 0.92, 0.), v(0.66, 0.08, 0.6));
    p.part(
        m,
        Tube,
        PLANK | 0x9a6538,
        v(0., 1.22, 0.),
        v(0.13, 1.4, 0.13),
        roll(FRAC_PI_2),
    );
    for s in SIDES {
        p.part(
            m,
            Point,
            straw,
            v(s * 0.78, 1.22, 0.),
            v(0.26, 0.3, 0.26),
            roll(s * FRAC_PI_2),
        );
        p.piece(m, Box, 0x3a2a2c, v(s * 0.13, 1.72, 0.29), v(0.1, 0.1, 0.03));
    }
    p.piece(m, Ball, straw, v(0., 1.7, 0.), v(0.6, 0.6, 0.58));
    p.part(
        m,
        Tube,
        0xd8432b,
        v(0., 1.06, 0.29),
        v(0.44, 0.04, 0.44),
        pitch(FRAC_PI_2),
    );
    p.part(
        m,
        Tube,
        0xfff0d0,
        v(0., 1.06, 0.31),
        v(0.26, 0.04, 0.26),
        pitch(FRAC_PI_2),
    );
}

/// Bragão: colosso de basalto com musgo e um coração de cristal.
pub fn bragao(p: &mut Painter, m: At) {
    let rock = 0x8f8a86 | BASALT;
    let dark = 0x6a6468 | BASALT;
    let moss = 0x7fae4e | LEAF;
    let c = 0xb4e85a;
    for s in SIDES {
        let leg = p.pivot(m, v(s * 0.82, 1.1, 0.), Joint::Leg(s));
        p.piece(leg, Box, dark, v(s * 0.86, 0.8, 0.), v(0.8, 0.8, 0.86));
        p.piece(leg, Box, rock, v(s * 0.88, 0.32, 0.1), v(1.06, 0.64, 1.3));
        p.piece(leg, Box, moss, v(s * 0.88, 0.66, 0.02), v(0.94, 0.1, 0.96));
        for k in -1..=1 {
            p.piece(
                leg,
                Box,
                dark,
                v(s * 0.88 + k as f32 * 0.32, 0.17, 0.78),
                v(0.26, 0.32, 0.3),
            );
        }
        let arm = p.pivot(m, v(s * 1.62, 2.72, 0.), Joint::Arm(s));
        p.piece(arm, Box, rock, v(s * 1.78, 2.86, 0.), v(1.1, 1., 1.16));
        p.piece(arm, Box, moss, v(s * 1.78, 3.4, -0.06), v(1., 0.16, 1.04));
        p.piece(arm, Box, dark, v(s * 1.92, 2.06, 0.08), v(0.66, 0.9, 0.7));
        p.piece(
            arm,
            Tube,
            c | GLOW,
            v(s * 1.92, 1.66, 0.12),
            v(0.8, 0.09, 0.84),
        );
        p.piece(arm, Box, rock, v(s * 1.96, 1.1, 0.2), v(1.12, 1.02, 1.14));
        for k in 0..3 {
            p.piece(
                arm,
                Box,
                dark,
                v(s * 1.96 + (k - 1) as f32 * 0.35, 0.62, 0.62),
                v(0.29, 0.34, 0.42),
            );
        }
        p.part(
            arm,
            Point,
            c | GLOW,
            v(s * 2.2, 3.62, -0.2),
            v(0.34, 0.8, 0.34),
            roll(-s * 0.4),
        );
        p.part(
            arm,
            Point,
            c | GLOW,
            v(s * 1.86, 3.66, -0.34),
            v(0.26, 0.6, 0.26),
            roll(-s * 0.1),
        );
    }
    p.piece(m, Box, dark, v(0., 1.42, 0.), v(1.7, 0.6, 1.2));
    p.piece(m, Box, rock, v(0., 2.34, -0.04), v(2.5, 1.4, 1.56));
    p.piece(m, Box, dark, v(0., 3.12, -0.16), v(2.1, 0.42, 1.34));
    p.piece(m, Box, moss, v(0., 3.36, -0.2), v(1.9, 0.14, 1.2));
    // Fendas luminosas e o coração, que se abre quando ele cansa.
    for (x, y, h, a) in [
        (-0.72, 2.5, 0.7, 0.3),
        (0.78, 2.16, 0.62, -0.4),
        (0.5, 2.8, 0.4, 0.9),
    ] {
        p.part(m, Box, c | GLOW, v(x, y, 0.75), v(0.07, h, 0.05), roll(a));
    }
    let heart = p.pivot(m, v(0., 2.3, 0.78), Joint::Vent);
    p.part(
        heart,
        Box,
        c | GLOW,
        v(0., 2.3, 0.78),
        v(0.46, 0.46, 0.18),
        roll(0.785),
    );
    p.halo(m, c, v(0., 2.3, 0.95), 2.4);
    let head = p.pivot(m, v(0., 3.2, 0.42), Joint::Head);
    p.piece(head, Box, rock, v(0., 3.5, 0.5), v(1.06, 0.8, 0.9));
    p.piece(head, Box, dark, v(0., 3.86, 0.44), v(1.16, 0.22, 1.));
    p.piece(head, Box, moss, v(0., 4., 0.36), v(0.9, 0.14, 0.76));
    for s in SIDES {
        p.piece(
            head,
            Box,
            0xfff0a0 | GLOW,
            v(s * 0.25, 3.54, 0.96),
            v(0.2, 0.13, 0.04),
        );
        p.part(
            head,
            Point,
            dark,
            v(s * 0.52, 4.14, 0.3),
            v(0.3, 0.66, 0.3),
            roll(-s * 0.5),
        );
    }
    let jaw = p.pivot(head, v(0., 3.26, 0.4), Joint::Jaw);
    p.piece(jaw, Box, dark, v(0., 3.16, 0.56), v(0.86, 0.28, 0.8));
    // Um broto teimoso na cabeça: ele esperou muito tempo.
    p.piece(head, Tube, 0x6b8f3a, v(0.2, 4.2, 0.4), v(0.05, 0.34, 0.05));
    for s in SIDES {
        p.part(
            head,
            Ball,
            0x9ad85a,
            v(0.2 + s * 0.13, 4.4, 0.4),
            v(0.26, 0.09, 0.15),
            roll(s * 0.5),
        );
    }
}

/// Placa de pedra solta de Bragão. São três, à frente e nos ombros.
pub fn slab(p: &mut Painter, m: At, index: usize) {
    let rock = 0xb0a89c | ROCK;
    let (at, size) = [
        (v(0., 2.28, 1.02), v(1.9, 1.5, 0.34)),
        (v(-1.86, 3.5, 0.1), v(1.4, 0.44, 1.5)),
        (v(1.86, 3.5, 0.1), v(1.4, 0.44, 1.5)),
    ][index % 3];
    p.piece(m, Box, rock, at, size);
    let front = at + Vec3::Z * (size.z * 0.5 + 0.02);
    for s in SIDES {
        p.piece(
            m,
            Box,
            IRON,
            front + Vec3::X * s * size.x * 0.36,
            v(0.14, size.y * 0.7, 0.06),
        );
        p.piece(
            m,
            Ball,
            GOLD,
            front + v(s * size.x * 0.36, size.y * 0.22, 0.04),
            Vec3::splat(0.13),
        );
    }
}

/// Aurélia: metade forja, metade grimório. Flutua com quatro cristais em órbita.
pub fn aurelia(p: &mut Painter, root: At) {
    let m = p.pivot(root, v(0., 1.6, 0.), Joint::Float(0.4));
    let m = p.nest(m, v(0., 0.35, 0.), Quat::IDENTITY, Vec3::splat(1.55));
    let (robe, trim, dark) = (0xf1e6d2, GOLD, 0x54406e);
    let skin = 0xd9a06c;
    let hair = 0xefe4ff;
    p.piece(m, Skirt, robe, v(0., 0.66, 0.), v(0.98, 0.98, 0.8));
    p.piece(m, Skirt, trim, v(0., 0.24, 0.), v(1.1, 0.13, 0.9));
    p.piece(m, Skirt, dark, v(0., 0.12, 0.), v(0.94, 0.2, 0.76));
    p.piece(m, Tube, trim, v(0., 0.86, 0.), v(0.72, 0.1, 0.6));
    p.piece(m, Pill, robe, v(0., 1.02, 0.), v(1.12, 0.68, 0.94));
    p.part(
        m,
        Box,
        dark,
        v(0., 0.6, 0.38),
        v(0.2, 0.7, 0.05),
        pitch(-0.14),
    );
    // Metade Ordem, metade Conclave, na mesma roupa.
    p.part(
        m,
        Box,
        0x2aa7c0,
        v(-0.2, 0.55, 0.4),
        v(0.09, 0.62, 0.05),
        pitch(-0.14) * roll(-0.06),
    );
    p.part(
        m,
        Box,
        0xc05fd0,
        v(0.2, 0.55, 0.4),
        v(0.09, 0.62, 0.05),
        pitch(-0.14) * roll(0.06),
    );
    p.gem(m, 0xffffff, v(0., 1.12, 0.36), 0.15);
    let cloak = p.pivot(m, v(0., 1.2, -0.2), Joint::Cloak);
    p.part(
        cloak,
        Skirt,
        dark,
        v(0., 0.72, -0.34),
        v(1.24, 1.16, 0.4),
        pitch(0.3),
    );
    p.part(
        cloak,
        Skirt,
        trim,
        v(0., 0.24, -0.5),
        v(1.3, 0.1, 0.44),
        pitch(0.3),
    );
    for s in SIDES {
        let arm = p.pivot(m, v(s * 0.4, 1.08, 0.), Joint::Arm(s));
        p.piece(arm, Ball, trim, v(s * 0.42, 1.08, 0.), v(0.36, 0.34, 0.4));
        p.part(
            arm,
            Pill,
            robe,
            v(s * 0.5, 0.9, 0.08),
            v(0.42, 0.46, 0.42),
            roll(s * 0.4),
        );
        if s < 0. {
            // Manopla de forja.
            p.piece(arm, Tube, IRON, v(-0.57, 0.8, 0.18), v(0.32, 0.22, 0.32));
            p.piece(arm, Ball, BRASS, v(-0.58, 0.7, 0.22), Vec3::splat(0.34));
            p.halo(arm, ORANGE, v(-0.58, 0.7, 0.36), 0.7);
        } else {
            p.piece(arm, Ball, skin, v(0.57, 0.76, 0.2), Vec3::splat(0.22));
            p.piece(
                arm,
                Orb,
                0xd08cff | GLOW,
                v(0.6, 0.94, 0.32),
                Vec3::splat(0.17),
            );
            p.halo(arm, 0xc77dff, v(0.6, 0.94, 0.34), 0.9);
        }
    }
    let head = p.pivot(m, v(0., 1.24, 0.), Joint::Head);
    models::face(p, head, skin, 0x5a2f7a, 0x8c3a3a);
    p.piece(
        head,
        Ball,
        0xcbb8e8,
        v(0., 1.74, -0.14),
        v(1.16, 1.12, 1.02),
    );
    p.piece(head, Ball, hair, v(0., 1.94, -0.06), v(1.22, 0.8, 1.12));
    for s in SIDES {
        p.part(
            head,
            Pill,
            hair,
            v(s * 0.54, 1.5, 0.08),
            v(0.5, 1.3, 0.6),
            roll(s * 0.1),
        );
        let lock = p.pivot(head, v(s * 0.3, 1.7, -0.4), Joint::Tuft(s));
        p.part(
            lock,
            Pill,
            0xdccbf4,
            v(s * 0.3, 1.1, -0.5),
            v(0.76, 1.7, 0.6),
            roll(s * 0.1) * pitch(0.12),
        );
    }
    // Coroa prismática: abre quando o escudo cai.
    let crown = p.pivot(head, v(0., 2.22, 0.), Joint::Crown);
    p.piece(head, Tube, trim, v(0., 2.2, 0.), v(0.86, 0.12, 0.8));
    for (i, c) in PRISM.into_iter().enumerate() {
        let a = (i as f32 - 1.5) * 0.62;
        p.part(
            crown,
            Point,
            c | GLOW,
            v(
                a.sin() * 0.42,
                2.46 + 0.08 * (1.5 - (i as f32 - 1.5).abs()),
                a.cos() * 0.38,
            ),
            v(0.2, 0.48, 0.2),
            roll(-a * 0.25),
        );
    }
    let ring = p.pivot(m, v(0., 1., 0.), Joint::Spin(0.8));
    for (i, c) in PRISM.into_iter().enumerate() {
        let a = i as f32 * FRAC_PI_2;
        p.gem(ring, c, v(a.sin() * 1.2, 1., a.cos() * 1.2), 0.3);
    }
}

/// Fogo, Água, Terra e Ar.
pub const PRISM: [u32; 4] = [0xff6a35, 0x4aa8ff, 0x8fd850, 0xd9fff4];
