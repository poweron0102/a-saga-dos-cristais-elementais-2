//! Esculpe o mapa em blocos, no jeito aprovado do protótipo de relevo. Aqui tudo se
//! mede em blocos, com altura em meias lajes; [`Sculptor::finish`] entrega o terreno
//! das regras e o que a tela pinta.
//!
//! Cada área é desenhada na conta dela, a partir do canto em que a [`Sculptor::pen`]
//! pousou. Por isso uma área muda de lugar no mapa sem mudar de desenho.
//!
//! O mapa sobe para longe da câmera: a oeste e ao norte da área de jogo nasce
//! morro, a leste e ao sul o chão despenca no vale. Nenhuma borda fica reta.
use super::rooms::{Prop, Theme};
use crate::game::{
    rules::land::{self, CELL, Cell, Land, Lean, Soil, TALL, Tile},
    visuals::surfaces::noise,
};
use bevy::prelude::*;
use std::{collections::HashMap, ops::Range};

/// Paisagem em volta da área de jogo.
pub const MARGIN: i32 = 24;
/// Até onde a paisagem vai além do último chão. Depois disto é só névoa.
const SIGHT: f32 = 20.;
/// Fundo do vale e dos buracos, em relação ao chão da área.
pub const VALLEY: f32 = -10.;
/// Onde fica a lava, no fundo do vale da Forja.
pub const LAVA: f32 = VALLEY - 0.4;
/// Quanto a água fica abaixo da margem.
pub const POOL: f32 = 0.66;

/// Quanto a paisagem fica abaixo de uma ponte: some a viga e aparece o guarda-corpo.
const UNDER: f32 = 1.;

/// Do que é feita a face de cima de um bloco.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ground {
    Grass,
    Dirt,
    Cobble,
    Stone,
    /// Degrau de laje. Toda rota de máquina tem esta cara.
    Stair,
    Mosaic,
    Brick,
    Rock,
    /// Chapa de metal da garagem e da Forja.
    Iron,
    Plank,
    /// Terra fofa, escura e revirada, com pedaços do calçamento em cima. É a que a
    /// magia de Terra ergue.
    Slabs,
    /// Fundo do rio, com água por cima.
    Bed,
    /// Lago de lava, com o topo na superfície dela.
    Lava,
    /// Fundo de buraco.
    Pit,
}

/// O que a tela pinta em cada bloco.
#[derive(Clone, Copy, Debug)]
pub struct Scape {
    pub top: f32,
    pub kind: Ground,
    /// Fora da área de jogo: só paisagem.
    pub wild: bool,
    /// Nada para pintar aqui: névoa, ou a lava de baixo.
    pub bare: bool,
    /// Longe o bastante para uma árvore não tapar ninguém.
    pub free: bool,
    pub theme: Theme,
}

/// O que a paisagem precisa saber de cada lugar do mapa.
#[derive(Clone, Copy, Debug)]
pub struct Lay {
    pub theme: Theme,
    /// Altura do chão da área, de onde se mede o vale.
    pub level: f32,
    /// Crista de montanha: não há morro, só abismo para todo lado.
    pub airy: bool,
    /// Paisagem de blocos largos, para passar depressa. A câmera olha ao contrário.
    pub calm: bool,
    /// Dentro de casa: em volta do chão não há paisagem nenhuma, só escuro.
    pub indoors: bool,
    /// A leste e ao sul o chão continua em colinas, em vez de despencar no vale. Ninguém
    /// cai: fora da planta tudo é parede, mesmo onde parece dar para passar.
    pub plain: bool,
    /// Montanha que atravessa o mapa aqui, com esta altura acima do chão.
    pub ridge: f32,
    /// No fundo do vale e dos buracos há um mar de lava, que a tela pinta à parte.
    pub sea: bool,
}

/// Marcas da planta: onde nasce gente, item e luta.
pub type Marks = HashMap<char, Vec<Vec2>>;

/// O mapa pronto.
#[derive(Clone)]
pub struct Room {
    pub land: Land,
    pub scape: Vec<Scape>,
    pub props: Vec<Prop>,
    /// As marcas de cada área.
    pub marks: Vec<Marks>,
}

/// Ruído contínuo de 0 a 1, com manchas do tamanho de `span`.
pub fn drift(p: Vec2, span: f32, salt: i32) -> f32 {
    let q = p / span;
    let base = q.floor();
    let f = q - base;
    let f = f * f * (Vec2::splat(3.) - 2. * f);
    let at = |x: i32, y: i32| {
        (noise(base.x as i32 + x + salt * 57, base.y as i32 + y - salt * 31) % 1024) as f32 / 1023.
    };
    let top = at(0, 0) + (at(1, 0) - at(0, 0)) * f.x;
    let low = at(0, 1) + (at(1, 1) - at(0, 1)) * f.x;
    top + (low - top) * f.y
}

pub fn snap(h: f32, step: f32) -> f32 {
    (h / step).round() * step
}

#[derive(Clone, Copy)]
struct Spot {
    top: f32,
    kind: Ground,
    tile: Tile,
    spikes: bool,
    /// Onde a regra põe o chão, quando não é onde se pinta.
    foot: Option<f32>,
}

type Span = Range<i32>;

/// Um bloco de paisagem, e a quantos blocos ele está do chão mais perto.
struct Wild {
    top: f32,
    kind: Ground,
    tile: Tile,
    d: f32,
}

pub struct Sculptor {
    w: i32,
    h: i32,
    cells: Vec<Option<Spot>>,
    decks: Vec<(usize, f32)>,
    /// Até onde cada casa de terra fofa sobe, e com quais outras.
    soils: Vec<(usize, f32, u16)>,
    leans: Vec<Lean>,
    marks: Vec<Marks>,
    props: Vec<Prop>,
    /// Canto e altura da área que se desenha agora, e o número dela.
    pen: IVec2,
    rise: f32,
    area: usize,
}

impl Sculptor {
    /// Área de jogo de `w` por `h` blocos. A paisagem vai por fora.
    pub fn new(w: i32, h: i32) -> Self {
        let (w, h) = (w + MARGIN * 2, h + MARGIN * 2);
        Self {
            w,
            h,
            cells: vec![None; (w * h) as usize],
            decks: vec![],
            soils: vec![],
            leans: vec![],
            marks: vec![],
            props: vec![],
            pen: IVec2::ZERO,
            rise: 0.,
            area: 0,
        }
    }

    /// Daqui em diante, tudo se mede a partir deste canto e desta altura.
    pub fn pen(&mut self, area: usize, at: IVec2, rise: f32) -> &mut Self {
        (self.area, self.pen, self.rise) = (area, at, rise);
        self
    }

    fn index(&self, x: i32, z: i32) -> Option<usize> {
        let (x, z) = (x + self.pen.x + MARGIN, z + self.pen.y + MARGIN);
        (x >= 0 && z >= 0 && x < self.w && z < self.h).then(|| (z * self.w + x) as usize)
    }
    fn get(&self, x: i32, z: i32) -> Option<Spot> {
        let spot = self.index(x, z).and_then(|i| self.cells[i])?;
        Some(Spot {
            top: spot.top - self.rise,
            ..spot
        })
    }
    pub fn top(&self, x: i32, z: i32) -> f32 {
        self.get(x, z).map_or(0., |c| c.top)
    }

    fn set(&mut self, x: i32, z: i32, spot: Spot) {
        if let Some(i) = self.index(x, z) {
            self.cells[i] = Some(Spot {
                top: spot.top + self.rise,
                foot: spot.foot.map(|f| f + self.rise),
                ..spot
            });
        }
    }

    fn put(&mut self, x: &Span, z: &Span, top: f32, kind: Ground, tile: Tile) -> &mut Self {
        for j in z.clone() {
            for i in x.clone() {
                self.set(
                    i,
                    j,
                    Spot {
                        top,
                        kind,
                        tile,
                        spikes: false,
                        foot: None,
                    },
                );
            }
        }
        self
    }

    /// Chão de borda reta: corredor, praça de pedra, patamar.
    pub fn floor(&mut self, x: Span, z: Span, top: f32, kind: Ground) -> &mut Self {
        self.put(&x, &z, top, kind, Tile::Floor)
    }

    /// Pátio ou clareira. A borda serpenteia até um bloco e meio para dentro, e o
    /// chão mistura terra batida com `kind`.
    pub fn yard(&mut self, x: Span, z: Span, top: f32, kind: Ground) -> &mut Self {
        for j in z.clone() {
            for i in x.clone() {
                let p = Vec2::new(i as f32, j as f32);
                let bite = |along: f32, salt: i32| drift(Vec2::new(along, 0.), 3.3, salt) * 2.4;
                let salt = x.start * 3 + z.start * 7;
                let inside = (i - x.start) as f32 >= bite(p.y, salt + 1) - 0.6
                    && (x.end - 1 - i) as f32 >= bite(p.y, salt + 2) - 0.6
                    && (j - z.start) as f32 >= bite(p.x, salt + 3) - 0.8
                    && (z.end - 1 - j) as f32 >= bite(p.x, salt + 4) - 0.8;
                if !inside {
                    continue;
                }
                let patch = drift(p, 4., 8 + salt);
                let kind = match kind {
                    Ground::Grass if patch > 0.66 => Ground::Dirt,
                    Ground::Stone if patch > 0.74 => Ground::Grass,
                    Ground::Iron if patch > 0.7 => Ground::Stone,
                    k => k,
                };
                self.floor(i..i + 1, j..j + 1, top, kind);
            }
        }
        self
    }

    /// Escada de lajes de sul para norte. `from` é a altura do degrau do sul.
    pub fn stairs(&mut self, x: Span, z: Span, from: f32) -> &mut Self {
        for (n, j) in z.rev().enumerate() {
            self.floor(x.clone(), j..j + 1, from + 0.5 * n as f32, Ground::Stair);
        }
        self
    }

    /// Caminho que segue uma linha quebrada e sobe ou desce por ela, em meias lajes. A
    /// beirada come um pouco aqui e ali. Cada ponto é `(x, z, altura)`.
    pub fn trail(&mut self, line: &[(f32, f32, f32)], wide: f32, kind: Ground) -> &mut Self {
        let points: Vec<Vec3> = line.iter().map(|(x, z, h)| Vec3::new(*x, *h, *z)).collect();
        let low = points.iter().copied().reduce(Vec3::min).unwrap() - wide;
        let high = points.iter().copied().reduce(Vec3::max).unwrap() + wide;
        for j in low.z.floor() as i32..=high.z.ceil() as i32 {
            for i in low.x.floor() as i32..=high.x.ceil() as i32 {
                let p = Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
                let near = points
                    .windows(2)
                    .map(|w| {
                        let way = w[1].xz() - w[0].xz();
                        let to = p - w[0].xz();
                        let t = (to.dot(way) / way.length_squared()).clamp(0., 1.);
                        let d = p.distance(w[0].xz() + way * t);
                        // Degrau em fileira reta, mesmo quando o caminho vai de viés.
                        let k = if way.y.abs() > way.x.abs() {
                            to.y / way.y
                        } else {
                            to.x / way.x
                        };
                        let h = w[0].y + (w[1].y - w[0].y) * k.clamp(0., 1.);
                        (d, h, w[0].y != w[1].y)
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                let Some((d, h, slope)) = near else { continue };
                if d > wide / 2. + (drift(p, 2.3, 5) - 0.6) * 0.9 {
                    continue;
                }
                let kind = if slope { Ground::Stair } else { kind };
                self.floor(i..i + 1, j..j + 1, snap(h, 0.5), kind);
            }
        }
        self
    }

    /// Praça redonda, com a beirada roída.
    pub fn disc(&mut self, x: f32, z: f32, r: f32, top: f32, kind: Ground) -> &mut Self {
        for j in (z - r) as i32 - 1..=(z + r) as i32 + 1 {
            for i in (x - r) as i32 - 1..=(x + r) as i32 + 1 {
                let p = Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
                if p.distance(Vec2::new(x, z)) < r - drift(p, 2.6, 15) * (r * 0.16).min(1.6) {
                    self.floor(i..i + 1, j..j + 1, top, kind);
                }
            }
        }
        self
    }

    /// Parede de um engenho que o vento empurra. `foot` é o chão em frente dela.
    pub fn vane(&mut self, x: Span, z: Span, top: f32, foot: f32) -> &mut Self {
        for j in z {
            for i in x.clone() {
                self.set(
                    i,
                    j,
                    Spot {
                        top,
                        kind: Ground::Brick,
                        tile: Tile::Vane,
                        spikes: false,
                        foot: Some(foot),
                    },
                );
            }
        }
        self
    }

    /// Bloco alto que barra passagem e tiro.
    pub fn block(&mut self, x: Span, z: Span, top: f32, kind: Ground) -> &mut Self {
        self.put(&x, &z, top, kind, Tile::Wall)
    }

    /// Mureta quebrada: cada bloco perde um pouco da altura.
    pub fn ruin(&mut self, x: Span, z: Span, top: f32, wear: f32) -> &mut Self {
        for j in z {
            for i in x.clone() {
                let p = Vec2::new(i as f32, j as f32);
                let bite = drift(p, 2.3, 9) * wear + (noise(i, j) % 3) as f32 * 0.25;
                let h = snap(top - bite, 0.5);
                if h > self.top(i, j) + 0.9 {
                    self.block(i..i + 1, j..j + 1, h, Ground::Brick);
                }
            }
        }
        self
    }

    /// Paliçada de espetos, um bloco acima do chão.
    pub fn stakes(&mut self, x: Span, z: Span) -> &mut Self {
        for j in z {
            for i in x.clone() {
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1), (0, 0)];
                let top = near
                    .iter()
                    .filter_map(|(a, b)| self.get(i + a, j + b))
                    .filter(|c| c.tile == Tile::Floor)
                    .map(|c| c.top)
                    .fold(f32::NEG_INFINITY, f32::max);
                let top = if top.is_finite() { top } else { 0. };
                self.set(
                    i,
                    j,
                    Spot {
                        top: top + 0.5,
                        kind: Ground::Brick,
                        tile: Tile::Wall,
                        spikes: true,
                        foot: None,
                    },
                );
            }
        }
        self
    }

    /// Buraco sem fundo. A beirada come o chão aqui e ali.
    pub fn hole(&mut self, x: Span, z: Span) -> &mut Self {
        for j in z.clone() {
            for i in x.clone() {
                let edge = i == x.start || i == x.end - 1 || j == z.start || j == z.end - 1;
                if edge && drift(Vec2::new(i as f32, j as f32), 1.9, 21) > 0.62 {
                    continue;
                }
                let top = self.top(i, j);
                self.put(&(i..i + 1), &(j..j + 1), top, Ground::Pit, Tile::Void);
            }
        }
        self
    }

    /// Buraco de borda reta, para vão de ponte e trecho da fuga.
    pub fn gap(&mut self, x: Span, z: Span) -> &mut Self {
        for j in z {
            for i in x.clone() {
                let top = self.top(i, j);
                self.put(&(i..i + 1), &(j..j + 1), top, Ground::Pit, Tile::Void);
            }
        }
        self
    }

    /// Rio com a margem em `bank`. As beiradas serpenteiam para fora.
    pub fn river(&mut self, x: Span, z: Span, bank: f32) -> &mut Self {
        self.put(&x, &z, bank, Ground::Bed, Tile::River);
        let wide = x.end - x.start > z.end - z.start;
        let along = if wide { x.clone() } else { z.clone() };
        for k in along {
            for (side, salt) in [(false, 3), (true, 4)] {
                if drift(Vec2::new(k as f32, 0.), 3.1, salt) <= 0.6 {
                    continue;
                }
                let (i, j) = match (wide, side) {
                    (true, false) => (k, z.start - 1),
                    (true, true) => (k, z.end),
                    (false, false) => (x.start - 1, k),
                    (false, true) => (x.end, k),
                };
                if self.get(i, j).is_some_and(|c| c.tile == Tile::Floor) {
                    self.put(&(i..i + 1), &(j..j + 1), bank, Ground::Bed, Tile::River);
                }
            }
        }
        self
    }

    /// Lago de lava raso em tudo o que ainda está vazio neste pedaço, com a superfície em
    /// `top` e margem de pedra. O chão que ficaria encostado no morro, a oeste e ao
    /// norte, ganha uma mureta, e a água dos canais também: ninguém cai onde não caía.
    pub fn molten(&mut self, x: Span, z: Span, top: f32) -> &mut Self {
        /// Raio dos cantos do lago.
        const ROUND: f32 = 9.;
        /// Largura da margem.
        const SHORE: f32 = 1.6;
        let low = Vec2::new(x.start as f32, z.start as f32);
        let high = Vec2::new(x.end as f32, z.end as f32);
        let (middle, half) = ((low + high) / 2., (high - low) / 2.);
        let mut found = vec![];
        for j in z {
            for i in x.clone() {
                let Some(k) = self.index(i, j).filter(|k| self.cells[*k].is_none()) else {
                    continue;
                };
                // Este vão é chão, que só se estende até a água no fim.
                if self.bank(k).is_some() {
                    continue;
                }
                // Quantos blocos para dentro do lago, que não tem beirada reta.
                let p = Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
                let q = (p - middle).abs() - half + ROUND;
                let round = q.max(Vec2::ZERO).length() + q.max_element().min(0.);
                let deep = ROUND - round - drift(p, 5., 27) * 4.;
                if deep < 0. {
                    continue;
                }
                let ground = [(1, 0), (0, 1), (1, 1)]
                    .iter()
                    .filter_map(|(a, b)| self.get(i + a, j + b))
                    .filter(|c| !matches!(c.tile, Tile::Wall | Tile::Void))
                    .map(|c| c.top)
                    .chain(self.shore(k).map(|bank| bank - self.rise))
                    .reduce(f32::max);
                let seed = noise(i, j);
                let (top, kind, tile, foot) = match ground {
                    _ if deep < SHORE => {
                        let bump = 0.5 + 0.5 * (seed % 3) as f32;
                        (top + bump, Ground::Rock, Tile::Wall, None)
                    }
                    Some(floor) => {
                        let bump = 1. + 0.5 * (seed % 2) as f32;
                        (floor + bump, Ground::Brick, Tile::Wall, None)
                    }
                    // Para as regras é um buraco como os outros, no nível da área.
                    None => (top, Ground::Lava, Tile::Void, Some(0.)),
                };
                let spot = Spot {
                    top,
                    kind,
                    tile,
                    spikes: false,
                    foot,
                };
                found.push((i, j, spot));
            }
        }
        for (i, j, spot) in found {
            self.set(i, j, spot);
        }
        self
    }

    /// Troca o tipo da casa e mantém altura e pintura.
    pub fn tile(&mut self, x: Span, z: Span, tile: Tile) -> &mut Self {
        for j in z {
            for i in x.clone() {
                if let Some(k) = self.index(i, j)
                    && let Some(c) = &mut self.cells[k]
                {
                    c.tile = tile;
                }
            }
        }
        self
    }

    /// Tabuleiro acima do chão. Passa-se por cima e por baixo.
    pub fn deck(&mut self, x: Span, z: Span, top: f32) -> &mut Self {
        for j in z {
            for i in x.clone() {
                if let Some(k) = self.index(i, j) {
                    self.decks.push((k, top + self.rise));
                }
            }
        }
        self
    }

    pub fn mark(&mut self, c: char, at: &[(f32, f32)]) -> &mut Self {
        if self.marks.len() <= self.area {
            self.marks.resize(self.area + 1, default());
        }
        let corner = self.pen.as_vec2() + MARGIN as f32;
        let spots = at.iter().map(|(x, z)| (Vec2::new(*x, *z) + corner) * CELL);
        self.marks[self.area].entry(c).or_default().extend(spots);
        self
    }

    pub fn props(&mut self, all: impl IntoIterator<Item = Prop>) -> &mut Self {
        let corner = self.pen.as_vec2();
        for mut prop in all {
            if let Prop::Town(x, z, build) = prop {
                // Poço, árvore e barraca têm corpo: ninguém passa por dentro.
                let (at, half) = (Vec2::new(x, z), build.foot());
                let (low, high) = ((at - half).floor(), (at + half).ceil());
                for j in low.y as i32..high.y as i32 {
                    for i in low.x as i32..high.x as i32 {
                        let off = (Vec2::new(i as f32, j as f32) + 0.5 - at).abs();
                        if off.cmple(half).all() {
                            self.tile(i..i + 1, j..j + 1, Tile::Wall);
                        }
                    }
                }
            }
            let (x, z) = prop.place();
            (*x, *z) = (*x + corner.x, *z + corner.y);
            self.props.push(prop);
        }
        self
    }

    /// O chão `was` daqui cedeu até `low` e virou terra fofa, pintada de `kind`. A
    /// Terra o devolve, tudo de uma vez, à altura que ele tinha.
    pub fn sink(
        &mut self,
        x: Span,
        z: Span,
        was: Ground,
        kind: Ground,
        low: impl Fn(i32, i32) -> f32,
    ) -> &mut Self {
        let patch = 1 + self.soils.last().map_or(0, |s| s.2);
        for j in z {
            for i in x.clone() {
                let (Some(c), Some(k)) = (self.get(i, j), self.index(i, j)) else {
                    continue;
                };
                let low = low(i, j);
                if c.kind != was || c.tile != Tile::Floor || c.top <= low {
                    continue;
                }
                self.soils.push((k, c.top + self.rise, patch));
                self.put(&(i..i + 1), &(j..j + 1), low, kind, Tile::Loose);
            }
        }
        self
    }

    /// Barranco que só se vê: quem pisa ali cai.
    pub fn slope(&mut self, x: Span, z: Span, top: f32, kind: Ground) -> &mut Self {
        for j in z {
            for i in x.clone() {
                let h = snap(
                    top - drift(Vec2::new(i as f32, j as f32), 2.1, 33) * 2.4,
                    0.5,
                );
                self.put(&(i..i + 1), &(j..j + 1), h, kind, Tile::Void);
            }
        }
        self
    }

    /// Pedra alta de um bloco de fundura, com o pé rachado, na coluna `x`. Quando o pé
    /// quebra, ela tomba para o leste e fica deitada.
    pub fn lean(&mut self, x: i32, z: Span) -> &mut Self {
        self.tile(x..x + 1, z.clone(), Tile::Leaning);
        let low = IVec2::new(x, z.start) + self.pen + MARGIN;
        let wide = z.end - z.start;
        self.leans.push(Lean {
            base: land::Area {
                low,
                size: IVec2::new(1, wide),
            },
            lie: land::Area {
                low: low + IVec2::X,
                size: IVec2::new(TALL, wide),
            },
            since: None,
        });
        self
    }

    /// Montinhos de meia laje perto da borda, para o chão não ser uma mesa.
    pub fn rough(&mut self, x: Span, z: Span, free: impl Fn(Vec2) -> bool) -> &mut Self {
        for j in z {
            for i in x.clone() {
                let p = Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
                let Some(c) = self.get(i, j).filter(|c| {
                    c.tile == Tile::Floor && matches!(c.kind, Ground::Grass | Ground::Dirt)
                }) else {
                    continue;
                };
                let rim = [(-2, 0), (2, 0), (0, -2), (0, 2)]
                    .iter()
                    .any(|(a, b)| self.get(i + a, j + b).is_none());
                let n = drift(p, 4.2, 7) + if rim { 0.3 } else { 0. };
                if n > 0.82 && free(p) {
                    self.set(
                        i,
                        j,
                        Spot {
                            top: c.top + 0.5,
                            ..c
                        },
                    );
                }
            }
        }
        self
    }

    /// De cada casa vazia, o chão mais perto.
    fn nearest(&self) -> Vec<Option<usize>> {
        let (w, h) = (self.w, self.h);
        let at = |i: usize| Vec2::new((i as i32 % w) as f32, (i as i32 / w) as f32);
        let mut near: Vec<Option<usize>> = (0..self.cells.len())
            .map(|i| self.cells[i].filter(|c| c.tile != Tile::Void).map(|_| i))
            .collect();
        let mut pull = |x: i32, z: i32, around: &[(i32, i32)]| {
            let i = (z * w + x) as usize;
            for (a, b) in around {
                let (x, z) = (x + a, z + b);
                if x < 0 || z < 0 || x >= w || z >= h {
                    continue;
                }
                let Some(k) = near[(z * w + x) as usize] else {
                    continue;
                };
                let d = |k: usize| at(k).distance_squared(at(i));
                if near[i].is_none_or(|old| d(k) < d(old)) {
                    near[i] = Some(k);
                }
            }
        };
        for z in 0..h {
            for x in 0..w {
                pull(x, z, &[(-1, 0), (0, -1), (-1, -1), (1, -1)]);
            }
            for x in (0..w).rev() {
                pull(x, z, &[(1, 0)]);
            }
        }
        for z in (0..h).rev() {
            for x in (0..w).rev() {
                pull(x, z, &[(1, 0), (0, 1), (1, 1), (-1, 1)]);
            }
            for x in 0..w {
                pull(x, z, &[(-1, 0)]);
            }
        }
        near
    }

    /// Até que altura a paisagem pode ir sem tapar o chão que está atrás dela. A
    /// câmera olha do sudeste.
    fn ceiling(&self, lay: &impl Fn(IVec2) -> Lay) -> Vec<f32> {
        let mut cap = vec![f32::INFINITY; self.cells.len()];
        for &(i, top) in &self.decks {
            cap[i] = top - UNDER;
        }
        for z in 0..self.h {
            let back = lay(IVec2::new(0, z - MARGIN)).calm;
            for x in 0..self.w {
                let i = (z * self.w + x) as usize;
                for (a, b, rise) in [(1, 0, 0.3), (0, 1, 0.4), (1, 1, 0.6)] {
                    if x >= a && z >= b {
                        let from = cap[((z - b) * self.w + x - a) as usize];
                        cap[i] = cap[i].min(from + rise);
                    }
                }
                if let Some(c) = self.cells[i]
                    && !back
                    && !matches!(c.tile, Tile::Wall | Tile::Void | Tile::Vane)
                {
                    cap[i] = cap[i].min(c.top - 0.6);
                }
            }
        }
        cap
    }

    /// Morro atrás, vale na frente. A altura parte do chão mais perto, em `near`.
    fn wild(&self, p: IVec2, near: Option<usize>, cap: f32, lay: Lay) -> Option<Wild> {
        let near = near.filter(|_| !lay.indoors)?;
        let q = IVec2::new(near as i32 % self.w, near as i32 / self.w) - MARGIN;
        let here = self.cells[near].unwrap().top;
        let way = (q - p).as_vec2();
        let d = way.length();
        let p = p.as_vec2() + 0.5;
        let rough = drift(p, 5.5, 2) * 0.65 + drift(p, 2.1, 3) * 0.35;
        if d > SIGHT + rough * 6. - 3. {
            return None;
        }
        // `way` aponta para a área de jogo: positivo quer dizer que ela fica a
        // leste ou ao sul daqui, então este bloco está atrás dela.
        let behind = if lay.airy { -d } else { way.x + way.y };
        // Entre o morro e o vale a encosta desce em leque, sem virar paredão.
        let lean = (behind.abs() / d.max(0.1) / 0.9).min(1.);
        let hill = |h: f32| {
            let kind = if rough > 0.6 {
                Ground::Rock
            } else {
                Ground::Grass
            };
            // Morro que taparia o chão de trás baixa até sair da frente.
            let h = snap(
                h.min(cap.max(lay.level + VALLEY)),
                if d < 3. { 0.5 } else { 1. },
            );
            let tile = if h < here - 0.6 && !lay.plain {
                Tile::Void
            } else {
                Tile::Wall
            };
            Wild {
                top: h,
                kind,
                tile,
                d,
            }
        };
        if lay.ridge > 0. {
            let h = lay.level + lay.ridge + rough * 4.;
            return Some(hill(h.min(here + 1. + d * 2.2)));
        }
        if behind > 0. {
            let rise = (1.6 + d * 0.8 + rough * 3.6).min(8. + rough * 3.);
            return Some(hill(here + 1. + (rise - 1.).max(0.) * lean));
        }
        if lay.plain {
            // Junto do caminho a colina nasce na altura dele, e cresce para longe.
            let far = ((d - 1.) / 8.).clamp(0., 1.);
            let swell = lay.level - 4. + drift(p, 11., 6) * 9.;
            return Some(hill(here + (swell - here) * far + (rough - 0.4) * 2.));
        }
        let shelf = if d < 2. + rough * 2. { 0.5 } else { 1.9 };
        let shelf = if lay.airy { shelf + 0.9 } else { shelf };
        let deep = lay.level + VALLEY + rough * 2.;
        let fall = (0.8 + d * shelf + rough * 1.5) * (0.25 + 0.75 * lean);
        let h = (here - fall).max(deep);
        let kind = if h > deep + 0.5 && (rough < 0.45 || lay.airy) {
            Ground::Rock
        } else {
            Ground::Grass
        };
        Some(Wild {
            top: snap(h, 1.),
            kind,
            tile: Tile::Void,
            d,
        })
    }

    /// Altura da margem da água ou da lava encostada nesta casa, se houver.
    fn shore(&self, i: usize) -> Option<f32> {
        self.sides(i)
            .filter_map(|k| self.cells[k])
            .filter(|c| matches!(c.kind, Ground::Bed | Ground::Lava))
            .map(|c| c.top)
            .reduce(f32::max)
    }
    fn sides(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (w, h) = (self.w, self.h);
        let (x, z) = (i as i32 % w, i as i32 / w);
        [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(move |(a, b)| (x + a, z + b))
            .filter(move |(x, z)| (0..w).contains(x) && (0..h).contains(z))
            .map(move |(x, z)| (z * w + x) as usize)
    }

    /// A beirada comida de um pátio não pode deixar vão entre o chão e a água: o chão
    /// se estende até ela.
    fn banks(&mut self) {
        let found: Vec<(usize, Spot)> = (0..self.cells.len())
            .filter_map(|i| Some((i, self.bank(i)?)))
            .collect();
        for (i, c) in found {
            self.cells[i] = Some(c);
        }
    }

    /// O chão que chega à água por cima desta casa vazia.
    fn bank(&self, i: usize) -> Option<Spot> {
        if self.cells[i].is_some() {
            return None;
        }
        let bank = self.shore(i)?;
        self.sides(i)
            .filter_map(|k| self.cells[k])
            .find(|c| c.tile == Tile::Floor && c.foot.is_none() && (c.top - bank).abs() <= 0.5)
    }

    /// Onde a água ou a lava encosta na paisagem, uma beira de pedra a segura. Mais baixa
    /// que ela, a paisagem a deixaria solta no ar.
    fn rims(&self, hills: &mut [Option<Wild>]) {
        for (i, hill) in hills.iter_mut().enumerate() {
            let (Some(hill), Some(bank)) = (hill, self.shore(i)) else {
                continue;
            };
            if hill.top < bank + 0.5 {
                let (x, z) = (i as i32 % self.w, i as i32 / self.w);
                hill.top = bank + 0.5 + 0.5 * (noise(x, z) % 2) as f32;
                hill.kind = Ground::Rock;
                hill.tile = Tile::Wall;
            }
        }
    }

    /// Buraco de um ou dois blocos no meio do morro parece poço, e não pedra: sobe
    /// até o vizinho mais baixo dos que o cercam.
    fn fill_wells(&self, hills: &mut [Option<Wild>]) {
        for _ in 0..3 {
            let tops: Vec<Option<f32>> = hills.iter().map(|w| w.as_ref().map(|w| w.top)).collect();
            for i in 0..hills.len() {
                let Some(here) = tops[i] else { continue };
                let mut high: Vec<f32> = self
                    .sides(i)
                    .filter_map(|k| tops[k])
                    .filter(|t| *t > here)
                    .collect();
                if high.len() >= 3 {
                    high.sort_by(f32::total_cmp);
                    hills[i].as_mut().unwrap().top = high[0];
                }
            }
        }
    }

    /// O morro passa por baixo da ponte e ao lado dela, nunca por dentro do tabuleiro.
    fn clear_decks(&self, hills: &mut [Option<Wild>]) {
        for &(i, top) in &self.decks {
            for k in self.sides(i).chain([i]) {
                if let Some(hill) = &mut hills[k] {
                    hill.top = hill.top.min(top - UNDER);
                }
            }
        }
    }

    /// `lay` diz o que é cada lugar do mapa, em blocos da área de jogo.
    pub fn finish(mut self, lay: impl Fn(IVec2) -> Lay) -> Room {
        self.banks();
        let near = self.nearest();
        let cap = self.ceiling(&lay);
        let mut hills: Vec<Option<Wild>> = (0..self.cells.len())
            .map(|i| {
                let p = IVec2::new(i as i32 % self.w, i as i32 / self.w) - MARGIN;
                let place = lay(p);
                // Na pista da fuga o morro passa depressa: pilares largos, sem picotado.
                let wide = p.div_euclid(IVec2::splat(3)) * 3 + 1;
                let k = ((wide.y + MARGIN) * self.w + wide.x + MARGIN) as usize;
                if self.cells[i].is_some() {
                    None
                } else if place.calm && self.cells.get(k).is_some_and(Option::is_none) {
                    self.wild(wide, near[k], cap[i], place)
                } else {
                    self.wild(p, near[i], cap[i], place)
                }
            })
            .collect();
        self.fill_wells(&mut hills);
        self.clear_decks(&mut hills);
        self.rims(&mut hills);
        let mut land = Land::empty(self.w, self.h);
        let mut scape = Vec::with_capacity(self.cells.len());
        for i in 0..self.cells.len() {
            let p = IVec2::new(i as i32 % self.w, i as i32 / self.w) - MARGIN;
            let place = lay(p);
            let (level, theme) = (place.level, place.theme);
            // Na Forja o fundo do vale e dos buracos some, e a lava aparece.
            let molten = |top: f32, pit: bool| place.sea && (pit || top < level + VALLEY + 2.6);
            let Some(c) = self.cells[i] else {
                let found = hills[i].take();
                let bare = found.as_ref().is_none_or(|w| molten(w.top, false));
                let Wild { top, kind, tile, d } = found.unwrap_or(Wild {
                    top: level + VALLEY,
                    kind: Ground::Grass,
                    tile: Tile::Void,
                    d: 0.,
                });
                let free = d > 4.5 && !place.calm && cap[i] - top > 8.;
                let floor = if tile == Tile::Void { level } else { top };
                land.cells[i] = Cell::new(tile, floor * CELL);
                scape.push(Scape {
                    top: if bare { level + LAVA - 0.6 } else { top },
                    kind,
                    wild: true,
                    bare,
                    free,
                    theme,
                });
                continue;
            };
            let walk = match c.tile {
                Tile::River => c.top - 0.5,
                _ => c.foot.unwrap_or(c.top),
            };
            land.cells[i] = Cell::new(c.tile, walk * CELL);
            land.cells[i].spikes = c.spikes;
            let (top, kind) = if c.tile == Tile::Span {
                (level + VALLEY, Ground::Pit)
            } else {
                (
                    match c.kind {
                        Ground::Bed => c.top - 2.,
                        Ground::Pit => c.top + VALLEY,
                        _ => c.top,
                    },
                    c.kind,
                )
            };
            let bare = molten(f32::INFINITY, kind == Ground::Pit);
            scape.push(Scape {
                top: if bare { level + LAVA - 0.6 } else { top },
                kind,
                wild: false,
                bare,
                free: false,
                theme,
            });
        }
        for (i, top) in &self.decks {
            land.cells[*i].deck = Some(top * CELL);
        }
        for &(i, goal, patch) in &self.soils {
            let c = &mut land.cells[i];
            c.soil = Some(Soil {
                low: c.top,
                goal: goal * CELL,
                patch,
                since: None,
            });
        }
        land.leans = self.leans;
        // Do vale, quem voa vê a beirada no nível dela.
        for i in 0..land.cells.len() {
            if land.cells[i].tile == Tile::Void {
                let (a, b) = land.column(i);
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .filter_map(|(x, y)| land.index(a + x, b + y))
                    .filter(|&k| matches!(land.cells[k].tile, Tile::Floor | Tile::Plate))
                    .map(|k| land.cells[k].top)
                    .fold(f32::NEG_INFINITY, f32::max);
                if near.is_finite() {
                    land.cells[i].top = near;
                }
            }
        }
        Room {
            land,
            scape,
            props: self.props,
            marks: self.marks,
        }
    }
}
