//! Heróis, autômatos e peças de construção. A frente local é +Z.
use super::{
    art::{Joint, Shape::*, *},
    surfaces::*,
};
use crate::game::{constructs::grid::BlockKind, heroes::HeroId};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

/// O martelo do Rudeus, com o cabo ao longo do osso da mão. Uma unidade é a altura
/// dele.
pub fn rudeus_hammer(p: &mut Painter, g: At) {
    p.piece(g, Tube, 0x7a4630, v(0., 0.1, 0.), v(0.036, 0.52, 0.036));
    p.piece(g, Tube, GOLD, v(0., -0.15, 0.), v(0.05, 0.03, 0.05));
    p.piece(g, Tube, 0x4a2c3a, v(0., -0.03, 0.), v(0.044, 0.13, 0.044));
    let head = p.group(g, v(0., 0.37, 0.), Quat::IDENTITY);
    p.piece(head, Box, 0x8ba6b5, Vec3::ZERO, v(0.13, 0.14, 0.2));
    for s in [-1., 1.] {
        p.piece(
            head,
            Box,
            0x55708c,
            v(0., 0., s * 0.12),
            v(0.16, 0.17, 0.07),
        );
        p.piece(head, Box, GOLD, v(0., 0., s * 0.076), v(0.146, 0.156, 0.02));
    }
    p.piece(
        head,
        Orb,
        0x54e6ff | GLOW,
        v(0.07, 0., 0.),
        Vec3::splat(0.06),
    );
    p.piece(
        head,
        Orb,
        0x54e6ff | GLOW,
        v(-0.07, 0., 0.),
        Vec3::splat(0.06),
    );
}

pub fn hero(p: &mut Painter, root: impl Into<At>, id: HeroId) {
    let root: At = root.into();
    let mine = id == HeroId::Mine;
    let (hair, light, shadow, coat, trim) = if mine {
        (0xff6aa6, 0xff9cc8, 0xc93a77, 0x5a3aa3, 0xa66ce4)
    } else {
        (0xffc845, 0xffe27a, 0xc77a25, 0x1b7290, 0x35bcc2)
    };
    let skin = 0xffc79a;
    let leather = 0x6b3f4a;
    for side in [-1., 1.] {
        let leg = p.pivot(root, v(side * 0.17, 0.51, 0.), Joint::Leg(side));
        let x = side * 0.17;
        p.piece(leg, Tube, DARK, v(x, 0.35, 0.), v(0.22, 0.36, 0.23));
        p.piece(leg, Box, leather, v(x, 0.15, 0.05), v(0.27, 0.24, 0.39));
        p.piece(leg, Box, DARK, v(x, 0.04, 0.05), v(0.29, 0.08, 0.42));
        p.piece(leg, Tube, GOLD, v(x, 0.27, 0.), v(0.29, 0.06, 0.3));
    }
    // Túnica com barra e cinto.
    p.piece(root, Skirt, coat, v(0., 0.77, 0.), v(0.85, 0.78, 0.66));
    p.piece(root, Skirt, trim, v(0., 0.42, 0.), v(0.89, 0.13, 0.71));
    p.piece(root, Tube, leather, v(0., 0.73, 0.), v(0.76, 0.13, 0.62));
    p.piece(root, Box, GOLD, v(0., 0.73, 0.32), v(0.17, 0.15, 0.07));
    p.piece(root, Pill, coat, v(0., 0.95, 0.), v(1.16, 0.62, 0.98));
    if mine {
        p.part(
            root,
            Box,
            trim,
            v(0., 0.62, 0.34),
            v(0.16, 0.34, 0.05),
            pitch(-0.18),
        );
        p.part(
            root,
            Box,
            PINK | GLOW,
            v(0., 0.52, 0.375),
            v(0.07, 0.07, 0.03),
            roll(0.785),
        );
    } else {
        for side in [-1., 1.] {
            p.piece(
                root,
                Box,
                leather,
                v(side * 0.3, 0.68, 0.17),
                v(0.14, 0.18, 0.13),
            );
            p.piece(
                root,
                Box,
                GOLD,
                v(side * 0.3, 0.74, 0.24),
                v(0.06, 0.05, 0.03),
            );
        }
        p.part(
            root,
            Box,
            leather,
            v(0., 0.95, 0.31),
            v(0.1, 0.62, 0.05),
            roll(0.72),
        );
    }
    let cloak = p.pivot(root, v(0., 1.12, -0.21), Joint::Cloak);
    p.part(
        cloak,
        Skirt,
        coat,
        v(0., 0.8, -0.28),
        v(1., 0.94, 0.39),
        pitch(0.32),
    );
    p.part(
        cloak,
        Skirt,
        trim,
        v(0., 0.44, -0.405),
        v(1.03, 0.12, 0.42),
        pitch(0.32),
    );
    for s in [-1., 1.] {
        p.part(
            cloak,
            Box,
            trim,
            v(s * 0.198, 0.78, -0.47),
            v(0.05, 0.62, 0.05),
            pitch(0.32) * roll(s * 0.22),
        );
    }
    p.part(
        cloak,
        Box,
        GOLD,
        v(0., 0.76, -0.51),
        v(0.23, 0.23, 0.05),
        pitch(0.32) * roll(0.785),
    );
    p.part(
        cloak,
        Box,
        if mine { PINK } else { AQUA } | GLOW,
        v(0., 0.76, -0.55),
        v(0.12, 0.12, 0.05),
        pitch(0.32) * roll(0.785),
    );
    p.piece(
        root,
        Tube,
        if mine { trim } else { 0xd8432b },
        v(0., 1.13, 0.),
        v(0.84, 0.2, 0.7),
    );
    if !mine {
        let tail = p.pivot(root, v(0.2, 1.12, -0.32), Joint::Tuft(1.));
        p.part(
            tail,
            Box,
            0xd8432b,
            v(0.26, 0.94, -0.44),
            v(0.17, 0.42, 0.06),
            pitch(0.35) * roll(0.25),
        );
        p.part(
            tail,
            Box,
            0xb5331f,
            v(0.1, 0.98, -0.43),
            v(0.14, 0.34, 0.05),
            pitch(0.3) * roll(-0.1),
        );
    }
    p.gem(
        root,
        if mine { AQUA } else { ORANGE },
        v(0., 1.09, 0.37),
        0.12,
    );
    let mut arms = [root; 2];
    for (index, side) in [-1., 1.].into_iter().enumerate() {
        let arm = p.pivot(root, v(side * 0.41, 1.02, 0.), Joint::Arm(side));
        arms[index] = arm;
        p.piece(
            arm,
            Ball,
            if mine { trim } else { BRASS },
            v(side * 0.41, 1.01, 0.),
            v(0.36, 0.38, 0.42),
        );
        if !mine {
            p.piece(
                arm,
                Tube,
                GOLD,
                v(side * 0.42, 0.92, 0.),
                v(0.33, 0.06, 0.38),
            );
        }
        p.part(
            arm,
            Pill,
            coat,
            v(side * 0.47, 0.87, 0.06),
            v(0.44, 0.42, 0.44),
            roll(side * 0.37),
        );
        p.piece(
            arm,
            Tube,
            if mine { GOLD } else { leather },
            v(side * 0.51, 0.86, 0.15),
            v(0.25, 0.09, 0.25),
        );
        p.piece(
            arm,
            Ball,
            if mine { skin } else { leather },
            v(side * 0.52, 0.79, 0.2),
            Vec3::splat(0.24),
        );
    }
    let head = p.pivot(root, v(0., 1.22, 0.), Joint::Head);
    face(p, head, skin, 0x3b2433, 0x9c4346);
    // Cabelo em tufos de três tons. A silhueta separa a dupla de longe.
    p.piece(head, Ball, shadow, v(0., 1.74, -0.13), v(1.18, 1.12, 1.04));
    p.piece(head, Ball, hair, v(0., 1.95, -0.05), v(1.24, 0.84, 1.14));
    for side in [-1., 1.] {
        p.part(
            head,
            Ball,
            hair,
            v(side * 0.5, 1.78, 0.2),
            v(0.28, 0.66, 0.42),
            roll(side * 0.14),
        );
    }
    if mine {
        for side in [-1., 1.] {
            let lock = p.pivot(head, v(side * 0.5, 1.95, -0.2), Joint::Tuft(side));
            p.part(
                lock,
                Pill,
                hair,
                v(side * 0.58, 1.38, -0.24),
                v(0.86, 1.32, 0.92),
                roll(side * 0.16),
            );
            p.part(
                lock,
                Pill,
                light,
                v(side * 0.63, 1.42, -0.1),
                v(0.4, 1., 0.4),
                roll(side * 0.16),
            );
            p.piece(
                lock,
                Tube,
                GOLD,
                v(side * 0.55, 1.78, -0.23),
                v(0.36, 0.09, 0.36),
            );
            p.piece(
                head,
                Ball,
                light,
                v(side * 0.5, 2.14, -0.1),
                v(0.46, 0.44, 0.46),
            );
            p.gem(head, AQUA, v(side * 0.56, 1.88, 0.34), 0.13);
        }
        for (i, c) in [(-1., hair), (0., light), (1., hair)] {
            p.part(
                head,
                Ball,
                c,
                v(i * 0.25, 1.98, 0.38),
                v(0.38, 0.52, 0.3),
                roll(-0.5 + i * 0.1),
            );
        }
    } else {
        for (x, y, z, a, b, s) in [
            (-0.42, 2.18, 0.05, 0.75, 0., 0.62),
            (0.42, 2.2, 0.02, -0.75, 0., 0.62),
            (0.08, 2.4, -0.02, -0.12, 0.1, 0.66),
            (-0.2, 2.32, -0.28, 0.35, -0.5, 0.58),
            (0.26, 2.26, -0.32, -0.42, -0.55, 0.56),
            (0., 2.02, -0.6, 0., -1.2, 0.6),
        ] {
            p.part(
                head,
                Point,
                if x == 0.08 { light } else { hair },
                v(x, y, z),
                v(0.5, s, 0.5),
                roll(a) * pitch(b),
            );
        }
        for i in -1..=1 {
            p.part(
                head,
                Point,
                if i == 0 { light } else { hair },
                v(i as f32 * 0.26, 1.85, 0.46),
                v(0.28, 0.42, 0.2),
                pitch(PI - 0.35) * roll(i as f32 * 0.2),
            );
        }
        p.piece(head, Tube, leather, v(0., 1.98, -0.04), v(1.26, 0.1, 1.17));
        for side in [-1., 1.] {
            let x = side * 0.25;
            p.part(
                head,
                Tube,
                BRASS,
                v(x, 2.03, 0.49),
                v(0.4, 0.15, 0.4),
                pitch(FRAC_PI_2 - 0.1),
            );
            p.part(
                head,
                Tube,
                GOLD,
                v(x, 2.035, 0.55),
                v(0.36, 0.06, 0.36),
                pitch(FRAC_PI_2 - 0.1),
            );
            p.part(
                head,
                Tube,
                0x1f7f9c,
                v(x, 2.04, 0.575),
                v(0.28, 0.05, 0.28),
                pitch(FRAC_PI_2 - 0.1),
            );
            p.part(
                head,
                Box,
                AQUA | GLOW,
                v(x - 0.04, 2.08, 0.605),
                v(0.05, 0.12, 0.02),
                roll(-0.55),
            );
        }
        p.piece(head, Box, BRASS, v(0., 2.03, 0.5), v(0.14, 0.08, 0.1));
    }
    if mine {
        let wrist = p.pivot(arms[1], v(0.52, 0.805, 0.2), Joint::Staff);
        let wand = p.group(wrist, v(0.57, 0.94, 0.27), roll(-0.25));
        p.piece(wand, Tube, 0x8a5a34, Vec3::ZERO, v(0.075, 1.72, 0.075));
        for y in [-0.5, 0.1, 0.78] {
            p.piece(wand, Tube, GOLD, v(0., y, 0.), v(0.11, 0.07, 0.11));
        }
        for side in [-1., 1.] {
            p.part(
                wand,
                Wedge,
                GOLD,
                v(side * 0.17, 1.02, 0.),
                v(0.12, 0.46, 0.07),
                roll(side * 0.42),
            );
        }
        p.gem(wand, AQUA, v(0., 1.1, 0.), 0.23);
        // Grimório preso ao braço esquerdo.
        let book = p.group(arms[0], v(-0.52, 0.79, 0.34), yaw(0.25) * roll(-0.25));
        p.piece(book, Box, 0xaa436a, Vec3::ZERO, v(0.42, 0.52, 0.15));
        p.piece(book, Box, 0xfff0d0, v(0.02, 0., 0.), v(0.4, 0.46, 0.1));
        p.part(
            book,
            Box,
            GOLD,
            v(0., 0., 0.08),
            v(0.17, 0.17, 0.03),
            roll(0.785),
        );
        p.piece(book, Box, AQUA | GLOW, v(0., 0., 0.1), v(0.07, 0.07, 0.03));
    } else {
        let wrist = p.pivot(arms[0], v(-0.52, 0.805, 0.2), Joint::Hammer);
        let hammer = p.group(wrist, v(-0.56, 0.82, 0.3), roll(0.38));
        p.piece(hammer, Tube, 0x8a5a34, Vec3::ZERO, v(0.1, 1.26, 0.1));
        p.piece(hammer, Tube, GOLD, v(0., -0.56, 0.), v(0.15, 0.12, 0.15));
        p.piece(hammer, Box, IRON, v(0., 0.6, 0.), v(0.72, 0.42, 0.42));
        for side in [-1., 1.] {
            p.piece(
                hammer,
                Box,
                GOLD,
                v(side * 0.25, 0.6, 0.),
                v(0.09, 0.47, 0.47),
            );
            p.piece(
                hammer,
                Box,
                STEEL,
                v(side * 0.4, 0.6, 0.),
                v(0.09, 0.38, 0.38),
            );
        }
        p.part(
            hammer,
            Box,
            AQUA | GLOW,
            v(0., 0.6, 0.22),
            v(0.14, 0.14, 0.03),
            roll(0.785),
        );
        let wrist = p.pivot(arms[1], v(0.52, 0.805, 0.2), Joint::Shield);
        let shield = p.group(wrist, v(0.53, 0.84, 0.34), yaw(0.38));
        for (z, c, d) in [(0., GOLD, 0.92), (0.07, IRON, 0.8), (0.12, BRASS, 0.4)] {
            p.part(
                shield,
                Tube,
                c,
                v(0., 0., z),
                v(d, 0.1, d),
                pitch(FRAC_PI_2),
            );
        }
        for k in 0..6 {
            let a = k as f32 * PI / 3.;
            p.piece(
                shield,
                Ball,
                GOLD,
                v(a.cos() * 0.32, a.sin() * 0.32, 0.12),
                Vec3::splat(0.07),
            );
        }
        p.gem(shield, AQUA, v(0., 0., 0.196), 0.17);
    }
}

/// Rosto comum aos moradores e heróis. A cabeça tem centro em y = 1,62.
pub fn face(p: &mut Painter, head: impl Into<At>, skin: u32, eye: u32, mouth: u32) {
    let head: At = head.into();
    p.piece(head, Ball, skin, v(0., 1.61, 0.06), v(1.1, 1.02, 0.98));
    for side in [-1., 1.] {
        p.piece(
            head,
            Ball,
            skin,
            v(side * 0.53, 1.52, 0.02),
            v(0.17, 0.24, 0.13),
        );
        p.piece(
            head,
            Ball,
            eye,
            v(side * 0.205, 1.57, 0.505),
            v(0.115, 0.2, 0.07),
        );
        p.piece(
            head,
            Ball,
            0xffffff,
            v(side * 0.205 + 0.025, 1.62, 0.54),
            Vec3::splat(0.045),
        );
        p.part(
            head,
            Box,
            eye,
            v(side * 0.21, 1.735, 0.5),
            v(0.16, 0.035, 0.04),
            roll(side * 0.12),
        );
        p.piece(
            head,
            Ball,
            0xf59a86,
            v(side * 0.32, 1.47, 0.44),
            v(0.14, 0.06, 0.05),
        );
    }
    p.piece(head, Box, mouth, v(0., 1.41, 0.525), v(0.1, 0.024, 0.03));
}

/// Chefe do prólogo, com duas chaminés e a caldeira que se abre.
pub fn caldeira(p: &mut Painter, m: At) {
    let (plate, eye) = (0xc4522f, 0xff3d16);
    for s in [-1., 1.] {
        let foot = p.pivot(m, v(s * 0.27, 0.46, 0.), Joint::Leg(s));
        p.piece(foot, Tube, STEEL, v(s * 0.27, 0.38, 0.), v(0.2, 0.3, 0.2));
        p.piece(foot, Box, IRON, v(s * 0.27, 0.18, 0.04), v(0.38, 0.34, 0.6));
        p.piece(
            foot,
            Box,
            BRASS,
            v(s * 0.27, 0.11, 0.34),
            v(0.4, 0.14, 0.12),
        );
        let arm = p.pivot(m, v(s * 0.57, 0.97, 0.), Joint::Arm(s));
        p.piece(arm, Ball, plate, v(s * 0.58, 1., 0.), v(0.46, 0.5, 0.52));
        p.piece(arm, Tube, GOLD, v(s * 0.58, 0.88, 0.), v(0.42, 0.07, 0.48));
        p.piece(arm, Tube, STEEL, v(s * 0.61, 0.74, 0.), v(0.22, 0.42, 0.22));
        p.piece(arm, Tube, IRON, v(s * 0.63, 0.46, 0.1), v(0.44, 0.42, 0.46));
        p.piece(arm, Tube, BRASS, v(s * 0.63, 0.53, 0.1), v(0.48, 0.1, 0.5));
        for k in -1..=1 {
            p.piece(
                arm,
                Box,
                STEEL,
                v(s * 0.63 + k as f32 * 0.12, 0.24, 0.2),
                v(0.09, 0.16, 0.16),
            );
        }
        let pipe = p.group(m, v(s * 0.5, 1.49, -0.25), roll(-s * 0.24));
        p.piece(pipe, Tube, DARK, Vec3::ZERO, v(0.34, 1.1, 0.34));
        p.piece(
            pipe,
            Tube,
            GLOW | ORANGE,
            v(0., 0.55, 0.),
            v(0.3, 0.08, 0.3),
        );
        p.piece(pipe, Tube, GOLD, v(0., 0.45, 0.), v(0.42, 0.14, 0.42));
        p.halo(pipe, ORANGE, v(0., 0.62, 0.), 0.8);
    }
    p.piece(m, Tube, plate, v(0., 0.88, 0.), v(1.05, 0.84, 1.));
    for h in [0.5, 1.24] {
        p.piece(m, Tube, IRON, v(0., h, 0.), v(1.12, 0.13, 1.07));
    }
    for k in 0..8 {
        let a = k as f32 * PI / 4. + 0.39;
        p.piece(
            m,
            Ball,
            GOLD,
            v(a.sin() * 0.53, 1.24, a.cos() * 0.51),
            Vec3::splat(0.09),
        );
    }
    p.piece(m, Ball, STEEL, v(0., 1.36, 0.), v(0.88, 0.72, 0.84));
    p.piece(m, Box, DARK, v(0., 1.4, 0.33), v(0.72, 0.24, 0.22));
    p.piece(m, Box, eye | GLOW, v(0., 1.4, 0.447), v(0.5, 0.08, 0.05));
    p.halo(m, eye, v(0., 1.4, 0.52), 0.9);
    p.part(
        m,
        Tube,
        GOLD,
        v(0., 0.88, 0.47),
        v(0.58, 0.14, 0.58),
        pitch(FRAC_PI_2),
    );
    p.piece(m, Box, STEEL, v(0., 1.76, -0.1), v(0.1, 0.24, 0.42));
    let vent = p.pivot(m, v(0., 0.88, 0.55), Joint::Vent);
    p.piece(
        vent,
        Ball,
        GLOW | ORANGE,
        v(0., 0.88, 0.55),
        v(0.42, 0.42, 0.14),
    );
}

pub fn block(p: &mut Painter, root: impl Into<At>, kind: BlockKind) {
    use BlockKind::*;
    let root: At = root.into();
    p.piece(root, Box, IRON, v(0., -0.36, 0.), v(0.89, 0.16, 0.89));
    match kind {
        CrystalPrism => {
            p.piece(root, Tube, GOLD, v(0., -0.24, 0.), v(0.69, 0.14, 0.69));
            p.gem(root, AQUA, v(0., 0.18, 0.), 0.48);
        }
        MiniBallista => {
            p.piece(root, Tube, BRASS, v(0., -0.07, 0.), v(0.48, 0.54, 0.48));
            p.piece(root, Box, 0x8a5a34, v(0., 0.21, 0.), v(0.24, 0.2, 1.12));
            p.piece(root, Box, IRON, v(0., 0.33, 0.), v(0.11, 0.11, 1.27));
            p.piece(root, Point, STEEL, v(0., 0.33, -0.66), v(0.2, 0.2, 0.2));
            for s in [-1., 1.] {
                p.part(
                    root,
                    Box,
                    BRASS,
                    v(s * 0.32, 0.21, -0.22),
                    v(0.72, 0.16, 0.12),
                    yaw(-s * 0.46),
                );
                p.piece(
                    root,
                    Tube,
                    GOLD,
                    v(s * 0.6, 0.21, -0.08),
                    v(0.12, 0.24, 0.12),
                );
            }
        }
        HealingVaporizer => {
            p.piece(root, Tube, 0x25d794 | GLOW, Vec3::ZERO, v(0.55, 0.64, 0.55));
            for h in [-0.22, 0., 0.22, 0.35] {
                p.piece(root, Tube, GOLD, v(0., h, 0.), v(0.72, 0.076, 0.72));
            }
            p.halo(root, 0x25d794, v(0., 0.2, 0.), 1.6);
        }
        Mortar => {
            p.piece(root, Tube, IRON, v(0., -0.12, 0.), v(0.82, 0.4, 0.82));
            p.piece(root, Tube, GOLD, v(0., 0.06, 0.), v(0.86, 0.08, 0.86));
            let barrel = p.group(root, v(0., 0.24, 0.), pitch(-0.55));
            p.piece(barrel, Tube, BRASS, v(0., 0.12, 0.), v(0.56, 0.78, 0.56));
            p.piece(barrel, Tube, IRON, v(0., 0.48, 0.), v(0.68, 0.14, 0.68));
            p.piece(
                barrel,
                Tube,
                GLOW | ORANGE,
                v(0., 0.56, 0.),
                v(0.4, 0.04, 0.4),
            );
            for s in [-1., 1.] {
                p.piece(root, Box, STEEL, v(s * 0.38, 0.2, 0.), v(0.12, 0.5, 0.34));
                p.piece(root, Ball, GOLD, v(s * 0.45, 0.32, 0.), Vec3::splat(0.14));
            }
        }
        FieldShield => {
            p.piece(root, Skirt, IRON, v(0., -0.1, 0.), v(0.8, 0.42, 0.8));
            p.piece(root, Tube, GOLD, v(0., 0.12, 0.), v(0.6, 0.07, 0.6));
            for i in 0..3 {
                let a = i as f32 * PI * 2. / 3.;
                let arm = p.group(root, Vec3::ZERO, yaw(a));
                p.part(
                    arm,
                    Box,
                    BRASS,
                    v(0., 0.24, 0.34),
                    v(0.1, 0.5, 0.09),
                    pitch(0.35),
                );
            }
            p.piece(
                root,
                Ball,
                0x6fe9ff | GLOW,
                v(0., 0.32, 0.),
                Vec3::splat(0.36),
            );
            p.piece(
                root,
                Ball,
                0x6fe9ff | GLOW | GLASS,
                v(0., 0.32, 0.),
                Vec3::splat(0.66),
            );
            p.halo(root, 0x6fe9ff, v(0., 0.32, 0.), 1.7);
        }
        Coil => {
            p.piece(root, Tube, IRON, v(0., -0.14, 0.), v(0.74, 0.32, 0.74));
            p.piece(root, Tube, BRASS, v(0., 0.14, 0.), v(0.26, 0.7, 0.26));
            for (h, d) in [(0.02, 0.66), (0.16, 0.6), (0.3, 0.52), (0.42, 0.44)] {
                p.piece(root, Tube, 0xd98a4a, v(0., h, 0.), v(d, 0.08, d));
            }
            p.piece(
                root,
                Ball,
                0xdff6ff | GLOW,
                v(0., 0.56, 0.),
                Vec3::splat(0.26),
            );
            p.halo(root, 0xbfe9ff, v(0., 0.56, 0.), 1.2);
        }
        Core | IronBlock | ArcaneSteel => {
            p.piece(
                root,
                Box,
                match kind {
                    Core => BRASS,
                    ArcaneSteel => 0x5a5f9c,
                    _ => STEEL,
                } | PLATE,
                Vec3::ZERO,
                Vec3::splat(0.846),
            );
            for a in [0., FRAC_PI_2, PI, -FRAC_PI_2] {
                let side = p.group(root, Vec3::ZERO, yaw(a));
                p.part(
                    side,
                    Box,
                    IRON,
                    v(0., 0., 0.422),
                    v(0.54, 0.54, 0.042),
                    roll(0.785),
                );
                p.part(
                    side,
                    Box,
                    match kind {
                        Core => GLOW | ORANGE,
                        ArcaneSteel => GLOW | 0xb48cff,
                        _ => GOLD,
                    },
                    v(0., 0., 0.443),
                    v(0.29, 0.29, 0.045),
                    roll(0.785),
                );
            }
            p.piece(root, Box, IRON, v(0., 0.38, 0.), v(0.9, 0.13, 0.9));
        }
    }
}

pub fn crate_box(p: &mut Painter, e: impl Into<At>) {
    let e: At = e.into();
    p.piece(e, Box, PLANK | 0xc98a50, v(0., 0.48, 0.), Vec3::splat(0.97));
    for s in [-1., 1.] {
        p.piece(e, Box, IRON, v(s * 0.36, 0.48, 0.), v(0.12, 1.01, 1.01));
        p.piece(e, Box, BRASS, v(0., 0.48, s * 0.36), v(1.02, 1.02, 0.11));
    }
    p.part(e, Box, GOLD, v(0., 1., 0.), v(0.32, 0.05, 0.32), yaw(0.785));
}
