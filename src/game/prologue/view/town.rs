//! As construções da cidade, peça a peça: casas, taverna, oficina, as duas guildas, a
//! torre do relógio e os quatro cristais partidos. São as mesmas que se veem do alto da
//! montanha: `vista/city.rs` faz a maquete com elas.
//!
//! A planta põe um bloco por dentro de cada casa, para as regras e a sombra. Daqui sai a
//! casca: cada construção tem o zero no meio dela, no chão da rua, e a frente em `+z`.
//! Com o Veio do bairro solto, as janelas, os postes e o cristal dele acendem.
use super::{indoors, relics};
use crate::game::{
    prologue::rooms::Build,
    visuals::{
        art::{Shape::*, *},
        scenery::*,
        surfaces::*,
    },
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

/// Grossura da casca.
const SKIN: f32 = 0.12;
/// Quanto o telhado passa da parede, na frente e dos lados.
const EAVE: f32 = 0.6;
const VERGE: f32 = 0.45;

const GLASS_DARK: u32 = 0x2a3340;
const CANDLE: u32 = 0xffc46a | GLOW;
const FIELDSTONE: u32 = 0x9a918b | BRICK;
const ASHLAR: u32 = 0xb4aeb2;
const BRONZED: u32 = 0x9a6b42;
const COPPER: u32 = 0x5f9186;
const SOOT: u32 = 0x3a3434;
/// A cor de cada Veio: Fogo, Água, Terra e Ar.
pub const VEINS: [u32; 4] = [0xe8604c, 0x4f9fe8, 0x5cc27a, 0xdfe8f6];

/// Um sorteio de 0 a 1 tirado de `n`. Cada `k` dá outro.
fn luck(n: u32, k: i32) -> f32 {
    (noise(n as i32, k * 37 + 11) % 1000) as f32 / 999.
}
fn among<T: Copy>(n: u32, k: i32, all: &[T]) -> T {
    all[noise(n as i32, k * 53 + 5) as usize % all.len()]
}
/// A caminho de outra cor, sem mexer na textura.
pub fn mixed(c: u32, to: u32, k: f32) -> u32 {
    let part = |s: u32| {
        let (a, b) = (((c >> s) & 255) as f32, ((to >> s) & 255) as f32);
        ((a + (b - a) * k).round() as u32) << s
    };
    (c & !0xffffff) | part(16) | part(8) | part(0)
}

/// O que cada construção precisa saber de onde está.
#[derive(Clone, Copy)]
pub struct Place {
    pub at: Vec3,
    /// De qual Veio é o bairro, e se ele já está solto.
    pub vein: usize,
    pub lit: bool,
    /// Antes da catástrofe: os cristais estão inteiros, e o relógio, aceso.
    pub whole: bool,
    pub seed: u32,
}

pub fn raise(p: &mut Painter, root: At, place: Place, build: Build) {
    let g = p.group(root, place.at, Quat::IDENTITY);
    match build {
        Build::Home(size, gable) => home(p, g, place, size, gable),
        Build::Tavern => tavern(p, g, place),
        Build::Workshop => workshop(p, g, place),
        Build::Order => order(p, g, place),
        Build::Conclave => conclave(p, g, place),
        Build::Clock => clock(p, g, place.whole),
        Build::Shard if place.whole => crystal(p, g, place),
        Build::Shard => shard(p, g, place),
        Build::Lamp => lamp(p, g, place),
        Build::Turret(roof) => turret(p, g, roof),
        Build::Tree => {
            let hues = if place.lit {
                LEAVES
            } else {
                [0x8a7f66, 0x7c735f, 0x94856a, 0x858260]
            };
            let small = p.nest(g, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.74));
            oak_in(p, small, Vec3::ZERO, place.seed, hues);
        }
        Build::Gate => gatehouse(p, g),
        Build::Tunnel => tunnel(p, g),
        Build::Dummy => dummy(p, g, place.seed),
        Build::Rack => rack(p, g),
        Build::Boat => boat(p, g),
        Build::Fence(long, turn) => fence(p, g, long, turn),
        Build::Stockade(long, turn) => stockade(p, g, long, turn, place.seed),
        Build::Notices => notices(p, g),
        Build::Hatch => hatch(p, g),
        Build::Crops(wide) => crops(p, g, wide, place.lit),
        Build::Well => well(p, g),
        Build::Logs => logs(p, g, place.seed),
        Build::Stall(c) => stall(p, g, c, place.seed),
        Build::Bench => bench(p, g),
        Build::Inn => indoors::inn(p, g),
        Build::Atelier => indoors::atelier(p, g),
        Build::Vault => indoors::vault(p, g),
    }
}

// ---------- paredes ----------
/// Uma parede vista de frente, com o zero no meio do pé e `z` para fora: a da frente, a do
/// leste e a do oeste. Da do norte a câmera só vê o telhado.
fn face(p: &mut Painter, g: At, w: f32, d: f32, k: usize) -> (At, f32) {
    match k {
        0 => (p.group(g, v(0., 0., d / 2.), Quat::IDENTITY), w),
        1 => (p.group(g, v(w / 2., 0., 0.), yaw(FRAC_PI_2)), d),
        _ => (p.group(g, v(-w / 2., 0., 0.), yaw(-FRAC_PI_2)), d),
    }
}

/// Vão na parede da frente: o meio, a largura e a altura.
type Gap = Option<(f32, f32, f32)>;

/// A casca de um andar.
fn shell(p: &mut Painter, g: At, (w, d): (f32, f32), (y0, y1): (f32, f32), c: u32, gap: Gap) {
    for k in 0..3 {
        let (f, long) = face(p, g, w, d, k);
        let long = if k == 0 { long + SKIN * 2. } else { long };
        let mut slab = |x0: f32, x1: f32, a: f32, b: f32| {
            if x1 - x0 > 0.02 && b - a > 0.02 {
                let at = v((x0 + x1) / 2., (a + b) / 2., SKIN / 2.);
                p.piece(f, Box, c, at, v(x1 - x0, b - a, SKIN));
            }
        };
        let half = long / 2.;
        match gap.filter(|g| k == 0 && g.2 > y0) {
            Some((x, wide, high)) => {
                slab(-half, x - wide / 2., y0, y1);
                slab(x + wide / 2., half, y0, y1);
                slab(x - wide / 2., x + wide / 2., high.min(y1), y1);
            }
            None => slab(-half, half, y0, y1),
        }
    }
}

/// Madeira à mostra: barrotes, esteios e escoras nas pontas. Devolve o meio de cada pano.
fn beams(p: &mut Painter, f: At, long: f32, (y0, y1): (f32, f32), c: u32) -> Vec<f32> {
    let c = c | PLANK;
    let n = (long / 1.9).round().max(2.) as i32;
    let bay = long / n as f32;
    let z = SKIN + 0.03;
    for y in [y0 + 0.1, y1 - 0.1] {
        p.piece(f, Box, c, v(0., y, z), v(long + 0.3, 0.22, 0.16));
    }
    for i in 0..=n {
        let x = -long / 2. + bay * i as f32;
        p.piece(f, Box, c, v(x, (y0 + y1) / 2., z), v(0.2, y1 - y0, 0.14));
    }
    for s in [-1., 1.] {
        let (high, wide) = (y1 - y0 - 0.5, bay - 0.24);
        let turn = roll(s * wide.atan2(high));
        let at = v(s * (long - bay) / 2., (y0 + y1) / 2., z - 0.02);
        p.part(f, Box, c, at, v(0.15, high.hypot(wide), 0.1), turn);
    }
    (0..n)
        .map(|i| -long / 2. + bay * (i as f32 + 0.5))
        .collect()
}

/// Como está uma janela.
#[derive(Clone, Copy, PartialEq)]
enum Pane {
    Dark,
    Lit,
    Boarded,
}

/// Janela com caixilho e peitoril. Com `shutter`, tem folhas dessa cor dos lados.
fn window(p: &mut Painter, f: At, at: Vec2, size: Vec2, trim: u32, shutter: u32, pane: Pane) {
    let w = p.group(f, v(at.x, at.y, SKIN), Quat::IDENTITY);
    let (x, y) = (size.x, size.y);
    let trim = trim | PLANK;
    p.piece(w, Box, trim, Vec3::Z * 0.03, v(x + 0.26, y + 0.26, 0.14));
    let c = if pane == Pane::Lit {
        CANDLE
    } else {
        GLASS_DARK
    };
    p.piece(w, Box, c, Vec3::Z * 0.08, v(x, y, 0.1));
    if pane == Pane::Boarded {
        for (k, tilt) in [(-0.3, 0.12), (0.02, -0.2), (0.33, 0.07)] {
            let c = toned(0x8a7560, 0.9 + k * 0.3) | PLANK;
            let at = v(0., y * k, 0.17);
            p.part(w, Box, c, at, v(x + 0.5, 0.26, 0.07), roll(tilt));
        }
        return;
    }
    p.piece(w, Box, trim, Vec3::Z * 0.13, v(0.07, y, 0.05));
    p.piece(w, Box, trim, v(0., y * 0.1, 0.13), v(x, 0.07, 0.05));
    p.piece(
        w,
        Box,
        trim,
        v(0., -y / 2. - 0.16, 0.13),
        v(x + 0.44, 0.13, 0.28),
    );
    if shutter != 0 {
        for s in [-1., 1.] {
            let at = v(s * (x / 2. + 0.33), 0., 0.06);
            p.piece(w, Box, shutter | PLANK, at, v(0.4, y + 0.14, 0.09));
            for k in [-0.3, 0.3] {
                p.piece(
                    w,
                    Box,
                    toned(shutter, 0.72),
                    at + v(0., y * k, 0.05),
                    v(0.36, 0.08, 0.04),
                );
            }
        }
    }
}

/// Porta fechada, só de ver, ou a folha aberta de uma em que se entra.
fn door(p: &mut Painter, f: At, x: f32, (w, h): (f32, f32), c: u32, trim: u32, open: bool) {
    let d = p.group(f, v(x, 0., SKIN), Quat::IDENTITY);
    let trim = trim | PLANK;
    for s in [-1., 1.] {
        p.piece(
            d,
            Box,
            trim,
            v(s * (w / 2. + 0.11), h / 2., 0.04),
            v(0.24, h, 0.24),
        );
    }
    p.piece(d, Box, trim, v(0., h + 0.12, 0.05), v(w + 0.7, 0.28, 0.3));
    let (at, turn) = if open {
        (v(-w / 2. + 0.06, h / 2., -0.5), yaw(-1.45))
    } else {
        p.piece(d, Box, SOOT, v(0., h / 2., -0.02), v(w, h, 0.06));
        (v(0., h / 2., 0.03), Quat::IDENTITY)
    };
    let leaf = p.group(d, at, turn);
    let boards = (w / 0.34).round().max(2.) as i32;
    for i in 0..boards {
        let wide = w / boards as f32;
        let x = -w / 2. + wide * (i as f32 + 0.5);
        let k = 0.9 + 0.1 * (i % 3) as f32;
        p.piece(
            leaf,
            Box,
            toned(c, k) | PLANK,
            v(x, 0., 0.),
            v(wide - 0.03, h - 0.04, 0.1),
        );
    }
    for y in [-0.3, 0.3] {
        p.piece(
            leaf,
            Box,
            IRON,
            v(-w * 0.08, h * y, 0.07),
            v(w * 0.8, 0.1, 0.05),
        );
    }
    p.piece(
        leaf,
        Ball,
        BRASS,
        v(w * 0.34, -0.06, 0.12),
        Vec3::splat(0.15),
    );
    if open {
        // Do vão só se vê o escuro de dentro.
        p.piece(
            d,
            Box,
            0x1b1715,
            v(0., h / 2. + 0.3, -1.08),
            v(w + 0.1, h + 0.6, 0.1),
        );
    }
}

// ---------- telhado ----------
/// Telhado de duas águas, com a cumeeira em `x`, em fiadas que se cobrem. `holes` é quantas
/// telhas faltam, de 0 a 1.
#[allow(clippy::too_many_arguments)]
fn roof(
    p: &mut Painter,
    g: At,
    (w, d): (f32, f32),
    y: f32,
    rise: f32,
    (tile, wall, trim): (u32, u32, u32),
    seed: u32,
    holes: f32,
) {
    // O oitão, que a água do telhado cobre.
    p.part(
        g,
        Wedge,
        wall,
        v(0., y + rise / 2., 0.),
        v(d + SKIN, rise, w + SKIN * 1.6),
        yaw(FRAC_PI_2),
    );
    let (run, lean) = (d / 2. + EAVE, rise.atan2(d / 2.));
    let long = run / lean.cos();
    let wide = w + VERGE * 2.;
    let top = y + rise + 0.06;
    for s in [1., -1.] {
        let side = p.group(
            g,
            v(0., top, 0.),
            yaw(if s > 0. { 0. } else { TAU / 2. }) * pitch(lean),
        );
        // A água do norte quase não aparece: basta uma peça.
        if s < 0. {
            let at = v(0., 0.04, long / 2.);
            p.piece(side, Box, toned(tile, 0.9) | ROOF, at, v(wide, 0.16, long));
        } else {
            let rows = (long / 0.82).round().max(3.) as i32;
            let step = long / rows as f32;
            p.piece(
                side,
                Box,
                toned(trim, 0.6) | PLANK,
                v(0., -0.05, long / 2.),
                v(wide - 0.1, 0.1, long - 0.05),
            );
            for r in 0..rows {
                // Cada fiada se parte noutro lugar.
                let cut = (luck(seed + r as u32, 3) - 0.5) * wide * 0.5;
                for (k, (a, b)) in [(-wide / 2., cut), (cut, wide / 2.)]
                    .into_iter()
                    .enumerate()
                {
                    let n = seed * 7 + r as u32 * 2 + k as u32;
                    if luck(n, 5) < holes {
                        continue;
                    }
                    let tone = 0.88 + 0.22 * luck(n, 8);
                    let at = v((a + b) / 2., 0.07, step * (r as f32 + 0.5) + 0.05);
                    p.part(
                        side,
                        Box,
                        toned(tile, tone) | ROOF,
                        at,
                        v(b - a - 0.02, 0.13, step + 0.16),
                        pitch(-0.09),
                    );
                }
            }
        }
        for x in [-1., 1.] {
            let at = v(x * (wide / 2. - 0.02), 0.02, long / 2.);
            p.piece(side, Box, trim | PLANK, at, v(0.16, 0.34, long + 0.06));
        }
    }
    p.piece(
        g,
        Box,
        toned(tile, 0.78) | ROOF,
        v(0., top + 0.12, 0.),
        v(wide + 0.1, 0.24, 0.46),
    );
}

/// Chaminé de tijolo, com o pé escondido no telhado.
fn chimney(p: &mut Painter, g: At, at: Vec3, tall: f32, wide: f32) {
    let c = 0x94705f | BRICK;
    p.piece(g, Box, c, at + Vec3::Y * tall / 2., v(wide, tall, wide));
    p.piece(
        g,
        Box,
        0x8a8380 | SLATE,
        at + Vec3::Y * (tall + 0.08),
        v(wide + 0.3, 0.2, wide + 0.3),
    );
    p.piece(
        g,
        Box,
        SOOT,
        at + Vec3::Y * (tall + 0.2),
        v(wide * 0.6, 0.16, wide * 0.6),
    );
}

/// Janela de sótão, no meio da água da frente.
fn dormer(p: &mut Painter, g: At, at: Vec3, (tile, wall, trim): (u32, u32, u32), pane: Pane) {
    let d = p.group(g, at, Quat::IDENTITY);
    p.piece(d, Box, wall, v(0., 0.55, -0.8), v(1.5, 1.3, 1.8));
    let front = p.group(d, v(0., 0., 0.1), Quat::IDENTITY);
    window(
        p,
        front,
        Vec2::new(0., 0.62),
        Vec2::new(0.8, 0.8),
        trim,
        0,
        pane,
    );
    for s in [-1., 1.] {
        p.part(
            d,
            Box,
            toned(tile, 0.96) | ROOF,
            v(s * 0.5, 1.5, -0.75),
            v(1.35, 0.14, 2.3),
            roll(-s * 0.72),
        );
    }
}

// ---------- casas ----------
const PLASTERS: [u32; 6] = [0xcfc4b2, 0xc2b6a6, 0xcbb696, 0xb9bab6, 0xd6c5b2, 0xb7a89a];
const TIMBERS: [u32; 3] = [0x5f4636, 0x52433b, 0x6e4c38];
const TILES: [u32; 5] = [0x96584a, 0x7a5f5c, 0x56617a, 0x866a4c, 0x64705f];
const SHUTTERS: [u32; 5] = [0x5b7480, 0x8a5a4a, 0x6a7a58, 0x7c6a86, 0x8d7a50];

/// Casa de morador. Alta, tem o térreo de pedra e o sobrado de madeira, um pouco para a
/// frente. Baixa, é uma casinha de aldeão. `gable` vira o oitão para a rua.
fn home(p: &mut Painter, g: At, place: Place, (w, d, tall): (f32, f32, f32), gable: bool) {
    let n = place.seed;
    let wall = among(n, 1, &PLASTERS) | PLASTER;
    let trim = among(n, 2, &TIMBERS);
    let tile = among(n, 3, &TILES);
    let shutter = among(n, 4, &SHUTTERS);
    let pane = |k: i32| {
        if place.lit && luck(n, 40 + k) < 0.75 {
            Pane::Lit
        } else {
            Pane::Dark
        }
    };
    let two = tall > 3.;
    let base = if two { 2.25 } else { 0.45 };
    shell(p, g, (w + 0.1, d + 0.1), (0., 0.4), 0x847c79 | BRICK, None);
    if two {
        shell(p, g, (w, d), (0.4, base), FIELDSTONE, None);
    }
    // O sobrado avança sobre a rua, em cima de mãos-francesas.
    let out = if two { 0.36 } else { 0. };
    let up = p.group(g, v(0., 0., out / 2.), Quat::IDENTITY);
    let size = (w, d + out);
    shell(p, up, size, (base, tall), wall, None);
    if two {
        for x in [-0.46, -0.15, 0.15, 0.46] {
            p.piece(
                g,
                Box,
                trim | PLANK,
                v(x * w, base - 0.16, d / 2. + out / 2.),
                v(0.2, 0.3, out + 0.3),
            );
        }
    }
    let mut bays = vec![];
    for k in 0..3 {
        let (f, long) = face(p, up, size.0, size.1, k);
        let found = beams(p, f, long, (base, tall), trim);
        if k == 0 {
            bays = found;
        } else if k == 1 {
            // Do lado, uma janela só.
            let at = Vec2::new(found[found.len() / 2], (base + tall) / 2. + 0.05);
            let high = (tall - base - 0.95).min(1.);
            if high > 0.4 {
                window(p, f, at, Vec2::new(0.7, high), trim, 0, pane(9));
            }
        }
    }
    let side = if luck(n, 6) < 0.5 { -1. } else { 1. };
    let (f, _) = face(p, g, w, d, 0);
    let way = side * w * 0.2;
    let wood = among(n, 7, &[0x86603f, 0x6f7a6a, 0x7a5a5a, 0x5f6f80]);
    door(p, f, way, (1.15, 1.95), wood, trim, false);
    p.piece(
        f,
        Box,
        0x9a9490 | SLATE,
        v(way, 0.09, 0.5),
        v(1.7, 0.18, 0.8),
    );
    if two {
        let at = Vec2::new(-side * w * 0.24, 1.35);
        window(p, f, at, Vec2::new(1., 0.95), trim, shutter, pane(0));
        let (f, _) = face(p, up, size.0, size.1, 0);
        for (k, x) in bays.iter().enumerate() {
            // Nos panos das pontas ficam as escoras.
            if k == 0 || k + 1 == bays.len() {
                continue;
            }
            let at = Vec2::new(*x, (base + tall) / 2. + 0.04);
            let high = (tall - base - 0.62).min(1.1);
            window(p, f, at, Vec2::new(0.8, high), trim, 0, pane(k as i32 + 1));
        }
    } else {
        let at = Vec2::new(-side * w * 0.24, tall * 0.58);
        window(p, f, at, Vec2::new(0.85, 0.8), trim, shutter, pane(0));
    }
    let look = (tile, toned(wall, 0.94), trim);
    let (along, across) = if gable { (size.1, w) } else { (w, size.1) };
    let rise = across * if gable { 0.52 } else { 0.44 };
    let lid = p.group(up, Vec3::ZERO, yaw(if gable { -FRAC_PI_2 } else { 0. }));
    roof(p, lid, (along, across), tall, rise, look, n, 0.);
    if gable {
        let front = p.group(up, v(0., 0., size.1 / 2. + 0.06), Quat::IDENTITY);
        for (x, h) in [
            (0., rise * 0.9),
            (-w * 0.22, rise * 0.5),
            (w * 0.22, rise * 0.5),
        ] {
            p.piece(
                front,
                Box,
                trim | PLANK,
                v(x, tall + h / 2., 0.05),
                v(0.18, h, 0.12),
            );
        }
        window(
            p,
            front,
            Vec2::new(0., tall + rise * 0.3),
            Vec2::new(0.62, 0.72),
            trim,
            0,
            pane(12),
        );
    }
    let x = -side * w * 0.28;
    let smoke = v(x, tall + rise * 0.3, -d * 0.16);
    chimney(p, up, smoke, rise * 0.9 + 0.5, 0.8);
    // O que cada um deixa na porta.
    let front = d / 2. + 0.75;
    match (luck(n, 20) * 4.) as u32 {
        0 => barrel(p, g, v(-way * 1.7, 0., front), 0x8a5f42),
        1 => {
            let at = spot(p, g, v(-way * 1.9, 0., front - 0.1));
            logs(p, at, n);
        }
        2 => {
            barrel(p, g, v(-way * 2.1, 0., front), 0x7a5c48);
            barrel(p, g, v(-way * 2.1 + 0.9, 0., front + 0.2), 0x8d6a4a);
        }
        _ => crates(p, g, v(-way * 1.8, 0., front), 1),
    }
}

/// `Painter::group` sem giro.
pub fn spot(p: &mut Painter, g: At, at: Vec3) -> At {
    p.group(g, at, Quat::IDENTITY)
}

/// Placa pendurada na parede, virada para a rua. Devolve o meio da tábua.
fn sign(p: &mut Painter, g: At, at: Vec3, round: bool) -> At {
    p.piece(g, Box, IRON, at + v(0., 0.95, -0.55), v(0.1, 0.1, 1.3));
    for x in [-0.4, 0.4] {
        p.piece(g, Box, IRON, at + v(x, 0.8, 0.), v(0.05, 0.3, 0.05));
    }
    let s = p.group(g, at, Quat::IDENTITY);
    if round {
        let lie = pitch(FRAC_PI_2);
        p.part(
            s,
            Tube,
            0x6e4c38 | PLANK,
            Vec3::ZERO,
            v(1.7, 0.14, 1.7),
            lie,
        );
        p.part(
            s,
            Tube,
            0x8f8276 | PLASTER,
            Vec3::Z * 0.05,
            v(1.45, 0.1, 1.45),
            lie,
        );
    } else {
        p.piece(s, Box, 0x6e4c38 | PLANK, Vec3::ZERO, v(1.5, 1.2, 0.14));
        p.piece(
            s,
            Box,
            0xa98458 | PLANK,
            Vec3::Z * 0.04,
            v(1.28, 0.98, 0.12),
        );
    }
    s
}

/// A taverna da Odete. O fogão a lenha é o único calor da cidade: aqui há luz nas janelas
/// mesmo com os quatro Veios presos.
fn tavern(p: &mut Painter, g: At, place: Place) {
    let (w, d, tall, base) = (13., 10., 4.5, 2.5);
    let (wall, trim, tile) = (0xd8c19a | PLASTER, 0x5f4434, 0x9a5142);
    let way = 0.5;
    let gap = Some((way, 2., 2.35));
    shell(p, g, (w + 0.1, d + 0.1), (0., 0.45), 0x847c79 | BRICK, gap);
    shell(p, g, (w, d), (0.45, base), FIELDSTONE, gap);
    let out = 0.4;
    let up = p.group(g, v(0., 0., out / 2.), Quat::IDENTITY);
    let size = (w, d + out);
    shell(p, up, size, (base, tall), wall, None);
    for i in 0..8 {
        let x = -w / 2. + 0.3 + i as f32 * (w - 0.6) / 7.;
        p.piece(
            g,
            Box,
            trim | PLANK,
            v(x, base - 0.16, d / 2. + out / 2.),
            v(0.22, 0.32, out + 0.3),
        );
    }
    for k in 0..3 {
        let (f, long) = face(p, up, size.0, size.1, k);
        let bays = beams(p, f, long, (base, tall), trim);
        for (i, x) in bays.iter().enumerate().skip(1).step_by(2) {
            if i + 1 == bays.len() {
                continue;
            }
            let at = Vec2::new(*x, (base + tall) / 2. + 0.04);
            window(p, f, at, Vec2::new(0.95, 1.1), trim, 0x7c4a3c, Pane::Lit);
        }
    }
    let (f, _) = face(p, g, w, d, 0);
    door(p, f, way, (2., 2.35), 0x8a5a3a, trim, true);
    p.lamp(f, v(way, 1.6, 0.9), 0xffa04a, 260000., 0.5);
    for x in [-4.9, -2.5, 3.6, 5.4] {
        window(
            p,
            f,
            Vec2::new(x, 1.45),
            Vec2::new(1.15, 1.05),
            trim,
            0,
            Pane::Lit,
        );
        p.lamp(f, v(x, 1.3, 1.1), 0xffa04a, 90000., 0.4);
    }
    let look = (tile, toned(wall, 0.95), trim);
    let rise = 4.3;
    roof(p, up, size, tall, rise, look, place.seed + 3, 0.);
    for x in [-3.6, 3.2] {
        dormer(p, up, v(x, tall + 1.2, 3.2), look, Pane::Lit);
    }
    chimney(p, up, v(4.6, tall + 1., -1.6), 5.6, 1.5);
    // A caneca da placa.
    let s = sign(p, g, v(-1.7, 2.1, d / 2. + 1.3), false);
    p.piece(s, Tube, 0xd8a04a, v(-0.08, -0.06, 0.14), v(0.5, 0.56, 0.3));
    p.piece(s, Tube, 0xf3ead6, v(-0.08, 0.26, 0.14), v(0.56, 0.16, 0.34));
    p.piece(s, Box, 0xd8a04a, v(0.28, -0.04, 0.14), v(0.1, 0.34, 0.12));
    p.piece(s, Box, 0xd8a04a, v(0.22, 0.12, 0.14), v(0.2, 0.08, 0.12));
    let front = d / 2. + 0.8;
    barrel(p, g, v(-6., 0., front), 0x8a5f42);
    barrel(p, g, v(-5.1, 0., front + 0.3), 0x7a5444);
    barrel(p, g, v(-5.6, 0.95, front + 0.05), 0x946a48);
    let seat = spot(p, g, v(4.4, 0., front + 0.1));
    bench(p, seat);
}

/// A oficina do casal, fechada há trezentos anos: metade dos engenheiros, metade dos magos.
/// Tábuas nas janelas, telha faltando, hera na parede e a marca gasta na placa.
fn workshop(p: &mut Painter, g: At, place: Place) {
    let (w, d, tall, base) = (10., 10., 4., 2.3);
    let (wall, trim, tile) = (0xa79c90 | PLASTER, 0x54463e, 0x5f5a62);
    let gap = Some((0., 2., 2.35));
    shell(p, g, (w + 0.1, d + 0.1), (0., 0.45), 0x78716f | BRICK, gap);
    shell(p, g, (w, d), (0.45, base), 0x8b827f | BRICK, gap);
    shell(p, g, (w, d), (base, tall), wall, gap);
    for k in 0..3 {
        let (f, long) = face(p, g, w, d, k);
        for (i, x) in beams(p, f, long, (base, tall), trim)
            .into_iter()
            .enumerate()
        {
            if i % 2 == 1 {
                let at = Vec2::new(x, (base + tall) / 2. + 0.04);
                window(p, f, at, Vec2::new(0.8, 0.95), trim, 0, Pane::Boarded);
            }
        }
    }
    let (f, _) = face(p, g, w, d, 0);
    door(p, f, 0., (2., 2.35), 0x6d5a4c, trim, true);
    // Uma vitrine de cada lado: a das engrenagens e a dos cristais.
    for x in [-3.2, 3.2] {
        window(
            p,
            f,
            Vec2::new(x, 1.4),
            Vec2::new(1.9, 1.2),
            trim,
            0,
            Pane::Boarded,
        );
        p.part(
            f,
            Box,
            toned(0x6a5a50, 1. + x * 0.02) | PLANK,
            v(x, 2.42, 0.55),
            v(2.6, 0.1, 1.),
            pitch(0.34),
        );
    }
    let look = (tile, toned(wall, 0.9), trim);
    roof(p, g, (w, d), tall, 3.7, look, place.seed + 9, 0.16);
    chimney(p, g, v(-3., tall + 0.9, -1.4), 4.2, 1.1);
    // O cano e o cristal do alto, um de cada ofício.
    p.lathe(
        g,
        0x8a6a4e | PLATE,
        v(3.2, tall + 1., -1.),
        Quat::IDENTITY,
        8,
        &[
            (0.42, 0.),
            (0.42, 2.6),
            (0.62, 2.7),
            (0.62, 3.1),
            (0.4, 3.1),
        ],
    );
    let s = sign(p, g, v(0., 3.35, d / 2. + 1.15), true);
    relics::plaque(p, s, v(0., 0., 0.11), 0.62, 0.6, 0x5a4a40);
    // O lampião apagado: é ele que fica aceso na última imagem do jogo.
    let l = spot(p, f, v(1.75, 1.9, 0.5));
    p.piece(l, Box, IRON, v(0., 0.5, -0.2), v(0.08, 0.08, 0.5));
    p.piece(l, Box, IRON, v(0., 0.32, 0.), v(0.42, 0.1, 0.42));
    p.piece(l, Box, 0x6d7a80, Vec3::ZERO, v(0.3, 0.5, 0.3));
    p.piece(l, Box, IRON, v(0., -0.3, 0.), v(0.4, 0.1, 0.4));
    for i in 0..26 {
        let n = place.seed * 31 + i;
        let (x, y) = (luck(n, 1), luck(n, 2));
        let high = (1. - x) * 3.9;
        let at = v(w / 2. - 0.3 - x * 3.4, y * high, SKIN + 0.1);
        let size = 0.34 + luck(n, 3) * 0.4;
        let c = among(n, 4, &[0x66704a, 0x77794f, 0x5a6446]) | LEAF;
        p.part(
            f,
            Box,
            c,
            at,
            v(size, size * 0.8, 0.2),
            roll(luck(n, 5) * 1.2 - 0.6),
        );
    }
    barrel(p, g, v(-4.4, 0., d / 2. + 0.8), 0x6a5648);
}

// ---------- guildas ----------
/// Os estandartes, na ordem em que `tools/estandartes.py` os costura.
#[derive(Clone, Copy)]
pub enum Arms {
    /// A Ordem tem dois: o da forja e o da bigorna.
    Forge,
    Anvil,
    Conclave,
    City,
}

/// Estandarte preso no alto da parede, com a largura dada. Na rua o vento mexe nele.
pub fn banner(p: &mut Painter, f: At, at: Vec3, wide: f32, arms: Arms, wind: bool) {
    let b = p.group(f, at, Quat::IDENTITY);
    let tall = wide * 1.8;
    p.piece(b, Box, IRON, v(0., 0.03, 0.), v(wide + 0.24, 0.1, 0.12));
    for s in [-1., 1.] {
        let tip = v(s * (wide / 2. + 0.14), 0.03, 0.);
        p.piece(b, Ball, BRASS, tip, Vec3::splat(0.17));
    }
    if wind {
        p.flutter(b, Vec3::ZERO, Vec3::NEG_Y * tall * 2.5);
    }
    p.cloth(b, arms as u32, v(0., 0.02, 0.03), Vec2::new(wide, tall));
    p.still();
}

/// Janela alta de guilda. `peak` a fecha em ponta, como no Conclave.
fn tall_window(p: &mut Painter, f: At, at: Vec3, size: Vec2, trim: u32, glass: u32, peak: bool) {
    let w = p.group(f, at, Quat::IDENTITY);
    p.piece(
        w,
        Box,
        trim,
        v(0., size.y / 2., 0.02),
        v(size.x + 0.34, size.y + 0.1, 0.14),
    );
    p.piece(
        w,
        Box,
        glass,
        v(0., size.y / 2., 0.08),
        v(size.x, size.y, 0.12),
    );
    if peak {
        let r = size.x * 0.72;
        p.part(
            w,
            Box,
            trim,
            v(0., size.y, 0.02),
            v(r + 0.26, r + 0.26, 0.13),
            roll(FRAC_PI_4),
        );
        p.part(
            w,
            Box,
            glass,
            v(0., size.y, 0.08),
            v(r, r, 0.11),
            roll(FRAC_PI_4),
        );
    }
    for x in [-0.25, 0.25] {
        p.piece(
            w,
            Box,
            toned(trim, 0.7),
            v(x * size.x, size.y / 2., 0.15),
            v(0.06, size.y, 0.05),
        );
    }
    for y in [0.3, 0.62] {
        p.piece(
            w,
            Box,
            toned(trim, 0.7),
            v(0., y * size.y, 0.15),
            v(size.x, 0.06, 0.05),
        );
    }
    p.piece(w, Box, trim, v(0., -0.1, 0.12), v(size.x + 0.6, 0.18, 0.36));
}

/// A Ordem dos engenheiros: tijolo, bronze e chaminé. Parada e sem fumaça, sem o Fogo.
fn order(p: &mut Painter, g: At, place: Place) {
    let (w, d, tall) = (13., 11., 5.);
    let (brick, pier, bronze) = (0xa07a5e | BRICK, 0x7c6150 | SLATE, BRONZED | PLATE);
    let way = 0.5;
    let gap = Some((way, 2., 2.7));
    let glass = if place.lit { 0xffb257 | GLOW } else { 0x33322f };
    shell(p, g, (w + 0.16, d + 0.16), (0., 0.7), 0x7b706b | SLATE, gap);
    shell(p, g, (w, d), (0.7, tall), brick, gap);
    for k in 0..3 {
        let (f, long) = face(p, g, w, d, k);
        let n = (long / 2.6).round() as i32;
        let bay = long / n as f32;
        for i in 0..=n {
            let x = -long / 2. + bay * i as f32;
            p.piece(f, Box, pier, v(x, tall / 2., 0.14), v(0.5, tall, 0.34));
            p.piece(f, Box, bronze, v(x, tall - 0.5, 0.2), v(0.62, 0.3, 0.4));
        }
        for i in 0..n {
            let x = -long / 2. + bay * (i as f32 + 0.5);
            if k > 0 || (x - way).abs() > 2.4 {
                let at = v(x, 1.3, SKIN);
                tall_window(p, f, at, Vec2::new(1.1, 2.4), 0x5a4638, glass, false);
            }
        }
        p.piece(
            f,
            Box,
            bronze,
            v(0., tall - 0.06, 0.16),
            v(long + 0.7, 0.34, 0.5),
        );
    }
    let look = (0x6a5c58, toned(brick, 0.9), 0x6e5240);
    roof(p, g, (w, d), tall + 0.1, 3.1, look, place.seed + 1, 0.);
    // O pórtico, com a engrenagem da guilda.
    let q = spot(p, g, v(way, 0., d / 2.));
    for s in [-1., 1.] {
        p.piece(q, Box, pier, v(s * 1.62, 2., 0.5), v(1.2, 4., 1.1));
        p.piece(q, Box, bronze, v(s * 1.62, 0.3, 0.5), v(1.4, 0.6, 1.3));
        p.piece(q, Box, bronze, v(s * 1.62, 3.9, 0.5), v(1.4, 0.3, 1.3));
    }
    p.piece(q, Box, brick, v(0., 4.8, 0.45), v(4.9, 1.7, 1.));
    p.piece(q, Box, brick, v(0., 3.35, 0.45), v(2.4, 1.3, 0.9));
    p.part(
        q,
        Wedge,
        bronze,
        v(0., 6.35, 0.3),
        v(5.9, 1.5, 1.9),
        Quat::IDENTITY,
    );
    let hub = spot(p, q, v(0., 4.75, 1.02));
    cog(p, hub, 2.3, 0.6, (BRONZE, TARNISH));
    door(p, q, 0., (2., 2.7), 0x7a5638, 0x5a4638, false);
    let (f, _) = face(p, g, w, d, 0);
    for s in [-1., 1.] {
        let arms = if s < 0. { Arms::Forge } else { Arms::Anvil };
        let at = v(way + s * 3.3, 4.3, 0.5);
        banner(p, f, at, 1.4, arms, true);
    }
    // A torre, com as cintas e a engrenagem que a movia.
    let t = spot(p, g, v(-0.5, 0., -2.));
    let up = Quat::IDENTITY;
    let body = [(2.7, 4.), (2.3, 15.6), (2.9, 16.4), (2.9, 19.), (2., 19.9)];
    p.lathe(t, 0xa5724a | PLATE, Vec3::ZERO, up, 8, &body);
    for (y, r) in [(8.6, 2.75), (11.6, 2.64), (14.4, 2.54)] {
        let band = [(r - 0.3, y), (r, y + 0.1), (r, y + 0.6), (r - 0.3, y + 0.7)];
        p.lathe(t, 0x6b4a34 | PLATE, Vec3::ZERO, up, 8, &band);
    }
    let spire = [(3.1, 18.9), (1.2, 21.8), (0.4, 24.), (0.16, 27.), (0., 29.)];
    p.lathe(t, 0xb07a48 | SLATE, Vec3::ZERO, up, 8, &spire);
    for k in [0., 1., -1.] {
        let side = p.group(t, Vec3::ZERO, yaw(k * FRAC_PI_4));
        let c = if place.lit { CANDLE } else { 0x2b2a2c };
        p.piece(side, Box, c, v(0., 17.7, 2.62), v(1., 1.5, 0.16));
    }
    let hub = spot(p, t, v(0., 11., 2.66));
    cog(p, hub, 3.6, 0.9, (BRONZE, TARNISH));
    for (x, z, high, r) in [
        (-5., -1.6, 13.5, 1.05),
        (4.6, -2.2, 16.5, 1.15),
        (-3.7, -4., 10.5, 0.9),
    ] {
        let stack = [
            (r * 1.3, 3.),
            (r * 1.25, 6.4),
            (r, 7.),
            (r * 0.84, high - 1.2),
            (r * 1.2, high - 1.),
            (r * 1.2, high),
            (r * 0.7, high),
            (r * 0.7, high - 0.7),
        ];
        p.lathe(g, 0x93705f | BRICK, v(x, 0., z), up, 8, &stack);
        let mouth = [(r * 0.7, high - 0.6), (0., high - 0.6)];
        p.lathe(g, SOOT, v(x, 0., z), up, 8, &mouth);
        let ring = [
            (r * 0.94, 0.),
            (r * 1.06, 0.1),
            (r * 1.06, 0.5),
            (r * 0.9, 0.6),
        ];
        p.lathe(g, 0x6b4a34 | PLATE, v(x, high * 0.66, z), up, 8, &ring);
    }
    // Canos grossos que descem pela frente.
    for (x, high) in [(-5.9, 4.6), (5.9, 4.)] {
        let at = v(x, high / 2., d / 2. + 0.5);
        p.piece(g, Tube, 0xa9764a | PLATE, at, v(0.5, high, 0.5));
        for y in [0.5, high - 0.3] {
            p.piece(
                g,
                Tube,
                0x6b4a34 | PLATE,
                v(x, y, d / 2. + 0.5),
                v(0.72, 0.3, 0.72),
            );
        }
    }
    if place.lit {
        p.lamp(q, v(0., 2.4, 1.6), 0xffa050, 260000., 0.3);
    }
}

/// O Conclave dos magos: um palácio só. O rodapé, a cornija e o telhado de cobre correm de
/// ponta a ponta, o corpo do meio sobe mais um andar atrás do pórtico, e a cúpula nasce em
/// cima dele. O zero é o meio do palácio, com a fachada cinco blocos ao sul.
fn conclave(p: &mut Painter, g: At, place: Place) {
    /// A parte da frente do corpo do meio, e a das alas, um pouco mais para dentro.
    const FRONT: f32 = 5.;
    const WINGS: f32 = 4.6;
    const LONG: f32 = 24.;
    /// Até onde vão as paredes das alas e as do meio.
    const LOW: f32 = 4.6;
    const HIGH: f32 = 7.;
    let (stone, pale) = (ASHLAR | SLATE, 0xcfc8cc | PLASTER);
    let (foot, gold) = (0x8b868f | SLATE, 0xc79a48);
    let glass = if place.lit { 0xb78cff | GLOW } else { 0x3f4a66 };
    let up = Quat::IDENTITY;
    let copper = COPPER | SLATE;
    let pinnacle = |p: &mut Painter, g: At, at: Vec3| {
        p.piece(g, Box, pale, at + v(0., 0.35, 0.), v(0.6, 0.7, 0.6));
        p.part(
            g,
            Point,
            copper,
            at + v(0., 1.2, 0.),
            v(0.62, 1., 0.62),
            yaw(0.3),
        );
    };

    // O corpo comprido, com uma janela em cada vão e o telhado de cobre de ponta a ponta.
    let deep = 6.6;
    let body = spot(p, g, v(0., 0., WINGS - deep / 2.));
    shell(p, body, (LONG + 0.2, deep + 0.2), (0., 0.8), foot, None);
    shell(p, body, (LONG, deep), (0.8, LOW), stone, None);
    for k in 0..3 {
        let (f, long) = face(p, body, LONG, deep, k);
        let bay = if k == 0 { 2. } else { long / 3. };
        let n = (long / bay).round() as i32;
        for i in 0..=n {
            let x = -long / 2. + bay * i as f32;
            if k > 0 || x.abs() > 6.1 {
                p.piece(f, Box, pale, v(x, LOW / 2., 0.12), v(0.42, LOW, 0.32));
            }
        }
        for i in 0..n {
            let x = -long / 2. + bay * (i as f32 + 0.5);
            if k > 0 || x.abs() > 6.1 {
                let at = v(x, 1.2, SKIN);
                tall_window(p, f, at, Vec2::new(0.9, 1.9), pale, glass, true);
            }
        }
        let at = v(0., LOW + 0.08, 0.18);
        p.piece(f, Box, pale, at, v(long + 0.5, 0.36, 0.6));
    }
    let look = (COPPER, toned(ASHLAR, 0.94) | SLATE, 0xb9b2b6);
    roof(p, body, (LONG, deep), LOW + 0.2, 2.1, look, place.seed, 0.);
    for s in [-1., 1.] {
        for z in [deep / 2., -deep / 2.] {
            // As torrinhas dos quatro cantos, irmãs pequenas da cúpula.
            let at = v(s * LONG / 2., 0., z);
            let shaft = [
                (1.08, 0.),
                (1.08, 0.8),
                (0.92, 0.9),
                (0.92, 5.5),
                (1.14, 5.7),
                (1.14, 6.1),
                (0.9, 6.2),
            ];
            p.lathe(body, stone, at, up, 8, &shaft);
            let cap = [(1.02, 6.15), (0.92, 6.9), (0.5, 7.6), (0.1, 8.), (0., 9.)];
            p.lathe(body, copper, at, up, 8, &cap);
            for turn in [0., s * FRAC_PI_2] {
                let side = p.group(body, at, yaw(turn));
                p.piece(side, Box, pale, v(0., 4.1, 0.84), v(0.5, 1.5, 0.1));
                p.piece(side, Box, glass, v(0., 4.1, 0.88), v(0.3, 1.3, 0.1));
            }
        }
    }

    // O corpo do meio, um andar mais alto, com a mesma cornija a meia altura.
    let (wide, back) = (12., 9.);
    let core = spot(p, g, v(0., 0., FRONT - back / 2.));
    let gap = Some((0., 2., 2.9));
    shell(p, core, (wide + 0.2, back + 0.2), (0., 0.8), foot, gap);
    shell(p, core, (wide, back), (0.8, HIGH), stone, gap);
    for k in 0..3 {
        let (f, long) = face(p, core, wide, back, k);
        let n = if k == 0 { 6 } else { 4 };
        let bay = long / n as f32;
        for i in 0..=n {
            let x = -long / 2. + bay * i as f32;
            if k > 0 || x.abs() > 3.9 {
                let at = v(x, HIGH / 2., 0.14);
                p.piece(f, Box, pale, at, v(0.46, HIGH, 0.36));
            }
        }
        for i in 0..n {
            let x = -long / 2. + bay * (i as f32 + 0.5);
            // As janelinhas do andar de cima. Atrás do pórtico não cabe nenhuma.
            if k > 0 || x.abs() > 4. {
                p.piece(f, Box, pale, v(x, 5.9, 0.1), v(1.1, 1.3, 0.16));
                p.piece(f, Box, glass, v(x, 5.9, 0.14), v(0.8, 1., 0.16));
                p.piece(f, Box, toned(pale, 0.7), v(x, 5.9, 0.2), v(0.06, 1., 0.1));
            }
        }
        for (y, out) in [(LOW + 0.08, 0.2), (HIGH + 0.08, 0.26)] {
            let size = v(long + out * 2. + 0.2, 0.36, out * 2. + 0.24);
            p.piece(f, Box, pale, v(0., y, 0.16), size);
        }
    }
    p.piece(
        core,
        Box,
        0x8e8994 | SLATE,
        v(0., HIGH + 0.05, 0.),
        v(wide, 0.3, back),
    );
    for (x, z) in [(-1., 1.), (1., 1.), (-1., -1.), (1., -1.)] {
        let at = v(x * (wide / 2. - 0.1), HIGH + 0.24, z * (back / 2. - 0.1));
        pinnacle(p, core, at);
    }
    let (f, _) = face(p, core, wide, back, 0);
    for s in [-1., 1.] {
        let at = v(s * 5., 4.1, 0.36);
        banner(p, f, at, 1.35, Arms::Conclave, true);
    }

    // O pórtico: quatro colunas, a viga e o frontão com o cristal da guilda.
    let q = spot(p, g, v(0., 0., FRONT));
    for x in [-3.5, -1.5, 1.5, 3.5] {
        let column = [
            (0.58, 0.),
            (0.58, 0.3),
            (0.42, 0.42),
            (0.36, 3.5),
            (0.54, 3.8),
            (0.54, 4.1),
        ];
        p.lathe(q, pale, v(x, 0., 0.66), up, 12, &column);
    }
    p.piece(q, Box, stone, v(0., 4.4, 0.66), v(8.5, 0.66, 1.4));
    p.piece(q, Box, pale, v(0., 4.8, 0.7), v(9., 0.26, 1.7));
    p.part(q, Wedge, copper, v(0., 6.08, 0.62), v(9.4, 2.4, 1.72), up);
    p.part(q, Wedge, pale, v(0., 5.98, 0.68), v(8.8, 2.2, 1.72), up);
    p.part(q, Wedge, stone, v(0., 5.8, 0.78), v(7.2, 1.74, 1.68), up);
    for s in [1., -1.] {
        let c = if place.lit {
            0xa070ff | GLOW
        } else {
            0x6a5a88 | ICE
        };
        let turn = if s > 0. { up } else { pitch(TAU / 2.) };
        let at = v(0., 5.62 + s * 0.36, 1.66);
        p.part(q, Point, c, at, v(0.72, 0.72, 0.4), turn);
    }
    for s in [-1., 1.] {
        let ray = v(s * 1.3, 5.3, 1.64);
        p.piece(q, Box, gold, ray, v(1.2, 0.1, 0.06));
    }
    door(p, q, 0., (2., 2.9), 0x6a5678, 0x8b7a58, false);

    // A cúpula, sobre uma base de oito lados no meio do telhado.
    const SIDES: usize = 16;
    let d = spot(p, core, v(0., HIGH, -0.2));
    let base = [(4.5, 0.), (4.5, 0.9), (4.1, 1.), (3.9, 1.1)];
    p.lathe(d, stone, Vec3::ZERO, up, 8, &base);
    let drum = [(3.7, 0.9), (3.7, 4.3), (4.15, 4.6), (4.15, 5.1), (3.7, 5.2)];
    p.lathe(d, stone, Vec3::ZERO, up, SIDES, &drum);
    let around = |p: &mut Painter, k: f32| p.group(d, Vec3::ZERO, yaw(k / SIDES as f32 * TAU));
    for k in 0..SIDES {
        let side = around(p, k as f32);
        if k % 2 == 0 {
            let at = v(0., 1.5, 3.64);
            tall_window(p, side, at, Vec2::new(0.8, 2.), pale, glass, true);
        }
        let edge = around(p, k as f32 + 0.5);
        p.piece(edge, Box, pale, v(0., 2.7, 3.72), v(0.32, 3.4, 0.36));
    }
    let dome = [
        (3.95, 5.1),
        (3.85, 6.3),
        (3.45, 7.6),
        (2.75, 8.75),
        (1.8, 9.6),
        (1.05, 9.95),
        (1.05, 11.6),
        (1.45, 11.85),
        (0.75, 12.8),
        (0.2, 14.2),
        (0., 15.8),
    ];
    p.lathe(d, copper, Vec3::ZERO, up, SIDES, &dome);
    for k in 0..SIDES / 2 {
        let rib = around(p, k as f32 * 2. + 0.5);
        for w in dome[..6].windows(2) {
            let (a, b) = (v(0., w[0].1, w[0].0), v(0., w[1].1, w[1].0));
            let way = b - a;
            let lean = Quat::from_rotation_arc(Vec3::Y, way.normalize());
            let size = v(0.2, way.length() + 0.08, 0.2);
            p.part(rib, Box, toned(COPPER, 0.8), (a + b) / 2., size, lean);
        }
        let side = around(p, k as f32 * 2.);
        p.piece(side, Box, glass, v(0., 10.8, 1.), v(0.42, 1.2, 0.1));
    }
    p.piece(d, Ball, gold, v(0., 15.2, 0.), Vec3::splat(0.4));
    if place.lit {
        p.lamp(q, v(0., 2.4, 1.6), 0xb08cff, 260000., 0.);
    }
}

// ---------- torre do relógio ----------
/// A torre do relógio, parada desde a noite da catástrofe, com os canos e as engrenagens
/// que a moviam. `whole` é ela antes disso, acesa.
fn clock(p: &mut Painter, g: At, whole: bool) {
    let up = Quat::IDENTITY;
    let slit = if whole { CANDLE } else { 0x26262c };
    let (bronze, dark) = (0xa5724a | PLATE, 0x6b4a34 | PLATE);
    let base = [(6.62, -0.4), (6.62, 4.7), (7.1, 5.1), (7.1, 5.9), (5.5, 6.)];
    p.lathe(g, 0xa28468 | BRICK, Vec3::ZERO, up, 8, &base);
    let plinth = [(6.9, -0.4), (6.9, 0.6), (6.62, 0.8)];
    // O rodapé para na porta.
    for k in 1..8 {
        let side = p.group(g, Vec3::ZERO, yaw(k as f32 * FRAC_PI_4));
        let (r, y) = (plinth[0].0 * 0.924, plinth[1].1);
        p.piece(
            side,
            Box,
            0x8b7f78 | SLATE,
            v(0., y / 2., r),
            v(5.2, y, 0.3),
        );
    }
    let belly = [(5.5, 6.), (5.2, 12.), (5.7, 12.5), (5.7, 13.4), (3.9, 14.3)];
    p.lathe(g, bronze, Vec3::ZERO, up, 8, &belly);
    p.lathe(
        g,
        0x9c7658 | BRICK,
        Vec3::ZERO,
        up,
        8,
        &[(3.85, 14.), (3.6, 23.2)],
    );
    for (y, r) in [(16.6, 4.1), (19.8, 4.), (22.3, 4.3)] {
        let band = [(r - 0.5, y), (r, y + 0.2), (r, y + 0.7), (r - 0.5, y + 0.9)];
        p.lathe(g, dark, Vec3::ZERO, up, 8, &band);
    }
    for k in 0..8 {
        // Um esteio em cada quina, e uma seteira em cada lado.
        let edge = p.group(g, Vec3::ZERO, yaw((k as f32 + 0.5) * FRAC_PI_4));
        p.piece(edge, Box, dark, v(0., 2.4, 6.62), v(0.5, 5., 0.5));
        p.piece(edge, Box, dark, v(0., 9.2, 5.42), v(0.36, 6.4, 0.4));
        p.piece(edge, Box, dark, v(0., 18.6, 3.78), v(0.28, 8.8, 0.3));
        let side = p.group(g, Vec3::ZERO, yaw(k as f32 * FRAC_PI_4));
        for (y, r, size) in [
            (18.3, 3.46, v(0.5, 1.3, 0.16)),
            (21.3, 3.4, v(0.5, 1.1, 0.16)),
            (9.3, 4.96, v(1.3, 2.6, 0.2)),
        ] {
            p.piece(side, Box, dark, v(0., y, r), size + v(0.3, 0.3, 0.));
            p.piece(side, Box, slit, v(0., y, r + 0.06), size);
        }
    }
    // O pórtico.
    let q = spot(p, g, v(0., 0., 6.1));
    for s in [-1., 1.] {
        p.piece(q, Box, dark, v(s * 1.45, 1.7, 0.25), v(0.7, 3.4, 0.7));
        p.piece(
            q,
            Box,
            0x8b7f78 | SLATE,
            v(s * 1.45, 0.25, 0.3),
            v(0.95, 0.5, 0.9),
        );
    }
    p.piece(q, Box, dark, v(0., 3.55, 0.25), v(3.9, 0.5, 0.8));
    p.part(
        q,
        Wedge,
        bronze,
        v(0., 4.35, 0.2),
        v(4.1, 1.2, 0.9),
        Quat::IDENTITY,
    );
    door(p, q, 0., (2., 2.7), 0x7a5a40, 0x5a4638, false);
    // Canos dos dois lados, com flange.
    for (x, z, top) in [(-5.6, 2.6, 21.5), (5.6, 2., 25.), (-4.8, 4.4, 14.6)] {
        let at = v(x, 0., z);
        let pipe = [
            (0.75, 0.),
            (0.75, top * 0.5),
            (1., top * 0.5 + 0.1),
            (1., top * 0.5 + 0.8),
            (0.75, top * 0.5 + 0.9),
            (0.75, top),
            (1.1, top + 0.3),
            (1.1, top + 1.1),
            (0.7, top + 1.1),
            (0.7, top + 0.4),
        ];
        p.lathe(g, 0xa9764a | PLATE, at, up, 8, &pipe);
        p.lathe(g, SOOT, at, up, 8, &[(0.7, top + 0.5), (0., top + 0.5)]);
        for y in [0.2, top * 0.25, top * 0.76] {
            p.piece(g, Tube, dark, at + Vec3::Y * y, v(1.9, 0.4, 1.9));
        }
    }
    for (x, y, d, turn) in [(5.2, 5.2, 6.4, 0.3), (-5.5, 3.6, 4.6, -0.26)] {
        let hub = p.group(g, v(x, y, 5.1), yaw(turn));
        cog(p, hub, d, 1.3, (BRONZE, TARNISH));
    }
    dial(p, g, 23., whole);
}

/// O alto da torre: o tambor com um mostrador para cada lado, o telhado e a ponta. Os
/// ponteiros pararam na mesma hora nos quatro.
fn dial(p: &mut Painter, g: At, y: f32, whole: bool) {
    let (bronze, dark) = (BRONZED | PLATE, 0x5a4030);
    let at = Vec3::Y * y;
    let quarter = Quat::IDENTITY;
    // Peças de quatro lados: o raio é até a quina.
    let drum = [
        (4.6, 0.),
        (6.6, 0.9),
        (6.6, 1.7),
        (6.1, 1.9),
        (6.1, 10.1),
        (7.2, 10.5),
        (7.2, 11.4),
        (5.6, 11.6),
    ];
    p.lathe(g, bronze, at, quarter, 4, &drum);
    let roof = [
        (6.6, 11.4),
        (4.5, 13.6),
        (2.5, 16.4),
        (0.9, 19.2),
        (0.34, 20.),
        (0.2, 21.4),
        (0., 21.7),
    ];
    p.lathe(g, COPPER | SLATE, at, quarter, 4, &roof);
    for y in [13.6, 16.4, 19.2] {
        let r = 4.6 - (y - 13.6) * 0.64;
        let band = [
            (r, y - 0.1),
            (r + 0.16, y),
            (r + 0.1, y + 0.2),
            (r - 0.3, y + 0.4),
        ];
        p.lathe(g, toned(COPPER, 0.72), at, quarter, 4, &band);
    }
    p.piece(g, Ball, GOLD, at + Vec3::Y * 20.1, Vec3::splat(0.9));
    for k in 0..4 {
        let side = yaw(k as f32 * FRAC_PI_2);
        let face = at + Vec3::Y * 6.;
        let out = |d: f32| face + side * Vec3::Z * (4.3 + d);
        let lie = side * pitch(FRAC_PI_2);
        p.part(g, Tube, dark, out(0.), v(7.8, 0.5, 7.8), lie);
        p.part(g, Tube, BRONZE, out(0.05), v(7.3, 0.5, 7.3), lie);
        p.part(
            g,
            Tube,
            if whole {
                0xf2cf94 | GLOW
            } else {
                0xd8ccb2 | PLASTER
            },
            out(0.12),
            v(6.5, 0.5, 6.5),
            lie,
        );
        let hub = if whole { 0xe0b87a | GLOW } else { 0xc4b596 };
        p.part(g, Tube, hub, out(0.14), v(2.6, 0.5, 2.6), lie);
        for hour in 0..12 {
            let spin = side * roll(hour as f32 / 12. * TAU);
            let spot = out(0.38) + spin * Vec3::Y * 2.75;
            let long = if hour % 3 == 0 { 0.85 } else { 0.5 };
            p.part(g, Box, dark, spot, v(0.24, long, 0.12), spin);
        }
        for (turn, long, wide) in [(0.9, 2.6, 0.3), (-1.9, 1.8, 0.45)] {
            let spin = side * roll(turn);
            let spot = out(0.46) + spin * Vec3::Y * long * 0.5;
            p.part(g, Box, 0x2b2a33, spot, v(wide, long, 0.14), spin);
        }
        p.part(g, Tube, GOLD, out(0.5), v(0.6, 0.5, 0.6), lie);
        // A racha da noite da catástrofe.
        let cracks = [(1.1, 1.3, -0.5), (1.7, 0.5, -0.9), (1.5, 2.1, 0.2)];
        for (x, y, turn) in cracks.into_iter().filter(|_| !whole) {
            let spot = out(0.4) + side * v(x, y, 0.);
            p.part(g, Box, 0x4a4038, spot, v(0.07, 1., 0.08), side * roll(turn));
        }
        // Um pináculo em cada quina do tambor.
        let pin = [(0.55, 0.), (0.45, 2.2), (0.66, 2.5), (0., 4.2)];
        let corner = at + side * v(4.6, 11., 4.6);
        p.lathe(g, bronze, corner, Quat::IDENTITY, 6, &pin);
    }
}

// ---------- cristais ----------
/// Até onde ia um cristal inteiro.
pub const CRYSTAL: f32 = 20.;

/// O mesmo cristal antes da catástrofe: inteiro, em pé e aceso. Só se vê no menu.
fn crystal(p: &mut Painter, g: At, place: Place) {
    let hue = mixed(VEINS[place.vein], 0xffffff, 0.1) | GLOW | ICE;
    let turn = yaw(place.vein as f32 * 0.7 + 0.3);
    let tilt = roll([-0.06, 0.05, 0.07, -0.05][place.vein]) * turn;
    for (k, part) in [
        (0.82, [(1.7, -0.6), (2.6, 3.2)]),
        (0.94, [(2.6, 3.2), (2.4, 14.4)]),
        (1.08, [(2.4, 14.4), (0., CRYSTAL)]),
    ] {
        p.lathe(g, toned(hue, k), Vec3::ZERO, tilt, 6, &part);
    }
    for (n, (x, z, size, more)) in [
        (2.4, 1.4, 0.8, -0.34),
        (-2.3, 1.6, 0.66, 0.3),
        (0.5, 2.5, 0.46, 0.1),
    ]
    .into_iter()
    .enumerate()
    {
        let small = [(0.8, -0.5), (1.2, 1.4), (1., 5.4), (0., 7.6)];
        let small = small.map(|(r, y)| (r * size, y * size));
        let tilt = roll(more) * yaw(n as f32);
        p.lathe(g, toned(hue, 0.85), v(x, 0., z), tilt, 6, &small);
    }
}

/// Cristal de um Veio, mais alto que as casas. Preso o Veio, está rachado e sem luz, com a
/// ponta caída do lado. Solto, acende.
fn shard(p: &mut Painter, g: At, place: Place) {
    let hue = VEINS[place.vein];
    let c = if place.lit {
        mixed(hue, 0xffffff, 0.1) | GLOW | ICE
    } else {
        mixed(0x9a98a4, hue, 0.66) | ICE
    };
    let lean = [-0.13, 0.1, 0.14, -0.1][place.vein];
    let turn = yaw(place.vein as f32 * 0.7 + 0.3);
    let tilt = roll(lean) * pitch(0.1) * turn;
    let high = 9.2;
    // Mais claro para cima, e um fio de luz em cada quina: é cristal, e não pedra.
    for (k, part) in [
        (0.82, [(1.7, -0.6), (2.35, 2.4)]),
        (0.94, [(2.35, 2.4), (2.21, 5.6)]),
        (1.08, [(2.21, 5.6), (2.05, high)]),
    ] {
        p.lathe(g, toned(c, k), Vec3::ZERO, tilt, 6, &part);
    }
    for k in 0..6 {
        let edge = p.group(g, Vec3::ZERO, tilt * yaw((k as f32 + 0.5) / 6. * TAU));
        let glint = mixed(c, 0xffffff, 0.4) & !(31 << LAYER_SHIFT);
        let (low, tall) = (v(0., 2.4, 2.35), v(0., high, 2.05));
        let lean = Quat::from_rotation_arc(Vec3::Y, (tall - low).normalize());
        let size = v(0.1, high - 2.4, 0.1);
        p.part(
            edge,
            Box,
            glint,
            (low + tall) / 2.,
            size,
            lean * yaw(FRAC_PI_4),
        );
    }
    for s in 0..6 {
        // Onde quebrou, lascas de altura diferente.
        let a = (s as f32 + 0.5) / 6. * TAU;
        let chip = 1. + 2.4 * luck(s, place.vein as i32 + 40);
        let at = tilt * v(a.sin() * 1.15, high - 0.3, a.cos() * 1.15);
        let part = [(1., 0.), (0.74, chip * 0.5), (0., chip)];
        p.lathe(
            g,
            toned(c, 0.94 + 0.05 * (s % 3) as f32),
            at,
            tilt * yaw(a),
            4,
            &part,
        );
    }
    if !place.lit {
        // Rachas escuras nas duas faces que a câmera vê, cada uma rente à face dela.
        let spin = place.vein as f32 * 0.7 + 0.3;
        let sixth = TAU / 6.;
        let first = ((crate::game::camera::ANGLE - spin) / sixth).round();
        let dark = toned(c, 0.36) & 0xffffff;
        for (k, seed, mut x, mut y) in [
            (0., 3, -0.7, 8.6),
            (0., 5, 0.5, 5.4),
            (0., 8, -0.3, 2.9),
            (-1., 11, 0.6, 8.2),
            (-1., 13, -0.4, 5.2),
        ] {
            let face = p.group(g, Vec3::ZERO, tilt * yaw((first + k) * sixth));
            // Cada racha desce em três quebras, cada vez mais fina.
            for s in 0..3 {
                let n = place.seed + seed * 10 + s;
                let turn = (luck(n, 1) - 0.5) * 1.9;
                let long = 0.6 + luck(n, 2) * 0.5;
                let way = Vec2::new(turn.sin(), -turn.cos()) * long;
                let (mx, my) = (x + way.x / 2., y + way.y / 2.);
                let r = (2.35 - (my - 2.4) * 0.044) * 0.866;
                let size = v(0.1 - 0.025 * s as f32, long + 0.05, 0.03);
                p.part(face, Box, dark, v(mx, my, r), size, roll(turn));
                (x, y) = (x + way.x, y + way.y);
            }
        }
    }
    let tip = [(0., -0.5), (1.5, 0.), (1.35, 1.4), (0., 3.6)];
    // A ponta caiu para onde há lugar.
    let (x, z) = [(0.9, 2.9), (2.7, 1.5), (-2.7, 1.5), (-0.6, 2.9)][place.vein];
    let lie = roll(if x > 0. { -1.95 } else { 1.95 }) * turn;
    p.lathe(g, toned(c, 0.9), v(x, 0.9, z), lie, 6, &tip);
    for (n, (x, z, size, more)) in [
        (2., 1.3, 0.62, -0.5),
        (-1.9, 1.5, 0.5, 0.42),
        (0.5, 2.1, 0.36, 0.1),
        (-2.3, -0.4, 0.7, 0.3),
    ]
    .into_iter()
    .enumerate()
    {
        let small = [(0.7, -0.5), (1., 1.2), (0.8, 4.4), (0., 6.)];
        let small = small.map(|(r, y)| (r * size * 1.1, y * size));
        let tilt = roll(more) * yaw(n as f32);
        p.lathe(g, toned(c, 0.95), v(x, 0., z), tilt, 6, &small);
    }
    // O chão em volta rachou junto.
    for i in 0..14 {
        let n = place.seed * 17 + i;
        let a = i as f32 / 14. * TAU;
        let r = 2.3 + luck(n, 1) * 1.3;
        let d = 0.25 + luck(n, 2) * 0.5;
        let stone = i % 3 != 0;
        let hue = if stone { 0x8a8480 | ROCK } else { c };
        p.part(
            g,
            Box,
            hue,
            v(a.sin() * r, d * 0.3, a.cos() * r * 0.8),
            v(d * 1.2, d * 0.8, d),
            yaw(a * 2.) * roll(luck(n, 3) - 0.5),
        );
    }
    if place.lit {
        p.halo(g, hue, v(0., 5.5, 0.), 17.);
        for y in [2., 6.] {
            p.lamp(g, v(0., y, 2.4), hue, 900000., 0.);
        }
    }
}

// ---------- rua ----------
/// Poste de cristal. Só dá luz com o Veio do bairro solto.
fn lamp(p: &mut Painter, g: At, place: Place) {
    p.piece(
        g,
        Box,
        0x8a8480 | SLATE,
        Vec3::Y * 0.16,
        v(0.62, 0.32, 0.62),
    );
    p.piece(g, Tube, IRON, Vec3::Y * 1.5, v(0.17, 2.8, 0.17));
    for y in [0.5, 2.3] {
        p.piece(g, Tube, BRASS, Vec3::Y * y, v(0.28, 0.14, 0.28));
    }
    let top = spot(p, g, Vec3::Y * 3.15);
    p.piece(top, Box, IRON, v(0., -0.34, 0.), v(0.5, 0.1, 0.5));
    p.piece(top, Box, IRON, v(0., 0.4, 0.), v(0.62, 0.12, 0.62));
    p.part(
        top,
        Point,
        IRON,
        v(0., 0.62, 0.),
        v(0.5, 0.36, 0.5),
        yaw(0.3),
    );
    for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
        p.piece(
            top,
            Box,
            IRON,
            v(x * 0.2, 0.03, z * 0.2),
            v(0.05, 0.7, 0.05),
        );
    }
    let hue = VEINS[place.vein];
    let c = if place.lit {
        mixed(hue, 0xffffff, 0.25) | GLOW
    } else {
        0x77787f | ICE
    };
    for s in [-1., 1.] {
        let turn = if s > 0. {
            Quat::IDENTITY
        } else {
            pitch(TAU / 2.)
        };
        p.part(
            top,
            Point,
            c,
            v(0., s * 0.13, 0.),
            v(0.28, 0.28, 0.28),
            turn,
        );
    }
    if place.lit {
        p.halo(top, hue, Vec3::ZERO, 2.4);
        p.lamp(top, v(0., -0.3, 0.), mixed(hue, 0xfff0d0, 0.4), 260000., 0.);
    }
}

/// O alto de um torreão da muralha, com a bandeira da cidade. Perto de rua ele não tem
/// telhado, que taparia quem passa por trás.
fn turret(p: &mut Painter, g: At, roof: bool) {
    let up = Quat::IDENTITY;
    let stone = 0x9a918b | SLATE;
    let r = 1.9;
    let rim = [
        (r - 0.3, -0.5),
        (r + 0.25, 0.1),
        (r + 0.25, 0.7),
        (r - 0.4, 0.7),
        // Por dentro o parapeito desce até o piso, e a câmera vê esse lado também.
        (r - 0.4, 0.2),
        (0., 0.2),
    ];
    p.lathe(g, stone, Vec3::ZERO, up, 8, &rim);
    for k in 0..8 {
        let side = p.group(g, Vec3::ZERO, yaw((k as f32 + 0.5) * FRAC_PI_4));
        p.piece(side, Box, stone, v(0., 0.95, r - 0.02), v(0.8, 0.6, 0.45));
    }
    let mut mast = 0.2;
    if roof {
        for k in 0..8 {
            let side = p.group(g, Vec3::ZERO, yaw(k as f32 * FRAC_PI_4));
            let post = 0x5a4638 | PLANK;
            p.piece(side, Box, post, v(0., 1.5, r - 0.1), v(0.2, 2., 0.2));
        }
        let hat = [(r + 0.7, 2.3), (1.2, 4.4), (0., 7.)];
        p.lathe(g, 0x56617a | ROOF, Vec3::ZERO, up, 8, &hat);
        p.lathe(g, 0x3f3a40, Vec3::ZERO, up, 8, &[(0., 2.5), (r + 0.7, 2.3)]);
        mast = 6.6;
    }
    p.piece(g, Tube, IRON, v(0., mast + 1.3, 0.), v(0.12, 2.6, 0.12));
    let tip = v(0., mast + 2.2, 0.);
    p.flutter(g, tip, tip + Vec3::X * 2.4);
    for k in 0..4 {
        let c = if k % 2 == 0 { 0xc9a45c } else { 0x3e5c86 };
        let at = tip + v(0.26 + 0.46 * k as f32, -0.03 * k as f32, 0.);
        p.piece(g, Box, c, at, v(0.48, 0.74 - 0.13 * k as f32, 0.05));
    }
    p.still();
}

/// O portão do sul, aberto: a viga entre os dois torreões, a grade erguida e as correntes.
fn gatehouse(p: &mut Painter, g: At) {
    let wood = 0x6a4c38 | PLANK;
    p.piece(g, Box, wood, v(0., 5.1, 0.), v(6.4, 0.5, 0.7));
    p.piece(g, Box, 0x52433b | PLANK, v(0., 5.5, 0.), v(6.8, 0.3, 1.));
    for i in -3..=3 {
        let x = i as f32 * 0.9;
        p.piece(g, Box, IRON, v(x, 4.6, 0.), v(0.16, 0.9, 0.16));
        p.part(
            g,
            Point,
            STEEL,
            v(x, 4.05, 0.),
            v(0.26, 0.34, 0.26),
            pitch(TAU / 2.),
        );
    }
    p.piece(g, Box, IRON, v(0., 4.6, 0.), v(6., 0.12, 0.2));
    for s in [-1., 1.] {
        for k in 0..7 {
            let at = v(s * 2.9, 4.75 - k as f32 * 0.3, 0.5);
            let turn = yaw(k as f32 * FRAC_PI_2);
            p.part(g, Hoop, STEEL, at, v(0.3, 0.42, 2.), turn);
        }
        // O estandarte da cidade, de um lado e do outro do vão.
        banner(p, g, v(s * 4.5, 4.05, 1.66), 1.3, Arms::City, true);
    }
}

/// A boca de um túnel aberto na encosta, virada para o leste: o arco de pedra, o escuro lá de
/// dentro e uma lanterna de cada lado. O zero é o meio do vão, rente à rocha.
fn tunnel(p: &mut Painter, g: At) {
    const WIDE: f32 = 5.;
    const SPRING: f32 = 2.6;
    let g = p.group(g, Vec3::ZERO, yaw(FRAC_PI_2));
    let (stone, dark) = (0x9a8f88 | SLATE, 0x14110f);
    let r = WIDE / 2.;
    // O escuro: o vão e as fatias do arco por cima dele.
    p.piece(g, Box, dark, v(0., SPRING / 2., 0.06), v(WIDE, SPRING, 0.1));
    for k in 0..6 {
        let y = (k as f32 + 0.5) / 6.;
        let half = r * (1. - y * y).sqrt();
        let at = v(0., SPRING + y * r, 0.06);
        p.piece(g, Box, dark, at, v(half * 2., r / 6. + 0.02, 0.1));
    }
    for s in [-1., 1.] {
        let at = v(s * (r + 0.45), SPRING / 2., 0.3);
        p.piece(g, Box, stone, at, v(0.95, SPRING, 1.));
        p.piece(
            g,
            Box,
            toned(stone, 0.85),
            at - Vec3::Y * 1.05,
            v(1.25, 0.5, 1.3),
        );
        p.piece(
            g,
            Box,
            toned(stone, 1.1),
            at + Vec3::Y * 1.35,
            v(1.2, 0.3, 1.2),
        );
    }
    // As aduelas, com a pedra do meio mais saliente.
    for k in -4..=4 {
        let turn = k as f32 / 9. * TAU / 2.;
        let at = v(
            turn.sin() * (r + 0.42),
            SPRING + turn.cos() * (r + 0.42),
            0.3,
        );
        let (high, out) = if k == 0 { (1.35, 1.15) } else { (0.92, 0.86) };
        let tone = toned(stone, 0.94 + 0.08 * (k & 1) as f32);
        p.part(g, Box, tone, at, v(1.04, high, out), roll(-turn));
    }
    for s in [-1., 1.] {
        let at = v(s * (r + 0.45), SPRING + 0.1, 0.96);
        p.piece(g, Box, IRON, at, v(0.34, 0.5, 0.34));
        p.piece(g, Box, 0x6b3a26, at, v(0.24, 0.34, 0.4));
    }
}

/// Boneco de treino, de palha.
fn dummy(p: &mut Painter, g: At, seed: u32) {
    let g = p.group(g, Vec3::ZERO, yaw(luck(seed, 1) * 0.8 - 0.4));
    let straw = 0xb79a5c;
    p.piece(g, Box, 0x6e4c38 | PLANK, v(0., 0.9, 0.), v(0.18, 1.8, 0.18));
    p.piece(g, Box, 0x6e4c38 | PLANK, v(0., 1.4, 0.), v(1.5, 0.16, 0.16));
    p.piece(g, Tube, straw, v(0., 1.15, 0.), v(0.72, 0.9, 0.6));
    p.piece(g, Ball, 0xc4aa70, v(0., 1.95, 0.), Vec3::splat(0.58));
    for y in [0.9, 1.4] {
        p.piece(g, Tube, 0x7a4a38, v(0., y, 0.), v(0.78, 0.1, 0.66));
    }
    p.part(
        g,
        Tube,
        0xa54a3c,
        v(0., 1.2, 0.3),
        v(0.42, 0.06, 0.42),
        pitch(FRAC_PI_2),
    );
    for s in [-1., 1.] {
        p.piece(g, Tube, straw, v(s * 0.68, 1.4, 0.), v(0.3, 0.34, 0.3));
    }
}

/// Cavalete com as armas do treino.
fn rack(p: &mut Painter, g: At) {
    let wood = 0x6e4c38 | PLANK;
    for s in [-1., 1.] {
        p.piece(g, Box, wood, v(s * 1.3, 0.6, 0.), v(0.16, 1.2, 0.5));
    }
    for y in [0.35, 1.05] {
        p.piece(g, Box, wood, v(0., y, 0.), v(2.8, 0.14, 0.2));
    }
    for (i, x) in [-0.9, -0.3, 0.3, 0.9].into_iter().enumerate() {
        let lean = pitch(-0.16);
        p.part(
            g,
            Box,
            0x8a6a4a | PLANK,
            v(x, 0.95, 0.16),
            v(0.1, 1.8, 0.1),
            lean,
        );
        let at = v(x, 1.8, 0.02);
        if i % 2 == 0 {
            p.part(g, Point, STEEL, at, v(0.26, 0.5, 0.16), lean);
        } else {
            p.part(g, Box, STEEL, at, v(0.5, 0.34, 0.1), lean);
        }
    }
}

/// O barco do Nilo, preso nas pedras, com a proa para o sul.
fn boat(p: &mut Painter, g: At) {
    let g = p.group(g, v(0., 0.1, 0.), yaw(0.22) * roll(0.14));
    let hull = 0x8a6248;
    let long = 6.4;
    for k in 0..5 {
        // Costelas de madeira que fecham na proa e na popa.
        let y = k as f32 * 0.24;
        let out = 0.9 + y * 0.66;
        for s in [-1., 1.] {
            let c = toned(hull, 0.86 + 0.06 * k as f32) | PLANK;
            let at = v(s * out, y, -0.3);
            p.part(g, Box, c, at, v(0.14, 0.3, long - 2.2), roll(-s * 0.4));
            let bow = v(s * out * 0.52, y + 0.05, long / 2. - 0.72);
            p.part(
                g,
                Box,
                c,
                bow,
                v(0.14, 0.3, 2.1),
                yaw(-s * 0.5 - s * y * 0.24) * roll(-s * 0.3),
            );
        }
        p.piece(
            g,
            Box,
            toned(hull, 0.8) | PLANK,
            v(0., y, -long / 2. + 0.75),
            v(out * 2., 0.26, 0.16),
        );
    }
    p.piece(
        g,
        Box,
        0x6e4c38 | PLANK,
        v(0., 0.02, 0.1),
        v(1.9, 0.14, long - 1.6),
    );
    for z in [-1.5, 0.7] {
        p.piece(g, Box, 0xa37a54 | PLANK, v(0., 0.72, z), v(2.6, 0.12, 0.55));
    }
    p.piece(g, Tube, 0x6e4c38, v(0., 2.2, 0.), v(0.2, 3.8, 0.2));
    p.part(
        g,
        Box,
        0xbfb39c,
        v(0.1, 1.5, 0.9),
        v(0.34, 0.3, 2.9),
        pitch(0.1),
    );
    crates(p, g, v(0.3, 0.2, -0.5), 1);
}

/// Cerca baixa, a partir do meio dela. `turn` a deixa de norte a sul.
fn fence(p: &mut Painter, g: At, long: f32, turn: bool) {
    let g = p.group(g, Vec3::ZERO, yaw(if turn { FRAC_PI_2 } else { 0. }));
    let n = (long / 1.6).round().max(1.) as i32;
    for i in 0..=n {
        let x = -long / 2. + long * i as f32 / n as f32;
        let k = 0.9 + 0.05 * (i % 4) as f32;
        p.piece(
            g,
            Box,
            toned(0x7d6450, k) | PLANK,
            v(x, 0.5, 0.),
            v(0.2, 1., 0.2),
        );
    }
    for (y, lean) in [(0.4, 0.01), (0.8, -0.012)] {
        p.part(
            g,
            Box,
            0x8d735b | PLANK,
            v(0., y, 0.),
            v(long + 0.2, 0.13, 0.09),
            roll(lean),
        );
    }
}

/// Paliçada: toras em pé, lado a lado, com a ponta aparada. Não fere ninguém, e é mais alta
/// do que a cerca para a luta não sair dali.
fn stockade(p: &mut Painter, g: At, long: f32, turn: bool, seed: u32) {
    let g = p.group(g, Vec3::ZERO, yaw(if turn { FRAC_PI_2 } else { 0. }));
    let n = (long / 0.42).round() as i32;
    for i in 0..n {
        let x = -long / 2. + long * (i as f32 + 0.5) / n as f32;
        let k = luck(seed, i);
        let tall = 1.28 + 0.22 * k;
        let bark = toned(0x86664a, 0.84 + 0.24 * luck(seed, i + 40)) | PLANK;
        p.piece(g, Tube, bark, v(x, tall / 2., 0.), v(0.4, tall, 0.4));
        p.piece(
            g,
            Tube,
            0xc9a77c,
            v(x, tall + 0.01, 0.),
            v(0.33, 0.03, 0.33),
        );
    }
    for y in [0.42, 1.02] {
        p.piece(g, Box, 0x5f4634 | PLANK, v(0., y, 0.2), v(long, 0.13, 0.1));
    }
    // Um mourão mais grosso fecha cada ponta.
    for s in [-1., 1.] {
        let at = v(s * (long / 2. + 0.06), 0.86, 0.);
        p.piece(g, Box, 0x6a4e3a | PLANK, at, v(0.44, 1.72, 0.48));
        p.piece(g, Box, IRON, at + Vec3::Y * 0.7, v(0.5, 0.12, 0.54));
    }
}

/// O quadro de desafios: a face é uma textura só, costurada por `tools/quadro.py`.
fn notices(p: &mut Painter, g: At) {
    let wood = 0x6a4c38 | PLANK;
    for s in [-1., 1.] {
        p.piece(g, Box, wood, v(s * 1.95, 1.3, 0.), v(0.24, 2.6, 0.24));
        p.piece(
            g,
            Box,
            SLATE | 0x8d8680,
            v(s * 1.95, 0.1, 0.),
            v(0.5, 0.2, 0.5),
        );
    }
    p.piece(
        g,
        Box,
        0x4e3829 | PLANK,
        v(0., 1.55, 0.),
        v(3.9, 1.96, 0.14),
    );
    p.sheet(g, 19, v(0., 1.55, 0.085), Vec2::new(3.7, 1.8));
    // O telhadinho, que também faz a sombra no alto dos papéis.
    for s in [-1., 1.] {
        let c = if s > 0. { 0x8a4a3c } else { 0x74402f };
        let at = v(0., 2.86, s * 0.27);
        p.part(g, Box, c | ROOF, at, v(4.7, 0.12, 0.72), pitch(s * 0.6));
    }
    p.piece(
        g,
        Box,
        0x5f4634 | PLANK,
        v(0., 3.04, 0.),
        v(4.8, 0.14, 0.16),
    );
}

/// A moldura do alçapão e o poço escuro. As folhas ficam por cima.
fn hatch(p: &mut Painter, g: At) {
    const R: f32 = 0.95;
    p.piece(g, Box, 0x0d0b0c, v(0., 0.015, 0.), v(R * 2., 0.03, R * 2.));
    for s in [-1., 1.] {
        let wood = 0x5f4634 | PLANK;
        p.piece(g, Box, wood, v(s * R, 0.04, 0.), v(0.2, 0.1, R * 2. + 0.2));
        p.piece(g, Box, wood, v(0., 0.04, s * R), v(R * 2. + 0.2, 0.1, 0.2));
        for t in [-1., 1.] {
            p.piece(g, Box, IRON, v(s * R, 0.06, t * R), v(0.3, 0.12, 0.3));
        }
    }
}

/// Leira da horta. Sem a Terra solta, quase tudo secou.
fn crops(p: &mut Painter, g: At, wide: f32, alive: bool) {
    let n = (wide / 0.8) as i32;
    for i in 0..n {
        let seed = noise(i, (wide * 7.) as i32);
        let x = -wide / 2. + 0.4 + i as f32 * 0.8;
        let at = v(x, 0., (seed % 5) as f32 * 0.06 - 0.12);
        if alive || seed.is_multiple_of(5) {
            let c = if alive { 0x7fae52 } else { 0x8c9460 };
            for s in [-1., 0., 1.] {
                p.part(
                    g,
                    Box,
                    toned(c, 1. + s * 0.1) | LEAF,
                    at + v(s * 0.13, 0.24, 0.),
                    v(0.2, 0.5, 0.16),
                    roll(-s * 0.5),
                );
            }
        } else if !seed.is_multiple_of(3) {
            for s in [-1., 1.] {
                p.part(
                    g,
                    Box,
                    0x9a8662,
                    at + v(s * 0.08, 0.16, 0.),
                    v(0.05, 0.36, 0.05),
                    roll(-s * 0.6),
                );
            }
        }
    }
}

fn well(p: &mut Painter, g: At) {
    let up = Quat::IDENTITY;
    let ring = [(1.15, 0.), (1.15, 0.95), (0.8, 0.95), (0.8, 0.3)];
    p.lathe(g, FIELDSTONE, Vec3::ZERO, up, 10, &ring);
    p.piece(g, Tube, 0x24303c, Vec3::Y * 0.5, v(1.6, 0.06, 1.6));
    for s in [-1., 1.] {
        p.piece(
            g,
            Box,
            0x6e4c38 | PLANK,
            v(s * 1.05, 1.4, 0.),
            v(0.18, 2.4, 0.18),
        );
        p.part(
            g,
            Box,
            0x7a5f5c | ROOF,
            v(0., 2.75, s * 0.42),
            v(2.8, 0.12, 1.15),
            pitch(s * 0.62),
        );
    }
    p.part(
        g,
        Tube,
        0x8a6a4a,
        v(0., 2., 0.),
        v(0.24, 2.1, 0.24),
        roll(FRAC_PI_2),
    );
    p.piece(g, Box, 0xb7a684, v(0., 1.6, 0.), v(0.05, 0.8, 0.05));
    p.piece(g, Tube, 0x7a5c48, v(0., 1.1, 0.), v(0.42, 0.4, 0.42));
}

/// Lenha empilhada. Sem o Fogo, é com ela que a cidade se aquece.
pub fn logs(p: &mut Painter, g: At, seed: u32) {
    for (row, n) in [(0, 4), (1, 3), (2, 2)] {
        for i in 0..n {
            let k = noise(seed as i32 + i, row + 3);
            let x = (i as f32 - (n - 1) as f32 / 2.) * 0.42;
            let at = v(x, 0.2 + row as f32 * 0.36, (k % 5) as f32 * 0.04);
            p.part(
                g,
                Tube,
                toned(0x84644c, 0.88 + (k % 7) as f32 * 0.04) | PLANK,
                at,
                v(0.4, 1.3, 0.4),
                pitch(FRAC_PI_2),
            );
            p.part(
                g,
                Tube,
                0xc4a276,
                at + Vec3::Z * 0.64,
                v(0.32, 0.06, 0.32),
                pitch(FRAC_PI_2),
            );
        }
    }
}

/// Barraca de feira, fechada ou quase vazia.
fn stall(p: &mut Painter, g: At, c: u32, seed: u32) {
    let wood = 0x6e4c38 | PLANK;
    for (x, z, h) in [
        (-1.4, -0.7, 2.5),
        (1.4, -0.7, 2.5),
        (-1.4, 0.8, 2.),
        (1.4, 0.8, 2.),
    ] {
        p.piece(g, Box, wood, v(x, h / 2., z), v(0.14, h, 0.14));
    }
    p.piece(
        g,
        Box,
        0x8a6a4a | PLANK,
        v(0., 0.85, 0.2),
        v(2.9, 0.14, 1.1),
    );
    p.piece(
        g,
        Box,
        0x7a5c44 | PLANK,
        v(0., 0.42, 0.66),
        v(2.8, 0.8, 0.1),
    );
    for i in 0..6 {
        let x = -1.5 + 0.6 * i as f32;
        let hue = if i % 2 == 0 { c } else { 0xcfc4b0 };
        p.part(
            g,
            Box,
            hue,
            v(x, 2.34, 0.05),
            v(0.6, 0.08, 2.1),
            pitch(0.32),
        );
        p.piece(g, Box, hue, v(x, 1.84, 1.06), v(0.56, 0.3, 0.06));
    }
    for i in 0..3 {
        let x = -0.9 + i as f32 * 0.9;
        p.piece(g, Box, 0x9a7a58 | PLANK, v(x, 1.04, 0.3), v(0.7, 0.24, 0.6));
        if luck(seed, i) < 0.6 {
            for k in 0..3 {
                let hue = among(seed + i as u32, k, &[0xa8553c, 0xa89a50, 0x7f8a4e]);
                p.piece(
                    g,
                    Ball,
                    hue,
                    v(x - 0.2 + 0.2 * k as f32, 1.2, 0.3),
                    Vec3::splat(0.24),
                );
            }
        }
    }
}

fn bench(p: &mut Painter, g: At) {
    p.piece(g, Box, 0x8a6a4a | PLANK, v(0., 0.5, 0.), v(2.4, 0.14, 0.6));
    for s in [-1., 1.] {
        p.piece(
            g,
            Box,
            0x6e4c38 | PLANK,
            v(s * 0.9, 0.24, 0.),
            v(0.16, 0.48, 0.5),
        );
    }
}

pub fn barrel(p: &mut Painter, g: At, at: Vec3, c: u32) {
    p.lathe(
        g,
        c | PLANK,
        at,
        Quat::IDENTITY,
        10,
        &[
            (0.34, 0.),
            (0.44, 0.34),
            (0.44, 0.62),
            (0.34, 0.96),
            (0., 0.96),
        ],
    );
    for y in [0.16, 0.8] {
        p.piece(g, Tube, IRON, at + Vec3::Y * y, v(0.82, 0.09, 0.82));
    }
}
