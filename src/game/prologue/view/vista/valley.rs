//! O chão do vale até as serras, a mata, o céu e as nuvens.
use super::{
    Scene, city,
    clay::{Clay, Corner},
    dice, ink, smooth,
};
use crate::game::{
    prologue::sculpt::snap,
    visuals::{
        scenery::{EARTH, LEAVES, MOSS},
        surfaces::{COBBLE, GRASS, LEAF, PLANK, PLASTER, ROCK, WATER, noise},
    },
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Quanto o vale abre para os lados, por bloco para a frente. Cabe na tela mais larga.
pub const OPEN: f32 = 0.66;
/// Meia largura do rio.
const RIVER: f32 = 13.;

/// Ondulação suave de -1 a 1, sem a cara de grade do ruído de casas.
fn wave(p: Vec2, salt: i32) -> f32 {
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const WAYS: [Vec2; 8] = [
        Vec2::new(1., 0.),
        Vec2::new(D, D),
        Vec2::new(0., 1.),
        Vec2::new(-D, D),
        Vec2::new(-1., 0.),
        Vec2::new(-D, -D),
        Vec2::new(0., -1.),
        Vec2::new(D, -D),
    ];
    let base = p.floor();
    let f = p - base;
    let k = f * f * f * (f * (f * 6. - 15.) + 10.);
    let at = |x: i32, y: i32| {
        let n = noise(base.x as i32 + x + salt * 57, base.y as i32 + y - salt * 31);
        WAYS[(n >> 5) as usize % 8].dot(f - Vec2::new(x as f32, y as f32))
    };
    let top = at(0, 0).lerp(at(1, 0), k.x);
    let low = at(0, 1).lerp(at(1, 1), k.x);
    (top.lerp(low, k.y) * 1.5).clamp(-1., 1.)
}

/// Várias ondulações, cada uma menor que a outra.
fn waves(mut p: Vec2, salt: i32, count: i32) -> f32 {
    let (mut sum, mut force) = (0., 0.55);
    for k in 0..count {
        sum += wave(p, salt + k) * force;
        // Girar entre uma e outra não deixa as linhas da grade se somarem.
        p = Vec2::new(p.x * 1.62 - p.y * 1.22, p.x * 1.22 + p.y * 1.62);
        force *= 0.5;
    }
    sum
}

/// Cristas de serra, de 0 a 1.
fn crests(mut p: Vec2, salt: i32, count: i32) -> f32 {
    let (mut sum, mut force, mut prior) = (0., 0.55, 1.);
    for k in 0..count {
        let crest = (1. - wave(p, salt + k).abs()).powi(2);
        // Os vales ficam lisos, e o recorte aparece no alto.
        sum += crest * force * prior;
        prior = crest;
        p = Vec2::new(p.x * 1.62 - p.y * 1.22, p.x * 1.22 + p.y * 1.62);
        force *= 0.5;
    }
    sum
}

impl Scene {
    // ---------- relevo ----------
    /// A estrada que os dois subiram: sai da cidade e some embaixo do mirante.
    pub fn road(&self, z: f32) -> f32 {
        let k = (z / self.city.y).clamp(0., 1.);
        let free =
            self.city.x * k + (z * 0.013 / self.big().sqrt()).sin() * 60. * (1. - k).sqrt() * k;
        if self.inside {
            return free;
        }
        // Perto da cidade ela é a que sai do portão, e só depois toma o rumo da montanha.
        let out = (self.city.y - z) / city::GRAIN;
        let gate = self.city.x - 5. * city::GRAIN * smooth((out - 52.) / 24.);
        gate + (free - gate) * smooth((out - 64.) / 70.)
    }
    fn river(&self, z: f32) -> f32 {
        let big = self.big().sqrt();
        let far = (z - self.city.y) / big;
        if self.inside {
            return self.city.x - city::MOAT + ((far * 0.0125).sin() * 62. + far * 0.1) * big;
        }
        // Ao lado da cidade ele corre reto, como na planta. As curvas começam depois, devagar.
        let off = (far - far.clamp(-165. / big, 105. / big)).abs();
        let bend = ((far * 0.0125).sin() * 62. + far * 0.1) * big;
        self.city.x - 50. * city::GRAIN + bend * smooth(off * big / 170.)
    }
    /// O quanto se anda de lado até o rio, já descontada a curva dele.
    pub fn bank(&self, p: Vec2) -> f32 {
        let bend = (self.river(p.y + 2.) - self.river(p.y - 2.)) / 4.;
        (p.x - self.river(p.y)) / (1. + bend * bend).sqrt()
    }

    /// Altura do chão acima da planície da cidade.
    pub fn hill(&self, p: Vec2) -> f32 {
        let k = self.blight / 560.;
        let away = p.length();
        let town = p.distance(self.city);
        let far = town / self.blight;
        let bank = self.bank(p).abs();
        let plain = smooth((far - 0.16) / 0.6) * smooth((bank - RIVER - 6.) / (80. * k));
        // Lavoura pede chão quase liso.
        let calm = plain * (0.3 + 0.7 * smooth((far - 0.4) / 0.3));
        // Em volta da maquete ele é liso, para nada subir na frente dela.
        let calm = if self.inside {
            calm
        } else {
            calm * smooth((self.outside(p) - 10.) / 60.)
        };
        let roll = (waves(p / (170. * k), 11, 4) * 0.5 + 0.5) * 46. * calm;
        // As encostas fecham o vale dos lados. Perto do olho elas nascem embaixo da névoa,
        // e a beirada do chão não aparece.
        let aside = p.x.abs() / p.y.max(1.);
        let near = self.reach.0;
        let side = smooth((aside - 0.22) / 0.34) * smooth((away - near) / (near * 0.9));
        let wall = self.flank
            * side
            * (34. + 92. * crests(p / (210. * k), 15, 4) + 16. * waves(p / (52. * k), 19, 3));
        // As serras fecham o fundo, mais baixas atrás da cidade para ela aparecer.
        let (_, end) = self.reach;
        let back = smooth((away - end * 0.8) / (end * 1.0));
        let gap = (p.x / away - self.city.x / self.city.length()).abs();
        let tall = (self.drop + end * 0.062) * (0.55 + 0.45 * smooth(gap / 0.3));
        let range = back * tall * (0.12 + 1.05 * crests(p / (560. * k), 23, 6));
        let bed = -5. * (1. - smooth((bank - RIVER + 2.) / 5.));
        let h = (roll + wall) * k + range + bed;
        if self.inside {
            return h + city::mound(town);
        }
        self.slope(p).map_or(h, |(near, k)| h + (near - h) * k)
    }

    /// Cinza perto da cidade, verde perto da montanha, sem lugar nenhum em que mude.
    fn growth(&self, p: Vec2) -> f32 {
        let far = p.distance(self.city) / self.blight;
        self.green
            * smooth(
                (far + waves(p / (110. * self.big().sqrt()), 27, 3) * 0.16 - 0.14 + self.spring)
                    / 0.95,
            )
    }
    /// Lavoura: na planície, em volta da cidade e pela estrada.
    fn farmed(&self, p: Vec2) -> f32 {
        let far = p.distance(self.city) / self.blight;
        let flat = 1. - smooth((p.x.abs() / p.y.max(1.) - 0.2) / 0.1);
        let edge = 1. - smooth((far + waves(p / 120., 35, 2) * 0.2 - 0.5) / 0.14);
        flat * edge * smooth((self.bank(p).abs() - RIVER - 5.) / 8.)
    }
    /// Quanta mata há ali, de 0 a 1.
    pub fn wooded(&self, p: Vec2) -> f32 {
        let k = self.big().sqrt();
        let aside = p.x.abs() / p.y.max(1.);
        let thick = waves(p / (95. * k), 31, 3) + smooth((aside - 0.18) / 0.25) * 0.55
            - self.farmed(p) * 0.75
            + self.growth(p) * 0.2;
        smooth((thick + 0.12) / 0.3)
            * smooth((self.bank(p).abs() - RIVER - 3.) / 10.)
            * smooth(((p.x - self.road(p.y)).abs() - 5.) / 6.)
            * if self.inside {
                smooth((p.distance(self.city) - city::ROUND - 14.) / 30.)
            } else {
                // Nem onde taparia o portão e o povoado.
                smooth((self.outside(p) - 4.) / 14.) * smooth((self.sight(p) - 20.) / 8.)
            }
    }
    /// O mato daqui, sem a mata.
    pub fn turf(&self, p: Vec2) -> Vec3 {
        let patch = waves(p / 60., 51, 2) * 0.5 + 0.5;
        let green = ink(MOSS).lerp(ink(0xa6cc62), patch);
        ink(0xb3aa9c).lerp(green, self.growth(p))
    }
    pub fn water(&self, p: Vec2) -> Vec3 {
        ink(0x9fb0bc).lerp(ink(0x8fc4dc), self.growth(p))
    }

    /// Lugar para uma casa: fora do rio e da estrada.
    pub fn dry(&self, p: Vec2) -> bool {
        self.bank(p).abs() > RIVER + 9. && (p.x - self.road(p.y)).abs() > 8.
    }

    /// O vale em blocos, como o resto do jogo, e as árvores dele. Os blocos crescem com a
    /// distância, e cada um ocupa quase o mesmo na tela. Com mais de uma malha, cada uma leva
    /// uma fatia do vale, da esquerda para a direita.
    pub fn ground(&self, slices: &mut [Clay]) {
        let k = self.big();
        let (near, end) = self.reach;
        let mut from = near;
        for (n, (to, size)) in [
            (390. * k, 3.),
            (770. * k, 4.4),
            (end, 7.),
            (end * 1.7, 11.),
            (end * 2.8, 17.),
        ]
        .into_iter()
        .enumerate()
        {
            // O fim de uma faixa é fileira inteira também na seguinte.
            // Da praça, o que está longe pode ser ainda mais grosso.
            let grow = if self.inside && n > 1 { 1.45 } else { 1. };
            let side = from / (from / (size * k * self.grain * grow)).round();
            let first = (from / side).round() as i32;
            let last = (to / side).round() as i32;
            Zone {
                scene: self,
                n,
                side,
                first,
                last,
            }
            .lay(slices);
            from = last as f32 * side;
        }
        self.woods(slices);
    }

    /// A malha em que entra o que está em `p`, se ele cabe em alguma.
    fn slice<'a>(&self, slices: &'a mut [Clay], p: Vec2) -> Option<&'a mut Clay> {
        if slices.len() == 1 {
            return slices.first_mut();
        }
        let wide = self.open * 2.2 / slices.len() as f32;
        let k = (p.x / p.y.max(1.) + self.open * 1.1) / wide;
        slices.get_mut(usize::try_from(k.floor() as i32).ok()?)
    }

    // ---------- mata ----------
    /// Até onde a mata é feita de árvores. Dali em diante, o próprio bloco vira copa.
    fn treeline(&self) -> f32 {
        self.reach.1 * if self.inside { 0.68 } else { 1.08 }
    }
    /// Árvore por árvore até onde dá para distinguir uma da outra.
    fn woods(&self, slices: &mut [Clay]) {
        let k = self.big();
        let (near, _) = self.reach;
        // Até onde, o espaço entre elas, o tamanho do bloco e quantas camadas tem a copa.
        let mut from = near;
        for (n, (to, gap, size, layers)) in [
            (390. * k, 7.4, 1.7, 6),
            (770. * k, 9.6, 2.2, 4),
            (self.treeline(), 14., 3.2, 3),
        ]
        .into_iter()
        .enumerate()
        {
            // Árvore maior e mais longe uma da outra, mas menos que os blocos.
            let grow = self.grain.powf(0.6);
            // Perto da cidade elas não passam das casas.
            let home = !self.inside && (from..to).contains(&self.city.y);
            let fit = if home {
                (city::GRAIN * 1.1 / (size * k)).clamp(0.75, 1.)
            } else {
                1.
            };
            let (gap, k) = (gap * k * grow * fit, k * grow * fit);
            let layers = if self.inside {
                layers.min(5) - 1
            } else {
                layers
            };
            let salt = n as i32 * 900;
            for j in (from / gap) as i32..(to / gap) as i32 {
                // Na beirada do vale, uma copa solta apareceria por cima da névoa.
                let wide = (j as f32 * self.open * 0.92) as i32;
                for i in -wide..=wide {
                    let nudge = Vec2::new(dice(i + salt, j), dice(i, j + 700 + salt));
                    let p = (IVec2::new(i, j).as_vec2() + 0.2 + nudge * 0.6) * gap;
                    let Some(clay) = self.slice(slices, p) else {
                        continue;
                    };
                    if dice(i + 311, j + salt) > self.wooded(p) * 0.95 {
                        continue;
                    }
                    let foot = Vec3::new(p.x, self.hill(p) - self.drop - size, -p.y);
                    let seed = noise(i + salt, j + 37);
                    self.oak(clay, foot, size * k, layers, seed);
                }
            }
            from = to;
        }
    }

    /// A árvore de blocos do jogo, a de `scenery::oak_in`, só com as faces que se veem.
    fn oak(&self, clay: &mut Clay, foot: Vec3, u: f32, layers: usize, seed: u32) {
        let life = self.growth(Vec2::new(foot.x, -foot.z));
        let dead = [0x8d8478, 0x7c736c, 0x96897a, 0x857b78][(seed >> 7) as usize % 4];
        let hue = ink(dead).lerp(ink(LEAVES[(seed >> 4) as usize % 4]), life);
        let u = u * (0.82 + 0.09 * (seed % 5) as f32);
        // O pé fica um bloco abaixo do chão, que na encosta não é liso.
        let h = (2.4 + (seed % 5) as f32 * 0.4) * u + u;
        let trunk = Vec3::new(0.7 * u, h + 0.4 * u, 0.7 * u);
        self.cube(clay, foot, trunk, ink(0x8a5f48) * 0.8, PLANK, 2. * u);
        let crown = [
            (-0.55, 4.2, 2.6, 1.1, 0.82),
            (-0.5, 2.6, 4.2, 1.1, 0.86),
            (0.4, 3.6, 3.4, 1., 0.95),
            (1.3, 2.8, 1.8, 0.9, 1.06),
            (1.32, 1.6, 2.6, 0.95, 1.1),
            (2.15, 1.3, 1.3, 0.7, 1.2),
        ];
        // De longe a copa tem menos camadas, e as que ficam são mais grossas.
        let far = [
            (-0.55, 4., 3.6, 1.3, 0.84),
            (0.6, 3.3, 3., 1.1, 0.98),
            (1.6, 2., 1.9, 1., 1.12),
            (2.5, 1.1, 1.1, 0.5, 1.2),
        ];
        let crown = if layers > 4 {
            &crown[..]
        } else {
            &far[..layers]
        };
        for &(y, wide, deep, tall, tone) in crown {
            let (wide, deep) = if seed & 8 == 0 {
                (wide, deep)
            } else {
                (deep, wide)
            };
            let at = foot + Vec3::Y * (h + y * u);
            let size = Vec3::new(wide, tall, deep) * u;
            self.cube(clay, at, size, hue * (tone * tone), LEAF, 3.4 * u);
        }
    }

    /// Caixa com o meio do pé em `at`: a frente, o topo e o lado do meio da tela.
    fn cube(&self, clay: &mut Clay, at: Vec3, size: Vec3, c: Vec3, layer: u32, tile: f32) {
        let inner = -at.x.signum();
        let top = at + Vec3::Y * size.y;
        let half = Vec2::new(size.x, size.z) / 2.;
        clay.lid(top, half, c, layer, tile);
        let front = top + Vec3::Z * half.y;
        clay.wall(front, Vec3::X * half.x, size.y, c, layer, tile);
        let flank = top + Vec3::X * (inner * half.x);
        clay.wall(
            flank,
            Vec3::NEG_Z * (inner * half.y),
            size.y,
            c,
            layer,
            tile,
        );
    }

    // ---------- céu e nuvens ----------
    /// Só a casca: quem pinta o céu é `vista.wesl`.
    pub fn dome(&self, clay: &mut Clay) {
        const FAR: f32 = 9000.;
        const TURN: usize = 48;
        const RISE: usize = 14;
        let corner = |n: usize, k: usize| {
            let up = -0.5 + (FRAC_PI_2 + 0.5) * n as f32 / RISE as f32;
            let side = k as f32 / TURN as f32 * TAU - PI;
            let way = Vec3::new(side.sin() * up.cos(), up.sin(), -side.cos() * up.cos());
            Corner {
                at: way * FAR,
                normal: -way,
                tint: Vec4::ONE,
                uv: Vec2::ZERO,
            }
        };
        for n in 0..RISE {
            for k in 0..TURN {
                clay.quad([
                    corner(n, k),
                    corner(n, k + 1),
                    corner(n + 1, k + 1),
                    corner(n + 1, k),
                ]);
            }
        }
    }

    pub fn clouds(&self, clay: &mut Clay) {
        // O mar de nuvens: cheio em volta da montanha e dos lados, e aberto na frente.
        let big = self.big();
        let rings = [
            6., 30., 55., 75., 92., 112., 138., 170., 210., 270., 360., 520., 800., 1300., 2200.,
        ];
        let sea = |r: f32, side: f32| {
            let sides = smooth((side.abs() - 0.45) / 0.12) * (1. - smooth((r / big - 500.) / 900.));
            let near = 1. - smooth((r - 58.) / 70.);
            let sink = smooth((r - 70.) / (500. * big));
            let y = self.mist + (-self.drop * 0.62 - self.mist) * sink;
            let white = self.low.lerp(self.middle, 0.5);
            let c = self.abyss.lerp(white, smooth((r - 58.) / (420. * big)));
            (y, c, near.max(sides))
        };
        if !self.inside {
            self.sheet(clay, &rings, sea);
        }
        // Fiapos soltos no meio do caminho, em duas alturas.
        for (from, to, low, full) in [(170., 330., 0.55, 0.3), (330., 480., 0.8, 0.14)] {
            let rings = [0., 0.2, 0.4, 0.6, 0.8, 1.].map(|k| (from + (to - from) * k) * big);
            self.sheet(clay, &rings, |r, side| {
                let k = (r / big - from) / (to - from);
                let a = (k * PI).sin().max(0.) * full * (0.6 + 0.4 * (side * 9. + from).sin());
                let c = self.low.lerp(self.middle, 0.45).lerp(self.abyss, 0.15);
                (-self.drop * low, c, a)
            });
        }
    }

    /// Folha em volta do olho: cada anel diz altura, cor e quanto tapa.
    fn sheet(&self, clay: &mut Clay, rings: &[f32], at: impl Fn(f32, f32) -> (f32, Vec3, f32)) {
        const TURN: usize = 96;
        let corner = |r: f32, k: usize| {
            let side = k as f32 / TURN as f32 * TAU - PI;
            let (y, c, a) = at(r, side);
            Corner {
                at: Vec3::new(side.sin() * r, y, -side.cos() * r),
                normal: Vec3::Y,
                tint: c.extend(a),
                uv: Vec2::new(side * 11., r.ln() * 9.),
            }
        };
        for pair in rings.windows(2) {
            for k in 0..TURN {
                let four = [
                    corner(pair[0], k),
                    corner(pair[0], k + 1),
                    corner(pair[1], k + 1),
                    corner(pair[1], k),
                ];
                if four.iter().any(|c| c.tint.w > 0.001) {
                    clay.quad(four);
                }
            }
        }
    }
}

/// Do que é feito um bloco do vale: o topo, a lateral e a faixa do alto dela.
struct Kind {
    top: (Vec3, u32),
    side: (Vec3, u32),
    lip: f32,
}

/// Uma faixa do vale, com blocos do mesmo tamanho.
struct Zone<'a> {
    scene: &'a Scene,
    n: usize,
    side: f32,
    first: i32,
    last: i32,
}

impl Zone<'_> {
    fn wide(&self, j: i32) -> i32 {
        (j as f32 * self.scene.open + 30. / self.side) as i32
    }
    fn middle(&self, i: i32, j: i32) -> Vec2 {
        (IVec2::new(i, j).as_vec2() + Vec2::new(0., 0.5)) * self.side
    }
    /// Quanto este bloco já é da maquete da cidade: nada, um pedaço ou tudo.
    fn taken(&self, i: i32, j: i32) -> Option<bool> {
        if self.scene.inside {
            return None;
        }
        self.scene.taken(self.middle(i, j), self.side / 2.)
    }
    /// O alto do bloco. O que entra um pedaço por baixo da maquete desce, para não furá-la.
    fn top(&self, i: i32, j: i32) -> f32 {
        let h = snap(self.scene.hill(self.middle(i, j)), self.side * 0.5);
        h - if self.taken(i, j).is_some() {
            self.side
        } else {
            0.
        }
    }

    fn lay(&self, slices: &mut [Clay]) {
        let row = |j: i32| -> Vec<f32> {
            // Uma casa a mais de cada lado, para a de fora ter vizinha.
            let wide = self.wide(j) + 1;
            (-wide..=wide).map(|i| self.top(i, j)).collect()
        };
        let mut front: Option<Vec<f32>> = None;
        for j in self.first..self.last {
            let here = row(j);
            let wide = self.wide(j);
            let edge = self.wide(j - 1) + 1;
            for i in -wide..=wide {
                let Some(clay) = self.scene.slice(slices, self.middle(i, j)) else {
                    continue;
                };
                if self.taken(i, j) == Some(true) {
                    continue;
                }
                let h = here[(i + wide + 1) as usize];
                let inner = -i.signum();
                let beside = here[(i + inner + wide + 1) as usize];
                let before = front.as_ref().map_or(h - self.side * 4., |f| {
                    f[(i.clamp(-edge, edge) + edge) as usize]
                });
                self.block(clay, IVec2::new(i, j), h, before, beside);
            }
            front = Some(here);
        }
    }

    fn block(&self, clay: &mut Clay, cell: IVec2, h: f32, before: f32, beside: f32) {
        let s = self.side;
        let p = self.middle(cell.x, cell.y);
        let fall = (h - before).max(h - beside);
        let kind = self.kind(cell, p, h, fall);
        // Cada bloco tem um tom, e a grade aparece sem precisar de linha.
        let tone = 0.9 + 0.2 * dice(cell.x * 7, cell.y * 13);
        let top = Vec3::new(p.x, h - self.scene.drop, -p.y);
        let half = s / 2.;
        let tile = s * 2.;
        clay.lid(top, Vec2::splat(half), kind.top.0 * tone, kind.top.1, tile);
        let inner = -(cell.x.signum() as f32);
        for (drop, at, along) in [
            (h - before, top + Vec3::Z * half, Vec3::X * half),
            (
                h - beside,
                top + Vec3::X * (inner * half),
                Vec3::NEG_Z * (inner * half),
            ),
        ] {
            if drop <= 0.01 {
                continue;
            }
            // De longe a faixa de grama some na lateral, e fica só um pouco da cor dela.
            let lip = if self.n < 3 { kind.lip * s } else { 0. };
            if lip > 0. {
                clay.wall(at, along, lip, kind.top.0 * tone * 0.92, kind.top.1, tile);
            }
            let low = at - Vec3::Y * lip;
            let green = [0.1, 0.35, 0.6, 0.75, 0.75][self.n];
            let side = kind.side.0.lerp(kind.top.0 * 0.8, green);
            clay.wall(low, along, drop - lip, side * tone, kind.side.1, tile);
        }
    }

    fn kind(&self, cell: IVec2, p: Vec2, h: f32, fall: f32) -> Kind {
        let (scene, s) = (self.scene, self.side);
        let life = scene.growth(p);
        let of = |dry: u32, green: u32| ink(dry).lerp(ink(green), life);
        let earth = (of(0x8f857c, EARTH), ROCK);
        let stone = (ink(0xa39d9a), ROCK);
        let bank = scene.bank(p).abs();
        if bank < RIVER {
            return Kind {
                top: (scene.water(p), WATER),
                side: stone,
                lip: 0.,
            };
        }
        if bank < RIVER + s * 0.9 && self.n < 4 {
            return Kind {
                top: (of(0xa8a096, 0xd8c08c), PLASTER),
                side: earth,
                lip: 0.,
            };
        }
        if scene.inside && p.distance(scene.city) < city::ROUND + 8. {
            return Kind {
                top: (ink(0x9c958f), COBBLE),
                side: stone,
                lip: 0.,
            };
        }
        if p.y < scene.city.y && (p.x - scene.road(p.y)).abs() < s.max(3.4) * 0.8 {
            return Kind {
                top: (of(0xa89e94, 0xd6c3a2), COBBLE),
                side: earth,
                lip: 0.,
            };
        }
        // Serra alta: neve em cima, pedra nos degraus.
        let rough = wave(p / (60. * scene.big()), 53);
        let snow = scene.drop * 1.9 + rough * 45. * scene.big();
        if h > snow {
            return Kind {
                top: (ink(0xe9eef8) * 1.15, PLASTER),
                side: (ink(0xb4b9c8), ROCK),
                lip: 0.3,
            };
        }
        if fall > s * 1.3 + rough * s * 0.4 {
            return Kind {
                top: stone,
                side: stone,
                lip: 0.,
            };
        }
        if scene.farmed(p) > 0.5 + rough * 0.15 {
            // Talhões, cada um com a sua cultura, em fileiras de terra e de planta.
            let k = scene.big();
            let skew = Vec2::new(p.x + p.y * 0.22, p.y - p.x * 0.22);
            let plot = (skew / (Vec2::new(46., 62.) * k)).floor().as_ivec2();
            let luck = dice(plot.x + 90, plot.y);
            let line = if luck < 0.5 { cell.x } else { cell.y };
            let crop = if luck < 0.34 {
                of(0xa89c84, 0xd9b452)
            } else if luck < 0.7 {
                of(0x958f80, 0x8fb84a)
            } else {
                of(0xa29a8c, 0xb3c25a)
            };
            let top = if line % 3 == 0 {
                (of(0x857a70, 0xa9774c), PLASTER)
            } else {
                (crop, GRASS)
            };
            return Kind {
                top,
                side: earth,
                lip: 0.17,
            };
        }
        // Mata longe demais para ter árvore: o próprio bloco vira copa.
        let wood = scene.wooded(p);
        if (self.n > 2 || p.length() > scene.treeline())
            && wood > 0.35 + 0.5 * dice(cell.x + 41, cell.y)
        {
            let leaf = of(0x857b72, LEAVES[(noise(cell.x, cell.y) >> 4) as usize % 3]);
            return Kind {
                top: (leaf, LEAF),
                side: (leaf * 0.8, LEAF),
                lip: 0.,
            };
        }
        Kind {
            top: (scene.turf(p) * (1. - 0.25 * wood), GRASS),
            side: earth,
            lip: 0.17,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O vale não tem degrau nem buraco, e a cidade fica em chão firme nos dois mirantes. Os
    /// degraus da própria cidade são os da planta.
    #[test]
    fn vale_continuo() {
        let all = [
            Scene::new(false, Vec3::ONE, -9.),
            Scene::new(true, Vec3::ONE, -9.),
            Scene::plaza(0.),
            Scene::plaza(1.),
        ];
        for (n, s) in all.iter().enumerate() {
            let mut p = Vec2::new(0., s.reach.0);
            while p.y < s.reach.1 * 2.5 {
                let (a, b) = (s.hill(p), s.hill(p + Vec2::Y));
                let town = !s.inside && s.outside(p) < 18.;
                assert!(
                    a.is_finite() && (town || (a - b).abs() < 6.),
                    "{n} {p}: {a} {b}"
                );
                p.y += 1.;
            }
            let wall = s.city - Vec2::X * city::ROUND;
            assert!(s.bank(wall).abs() > RIVER, "o rio passa por dentro do muro");
        }
    }
}
