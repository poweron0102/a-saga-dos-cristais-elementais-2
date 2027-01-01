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
/// Quanto a terra fofa leva para subir, em segundos.
pub const HEAVE: f32 = 0.55;
/// Quanto a pedra em pé leva para tombar, e quantos blocos ela mede.
pub const TUMBLE: f32 = 1.1;
pub const TALL: i32 = 8;
/// Altura de onde saem magia e linha de visão.
pub const EYE: f32 = 0.7;
/// Até onde o mundo anda em volta da dupla, em passos para cada lado. Qualquer sala
/// do prólogo cabe inteira aqui dentro. Num mapa maior, o que fica longe espera.
pub const REACH: f32 = 45.;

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
    /// Parede de moinho. Vento faz as pás girarem.
    Vane,
    /// Desabamento, que não se tira do caminho.
    Rubble,
    /// Terra fofa. Anda-se nela, e Terra a ergue até onde o chão já foi.
    Loose,
    /// Pé rachado de uma pedra alta e inclinada. Quebrou, ela tomba.
    Leaning,
}

impl Tile {
    /// Rocha que quebra com explosão, martelo ou serra.
    pub fn brittle(self) -> bool {
        matches!(self, Self::Cracked | Self::Leaning)
    }
}

/// Terra fofa: de onde sai, até onde sobe e com quem sobe junto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Soil {
    pub low: f32,
    pub goal: f32,
    pub patch: u16,
    /// Quando começa a subir.
    pub since: Option<f32>,
}

/// Uma pedra alta em pé na beira de um vão.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lean {
    pub base: Area,
    /// Onde ela fica deitada.
    pub lie: Area,
    pub since: Option<f32>,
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
    pub soil: Option<Soil>,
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
            soil: None,
        }
    }

    /// Alguma coisa aqui ainda muda com o tempo?
    fn restless(&self) -> bool {
        self.fire > 0.
            || self.frost > 0.
            || self.puddle.is_some()
            || self.tile == Tile::Loose && self.soil.is_some_and(|s| s.since.is_some())
            || self
                .over
                .is_some_and(|o| o.left.is_finite() || o.strain > 0.)
    }

    pub fn solid(&self) -> bool {
        use Tile::*;
        matches!(
            self.tile,
            Wall | Root | Cracked | Gate | Hatch | Coil | Vane | Rubble | Leaning
        )
    }

    /// Até onde a casa tapa a visão e o tiro.
    pub fn barrier(&self) -> f32 {
        match self.tile {
            Tile::Wall => self.top,
            Tile::Leaning => self.top + TALL as f32 * CELL,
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
    /// Quando o vento fez o moinho girar.
    pub spun: Option<f32>,
    /// Pedras em pé que ainda podem tombar, e as que já tombaram.
    pub leans: Vec<Lean>,
    /// Casas de terra que subiram neste passo.
    pub grown: Vec<usize>,
    pub time: f32,
    /// Casas com fogo, gelo, poça ou travessia que passa, em ordem. Só elas
    /// envelhecem, para o tamanho do mapa não pesar em cada passo.
    live: Vec<usize>,
}

/// Um lugar para pisar: a casa e o andar, 0 no chão e 1 no tabuleiro.
type Node = usize;

/// Pedaço retangular do mapa, em casas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Area {
    pub low: IVec2,
    pub size: IVec2,
}

impl Area {
    fn len(&self) -> usize {
        (self.size.x * self.size.y) as usize
    }
    pub fn holds(&self, x: i32, y: i32) -> bool {
        self.slot(x, y).is_some()
    }
    fn slot(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x - self.low.x, y - self.low.y);
        (x >= 0 && y >= 0 && x < self.size.x && y < self.size.y)
            .then(|| (y * self.size.x + x) as usize)
    }
}

/// Longe demais, ou sem caminho.
pub(super) const FAR: f32 = 1e4;

/// Distância em blocos até a fonte mais perto, medida dentro de uma área.
#[derive(Clone, Debug, Default)]
pub struct Field {
    area: Area,
    d: Vec<f32>,
}

impl Field {
    pub(super) fn get(&self, x: i32, y: i32, storey: usize) -> f32 {
        self.area
            .slot(x, y)
            .map_or(FAR, |k| self.d[k + storey * self.area.len()])
    }
}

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
    /// As casas de um pedaço do mapa.
    pub fn within(&self, area: Area) -> impl Iterator<Item = usize> + use<> {
        let (low, high) = (
            area.low.max(IVec2::ZERO),
            (area.low + area.size).min(IVec2::new(self.w, self.h)),
        );
        let w = self.w;
        (low.y..high.y).flat_map(move |y| (low.x..high.x).map(move |x| (y * w + x) as usize))
    }
    pub fn count(&self, area: Area, tile: Tile) -> usize {
        self.within(area)
            .filter(|&i| self.cells[i].tile == tile)
            .count()
    }

    pub fn solid(&self, i: usize) -> bool {
        self.cells[i].solid()
    }

    /// Dá para pisar: a pé, sem cair.
    pub fn walkable(&self, i: usize) -> bool {
        let c = &self.cells[i];
        !c.solid()
            && match c.tile {
                Tile::Floor | Tile::Plate | Tile::Loose => true,
                Tile::Span => self
                    .lowered
                    .is_some_and(|(t, end)| self.time - t > (end - i as i32 / self.w) as f32 * 0.1),
                _ => c.over.is_some(),
            }
    }

    /// Segura um corpo caído. Raiz e placa também seguram.
    pub fn firm(&self, i: usize) -> bool {
        use Tile::*;
        matches!(self.cells[i].tile, Floor | Plate | Root | Loose)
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
    fn height(&self, n: Node) -> f32 {
        let i = n % self.cells.len();
        if n >= self.cells.len() {
            self.cells[i].deck.unwrap_or(0.)
        } else {
            self.cells[i].top
        }
    }
    /// Altura de cada andar da casa, com o número dele.
    fn storeys(&self, i: usize) -> impl Iterator<Item = (usize, f32)> + use<> {
        let c = &self.cells[i];
        [Some((0, c.top)), c.deck.map(|d| (1, d))]
            .into_iter()
            .flatten()
    }

    /// O mapa inteiro.
    pub fn whole(&self) -> Area {
        Area {
            low: IVec2::ZERO,
            size: IVec2::new(self.w, self.h),
        }
    }
    /// As casas que tocam o retângulo, em passos.
    pub fn area(&self, r: Rect) -> Area {
        let edge = IVec2::new(self.w, self.h);
        let low = (r.min / CELL).floor().as_ivec2().clamp(IVec2::ZERO, edge);
        let high = (r.max / CELL).ceil().as_ivec2().clamp(low, edge);
        Area {
            low,
            size: high - low,
        }
    }

    /// Casa de menor custo em volta de `p`, em anéis cada vez mais largos. O custo
    /// nunca é menor que a distância, e por isso dá para parar cedo.
    pub fn nearest(&self, p: Vec2, cost: impl Fn(usize, f32) -> Option<f32>) -> Option<usize> {
        let c = (p / CELL).floor().as_ivec2();
        let edge = IVec2::new(self.w, self.h);
        let last = c.abs().max((edge - c).abs()).max_element();
        let mut best: Option<(f32, usize)> = None;
        for r in 0..=last {
            if best.is_some_and(|b| b.0 < (r - 1) as f32 * CELL) {
                break;
            }
            for y in (c.y - r).max(0)..=(c.y + r).min(self.h - 1) {
                // Nas fileiras do meio só contam as duas pontas do anel.
                let rim = (y - c.y).abs() == r;
                let step = if rim || r == 0 { 1 } else { 2 * r };
                for x in (c.x - r..=c.x + r).step_by(step as usize) {
                    let Some(i) = self.index(x, y) else { continue };
                    let Some(k) = cost(i, self.spot(i).distance(p)) else {
                        continue;
                    };
                    if best.is_none_or(|b| (k, i) < b) {
                        best = Some((k, i));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Distância em blocos até a fonte mais perto, para todo mundo andar. O passo
    /// vai do inimigo para a fonte, então a regra de degrau é ao contrário.
    pub fn field(
        &self,
        area: Area,
        from: impl Iterator<Item = (Vec2, f32)>,
        pass: impl Fn(usize) -> bool,
        up: f32,
        fly: bool,
    ) -> Field {
        let len = area.len();
        let mut d = vec![FAR; len * 2];
        let mut queue = VecDeque::new();
        for (p, abs) in from {
            let Some(i) = self.find(p) else { continue };
            let (x, y) = self.column(i);
            let storey = usize::from(self.on_deck(i, abs));
            if let Some(k) = area.slot(x, y).map(|k| k + storey * len)
                && d[k] > 0.
            {
                d[k] = 0.;
                queue.push_back((x, y, self.height(i + storey * self.cells.len()), k));
            }
        }
        while let Some((x, y, here, from)) = queue.pop_front() {
            for (a, b) in FOUR {
                let (x, y) = (x + a, y + b);
                let Some(slot) = area.slot(x, y) else {
                    continue;
                };
                let i = (y * self.w + x) as usize;
                for (storey, there) in self.storeys(i) {
                    let k = slot + storey * len;
                    let step = fly || here - there <= up && there - here <= DROP;
                    if d[k] < FAR || !step || storey == 0 && !pass(i) {
                        continue;
                    }
                    d[k] = d[from] + 1.;
                    queue.push_back((x, y, there, k));
                }
            }
        }
        Field { area, d }
    }

    /// O vizinho mais perto da fonte, contando as diagonais.
    pub fn descend(&self, field: &Field, p: Vec2, abs: f32) -> Option<Vec2> {
        let here = self.find(p)?;
        let storey = usize::from(self.on_deck(here, abs));
        let level = self.height(here + storey * self.cells.len());
        let (i, j) = self.column(here);
        let value = |a: i32, b: i32| {
            self.index(i + a, j + b)
                .map(|k| {
                    self.storeys(k)
                        .filter(|(_, h)| (-DROP..=STEP).contains(&(h - level)))
                        .map(|(s, _)| field.get(i + a, j + b, s))
                        .fold(FAR, f32::min)
                })
                .unwrap_or(FAR)
        };
        let (mut best, mut out) = (field.get(i, j, storey), None);
        for a in -1..=1 {
            for b in -1..=1 {
                if a == 0 && b == 0 {
                    continue;
                }
                let slant = a != 0 && b != 0;
                if slant && (value(a, 0) >= FAR || value(0, b) >= FAR) {
                    continue;
                }
                let q = value(a, b) + if slant { 0.4 } else { 0. };
                if q < best {
                    best = q;
                    out = Some(self.spot(here) + Vec2::new(a as f32, b as f32) * CELL);
                }
            }
        }
        out
    }

    /// Caminho a pé até a casa alcançável mais perto do destino. `taken` diz onde há
    /// algo no meio, como uma máquina parada. Só procura até [`REACH`] em volta.
    pub fn route(
        &self,
        from: Vec2,
        abs: f32,
        to: Vec2,
        to_abs: f32,
        taken: impl Fn(Vec2) -> bool,
    ) -> Vec<Vec2> {
        const NONE: u32 = u32::MAX;
        let Some(i) = self.find(from) else {
            return vec![];
        };
        // Destino longe demais não estica a área: anda-se até a beirada e procura-se
        // de novo de lá.
        let near = from + (to - from).clamp_length_max(REACH);
        let area = self.area(Rect::from_corners(from, near).inflate(REACH * 0.6));
        let len = area.len();
        let (x, y) = self.column(i);
        let Some(slot) = area.slot(x, y) else {
            return vec![];
        };
        let storey = usize::from(self.on_deck(i, abs));
        let start = slot + storey * len;
        let mut came = vec![NONE; len * 2];
        came[start] = start as u32;
        let height = self.height(i + storey * self.cells.len());
        let mut queue = VecDeque::from([(x, y, height, start)]);
        let (mut best, mut least) = (start, f32::INFINITY);
        while let Some((x, y, here, n)) = queue.pop_front() {
            let gap = (here - to_abs).abs();
            let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * CELL;
            let d = at.distance(to) + if gap > STEP { gap } else { 0. };
            if d < least {
                (best, least) = (n, d);
            }
            if d < CELL * 0.6 {
                break;
            }
            for (a, b) in FOUR {
                let (x, y) = (x + a, y + b);
                let Some(slot) = area.slot(x, y) else {
                    continue;
                };
                let i = (y * self.w + x) as usize;
                for (storey, there) in self.storeys(i) {
                    let k = slot + storey * len;
                    if came[k] != NONE {
                        continue;
                    }
                    let safe = storey == 1 || {
                        let c = &self.cells[i];
                        self.walkable(i) && c.fire <= 0. && c.over.is_none_or(|o| o.left >= 2.)
                    };
                    let level = there - here <= STEP && here - there <= DROP;
                    if safe && level && !taken(self.spot(i)) {
                        came[k] = n as u32;
                        queue.push_back((x, y, there, k));
                    }
                }
            }
        }
        let mut path = vec![];
        while best != start {
            let k = (best % len) as i32;
            let c = area.low + IVec2::new(k % area.size.x, k / area.size.x);
            path.push((c.as_vec2() + 0.5) * CELL);
            best = came[best] as usize;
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

    /// Chão que aguenta uma máquina. Gelo e raiz quebram com o peso, areia atola.
    pub fn steady(&self, i: usize) -> bool {
        let over = self.cells[i].over;
        self.walkable(i) && over.is_none_or(|o| !o.kind.frail() && o.kind != Crossing::Sand)
    }

    /// Até onde um corpo com `half` de cada lado vai de `a` para `b` sem cair nem
    /// bater, e se o que o para é parede.
    pub fn lane(&self, a: Vec2, abs: f32, b: Vec2, half: f32) -> (f32, bool) {
        const STRIDE: f32 = 0.25;
        let far = a.distance(b);
        let dir = (b - a) / far.max(1e-4);
        let n = (far / STRIDE).ceil() as i32;
        let mut out = (far, false);
        for x in [0., -half, half] {
            let from = a + dir.perp() * x;
            let mut y = abs;
            // Quem já está espremido de lado ainda pode sair andando.
            let mut open = x == 0.;
            for k in 0..=n {
                let d = (k as f32 * STRIDE).min(far);
                let Some(i) = self.find(from + dir * d) else {
                    out = (d.min(out.0), true);
                    break;
                };
                let next = self.floor_of(i, y);
                let holds = self.on_deck(i, y) || self.steady(i);
                if holds && (next - y).abs() <= CURB {
                    (open, y) = (true, next);
                } else if open || d > 0.8 {
                    let free = (d - STRIDE).max(0.);
                    if free < out.0 {
                        out = (free, self.solid(i) || next > y);
                    }
                    break;
                }
            }
        }
        out
    }

    /// A casa do campo mais perto de `p`, no mesmo nível, e a distância até ela. Quem
    /// está encostado numa parede fica fora do campo de uma máquina larga.
    pub(super) fn doorstep(&self, field: &Field, p: Vec2, abs: f32) -> Option<(f32, usize)> {
        let (x, y) = self.column(self.find(p)?);
        let round = (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b)));
        round
            .filter_map(|(a, b)| {
                let i = self.index(x + a, y + b)?;
                let (storey, _) = self
                    .storeys(i)
                    .filter(|(_, h)| (h - abs).abs() <= STEP)
                    .min_by(|q, r| (q.1 - abs).abs().total_cmp(&(r.1 - abs).abs()))?;
                let d = field.get(x + a, y + b, storey);
                (d < FAR).then(|| (d + self.spot(i).distance(p) * 1.5, i))
            })
            .min_by(|q, r| q.0.total_cmp(&r.0))
    }

    // ---------- o que passa com o tempo ----------
    /// Casas que ainda mudam, em ordem.
    pub fn live(&self) -> &[usize] {
        &self.live
    }
    /// Faz a casa envelhecer a cada passo, até sossegar.
    pub fn wake(&mut self, i: usize) {
        if let Err(k) = self.live.binary_search(&i) {
            self.live.insert(k, i);
        }
    }
    /// Põe uma travessia no rio. Quem chama avisa a tela, com [`Self::changed`].
    pub fn lay(&mut self, i: usize, over: Over) {
        self.cells[i].over = Some(over);
        self.wake(i);
    }
    pub fn chill(&mut self, i: usize, lasts: f32) {
        self.cells[i].frost = lasts;
        self.wake(i);
    }
    pub fn pour(&mut self, i: usize, e: Effect, lasts: f32) {
        self.cells[i].puddle = Some((e, lasts));
        self.wake(i);
    }
    /// Tudo o que sobe junto com a casa `i`, e a distância de cada uma até ela.
    pub fn patch(&self, i: usize) -> Vec<(usize, f32)> {
        let same = |k: usize| {
            let c = &self.cells[k];
            c.soil.filter(|_| c.tile == Tile::Loose).map(|s| s.patch)
        };
        let Some(id) = same(i) else { return vec![] };
        let (mut found, mut next) = (vec![i], 0);
        while next < found.len() {
            let (a, b) = self.column(found[next]);
            next += 1;
            for (x, y) in FOUR {
                if let Some(k) = self.index(a + x, b + y)
                    && same(k) == Some(id)
                    && !found.contains(&k)
                {
                    found.push(k);
                }
            }
        }
        let from = self.spot(i);
        found
            .into_iter()
            .map(|k| (k, self.spot(k).distance(from)))
            .collect()
    }
    /// A terra fofa desta casa começa a subir daqui a `wait` segundos.
    pub fn heave(&mut self, i: usize, wait: f32) {
        let now = self.time;
        if let Some(s) = &mut self.cells[i].soil {
            s.since = Some(now + wait);
            self.wake(i);
        }
    }
    /// A terra fofa desta casa já está no alto.
    pub fn risen(&mut self, i: usize) {
        let c = &mut self.cells[i];
        if let Some(s) = &mut c.soil {
            s.since.get_or_insert(-9.);
            (c.top, c.tile) = (s.goal, Tile::Floor);
        }
    }
    /// A pedra `k` está deitada: vira passarela, um bloco acima do chão. Devolve as
    /// casas em que ela caiu.
    pub fn lay_down(&mut self, k: usize) -> Vec<usize> {
        let Lean { base, lie, .. } = self.leans[k];
        let mut level = 0.;
        for i in self.within(base) {
            level = self.cells[i].top;
            self.cells[i].tile = Tile::Floor;
        }
        let under: Vec<usize> = self.within(lie).collect();
        for &i in &under {
            (self.cells[i].tile, self.cells[i].top) = (Tile::Floor, level + CELL);
        }
        self.leans[k].since.get_or_insert(-9.);
        self.changed();
        under
    }
    pub fn burning(&self) -> bool {
        self.live.iter().any(|&i| self.cells[i].fire > 0.)
    }
    /// Fogo passa para os vizinhos na metade da queima.
    pub fn burn(&mut self, i: usize) {
        self.cells[i].fire = 1.35;
        self.cells[i].spread = false;
        self.wake(i);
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
            // A ponte desce fileira a fileira. Só interessam as que baixaram agora.
            let row = |since: f32| end - (since * 10.).floor() as i32;
            let (first, last) = (row(self.time - t).max(0), row(prev - t).min(self.h - 1));
            let raised = (first..=last).any(|j| {
                let delay = (end - j) as f32 * 0.1;
                prev - t <= delay
                    && self.time - t > delay
                    && (0..self.w).any(|i| self.cells[(j * self.w + i) as usize].tile == Tile::Span)
            });
            if raised {
                self.version += 1;
            }
        }
        let (mut lit, mut gone) = (vec![], vec![]);
        self.grown.clear();
        let mut live = std::mem::take(&mut self.live);
        for &i in &live {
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
            if let Some(s) = c.soil.filter(|_| c.tile == Tile::Loose)
                && let Some(since) = s.since.filter(|t| self.time >= *t)
            {
                let k = ((self.time - since) / HEAVE).min(1.);
                c.top = s.low + (s.goal - s.low) * k * k * (3. - 2. * k);
                if k >= 1. {
                    (c.top, c.tile) = (s.goal, Tile::Floor);
                }
                self.grown.push(i);
                self.version += 1;
            }
        }
        live.retain(|&i| self.cells[i].restless());
        self.live = live;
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
