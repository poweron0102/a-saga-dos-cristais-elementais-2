//! Pinta a sala: o terreno esculpido, com a cara de cada tema, e a camada que muda
//! durante a luta (raízes, rocha rachada, portões, ponte e travessias).
//!
//! O mapa é pintado em pedaços de [`PLOT`] blocos, só onde a câmera está olhando. Por
//! isso o tamanho dele não pesa na placa de vídeo nem na entrada da sala.
use crate::game::{
    prologue::{
        game::Game,
        rooms::{Prop, Theme},
        sculpt::{Ground, MARGIN, POOL, Scape, VALLEY, drift},
    },
    rules::land::{CELL, Crossing, Land, SCALE, Tile},
    visuals::{
        art::{Shape::*, *},
        dungeon::{brazier, crystals, theme as dungeon_theme},
        liquids::spray,
        scenery::*,
        surfaces::*,
    },
};
use bevy::{camera::primitives::Frustum, platform::collections::HashMap, prelude::*};
use std::{
    f32::consts::{FRAC_PI_2, PI},
    sync::Arc,
};

/// Casa que não se pinta, para a lava de baixo aparecer.
const LAVA: f32 = VALLEY - 1.;

/// Giro do sol nas salas de costume. Na fuga a câmera olha para trás, e o sol gira junto.
pub const SUN: f32 = 1.65;

/// Luz da sala.
pub fn mood(theme: Theme, chase: bool) -> Mood {
    let turn = if chase { SUN + PI + 0.5 } else { SUN };
    let c = |c: u32, k: f32, a: f32| {
        let [r, g, b, _] = color(c).to_linear().to_f32_array();
        Vec4::new(r * k, g * k, b * k, a)
    };
    match theme {
        Theme::Canal => scenery_mood(turn),
        Theme::Cold => Mood {
            sky: c(0x9fb8f2, 0.6, 1.),
            earth: c(0x51557c, 0.72, 0.8),
            sun: c(0xffe6c4, 1.62, turn),
            abyss: c(0x2f4f86, 0.7, 0.07),
        },
        Theme::Rust => Mood {
            sky: c(0xb9a6d8, 0.56, 1.),
            earth: c(0x6b4550, 0.72, 0.7),
            sun: c(0xffc083, 1.9, turn),
            abyss: c(0x5c3448, 0.7, 0.07),
        },
        Theme::Ember => Mood {
            sky: c(0xb490c0, 0.5, 1.15),
            earth: c(0x7a3430, 0.9, 0.3),
            sun: c(0xffad7c, 1.55, turn),
            abyss: c(0xc8401c, 0.42, 0.05),
        },
    }
}

fn scenery_mood(turn: f32) -> Mood {
    crate::game::visuals::scenery::mood(turn)
}

/// Topo, lateral e faixa do alto de cada chão.
fn faces(theme: Theme, kind: Ground) -> (u32, u32, f32) {
    use Ground::*;
    use Theme::*;
    let canal = match kind {
        Grass => (MOSS | GRASS, EARTH | ROCK, 0.17),
        Dirt => (0xcb9a68 | PLASTER, EARTH | ROCK, 0.1),
        Cobble => (0xd6c3a2 | COBBLE, 0x9c8a78 | BRICK, 0.14),
        Stone => (0xb9c2b4 | SLATE, 0x7f8f8c | BRICK, 0.14),
        Stair => (0xd9d3bd | SLATE, 0xa39c8c | SLATE, 0.16),
        Mosaic => (0x9fd0c8 | MOSAIC, 0x7f8f8c | BRICK, 0.),
        Brick => (0xa9b3a8 | SLATE, 0x86938f | BRICK, 0.16),
        Rock => (0xa7a194 | ROCK, 0x8f887f | ROCK, 0.),
        Iron => (0x8d97a6 | PLATE, 0x5c6675 | PLATE, 0.1),
        Plank => (0xc68a5c | PLANK, 0x8a5a3c | PLANK, 0.),
        Bed => (0x54808a | ROCK, 0x6f7d78 | ROCK, 0.),
        Pit => (0x2c3440 | ROCK, 0x4a5058 | ROCK, 0.),
    };
    match (theme, kind) {
        (Canal, _) | (_, Plank | Pit) => canal,
        (Cold, Grass) => (0x7ba583 | GRASS, 0x7d6f78 | ROCK, 0.17),
        (Cold, Dirt) => (0xaea6ae | PLASTER, 0x7d6f78 | ROCK, 0.1),
        (Cold, Cobble) => (0xc3cbe0 | COBBLE, 0x8088a6 | BRICK, 0.14),
        (Cold, Stone) => (0xa7b4d0 | SLATE, 0x73809f | BRICK, 0.14),
        (Cold, Stair) => (0xd6dcec | SLATE, 0x98a2be | SLATE, 0.16),
        (Cold, Mosaic) => (0x9cc4e4 | MOSAIC, 0x73809f | BRICK, 0.),
        (Cold, Brick) => (0x9aa6c4 | SLATE, 0x7480a2 | BRICK, 0.16),
        (Cold, Rock) => (0x99a0b4 | ROCK, 0x7f8599 | ROCK, 0.),
        (Cold, _) => canal,
        (Rust, Grass) => (0xb49c58 | GRASS, 0x9a5e44 | ROCK, 0.17),
        (Rust, Dirt) => (0xc48a62 | PLASTER, 0x9a5e44 | ROCK, 0.1),
        (Rust, Cobble) => (0xd3b090 | COBBLE, 0x936a5c | BRICK, 0.14),
        (Rust, Stone) => (0xbba79c | SLATE, 0x8a6660 | BRICK, 0.14),
        (Rust, Stair) => (0xe0cdb4 | SLATE, 0xa68a78 | SLATE, 0.16),
        (Rust, Mosaic) => (0xd8a878 | MOSAIC, 0x8a6660 | BRICK, 0.),
        (Rust, Brick) => (0xb08f84 | SLATE, 0x94685c | BRICK, 0.16),
        (Rust, Rock) => (0xa7887a | ROCK, 0x8c6a5e | ROCK, 0.),
        (Rust, Iron) => (0xa58d86 | PLATE, 0x7a5a58 | PLATE, 0.1),
        (Rust, Bed) => canal,
        (Ember, Grass) => (0x7a6470 | BASALT, 0x5a444c | ROCK, 0.1),
        (Ember, Dirt) => (0x97705f | PLASTER, 0x6a4a48 | ROCK, 0.1),
        (Ember, Cobble) => (0xb79a94 | COBBLE, 0x7c5a5c | BRICK, 0.14),
        (Ember, Stone) => (0x9a8490 | SLATE, 0x6c5460 | BRICK, 0.14),
        (Ember, Stair) => (0xd0b8ac | SLATE, 0x927a78 | SLATE, 0.16),
        (Ember, Mosaic) => (0xc4847a | MOSAIC, 0x6c5460 | BRICK, 0.),
        (Ember, Brick) => (0x8c7480 | SLATE, 0x755662 | BRICK, 0.16),
        (Ember, Rock) => (0x75616c | ROCK, 0x5f4a54 | ROCK, 0.),
        (Ember, Iron) => (0x857c8e | PLATE, 0x5a4c5c | PLATE, 0.1),
        (Ember, Bed) => (0x4a6878 | ROCK, 0x5a5a68 | ROCK, 0.),
    }
}

/// Casa do terreno na conta da tela: um bloco é uma unidade.
fn spot(land: &Land, i: usize) -> Vec2 {
    let (a, b) = land.column(i);
    Vec2::new(a as f32 + 0.5, b as f32 + 0.5)
}
/// Ponto da área de jogo, em blocos, na conta da tela.
fn play(x: f32, z: f32) -> Vec2 {
    Vec2::new(x, z) + MARGIN as f32
}

struct Relief {
    w: i32,
    h: i32,
    scape: Vec<Scape>,
}

impl Relief {
    fn at(&self, i: i32, j: i32) -> Option<&Scape> {
        (i >= 0 && j >= 0 && i < self.w && j < self.h)
            .then(|| &self.scape[(j * self.w + i) as usize])
    }
    fn top(&self, p: Vec2) -> f32 {
        self.at(p.x.floor() as i32, p.y.floor() as i32)
            .map_or(VALLEY, |c| c.top)
    }
    /// As casas de um pedaço: coluna, fileira e índice.
    fn cells(&self, plot: IVec2) -> impl Iterator<Item = (i32, i32, usize)> + use<> {
        let side = PLOT as i32;
        let edge = IVec2::new(self.w, self.h);
        let low = (plot * side).clamp(IVec2::ZERO, edge);
        let high = ((plot + 1) * side).clamp(IVec2::ZERO, edge);
        let w = self.w;
        (low.y..high.y)
            .flat_map(move |z| (low.x..high.x).map(move |x| (x, z, (z * w + x) as usize)))
    }
}

/// Sombra de quem está logo fora da tela ainda aparece nela.
const NEEDED: f32 = 8.;
/// Daqui para dentro o pedaço vai sendo pintado antes de aparecer.
const SOON: f32 = 26.;
/// Passou disto, sai da memória.
const GONE: f32 = 46.;

/// Um pedaço pintado, com a camada que muda separada.
struct Plot {
    root: Entity,
    layer: Option<Entity>,
    /// Resumo do que muda aqui dentro. Zero é nada.
    sign: u64,
}

/// O cenário da sala e os pedaços dele que estão na tela.
pub struct Terra {
    root: Entity,
    theme: Theme,
    chase: bool,
    relief: Relief,
    props: HashMap<IVec2, Vec<(usize, Prop)>>,
    shade: Shade,
    /// Primeiro pedaço e o fim deles.
    low: IVec2,
    high: IVec2,
    /// O bloco mais alto, com folga para o que cresce em cima.
    roof: f32,
    plots: HashMap<IVec2, Plot>,
    /// Versão do terreno que a camada viva mostra.
    version: u32,
}

impl Terra {
    /// Anota o relevo, os enfeites e as lâmpadas. Quem pinta é [`Self::follow`].
    pub fn new(p: &mut Painter, root: Entity, g: &Game) -> Self {
        let land = &g.world.land;
        let mut scape = g.scape.clone();
        if g.theme == Theme::Ember {
            // Na Forja o fundo do vale e dos buracos some, e a lava aparece.
            for c in &mut scape {
                if c.wild && c.top < VALLEY + 2.6 || c.kind == Ground::Pit {
                    c.top = LAVA;
                }
            }
        }
        let chase = g.world.fleeing;
        let shade = shade(land.w, land.h, &scape, land);
        let relief = Relief {
            w: land.w,
            h: land.h,
            scape,
        };
        let mut props: HashMap<IVec2, Vec<(usize, Prop)>> = default();
        for (k, prop) in g.props.iter().enumerate() {
            let mut prop = *prop;
            let (x, z) = prop.place();
            let plot = plot_of(play(*x, *z));
            props.entry(plot).or_default().push((k, prop));
        }
        p.scout(|p, root| {
            for (k, prop) in g.props.iter().enumerate() {
                furnish(p, root, g.theme, &relief, *prop, k, chase);
            }
        });
        // O fundo do vale da Forja é lava, e ela vai além do terreno.
        let far = match (g.theme, chase) {
            (Theme::Ember, true) => 6,
            (Theme::Ember, false) => 4,
            _ => 0,
        };
        let size = (Vec2::new(land.w as f32, land.h as f32) / PLOT)
            .ceil()
            .as_ivec2();
        let roof = relief.scape.iter().map(|c| c.top).fold(0., f32::max) + 8.;
        Self {
            root,
            theme: g.theme,
            chase,
            relief,
            props,
            shade,
            low: IVec2::splat(-far),
            high: size + far,
            roof,
            plots: default(),
            version: land.version,
        }
    }

    /// Quanto falta para o pedaço aparecer, em blocos. Zero ou menos é na tela.
    fn away(&self, view: &Frustum, plot: IVec2) -> f32 {
        let half = Vec3::new(PLOT, self.roof - LAVA + 1., PLOT) / 2.;
        let middle = Vec3::new(
            (plot.x as f32 + 0.5) * PLOT,
            LAVA - 1. + half.y,
            (plot.y as f32 + 0.5) * PLOT,
        );
        // O plano do fundo da câmera fica muito além de qualquer mapa.
        view.half_spaces[..5]
            .iter()
            .map(|s| {
                let s = s.normal_d();
                -(s.truncate().dot(middle) + s.w + s.truncate().abs().dot(half))
            })
            .fold(f32::NEG_INFINITY, f32::max)
    }

    /// Pinta o que entrou na tela, adianta um pedaço por quadro do que vai entrar,
    /// larga o que ficou longe e refaz a camada viva onde ela mudou.
    pub fn follow(&mut self, p: &mut Painter, land: &Land, view: &Frustum, eye: Vec3) {
        let gone: Vec<IVec2> = self
            .plots
            .keys()
            .filter(|plot| self.away(view, **plot) > GONE)
            .copied()
            .collect();
        for plot in gone {
            let old = self.plots.remove(&plot).unwrap();
            p.commands.entity(old.root).despawn();
        }
        const WIDE: i32 = 14;
        let here = plot_of(eye.xz());
        let low = (here - WIDE).max(self.low);
        let high = (here + WIDE + 1).min(self.high);
        let mut next: Option<(f32, IVec2)> = None;
        for z in low.y..high.y {
            for x in low.x..high.x {
                let plot = IVec2::new(x, z);
                if self.plots.contains_key(&plot) {
                    continue;
                }
                let away = self.away(view, plot);
                if away <= NEEDED {
                    self.add(p, land, plot);
                } else if away < SOON && next.is_none_or(|n| away < n.0) {
                    next = Some((away, plot));
                }
            }
        }
        if let Some((_, plot)) = next {
            self.add(p, land, plot);
        }
        if self.version != land.version {
            self.version = land.version;
            let plots: Vec<IVec2> = self.plots.keys().copied().collect();
            for plot in plots {
                self.refresh(p, land, plot);
            }
        }
    }

    fn add(&mut self, p: &mut Painter, land: &Land, plot: IVec2) {
        let root = p
            .commands
            .spawn((
                ChildOf(self.root),
                Transform::default(),
                Visibility::default(),
            ))
            .id();
        let at = p.plot(root, plot, Some(&self.shade));
        self.paint(p, at, land, plot);
        p.flush();
        self.plots.insert(
            plot,
            Plot {
                root,
                layer: None,
                sign: 0,
            },
        );
        self.refresh(p, land, plot);
    }

    /// Refaz a camada viva do pedaço, se alguma coisa mudou nele.
    fn refresh(&mut self, p: &mut Painter, land: &Land, plot: IVec2) {
        let sign = self.sign(land, plot);
        let old = self.plots.get_mut(&plot).unwrap();
        if old.sign == sign {
            return;
        }
        old.sign = sign;
        if let Some(e) = old.layer.take() {
            p.commands.entity(e).despawn();
        }
        if sign == 0 {
            return;
        }
        let layer = p
            .commands
            .spawn((
                ChildOf(old.root),
                Transform::default(),
                Visibility::default(),
            ))
            .id();
        old.layer = Some(layer);
        let at = p.plot(layer, plot, None);
        self.layer(p, at, land, plot);
        p.flush();
    }

    fn paint(&self, p: &mut Painter, root: At, land: &Land, plot: IVec2) {
        let relief = &self.relief;
        terrain(p, root, self.theme, relief, self.chase, plot);
        water(p, root, land, relief, self.theme, plot);
        for (_, _, i) in relief.cells(plot) {
            let c = &land.cells[i];
            if c.spikes {
                stakes(p, root, spot(land, i), relief.scape[i].top);
            }
            if let Some(d) = c.deck {
                deck(p, root, land, i, d * SCALE);
            }
        }
        growth(p, root, self.theme, relief, self.chase, plot);
        for (k, prop) in self.props.get(&plot).into_iter().flatten() {
            furnish(p, root, self.theme, relief, *prop, *k, self.chase);
        }
        if self.theme == Theme::Ember {
            // O fundo do vale é lava: é dela que vem a luz de baixo.
            let middle = (plot.as_vec2() + 0.5) * PLOT;
            p.piece(
                root,
                Box,
                0xb8562c | MAGMA | GLOW,
                v(middle.x, VALLEY - 0.4, middle.y),
                v(PLOT, 0.2, PLOT),
            );
        }
    }
}

/// Luz assada: canto fica escuro, e o que é mais alto fica um pouco mais claro.
fn shade(w: i32, h: i32, scape: &[Scape], land: &Land) -> Shade {
    /// Oito pontos em volta, a um terço de bloco.
    const D: f32 = 0.34;
    const S: f32 = D * std::f32::consts::FRAC_1_SQRT_2;
    const ROUND: [Vec2; 8] = [
        Vec2::new(D, 0.),
        Vec2::new(S, S),
        Vec2::new(0., D),
        Vec2::new(-S, S),
        Vec2::new(-D, 0.),
        Vec2::new(-S, -S),
        Vec2::new(0., -D),
        Vec2::new(S, -S),
    ];
    let tops: Vec<f32> = scape.iter().map(|c| c.top).collect();
    let decks: Vec<f32> = land
        .cells
        .iter()
        .map(|c| c.deck.map_or(f32::NEG_INFINITY, |d| d * SCALE))
        .collect();
    let at = move |list: &[f32], q: Vec2| {
        let (i, j) = (q.x.floor() as i32, q.y.floor() as i32);
        if i < 0 || j < 0 || i >= w || j >= h {
            VALLEY
        } else {
            list[(j * w + i) as usize]
        }
    };
    Arc::new(move |q: Vec3, n: Vec3| {
        let level = (0.95 + q.y * 0.014).clamp(0.72, 1.06);
        if n.y > 0.6 {
            let mut near = 0f32;
            for d in ROUND {
                near += (at(&tops, q.xz() + d) - q.y).clamp(0., 1.);
            }
            let roof = if at(&decks, q.xz()) > q.y + 0.4 {
                0.86
            } else {
                1.
            };
            level * roof * (1. - near * 0.085)
        } else {
            let foot = at(&tops, q.xz() + n.xz() * 0.4);
            let up = ((q.y - foot) / 1.4).clamp(0., 1.);
            level * (0.62 + 0.38 * up)
        }
    })
}

fn terrain(p: &mut Painter, root: At, theme: Theme, relief: &Relief, chase: bool, plot: IVec2) {
    for (x, z, i) in relief.cells(plot) {
        let cell = &relief.scape[i];
        if cell.top <= LAVA {
            continue;
        }
        // A lateral que a câmera nunca vê fica de fora: o norte, ou o sul na fuga.
        let hidden = if chase { 2 } else { 0 };
        let mut side = 0;
        let drop = [(0, -1), (1, 0), (0, 1), (-1, 0)].map(|(a, b)| {
            let under = relief.at(x + a, z + b).map_or(cell.top, |n| n.top);
            let d = if side == hidden {
                0.
            } else {
                (cell.top - under).max(0.)
            };
            side += 1;
            d
        });
        let (face, wall, lip) = faces(theme, cell.kind);
        // Cada bloco tem um tom, e a grade aparece sem precisar de linha.
        let k = 0.93 + (noise(x * 7, z * 13) % 16) as f32 * 0.009;
        let (cx, cz) = (x as f32 + 0.5, z as f32 + 0.5);
        let top = v(cx, cell.top, cz);
        let soil = 1.5 + (noise(x, z * 5) % 3) as f32 * 0.5;
        let soft = matches!(cell.kind, Ground::Grass | Ground::Dirt);
        let deep = drop.iter().any(|d| *d > soil + 0.6);
        if soft && deep {
            // Barranco alto: terra em cima, pedra embaixo.
            p.tower(
                root,
                (toned(face, k), toned(wall, k)),
                top,
                0.5,
                drop.map(|d| d.min(soil)),
                lip,
            );
            let (face, wall, _) = faces(theme, Ground::Rock);
            p.tower(
                root,
                (toned(face, k), toned(wall, k)),
                top - Vec3::Y * soil,
                0.5,
                drop.map(|d| (d - soil).max(0.)),
                0.,
            );
            continue;
        }
        p.tower(root, (toned(face, k), toned(wall, k)), top, 0.5, drop, lip);
        litter(p, root, theme, cell, top, noise(x + 5, z + 23));
    }
}

/// Cascalho, folhas caídas, parafusos e brasas.
fn litter(p: &mut Painter, root: At, theme: Theme, cell: &Scape, top: Vec3, seed: u32) {
    use Ground::*;
    let ink = match (theme, cell.kind) {
        (_, Dirt) => toned(faces(theme, Dirt).0 & 0xffffff, 0.86),
        (Theme::Canal, Stone | Cobble) if !cell.wild => 0x9fa85a,
        (Theme::Cold, Stone | Cobble) if !cell.wild => 0x8494b8,
        (Theme::Rust, Stone | Iron) if !cell.wild => 0x9a5a3c,
        (Theme::Ember, Grass | Rock) if seed.is_multiple_of(3) => 0xff6a2a | GLOW,
        (Theme::Ember, Stone | Iron) if !cell.wild => 0x54404a,
        _ => return,
    };
    let many = if ink & GLOW != 0 {
        1
    } else {
        (seed % 7).saturating_sub(4)
    };
    for i in 0..many {
        let pick = |n: u32| ((seed >> (n + i * 3)) % 9) as f32 * 0.1 - 0.4;
        let d = 0.09 + (seed >> i & 3) as f32 * 0.03;
        p.part(
            root,
            Box,
            ink,
            top + v(pick(2), 0.02, pick(6)),
            v(d * 1.4, 0.06, d),
            yaw(i as f32 + seed as f32),
        );
    }
}

fn water(p: &mut Painter, root: At, land: &Land, relief: &Relief, theme: Theme, plot: IVec2) {
    let blue = match theme {
        Theme::Ember => 0x3f9cc8,
        _ => 0x46b4d6,
    } | WATER
        | GLOW;
    let wet = |i: i32, j: i32| relief.at(i, j).is_some_and(|c| c.kind == Ground::Bed);
    let side = PLOT as i32;
    let end = ((plot.x + 1) * side).min(land.w);
    for j in (plot.y * side).max(0)..((plot.y + 1) * side).min(land.h) {
        let mut i = (plot.x * side).max(0);
        while i < end {
            if !wet(i, j) {
                i += 1;
                continue;
            }
            let start = i;
            while i < end && wet(i, j) && i - start < 6 {
                i += 1;
            }
            let bank = relief.at(start, j).unwrap().top + 2.;
            let wide = (i - start) as f32;
            p.piece(
                root,
                Box,
                blue,
                v(start as f32 + wide / 2., bank - POOL - 0.05, j as f32 + 0.5),
                v(wide, 0.1, 1.),
            );
        }
    }
}

fn stakes(p: &mut Painter, root: At, at: Vec2, top: f32) {
    let base = v(at.x, top, at.y);
    p.piece(
        root,
        Box,
        0x4a4f66 | PLATE,
        base + Vec3::Y * 0.06,
        v(1., 0.12, 1.),
    );
    for (k, (a, b)) in [(-0.27, -0.26), (0.26, -0.22), (-0.22, 0.27), (0.27, 0.26)]
        .into_iter()
        .enumerate()
    {
        let h = 0.92 + 0.12 * (k % 3) as f32;
        let lean = roll(-a * 0.5) * pitch(b * 0.5);
        p.part(
            root,
            Point,
            0xc9d4e4,
            base + v(a, h * 0.5 + 0.1, b),
            v(0.3, h, 0.3),
            lean,
        );
        p.part(
            root,
            Tube,
            0xb0402f,
            base + v(a, 0.2, b),
            v(0.3, 0.12, 0.3),
            lean,
        );
    }
}

/// Tabuleiro de madeira com guarda-corpo do lado aberto.
fn deck(p: &mut Painter, root: At, land: &Land, i: usize, y: f32) {
    let (a, b) = land.column(i);
    let at = spot(land, i);
    let k = 0.9 + (noise(a, b * 3) % 9) as f32 * 0.022;
    p.piece(
        root,
        Box,
        toned(0xc68a5c | PLANK, k),
        v(at.x, y - 0.12, at.y),
        v(1.02, 0.24, 0.96),
    );
    for s in [-1, 1] {
        let open = land
            .index(a + s, b)
            .is_none_or(|n| land.cells[n].deck.is_none());
        let ground = land
            .index(a + s, b)
            .map_or(0., |n| land.cells[n].top * SCALE);
        if !open || ground > y - 0.6 {
            continue;
        }
        let x = at.x + s as f32 * 0.5;
        p.piece(
            root,
            Box,
            TIMBER | PLANK,
            v(x, y - 0.36, at.y),
            v(0.24, 0.3, 1.),
        );
        for h in [0.45, 0.85] {
            p.piece(root, Box, TIMBER, v(x, y + h, at.y), v(0.1, 0.12, 1.));
        }
        if b % 2 == 0 {
            p.piece(
                root,
                Box,
                0x734535,
                v(x, y + 0.45, at.y),
                v(0.22, 1.2, 0.22),
            );
        }
        if b % 4 == 1 {
            let foot = land.cells[i].top * SCALE - 1.;
            p.piece(
                root,
                Box,
                TIMBER | PLANK,
                v(x, (y + foot) * 0.5 - 0.3, at.y),
                v(0.42, y - foot, 0.42),
            );
        }
    }
}

fn growth(p: &mut Painter, root: At, theme: Theme, relief: &Relief, chase: bool, plot: IVec2) {
    if theme == Theme::Ember {
        return;
    }
    let hues = match theme {
        Theme::Cold => [0x4f8a6a, 0x5c9a78, 0x47806e, 0x74a884],
        Theme::Rust => [0xb8763a, 0xc98f42, 0xa65c36, 0xd2a452],
        _ => LEAVES,
    };
    for (x, z, i) in relief.cells(plot) {
        let cell = &relief.scape[i];
        let at = Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
        let top = v(at.x, cell.top, at.y);
        let seed = noise(x + 311, z + 97);
        let lush = drift(at, 6., 12);
        if cell.kind == Ground::Grass {
            let dense = match (theme, cell.wild) {
                (Theme::Rust, _) => 9,
                (_, true) => 3,
                _ => 4,
            };
            if seed.is_multiple_of(dense) || lush > 0.72 && seed.is_multiple_of(2) {
                tufts(p, root, top, seed);
            } else if seed % 19 == 3 && cell.wild && cell.top > VALLEY + 5. {
                bush(p, root, top, seed);
            }
        }
        if cell.kind == Ground::Bed && seed.is_multiple_of(23) && theme == Theme::Canal {
            reeds(p, root, v(at.x, cell.top + 2. - POOL - 0.1, at.y), seed);
        }
        if !cell.wild || cell.kind != Ground::Grass || chase {
            continue;
        }
        // Árvore só onde a copa não tapa a área de jogo: morros a oeste e ao
        // norte, e o fundo do vale.
        let deep = cell.top < -4.;
        let back = x < 6 || z < 6;
        if (deep || back) && lush > 0.38 && x % 4 == 1 && z % 4 == 2 {
            let nudge = Vec2::new((seed % 3) as f32 - 1., ((seed >> 3) % 3) as f32 - 1.);
            let foot = relief.top(at + nudge);
            if (foot - cell.top).abs() < 1.6 {
                let at = at + nudge;
                oak_in(p, root, v(at.x, foot, at.y), seed, hues);
            }
        }
    }
}

/// Monte de sucata: chapas, rodas e canos meio enterrados.
fn scrap(p: &mut Painter, root: At, at: Vec3, n: u32, seed: u32) {
    let hues = [0x8c5a44, 0x6d7488, 0xa9623c, 0x55607a, 0xb98a4a];
    for i in 0..n {
        let k = noise((seed as i32).wrapping_mul(13) + i as i32, 7 + i as i32);
        let pick = |n: u32| ((k >> n) % 11) as f32 / 10. - 0.5;
        let spread = 0.5 + n as f32 * 0.14;
        let lift = 0.16 + 0.34 * (1. - (pick(3).abs() + pick(9).abs())).max(0.);
        let spot = at + v(pick(3) * spread * 2., lift, pick(9) * spread * 2.);
        let c = hues[(k % 5) as usize];
        let turn = yaw(k as f32) * roll(pick(5) * 1.4) * pitch(pick(7) * 1.2);
        match k % 4 {
            0 => p.part(root, Box, c | PLATE, spot, v(0.95, 0.12, 0.7), turn),
            1 => {
                p.part(root, Tube, c, spot, v(0.7, 0.16, 0.7), turn);
                p.part(root, Tube, DARK, spot, v(0.26, 0.2, 0.26), turn);
            }
            2 => p.part(root, Tube, c, spot, v(0.22, 1.1, 0.22), turn),
            _ => p.part(root, Box, c | PLATE, spot, v(0.5, 0.42, 0.46), turn),
        }
    }
}

/// Cano grosso com flanges, em pé, com uma curva no alto.
fn pipe(p: &mut Painter, root: At, at: Vec3, h: f32, hot: bool) {
    let c = 0x9c6a50;
    p.piece(root, Tube, c, at + Vec3::Y * h * 0.5, v(0.62, h, 0.62));
    for y in [0.12, h * 0.5, h - 0.1] {
        p.piece(root, Tube, BRASS, at + Vec3::Y * y, v(0.82, 0.16, 0.82));
    }
    p.part(
        root,
        Tube,
        c,
        at + v(-0.6, h + 0.16, 0.),
        v(0.6, 1.5, 0.6),
        roll(FRAC_PI_2),
    );
    p.piece(root, Ball, c, at + Vec3::Y * (h + 0.16), Vec3::splat(0.68));
    if hot {
        p.piece(
            root,
            Box,
            0xff7a2a | GLOW,
            at + v(0., h * 0.72, 0.31),
            v(0.2, 0.34, 0.06),
        );
        p.lamp(root, at + v(0., h * 0.72, 0.9), 0xff7a2a, 90000., 1.);
    }
}

fn furnish(
    p: &mut Painter,
    root: At,
    theme: Theme,
    relief: &Relief,
    prop: Prop,
    k: usize,
    chase: bool,
) {
    let put = |x: f32, z: f32| {
        let q = play(x, z);
        v(q.x, relief.top(q), q.y)
    };
    let seed = noise(k as i32, 41);
    match prop {
        Prop::Brazier(x, z) => {
            let at = p.nest(root, put(x, z), Quat::IDENTITY, Vec3::splat(0.72));
            brazier(p, at, Vec3::ZERO, x);
        }
        Prop::Torch(x, z) => torch(p, root, put(x, z)),
        Prop::Column(x, z, h) => column(p, root, put(x, z), h),
        Prop::Crates(x, z, n) => crates(p, root, put(x, z), n),
        Prop::Scrap(x, z, n) => scrap(p, root, put(x, z), n, seed),
        Prop::Gear(x, z, d, pace) => {
            // Encostada na parede do norte, metade enterrada. Na fuga, de lado.
            let q = play(x, z);
            let face = if chase {
                yaw(FRAC_PI_2)
            } else {
                Quat::IDENTITY
            };
            let base = relief.top(q);
            gear(p, root, v(q.x, base + d * 0.12, q.y), face, d, pace);
        }
        Prop::Pipe(x, z, h) => pipe(p, root, put(x, z), h, theme == Theme::Ember),
        Prop::Crystal(x, z, c) => crystals(p, root, put(x, z), c, seed),
        Prop::Arch(x, z) => {
            let mut look = dungeon_theme(1);
            let (stone, wall, _) = faces(theme, Ground::Brick);
            (look.stone, look.wall) = (stone, wall);
            let at = put(x, z);
            let sill = p.nest(root, at + v(0., 0., -0.5), Quat::IDENTITY, v(1.35, 1.1, 1.));
            arch(p, sill, &look);
        }
        Prop::Coil(x, z) => coil(p, root, put(x, z), FRAC_PI_2),
        Prop::Fall(x, z, h) => {
            let q = play(x, z);
            let pool = relief.top(q) + 2. - POOL;
            p.piece(
                root,
                Box,
                0x8fdcff | WATER | GLOW,
                v(q.x, pool + h * 0.5, q.y),
                v(3., h, 0.24),
            );
            p.piece(
                root,
                Box,
                BRASS,
                v(q.x, pool + h, q.y - 0.1),
                v(3.4, 0.5, 0.8),
            );
            spray(p, root, v(q.x, pool, q.y + 0.4), 2.4);
        }
    }
}

/// O arco de saída, sem folha: quem fecha a passagem é o portão da camada viva.
fn arch(p: &mut Painter, root: At, look: &crate::game::visuals::dungeon::Theme) {
    for sign in [-1., 1.] {
        let foot = Vec3::X * sign * 2.6;
        p.piece(root, Box, look.wall, foot + Vec3::Y * 1.8, v(0.9, 3.6, 0.9));
        p.piece(
            root,
            Box,
            look.stone,
            foot + Vec3::Y * 0.2,
            v(1.2, 0.4, 1.2),
        );
        p.piece(
            root,
            Box,
            look.stone,
            foot + Vec3::Y * 3.6,
            v(1.2, 0.34, 1.2),
        );
        p.gem(root, look.crystal, foot + v(0., 2.3, 0.6), 0.42);
    }
    p.piece(root, Box, look.wall, Vec3::Y * 4.1, v(6.6, 0.7, 1.));
    p.part(
        root,
        Box,
        BRASS,
        v(0., 4.1, 0.5),
        v(0.9, 0.9, 0.24),
        roll(std::f32::consts::FRAC_PI_4),
    );
}

// ---------- camada viva ----------
/// Raízes, rachaduras, portões, ponte, placa e o que atravessa a água. Fica fora da
/// malha do terreno, e só o pedaço que mudou é refeito.
impl Terra {
    /// Tudo o que decide a cara da camada viva do pedaço, num número só.
    fn sign(&self, land: &Land, plot: IVec2) -> u64 {
        let mut sign = 0u64;
        for (_, _, i) in self.relief.cells(plot) {
            let c = &land.cells[i];
            let state = match c.tile {
                Tile::Root => 1 + u64::from(c.fire > 0.),
                Tile::Cracked => 3 + u64::from(c.wear.is_some()),
                Tile::Gate => 5,
                Tile::Hatch => 6,
                Tile::Span => 7 + u64::from(land.walkable(i)),
                Tile::Plate => 9 + u64::from(land.lowered.is_some()),
                _ => 0,
            };
            let over = c.over.map_or(0, |o| 1 + o.kind as u64);
            if state + over > 0 {
                let word = (i as u64) << 8 | state << 4 | over;
                sign = (sign ^ word).wrapping_mul(0x0100_0000_01b3).rotate_left(23) | 1;
            }
        }
        sign
    }

    fn layer(&self, p: &mut Painter, root: At, land: &Land, plot: IVec2) {
        for (a, b, i) in self.relief.cells(plot) {
            let c = &land.cells[i];
            let q = spot(land, i);
            let at = v(q.x, c.top * SCALE, q.y);
            let seed = noise(a * 5 + 3, b * 9 + 1);
            match c.tile {
                Tile::Root => roots(p, root, at, seed, c.fire),
                Tile::Cracked => cracked(p, root, at, seed, c.wear.is_some(), self.theme),
                Tile::Gate | Tile::Hatch => {
                    // Portão levadiço: uma grade só, na fila da frente. Quem a pinta é
                    // o pedaço da ponta oeste.
                    let same = |x: i32, z: i32| {
                        land.index(x, z)
                            .is_some_and(|k| land.cells[k].tile == c.tile)
                    };
                    if same(a, b + 1) || same(a - 1, b) {
                        continue;
                    }
                    let wide = (1..).find(|k| !same(a + k, b)).unwrap() as f32;
                    gate(p, root, v(a as f32 + wide / 2., at.y, q.y), wide);
                }
                Tile::Span => span(p, root, at, a, b, land.walkable(i)),
                Tile::Plate => plate(p, root, at, land.lowered.is_some()),
                _ => {}
            }
            if let Some(over) = c.over {
                crossing(p, root, at, over.kind, seed);
            }
        }
    }
}

fn plate(p: &mut Painter, root: At, at: Vec3, pressed: bool) {
    let h = if pressed { 0.05 } else { 0.18 };
    p.piece(
        root,
        Box,
        BRASS | PLATE,
        at + Vec3::Y * h * 0.5,
        v(0.96, h, 0.96),
    );
    let c = if pressed { 0x5bff9e } else { 0xffc247 };
    p.piece(
        root,
        Box,
        c | GLOW,
        at + Vec3::Y * (h + 0.02),
        v(0.36, 0.04, 0.36),
    );
}

pub fn gate(p: &mut Painter, root: impl Into<At>, at: Vec3, wide: f32) {
    let g = p.group(root, at, Quat::IDENTITY);
    let n = (wide / 0.6).round() as i32;
    for i in 0..n {
        let x = (i as f32 + 0.5) / n as f32 * wide - wide / 2.;
        p.piece(g, Box, 0x3d4660 | PLATE, v(x, 1.5, 0.), v(0.2, 3., 0.2));
        p.part(
            g,
            Point,
            0xc9d4e4,
            v(x, 3.13, 0.),
            v(0.3, 0.36, 0.3),
            Quat::IDENTITY,
        );
    }
    for y in [0.5, 1.5, 2.5] {
        p.piece(g, Box, BRASS, v(0., y, 0.02), v(wide, 0.18, 0.3));
    }
    p.gem(g, ORANGE, v(0., 1.5, 0.3), 0.55);
}

fn roots(p: &mut Painter, root: At, at: Vec3, seed: u32, fire: f32) {
    let burning = fire > 0.;
    let bark = if burning { 0x6a2a1a } else { 0x8a5a3a };
    for k in 0..3 {
        let n = noise(seed as i32, k + 40);
        let pick = |s: u32| ((n >> s) % 11) as f32 / 10. - 0.5;
        let h = 0.9 + ((n >> 3) % 6) as f32 * 0.14;
        let lean = roll(pick(5) * 1.3) * pitch(pick(9) * 1.3);
        p.part(
            root,
            Tube,
            toned(bark, 0.85 + 0.3 * (pick(2) + 0.5)),
            at + v(pick(1) * 0.7, h * 0.42, pick(7) * 0.7),
            v(0.24, h * 1.15, 0.24),
            lean,
        );
    }
    p.part(
        root,
        Tube,
        toned(bark, 1.1),
        at + v(0., 0.2, 0.),
        v(0.2, 1.3, 0.2),
        yaw(seed as f32) * roll(FRAC_PI_2 - 0.2),
    );
    if burning {
        p.piece(
            root,
            Box,
            0xff7a24 | GLOW,
            at + v(0., 0.24, 0.),
            v(0.5, 0.3, 0.5),
        );
    } else {
        for k in 0..2 {
            let n = noise(seed as i32 + 9, k);
            let pick = |s: u32| ((n >> s) % 11) as f32 / 10. - 0.5;
            p.part(
                root,
                Box,
                toned([0x6f8f3e, 0x8fa84a][k as usize], 1.) | LEAF,
                at + v(pick(1) * 0.8, 0.7 + pick(4) * 0.5, pick(7) * 0.8),
                v(0.44, 0.3, 0.4),
                yaw(n as f32),
            );
        }
    }
}

fn cracked(p: &mut Painter, root: At, at: Vec3, seed: u32, hurt: bool, theme: Theme) {
    let tone = match theme {
        Theme::Ember => 0xa8705c,
        _ => 0xd0a878,
    };
    let k = 0.92 + (seed % 9) as f32 * 0.02;
    let h = 2.1 + (seed % 3) as f32 * 0.2;
    p.piece(
        root,
        Box,
        toned(tone | ROCK, k),
        at + Vec3::Y * h * 0.5,
        v(1., h, 1.),
    );
    // Fendas escuras em ziguezague nas duas faces que a câmera vê e no topo.
    let ink = 0x3a2420;
    for (turn, off) in [(0., v(0., 0., 0.505)), (FRAC_PI_2, v(0.505, 0., 0.))] {
        let mut x = -0.2 + (seed % 5) as f32 * 0.1;
        let mut y = h - 0.05;
        let mut step = 0;
        while y > 0.35 {
            let lean = if (seed >> step) & 1 == 0 { 0.5 } else { -0.55 };
            let len = 0.5;
            let mid = v(x, y - len * 0.45, 0.);
            let wide = if hurt { 0.13 } else { 0.08 };
            p.part(
                root,
                Box,
                ink,
                at + off + yaw(turn) * mid,
                yaw(turn).mul_vec3(v(wide, len, 0.03)).abs(),
                if turn == 0. { roll(lean) } else { pitch(lean) },
            );
            x += lean * 0.42;
            x = x.clamp(-0.42, 0.42);
            y -= len * 0.86;
            step += 1;
        }
    }
    p.part(
        root,
        Box,
        ink,
        at + Vec3::Y * (h + 0.005),
        v(0.1, 0.02, 0.9),
        yaw((seed % 7) as f32),
    );
}

fn span(p: &mut Painter, root: At, at: Vec3, a: i32, b: i32, down: bool) {
    let k = 0.9 + (noise(a, b * 3) % 9) as f32 * 0.022;
    if down {
        p.piece(
            root,
            Box,
            toned(0xc68a5c | PLANK, k),
            at - Vec3::Y * 0.12,
            v(1.02, 0.24, 0.96),
        );
        if b % 2 == 0 {
            p.piece(root, Box, IRON, at + Vec3::Y * 0.02, v(1.02, 0.05, 0.12));
        }
    }
}

/// O que atravessa a água. Cada tipo se reconhece de longe: gelo frágil é claro,
/// fino e trincado; o duro é azul e fechado.
fn crossing(p: &mut Painter, root: At, at: Vec3, kind: Crossing, seed: u32) {
    let lift = ((seed % 5) as f32 - 2.) * 0.012;
    let slab = |p: &mut Painter, c: u32, h: f32| {
        p.piece(
            root,
            Box,
            c,
            at + Vec3::Y * (lift - h * 0.5),
            v(0.99, h, 0.99),
        );
    };
    match kind {
        Crossing::Ice => {
            slab(p, 0xd4f6ff | ICE, 0.22);
            for i in 0..2 {
                let n = (seed >> (i * 4)) % 13;
                p.part(
                    root,
                    Box,
                    0x5fa8cc,
                    at + v(n as f32 * 0.05 - 0.3, lift + 0.006, i as f32 * 0.3 - 0.15),
                    v(0.045, 0.012, 0.7),
                    yaw(n as f32 * 0.5 + i as f32),
                );
            }
            if seed.is_multiple_of(4) {
                p.part(
                    root,
                    Point,
                    0xeafcff,
                    at + v(0.2, 0.14, -0.2),
                    v(0.22, 0.34, 0.22),
                    roll(0.3),
                );
            }
        }
        Crossing::HardIce => {
            slab(p, 0x5f9ee6 | ICE, 0.6);
            p.piece(
                root,
                Box,
                0xa8d4ff | ICE,
                at + Vec3::Y * (lift + 0.01),
                v(0.8, 0.04, 0.8),
            );
        }
        Crossing::Roots => {
            for i in 0..3 {
                let n = noise(seed as i32, i + 3);
                p.part(
                    root,
                    Tube,
                    toned(0x7a5a38, 0.85 + (n % 4) as f32 * 0.1),
                    at + v((n % 7) as f32 * 0.1 - 0.3, -0.12, i as f32 * 0.3 - 0.3),
                    v(0.3, 1.25, 0.3),
                    yaw((n % 5) as f32 * 0.3 - 0.6) * roll(FRAC_PI_2),
                );
            }
            p.part(
                root,
                Box,
                0x7fae52 | LEAF,
                at + v(
                    (seed % 7) as f32 * 0.1 - 0.3,
                    0.06,
                    (seed % 5) as f32 * 0.12 - 0.24,
                ),
                v(0.4, 0.14, 0.36),
                yaw(seed as f32),
            );
        }
        Crossing::Sand => slab(p, 0xe2c184 | PLASTER, 0.4),
        Crossing::Stone => slab(p, 0x5d5560 | BASALT, 0.6),
    }
}

/// Onde a água está, para o canudo e os respingos: altura da superfície na tela.
pub fn surface(land: &Land, p: Vec2) -> Option<f32> {
    let i = land.find(p)?;
    // As regras põem o piso da travessia meio bloco abaixo da margem.
    (land.cells[i].tile == Tile::River).then(|| land.cells[i].top * SCALE + 0.5 - POOL)
}

/// Um ponto da área de jogo, em passos.
#[allow(dead_code)]
pub fn steps(x: f32, z: f32) -> Vec2 {
    play(x, z) * CELL
}
