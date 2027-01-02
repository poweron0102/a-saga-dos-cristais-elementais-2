//! Pinta o mapa: o terreno esculpido, com a cara de cada tema, e a camada que muda
//! durante a luta (raízes, rocha rachada, portões, ponte e travessias).
//!
//! O mapa é pintado em pedaços de [`PLOT`] blocos, só onde a câmera está olhando. Por
//! isso o tamanho dele não pesa na placa de vídeo nem na entrada da sala.
use super::{portal, relics, town};
use crate::game::{
    prologue::{
        city,
        game::Game,
        rooms::{Build, Map, Prop, Theme},
        sculpt::{Ground, LAVA, MARGIN, POOL, Room, Scape, VALLEY, drift},
    },
    rules::land::{CELL, Crossing, Land, Lean, SCALE, TALL, Tile},
    visuals::{
        art::{Shape::*, *},
        dungeon::{brazier, crystals, theme as dungeon_theme},
        liquids::Cascade,
        scenery::*,
        surfaces::*,
    },
};
use bevy::{camera::primitives::Frustum, platform::collections::HashMap, prelude::*};
use std::{
    f32::consts::{FRAC_PI_2, PI},
    sync::Arc,
};

/// A lava, no lago da arena e no fundo do vale da Forja.
const MOLTEN: u32 = 0xb8562c | MAGMA | GLOW;

/// Giro do sol de costume. Na fuga a câmera olha para trás, e o sol gira junto.
pub const SUN: f32 = 1.65;

/// Luz do lugar em que a câmera está, com `z` em blocos da área de jogo. No caminho
/// entre duas áreas ela vai de uma à outra. `swing` é quanto a câmera já virou para
/// trás: o sol gira junto, para cada degrau continuar com um lado claro.
pub fn climate(g: &Game, z: f32, swing: f32) -> Mood {
    let turn = SUN + swing * (PI + 0.5);
    let map = Map::of(g.room);
    let (from, to, k) = map.climate(z);
    let k = k * k * (3. - 2. * k);
    let mut now = mood(from, turn).toward(mood(to, turn), k);
    if from == Theme::Ash {
        // O céu da cidade abre um pouco a cada Veio solto.
        let freed = g.kit.freed.iter().filter(|f| **f).count();
        now = now.toward(mood(Theme::Canal, turn), freed as f32 * 0.2);
    }
    Mood {
        level: map.mist(z),
        ..now
    }
}

/// Quanto da cor da névoa vai para o que fica além do mapa. No alto da montanha as duas
/// precisam ser a mesma, e o fundo da tela não passa pela curva de tom do terreno.
pub fn haze(g: &Game, z: f32) -> Vec3 {
    let of = |t: Theme| match t {
        Theme::Gale => Vec3::new(0.689, 0.615, 0.555),
        Theme::Night => Vec3::new(0.94, 0.93, 0.86),
        _ => Vec3::splat(0.5),
    };
    let (from, to, k) = Map::of(g.room).climate(z);
    of(from).lerp(of(to), k)
}

fn mood(theme: Theme, turn: f32) -> Mood {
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
            level: 0.,
        },
        Theme::Earth => Mood {
            sky: c(0xc2c4c8, 0.58, 1.),
            earth: c(0x6e5444, 0.76, 0.7),
            sun: c(0xffdca4, 1.92, turn),
            abyss: c(0x6a4c38, 0.62, 0.07),
            level: 0.,
        },
        Theme::Gale => Mood {
            sky: c(0xc6dcf6, 0.7, 1.),
            earth: c(0x7f8fb4, 0.72, 2.1),
            sun: c(0xfff0d2, 1.78, turn),
            abyss: c(0xa4c8ee, 1.3, 0.15),
            level: 0.,
        },
        Theme::Rust => Mood {
            sky: c(0xb9a6d8, 0.56, 1.),
            earth: c(0x6b4550, 0.72, 0.7),
            sun: c(0xffc083, 1.9, turn),
            abyss: c(0x5c3448, 0.7, 0.07),
            level: 0.,
        },
        Theme::Ember => Mood {
            sky: c(0xb490c0, 0.5, 1.15),
            earth: c(0x7a3430, 0.9, 0.3),
            sun: c(0xffad7c, 1.55, turn),
            abyss: c(0xc8401c, 0.42, 0.05),
            level: 0.,
        },
        Theme::Ash => Mood {
            sky: c(0xa9b0bc, 0.62, 1.),
            earth: c(0x5c5a66, 0.76, 0.9),
            sun: c(0xe6dccb, 1.16, turn),
            abyss: c(0x5d6270, 0.62, 0.09),
            level: 0.,
        },
        Theme::Hearth => Mood {
            sky: c(0xd8bca4, 0.52, 1.),
            earth: c(0x6a4a42, 0.78, 0.7),
            sun: c(0xffe0bc, 1.25, turn),
            abyss: c(0x120b0a, 0.5, 0.3),
            level: 0.,
        },
        Theme::Cellar => Mood {
            sky: c(0x7c84a4, 0.44, 1.),
            earth: c(0x35304a, 0.7, 0.7),
            sun: c(0xa9b4d4, 0.7, turn),
            abyss: c(0x0a0b12, 0.5, 0.3),
            level: 0.,
        },
        Theme::Night => Mood {
            sky: c(0x8c96d8, 0.52, 1.),
            earth: c(0x4c4a80, 0.6, 1.5),
            sun: c(0xb4c2f0, 0.95, turn),
            abyss: c(0x4e5088, 0.62, 0.15),
            level: 0.,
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
        Slabs => (0x7d5434 | PLASTER, 0x7d5234 | ROCK, 0.),
        Bed => (0x54808a | ROCK, 0x6f7d78 | ROCK, 0.),
        Lava => (MOLTEN, 0x5f4a54 | ROCK, 0.),
        Pit => (0x2c3440 | ROCK, 0x4a5058 | ROCK, 0.),
    };
    match (theme, kind) {
        (Canal, _) | (_, Plank | Pit | Slabs | Lava) => canal,
        // A mesma pedra clara do passo, que a noite azula.
        (Night, _) => faces(Gale, kind),
        (Ash, Grass) => (0x8a9076 | GRASS, 0x746a64 | ROCK, 0.17),
        (Ash, Dirt) => (0xa3927f | PLASTER, 0x746a64 | ROCK, 0.1),
        (Ash, Cobble) => (0xb5aba0 | COBBLE, 0x7d746e | BRICK, 0.14),
        (Ash, Stone) => (0xa49c98 | SLATE, 0x766e70 | BRICK, 0.14),
        (Ash, Stair) => (0xc9c0b4 | SLATE, 0x938a84 | SLATE, 0.16),
        (Ash, Mosaic) => (0x8fa6a2 | MOSAIC, 0x766e70 | BRICK, 0.),
        (Ash, Brick) => (0x9a8f8a | SLATE, 0x857870 | BRICK, 0.16),
        (Ash, Rock) => (0x8f8883 | ROCK, 0x777069 | ROCK, 0.),
        (Ash, Iron) => (0x9a6b42 | PLATE, 0x6f5240 | PLATE, 0.1),
        (Ash, Bed) => (0x5c6468 | ROCK, 0x6c6a66 | ROCK, 0.),
        (Hearth, Stone) => (0xb59a80 | SLATE, 0x8a6a54 | BRICK, 0.14),
        (Hearth, Brick) => (0xa98468 | SLATE, 0x94694e | BRICK, 0.16),
        (Hearth, Mosaic) => (0xb08c6c | SLATE, 0x8a6a54 | BRICK, 0.),
        (Hearth, _) => faces(Earth, kind),
        (Cellar, Stone) => (0x857c86 | SLATE, 0x625a66 | BRICK, 0.14),
        (Cellar, _) => faces(Cold, kind),
        (Cold, Grass) => (0x7ba583 | GRASS, 0x7d6f78 | ROCK, 0.17),
        (Cold, Dirt) => (0xaea6ae | PLASTER, 0x7d6f78 | ROCK, 0.1),
        (Cold, Cobble) => (0xc3cbe0 | COBBLE, 0x8088a6 | BRICK, 0.14),
        (Cold, Stone) => (0xa7b4d0 | SLATE, 0x73809f | BRICK, 0.14),
        (Cold, Stair) => (0xd6dcec | SLATE, 0x98a2be | SLATE, 0.16),
        (Cold, Mosaic) => (0x9cc4e4 | MOSAIC, 0x73809f | BRICK, 0.),
        (Cold, Brick) => (0x9aa6c4 | SLATE, 0x7480a2 | BRICK, 0.16),
        (Cold, Rock) => (0x99a0b4 | ROCK, 0x7f8599 | ROCK, 0.),
        (Cold, _) => canal,
        (Earth, Grass) => (0xa9a052 | GRASS, 0x9c6b44 | ROCK, 0.17),
        (Earth, Dirt) => (0xcf9f68 | PLASTER, 0x9c6b44 | ROCK, 0.1),
        (Earth, Cobble) => (0xd9c096 | COBBLE, 0x9a7a58 | BRICK, 0.14),
        (Earth, Stone) => (0xcdb48c | SLATE, 0x9a7852 | ROCK, 0.14),
        (Earth, Stair) => (0xe6d2a6 | SLATE, 0xb08e66 | SLATE, 0.16),
        (Earth, Mosaic) => (0xb8cc86 | MOSAIC, 0x9a7a58 | BRICK, 0.),
        (Earth, Brick) => (0xc0a27c | SLATE, 0x9c7a56 | BRICK, 0.16),
        (Earth, Rock) => (0xb89468 | ROCK, 0x946c48 | ROCK, 0.),
        (Earth, _) => canal,
        (Gale, Grass) => (0xa3cf9a | GRASS, 0x9aa6b8 | ROCK, 0.17),
        (Gale, Dirt) => (0xd6dce2 | PLASTER, 0x9aa6b8 | ROCK, 0.1),
        (Gale, Cobble) => (0xe6ecf4 | COBBLE, 0xa3b0c6 | BRICK, 0.14),
        (Gale, Stone) => (0xd2dcea | SLATE, 0x9fadc4 | BRICK, 0.14),
        (Gale, Stair) => (0xf3f6fa | SLATE, 0xb9c4d6 | SLATE, 0.16),
        (Gale, Mosaic) => (0xa8dcea | MOSAIC, 0x9fadc4 | BRICK, 0.),
        (Gale, Brick) => (0xc4d0e2 | SLATE, 0x9aa9c2 | BRICK, 0.16),
        (Gale, Rock) => (0xbcc6d6 | ROCK, 0x98a4ba | ROCK, 0.),
        (Gale, _) => canal,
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

/// O mesmo que [`faces`]. Com o Veio do bairro solto, a cor volta ao chão dele.
pub fn dress(theme: Theme, kind: Ground, awake: bool) -> (u32, u32, f32) {
    let (face, wall, lip) = faces(theme, kind);
    if !awake {
        return (face, wall, lip);
    }
    let fresh = faces(Theme::Canal, kind);
    let face = town::mixed(face, fresh.0, 0.6);
    (face, town::mixed(wall, fresh.1, 0.35), lip)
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
    map: Map,
    /// Os Veios que já foram soltos.
    freed: [bool; 4],
    /// A cidade de antes da catástrofe, com tudo inteiro.
    whole: bool,
    w: i32,
    h: i32,
    scape: Vec<Scape>,
}

impl Relief {
    /// Este ponto é da cidade, e o Veio do bairro dele já foi solto?
    fn awake(&self, x: i32, z: i32) -> bool {
        self.map == Map::City && {
            let z = (z - MARGIN) as f32;
            city::theme(z) == Theme::Ash && self.freed[city::quarter((x - MARGIN) as f32, z)]
        }
    }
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

/// O que o mirante vai mostrar do terreno: só o que cerca a dupla. O resto é o vale, que
/// é pintado à parte.
#[derive(Clone, Copy)]
pub struct Sight {
    pub at: Vec2,
    /// Até onde o terreno aparece, em blocos. Dali em diante há morros altos, que tapariam
    /// o vale.
    pub reach: f32,
    /// A câmera já está virada: o que passa daqui não pode aparecer.
    pub tight: bool,
}

impl Sight {
    fn holds(&self, plot: IVec2) -> bool {
        ((plot.as_vec2() + 0.5) * PLOT).distance(self.at) < self.reach
    }
}

/// Um pedaço pintado, com a camada que muda separada.
struct Plot {
    root: Entity,
    layer: Option<Entity>,
    /// Resumo do que muda aqui dentro. Zero é nada.
    sign: u64,
}

/// O cenário e os pedaços dele que estão na tela.
pub struct Terra {
    root: Entity,
    relief: Relief,
    props: HashMap<IVec2, Vec<(usize, Prop)>>,
    shade: Shade,
    /// Primeiro pedaço e o fim deles.
    low: IVec2,
    high: IVec2,
    /// O mais baixo e o mais alto de cada pedaço, com folga para o que cresce em cima.
    heights: HashMap<IVec2, (f32, f32)>,
    plots: HashMap<IVec2, Plot>,
    /// Versão do terreno que a camada viva mostra.
    version: u32,
    /// A câmera está num mirante, e o que fica embaixo dele está escondido.
    tight: bool,
}

impl Terra {
    /// Anota o relevo, os enfeites e as lâmpadas. Quem pinta é [`Self::follow`].
    pub fn new(p: &mut Painter, root: Entity, g: &Game) -> Self {
        let land = &g.world.land;
        let scape = g.scape.clone();
        let map = Map::of(g.room);
        let shade = shade(map, land.w, land.h, &scape, land);
        let relief = Relief {
            map,
            freed: g.kit.freed,
            whole: false,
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
                furnish(p, root, &relief, *prop, k);
            }
            embers(p, root, &relief);
        });
        // O fundo do vale da Forja é lava, e ela vai além do terreno.
        let far = if map == Map::Prologue { 6 } else { 0 };
        let size = (Vec2::new(land.w as f32, land.h as f32) / PLOT)
            .ceil()
            .as_ivec2();
        let mut heights: HashMap<IVec2, (f32, f32)> = default();
        for (i, c) in relief.scape.iter().enumerate() {
            let span = heights
                .entry(plot_of(spot(land, i)))
                .or_insert((c.top, c.top));
            *span = (span.0.min(c.top), span.1.max(c.top));
        }
        Self {
            root,
            relief,
            props,
            shade,
            low: IVec2::new(-far, 0),
            high: size + IVec2::X * far,
            heights,
            plots: default(),
            version: land.version,
            tight: false,
        }
    }

    /// Quanto falta para o pedaço aparecer, em blocos. Zero ou menos é na tela.
    fn away(&self, view: &Frustum, plot: IVec2) -> f32 {
        let deep = lava(self.relief.map, plot).unwrap_or(0.);
        let (floor, roof) = self.heights.get(&plot).copied().unwrap_or((deep, deep));
        let half = Vec3::new(PLOT, roof - floor + 10., PLOT) / 2.;
        let middle = Vec3::new(
            (plot.x as f32 + 0.5) * PLOT,
            floor - 1. + half.y,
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
    pub fn follow(
        &mut self,
        p: &mut Painter,
        land: &Land,
        view: &Frustum,
        eye: Vec3,
        sight: Option<Sight>,
    ) {
        let waited = |plot: IVec2| sight.is_some_and(|s| s.holds(plot));
        // O que o mirante não mostra só se esconde: a câmera logo volta para ele.
        let tight = sight.is_some_and(|s| s.tight);
        if self.tight != tight {
            self.tight = tight;
            for (_, plot) in self.plots.iter().filter(|p| !waited(*p.0)) {
                p.commands.entity(plot.root).insert(if tight {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                });
            }
        }
        let gone: Vec<IVec2> = self
            .plots
            .keys()
            .filter(|plot| !tight && self.away(view, **plot) > GONE && !waited(**plot))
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
                let lava = lava(self.relief.map, plot);
                let empty = !self.heights.contains_key(&plot) && lava.is_none();
                let below = tight && !waited(plot);
                if empty || below || self.plots.contains_key(&plot) {
                    continue;
                }
                let away = self.away(view, plot);
                if away <= NEEDED {
                    self.add(p, land, plot);
                } else if (away < SOON || waited(plot)) && next.is_none_or(|n| away < n.0) {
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
        // Os brilhos da pista olham para o lado de onde a fuga é vista.
        let eye = p.art.eye;
        let z = (plot.y as f32 + 0.5) * PLOT - MARGIN as f32;
        if self.relief.map.on_track(z) {
            p.art.eye = super::camera::turn(1.);
        }
        let at = p.plot(root, plot, Some(&self.shade));
        self.paint(p, at, land, plot);
        p.flush();
        p.art.eye = eye;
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
        terrain(p, root, relief, plot);
        pools(p, root, relief, plot);
        for (_, _, i) in relief.cells(plot) {
            let c = &land.cells[i];
            if c.spikes {
                stakes(p, root, spot(land, i), relief.scape[i].top);
            }
            if let Some(d) = c.deck {
                deck(p, root, land, i, d * SCALE);
            }
        }
        growth(p, root, relief, plot);
        for (k, prop) in self.props.get(&plot).into_iter().flatten() {
            furnish(p, root, relief, *prop, *k);
        }
        if let Some(y) = lava(relief.map, plot) {
            // O fundo do vale é lava: é dela que vem a luz de baixo.
            let middle = (plot.as_vec2() + 0.5) * PLOT;
            p.piece(
                root,
                Box,
                MOLTEN,
                v(middle.x, y, middle.y),
                v(PLOT, 0.2, PLOT),
            );
        }
    }
}

/// Altura da lava no fundo do pedaço, se ele é da Forja.
fn lava(map: Map, plot: IVec2) -> Option<f32> {
    let z = (plot.y as f32 + 0.5) * PLOT - MARGIN as f32;
    map.sea(plot).then(|| map.level(z) + LAVA)
}

/// Luz assada: canto fica escuro, e o que é mais alto fica um pouco mais claro.
fn shade(map: Map, w: i32, h: i32, scape: &[Scape], land: &Land) -> Shade {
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
            f32::NEG_INFINITY
        } else {
            list[(j * w + i) as usize]
        }
    };
    Arc::new(move |q: Vec3, n: Vec3| {
        let floor = map.level(q.z - MARGIN as f32);
        let level = (0.95 + (q.y - floor) * 0.014).clamp(0.72, 1.06);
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

/// A luz assada da cidade, para a maquete dela ter os mesmos cantos escuros.
pub fn city_shade(room: &Room) -> Shade {
    let land = &room.land;
    shade(Map::City, land.w, land.h, &room.scape, land)
}

/// A cidade vista do alto da montanha: a própria, em maquete.
pub struct Maquette {
    /// As construções e as pontes, na conta da tela. O chão quem faz é `vista/city.rs`.
    pub town: Model,
    /// Casinhas como as do povoado, cada uma no seu zero, para espalhar pelo vale.
    pub huts: Vec<Model>,
}

/// Pinta a maquete. `before` é a cidade de antes da catástrofe, acesa e inteira.
pub fn maquette(p: &mut Painter, before: bool) -> Maquette {
    /// Mais fino que isto, do mirante não se vê.
    const LEAST: f32 = 0.115;
    let room = city::room();
    let land = &room.land;
    let relief = Relief {
        map: Map::City,
        freed: [before; 4],
        whole: before,
        w: land.w,
        h: land.h,
        scape: room.scape.clone(),
    };
    let town = p.model(LEAST, |p, root| {
        for (k, prop) in room.props.iter().enumerate() {
            let mut prop = *prop;
            if city::theme(*prop.place().1) == Theme::Ash {
                furnish(p, root, &relief, prop, k);
            }
        }
        for (i, c) in land.cells.iter().enumerate() {
            if let Some(d) = c.deck {
                deck(p, root, land, i, d * SCALE);
            }
        }
    });
    let huts = (0..4).map(|k| {
        let place = town::Place {
            at: Vec3::ZERO,
            vein: 0,
            lit: before,
            whole: before,
            seed: 91 + k * 37,
        };
        let hut = Build::Home((6., 5., 2.5), k % 2 == 1);
        p.model(LEAST, |p, root| town::raise(p, root, place, hut))
    });
    let huts = huts.collect();
    Maquette { town, huts }
}

fn terrain(p: &mut Painter, root: At, relief: &Relief, plot: IVec2) {
    for (x, z, i) in relief.cells(plot) {
        let cell = &relief.scape[i];
        // A lava do lago não tem bloco, só a superfície, que é de [`pools`].
        if cell.bare || cell.kind == Ground::Lava {
            continue;
        }
        let theme = cell.theme;
        // A lateral do norte só aparece onde a câmera chega a olhar para trás.
        let hidden = if relief.map.seen_from_north((z - MARGIN) as f32) {
            9
        } else {
            0
        };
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
        let (face, wall, lip) = dress(theme, cell.kind, relief.awake(x, z));
        // Cada bloco tem um tom, e a grade aparece sem precisar de linha.
        let k = 0.93 + (noise(x * 7, z * 13) % 16) as f32 * 0.009;
        let (cx, cz) = (x as f32 + 0.5, z as f32 + 0.5);
        let top = v(cx, cell.top, cz);
        let soil = 1.5 + (noise(x, z * 5) % 3) as f32 * 0.5;
        let soft = matches!(cell.kind, Ground::Grass | Ground::Dirt | Ground::Slabs);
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
        (Theme::Ash, Stone | Cobble) if !cell.wild => 0x827a74,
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

/// Água e lava: faixas de casas vizinhas, com uma peça só cada uma.
fn pools(p: &mut Painter, root: At, relief: &Relief, plot: IVec2) {
    let liquid = |i: i32, j: i32| {
        let cell = relief.at(i, j)?;
        matches!(cell.kind, Ground::Bed | Ground::Lava).then_some(cell)
    };
    let side = PLOT as i32;
    let end = ((plot.x + 1) * side).min(relief.w);
    for j in (plot.y * side).max(0)..((plot.y + 1) * side).min(relief.h) {
        let mut i = (plot.x * side).max(0);
        while i < end {
            let Some(here) = liquid(i, j) else {
                i += 1;
                continue;
            };
            let start = i;
            while i < end && i - start < 6 && liquid(i, j).is_some_and(|c| c.kind == here.kind) {
                i += 1;
            }
            let (y, ink) = if here.kind == Ground::Lava {
                (here.top, MOLTEN)
            } else {
                let blue = match here.theme {
                    Theme::Ember => 0x3f9cc8,
                    Theme::Earth => 0x5fb0a0,
                    _ => 0x46b4d6,
                };
                (here.top + 2. - POOL, blue | WATER | GLOW)
            };
            let wide = (i - start) as f32;
            p.piece(
                root,
                Box,
                ink,
                v(start as f32 + wide / 2., y - 0.05, j as f32 + 0.5),
                v(wide, 0.1, 1.),
            );
        }
    }
}

/// O lago de lava ilumina a pedra da beirada: uma luz fraca aqui e ali, perto da margem.
fn embers(p: &mut Painter, root: At, relief: &Relief) {
    /// Blocos entre uma luz e a outra.
    const EVERY: usize = 4;
    let lava = |x: i32, z: i32| relief.at(x, z).filter(|c| c.kind == Ground::Lava);
    for z in (0..relief.h).step_by(EVERY) {
        for x in (0..relief.w).step_by(EVERY) {
            let Some(here) = lava(x, z) else { continue };
            let near = [(2, 0), (-2, 0), (0, 2), (0, -2)];
            if near.iter().any(|(a, b)| lava(x + a, z + b).is_none()) {
                let at = v(x as f32 + 0.5, here.top + 0.9, z as f32 + 0.5);
                p.lamp(root, at, 0xff6a2a, 65000., 0.35);
            }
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
    for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        let side = land.index(a + dx, b + dz);
        let open = side.is_none_or(|n| land.cells[n].deck.is_none());
        let ground = side.map_or(0., |n| land.cells[n].top * SCALE);
        if !open || ground > y - 0.6 {
            continue;
        }
        // A beirada corre de norte a sul, ou de leste a oeste.
        let edge = v(dx as f32, 0., dz as f32) * 0.5 + v(at.x, 0., at.y);
        let along = if dx == 0 { a } else { b };
        let long = |t: f32, h: f32| if dx == 0 { v(1., h, t) } else { v(t, h, 1.) };
        let beam = edge + Vec3::Y * (y - 0.36);
        p.piece(root, Box, TIMBER | PLANK, beam, long(0.24, 0.3));
        for h in [0.45, 0.85] {
            p.piece(root, Box, TIMBER, edge + Vec3::Y * (y + h), long(0.1, 0.12));
        }
        if along % 2 == 0 {
            let post = edge + Vec3::Y * (y + 0.45);
            p.piece(root, Box, 0x734535, post, v(0.22, 1.2, 0.22));
        }
        if along % 4 == 1 {
            let foot = land.cells[i].top * SCALE - 1.;
            let leg = edge + Vec3::Y * ((y + foot) * 0.5 - 0.3);
            p.piece(root, Box, TIMBER | PLANK, leg, v(0.42, y - foot, 0.42));
        }
    }
}

fn growth(p: &mut Painter, root: At, relief: &Relief, plot: IVec2) {
    for (x, z, i) in relief.cells(plot) {
        let cell = &relief.scape[i];
        let theme = cell.theme;
        if theme == Theme::Ember || cell.bare {
            continue;
        }
        let hues = match theme {
            Theme::Cold => [0x4f8a6a, 0x5c9a78, 0x47806e, 0x74a884],
            Theme::Rust => [0xb8763a, 0xc98f42, 0xa65c36, 0xd2a452],
            Theme::Earth => [0x9a9a48, 0xb0a04c, 0x86904a, 0xc4a850],
            Theme::Ash if relief.awake(x, z) => LEAVES,
            Theme::Ash => [0x7d8068, 0x8a8570, 0x6f7564, 0x989078],
            _ => LEAVES,
        };
        let floor = relief.map.level((z - MARGIN) as f32);
        let at = Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
        let top = v(at.x, cell.top, at.y);
        let seed = noise(x + 311, z + 97);
        let lush = drift(at, 6., 12);
        if cell.kind == Ground::Grass {
            let dense = match (theme, cell.wild) {
                (Theme::Rust | Theme::Earth, _) => 9,
                (Theme::Gale | Theme::Night, _) => 2,
                (_, true) => 3,
                _ => 4,
            };
            if seed.is_multiple_of(dense) || lush > 0.72 && seed.is_multiple_of(2) {
                tufts(p, root, top, seed);
            } else if seed % 19 == 3 && cell.wild && cell.top > floor + VALLEY + 5. {
                bush(p, root, top, seed);
            }
        }
        if cell.kind == Ground::Bed && seed.is_multiple_of(23) && theme == Theme::Canal {
            reeds(p, root, v(at.x, cell.top + 2. - POOL - 0.1, at.y), seed);
        }
        // Árvore só onde a copa não tapa a área de jogo. Na crista o vento não deixa.
        let crest = matches!(theme, Theme::Gale | Theme::Night);
        if !cell.free || cell.kind != Ground::Grass || crest {
            continue;
        }
        if lush > 0.38 && x % 4 == 1 && z % 4 == 2 {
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

/// Cano grosso com flanges, que sobe de `from`, dobra em `high` e desce até `to`. As
/// duas pontas ficam presas em alguma coisa.
fn pipe(p: &mut Painter, root: At, from: Vec3, to: Vec3, high: f32, hot: bool) {
    let c = 0x9c6a50;
    for foot in [from, to] {
        let h = high - foot.y;
        p.piece(root, Tube, c, foot + Vec3::Y * h * 0.5, v(0.62, h, 0.62));
        for y in [0.12, h - 0.42] {
            p.piece(root, Tube, BRASS, foot + Vec3::Y * y, v(0.82, 0.16, 0.82));
        }
        let bend = v(foot.x, high, foot.z);
        p.piece(root, Ball, c, bend, Vec3::splat(0.68));
    }
    let (a, b) = (v(from.x, high, from.z), v(to.x, high, to.z));
    let way = b - a;
    let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::Y));
    let long = way.length();
    p.part(root, Tube, c, (a + b) * 0.5, v(0.6, long, 0.6), turn);
    p.part(root, Tube, BRASS, (a + b) * 0.5, v(0.8, 0.16, 0.8), turn);
    if hot {
        let window = from + Vec3::Y * (high - from.y) * 0.62;
        let lit = v(0.2, 0.34, 0.06);
        p.piece(root, Box, 0xff7a2a | GLOW, window + Vec3::Z * 0.31, lit);
        p.lamp(root, window + Vec3::Z * 0.9, 0xff7a2a, 90000., 1.);
    }
}

/// Saída de água da Forja: um cano largo que atravessa o pilar de tijolo e despeja no
/// canal. `h` é a altura da boca. O pilar está na planta.
fn outlet(p: &mut Painter, root: At, foot: Vec3, h: f32) {
    let c = 0x9c6a50;
    let round = pitch(FRAC_PI_2);
    let middle = foot + Vec3::Y * (h + 0.52);
    let mut tube = |c: u32, z: f32, d: f32, long: f32| {
        p.part(root, Tube, c, middle + Vec3::Z * z, v(d, long, d), round);
    };
    tube(c, 0.1, 1.9, 1.);
    tube(BRASS, 0.06, 2.2, 0.2);
    tube(BRASS, 0.56, 2.3, 0.26);
    tube(0x2a1c22, 0.6, 1.7, 0.22);
    for k in 0..8 {
        let a = k as f32 * PI / 4. + 0.39;
        let at = middle + v(a.cos() * 1.0, a.sin() * 1.0, 0.7);
        p.part(root, Tube, 0x6b4636, at, v(0.17, 0.12, 0.17), round);
    }
    let fall = Cascade {
        foot: foot + Vec3::Z * 0.72,
        wide: 1.5,
        high: h,
        run: 0.,
    };
    fall.sheets(p, root);
    fall.churn(p, root);
}

/// Nascente da montanha: a água sai de uma gruta, corre entre dois blocos e cai.
fn spring(p: &mut Painter, root: At, foot: Vec3, h: f32) {
    let fall = Cascade {
        foot,
        wide: 2.5,
        high: h,
        run: 3.,
    };
    fall.sheets(p, root);
    fall.churn(p, root);
    let mut rock = |x: f32, y: f32, z: f32, s: Vec3, c: u32| {
        let turn = yaw((x * 3.1 + z).sin() * 0.16);
        p.part(root, Box, c | ROCK, foot + v(x, y, z), s, turn);
    };
    for s in [-1., 1.] {
        rock(s * 1.55, h + 0.05, -0.35, v(0.8, 0.9, 1.1), 0x9d968a);
        rock(s * 1.5, h - 0.05, -1.7, v(0.7, 0.6, 1.3), 0x8f887f);
        rock(s * 1.5, 0.1, 0.75, v(0.9, 0.8, 0.9), 0x7d8580);
    }
    rock(1.95, 0., 1.35, v(0.6, 0.5, 0.6), 0x8f887f);
    for s in [-1., 1.] {
        rock(s * 1.45, h + 0.6, -2.75, v(0.7, 1.4, 0.8), 0x9d968a);
    }
    rock(0., h + 1.45, -2.7, v(3.5, 0.6, 0.9), 0xa7a194);
    let dark = foot + v(0., h + 0.6, -2.94);
    p.piece(root, Box, 0x141c26, dark, v(2.6, 1.3, 0.1));
}

/// Três divisas acesas no chão, uma atrás da outra, para se ler de longe.
fn arrow(p: &mut Painter, root: At, at: Vec3, way: f32) {
    for k in 0..3 {
        let x = way * (k as f32 - 1.) * 1.5;
        for s in [-1., 1.] {
            let spot = at + v(x - way * 0.42, 0.05, s * 0.5);
            let turn = yaw(way * s * 0.7);
            p.part(root, Box, 0x3a2620, spot, v(1.55, 0.06, 0.62), turn);
            let lit = spot + Vec3::Y * 0.03;
            p.part(root, Box, 0xffc23a | GLOW, lit, v(1.36, 0.06, 0.4), turn);
        }
    }
}

fn furnish(p: &mut Painter, root: At, relief: &Relief, prop: Prop, k: usize) {
    let (here, z) = {
        let mut prop = prop;
        let (x, z) = prop.place();
        (play(*x, *z), *z)
    };
    let theme = relief
        .at(here.x.floor() as i32, here.y.floor() as i32)
        .map_or(Theme::Canal, |c| c.theme);
    let level = relief.map.level(z);
    let put = |x: f32, z: f32| {
        let q = play(x, z);
        v(q.x, relief.top(q), q.y)
    };
    // O mesmo, para um ponto que já está na conta da tela.
    let floor = |q: Vec3| relief.top(q.xz());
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
            let face = if relief.map.on_track(z) {
                yaw(FRAC_PI_2)
            } else {
                Quat::IDENTITY
            };
            let base = relief.top(q);
            gear(p, root, v(q.x, base + d * 0.12, q.y), face, d, pace);
        }
        Prop::Pipe(x, z, h) => {
            let (from, to) = (put(x, z), put(x - 1.4, z));
            pipe(p, root, from, to, from.y + h, theme == Theme::Ember);
        }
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
        Prop::Portal(x, z) => {
            // Na altura do pátio, que é a do degrau de baixo.
            let q = play(x, z);
            let at = v(q.x, relief.top(q), q.y);
            portal::front(p, root, at, faces(theme, Ground::Brick));
        }
        Prop::Fall(x, z, h) => {
            let q = play(x, z);
            let pool = relief.top(q + Vec2::Y) + 2. - POOL;
            let foot = v(q.x, pool, q.y);
            if theme == Theme::Ember {
                outlet(p, root, foot, h);
                // O cano que traz a água: sobe atrás do pilar e entra nele por cima.
                let (from, pier) = (put(x, z - 2.7), put(x, z - 1.));
                pipe(p, root, from, pier, pier.y + 1.1, true);
            } else {
                spring(p, root, foot, h);
            }
        }
        Prop::Crane(x, z) => crane(p, root, put(x, z)),
        Prop::Rails(x, z, long, turns) => {
            let at = p.group(root, put(x, z), yaw(turns as f32 * FRAC_PI_2));
            rails(p, at, long);
        }
        Prop::Cart(x, z) => cart(p, root, put(x, z), seed),
        Prop::Mill(x, z, y) => {
            let q = play(x, z);
            mill(p, root, v(q.x, level + y, q.y));
        }
        Prop::Flag(x, z, h) => flag(p, root, put(x, z), h, seed),
        Prop::Dock(x, z) => dock(p, root, put(x, z)),
        Prop::Arrow(x, z, way) => arrow(p, root, put(x, z), way),
        Prop::Vault(x, z, wide, deep, h) => {
            let q = play(x, z);
            vault(p, root, theme, v(q.x, level + h, q.y), wide, deep);
        }
        Prop::Emblem(x, z, r, wear) => {
            relics::emblem(p, root, put(x, z), r, wear, theme == Theme::Ember);
        }
        Prop::Town(x, z, build) => {
            let (q, door) = (play(x, z), play(x, z + build.front()));
            let vein = city::quarter(x, z);
            let inside = build.corner() != Vec2::ZERO;
            let y = if inside { level } else { relief.top(door) };
            let q = q + build.corner();
            let place = town::Place {
                at: v(q.x, y, q.y),
                vein,
                lit: relief.freed[vein],
                whole: relief.whole,
                seed: noise(x as i32, z as i32) % 4096,
            };
            town::raise(p, root, place, build);
        }
        Prop::Milestone(x, z) => relics::milestone(p, root, put(x, z), seed),
        Prop::Blocks(x, z, n) => relics::blocks(p, root, put(x, z), n, seed),
        Prop::Sprouts(x, z, c) => relics::sprouts(p, root, put(x, z), c, seed, floor),
        Prop::Vent(x, z, h) => relics::vent(p, root, put(x, z), h),
        Prop::Ruts(x, z, long) => {
            let kind = relief
                .at(here.x.floor() as i32, here.y.floor() as i32)
                .map_or(Ground::Iron, |c| c.kind);
            let (ground, ..) = faces(theme, kind);
            relics::ruts(p, root, put(x, z), long, ground, floor);
        }
        Prop::Duct(x, z, dx, dz, h) => {
            let up = Vec3::Y * h;
            let (from, to) = (put(x, z) + up, put(x + dx, z + dz) + up);
            relics::duct(p, root, from, to, floor);
        }
        // Estes dois têm um bloco da planta por dentro: pousam no chão em volta dele.
        Prop::Heap(_, _, turns) => {
            let foot = v(here.x, around(relief, here, 4.), here.y);
            let at = p.group(root, foot, yaw(turns as f32 * FRAC_PI_2));
            relics::heap(p, at, seed);
        }
        Prop::Mold(_, _, turns) => {
            let foot = v(here.x, around(relief, here, 5.2), here.y);
            let at = p.group(root, foot, yaw(turns as f32 * FRAC_PI_2));
            relics::mold(p, at);
        }
    }
}

/// O chão em que se anda em volta de `q`, a `far` blocos dele. Sem nenhum por perto, a
/// altura do próprio ponto.
fn around(relief: &Relief, q: Vec2, far: f32) -> f32 {
    use Ground::*;
    let here = relief.top(q);
    [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
        .into_iter()
        .filter_map(|way| {
            let q = q + way * far;
            relief.at(q.x.floor() as i32, q.y.floor() as i32)
        })
        .filter(|c| !c.wild && !matches!(c.kind, Bed | Lava | Pit))
        .map(|c| c.top)
        .filter(|top| here - top < 3.6)
        .fold(here, f32::min)
}

/// Guindaste da pedreira, com um bloco pendurado que balança no vento.
fn crane(p: &mut Painter, root: At, at: Vec3) {
    let g = p.group(root, at, yaw(-0.5));
    for (x, z) in [(-0.8, -0.8), (0.8, -0.8), (-0.8, 0.8), (0.8, 0.8)] {
        p.piece(g, Box, TIMBER | PLANK, v(x, 2.6, z), v(0.28, 5.2, 0.28));
    }
    for y in [0.5, 2.4, 4.9] {
        for s in [-0.8, 0.8] {
            p.piece(g, Box, 0x8a5a3c | PLANK, v(0., y, s), v(1.9, 0.2, 0.2));
            p.piece(g, Box, 0x8a5a3c | PLANK, v(s, y, 0.), v(0.2, 0.2, 1.9));
        }
    }
    p.piece(g, Box, 0xc99058 | PLANK, v(0., 5.2, 0.), v(2.2, 0.24, 2.2));
    let arm = p.group(g, v(0., 5.7, 0.), roll(0.16));
    p.piece(arm, Box, TIMBER | PLANK, v(1.6, 0., 0.), v(6.4, 0.34, 0.34));
    p.piece(
        arm,
        Box,
        0x8b8478 | ROCK,
        v(-1.7, -0.1, 0.),
        v(1., 0.9, 0.9),
    );
    p.piece(g, Tube, IRON, v(0., 5.6, 0.), v(0.6, 0.7, 0.6));
    let tip = v(4.5, 6.3, 0.);
    p.flutter(g, tip, tip - Vec3::Y * 14.);
    p.piece(g, Box, 0x5c4a3a, tip - Vec3::Y * 1.3, v(0.08, 2.6, 0.08));
    p.still();
    p.piece(
        g,
        Box,
        0xc6a272 | ROCK,
        tip - Vec3::Y * 3.2,
        v(1.3, 1.2, 1.2),
    );
    p.piece(g, Box, BRASS, tip - Vec3::Y * 3.2, v(1.36, 0.14, 1.26));
    p.piece(g, Box, BRASS, tip - Vec3::Y * 3.2, v(0.14, 1.26, 1.26));
}

/// Trilho de vagonete, de sul para norte, com o meio na origem.
fn rails(p: &mut Painter, at: At, long: f32) {
    for s in [-0.42, 0.42] {
        p.piece(at, Box, 0x6b6f7c | PLATE, v(s, 0.12, 0.), v(0.1, 0.1, long));
    }
    for i in 0..long as i32 {
        let z = i as f32 + 0.5 - long / 2.;
        p.piece(
            at,
            Box,
            0x7a4b30 | PLANK,
            v(0., 0.04, z),
            v(1.24, 0.08, 0.26),
        );
    }
}

fn cart(p: &mut Painter, root: At, at: Vec3, seed: u32) {
    let g = p.group(root, at + Vec3::Y * 0.12, Quat::IDENTITY);
    p.piece(g, Box, 0x7d5a48 | PLATE, v(0., 0.62, 0.), v(1.1, 0.7, 1.3));
    p.piece(g, Box, BRASS, v(0., 0.95, 0.), v(1.2, 0.1, 1.4));
    for (x, z) in [(-0.45, -0.4), (0.45, -0.4), (-0.45, 0.4), (0.45, 0.4)] {
        p.part(
            g,
            Tube,
            IRON,
            v(x, 0.2, z),
            v(0.4, 0.14, 0.4),
            roll(FRAC_PI_2),
        );
    }
    for i in 0..4 {
        let n = noise(seed as i32, i);
        let pick = |s: u32| ((n >> s) % 9) as f32 / 9. - 0.45;
        p.part(
            g,
            Box,
            toned(0xc6a272 | ROCK, 0.85 + pick(6) * 0.3),
            v(pick(1) * 0.7, 1.02, pick(4) * 0.9),
            Vec3::splat(0.42),
            yaw(n as f32) * pitch(0.4),
        );
    }
}

/// As pás do moinho e a casa de madeira no alto da torre. Quem as gira é
/// [`super::actors::sails`], quando o vento da Mine pega nelas.
fn mill(p: &mut Painter, root: At, at: Vec3) {
    let house = p.group(root, at + v(0., 0.9, -2.4), Quat::IDENTITY);
    p.piece(
        house,
        Box,
        0xc99058 | PLANK,
        v(0., 0.4, 0.),
        v(3.4, 2.4, 3.2),
    );
    for (y, s) in [(1.8, 4.), (2.3, 3.), (2.8, 1.8)] {
        p.piece(house, Box, 0x5f8fae | SLATE, v(0., y, 0.), v(s, 0.52, 3.8));
    }
    p.part(
        root,
        Tube,
        IRON,
        at + v(0., 0., -0.4),
        v(0.34, 1.6, 0.34),
        pitch(FRAC_PI_2),
    );
    let hub = p.node(root, at + Vec3::Z * 0.3, Quat::IDENTITY);
    p.commands
        .entity(hub.entity)
        .insert(super::actors::Sails::default());
    p.piece(hub, Ball, GOLD, Vec3::ZERO, Vec3::splat(0.7));
    for i in 0..4 {
        let blade = p.group(hub, Vec3::ZERO, roll(i as f32 * FRAC_PI_2 + 0.4));
        p.piece(
            blade,
            Box,
            0x8a5a4a | PLANK,
            v(0., 2.2, 0.),
            v(0.2, 4.2, 0.16),
        );
        p.piece(blade, Box, 0xf6f1e4, v(0.56, 2.7, 0.), v(0.96, 2.9, 0.06));
        for y in [1.5, 2.3, 3.1, 3.9] {
            p.piece(blade, Box, 0xb98a62, v(0.56, y, 0.04), v(1., 0.08, 0.08));
        }
    }
}

/// Mastro com uma tira de pano que o vento estica.
fn flag(p: &mut Painter, root: At, at: Vec3, h: f32, seed: u32) {
    p.piece(
        root,
        Box,
        0xb9c4d6 | SLATE,
        at + Vec3::Y * 0.2,
        v(0.8, 0.4, 0.8),
    );
    p.piece(
        root,
        Tube,
        0x8a5a4a,
        at + Vec3::Y * h * 0.5,
        v(0.16, h, 0.16),
    );
    let hue = [0xff8a5a, 0x49c3d8, 0xf2c14e][seed as usize % 3];
    let mast = at + v(0.1, h - 0.5, 0.);
    p.flutter(root, mast, mast + Vec3::X * 2.7);
    for k in 0..6 {
        let c = if k % 2 == 0 { 0xf6f1e4 } else { hue };
        p.piece(
            root,
            Box,
            c,
            mast + v(0.24 + 0.44 * k as f32, -0.04 * k as f32, 0.),
            v(0.46, 0.78 - 0.09 * k as f32, 0.05),
        );
    }
    p.still();
}

/// Placa de peso com moldura listrada, na frente da porta de carga.
fn dock(p: &mut Painter, root: At, at: Vec3) {
    p.piece(
        root,
        Box,
        BRASS | PLATE,
        at + Vec3::Y * 0.05,
        v(5.4, 0.1, 4.2),
    );
    p.piece(
        root,
        Box,
        0x6d7488 | PLATE,
        at + Vec3::Y * 0.09,
        v(4.7, 0.1, 3.5),
    );
    for (s, z) in [(-1., 0.), (1., 0.)] {
        for k in 0..4 {
            p.part(
                root,
                Box,
                0xffc247 | GLOW,
                at + v(s * 1.75, 0.15, z + k as f32 * 0.86 - 1.3),
                v(0.9, 0.02, 0.2),
                yaw(s * 0.7),
            );
        }
    }
    p.lamp(root, at + Vec3::Y * 1.6, 0xffb040, 120000., 0.);
}

/// Montanha por cima de um túnel: só o teto, porque as paredes são do terreno. As duas
/// bocas ganham uma moldura de pedra lavrada.
fn vault(p: &mut Painter, root: At, theme: Theme, at: Vec3, wide: f32, deep: f32) {
    /// Vão livre embaixo do teto.
    const CLEAR: f32 = 4.6;
    let (face, wall, lip) = faces(theme, Ground::Rock);
    let (n, m) = (wide as i32, deep.round() as i32);
    let crest = |i: i32, k: i32| {
        if i < 0 || k < 0 || i >= n || k >= m {
            return f32::NEG_INFINITY;
        }
        let rim = i.min(n - 1 - i).min(k).min(m - 1 - k).min(2) as f32;
        let seed = noise(at.x as i32 + i / 2, at.z as i32 + k / 2);
        rim * 0.6 + (seed % 3) as f32 * 0.5
    };
    let foot = at.y.min(at.y - 0.01);
    for k in 0..m {
        for i in 0..n {
            let top = crest(i, k);
            let spot = at + v(i as f32 + 0.5 - wide / 2., top, k as f32 + 0.5 - deep / 2.);
            let drop = [(0, -1), (1, 0), (0, 1), (-1, 0)].map(|(a, b)| {
                let beside = crest(i + a, k + b);
                let under = if beside.is_finite() { beside } else { -0.9 };
                (top - under).max(0.)
            });
            let tone = 0.93 + (noise(i * 7, k * 13) % 16) as f32 * 0.009;
            p.tower(
                root,
                (toned(face, tone), toned(wall, tone)),
                spot,
                0.5,
                drop,
                lip,
            );
        }
    }
    let (stone, brick, _) = faces(theme, Ground::Brick);
    for s in [-1., 1.] {
        let z = s * (deep / 2. + 0.1);
        p.piece(
            root,
            Box,
            brick,
            v(at.x, foot - 0.5, at.z + z),
            v(wide - 3., 1.2, 0.9),
        );
        p.piece(
            root,
            Box,
            stone,
            v(at.x, foot + 0.24, at.z + z),
            v(wide - 2.4, 0.36, 1.1),
        );
        p.part(
            root,
            Box,
            BRASS,
            v(at.x, foot - 0.4, at.z + z + s * 0.46),
            v(1., 1., 0.24),
            roll(PI / 4.),
        );
        for x in [-1., 1.] {
            let side = v(at.x + x * (wide / 2. - 2.2), foot - CLEAR / 2., at.z + z);
            p.piece(root, Box, brick, side, v(0.9, CLEAR, 1.));
        }
    }
    // Um pouco de fogo lá dentro, para as bocas não parecerem pintadas.
    for s in [-1., 1.] {
        let z = s * (deep / 2. - 1.4);
        p.lamp(root, at + v(0., -2., z), 0xff8a40, 300000., 1.);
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
                Tile::Rubble => 11,
                Tile::Leaning => 12,
                _ => 0,
            };
            let over = c.over.map_or(0, |o| 1 + o.kind as u64);
            if state + over > 0 {
                let word = (i as u64) << 8 | state << 4 | over;
                sign = (sign ^ word).wrapping_mul(0x0100_0000_01b3).rotate_left(23) | 1;
            }
            // A pedra que tomba e a terra que sobe mudam sem trocar de tipo.
            if c.soil.is_some() || land.leans.iter().any(|l| land.spot(i) == rock(l).0) {
                let word = (i as u64) << 32 | u64::from(c.top.to_bits());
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
            let theme = self.relief.scape[i].theme;
            match c.tile {
                Tile::Root => roots(p, root, at, seed, c.fire),
                Tile::Cracked => cracked(p, root, at, seed, c.wear.is_some(), theme),
                Tile::Rubble => rubble(p, root, at, seed, theme, 2.6),
                Tile::Gate | Tile::Hatch => {
                    // Portão levadiço: uma grade só, na fila da frente. Quem a pinta é
                    // o pedaço da ponta oeste.
                    let same = |x: i32, z: i32| {
                        land.index(x, z)
                            .is_some_and(|k| land.cells[k].tile == c.tile)
                    };
                    // O que fecha uma rua de leste a oeste é uma fila só, de norte a sul.
                    let alone = !same(a - 1, b) && !same(a + 1, b);
                    if alone && (same(a, b - 1) || same(a, b + 1)) {
                        if !same(a, b - 1) {
                            let deep = (1..).find(|k| !same(a, b + k)).unwrap() as f32;
                            let middle = v(q.x, at.y, b as f32 + deep / 2.);
                            let side = p.group(root, middle, yaw(FRAC_PI_2));
                            gate(p, side, Vec3::ZERO, deep);
                        }
                        continue;
                    }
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
            if let Some(s) = c.soil {
                let low = self.relief.scape[i].top;
                let drop = [(0, -1), (1, 0), (0, 1), (-1, 0)]
                    .map(|(x, z)| self.relief.at(a + x, b + z).map_or(low, |n| n.top));
                let k = (c.top - s.low) / (s.goal - s.low);
                soil(p, root, at, low, drop, self.relief.scape[i].kind, k, seed);
            }
            for l in &land.leans {
                if land.spot(i) == rock(l).0 {
                    leaning(p, root, land, l, self.relief.scape[i].top, theme);
                }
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

/// Terra fofa, na altura `at.y`. Quando sobe, a coluna debaixo dela aparece. `k` diz
/// quanto já subiu: os pedaços do calçamento voltam ao lugar pelo caminho.
#[allow(clippy::too_many_arguments)]
fn soil(
    p: &mut Painter,
    root: At,
    at: Vec3,
    low: f32,
    near: [f32; 4],
    kind: Ground,
    k: f32,
    seed: u32,
) {
    let (face, side, _) = faces(Theme::Earth, kind);
    let tone = 0.92 + (seed % 16) as f32 * 0.011;
    if at.y > low + 0.01 {
        let drop = near.map(|n| (at.y - n).max(0.));
        p.tower(
            root,
            (toned(face, tone), toned(side, tone)),
            at,
            0.5,
            drop,
            0.,
        );
    }
    let pick = |n: u32| ((seed >> n) % 11) as f32 / 10. - 0.5;
    if kind == Ground::Slabs {
        // Afundado, cada pedaço ficou torto para um lado.
        let loose = 1. - k;
        let turn = yaw(pick(3) * 0.36 * loose) * roll(pick(6) * 0.26 * loose);
        p.part(
            root,
            Box,
            toned(0xd9c096 | COBBLE, tone),
            at + v(
                pick(9) * 0.12 * loose,
                0.05 + 0.04 * pick(4) * loose,
                pick(12) * 0.12 * loose,
            ),
            v(0.94, 0.2, 0.94) * v(1. - 0.1 * loose, 1., 1. - 0.14 * loose),
            turn * pitch(pick(8) * 0.26 * loose),
        );
    }
    // Torrões e brotos verdes: é por eles que se reconhece a terra que atende à Mine.
    for i in 0..(seed % 3) as i32 {
        let n = noise(seed as i32, i + 61);
        let pick = |s: u32| ((n >> s) % 11) as f32 / 10. - 0.5;
        let d = 0.16 + pick(3).abs() * 0.24;
        p.part(
            root,
            Box,
            toned(0x5c3a22 | PLASTER, 0.9 + pick(6) * 0.3),
            at + v(pick(1) * 0.9, 0.06, pick(8) * 0.9),
            v(d * 1.2, d, d),
            yaw(n as f32) * roll(pick(4)),
        );
    }
    if seed.is_multiple_of(3) {
        let spot = at + v(pick(2) * 0.7, 0.14, pick(5) * 0.7);
        for s in [-1., 1.] {
            p.part(
                root,
                Box,
                0x8ce440 | LEAF,
                spot + v(s * 0.09, 0.1, 0.),
                v(0.08, 0.34, 0.16),
                yaw(seed as f32) * roll(-s * 0.55),
            );
        }
    }
}

/// O bloco do meio do pé da pedra alta, em passos: quem o pinta, pinta ela inteira. E
/// o ponto em que ela gira ao tombar, em blocos.
fn rock(l: &Lean) -> (Vec2, Vec2) {
    let (low, size) = (l.base.low.as_vec2(), l.base.size);
    let middle = low + Vec2::new(0.5, (size.y / 2) as f32 + 0.5);
    let edge = low + Vec2::new(1., size.y as f32 / 2.);
    (middle * CELL, edge)
}

/// Pedra alta e estreita. O pé dela é um miolo rachado, que vira cascalho na queda.
/// Quem a derruba é [`super::actors::tumble`].
fn leaning(p: &mut Painter, root: At, land: &Land, l: &Lean, ground: f32, theme: Theme) {
    let (_, edge) = rock(l);
    let wide = l.base.size.y as f32;
    let (face, ..) = faces(theme, Ground::Rock);
    let which = land.leans.iter().position(|o| o == l).unwrap();
    let hub = p.node(root, v(edge.x, ground, edge.y), Quat::IDENTITY);
    p.commands
        .entity(hub.entity)
        .insert(super::actors::Slab(which));
    // Fatias de altura e fundura diferentes, para não parecer uma tábua.
    let mut y = 0.;
    for k in 0..TALL {
        let n = noise(k * 3 + 5, which as i32 + 2);
        let pick = |s: u32| ((n >> s) % 11) as f32 / 10. - 0.5;
        let thin = if k == 0 { 0.2 } else { 0. };
        for j in 0..l.base.size.y {
            let m = noise(k * 5 + j, 17 + which as i32);
            let deep = 0.94 - thin + (m % 5) as f32 * 0.02;
            // O lado que vira passarela fica reto. O outro é irregular.
            p.piece(
                hub,
                Box,
                toned(face, 0.86 + (m % 13) as f32 * 0.018),
                v(
                    -0.98 + thin + deep / 2.,
                    y + 0.5,
                    j as f32 + 0.5 - wide / 2. + pick(2) * 0.05,
                ),
                v(deep, 1.02, 0.99),
            );
        }
        y += 1.;
    }
    // Fendas no pé, nas duas faces que a câmera vê.
    let ink = 0x3a3440;
    for j in 0..l.base.size.y {
        let z = j as f32 + 0.5 - wide / 2.;
        for (y, lean) in [(0.35, 0.7), (0.8, -0.6), (1.2, 0.5)] {
            let sway = if j % 2 == 0 { lean } else { -lean };
            p.part(
                hub,
                Box,
                ink,
                v(-0.01, y, z),
                v(0.05, 0.62, 0.1),
                pitch(sway),
            );
        }
    }
    for (y, lean) in [(0.4, 0.6), (0.9, -0.7), (1.35, 0.6)] {
        let at = v(-0.5, y, wide / 2. + 0.01);
        p.part(hub, Box, ink, at, v(0.1, 0.62, 0.05), roll(lean));
    }
    // Cascalho em volta do pé: já caiu pedaço antes.
    for i in 0..7 {
        let n = noise(i, 91 + which as i32);
        let pick = |s: u32| ((n >> s) % 11) as f32 / 10. - 0.5;
        let d = 0.2 + pick(2).abs() * 0.4;
        p.part(
            root,
            Box,
            toned(face, 0.9 + pick(7) * 0.2),
            v(
                edge.x - 0.9 + pick(4) * 1.6,
                ground + d * 0.3,
                edge.y + pick(9) * (wide + 1.6),
            ),
            Vec3::splat(d),
            yaw(n as f32) * roll(pick(5)),
        );
    }
}

/// Pedras empilhadas de qualquer jeito, até a altura `h`.
fn rubble(p: &mut Painter, root: At, at: Vec3, seed: u32, theme: Theme, h: f32) {
    let (face, ..) = faces(theme, Ground::Rock);
    for k in 0..3 {
        let n = noise(seed as i32, k + 11);
        let pick = |s: u32| ((n >> s) % 11) as f32 / 10. - 0.5;
        let size = v(1.05 + pick(2) * 0.3, h * 0.5, 1.05 + pick(6) * 0.3);
        // A de cima fica rente, para servir de chão.
        let tilt = if k == 2 { 0.05 } else { 0.35 };
        p.part(
            root,
            Box,
            toned(face, 0.9 + pick(9) * 0.2),
            at + v(pick(1) * 0.3, h * (0.2 + 0.28 * k as f32), pick(4) * 0.3),
            size,
            yaw(pick(3) * 0.9) * roll(pick(5) * tilt) * pitch(pick(7) * tilt),
        );
    }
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
