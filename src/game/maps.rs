//! Uma célula ocupa 2 × 2 unidades, com o centro do mapa na origem. A arte, as
//! colisões, a navegação e a implantação usam o mesmo recorte do terreno.
//!
//! O terreno é um recurso mutável: gelo, rochas rachadas e portões mudam as
//! células durante a fase, e a navegação acompanha.
use bevy::prelude::*;
use std::collections::VecDeque;

pub type Plan = &'static [&'static str];

// . água ou abismo, # muralha, t bosque, * cristal, f braseiro
// g relva, s laje, r caminho, = ponte, c caixote
// ~ canal fundo (congela), R rocha rachada, v w x gêiseres (grupos 1 a 3)
// D E portões internos (grupos 1 e 2), e ponto de reforço, @ entrada
// m memória, h casa, 1 a 9 objetos da fase
pub const COURT: Plan = &[
    "tt##frrrf##tt",
    "t#gggrrrgg#t#",
    "tgcrrrrgcf#t.",
    "t#fgs==gg#...",
    ".t#gg==ggt#t.",
    ".#ggsrrssggft",
    "tfgcssssscgg#",
    "tggssrrrssgf#",
    "tggcssrsscg#.",
    ".#fgsrrrggt..",
    "..#tggrgft#..",
    "tt#..===..#tt",
    "t#...===...#t",
    "#.gcfrrrfgtt#",
    "..tgggrggg#t.",
];
pub const VAULT: Plan = &[
    "##**#rrr#**##",
    "#srf#rrr#frs#",
    "*scs.===.scs*",
    ".=...===...=.",
    ".=.#frrrf#.=.",
    "#sssrsssrsss#",
    "*scsrsrsrscs*",
    "#ssrssrssrss#",
    ".*csrsrsrsc*.",
    "..#fssrssf#..",
    "....srrrs....",
    ".*..#===#..*.",
    ".....===.....",
    "..*#frrrf#*..",
    "....#sss#....",
];
pub const FOUNDRY: Plan = &[
    "###f#rrr#f###",
    "#ccssrrr..#*#",
    "#srss==...sc#",
    "fss#.==...ss#",
    "#==..rrr..==#",
    "#rsrssrssrsr#",
    "frcsrsrsrscrf",
    "#rsssrrrsssr#",
    "#rcrssrssrcr#",
    "fssrrrrrrrssf",
    ".#sf#===#fs#.",
    "..=..===..=..",
    ".fr==rrr==rf.",
    ".#c##rsr##c#.",
    ".....###.....",
];
pub const HEART: Plan = &[
    "#*#.#rrr#.#*#",
    "....#rrr#....",
    ".....===.....",
    ".#f..===..f#.",
    ".scsfrrrfscs.",
    ".rssssrssssr.",
    ".rcssrrrsscr.",
    "*rrsrrsrrsrr*",
    ".rcssrrrsscr.",
    ".rssssrssssr.",
    ".sssfrrrfsss.",
    ".#*..===..*#.",
    ".....===.....",
    "....frrrf....",
    "...#sssrs#...",
];

pub fn tutorial(room: u8) -> Plan {
    match room {
        1 => COURT,
        2 => VAULT,
        3 => FOUNDRY,
        _ => HEART,
    }
}

/// Terreno vivo da fase atual.
#[derive(Resource, Clone)]
pub struct Terrain {
    pub room: u8,
    pub size: IVec2,
    tiles: Vec<u8>,
    pub gate: Vec2,
    pub spawn: Vec2,
}

impl Default for Terrain {
    fn default() -> Self {
        Self::new(1, COURT)
    }
}

impl Terrain {
    pub fn new(room: u8, plan: Plan) -> Self {
        let size = IVec2::new(plan[0].len() as i32, plan.len() as i32);
        let mut terrain = Self {
            room,
            size,
            tiles: plan.iter().flat_map(|row| row.bytes()).collect(),
            gate: Vec2::ZERO,
            spawn: Vec2::ZERO,
        };
        debug_assert_eq!(terrain.tiles.len() as i32, size.x * size.y, "fase {room}");
        terrain.gate = terrain.center(IVec2::new(size.x / 2, 0));
        let spawn = terrain.marks(b'@').next();
        terrain.spawn = spawn.unwrap_or(-terrain.gate);
        terrain
    }

    fn index(&self, cell: IVec2) -> Option<usize> {
        (cell.cmpge(IVec2::ZERO).all() && cell.cmplt(self.size).all())
            .then(|| (cell.x + cell.y * self.size.x) as usize)
    }

    pub fn tile(&self, cell: IVec2) -> u8 {
        self.index(cell).map_or(b'.', |i| self.tiles[i])
    }

    pub fn tile_at(&self, p: Vec2) -> u8 {
        self.tile(self.cell(p))
    }

    pub fn set(&mut self, cell: IVec2, tile: u8) {
        if let Some(i) = self.index(cell) {
            self.tiles[i] = tile;
        }
    }

    pub fn center(&self, cell: IVec2) -> Vec2 {
        (cell - self.size / 2).as_vec2() * 2.
    }

    pub fn cell(&self, p: Vec2) -> IVec2 {
        (p * 0.5).round().as_ivec2() + self.size / 2
    }

    pub fn cells(&self) -> impl Iterator<Item = (Vec2, u8)> + '_ {
        self.tiles.iter().enumerate().map(|(i, &tile)| {
            let i = i as i32;
            (
                self.center(IVec2::new(i % self.size.x, i / self.size.x)),
                tile,
            )
        })
    }

    pub fn marks(&self, tile: u8) -> impl Iterator<Item = Vec2> + '_ {
        self.cells()
            .filter(move |(_, t)| *t == tile)
            .map(|(p, _)| p)
    }

    /// Metade do tamanho do mapa, do centro à borda da última célula.
    pub fn half(&self) -> Vec2 {
        self.size.as_vec2()
    }

    fn step(&self, cell: IVec2) -> bool {
        walkable(self.tile(cell))
    }

    pub fn fits(&self, p: Vec2, half: f32) -> bool {
        [
            Vec2::ONE,
            Vec2::NEG_ONE,
            Vec2::new(1., -1.),
            Vec2::new(-1., 1.),
        ]
        .into_iter()
        .all(|corner| self.step(self.cell(p + corner * half)))
    }

    /// Há caminho livre em linha reta?
    pub fn clear(&self, from: Vec2, to: Vec2, half: f32) -> bool {
        let delta = to - from;
        let n = (delta.length() * 2.).ceil().max(1.) as u32;
        (1..=n).all(|i| self.fits(from + delta * (i as f32 / n as f32), half))
    }

    // Persegue em linha reta enquanto couber. Em pontes e curvas, busca o
    // primeiro passo de um caminho por faces para não tentar cortar o abismo.
    pub fn heading(&self, from: Vec2, to: Vec2) -> Vec2 {
        let delta = to - from;
        if self.clear(from, to, 0.36) {
            return delta.normalize_or_zero();
        }
        let start = self.cell(from);
        let goal = self.cell(to);
        let mut seen = vec![false; self.tiles.len()];
        let mut queue = VecDeque::from([(start, start)]);
        while let Some((here, first)) = queue.pop_front() {
            if here == goal {
                return (if first == start {
                    delta
                } else {
                    self.center(first) - from
                })
                .normalize_or_zero();
            }
            for d in [IVec2::NEG_Y, IVec2::X, IVec2::NEG_X, IVec2::Y] {
                let next = here + d;
                if let Some(i) = self.index(next)
                    && !seen[i]
                    && self.step(next)
                {
                    seen[i] = true;
                    queue.push_back((next, if here == start { next } else { first }));
                }
            }
        }
        delta.normalize_or_zero()
    }

    /// Alcança `goal` andando? Usado para escolher reforços e validar fases.
    pub fn reachable(&self, from: Vec2) -> Vec<Vec2> {
        let start = self.cell(from);
        let mut seen = vec![start];
        let mut i = 0;
        while i < seen.len() {
            let here = seen[i];
            i += 1;
            for d in [IVec2::NEG_Y, IVec2::X, IVec2::NEG_X, IVec2::Y] {
                let next = here + d;
                if self.step(next) && !seen.contains(&next) {
                    seen.push(next);
                }
            }
        }
        seen.into_iter().map(|c| self.center(c)).collect()
    }
}

pub fn walkable(tile: u8) -> bool {
    matches!(
        tile,
        b's' | b'r' | b'=' | b'c' | b'g' | b'i' | b'v' | b'w' | b'x' | b'e' | b'@' | b'm'
    ) || object(tile)
}

/// Marca de objeto da fase. Totens e trancas viram obstáculo ao carregar.
pub fn object(tile: u8) -> bool {
    tile.is_ascii_digit() || matches!(tile, b'A' | b'B' | b'C' | b'F')
}

/// Barra a visão e os projéteis. Vãos e canais deixam passar por cima.
pub fn solid(tile: u8) -> bool {
    !walkable(tile) && !matches!(tile, b'.' | b'~' | b'o')
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn walkable_terrain_is_connected_to_the_altar() {
        for (room, plan) in [(1, COURT), (2, VAULT), (3, FOUNDRY), (4, HEART)] {
            let t = Terrain::new(room, plan);
            assert!(t.fits(t.gate, 0.45));
            assert_eq!(t.gate, Vec2::new(0., -14.));
            let visited = t.reachable(Vec2::ZERO);
            for (p, tile) in t.cells() {
                assert_eq!(visited.contains(&p), walkable(tile), "sala {room}, {p}");
            }
        }
    }
}
