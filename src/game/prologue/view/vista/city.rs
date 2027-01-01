//! A Cidadela-Forja de longe e sem uma luz, tirada da imagem da abertura: a torre do
//! relógio no alto do morro, as guildas dos dois lados, as casas em volta, os quatro
//! cristais partidos, o muro e o aqueduto por cima do rio.
use super::{
    Scene,
    clay::{Clay, Corner, Paint, Stuff},
    dice, ink, smooth,
};
use crate::game::visuals::art::{pitch, roll, yaw};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Raio do muro.
pub const WALL: f32 = 80.;
/// Quanto o rio passa à esquerda do meio da cidade.
pub const RIVER: f32 = 116.;

/// O morro da cidade, pela distância do meio dela: sobe em dois patamares.
pub fn mound(r: f32) -> f32 {
    let step = |from: f32, to: f32| 1. - smooth((r - from) / (to - from));
    4. * step(84., 112.) + 11. * step(47., 66.) + 13. * step(20., 36.)
}

struct Town<'a> {
    scene: &'a Scene,
    clay: &'a mut Clay,
}

const STILL: Quat = Quat::IDENTITY;

/// O que o metal e a pedra da cidade perderam de cor sem os Veios.
fn faded(c: u32) -> Vec3 {
    let c = ink(c);
    c.lerp(Vec3::splat(c.element_sum() / 3.), 0.22)
}
fn stone(c: u32) -> Paint {
    Paint(faded(c), Stuff::Stone)
}
fn wall(c: u32) -> Paint {
    Paint(faded(c), Stuff::Wall)
}
fn tiles(c: u32) -> Paint {
    Paint(faded(c), Stuff::Roof)
}
fn metal(c: u32) -> Paint {
    Paint(faded(c), Stuff::Metal)
}

const BRONZE: u32 = 0x9a6b42;
const COPPER: u32 = 0x5f9186;
const SLATE: u32 = 0x4f5068;
const ASHLAR: u32 = 0xa49c98;
const DARK: u32 = 0x2b2a33;

impl Scene {
    pub fn citadel(&self, clay: &mut Clay) {
        let mut town = Town { scene: self, clay };
        town.ramparts();
        town.clock();
        town.guilds();
        town.crystals();
        town.houses();
        town.aqueduct();
        town.outskirts();
    }
}

/// Altura de um cristal inteiro.
const TALL: f32 = 58.;

impl Scene {
    /// O clarão de cada cristal vivo e a luz que sobe dele até o céu. São folhas viradas
    /// para o olho: na cor vai o tom, e em `a` a força. Na folha alta `uv.y` passa de 1.
    pub fn shine(&self, clay: &mut Clay) {
        for (x, z, hue, _) in SHARDS {
            let p = self.city + Vec2::new(x, -z);
            let foot = Vec3::new(p.x, self.hill(p) - self.drop, -p.y);
            let aside = Vec3::new(p.y, 0., p.x).normalize();
            let toward = -foot.normalize() * 14.;
            let tone = ink(hue).lerp(Vec3::ONE, 0.12);
            let mut sheet = |low: f32, high: f32, wide: f32, tall: f32, force: f32| {
                let corner = |sx: f32, sy: f32| Corner {
                    at: foot
                        + toward
                        + aside * sx * wide
                        + Vec3::Y * (low + (high - low) * (sy * 0.5 + 0.5)),
                    normal: Vec3::Y,
                    tint: tone.extend(force),
                    uv: Vec2::new(sx, if tall > 0. { 2. + sy * 0.5 + 0.5 } else { sy }),
                };
                clay.quad([
                    corner(-1., -1.),
                    corner(1., -1.),
                    corner(1., 1.),
                    corner(-1., 1.),
                ]);
            };
            sheet(TALL * 0.5 - 62., TALL * 0.5 + 62., 62., 0., 0.62);
            sheet(TALL * 0.55, TALL * 0.55 + 330., 13., 1., 0.42);
        }
    }
}

impl Town<'_> {
    /// Um ponto no chão da cidade: para a direita e para perto, com altura acima dele.
    fn at(&self, x: f32, y: f32, z: f32) -> Vec3 {
        let p = self.scene.city + Vec2::new(x, -z);
        Vec3::new(p.x, self.scene.hill(p) - self.scene.drop + y, -p.y)
    }

    fn turret(&mut self, foot: Vec3, r: f32, tall: f32, body: Paint, roof: Paint) {
        let shaft = [(r * 1.15, -6.), (r, 3.), (r * 0.94, tall)];
        self.clay.lathe(foot, STILL, 10, &shaft, body);
        let rim = [
            (r * 0.94, tall),
            (r * 1.25, tall + 1.4),
            (r * 1.25, tall + 3.4),
        ];
        self.clay.lathe(foot, STILL, 10, &rim, stone(ASHLAR));
        let hat = [
            (r * 1.45, tall + 3.),
            (r * 0.72, tall + 3. + r * 1.3),
            (0., tall + 3. + r * 3.1),
        ];
        self.clay.lathe(foot, STILL, 10, &hat, roof);
    }

    /// Muro com ameias, um portão para a estrada e o muro de dentro, no segundo patamar.
    fn ramparts(&mut self) {
        for (r, sides, tall, towers) in [(WALL, 40, 11., 10), (45., 26, 8., 0)] {
            let point = |k: f32| {
                let a = k / sides as f32 * TAU;
                (a.sin() * r, a.cos() * r)
            };
            for k in 0..sides {
                let (a, b) = (point(k as f32), point(k as f32 + 1.));
                let (x, z) = ((a.0 + b.0) / 2., (a.1 + b.1) / 2.);
                let turn = yaw((k as f32 + 0.5) / sides as f32 * TAU);
                let long = Vec2::new(a.0 - b.0, a.1 - b.1).length() + 0.8;
                let foot = self.at(x, -5., z);
                let size = Vec3::new(long, tall + 5., 3.4);
                self.clay.block(foot, turn, size, stone(ASHLAR));
                let teeth = (long / 3.2) as i32;
                for t in 0..teeth {
                    let along = (t as f32 + 0.5) / teeth as f32 - 0.5;
                    let at = foot + turn * Vec3::new(along * long, tall + 5., 1.1);
                    let size = Vec3::new(1.7, 1.7, 1.2);
                    self.clay.block(at, turn, size, stone(ASHLAR));
                }
            }
            for k in 0..towers {
                // As duas da frente deixam o vão do portão entre elas.
                let a = (k as f32 + 0.5) / towers as f32 * TAU;
                let foot = self.at(a.sin() * r, 0., a.cos() * r);
                self.turret(foot, 4.8, 17., stone(ASHLAR), tiles(SLATE));
            }
        }
        for x in [-9., 9.] {
            let foot = self.at(x, 0., WALL + 1.);
            self.turret(foot, 5.6, 21., stone(ASHLAR), tiles(COPPER));
        }
        let gate = self.at(0., -4., WALL + 1.6);
        self.clay
            .block(gate, STILL, Vec3::new(14., 20., 5.), stone(ASHLAR));
        self.arch(gate + Vec3::new(0., 3., 2.6), STILL, 3.6, 11., stone(DARK));
    }

    /// Vão de portão ou de janela: fundo escuro com o alto em arco.
    fn arch(&mut self, at: Vec3, turn: Quat, half: f32, tall: f32, paint: Paint) {
        let paint = Paint(paint.0, Stuff::Metal);
        let v = |x: f32, y: f32| at + turn * Vec3::new(x, y, 0.);
        let spring = tall - half;
        let out = turn * Vec3::Z;
        let flat = [Vec2::ZERO; 4];
        self.clay.face(
            [v(-half, 0.), v(half, 0.), v(half, spring), v(-half, spring)],
            out,
            flat,
            paint,
        );
        for k in 0..6 {
            let p = |k: i32| {
                let a = k as f32 / 6. * PI;
                v(a.cos() * half, spring + a.sin() * half)
            };
            let hub = v(0., spring);
            self.clay.face([hub, p(k), p(k + 1), hub], out, flat, paint);
        }
    }

    fn gear(&mut self, at: Vec3, turn: Quat, r: f32, paint: Paint) {
        let lie = turn * pitch(FRAC_PI_2);
        let ring = [(r, 0.), (r, 1.8), (r * 0.62, 1.8), (r * 0.62, 1.4)];
        self.clay.lathe(at, lie, 18, &ring, paint);
        let hub = [(r * 0.2, 0.), (r * 0.2, 2.2), (0., 2.2)];
        self.clay.lathe(at, lie, 10, &hub, paint);
        for k in 0..10 {
            let a = turn * roll(k as f32 / 10. * TAU);
            let tooth = Vec3::new(r * 0.24, r * 0.22, 1.7);
            let foot = at + a * Vec3::new(0., r * 0.97, 0.9);
            self.clay.block(foot, a, tooth, paint);
        }
        for k in 0..5 {
            let a = turn * roll(k as f32 / 5. * TAU);
            let spoke = Vec3::new(r * 0.13, r * 0.66, 1.);
            let foot = at + a * Vec3::new(0., 0., 0.8);
            self.clay.block(foot, a, spoke, paint);
        }
    }

    /// A torre do relógio, parada, com os canos e as engrenagens que a moviam.
    fn clock(&mut self) {
        let foot = self.at(0., 0., 0.);
        let bronze = metal(BRONZE);
        let dark = metal(0x6b4a34);
        let base = [(17., -8.), (17., 9.), (18.4, 10.), (18.4, 12.), (13., 12.)];
        self.clay.lathe(foot, STILL, 8, &base, wall(0x9b7a5c));
        let belly = [(13., 12.), (12.4, 25.), (13.6, 26.), (13.6, 28.), (9., 30.)];
        self.clay.lathe(foot, STILL, 8, &belly, wall(BRONZE));
        let shaft = [(8.6, 30.), (8., 56.)];
        self.clay.lathe(foot, STILL, 8, &shaft, wall(BRONZE));
        for (y, r) in [(38., 9.2), (47., 8.9), (55.4, 9.6)] {
            let band = [(r - 1., y), (r, y + 0.4), (r, y + 1.5), (r - 1., y + 2.)];
            self.clay.lathe(foot, STILL, 8, &band, dark);
        }
        // O tambor do relógio, com um mostrador para cada lado.
        let drum = [
            (8., 57.),
            (10.4, 59.),
            (10.4, 74.),
            (12., 75.4),
            (12., 77.6),
            (8., 78.),
        ];
        self.clay.lathe(foot, STILL, 8, &drum, bronze);
        for k in 0..4 {
            let side = yaw(k as f32 * FRAC_PI_2);
            let face = foot + side * Vec3::new(0., 66.6, 9.8);
            let lie = side * pitch(FRAC_PI_2);
            let rim = [(6., -1.), (6., 1.1), (5., 1.1), (5., 0.8)];
            self.clay.lathe(face, lie, 20, &rim, dark);
            let dial = [(5.1, 0.8), (0., 0.8)];
            self.clay.lathe(face, lie, 20, &dial, metal(0xcfc3ac));
            // Os ponteiros pararam na mesma hora em todos.
            for (turn, long, wide) in [(0.9, 4.2, 0.5), (-1.9, 2.9, 0.75)] {
                let a = side * roll(turn);
                let hand = Vec3::new(wide, long, 0.4);
                let at = face + side * Vec3::Z * 1.;
                self.clay.block(at, a, hand, metal(DARK));
            }
        }
        // A coroa de hastes e o telhado.
        for k in 0..8 {
            let a = (k as f32 + 0.5) / 8. * TAU;
            let at = foot + Vec3::new(a.sin() * 10.6, 77.6, a.cos() * 10.6);
            let pin = [(0.9, 0.), (0.75, 7.), (1.2, 7.6), (0., 11.)];
            self.clay.lathe(at, STILL, 6, &pin, bronze);
        }
        let roof = [
            (9., 78.),
            (6.6, 82.),
            (3., 88.),
            (0.9, 93.),
            (0.4, 100.),
            (0., 100.),
        ];
        self.clay.lathe(foot, STILL, 8, &roof, tiles(COPPER));
        // Canos que sobem dos dois lados.
        for (x, z, top) in [(-12.6, 5., 52.), (12.4, 4., 61.), (-10., 9., 34.)] {
            let pipe = [
                (2.1, 0.),
                (2.1, top * 0.5),
                (2.7, top * 0.5 + 0.4),
                (2.7, top * 0.5 + 2.),
                (2.1, top * 0.5 + 2.4),
                (2.1, top),
                (3.1, top + 0.8),
                (3.1, top + 3.),
                (2., top + 3.),
            ];
            let at = foot + Vec3::new(x, 0., z);
            self.clay.lathe(at, STILL, 10, &pipe, metal(0xa9764a));
        }
        self.gear(foot + Vec3::new(17., 21., 11.), yaw(0.25), 9., bronze);
        self.gear(foot + Vec3::new(-17.5, 17., 12.), yaw(-0.2), 6.4, dark);
        for k in -1..=1 {
            let at = foot + Vec3::new(k as f32 * 4.2, 1., 16.2);
            self.arch(at, STILL, 1.5, 7.6, stone(DARK));
        }
    }

    /// A guilda dos engenheiros à esquerda, com as chaminés, e a dos magos à direita, com
    /// a cúpula de vidro e os obeliscos.
    fn guilds(&mut self) {
        let foot = self.at(-33., 0., 2.);
        let hall = [(11., -8.), (10.4, 13.), (12., 14.), (12., 16.), (6., 21.)];
        self.clay.lathe(foot, STILL, 8, &hall, wall(0x8d6a4c));
        let tower = [(5.4, 18.), (4.6, 44.), (6., 45.), (6., 51.), (4., 53.)];
        self.clay.lathe(foot, STILL, 8, &tower, wall(BRONZE));
        let spire = [(6.4, 51.), (2.2, 58.), (0.7, 64.), (0., 78.)];
        self.clay.lathe(foot, STILL, 8, &spire, metal(0xb07a48));
        self.gear(
            foot + Vec3::new(-3., 27., 8.),
            yaw(-0.3),
            7.,
            metal(0x7d5838),
        );
        for (x, z, tall) in [(-14., 5., 38.), (-20., -4., 46.), (-10., 12., 29.)] {
            let at = self.at(-33. + x, 0., 2. + z);
            let stack = [
                (3.8, -4.),
                (2.7, 8.),
                (2.3, tall),
                (3.3, tall + 0.8),
                (3.3, tall + 3.4),
                (2.2, tall + 3.4),
            ];
            self.clay.lathe(at, STILL, 10, &stack, stone(0x8a6656));
        }

        let foot = self.at(34., 0., 0.);
        let base = [(10.6, -8.), (10., 15.), (11.6, 16.), (11.6, 18.), (8., 18.)];
        self.clay.lathe(foot, STILL, 8, &base, wall(ASHLAR));
        let nave = [(8., 18.), (7.8, 38.), (9., 39.), (9., 40.6)];
        self.clay.lathe(foot, STILL, 12, &nave, stone(0xaaa4ae));
        for k in -2..=2 {
            let side = yaw(k as f32 / 12. * TAU);
            let at = foot + side * Vec3::new(0., 20., 7.95);
            self.arch(at, side, 1.35, 16., stone(0x3d566a));
        }
        let dome = [
            (8.6, 40.6),
            (8.2, 45.),
            (6.4, 49.6),
            (3.2, 52.8),
            (2.4, 53.4),
            (2.4, 60.),
            (3.2, 60.6),
            (1.2, 63.),
            (0., 78.),
        ];
        self.clay.lathe(foot, STILL, 14, &dome, tiles(COPPER));
        for (x, z, tall) in [(15., 6., 36.), (21., -5., 44.), (-13., 12., 27.)] {
            let at = self.at(34. + x, 0., z);
            let body = [(3.4, -4.), (2., tall), (0., tall + 4.6)];
            self.clay.lathe(at, yaw(0.5), 4, &body, stone(0x8b8d9c));
        }
    }

    /// Os quatro cristais, um em cada bairro: o corpo rachado, a ponta caída e os menores
    /// em volta.
    fn crystals(&mut self) {
        if self.scene.alive {
            return self.whole();
        }
        for (k, (x, z, hue, lean)) in SHARDS.into_iter().enumerate() {
            let gray = ink(0x8f8d99);
            let c = gray.lerp(ink(hue), 0.55);
            let glass = Paint(c, Stuff::Crystal);
            let foot = self.at(x, -3., z);
            let turn = yaw(k as f32 * 0.7 + 0.3);
            let tilt = roll(lean) * pitch(0.12) * turn;
            let tall = 40. + 5. * dice(k as i32, 3);
            let body = [(6.4, -3.), (9.6, 9.), (8.4, tall)];
            self.clay.lathe(foot, tilt, 6, &body, glass);
            // Onde quebrou, lascas de altura diferente.
            for s in 0..6 {
                let a = (s as f32 + 0.5) / 6. * TAU;
                let chip = 3. + 9. * dice(s, k as i32 + 40);
                let at = foot + tilt * Vec3::new(a.sin() * 4.6, tall - 1., a.cos() * 4.6);
                let part = [(4., 0.), (3., chip * 0.5), (0., chip)];
                self.clay.lathe(at, tilt * yaw(a), 4, &part, glass);
            }
            let tip = [(0., -2.), (7.6, 0.), (7., 7.), (0., 19.)];
            let side = lean.signum();
            let fallen = self.at(x + side * 14., 4., z + 5.);
            let lie = roll(-side * 1.95) * turn;
            self.clay
                .lathe(fallen, lie, 6, &tip, Paint(c * 0.85, Stuff::Crystal));
            for (n, (dx, dz, size, more)) in [
                (9., 5., 0.5, -0.5),
                (-8., 6., 0.42, 0.42),
                (2., 8., 0.32, 0.1),
            ]
            .into_iter()
            .enumerate()
            {
                let small = [(3.6, -3.), (5., 6.), (4.2, 24.), (0., 33.)];
                let small = small.map(|(r, y)| (r * size * 1.3, y * size));
                let at = self.at(x + dx, 0., z + dz);
                let tilt = roll(more) * yaw(n as f32);
                self.clay.lathe(at, tilt, 6, &small, glass);
            }
        }
    }

    /// Os quatro cristais como eram: inteiros, em pé e da cor do Veio de cada um.
    fn whole(&mut self) {
        for (k, (x, z, hue, lean)) in SHARDS.into_iter().enumerate() {
            let glass = |k: f32| Paint(ink(hue) * k, Stuff::Crystal);
            let foot = self.at(x, -3., z);
            let turn = yaw(k as f32 * 0.7 + 0.3);
            let tilt = roll(lean * 0.35) * turn;
            let tall = TALL + 5. * dice(k as i32, 3);
            let body = [(5.8, -3.), (9.4, 10.), (8.6, tall - 14.), (0., tall)];
            self.clay.lathe(foot, tilt, 6, &body, glass(1.));
            for (n, (dx, dz, size, more)) in [
                (9., 5., 0.62, -0.42),
                (-8., 6., 0.5, 0.36),
                (2., 8., 0.36, 0.1),
            ]
            .into_iter()
            .enumerate()
            {
                let small = [(3.6, -3.), (5., 6.), (4.2, 24.), (0., 33.)];
                let small = small.map(|(r, y)| (r * size * 1.3, y * size));
                let at = self.at(x + dx, 0., z + dz);
                let tilt = roll(more) * yaw(n as f32);
                self.clay.lathe(at, tilt, 6, &small, glass(0.85));
            }
        }
    }

    /// As casas, em ruas que dão a volta no morro.
    fn houses(&mut self) {
        let roofs = [SLATE, 0x8c5a4a, COPPER, 0x75503c, 0x5b5570];
        let walls = [0xb3a392, 0x9c8a80, 0xa79c9c, 0x8d7766];
        for (n, r) in [21.5, 30., 38.5, 51., 58., 65., 72.]
            .into_iter()
            .enumerate()
        {
            let count = (TAU * r / 9.2) as i32;
            for k in 0..count {
                let luck = |s: i32| dice(k + s * 53, n as i32 * 17 + s);
                let a = (k as f32 + 0.25 * luck(1)) / count as f32 * TAU;
                let (x, z) = (a.sin() * r, a.cos() * r);
                let p = Vec2::new(x, z);
                let taken = LARGE
                    .iter()
                    .chain(SHARDS.map(|s| (s.0, s.1, 12.)).iter())
                    .any(|(x, z, r)| p.distance(Vec2::new(*x, *z)) < *r + 2.);
                // A rua do portão sobe reta até a torre.
                let street = x.abs() < 5.5 && z > 0.;
                if taken || street {
                    continue;
                }
                let size = Vec3::new(
                    6. + 3. * luck(2),
                    7. + 8. * luck(3).powi(2) + 5. * (1. - r / WALL),
                    5.6 + 1.6 * luck(4),
                );
                // A maioria mostra o telhado, e algumas o oitão.
                let turn = yaw(a + if luck(5) < 0.32 { FRAC_PI_2 } else { 0. });
                let shade = 0.82 + 0.36 * luck(6);
                let body = wall(walls[(luck(7) * 3.99) as usize]);
                let roof = tiles(roofs[(luck(8) * 4.99) as usize]);
                let body = Paint(body.0 * shade, body.1);
                let foot = self.at(x, -3., z);
                let size = size + Vec3::Y * 3.;
                let ridge = 3.4 + 2.4 * luck(9);
                self.clay
                    .house(foot, turn, size, ridge, body, Paint(roof.0 * shade, roof.1));
                if luck(10) < 0.5 {
                    let at = foot + turn * Vec3::new(size.x * 0.27, size.y, -0.6);
                    let pot = Vec3::new(1.2, ridge + 2.2, 1.2);
                    self.clay.block(at, turn, pot, stone(0x7a625a));
                }
                if luck(11) < 0.07 {
                    let tall = size.y + 9.;
                    let at = foot + turn * Vec3::new(size.x * 0.5, 0., 0.);
                    self.turret(at, 2.4, tall, wall(ASHLAR), tiles(COPPER));
                }
            }
        }
    }

    /// O aqueduto que trazia o Veio da Água, do muro até o outro lado do rio. Um vão caiu.
    fn aqueduct(&mut self) {
        let span = 11.;
        let deck = self.at(-WALL, 15., 8.).y;
        for k in 0..12 {
            let x = -WALL - (k as f32 + 0.5) * span;
            let ground = self.at(x - span / 2., 0., 8.);
            let paint = stone(0xcfc6bc);
            let foot = Vec3::new(ground.x, ground.y - 6., ground.z);
            let tall = deck - foot.y;
            if tall < 4. {
                break;
            }
            self.clay
                .block(foot, STILL, Vec3::new(2.8, tall, 4.), paint);
            if k == 8 {
                continue;
            }
            let hub = Vec3::new(ground.x + span / 2., deck, ground.z);
            let top = Vec3::new(span, 2.4, 4.6);
            self.clay.block(hub, STILL, top, paint);
            // O arco: o que sobra entre a volta dele e o tabuleiro.
            let half = span / 2. - 1.4;
            for s in 0..8 {
                let p = |s: i32| {
                    let a = s as f32 / 8. * PI;
                    let low = hub + Vec3::new(-a.cos() * half, a.sin() * half - half, 2.);
                    (low, Vec3::new(low.x, hub.y, low.z))
                };
                let ((a, up_a), (b, up_b)) = (p(s), p(s + 1));
                let uv = [a, b, up_b, up_a].map(|v| Vec2::new(v.x - hub.x, v.y - ground.y));
                self.clay.face([a, b, up_b, up_a], Vec3::Z, uv, paint);
            }
        }
    }

    /// Sítios fora do muro, pela estrada e pela lavoura.
    fn outskirts(&mut self) {
        for k in 0..90 {
            let luck = |s: i32| dice(k + s * 97, 400 + s);
            let a = luck(1) * TAU;
            let r = WALL + 24. + 190. * luck(2).powf(1.4);
            // Em grupos de três ou quatro, e não espalhados.
            let hub = (k / 4) * 4;
            let (a, r) = (
                dice(hub, 91) * TAU + (a - PI) * 0.035,
                WALL + 26. + 190. * dice(hub, 92) + (r - WALL) * 0.12,
            );
            let (x, z) = (a.sin() * r, a.cos() * r);
            if !self.scene.dry(self.scene.city + Vec2::new(x, -z)) {
                continue;
            }
            let foot = self.at(x, -2., z);
            let size = Vec3::new(6. + 3. * luck(3), 6. + 1.5 * luck(4), 5.);
            let roof = [0x86594a, SLATE, 0x79644c][(luck(5) * 2.99) as usize];
            self.clay.house(
                foot,
                yaw(luck(6) * PI),
                size,
                3.2,
                wall(0xb0a292),
                tiles(roof),
            );
        }
    }
}

/// Os quatro cristais: para a direita, para perto, a cor e quanto pende.
const SHARDS: [(f32, f32, u32, f32); 4] = [
    (-56., 22., 0xe0574c, 0.36),
    (-28., 50., 0x4f9fe0, 0.2),
    (30., 49., 0x5cc27a, -0.22),
    (57., 19., 0xe6ecf4, -0.38),
];
/// O que ocupa lugar no meio da cidade: para a direita, para perto e o raio.
const LARGE: [(f32, f32, f32); 9] = [
    (0., 0., 21.),
    (-33., 2., 12.),
    (-47., 7., 4.),
    (-53., -2., 4.),
    (-43., 14., 4.),
    (34., 0., 12.),
    (49., 6., 4.),
    (55., -5., 4.),
    (21., 12., 4.),
];
