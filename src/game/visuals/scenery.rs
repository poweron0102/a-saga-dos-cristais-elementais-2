//! Enfeites do cenário com relevo: árvores, moitas, colunas, caixas, tochas e
//! engrenagens. O protótipo de relevo e as salas do prólogo usam os mesmos.
use super::{
    art::{Shape::*, *},
    surfaces::*,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const TIMBER: u32 = 0x8a5a3c;
pub const MOSS: u32 = 0x7fae52;
pub const EARTH: u32 = 0xa9724a;

/// Engrenagem da muralha, com o próprio ritmo.
#[derive(Component)]
pub struct Turning(pub Quat, pub f32);

pub fn toned(c: u32, k: f32) -> u32 {
    let part = |s: u32| ((((c >> s) & 255) as f32 * k).round() as u32).min(255) << s;
    (c & !0xffffff) | part(16) | part(8) | part(0)
}

/// Luz da sala. O sol gira para a esquerda da tela: ilumina uma das duas faces
/// que a câmera vê e deixa a outra na sombra, e assim cada degrau aparece.
pub fn mood(turn: f32) -> Mood {
    let linear = |c: u32, k: f32, a: f32| {
        let [r, g, b, _] = color(c).to_linear().to_f32_array();
        Vec4::new(r * k, g * k, b * k, a)
    };
    Mood {
        sky: linear(0x9cbcf0, 0.62, 1.),
        earth: linear(0x5c5470, 0.72, 1.),
        sun: linear(0xffdfa6, 1.95, turn),
        abyss: linear(0x3f7f92, 0.8, 0.05),
        level: 0.,
    }
}

/// Árvore de blocos: camadas de folhas com cantos comidos.
#[cfg_attr(not(feature = "lab"), allow(dead_code))]
pub fn oak(p: &mut Painter, root: At, at: Vec3, seed: u32) {
    oak_in(p, root, at, seed, LEAVES);
}

/// Verdes da mata do canal.
pub const LEAVES: [u32; 4] = [0x5d9a45, 0x6fae4a, 0x4c8f56, 0x86b548];

pub fn oak_in(p: &mut Painter, root: At, at: Vec3, seed: u32, hues: [u32; 4]) {
    let h = 2.6 + (seed % 5) as f32 * 0.5;
    let hue = hues[(seed >> 4) as usize % 4];
    let tree = p.group(root, at, yaw((seed % 4) as f32 * FRAC_PI_2));
    p.sway(tree, Vec3::Y * (h * 0.4), Vec3::Y * (h + 2.8), 0.7);
    p.piece(
        tree,
        Box,
        0x8a5f48 | PLANK,
        v(0., h * 0.5, 0.),
        v(0.7, h, 0.7),
    );
    for (y, wide, deep, tall, k) in [
        (0., 4.2, 2.6, 1.1, 0.82),
        (0.05, 2.6, 4.2, 1.1, 0.86),
        (0.9, 3.6, 3.4, 1., 0.95),
        (1.75, 2.8, 1.8, 0.9, 1.06),
        (1.8, 1.6, 2.6, 0.95, 1.1),
        (2.5, 1.3, 1.3, 0.7, 1.2),
    ] {
        p.piece(
            tree,
            Box,
            toned(hue, k) | LEAF,
            v(0.1 * y, h + y, -0.08 * y),
            v(wide, tall, deep),
        );
    }
    for i in 0..3 {
        let len = 0.4 + ((seed >> i) % 4) as f32 * 0.2;
        p.piece(
            tree,
            Box,
            toned(hue, 0.9),
            v(i as f32 - 1.1, h - 0.5 - len * 0.5, 1.95),
            v(0.12, len, 0.1),
        );
    }
    p.still();
}

pub fn tufts(p: &mut Painter, root: At, at: Vec3, seed: u32) {
    for j in 0..3 {
        let n = noise(seed as i32, j);
        let base = at
            + v(
                (n % 9) as f32 * 0.09 - 0.36,
                0.,
                ((n >> 4) % 9) as f32 * 0.09 - 0.36,
            );
        let h = 0.2 + ((n >> 8) % 8) as f32 * 0.045;
        p.sway(root, base, base + Vec3::Y * h, 0.4 + h);
        for s in [-1., 1.] {
            p.part(
                root,
                Wedge,
                if s < 0. { 0xb6d465 } else { 0x74b552 },
                base + v(s * 0.05, h * 0.45, 0.),
                v(0.1, h, 0.07),
                yaw(n as f32) * roll(-s * 0.3),
            );
        }
        if n.is_multiple_of(9) {
            let c = [0xffc64a, 0xff8fa6, 0xffffff][(n >> 5) as usize % 3];
            p.piece(
                root,
                Orb,
                c,
                base + Vec3::Y * (h + 0.03),
                v(0.15, 0.1, 0.15),
            );
        }
    }
    p.still();
}

pub fn bush(p: &mut Painter, root: At, at: Vec3, seed: u32) {
    let c = [0x5d9a45, 0x4c8f56, 0x86b548][(seed >> 4) as usize % 3];
    p.sway(root, at, at + Vec3::Y * 1.2, 0.3);
    p.piece(
        root,
        Box,
        c | LEAF,
        at + v(0., 0.32, 0.),
        v(0.94, 0.64, 0.86),
    );
    p.piece(
        root,
        Box,
        toned(c, 1.12) | LEAF,
        at + v(0.08, 0.72, -0.06),
        v(0.56, 0.4, 0.52),
    );
    p.still();
}

pub fn reeds(p: &mut Painter, root: At, at: Vec3, seed: u32) {
    for k in 0..4 {
        let a = k as f32 * 1.7 + seed as f32;
        let base = at + v(a.sin() * 0.28, 0., a.cos() * 0.28);
        let h = 0.7 + (seed >> k & 3) as f32 * 0.13;
        p.sway(root, base, base + Vec3::Y * h, 0.4);
        p.piece(
            root,
            Box,
            0x8fb65a,
            base + Vec3::Y * (h * 0.5),
            v(0.07, h, 0.07),
        );
        if k % 2 == 0 {
            p.piece(root, Box, 0x8a5a3c, base + Vec3::Y * h, v(0.13, 0.24, 0.13));
        }
    }
    p.still();
}

pub fn column(p: &mut Painter, root: At, at: Vec3, h: f32) {
    p.piece(
        root,
        Box,
        0xa9b3a8 | SLATE,
        at + Vec3::Y * 0.25,
        v(1.16, 0.5, 1.16),
    );
    p.piece(
        root,
        Box,
        0xc3cabb | BRICK,
        at + Vec3::Y * (h * 0.5),
        v(0.8, h, 0.8),
    );
    if h > 3. {
        p.piece(
            root,
            Box,
            BRASS,
            at + Vec3::Y * (h - 0.35),
            v(0.92, 0.14, 0.92),
        );
        p.piece(
            root,
            Box,
            0xb9c2b4 | SLATE,
            at + Vec3::Y * h,
            v(1.16, 0.4, 1.16),
        );
    } else {
        p.part(
            root,
            Box,
            0xb9c2b4 | SLATE,
            at + v(1.1, 0.26, 0.5),
            v(0.76, 0.62, 0.72),
            yaw(0.7) * roll(0.24),
        );
    }
}

pub fn crates(p: &mut Painter, root: At, at: Vec3, n: u32) {
    for i in 0..n {
        let spot = at
            + match i {
                0 => Vec3::ZERO,
                1 => v(-0.95, 0., 0.25),
                _ => v(-0.42, 0.8, 0.1),
            };
        let g = p.group(root, spot, yaw(0.16 * i as f32 - 0.1));
        p.piece(g, Box, 0xc99058 | PLANK, v(0., 0.4, 0.), Vec3::splat(0.76));
        for s in [-1., 1.] {
            for t in [-1., 1.] {
                p.piece(
                    g,
                    Box,
                    0x7a4b30,
                    v(s * 0.36, 0.4, t * 0.36),
                    v(0.13, 0.82, 0.13),
                );
            }
            p.piece(
                g,
                Box,
                0x7a4b30,
                v(0., 0.4 + s * 0.36, 0.),
                v(0.8, 0.1, 0.8),
            );
        }
    }
}

/// Baú que se abre: devolve a tampa, que gira na dobradiça de trás. A frente é o sul.
pub fn coffer(p: &mut Painter, root: At) -> Entity {
    p.piece(
        root,
        Box,
        0xc47a46 | PLANK,
        v(0., 0.25, 0.),
        v(1., 0.5, 0.7),
    );
    p.piece(root, Box, 0x2a1a16, v(0., 0.47, 0.), v(0.86, 0.08, 0.56));
    p.piece(
        root,
        Box,
        0xffdc60 | GLOW,
        v(0., 0.49, 0.),
        v(0.8, 0.06, 0.5),
    );
    let lid = p.node(root, v(0., 0.5, -0.35), Quat::IDENTITY);
    p.piece(
        lid,
        Box,
        0xd68a50 | PLANK,
        v(0., 0.13, 0.37),
        v(1.06, 0.26, 0.76),
    );
    for x in [-0.38, 0., 0.38] {
        p.piece(root, Box, GOLD, v(x, 0.25, 0.), v(0.1, 0.52, 0.8));
        p.piece(lid, Box, GOLD, v(x, 0.14, 0.37), v(0.1, 0.3, 0.8));
    }
    p.piece(
        lid,
        Box,
        0xffdc60 | GLOW,
        v(0., 0.02, 0.78),
        v(0.2, 0.2, 0.06),
    );
    p.lamp(root, v(0., 1.2, 0.3), 0xffc860, 90000., 0.);
    lid.entity
}

pub fn chest(p: &mut Painter, root: At, at: Vec3) {
    let g = p.group(root, at, yaw(0.5));
    p.piece(g, Box, 0xc47a46 | PLANK, v(0., 0.26, 0.), v(1., 0.5, 0.7));
    p.piece(
        g,
        Box,
        0xd68a50 | PLANK,
        v(0., 0.62, 0.),
        v(1.06, 0.26, 0.76),
    );
    for x in [-0.38, 0., 0.38] {
        p.piece(g, Box, GOLD, v(x, 0.4, 0.), v(0.1, 0.76, 0.8));
    }
    p.piece(
        g,
        Box,
        0xffdc60 | GLOW,
        v(0., 0.46, 0.42),
        v(0.2, 0.2, 0.06),
    );
    p.lamp(g, v(0., 1.2, 0.6), 0xffc860, 90000., 0.);
}

pub fn torch(p: &mut Painter, root: At, at: Vec3) {
    p.piece(root, Box, TIMBER, at + Vec3::Y * 0.6, v(0.16, 1.2, 0.16));
    p.piece(root, Box, IRON, at + Vec3::Y * 1.2, v(0.26, 0.12, 0.26));
    p.piece(
        root,
        Point,
        0xffa838 | GLOW,
        at + Vec3::Y * 1.46,
        v(0.26, 0.42, 0.26),
    );
    p.halo(root, 0xff9a3c, at + Vec3::Y * 1.4, 2.2);
    p.lamp(root, at + Vec3::Y * 1.8, 0xff9540, 210000., 1.);
}

/// O bronze das engrenagens: o claro do aro e dos dentes, e o escuro de dentro.
pub const BRONZE: u32 = 0xa88a5a;
pub const TARNISH: u32 = 0x745e44;

/// Engrenagem de bronze, em pé, que gira sozinha. `face` diz para onde ela olha.
pub fn gear(p: &mut Painter, root: At, center: Vec3, face: Quat, d: f32, pace: f32) {
    let wheel = p.node(root, center, face);
    p.commands.entity(wheel.entity).insert(Turning(face, pace));
    cog(p, wheel, d, 1., (BRONZE, TARNISH));
}

/// A roda parada, no plano XY de `at`, com aro, dentes, raios e cubo. `thick` é a grossura,
/// e 1 é a das engrenagens das muralhas.
pub fn cog(p: &mut Painter, at: At, d: f32, thick: f32, (light, dark): (u32, u32)) {
    let teeth = (d * 3.4).round().max(8.) as i32;
    let arc = d * PI / teeth as f32;
    for i in 0..teeth {
        let a = i as f32 * TAU / teeth as f32;
        let tone = 0.94 + (i % 3) as f32 * 0.05;
        // O aro tem duas faixas, a de fora mais clara e mais grossa. Depois vem o dente.
        for (c, k, far, wide, long, deep) in [
            (light, 1., 0.405, 0.07, 0.9, 0.42),
            (dark, 1., 0.35, 0.06, 0.78, 0.3),
            (light, 1.06, 0.465, 0.085, 0.5, 0.36),
        ] {
            p.part(
                at,
                Box,
                toned(c, tone * k) | PLASTER,
                roll(a) * Vec3::X * d * far,
                v(d * wide, arc * long, deep * thick),
                roll(a),
            );
        }
    }
    let spokes = if d > 2.5 { 6 } else { 4 };
    for i in 0..spokes {
        let a = roll(i as f32 * TAU / spokes as f32 + 0.3);
        p.part(
            at,
            Box,
            toned(light, 0.86) | PLASTER,
            a * Vec3::X * d * 0.2,
            v(d * 0.32, d * 0.08, 0.22 * thick),
            a,
        );
    }
    for (c, wide, deep) in [
        (dark, 0.27, 0.46),
        (light, 0.19, 0.56),
        (toned(light, 1.25), 0.08, 0.64),
    ] {
        p.part(
            at,
            Tube,
            c,
            Vec3::ZERO,
            v(d * wide, deep * thick, d * wide),
            pitch(FRAC_PI_2),
        );
    }
}

pub fn turn(time: Res<Time>, mut wheels: Query<(&mut Transform, &Turning)>) {
    for (mut tr, wheel) in &mut wheels {
        tr.rotation = wheel.0 * roll(time.elapsed_secs() * wheel.1);
    }
}

/// Porta de bobina: pede raio, que ninguém tem ainda.
pub fn coil(p: &mut Painter, root: At, at: Vec3, face: f32) {
    let coil = p.group(root, at, yaw(face));
    for (c, at, s) in [
        (IRON, v(0., 1.5, 0.), v(3.2, 3., 0.7)),
        (DARK, v(0., 1.3, 0.2), v(2.2, 2.6, 0.5)),
        (BRASS, v(0., 3., 0.1), v(3.6, 0.35, 0.9)),
    ] {
        p.piece(coil, Box, c, at, s);
    }
    for k in 0..3 {
        p.piece(
            coil,
            Box,
            AQUA | GLOW,
            v(0., 0.7 + 0.6 * k as f32, 0.47),
            v(1.7, 0.09, 0.05),
        );
    }
    p.lamp(coil, v(0., 1.5, 1.4), AQUA, 120000., 0.);
}
