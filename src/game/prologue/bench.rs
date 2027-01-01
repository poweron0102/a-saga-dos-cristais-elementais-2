//! Mapa gigante para medir desempenho: seis áreas do prólogo, com inimigos e
//! enfeites, espalhadas num campo aberto e repetidas quantas vezes se quiser. O campo
//! liga tudo a pé, que é o caso mais caro para os caminhos.
//!
//! `CRISTAIS_BENCH=5 cargo run --release` abre o jogo direto nele.
use super::{
    game::{Cx, Game},
    kit::{Good, Kit, Level},
    rooms::{BENCH_ROOM, CANAL, CHASE, GARAGE, GATE, HEART, Prop, SCRAPYARD, Theme, solo},
    sculpt::{Ground, MARGIN, Marks, Room, Scape, VALLEY, drift, snap},
};
use crate::game::rules::{
    Kind, RUDEUS,
    land::{CELL, Cell, Crossing, Land, Over, Tile},
    parts::{Part, saw_cart},
};
use bevy::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Quantas vezes o prólogo inteiro se repete.
static TIMES: AtomicUsize = AtomicUsize::new(5);

pub fn set_times(n: usize) {
    TIMES.store(n.max(1), Ordering::Relaxed);
}

/// O que a dupla leva: tudo o que o prólogo dá, e o carro de dois lugares.
pub fn kit(level: Level) -> Kit {
    Kit {
        room: BENCH_ROOM,
        ..Kit::arriving(CHASE, level)
    }
}

/// Uma faixa do mapa, em blocos: ou as cinco salas lado a lado, ou a fuga cortada em
/// dez pistas. Duas faixas são um prólogo inteiro.
const STRIP: IVec2 = IVec2::new(240, 76);
/// Campo livre entre uma coisa e outra.
const GAP: i32 = 8;

/// Um pedaço de sala, levado para outro lugar.
struct Patch<'a> {
    from: &'a Room,
    /// Canto e tamanho na área de jogo da sala.
    low: IVec2,
    size: IVec2,
    to: IVec2,
}

pub fn map() -> Room {
    let base = [GATE, SCRAPYARD, CANAL, GARAGE, CHASE, HEART].map(solo);
    let strips = TIMES.load(Ordering::Relaxed) as i32 * 2;
    // Tantas colunas quantas deixarem o mapa mais perto de um quadrado.
    let columns = (1..=strips)
        .filter(|c| strips % c == 0)
        .min_by_key(|c| (c * STRIP.x - strips / c * STRIP.y).abs())
        .unwrap();
    let rows = strips / columns;
    let play = STRIP * IVec2::new(columns, rows);
    let mut quilt = Quilt::new(play);
    for n in 0..strips {
        // De baixo para cima, porque a dupla sempre anda para o norte.
        let corner = STRIP * IVec2::new(n % columns, rows - 1 - n / columns) + GAP;
        if (n + n / columns) % 2 == 0 {
            let mut x = 0;
            for from in &base[..4] {
                x += quilt.whole(from, corner + IVec2::X * x) + GAP;
            }
            quilt.whole(&base[5], corner + IVec2::X * x);
        } else {
            let from = &base[4];
            let long = from.land.h - MARGIN * 2;
            for k in 0..10 {
                let size = IVec2::new(from.land.w - MARGIN * 2, STRIP.y - GAP * 2);
                quilt.sew(&Patch {
                    from,
                    low: IVec2::new(0, (k * size.y).min(long - size.y)),
                    size,
                    to: corner + IVec2::X * k * (size.x + 3),
                });
            }
        }
    }
    quilt.meadow();
    // O passeio da medição: faixa por faixa, do sul para o norte, em vaivém.
    let spots = (0..rows).flat_map(|r| {
        let z = play.y - r * STRIP.y - STRIP.y / 2;
        let ends = [GAP / 2, play.x - GAP / 2];
        let ends = if r % 2 == 0 { ends } else { [ends[1], ends[0]] };
        ends.map(|x| IVec2::new(x, z))
    });
    for p in spots.collect::<Vec<_>>() {
        quilt.mark('W', p.as_vec2());
    }
    let start = Vec2::new(GAP as f32 + 17., play.y as f32 - 3.);
    quilt.mark('r', start - Vec2::X);
    quilt.mark('m', start + Vec2::X);
    Room {
        land: quilt.land,
        scape: quilt.scape,
        props: quilt.props,
        marks: vec![quilt.marks],
    }
}

/// A colcha: terreno vazio onde se costuram os pedaços.
struct Quilt {
    play: IVec2,
    land: Land,
    scape: Vec<Scape>,
    props: Vec<Prop>,
    marks: Marks,
    done: Vec<bool>,
}

impl Quilt {
    fn new(play: IVec2) -> Self {
        let size = play + MARGIN * 2;
        let land = Land::empty(size.x, size.y);
        let many = land.cells.len();
        let bare = Scape {
            top: 0.,
            kind: Ground::Grass,
            wild: false,
            bare: false,
            free: false,
            theme: Theme::Canal,
        };
        Self {
            play,
            land,
            scape: vec![bare; many],
            props: vec![],
            marks: default(),
            done: vec![false; many],
        }
    }

    fn index(&self, p: IVec2) -> usize {
        self.land.index(p.x + MARGIN, p.y + MARGIN).unwrap()
    }

    fn mark(&mut self, c: char, p: Vec2) {
        let p = (p + MARGIN as f32) * CELL;
        self.marks.entry(c).or_default().push(p);
    }

    /// Costura a sala inteira e devolve a largura dela.
    fn whole(&mut self, from: &Room, to: IVec2) -> i32 {
        let size = IVec2::new(from.land.w, from.land.h) - MARGIN * 2;
        self.sew(&Patch {
            from,
            low: IVec2::ZERO,
            size,
            to,
        });
        size.x
    }

    fn sew(&mut self, patch: &Patch) {
        let Patch {
            from,
            low,
            size,
            to,
        } = *patch;
        let source = |p: IVec2| {
            let q = low + p + MARGIN;
            (q.y * from.land.w + q.x) as usize
        };
        // Cada pedaço começa no nível do campo.
        let base = from.scape[source(IVec2::new(size.x / 2, size.y - 1))].top;
        for z in 0..size.y {
            for x in 0..size.x {
                let p = IVec2::new(x, z);
                let (i, k) = (source(p), self.index(to + p));
                // O que era paisagem vira campo, e o lago de lava também: ele cercaria a
                // arena, e por aqui se anda por tudo.
                if from.scape[i].wild || from.scape[i].kind == Ground::Lava {
                    continue;
                }
                let mut cell = from.land.cells[i];
                cell.top -= base * CELL;
                cell.deck = cell.deck.map(|d| d - base * CELL);
                self.land.cells[k] = cell;
                self.scape[k] = Scape {
                    top: from.scape[i].top - base,
                    theme: Theme::Canal,
                    ..from.scape[i]
                };
                self.done[k] = true;
            }
        }
        let inside = |p: Vec2| {
            let p = p.floor().as_ivec2() - low;
            (p.cmpge(IVec2::ZERO) & p.cmplt(size)).all()
        };
        let shift = (to - low).as_vec2();
        for (&c, spots) in &from.marks[0] {
            if !"12345E789".contains(c) {
                continue;
            }
            for p in spots {
                let p = *p / CELL - MARGIN as f32;
                if inside(p) {
                    self.mark(c, p + shift);
                }
            }
        }
        for prop in &from.props {
            let mut prop = *prop;
            let (x, z) = prop.place();
            if inside(Vec2::new(*x, *z)) {
                (*x, *z) = (*x + shift.x, *z + shift.y);
                self.props.push(prop);
            }
        }
    }

    /// Preenche o que sobrou: campo ondulado, que sobe ou desce de meia em meia laje
    /// até encontrar o chão das salas, com morro atrás do mapa e vale na frente.
    fn meadow(&mut self) {
        let (w, h) = (self.land.w, self.land.h);
        let index = |x: i32, z: i32| (z * w + x) as usize;
        // Distância até o chão mais perto, em duas passadas, e a altura dele.
        let mut near: Vec<(i32, f32)> = (0..self.done.len())
            .map(
                |i| match self.done[i] && self.land.cells[i].tile == Tile::Floor {
                    true => (0, self.scape[i].top),
                    false => (999, 0.),
                },
            )
            .collect();
        let mut pull = |x: i32, z: i32, dx: i32, dz: i32| {
            let (a, b) = (x + dx, z + dz);
            if a >= 0 && b >= 0 && a < w && b < h {
                let (d, top) = near[index(a, b)];
                let here = &mut near[index(x, z)];
                if d + 1 < here.0 {
                    *here = (d + 1, top);
                }
            }
        };
        for z in 0..h {
            for x in 0..w {
                pull(x, z, -1, 0);
                pull(x, z, 0, -1);
            }
        }
        for z in (0..h).rev() {
            for x in (0..w).rev() {
                pull(x, z, 1, 0);
                pull(x, z, 0, 1);
            }
        }
        for (i, (away, floor)) in near.into_iter().enumerate() {
            if self.done[i] {
                continue;
            }
            let p = IVec2::new(i as i32 % w, i as i32 / w) - MARGIN;
            let at = p.as_vec2() + 0.5;
            // Quanto passa da área de jogo, para cada lado.
            let out = p - p.clamp(IVec2::ZERO, self.play - 1);
            if out == IVec2::ZERO {
                let hill = (drift(at, 9., 5) - 0.35) * 4.;
                let lean = 0.5 * away as f32;
                let top = snap(hill.clamp(floor - lean, floor + lean), 0.5);
                let kind = match drift(at, 6., 31) {
                    n if n > 0.72 => Ground::Dirt,
                    _ => Ground::Grass,
                };
                self.land.cells[i] = Cell::new(Tile::Floor, top * CELL);
                self.scape[i] = Scape {
                    top,
                    kind,
                    wild: false,
                    bare: false,
                    free: false,
                    theme: Theme::Canal,
                };
                continue;
            }
            let d = out.as_vec2().length();
            let rough = drift(at, 5.5, 2) * 0.65 + drift(at, 2.1, 3) * 0.35;
            let behind = out.x + out.y < 0;
            let top = if behind {
                snap(1.6 + d * 0.8 + rough * 3.2, 1.)
            } else {
                snap((-d * 1.4 - rough * 1.5).max(VALLEY + rough * 2.), 1.)
            };
            self.land.cells[i] = if behind {
                Cell::new(Tile::Wall, top * CELL)
            } else {
                Cell::new(Tile::Void, 0.)
            };
            let rock = if behind { rough > 0.6 } else { rough < 0.45 };
            self.scape[i] = Scape {
                top,
                kind: if rock { Ground::Rock } else { Ground::Grass },
                wild: true,
                bare: false,
                free: out.x < -5 || out.y < -5 || top < -4.,
                theme: Theme::Canal,
            };
        }
    }
}

/// Quantos inimigos acordados ficam sempre em volta da dupla.
const CROWD: usize = 12;

/// Povoa o mapa e mantém a luta acesa: inimigos em todos os postos, um carro de serra
/// caçando sozinho, raízes queimando e gelo derretendo.
pub async fn script(cx: Cx) {
    cx.with(|g| {
        g.world.immortal = true;
        let us = g.world.heroes[RUDEUS].at;
        let feet = g.world.heroes[RUDEUS].feet();
        let _ = g
            .world
            .summon(&saw_cart(), us + Vec2::new(2.4, -2.4), 0., None, feet);
        for (c, kind) in [
            ('1', Kind::Automaton),
            ('2', Kind::Rat),
            ('3', Kind::Thrower),
            ('4', Kind::Automaton),
            ('5', Kind::Automaton),
        ] {
            for p in g.spots(0, c).to_vec() {
                let id = g.world.spawn(kind, p);
                let f = g.world.foe_mut(id).unwrap();
                f.born = 0.;
                f.asleep = true;
                // Cada quadra é uma turma, que acorda junta.
                let block = (p / 14.).as_uvec2();
                f.squad = char::from_u32(0x4e00 + block.y * 64 + block.x);
            }
        }
        for c in ['7', '8', '9'] {
            for p in g.spots(0, c).to_vec() {
                g.place(0, p, true, &[(Good::Part(Part::Block), 1)], None);
            }
        }
    });
    loop {
        cx.secs(1.5).await;
        cx.with(stir);
    }
}

fn stir(g: &mut Game) {
    let us = g.world.heroes[RUDEUS].at;
    let awake = g.world.around_us().filter(|f| f.fights()).count() + g.world.arrivals.len();
    if awake < CROWD {
        let posts = [(-4., -5.), (4., -5.), (0., -7.), (-6., 0.), (6., 0.)]
            .map(|(x, z)| us + Vec2::new(x, z));
        g.call(&[(Kind::Automaton, 2), (Kind::Rat, 3)], &posts);
    }
    let near = g.world.around(us, 14.);
    let cells = &g.world.land.cells;
    let root = near.iter().find(|&&i| cells[i].tile == Tile::Root);
    let river: Vec<usize> = near
        .iter()
        .filter(|&&i| cells[i].tile == Tile::River && cells[i].over.is_none())
        .take(6)
        .copied()
        .collect();
    if let Some(&i) = root {
        g.world.land.burn(i);
    }
    let born = g.world.time;
    for &i in &river {
        let over = Over {
            kind: Crossing::Ice,
            left: 2.5,
            born,
            strain: 0.,
        };
        g.world.land.lay(i, over);
    }
    if !river.is_empty() {
        g.world.land.changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::rules::land::STEP;

    #[test]
    fn da_para_andar_pelo_mapa_todo() {
        set_times(1);
        let r = map();
        let land = &r.land;
        let start = r.marks[0][&'r'][0];
        let walk = |i: usize| land.walkable(i);
        let from = std::iter::once((start, land.floor(start, 99.)));
        let field = land.field(land.whole(), from, walk, STEP, false);
        let floors = (0..land.cells.len()).filter(|&i| land.cells[i].tile == Tile::Floor);
        let (mut all, mut reached) = (0, 0);
        for i in floors {
            all += 1;
            let p = land.spot(i);
            let near = land.descend(&field, p, land.cells[i].top).is_some();
            reached += usize::from(near);
        }
        assert!(reached * 100 > all * 85, "{reached} de {all}");
        assert!(r.marks[0][&'W'].len() >= 4);
        for c in ['1', '2', '3', '4', '5', 'E'] {
            assert!(r.marks[0].contains_key(&c), "faltou a marca {c}");
        }
    }
}
