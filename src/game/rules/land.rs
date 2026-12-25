//! O terreno: blocos com altura própria, e o que a magia deixa neles.
//!
//! **Escala.** Quem manda é o protótipo de relevo: o bloco, com o herói medindo
//! dois deles. As regras contam em passos, a medida em que as distâncias de luta
//! foram testadas, e um bloco tem dois terços de passo. A tela multiplica por
//! [`SCALE`] e volta a contar em blocos.
use super::spell::Effect;
use bevy::prelude::*;
use std::collections::{HashMap, VecDeque};

/// Quantos blocos cabem num passo.
pub const SCALE: f32 = 1.5;
/// Lado de um bloco, em passos.
pub const CELL: f32 = 1. / SCALE;
/// Meia laje, a menor diferença de altura.
pub const SLAB: f32 = CELL / 2.;
/// Degrau que se sobe andando: um bloco.
pub const STEP: f32 = CELL * 1.05;
/// Degrau que uma roda sobe: meia laje.
pub const CURB: f32 = CELL * 0.55;
/// Queda que a dupla faz: três blocos. Mais que isso, a beirada segura.
pub const DROP: f32 = CELL * 3.05;
/// A água fica um pouco abaixo de quem pisa na travessia.
pub const WATER: f32 = 0.08;
/// Altura de onde saem magia e linha de visão.
pub const EYE: f32 = 0.7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Floor,
    Wall,
    Void,
    River,
    /// Raiz seca, que fecha a passagem e queima.
    Root,
    /// Parede rachada.
    Cracked,
    /// Ponte levadiça, que só existe depois da placa.
    Span,
    Plate,
    /// Portões, abertos pelo roteiro.
    Gate,
    Hatch,
    /// Porta de bobina: pede raio, que ninguém tem ainda.
    Coil,
}

/// O que atravessa o rio.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Crossing {
    /// 1 Água + 1 Ar. Quebra sob peso.
    Ice,
    /// 2 Água + 2 Ar.
    HardIce,
    /// 1 Água + 1 Terra. Quebra sob peso e pega fogo.
    Roots,
    /// 2 Terra. Segura quem anda, engole roda.
    Sand,
    /// 2 Fogo + 2 Terra. Para sempre.
    Stone,
}

impl Crossing {
    pub fn lasts(self) -> f32 {
        match self {
            Self::Ice => 10.,
            Self::HardIce => 20.,
            Self::Sand => 8.,
            Self::Roots | Self::Stone => f32::INFINITY,
        }
    }
    pub fn icy(self) -> bool {
        matches!(self, Self::Ice | Self::HardIce)
    }
    /// Cede sob máquina ou Golem.
    pub fn frail(self) -> bool {
        matches!(self, Self::Ice | Self::Roots)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Over {
    pub kind: Crossing,
    pub left: f32,
    pub born: f32,
    /// Quanto já estalou sob peso, de 0 a 1.
    pub strain: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub tile: Tile,
    /// Onde se pisa. No rio, é a face da travessia.
    pub top: f32,
    /// Tabuleiro acima do chão. Dá para andar em cima e embaixo.
    pub deck: Option<f32>,
    pub spikes: bool,
    pub over: Option<Over>,
    pub fire: f32,
    spread: bool,
    pub frost: f32,
    pub puddle: Option<(Effect, f32)>,
    /// Quanto ainda aguenta de pancada.
    pub wear: Option<f32>,
}

impl Cell {
    pub fn new(tile: Tile, top: f32) -> Self {
        Self {
            tile,
            top,
            deck: None,
            spikes: false,
            over: None,
            fire: 0.,
            spread: false,
            frost: 0.,
            puddle: None,
            wear: None,
        }
    }

    pub fn solid(&self) -> bool {
        use Tile::*;
        matches!(self.tile, Wall | Root | Cracked | Gate | Hatch | Coil)
    }

    /// Até onde a casa tapa a visão e o tiro.
    pub fn barrier(&self) -> f32 {
        match self.tile {
            Tile::Wall => self.top,
            _ if self.solid() => self.top + 1.2,
            Tile::Void => f32::NEG_INFINITY,
            _ => self.top,
        }
    }
}

#[derive(Clone, Default, Debug)]
pub struct Land {
    pub w: i32,
    pub h: i32,
    pub cells: Vec<Cell>,
    /// Marcas da planta: onde nasce gente, item e luta.
    pub marks: HashMap<char, Vec<Vec2>>,
    /// Muda sempre que a tela precisa redesenhar alguma casa.
    pub version: u32,
    /// Quando a placa baixou a ponte levadiça, e a primeira fileira dela.
    pub lowered: Option<(f32, i32)>,
    pub time: f32,
}

/// Um lugar para pisar: a casa e o andar, 0 no chão e 1 no tabuleiro.
type Node = usize;

const FOUR: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

impl Land {
    pub fn empty(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            cells: vec![Cell::new(Tile::Floor, 0.); (w * h) as usize],
            ..default()
        }
    }

    /// `plan` tem o tipo de cada casa e `relief` a altura, em meias lajes, com um
    /// dígito ou letra. É como os testes e a fuga descrevem o chão. Um `-` na segunda planta deixa a altura por conta de quem
    /// está em volta: parede sobe, rio e abismo ficam no nível da margem.
    ///
    /// `#` parede, `^` parede com espetos, `~` rio, espaço abismo, `R` raiz seca,
    /// `C` rocha rachada, `b` ponte levadiça, `P` placa, `G` `H` portões, `D` porta
    /// de bobina. Qualquer outra letra é uma marca no chão.
    pub fn new(plan: &[impl AsRef<str>], relief: &[impl AsRef<str>]) -> Self {
        let (rows, columns) = (plan.len(), plan[0].as_ref().chars().count());
        let mut land = Self::empty(columns as i32, rows as i32);
        let mut open = vec![];
        for (j, row) in plan.iter().enumerate() {
            let heights: Vec<char> = relief[j].as_ref().chars().collect();
            assert_eq!(row.as_ref().chars().count(), columns, "fileira {j}");
            assert_eq!(heights.len(), columns, "alturas da fileira {j}");
            for (i, c) in row.as_ref().chars().enumerate() {
                let tile = match c {
                    '#' | '^' => Tile::Wall,
                    '~' => Tile::River,
                    ' ' => Tile::Void,
                    'R' => Tile::Root,
                    'C' => Tile::Cracked,
                    'b' => Tile::Span,
                    'P' => Tile::Plate,
                    'G' => Tile::Gate,
                    'H' => Tile::Hatch,
                    'D' => Tile::Coil,
                    _ => Tile::Floor,
                };
                let k = j * columns + i;
                if !"#^~ RCbPGHD.".contains(c) {
                    let at = land.spot(k);
                    land.marks.entry(c).or_default().push(at);
                }
                let top = heights[i].to_digit(36).map(|n| n as f32 * SLAB);
                if top.is_none() {
                    open.push(k);
                }
                land.cells[k] = Cell::new(tile, top.unwrap_or(0.));
                land.cells[k].spikes = c == '^';
            }
        }
        land.guess(&open);
        land
    }

    /// Completa as alturas em aberto a partir do chão mais perto.
    fn guess(&mut self, open: &[usize]) {
        let waiting: std::collections::HashSet<usize> = open.iter().copied().collect();
        let near = |land: &Self, i: usize| {
            let at = land.spot(i);
            (0..land.cells.len())
                .filter(|j| !waiting.contains(j) && land.cells[*j].tile != Tile::Wall)
                .map(|j| (land.spot(j).distance_squared(at), j))
                .min_by(|a, b| a.0.total_cmp(&b.0))
        };
        for &i in open {
            let Some((d, j)) = near(self, i) else {
                continue;
            };
            let base = self.cells[j].top;
            let way = self.spot(j) - self.spot(i);
            self.cells[i].top = match self.cells[i].tile {
                Tile::Wall => {
                    // A câmera olha do sudeste. Parede do lado dela é mureta.
                    let hides = way.x < -0.3 || way.y < -0.3;
                    let far = d.sqrt() / CELL;
                    base + if hides {
                        1.
                    } else {
                        1.5 + far.min(6.).floor() * 0.5
                    } * CELL
                }
                Tile::River => base - SLAB,
                _ => base,
            };
        }
    }

    // ---------- casas ----------
    pub fn index(&self, i: i32, j: i32) -> Option<usize> {
        (i >= 0 && j >= 0 && i < self.w && j < self.h).then(|| (j * self.w + i) as usize)
    }
    pub fn find(&self, p: Vec2) -> Option<usize> {
        self.index((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32)
    }
    pub fn cell(&self, p: Vec2) -> Option<&Cell> {
        self.find(p).map(|i| &self.cells[i])
    }
    pub fn spot(&self, i: usize) -> Vec2 {
        let i = i as i32;
        Vec2::new((i % self.w) as f32 + 0.5, (i / self.w) as f32 + 0.5) * CELL
    }
    pub fn column(&self, i: usize) -> (i32, i32) {
        (i as i32 % self.w, i as i32 / self.w)
    }
    pub fn mark(&self, c: char) -> Vec2 {
        self.marks
            .get(&c)
            .and_then(|m| m.first())
            .copied()
            .unwrap_or_default()
    }
    pub fn all(&self, c: char) -> &[Vec2] {
        self.marks.get(&c).map_or(&[], Vec::as_slice)
    }
    pub fn changed(&mut self) {
        self.version += 1;
    }
    pub fn count(&self, tile: Tile) -> usize {
        self.cells.iter().filter(|c| c.tile == tile).count()
    }

    pub fn solid(&self, i: usize) -> bool {
        self.cells[i].solid()
    }

    /// Dá para pisar: a pé, sem cair.
    pub fn walkable(&self, i: usize) -> bool {
        let c = &self.cells[i];
        !c.solid()
            && match c.tile {
                Tile::Floor | Tile::Plate => true,
                Tile::Span => self
                    .lowered
                    .is_some_and(|(t, end)| self.time - t > (end - i as i32 / self.w) as f32 * 0.1),
                _ => c.over.is_some(),
            }
    }

    /// Segura um corpo caído. Raiz e placa também seguram.
    pub fn firm(&self, i: usize) -> bool {
        matches!(self.cells[i].tile, Tile::Floor | Tile::Plate | Tile::Root)
            || self.cells[i].over.is_some()
            || self.cells[i].tile == Tile::Span && self.walkable(i)
    }

    /// Chão para quem está em `p`, com os pés em `abs`. Escolhe entre o tabuleiro
    /// e o que passa por baixo dele.
    pub fn floor(&self, p: Vec2, abs: f32) -> f32 {
        self.find(p).map_or(0., |i| self.floor_of(i, abs))
    }
    pub fn floor_of(&self, i: usize, abs: f32) -> f32 {
        let c = &self.cells[i];
        match c.deck {
            Some(d) if abs >= d - STEP => d,
            _ => c.top,
        }
    }
    fn on_deck(&self, i: usize, abs: f32) -> bool {
        self.cells[i].deck.is_some_and(|d| abs >= d - STEP)
    }

    /// Quem está com os pés em `abs` consegue ficar nesta casa?
    pub fn stands(&self, i: usize, abs: f32) -> bool {
        self.on_deck(i, abs) || self.walkable(i)
    }
    /// Barra um corpo que vem andando ou voando baixo.
    pub fn bars(&self, i: usize, abs: f32, up: f32) -> bool {
        if self.on_deck(i, abs) {
            return false;
        }
        let c = &self.cells[i];
        match c.tile {
            Tile::Wall => true,
            _ => c.solid() && abs < c.top + 1.05 || c.top > abs + up,
        }
    }

    /// A linha de `a` até `b` passa sem bater em nada? As alturas são do olho.
    pub fn clear(&self, a: Vec3, b: Vec3) -> bool {
        let n = (a.xz().distance(b.xz()) / 0.24).ceil() as i32;
        (1..n).all(|k| {
            let p = a.lerp(b, k as f32 / n as f32);
            self.cell(p.xz()).is_some_and(|c| c.barrier() < p.y)
        })
    }

    /// O bloco `goal` está à vista de `from`? O próprio bloco não se esconde.
    pub fn reaches(&self, from: Vec3, goal: usize) -> bool {
        let p = self.spot(goal);
        let to = Vec3::new(p.x, self.cells[goal].top + EYE * 0.7, p.y);
        let n = (from.xz().distance(p) / 0.24).ceil() as i32;
        (1..n).all(|k| {
            let q = from.lerp(to, k as f32 / n as f32);
            self.find(q.xz())
                .is_some_and(|i| i == goal || self.cells[i].barrier() < q.y)
        })
    }

    // ---------- caminhos ----------
    fn node(&self, p: Vec2, abs: f32) -> Option<Node> {
        let i = self.find(p)?;
        Some(i + usize::from(self.on_deck(i, abs)) * self.cells.len())
    }
    fn height(&self, n: Node) -> f32 {
        let i = n % self.cells.len();
        if n >= self.cells.len() {
            self.cells[i].deck.unwrap_or(0.)
        } else {
            self.cells[i].top
        }
    }
    fn storeys(&self, i: usize) -> impl Iterator<Item = Node> + '_ {
        [Some(i), self.cells[i].deck.map(|_| i + self.cells.len())]
            .into_iter()
            .flatten()
    }
    /// Vizinhos dos quatro lados, em qualquer andar.
    fn near(&self, n: Node) -> impl Iterator<Item = Node> + '_ {
        let (i, j) = self.column(n % self.cells.len());
        FOUR.into_iter()
            .filter_map(move |(a, b)| self.index(i + a, j + b))
            .flat_map(|k| self.storeys(k))
    }

    /// Distância em blocos até a fonte mais perto, para todo mundo andar. O passo
    /// vai do inimigo para a fonte, então a regra de degrau é ao contrário.
    pub fn field(
        &self,
        from: impl Iterator<Item = (Vec2, f32)>,
        pass: impl Fn(usize) -> bool,
        up: f32,
        fly: bool,
    ) -> Vec<f32> {
        let len = self.cells.len();
        let mut d = vec![1e4; len * 2];
        let mut queue = VecDeque::new();
        for (p, abs) in from {
            if let Some(n) = self.node(p, abs)
                && d[n] > 0.
            {
                d[n] = 0.;
                queue.push_back(n);
            }
        }
        while let Some(n) = queue.pop_front() {
            let here = self.height(n);
            for m in self.near(n) {
                let there = self.height(m);
                let step = fly || here - there <= up && there - here <= DROP;
                if d[m] < 1e4 || !step || m < len && !pass(m) {
                    continue;
                }
                d[m] = d[n] + 1.;
                queue.push_back(m);
            }
        }
        d
    }

    /// O vizinho mais perto da fonte, contando as diagonais.
    pub fn descend(&self, field: &[f32], p: Vec2, abs: f32) -> Option<Vec2> {
        let n = self.node(p, abs)?;
        let len = self.cells.len();
        let (i, j) = self.column(n % len);
        let value = |a: i32, b: i32| {
            self.index(i + a, j + b)
                .map(|k| {
                    self.storeys(k)
                        .filter(|m| {
                            let rise = self.height(*m) - self.height(n);
                            (-DROP..=STEP).contains(&rise)
                        })
                        .map(|m| field[m])
                        .fold(1e4, f32::min)
                })
                .unwrap_or(1e4)
        };
        let (mut best, mut out) = (field[n], None);
        for a in -1..=1 {
            for b in -1..=1 {
                if a == 0 && b == 0 {
                    continue;
                }
                let slant = a != 0 && b != 0;
                if slant && (value(a, 0) >= 1e4 || value(0, b) >= 1e4) {
                    continue;
                }
                let q = value(a, b) + if slant { 0.4 } else { 0. };
                if q < best {
                    best = q;
                    out = Some(self.spot(n % len) + Vec2::new(a as f32, b as f32) * CELL);
                }
            }
        }
        out
    }

    /// Caminho a pé até a casa alcançável mais perto do destino. `taken` diz onde há
    /// algo no meio, como uma máquina parada.
    pub fn route(
        &self,
        from: Vec2,
        abs: f32,
        to: Vec2,
        to_abs: f32,
        taken: impl Fn(Vec2) -> bool,
    ) -> Vec<Vec2> {
        let Some(start) = self.node(from, abs) else {
            return vec![];
        };
        let len = self.cells.len();
        let mut came = vec![usize::MAX; len * 2];
        came[start] = start;
        let mut queue = VecDeque::from([start]);
        let (mut best, mut least) = (start, f32::INFINITY);
        while let Some(n) = queue.pop_front() {
            let gap = (self.height(n) - to_abs).abs();
            let d = self.spot(n % len).distance(to) + if gap > STEP { gap } else { 0. };
            if d < least {
                (best, least) = (n, d);
            }
            if d < CELL * 0.6 {
                break;
            }
            let here = self.height(n);
            for m in self.near(n) {
                let there = self.height(m);
                let safe = m >= len || {
                    let c = &self.cells[m];
                    self.walkable(m) && c.fire <= 0. && c.over.is_none_or(|o| o.left >= 2.)
                };
                let level = there - here <= STEP && here - there <= DROP;
                if came[m] == usize::MAX && safe && level && !taken(self.spot(m % len)) {
                    came[m] = n;
                    queue.push_back(m);
                }
            }
        }
        let mut path = vec![];
        while best != start {
            path.push(self.spot(best % len));
            best = came[best];
        }
        path.reverse();
        path
    }

    /// Anda-se em linha reta de `a` até `b` sem cair nem bater?
    pub fn straight(&self, a: Vec2, abs: f32, b: Vec2, up: f32, fly: bool) -> bool {
        let n = (a.distance(b) / 0.3).ceil() as i32;
        let mut y = abs;
        (1..=n).all(|k| {
            let Some(i) = self.find(a.lerp(b, k as f32 / n as f32)) else {
                return false;
            };
            if fly {
                return !self.solid(i);
            }
            let next = self.floor_of(i, y);
            let ok = (self.on_deck(i, y) || self.firm(i) && !self.solid(i))
                && next - y <= up
                && y - next <= DROP;
            y = next;
            ok
        })
    }

    /// Uma roda vai de `a` até `b` só com degraus de meia laje?
    pub fn smooth(&self, a: Vec2, abs: f32, b: Vec2) -> bool {
        let n = (a.distance(b) / 0.3).ceil() as i32;
        let mut y = abs;
        (1..=n).all(|k| {
            let Some(i) = self.find(a.lerp(b, k as f32 / n as f32)) else {
                return false;
            };
            let next = self.floor_of(i, y);
            let ok = self.stands(i, y) && !self.solid(i) && (next - y).abs() <= CURB;
            y = next;
            ok
        })
    }

    /// Fogo passa para os vizinhos na metade da queima.
    pub fn burn(&mut self, i: usize) {
        self.cells[i].fire = 1.35;
        self.cells[i].spread = false;
        self.changed();
    }
    pub fn catches(&self, i: usize) -> bool {
        let c = &self.cells[i];
        c.fire <= 0. && (c.tile == Tile::Root || c.over.is_some_and(|o| o.kind == Crossing::Roots))
    }
    /// Passa o tempo de cada casa. Devolve quem pegou fogo e quem derreteu.
    pub fn age(&mut self, dt: f32) -> (Vec<usize>, Vec<usize>) {
        let prev = self.time;
        self.time += dt;
        if let Some((t, end)) = self.lowered {
            let before = prev - t;
            let after = self.time - t;
            let raised = self.cells.iter().enumerate().any(|(i, c)| {
                if c.tile != Tile::Span {
                    return false;
                }
                let delay = (end - i as i32 / self.w) as f32 * 0.1;
                before <= delay && after > delay
            });
            if raised {
                self.version += 1;
            }
        }
        let (mut lit, mut gone) = (vec![], vec![]);
        for i in 0..self.cells.len() {
            let c = &mut self.cells[i];
            if c.fire > 0. {
                c.fire -= dt;
                if !c.spread && c.fire < 1.15 {
                    c.spread = true;
                    lit.push(i);
                }
                let c = &mut self.cells[i];
                if c.fire <= 0. {
                    c.fire = 0.;
                    if c.tile == Tile::Root {
                        c.tile = Tile::Floor;
                    }
                    if c.over.is_some_and(|o| o.kind == Crossing::Roots) {
                        c.over = None;
                    }
                    self.version += 1;
                }
            }
            let c = &mut self.cells[i];
            if let Some(o) = &mut c.over {
                o.left -= dt;
                if o.left <= 0. {
                    c.over = None;
                    gone.push(i);
                    self.version += 1;
                }
            }
            let c = &mut self.cells[i];
            c.frost = (c.frost - dt).max(0.);
        }
        // Só os vizinhos que ainda queimam.
        let mut next = vec![];
        for i in lit {
            let (a, b) = self.column(i);
            for (x, y) in FOUR {
                if let Some(n) = self.index(a + x, b + y)
                    && self.catches(n)
                    && !next.contains(&n)
                {
                    next.push(n);
                }
            }
        }
        (next, gone)
    }
}
