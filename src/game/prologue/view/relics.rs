//! Enfeites que contam o que passou pela estrada: a marca de quem prendeu os Veios, a
//! pedra cortada, o monte de sucata pela metade, o cano do vento e os moldes vazios.
//!
//! A geometria da marca fica aqui como dado, em [`RUNE`] e [`teeth`], para que ela seja a
//! mesma no chão, na pedra e no anel de luz por onde os inimigos chegam.
use crate::game::{
    camera::ANGLE,
    visuals::{
        art::{Shape::*, *},
        scenery::*,
        surfaces::*,
    },
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Um sorteio de -0,5 a 0,5 tirado de `n`. Cada `shift` dá outro.
fn pick(n: u32, shift: u32) -> f32 {
    ((n >> shift) % 11) as f32 / 10. - 0.5
}

/// A caminho de outra cor: 0 é `c`, 1 é `to`. A textura continua a de `c`.
fn mixed(c: u32, to: u32, k: f32) -> u32 {
    let part = |s: u32| {
        let (a, b) = (((c >> s) & 255) as f32, ((to >> s) & 255) as f32);
        ((a + (b - a) * k).round() as u32) << s
    };
    (c & !0xffffff) | part(16) | part(8) | part(0)
}

// ---------- a marca ----------
/// Quantos dentes tem a engrenagem.
pub const TEETH: usize = 10;
/// A runa, em riscos retos, num círculo de raio 1: `x` para a direita e `y` para baixo de
/// quem olha.
pub const RUNE: [[Vec2; 2]; 5] = [
    [Vec2::new(0.06, -0.58), Vec2::new(0.06, 0.3)],
    [Vec2::new(0.06, -0.58), Vec2::new(-0.38, -0.18)],
    [Vec2::new(-0.38, -0.18), Vec2::new(0.4, 0.12)],
    [Vec2::new(0.4, 0.12), Vec2::new(0.4, -0.24)],
    [Vec2::new(0.06, 0.3), Vec2::new(-0.26, 0.52)],
];
/// Os dentes, cada um do aro para fora, na mesma conta da runa.
pub fn teeth() -> [[Vec2; 2]; TEETH] {
    std::array::from_fn(|i| {
        let way = Vec2::from_angle(i as f32 * TAU / TEETH as f32);
        [way * 0.8, way]
    })
}
/// Um ponto da marca de raio `r` deitada no chão, de pé para quem olha pela câmera.
pub fn laid(p: Vec2, r: f32) -> Vec3 {
    yaw(ANGLE) * v(p.x * r, 0., p.y * r)
}

/// De que a marca é feita.
#[derive(Clone, Copy, PartialEq)]
enum Make {
    Brass,
    /// Latão, com um fio de brasa nos sulcos.
    Ember,
    /// Cortada na pedra, nesta cor.
    Carved(u32),
}

#[derive(Clone, Copy, PartialEq)]
enum Piece {
    Rim,
    Tooth,
    Rune,
    /// O fundo escuro da engrenagem.
    Bed,
}

/// Um pedaço da marca.
struct Shard {
    a: Vec2,
    b: Vec2,
    wide: f32,
    piece: Piece,
    seed: i32,
    /// Quanto aguenta: quem tem menos some primeiro.
    hold: f32,
}

/// Todos os pedaços da marca, do que mais dura ao que some primeiro. O sorteio é sempre o
/// mesmo, e ela gasta mais de um lado: pela metade, ainda se lê meio símbolo.
fn shards(bed: bool) -> Vec<Shard> {
    /// Raio do meio do aro, e em quantas chapas ele se parte.
    const RIM: f32 = 0.76;
    const SIDES: usize = 20;
    let mut all: Vec<Shard> = vec![];
    let mut cut = |a: Vec2, b: Vec2, wide: f32, piece: Piece| {
        let seed = all.len() as i32;
        let mid = (a + b) / 2.;
        let luck = (noise(seed, 57) % 64) as f32 / 63.;
        let last = if piece == Piece::Rune { 0.1 } else { 0. };
        let hold = luck * 0.42 + mid.x * 0.4 - mid.y * 0.3 + last;
        all.push(Shard {
            a,
            b,
            wide,
            piece,
            seed,
            hold,
        });
    };
    let half = RIM * (PI / SIDES as f32).tan() * 1.03;
    for i in 0..SIDES {
        let way = Vec2::from_angle((i as f32 + 0.5) * TAU / SIDES as f32);
        let side = way.perp() * half;
        cut(way * RIM - side, way * RIM + side, 0.13, Piece::Rim);
    }
    for [a, b] in teeth() {
        cut(a, b, 0.22, Piece::Tooth);
    }
    for [a, b] in RUNE {
        let n = (a.distance(b) / 0.22).round().max(1.);
        for i in 0..n as i32 {
            let at = |k: i32| a.lerp(b, k as f32 / n);
            cut(at(i), at(i + 1), 0.11, Piece::Rune);
        }
    }
    for i in -4..=4 {
        for j in -4..=4 {
            let at = Vec2::new(i as f32, j as f32) * 0.155;
            if bed && at.length() < 0.66 {
                let half = Vec2::Y * 0.075;
                cut(at - half, at + half, 0.15, Piece::Bed);
            }
        }
    }
    all.sort_by(|a, b| b.hold.total_cmp(&a.hold));
    all
}

/// A marca num plano, que é o XZ de `at`, com `Y` para fora. `wear` vai de 0, inteira, a 1.
/// Do que caiu por último ainda fica o risco.
fn mark(p: &mut Painter, at: At, r: f32, wear: f32, make: Make) {
    /// A cor para onde o latão vai quando perde a dele.
    const PALE: u32 = 0x8d8a86;
    let wear = wear.clamp(0., 1.);
    let whole = wear < 0.05;
    let carved = matches!(make, Make::Carved(_));
    let all = shards(!whole && !carved);
    let stay = ((1. - wear) * all.len() as f32).ceil() as usize;
    let faint = (all.len() as f32 * 0.35).ceil() as usize;
    // Pequena, ela também é mais rasa.
    let low = (r / 2.).clamp(0.3, 1.);
    if whole {
        let glow = if make == Make::Ember {
            0x9a3412 | GLOW
        } else {
            0x1a1418
        };
        for (c, d, h) in [(0x2a2026 | BASALT, 1.32, 0.024), (glow, 1.46, 0.016)] {
            p.piece(
                at,
                Tube,
                c,
                Vec3::Y * h * low * 0.5,
                v(r * d, h * low, r * d),
            );
        }
    }
    for (rank, s) in all.iter().take(stay + faint).enumerate() {
        let gone = rank >= stay;
        if gone && s.piece == Piece::Bed {
            continue;
        }
        let (mid, way) = ((s.a + s.b) / 2. * r, s.b - s.a);
        let (mid, long) = (v(mid.x, 0., mid.y), way.length() * r);
        let turn = yaw(way.x.atan2(way.y));
        if gone {
            let c = match make {
                Make::Carved(c) => toned(c, 1.45),
                _ => 0x6a6262,
            };
            let size = v(s.wide * r * 0.3, 0.012 * low, long * 0.8);
            p.part(at, Box, c, mid + Vec3::Y * 0.006 * low, size, turn);
            continue;
        }
        let (c, h) = match s.piece {
            Piece::Rim => (0x9c6334 | PLATE, 0.07),
            Piece::Tooth => (0x8a5630 | PLATE, 0.06),
            Piece::Rune => (0xe0aa56, 0.085),
            Piece::Bed => (0x2e262c, 0.024),
        };
        let c = match make {
            Make::Carved(c) => c,
            _ if s.piece == Piece::Bed => mixed(c, PALE, wear * 0.45),
            _ => {
                let k = 0.88 + (noise(s.seed, 9) % 8) as f32 * 0.03;
                toned(mixed(c, PALE, wear * 0.55), k)
            }
        };
        let gap = if whole {
            0.
        } else {
            0.035 * r * (noise(s.seed, 3) % 5) as f32 / 4.
        };
        // Os riscos da runa passam um pouco da ponta, para as quinas fecharem.
        let ends = if s.piece == Piece::Rune {
            s.wide * r * 0.5
        } else {
            0.
        };
        let (wide, h) = (s.wide * r, h * low);
        if make == Make::Ember && wear < 0.3 && s.piece == Piece::Rune {
            let size = v(wide + 0.06 * r, 0.04 * low, long + ends + 0.05 * r);
            p.part(
                at,
                Box,
                0xb23c14 | GLOW,
                mid + Vec3::Y * 0.02 * low,
                size,
                turn,
            );
        }
        let size = v(wide, h, long + ends - gap);
        p.part(at, Box, c, mid + Vec3::Y * h * 0.5, size, turn);
    }
}

/// A marca no chão. `hot` é o chão da Forja.
pub fn emblem(p: &mut Painter, root: At, at: Vec3, r: f32, wear: f32, hot: bool) {
    let g = p.group(root, at, yaw(ANGLE));
    mark(p, g, r, wear, if hot { Make::Ember } else { Make::Brass });
}

// ---------- a estrada ----------
/// Marco torto, com musgo. A marca está cortada na frente e no chanfro de cima, e o que
/// ainda se vê é a roda.
pub fn milestone(p: &mut Painter, root: At, at: Vec3, seed: u32) {
    let c = 0xa2a8b4;
    p.part(
        root,
        Box,
        toned(c, 0.78) | SLATE,
        at + v(0.02, 0.1, 0.02),
        v(1.5, 0.3, 1.12),
        yaw(0.44),
    );
    let g = p.group(root, at, yaw(0.52) * roll(0.1) * pitch(-0.05));
    p.piece(g, Box, c | PLASTER, v(0., 0.72, 0.), v(1., 1.24, 0.6));
    for s in [-1., 1.] {
        p.piece(
            g,
            Box,
            toned(c, 0.86) | PLASTER,
            v(s * 0.47, 0.72, 0.02),
            v(0.1, 1.2, 0.64),
        );
    }
    let top = p.group(g, v(0., 1.36, -0.03), pitch(0.52));
    p.piece(
        top,
        Box,
        toned(c, 1.1) | PLASTER,
        Vec3::ZERO,
        v(1.12, 0.34, 0.74),
    );
    p.part(
        g,
        Box,
        toned(c, 0.9) | ROCK,
        v(-0.52, 1.2, 0.16),
        v(0.26, 0.34, 0.3),
        roll(0.4) * yaw(0.5),
    );
    for (on, spot, turn, r) in [
        (g, v(0., 0.78, 0.302), pitch(FRAC_PI_2), 0.42),
        (top, v(0., 0.172, 0.), Quat::IDENTITY, 0.33),
    ] {
        let face = p.group(on, spot, turn);
        for (k, y, h, d) in [(0.8, 0.002, 0.012, 1.75), (0.93, 0.005, 0.014, 1.5)] {
            p.piece(
                face,
                Tube,
                toned(c, k) | PLASTER,
                Vec3::Y * y,
                v(r * d, h, r * d),
            );
        }
        mark(p, face, r, 0.8, Make::Carved(0x4e5260));
    }
    for (spot, size, k) in [
        (v(-0.34, 1.6, -0.24), v(0.44, 0.12, 0.3), 1.),
        (v(-0.44, 1.42, -0.02), v(0.26, 0.2, 0.34), 0.84),
        (v(0.36, 1.56, -0.3), v(0.3, 0.12, 0.22), 0.9),
        (v(0.5, 1.1, -0.1), v(0.14, 0.44, 0.36), 0.8),
        (v(-0.51, 0.56, 0.1), v(0.12, 0.34, 0.44), 0.76),
        (v(-0.3, 0.22, 0.38), v(0.5, 0.2, 0.26), 0.9),
        (v(0.22, 0.17, 0.44), v(0.36, 0.12, 0.2), 1.),
        (v(0.62, 0.2, 0.34), v(0.24, 0.14, 0.4), 0.8),
    ] {
        p.piece(g, Box, toned(MOSS, k) | LEAF, spot, size);
    }
    for i in 0..5 {
        let n = noise((seed % 97) as i32, i + 3);
        let d = 0.14 + pick(n, 2).abs() * 0.26;
        let spot = at + v(pick(n, 4) * 2.2, d * 0.3, 0.7 + pick(n, 9) * 0.7);
        let turn = yaw((n % 100) as f32) * roll(pick(n, 5));
        p.part(
            root,
            Box,
            toned(c, 0.8 + pick(n, 7) * 0.2) | ROCK,
            spot,
            v(d * 1.3, d, d),
            turn,
        );
    }
}

/// Pedra cortada, em pilha sobre calços. A de cima já está laçada para o guindaste.
pub fn blocks(p: &mut Painter, root: At, at: Vec3, n: u32, seed: u32) {
    const PALE: u32 = 0xe2c58e;
    /// Altura de uma pedra.
    const H: f32 = 0.78;
    /// Lugar de cada uma: fora do meio, fiada e giro.
    const SPOTS: [(f32, f32, f32, f32); 8] = [
        (-0.62, 0., 0.46, 0.05),
        (0.64, 0., 0.42, -0.04),
        (-0.6, 0., -0.5, -0.03),
        (0.62, 0., -0.48, 0.06),
        (-0.5, 1., 0.36, 0.1),
        (0.62, 1., 0.1, -0.12),
        (-0.46, 1., -0.56, -0.05),
        (0.02, 2., -0.06, 0.3),
    ];
    let n = (n as usize).clamp(1, SPOTS.len());
    for z in [0.46, -0.5] {
        for x in [-0.95, -0.3, 0.32, 0.96] {
            // Um ou dois blocos pedem menos calços.
            if n == 1 && x > 0. || n < 3 && z < 0. {
                continue;
            }
            p.part(
                root,
                Box,
                TIMBER | PLANK,
                at + v(x, 0.07, z),
                v(0.17, 0.14, 1.06),
                yaw(x * 0.06),
            );
        }
    }
    for (i, (x, tier, z, turn)) in SPOTS.into_iter().take(n).enumerate() {
        let k = noise((seed % 101) as i32 + i as i32 * 3, 17);
        let y = 0.14 + tier * (H + 0.03) + H / 2.;
        let g = p.group(root, at + v(x, y, z), yaw(turn));
        let c = toned(PALE, 0.93 + (k % 7) as f32 * 0.022);
        p.piece(g, Box, c | PLASTER, Vec3::ZERO, v(1.14, H, 0.84));
        // As arestas vivas pegam luz.
        let edge = H / 2. - 0.02;
        for s in [-1., 1.] {
            p.piece(g, Box, 0xeed6a4, v(0., edge, s * 0.41), v(1.16, 0.05, 0.05));
            p.piece(g, Box, 0xeed6a4, v(s * 0.56, edge, 0.), v(0.05, 0.05, 0.86));
        }
        p.piece(g, Box, 0xe8ce9a, v(0.56, 0., 0.41), v(0.05, H, 0.05));
        // Os furos das cunhas, por onde a pedra foi partida.
        for x in [-0.36, -0.12, 0.12, 0.36] {
            p.piece(
                g,
                Box,
                0x8a6a44,
                v(x, H / 2. - 0.12, 0.424),
                v(0.07, 0.24, 0.02),
            );
        }
        if k.is_multiple_of(3) {
            let turn = yaw(0.7) * roll(0.4);
            p.part(
                g,
                Box,
                0xb8945e | ROCK,
                v(-0.5, H / 2. - 0.06, 0.36),
                v(0.26, 0.2, 0.2),
                turn,
            );
        }
        if i + 1 == n {
            for x in [-0.26, 0.26] {
                p.piece(g, Box, 0x6a4a30, v(x, 0., 0.), v(0.08, H + 0.05, 0.9));
            }
        }
    }
    // Pó e lascas do corte.
    let dust = [(0.1, 0.2, 3.4), (-0.8, 0.7, 2.1), (0.9, 0.8, 1.9)];
    for (i, (x, z, d)) in dust.into_iter().enumerate() {
        let i = i as f32;
        let h = 0.012 + 0.012 * i;
        p.piece(
            root,
            Tube,
            toned(0xdcb27a, 1. + i * 0.03) | PLASTER,
            at + v(x, h / 2., z),
            v(d, h, d * 0.86),
        );
    }
    for i in 0..9 {
        let k = noise((seed % 101) as i32 + 31, i);
        let a = i as f32 * TAU / 9. + pick(k, 2) * 0.6;
        let far = 1.4 + pick(k, 5).abs() * 0.9;
        let d = 0.1 + pick(k, 6).abs() * 0.24;
        let spot = at + v(a.cos() * far * 1.05, d * 0.3, a.sin() * far * 0.9);
        let turn = yaw((k % 70) as f32) * roll(pick(k, 7));
        p.part(
            root,
            Box,
            toned(PALE, 0.88 + pick(k, 4) * 0.2),
            spot,
            v(d * 1.5, d * 0.7, d),
            turn,
        );
    }
}

/// Cristais novos, com a terra que levantaram ao nascer. `floor` é a altura do chão em
/// cada ponto: quem cairia num degrau não nasce.
pub fn sprouts(
    p: &mut Painter,
    root: At,
    at: Vec3,
    c: u32,
    seed: u32,
    floor: impl Fn(Vec3) -> f32,
) {
    let n = 5 + seed % 4;
    for i in 0..n {
        let k = noise((seed % 101) as i32 + 7, i as i32 * 5 + 2);
        let first = i == 0;
        let a = i as f32 * TAU / n as f32 + pick(k, 3) * 0.7;
        let out = v(a.cos(), 0., a.sin());
        let far = 0.5 + 0.8 * ((k >> 6) % 8) as f32 / 7.;
        let spot = at + if first { Vec3::ZERO } else { out * far };
        let spot = v(spot.x, floor(spot), spot.z);
        if (spot.y - at.y).abs() > 0.7 {
            continue;
        }
        // O do meio é o maior e está em pé. Os outros abrem para fora.
        let (h, lean) = if first {
            (0.6, 0.)
        } else {
            (
                0.28 + ((k >> 9) % 7) as f32 * 0.045,
                0.25 + pick(k, 2).abs() * 0.5,
            )
        };
        let gem = p.nest(
            root,
            spot,
            yaw(-a) * roll(-lean),
            v(h * 0.55, h * 1.25, h * 0.55),
        );
        let down = pitch(PI) * yaw(PI);
        for (y, tone, turn) in [(0.81, 1., Quat::IDENTITY), (0.03, 0.8, down)] {
            p.part(
                gem,
                Point,
                toned(c, tone) | GLOW,
                Vec3::Y * y,
                v(1., 0.78, 1.),
                turn,
            );
        }
        if i % 2 == 0 {
            let b = a + 1.4;
            let side = spot + v(b.cos(), 0., b.sin()) * h * 0.3;
            let bud = p.nest(
                root,
                side,
                yaw(-b) * roll(-0.6),
                v(h * 0.32, h * 0.7, h * 0.32),
            );
            p.piece(
                bud,
                Point,
                toned(c, 1.1) | GLOW,
                Vec3::Y * 0.4,
                v(1., 1.1, 1.),
            );
        }
        for j in 0..4 {
            let m = noise((k % 1000) as i32, j);
            let b = a + j as f32 * FRAC_PI_2;
            let d = h * (0.34 + pick(m, 2).abs() * 0.4);
            let clod = spot + v(b.cos() * h * 0.42, d * 0.22, b.sin() * h * 0.42);
            let brown = toned(0x7a5334, 0.85 + pick(m, 5) * 0.3) | PLASTER;
            p.part(
                root,
                Box,
                brown,
                clod,
                v(d * 1.3, d * 0.8, d),
                yaw(-b) * roll(-0.45),
            );
        }
    }
    p.lamp(root, at + Vec3::Y * 0.5, c, 60000., 0.);
}

/// Dois sulcos de roda carregada, com a beirada que o peso levantou. `ground` é a cor do
/// chão, e `floor`, a altura dele em cada ponto.
pub fn ruts(
    p: &mut Painter,
    root: At,
    at: Vec3,
    long: f32,
    ground: u32,
    floor: impl Fn(Vec3) -> f32,
) {
    let n = (long / 1.2).ceil().max(1.);
    let step = long / n;
    for i in 0..n as i32 {
        let z = (i as f32 + 0.5) * step - long / 2.;
        for (s, salt) in [(-1., 39), (1., 41)] {
            let k = noise(((at.z + z) * 7.).floor() as i32, salt);
            let spot = at + v(s * 1.3 + pick(k, 2) * 0.06, 0., z);
            let g = p.group(root, v(spot.x, floor(spot), spot.z), yaw(pick(k, 5) * 0.07));
            p.piece(
                g,
                Box,
                0x241a1c,
                Vec3::Y * 0.012,
                v(0.46, 0.024, step * 1.05),
            );
            p.piece(
                g,
                Box,
                0x120c10,
                v(-0.05 * s, 0.016, 0.),
                v(0.22, 0.026, step * 1.05),
            );
            for (e, b) in [(-1., 7u32), (1., 9)] {
                let h = 0.09 + ((k >> (b - 2)) % 5) as f32 * 0.022;
                let lip = toned(ground, 0.98 + pick(k, b) * 0.16);
                let size = v(0.17, h, step * (0.86 + pick(k, 9) * 0.2));
                p.part(
                    g,
                    Box,
                    lip,
                    v(e * 0.29, h * 0.36, pick(k, b - 4) * 0.2),
                    size,
                    roll(-e * 0.42),
                );
            }
            match k % 3 {
                0 => {
                    let d = 0.16 + pick(k, 11).abs() * 0.2;
                    let e = if k & 8 > 0 { 1. } else { -1. };
                    let spot = v(e * (0.46 + pick(k, 6) * 0.2), d * 0.25, pick(k, 3) * 0.8);
                    let turn = yaw((k % 90) as f32) * roll(0.3);
                    let chip = toned(ground, 0.9 + pick(k, 7) * 0.3);
                    p.part(g, Box, chip, spot, v(d * 1.5, d * 0.5, d), turn);
                }
                1 => {
                    let mud = toned(0x5e3e2c, 0.95 + pick(k, 5) * 0.2) | PLASTER;
                    let spot = v(s * (0.44 + pick(k, 9) * 0.16), 0.014, pick(k, 8) * 0.5);
                    p.part(g, Box, mud, spot, v(0.4, 0.028, 1.1), yaw(pick(k, 3) * 0.5));
                }
                _ => {}
            }
        }
    }
}

// ---------- canos ----------
/// Cobre velho, a cor de todo cano daqui.
const COPPER: u32 = 0x9c6a50;

/// Cano grosso de `a` até `b`. A ponta de cá entra no que estiver atrás dela. A de lá pousa
/// num cavalete, e onde há chão firme perto o cano ganha outros pelo caminho.
pub fn duct(p: &mut Painter, root: At, a: Vec3, b: Vec3, floor: impl Fn(Vec3) -> f32) {
    /// Largura do cano.
    const D: f32 = 1.24;
    let way = b - a;
    let long = way.length().max(0.1);
    let flat = yaw(way.x.atan2(way.z));
    // Aqui dentro o cano corre em Y, com -Z para cima.
    let g = p.group(root, a, flat * pitch(FRAC_PI_2 - (way.y / long).asin()));
    p.piece(
        g,
        Tube,
        COPPER,
        Vec3::Y * (long / 2. - 0.7),
        v(D, long + 1.4, D),
    );
    let n = (long / 3.).round().max(1.);
    let step = long / n;
    for i in 0..=n as i32 {
        let y = step * i as f32;
        p.piece(g, Tube, BRASS, Vec3::Y * y, v(D * 1.26, 0.22, D * 1.26));
        for j in 0..6 {
            let t = (j as f32 + 0.5) * TAU / 6.;
            let bolt = v(t.cos() * D * 0.57, y + 0.14, t.sin() * D * 0.57);
            p.piece(g, Box, GOLD, bolt, v(0.13, 0.08, 0.13));
        }
        if i == n as i32 {
            continue;
        }
        for e in [0.3, step - 0.3] {
            p.piece(
                g,
                Tube,
                0x7c5140,
                Vec3::Y * (y + e),
                v(D * 1.06, 0.14, D * 1.06),
            );
        }
        // A costura, por cima.
        p.piece(
            g,
            Box,
            0xb98a4a,
            v(0., y + step / 2., -D / 2.),
            v(0.16, step - 0.8, 0.06),
        );
    }
    let side = flat * Vec3::X * D * 0.6;
    for i in 1..=n as i32 {
        let q = a + way * (i as f32 / n);
        let foot = floor(q);
        let tall = q.y - foot;
        let even = |q: Vec3| (floor(q) - foot).abs() < 0.3;
        let firm = even(q - side) && even(q + side) && (0.8..=3.4).contains(&tall);
        if !firm {
            continue;
        }
        let s = p.group(root, v(q.x, foot, q.z), flat);
        let rest = tall - D / 2.;
        p.piece(
            s,
            Box,
            TIMBER | PLANK,
            Vec3::Y * (rest - 0.12),
            v(D * 1.3, 0.26, 0.5),
        );
        p.piece(s, Box, TIMBER | PLANK, Vec3::Y * 0.1, v(D * 1.4, 0.2, 0.56));
        for e in [-1., 1.] {
            p.part(
                s,
                Box,
                TIMBER | PLANK,
                v(e * D * 0.52, rest * 0.5, 0.),
                v(0.26, rest, 0.32),
                roll(e * 0.1),
            );
            p.part(
                s,
                Box,
                IRON,
                v(e * D * 0.56, tall - D * 0.16, 0.),
                v(0.12, D * 0.8, 0.32),
                roll(-e * 0.16),
            );
        }
    }
}

/// O giro que leva `Y` ao rumo da boca do cano de vapor: para o sul e um pouco para cima.
fn mouth() -> Quat {
    pitch(FRAC_PI_2 - 0.25)
}
/// Por onde o vapor sai de um cano de altura `h` com o pé em `at`, e para que lado.
pub fn spout(at: Vec3, h: f32) -> (Vec3, Vec3) {
    let way = mouth() * Vec3::Y;
    (at + Vec3::Y * h + way * 1.1, way)
}

/// Cano de vapor, em pé, com registro e uma janela de brasa. Quem solta o vapor é
/// [`super::cues::linger`].
pub fn vent(p: &mut Painter, root: At, at: Vec3, h: f32) {
    p.piece(
        root,
        Box,
        0x6b6f7c | PLATE,
        at + Vec3::Y * 0.1,
        v(1.3, 0.2, 1.3),
    );
    for (x, z) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
        p.piece(root, Tube, GOLD, at + v(x, 0.24, z), v(0.16, 0.1, 0.16));
    }
    p.piece(root, Tube, COPPER, at + Vec3::Y * h * 0.5, v(0.66, h, 0.66));
    for y in [0.32, h * 0.5, h - 0.5] {
        p.piece(root, Tube, BRASS, at + Vec3::Y * y, v(0.9, 0.16, 0.9));
    }
    let elbow = at + Vec3::Y * h;
    p.piece(root, Ball, COPPER, elbow, Vec3::splat(0.76));
    let n = p.group(root, elbow, mouth());
    for (c, y, d, long) in [
        (COPPER, 0.42, 0.62, 0.7),
        (BRASS, 0.5, 0.84, 0.14),
        (toned(COPPER, 1.1), 0.84, 0.86, 0.3),
        (BRASS, 1., 1.04, 0.14),
        (0x1c1216, 1.05, 0.8, 0.08),
    ] {
        p.piece(n, Tube, c, Vec3::Y * y, v(d, long, d));
    }
    // O registro, do lado que a câmera vê.
    let red = 0xd2503a;
    let w = p.group(root, at + v(0.33, h * 0.62, 0.), yaw(FRAC_PI_2 - 0.5));
    p.part(
        w,
        Tube,
        IRON,
        Vec3::Z * 0.14,
        v(0.14, 0.34, 0.14),
        pitch(FRAC_PI_2),
    );
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        p.part(
            w,
            Box,
            red,
            v(a.cos() * 0.3, a.sin() * 0.3, 0.3),
            v(0.09, 0.26, 0.09),
            roll(a),
        );
    }
    for a in [0.4, FRAC_PI_2 + 0.4] {
        p.part(w, Box, red, Vec3::Z * 0.3, v(0.56, 0.07, 0.06), roll(a));
    }
    let window = at + v(0., h * 0.27, 0.31);
    p.piece(root, Box, DARK, window, v(0.42, 0.5, 0.05));
    for y in [-0.14, 0., 0.14] {
        p.piece(
            root,
            Box,
            0xff7a2a | GLOW,
            window + v(0., y, 0.015),
            v(0.3, 0.07, 0.05),
        );
    }
    p.lamp(root, at + v(0., h * 0.3, 0.9), 0xff7a2a, 70000., 1.);
}

// ---------- o monte ----------
const RUST: [u32; 5] = [0x9a6248, 0x6d7488, 0xa9623c, 0x55607a, 0xb98a4a];

/// Engrenagem de sucata, deitada no plano XZ do grupo.
fn cog(p: &mut Painter, g: At, r: f32, c: u32) {
    for (c, y, d, h) in [
        (c, 0., 1.7, 0.16),
        (DARK, 0.02, 1.1, 0.16),
        (toned(c, 1.15), 0.05, 0.5, 0.18),
    ] {
        p.piece(g, Tube, c, Vec3::Y * y, v(r * d, h, r * d));
    }
    for i in 0..4 {
        let turn = yaw(i as f32 * TAU / 8. + 0.2);
        p.part(
            g,
            Box,
            toned(c, 1.1),
            Vec3::ZERO,
            v(r * 2.14, 0.15, r * 0.3),
            turn,
        );
    }
    p.part(
        g,
        Box,
        toned(c, 0.9),
        Vec3::Y * 0.03,
        v(r * 1.3, 0.14, r * 0.16),
        yaw(0.5),
    );
}

/// O monte grande, de 6,6 por 5 blocos, com o meio na origem de `g`. O lado cavado olha
/// para `Z`: um corte reto que deixa ver as camadas, e o chão raspado na frente dele.
pub fn heap(p: &mut Painter, g: At, seed: u32) {
    /// Altura, meia largura, fundura para trás, e onde fica o corte.
    const H: f32 = 3.1;
    const W: f32 = 3.3;
    const D: f32 = 3.4;
    const FACE: f32 = 1.5;
    // Quanto do monte ainda resta na altura `y`.
    let girth = |y: f32| (1. - (y.max(0.) / H).powf(1.7)).max(0.).sqrt();
    let draw = |of: u32, x: i32, y: i32| noise((seed % of) as i32 + x, y);
    // O miolo, prensado em camadas.
    let mut y = 0.;
    for (j, (h, c)) in [
        (0.5, 0x5e4438),
        (0.36, 0x7c8496),
        (0.55, 0x94583a),
        (0.34, 0x565e74),
        (0.5, 0xb07a48),
        (0.36, 0x6e5248),
        (0.4, 0x8a4e38),
    ]
    .into_iter()
    .enumerate()
    {
        let k = girth(y + h * 0.7);
        let face = FACE - y * 0.2 + pick(draw(64, j as i32 * 5, 1), 3) * 0.16;
        // Atrás ele arredonda.
        for (w, back) in [(1., 0.5), (0.72, 0.95)] {
            let deep = face + (D - FACE + 1.4) * k * back - 0.2;
            let spot = v(0., y + h / 2., face - 0.06 - deep / 2.);
            p.piece(
                g,
                Box,
                toned(c, 0.7) | ROCK,
                spot,
                v(W * 2. * k * w, h + 0.04, deep),
            );
        }
        let many = (W * 2. * k / 1.15).round().max(2.);
        let wide = W * 2. * k / many;
        let skin = if j % 2 == 1 { PLATE } else { ROCK };
        for i in 0..many as i32 {
            let q = draw(64, j as i32 * 11 + i, 3);
            let spot = v(
                (i as f32 + 0.5) * wide - W * k,
                y + h / 2.,
                face - 0.1 + pick(q, 4) * 0.16,
            );
            let size = v(wide * 1.02, h * (0.94 + pick(q, 7) * 0.12), 0.5);
            let c = toned(c, 0.88 + (q % 9) as f32 * 0.05) | skin;
            p.part(g, Box, c, spot, size, roll(pick(q, 6) * 0.07));
        }
        y += h;
    }
    // Pontas de coisa que o corte deixou de fora.
    for i in 0..14 {
        let k = draw(97, 5, i * 3 + 1);
        let y = 0.28 + (i * 5 % 14) as f32 / 14. * 2.2;
        let spot = v(
            pick(k, 2) * W * 1.7 * girth(y + 0.3),
            y,
            FACE + 0.16 - y * 0.2,
        );
        let c = RUST[(k >> 4) as usize % 5];
        let aim = pitch(FRAC_PI_2 + pick(k, 5) * 0.5) * roll(pick(k, 7) * 0.6);
        match i % 4 {
            0 => {
                let s = p.group(g, spot, aim);
                p.piece(s, Tube, c, Vec3::ZERO, v(0.42, 0.8, 0.42));
                p.piece(s, Tube, BRASS, Vec3::Y * 0.3, v(0.54, 0.12, 0.54));
                p.piece(s, Tube, 0x181218, Vec3::Y * 0.41, v(0.3, 0.02, 0.3));
            }
            1 => {
                let turn = pitch(pick(k, 5) * 0.5 + 0.15) * roll(pick(k, 7) * 0.5);
                p.part(g, Box, c | PLATE, spot, v(1.3, 0.1, 0.8), turn);
            }
            2 => {
                let s = p.group(g, spot, aim);
                cog(p, s, 0.46 + pick(k, 3) * 0.16, c);
            }
            _ => {
                let turn = yaw(pick(k, 4)) * pitch(pick(k, 6) * 0.6);
                p.part(g, Box, c, spot, v(0.17, 0.17, 1.2), turn);
            }
        }
    }
    // A encosta, dos lados e atrás: o que escorreu por cima.
    for i in 0..40 {
        let k = draw(89, 11, i);
        let (row, along) = (i / 10, (i % 10) as f32 + 0.5 + pick(k, 3) * 0.8);
        let a = PI * (1.08 * along / 10. - 0.04);
        let y: f32 = [0.12, 0.75, 1.5, 2.35][row as usize] + pick(k, 5) * 0.4;
        let r = girth(y);
        let spot = v(
            a.cos() * W * r,
            y.max(0.1),
            FACE - 0.5 - a.sin() * (D - 0.5) * r,
        );
        let up = v(a.cos() / W, 0.12 + y.max(0.) * 0.16, -a.sin() / D).normalize();
        let slope = Quat::from_rotation_arc(Vec3::Y, up);
        let lay = slope * yaw((k % 60) as f32) * pitch(pick(k, 8) * 0.5);
        let c = toned(RUST[(k >> 6) as usize % 5], 0.9 + pick(k, 9) * 0.24);
        match (i * 7 + row) % 6 {
            0 | 1 => p.part(g, Box, c | PLATE, spot + up * 0.05, v(1.35, 0.1, 0.95), lay),
            2 => {
                let s = p.group(g, spot + up * 0.12, lay);
                p.piece(s, Tube, c, Vec3::ZERO, v(1.05, 0.24, 1.05));
                p.piece(s, Tube, DARK, Vec3::Y * 0.02, v(0.42, 0.26, 0.42));
            }
            3 => {
                let turn = lay * roll(FRAC_PI_2);
                p.part(g, Tube, c, spot + up * 0.14, v(0.36, 1.8, 0.36), turn);
            }
            4 => {
                let s = p.group(g, spot + up * 0.12, lay);
                cog(p, s, 0.56 + pick(k, 4) * 0.2, c);
            }
            _ => p.part(g, Box, c | PLATE, spot + up * 0.1, v(0.7, 0.56, 0.64), lay),
        }
    }
    // Chapas soltas em cima, para o alto não ficar reto.
    for i in 0..6 {
        let k = draw(83, 0, i + 60);
        let c = toned(RUST[(k >> 6) as usize % 5], 0.9 + pick(k, 9) * 0.2) | PLATE;
        let spot = v(
            pick(k, 2) * 2.6,
            H - 0.06 + pick(k, 4) * 0.2,
            0.4 + pick(k, 5) * 2.,
        );
        let turn = yaw((k % 60) as f32) * pitch(pick(k, 7) * 0.8) * roll(pick(k, 8) * 0.7);
        p.part(g, Box, c, spot, v(1.2, 0.16, 0.9), turn);
    }
    // Um rodão, uma viga e um cano no alto: é por eles que se reconhece de longe.
    let wheel = p.group(g, v(-0.9, 2.75, 0.3), yaw(-0.35) * pitch(1.2) * roll(0.25));
    cog(p, wheel, 1.15, 0xc09048);
    let beam = p.group(g, v(1.3, 2.7, 0.1), roll(-0.75) * pitch(-0.25));
    for x in [-0.14, 0.14] {
        p.piece(beam, Box, 0x6d7488 | PLATE, v(x, 0., 0.), v(0.08, 3., 0.34));
    }
    p.piece(beam, Box, 0x55607a, Vec3::ZERO, v(0.24, 2.96, 0.08));
    p.part(
        g,
        Tube,
        0x9a6248,
        v(0.2, 3., -0.6),
        v(0.46, 2.6, 0.46),
        yaw(0.6) * roll(1.15),
    );
    // O chão raspado, com os riscos da pá e o que ela deixou cair.
    p.piece(
        g,
        Box,
        0x70493a | PLASTER,
        v(0., 0.012, 2.5),
        v(5.6, 0.024, 1.9),
    );
    p.piece(
        g,
        Box,
        0x7e5642 | PLASTER,
        v(0.3, 0.018, 2.8),
        v(4.4, 0.036, 1.9),
    );
    for i in 0..8 {
        let k = draw(71, 0, i + 20);
        let spot = v(
            (i as f32 - 3.5) * 0.66 + pick(k, 2) * 0.2,
            0.036,
            2.75 + pick(k, 5) * 0.5,
        );
        p.part(
            g,
            Box,
            0x4c322a,
            spot,
            v(0.1, 0.014, 1.3 + pick(k, 7) * 0.7),
            yaw(pick(k, 4) * 0.16),
        );
    }
    for i in 0..7 {
        let k = draw(61, 2, i + 40);
        let d = 0.24 + pick(k, 2).abs() * 0.36;
        let spot = v(pick(k, 4) * 6.2, d * 0.3, 2. + pick(k, 8).abs() * 2.6);
        let turn = yaw((k % 50) as f32) * roll(pick(k, 6) * 0.6);
        p.part(
            g,
            Box,
            RUST[k as usize % 5] | PLATE,
            spot,
            v(d * 1.6, d * 0.5, d),
            turn,
        );
    }
}

// ---------- o molde ----------
/// Altura do molde, meio lado dele, e quanto a cava afunda.
const TALL: f32 = 3.;
const HALF: f32 = 4.5;
const DEEP: f32 = 1.35;
const STONE: u32 = 0x7c6a72;
/// O contorno da cava, que é o Relicário deitado e visto de lado: a ponta, a tampa larga,
/// as colunas e a base. `y` cresce para a base.
const CAVE: [Vec2; 16] = [
    Vec2::new(-0.5, -3.3),
    Vec2::new(-0.5, -3.9),
    Vec2::new(0.5, -3.9),
    Vec2::new(0.5, -3.3),
    Vec2::new(2.75, -3.3),
    Vec2::new(2.75, -1.8),
    Vec2::new(2.4, -1.8),
    Vec2::new(2.4, 1.5),
    Vec2::new(3.35, 1.5),
    Vec2::new(3.35, 3.4),
    Vec2::new(-3.35, 3.4),
    Vec2::new(-3.35, 1.5),
    Vec2::new(-2.4, 1.5),
    Vec2::new(-2.4, -1.8),
    Vec2::new(-2.75, -1.8),
    Vec2::new(-2.75, -3.3),
];
/// A pedra que sobra entre a gema e a coluna da direita. A da esquerda é o espelho.
const ISLE: [Vec2; 5] = [
    Vec2::new(0.3, -1.8),
    Vec2::new(1.45, -0.15),
    Vec2::new(0.3, 1.5),
    Vec2::new(1.85, 1.5),
    Vec2::new(1.85, -1.8),
];

/// Um pedaço reto da pedra do molde, do chão até `h`.
fn slab(p: &mut Painter, g: At, x: [f32; 2], z: [f32; 2], h: f32) {
    let k = 0.96 + (noise((x[0] * 7.) as i32, (z[0] * 5.) as i32) % 9) as f32 * 0.01;
    let spot = v((x[0] + x[1]) / 2., h / 2., (z[0] + z[1]) / 2.);
    let size = v((x[1] - x[0]).abs(), h, (z[1] - z[0]).abs());
    p.piece(g, Box, toned(STONE, k) | SLATE, spot, size);
}

/// A beirada de metal que escorreu e esfriou, e a parede queimada embaixo dela.
fn brim(p: &mut Painter, g: At, line: &[Vec2]) {
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let way = b - a;
        let (mid, long) = ((a + b) / 2., way.length());
        let edge = p.group(g, v(mid.x, 0., mid.y), yaw(way.x.atan2(way.y)));
        // A beira do leste abre no canal por onde o metal entrou.
        let open = a.x > 3. && b.x > 3.;
        let (rims, top) = if open {
            (vec![(-0.65, 0.6), (0.65, 0.6)], 0.6)
        } else {
            (vec![(0., long)], 0.14)
        };
        for (z, long) in rims {
            p.piece(
                edge,
                Box,
                0xc8c2c4 | PLATE,
                v(0., TALL + 0.01, z),
                v(0.17, 0.08, long + 0.14),
            );
        }
        let wall = v(0., TALL - (top + DEEP) / 2., 0.);
        p.piece(edge, Box, 0x1a1013, wall, v(0.1, DEEP - top, long + 0.08));
    }
}

/// Molde gigante, aberto e vazio, com o meio na origem de `g` e a base do Relicário para
/// `Z`. Visto de cima, a cava tem a silhueta dele.
pub fn mold(p: &mut Painter, g: At) {
    let floor = TALL - DEEP;
    p.piece(
        g,
        Box,
        0x1c1216 | BASALT,
        v(0., floor / 2., -0.2),
        v(7.4, floor, 7.8),
    );
    slab(p, g, [-HALF, HALF], [-HALF, -3.9], TALL);
    slab(p, g, [-HALF, HALF], [3.4, HALF], TALL);
    slab(p, g, [-HALF, -3.35], [1.5, 3.4], TALL);
    slab(p, g, [3.35, HALF], [1.5, 2.1], TALL);
    slab(p, g, [3.35, HALF], [2.8, 3.4], TALL);
    slab(p, g, [3.3, HALF], [2.1, 2.8], TALL - 0.6);
    for s in [-1., 1.] {
        for (from, to, z) in [
            (0.5, HALF, [-3.9, -3.3]),
            (2.75, HALF, [-3.3, -1.8]),
            (2.4, HALF, [-1.8, 1.5]),
            (1.45, 1.85, [-1.8, 1.5]),
        ] {
            slab(p, g, [s * from, s * to], z, TALL);
        }
        // Em volta da gema: degraus por trás, e a aresta em viés na frente deles.
        for e in [-1., 1.] {
            for j in 0..3 {
                let (near, far) = (1.65 - j as f32 * 0.45, 1.2 - j as f32 * 0.45);
                let from = 0.3 + 1.15 * (1.65 - far) / 1.65;
                let z = [e * near - 0.15, e * far - 0.15];
                slab(p, g, [s * from, s * 1.5], z, TALL);
            }
            let way = v(s * 1.15, 0., -e * 1.65);
            let long = way.length();
            let out = v(s * 1.65, 0., e * 1.15) / long;
            let tip = v(s * 0.3, TALL / 2., e * 1.65 - 0.15);
            let spot = tip + way * (0.5 + 0.15 / long) + out * 0.2;
            let turn = yaw(way.x.atan2(way.z));
            p.part(g, Box, STONE | SLATE, spot, v(0.4, TALL, long - 0.3), turn);
        }
    }
    brim(p, g, &CAVE);
    brim(p, g, &ISLE);
    brim(p, g, &ISLE.map(|c| Vec2::new(-c.x, c.y)));
    // Restos de brasa, nos cantos do fundo.
    for (x, z, wide, deep) in [
        (-2.75, 1.85, 1., 0.5),
        (-0.7, 1.75, 0.5, 0.4),
        (1.6, 1.8, 1.1, 0.45),
        (-2.35, -3.05, 0.7, 0.4),
        (1.35, -3.05, 1., 0.35),
        (-0.75, -0.5, 0.5, 0.6),
        (-2.15, 0.2, 0.35, 1.1),
    ] {
        let spot = v(x, floor + 0.02, z);
        p.piece(g, Box, 0xd8602c | MAGMA | GLOW, spot, v(wide, 0.05, deep));
        let coal = spot + v(wide * 0.2, 0.09, -deep * 0.14);
        p.part(
            g,
            Box,
            0xe85a20 | GLOW,
            coal,
            v(0.2, 0.14, 0.16),
            yaw(x * 3.),
        );
    }
    // O canal, a bica e o metal que pingou para fora. Tudo a menos de um bloco da beira.
    let y = TALL - 0.6;
    let cold = 0xa7a5b0;
    p.piece(
        g,
        Box,
        toned(STONE, 0.92) | SLATE,
        v(HALF + 0.4, y - 0.22, 2.45),
        v(0.9, 0.44, 1.3),
    );
    for s in [-1., 1.] {
        p.piece(
            g,
            Box,
            toned(STONE, 1.04) | SLATE,
            v(HALF + 0.37, y + 0.2, 2.45 + s * 0.5),
            v(0.84, 0.5, 0.28),
        );
    }
    p.piece(
        g,
        Box,
        cold | PLATE,
        v(HALF - 0.2, y + 0.03, 2.45),
        v(2.1, 0.08, 0.5),
    );
    p.piece(g, Box, cold, v(HALF + 0.88, y - 0.4, 2.4), v(0.1, 0.9, 0.4));
    p.piece(
        g,
        Box,
        toned(cold, 1.08),
        v(HALF + 0.9, y - 0.95, 2.3),
        v(0.1, 0.8, 0.18),
    );
    p.piece(g, Tube, cold, v(HALF + 0.52, 0.05, 2.35), v(0.94, 0.1, 1.1));
    // Cintas de ferro com rebites, nos quatro lados. No da bica, elas param antes dela.
    for side in 0..4 {
        let f = p.group(g, Vec3::ZERO, yaw(side as f32 * FRAC_PI_2));
        let spill = side == 1;
        let (x, long) = if spill {
            (1.2, 6.7)
        } else {
            (0., HALF * 2. + 0.2)
        };
        p.piece(
            f,
            Box,
            0x343a50 | PLATE,
            v(0., 0.5, HALF + 0.05),
            v(HALF * 2. + 0.2, 0.36, 0.12),
        );
        p.piece(
            f,
            Box,
            0x343a50 | PLATE,
            v(x, 2.3, HALF + 0.05),
            v(long, 0.36, 0.12),
        );
        for x in [-2.9, 0., 2.9] {
            if spill && x < -1. {
                continue;
            }
            p.piece(
                f,
                Box,
                0x474d66 | PLATE,
                v(x, TALL / 2., HALF + 0.07),
                v(0.46, TALL + 0.04, 0.16),
            );
            p.piece(
                f,
                Box,
                0x474d66 | PLATE,
                v(x, TALL + 0.03, HALF - 0.3),
                v(0.46, 0.1, 0.74),
            );
            for y in [0.5, 2.3] {
                p.piece(f, Box, GOLD, v(x, y, HALF + 0.17), v(0.2, 0.2, 0.08));
            }
        }
        p.piece(
            f,
            Box,
            0x343a50 | PLATE,
            v(HALF - 0.4, TALL + 0.03, HALF - 0.4),
            v(1., 0.1, 1.),
        );
    }
    for (x, z, lumens) in [(-1.6, 2.4, 60000.), (0., -2.4, 44000.)] {
        p.lamp(g, v(x, TALL - 0.4, z), 0xff5a20, lumens, 1.);
    }
}
