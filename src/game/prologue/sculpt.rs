//! Esculpe uma sala em blocos, no jeito aprovado do protótipo de relevo. Aqui tudo
//! se mede em blocos, com altura em meias lajes; [`Sculptor::finish`] entrega o
//! terreno das regras e o que a tela pinta.
//!
//! O mapa sobe para longe da câmera: a oeste e ao norte da área de jogo nasce
//! morro, a leste e ao sul o chão despenca no vale. Nenhuma borda fica reta.
use crate::game::{
    rules::land::{CELL, Cell, Land, Tile},
    visuals::surfaces::noise,
};
use bevy::prelude::*;
use std::ops::Range;

/// Paisagem em volta da área de jogo.
pub const MARGIN: i32 = 11;
/// Fundo do vale e dos buracos, em relação ao chão da sala.
pub const VALLEY: f32 = -10.;
/// Quanto a água fica abaixo da margem.
pub const POOL: f32 = 0.66;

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
    /// Fundo do rio, com água por cima.
    Bed,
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
}

type Span = Range<i32>;

pub struct Sculptor {
    w: i32,
    h: i32,
    cells: Vec<Option<Spot>>,
    decks: Vec<(i32, i32, f32)>,
    marks: Vec<(char, Vec2)>,
    /// Paisagem de blocos largos.
    pub calm: bool,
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
            marks: vec![],
            calm: false,
        }
    }

    fn index(&self, x: i32, z: i32) -> Option<usize> {
        let (x, z) = (x + MARGIN, z + MARGIN);
        (x >= 0 && z >= 0 && x < self.w && z < self.h).then(|| (z * self.w + x) as usize)
    }
    fn get(&self, x: i32, z: i32) -> Option<Spot> {
        self.index(x, z).and_then(|i| self.cells[i])
    }
    pub fn top(&self, x: i32, z: i32) -> f32 {
        self.get(x, z).map_or(0., |c| c.top)
    }

    fn set(&mut self, x: i32, z: i32, spot: Spot) {
        if let Some(i) = self.index(x, z) {
            self.cells[i] = Some(spot);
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
                self.decks.push((i, j, top));
            }
        }
        self
    }

    pub fn mark(&mut self, c: char, at: &[(f32, f32)]) -> &mut Self {
        self.marks
            .extend(at.iter().map(|(x, z)| (c, Vec2::new(*x, *z))));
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

    /// Morro atrás, vale na frente. A altura parte do chão mais perto.
    fn wild(&self, x: i32, z: i32) -> (f32, Ground, Tile) {
        // Na pista da fuga o morro passa depressa: pilares largos, sem picotado.
        let (x, z) = if self.calm {
            (x.div_euclid(3) * 3 + 1, z.div_euclid(3) * 3 + 1)
        } else {
            (x, z)
        };
        let p = Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
        let mut near = (f32::INFINITY, 0., Vec2::ZERO);
        for r in 1..=MARGIN + 6 {
            let ring = (-r..=r).flat_map(|k| [(k, -r), (k, r), (-r, k), (r, k)]);
            for (a, b) in ring {
                if let Some(c) = self.get(x + a, z + b).filter(|c| c.tile != Tile::Void) {
                    let d = Vec2::new(a as f32, b as f32);
                    if d.length() < near.0 {
                        near = (d.length(), c.top, d);
                    }
                }
            }
            if near.0 <= r as f32 {
                break;
            }
        }
        let (d, here, way) = near;
        let rough = drift(p, 5.5, 2) * 0.65 + drift(p, 2.1, 3) * 0.35;
        // `way` aponta para a área de jogo: positivo quer dizer que ela fica a
        // leste ou ao sul daqui, então este bloco está atrás dela.
        let behind = way.x + way.y;
        // Entre o morro e o vale a encosta desce em leque, sem virar paredão.
        let lean = (behind.abs() / d.max(0.1) / 0.9).min(1.);
        if behind > 0. {
            let rise = (1.6 + d * 0.8 + rough * 3.6).min(8. + rough * 3.);
            let h = here + 1. + (rise - 1.).max(0.) * lean;
            let kind = if rough > 0.6 {
                Ground::Rock
            } else {
                Ground::Grass
            };
            (snap(h, if d < 3. { 0.5 } else { 1. }), kind, Tile::Wall)
        } else {
            let shelf = if d < 2. + rough * 2. { 0.5 } else { 1.9 };
            let deep = VALLEY + rough * 2.;
            let fall = (0.8 + d * shelf + rough * 1.5) * (0.25 + 0.75 * lean);
            let h = (here - fall).max(deep);
            let kind = if h > deep + 0.5 && rough < 0.45 {
                Ground::Rock
            } else {
                Ground::Grass
            };
            (snap(h, 1.), kind, Tile::Void)
        }
    }

    pub fn finish(self) -> (Land, Vec<Scape>) {
        let mut land = Land::empty(self.w, self.h);
        let mut scape = Vec::with_capacity(self.cells.len());
        for i in 0..self.cells.len() {
            let (x, z) = (i as i32 % self.w - MARGIN, i as i32 / self.w - MARGIN);
            let Some(c) = self.cells[i] else {
                let (top, kind, tile) = self.wild(x, z);
                let floor = if tile == Tile::Void { 0. } else { top };
                land.cells[i] = Cell::new(tile, floor * CELL);
                scape.push(Scape {
                    top,
                    kind,
                    wild: true,
                });
                continue;
            };
            let walk = match c.tile {
                Tile::River => c.top - 0.5,
                _ => c.top,
            };
            land.cells[i] = Cell::new(c.tile, walk * CELL);
            land.cells[i].spikes = c.spikes;
            let (top, kind) = if c.tile == Tile::Span {
                (VALLEY, Ground::Pit)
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
            scape.push(Scape {
                top,
                kind,
                wild: false,
            });
        }
        for (x, z, top) in &self.decks {
            let i = ((z + MARGIN) * self.w + x + MARGIN) as usize;
            land.cells[i].deck = Some(top * CELL);
        }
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
        for (c, at) in self.marks {
            let p = (at + MARGIN as f32) * CELL;
            land.marks.entry(c).or_default().push(p);
        }
        (land, scape)
    }
}
