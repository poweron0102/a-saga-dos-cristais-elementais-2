//! Planta do protótipo de relevo: "O canal", a terceira sala do prólogo, com
//! altura. Uma casa mede 1 × 1 e toda altura é múltipla de meia unidade, que é
//! uma laje. Um degrau de até 1 unidade se sobe andando.
use crate::game::visuals::surfaces::noise;
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Grass,
    Dirt,
    Cobble,
    Stone,
    Stair,
    Mosaic,
    Brick,
    Rock,
    /// Fundo do canal. Tem água por cima.
    Bed,
    /// Gelo frágil: 1 Água e 1 Ar. Quebra sob veículo.
    Ice,
    /// Gelo duro: 2 Água e 2 Ar.
    HardIce,
}

#[derive(Clone, Copy)]
pub struct Cell {
    pub top: f32,
    pub kind: Kind,
    /// Fora da área de jogo: só paisagem.
    pub wild: bool,
}

/// Primeira casa e casa depois da última, incluindo a paisagem.
pub const LO: IVec2 = IVec2::new(-18, -16);
pub const HI: IVec2 = IVec2::new(64, 74);
/// Superfície da água no canal e no riacho de cima.
pub const POOL: f32 = -0.66;
pub const SPRING: f32 = 5.6;
pub const VALLEY: f32 = -11.;
/// Degrau máximo que se sobe andando, e a queda que ainda não machuca.
pub const STEP: f32 = 1.;
const DROP: f32 = 3.;

#[derive(Resource, Clone)]
pub struct Land {
    cells: Vec<Cell>,
    /// Tabuleiros acima do chão, como a ponte. Dá para andar em cima e embaixo.
    pub decks: HashMap<IVec2, f32>,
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

/// Interpola uma tabela de (z, valor).
fn along(table: &[(f32, f32)], z: f32) -> f32 {
    let i = table
        .iter()
        .position(|(k, _)| *k > z)
        .unwrap_or(table.len());
    if i == 0 {
        return table[0].1;
    }
    let Some(&(kb, b)) = table.get(i) else {
        return table[table.len() - 1].1;
    };
    let (ka, a) = table[i - 1];
    a + (b - a) * (z - ka) / (kb - ka)
}

fn snap(h: f32, step: f32) -> f32 {
    (h / step).round() * step
}

const WEST: &[(f32, f32)] = &[
    (3., 19.),
    (9., 17.),
    (11., 9.),
    (22., 8.),
    (30., 8.),
    (36., 8.),
    (42., 9.),
    (46., 14.),
    (50., 18.),
    (58., 19.),
];
const EAST: &[(f32, f32)] = &[
    (3., 33.),
    (9., 34.),
    (12., 38.),
    (20., 38.),
    (26., 36.),
    (30., 39.),
    (36., 38.),
    (42., 36.),
    (47., 31.),
    (58., 30.),
];

/// Nível do chão principal em cada faixa, do portão ao pátio de entrada.
/// As faixas estreitas são barrancos de 1 bloco, que se sobem andando.
fn floor(z: f32) -> f32 {
    match z {
        z if z < 9. => 5.,
        z if z < 10.2 => 4.,
        z if z < 23. => 3.,
        z if z < 24.2 => 2.,
        z if z < 25.6 => 1.,
        // Da entrada ao rio também se sobe. Degrau que desce para longe da
        // câmera some, porque a face dele fica virada para o outro lado.
        z if z < 38.2 => 0.,
        z if z < 41.6 => -0.5,
        z if z < 45.4 => -1.,
        z if z < 46.4 => -1.5,
        z if z < 47.4 => -2.,
        _ => -2.5,
    }
}

impl Land {
    fn index(c: IVec2) -> Option<usize> {
        (c.cmpge(LO).all() && c.cmplt(HI).all())
            .then(|| ((c.x - LO.x) + (c.y - LO.y) * (HI.x - LO.x)) as usize)
    }

    pub fn cell(p: Vec2) -> IVec2 {
        p.floor().as_ivec2()
    }

    pub fn get(&self, c: IVec2) -> Option<Cell> {
        Self::index(c).map(|i| self.cells[i])
    }

    pub fn top(&self, p: Vec2) -> f32 {
        self.get(Self::cell(p)).map_or(VALLEY, |c| c.top)
    }

    pub fn cells(&self) -> impl Iterator<Item = (IVec2, Cell)> + '_ {
        let w = HI.x - LO.x;
        self.cells
            .iter()
            .enumerate()
            .map(move |(i, c)| (LO + IVec2::new(i as i32 % w, i as i32 / w), *c))
    }

    /// Chão em que cabe quem está em `p` com os pés em `y`. Sobe até um bloco e
    /// desce até três. Escolhe entre o tabuleiro e o que passa por baixo dele.
    pub fn stand(&self, p: Vec2, y: f32) -> Option<f32> {
        let c = Self::cell(p);
        let cell = self.get(c)?;
        let ground = (cell.kind != Kind::Bed && !cell.wild).then_some(cell.top);
        [ground, self.decks.get(&c).copied()]
            .into_iter()
            .flatten()
            .filter(|h| *h <= y + STEP + 0.05 && *h >= y - DROP)
            .max_by(f32::total_cmp)
    }

    /// Há um tabuleiro logo acima deste ponto?
    pub fn roofed(&self, at: Vec3) -> bool {
        self.decks
            .get(&Self::cell(at.xz()))
            .is_some_and(|h| *h > at.y + 0.4)
    }

    fn fill(&mut self, x: std::ops::Range<i32>, z: std::ops::Range<i32>, top: f32, kind: Kind) {
        for j in z {
            for i in x.clone() {
                if let Some(k) = Self::index(IVec2::new(i, j)) {
                    self.cells[k] = Cell {
                        top,
                        kind,
                        wild: false,
                    };
                }
            }
        }
    }

    /// Escada de lajes. `from` é a altura do primeiro degrau, ao norte.
    fn stairs(&mut self, x: std::ops::Range<i32>, z: std::ops::Range<i32>, from: f32, by: f32) {
        for (n, j) in z.enumerate() {
            self.fill(x.clone(), j..j + 1, from + by * n as f32, Kind::Stair);
        }
    }

    /// Mureta quebrada: cada casa perde um pouco da altura.
    fn ruin(&mut self, x: std::ops::Range<i32>, z: std::ops::Range<i32>, top: f32, wear: f32) {
        for j in z {
            for i in x.clone() {
                let p = Vec2::new(i as f32, j as f32);
                let base = self.top(p + 0.5);
                let bite = drift(p, 2.3, 9) * wear + (noise(i, j) % 3) as f32 * 0.25;
                let h = snap(top - bite, 0.5);
                if h > base + 0.4 {
                    self.fill(i..i + 1, j..j + 1, h, Kind::Brick);
                }
            }
        }
    }

    /// `flat` refaz o mesmo mapa com as regras de hoje: todo chão em zero, e
    /// altura só no que não se anda.
    pub fn sculpt(flat: bool) -> Self {
        let mut land = Self {
            cells: Vec::with_capacity(((HI - LO).x * (HI - LO).y) as usize),
            decks: HashMap::new(),
        };
        for j in LO.y..HI.y {
            for i in LO.x..HI.x {
                land.cells.push(wild_or_floor(IVec2::new(i, j), flat));
            }
        }
        land.canal(flat);
        if flat {
            land.landmarks_flat();
        } else {
            land.landmarks();
        }
        land
    }

    fn canal(&mut self, flat: bool) {
        self.fill(8..40, 30..35, -2., Kind::Bed);
        // As margens comem o canal aqui e ali.
        for i in 8..40 {
            for (j, salt) in [(29, 3), (35, 4)] {
                if drift(Vec2::new(i as f32, 0.), 3.1, salt) > 0.62 && !(16..28).contains(&i) {
                    self.fill(i..i + 1, j..j + 1, -2., Kind::Bed);
                }
            }
        }
        // Travessia congelada, como se a Mine já tivesse lançado o sopro frio.
        for j in 30..35 {
            for i in 22..26 {
                if (i, j) != (25, 30) && (i, j) != (22, 34) {
                    self.fill(i..i + 1, j..j + 1, -0.5, Kind::Ice);
                }
            }
        }
        // Ao lado, o gelo duro, por onde um carro passaria.
        self.fill(17..20, 30..35, -0.5, Kind::HardIce);
        // Ilhota do cristal de água.
        let rise = if flat { 0. } else { 0.5 };
        self.fill(30..34, 31..34, 0., Kind::Grass);
        self.fill(31..33, 31..33, rise, Kind::Grass);
        self.fill(33..34, 33..34, -2., Kind::Bed);
        if !flat {
            // Riacho de cima, até a boca da cachoeira.
            for i in LO.x..8 {
                self.fill(i..i + 1, 31..34, 4.6, Kind::Bed);
                for j in [30, 34] {
                    let h = snap(6. + drift(Vec2::new(i as f32, j as f32), 3., 5), 0.5);
                    self.fill(i..i + 1, j..j + 1, h, Kind::Rock);
                }
            }
        }
    }

    fn landmarks_flat(&mut self) {
        self.fill(20..28, 10..23, 0., Kind::Stone);
        self.fill(21..27, 23..30, 0., Kind::Cobble);
        self.fill(21..27, 44..58, 0., Kind::Cobble);
        self.ruin(8..15, 11..23, 2.5, 0.5);
        self.ruin(8..14, 36..42, 2.5, 0.5);
        self.ruin(33..37, 11..15, 2.5, 0.5);
        self.fill(19..34, 0..3, 4., Kind::Brick);
    }

    fn landmarks(&mut self) {
        use Kind::*;
        // Terraço do portão, encostado numa muralha com contrafortes.
        self.fill(20..33, 3..9, 5., Stone);
        self.fill(17..36, -3..3, 11., Brick);
        for x in [15, 34] {
            self.fill(x..x + 3, 1..5, 13., Brick);
        }
        self.ruin(18..20, 3..9, 8., 2.);
        self.stairs(23..30, 9..12, 4.5, -0.5);
        for x in [22, 30] {
            self.fill(x..x + 1, 9..11, 5.5, Brick);
            self.fill(x..x + 1, 11..12, 4.5, Brick);
        }

        // Praça com a arena rebaixada meia laje, para o olho achar o centro.
        self.fill(17..34, 12..23, 3., Stone);
        for j in 12..23 {
            for i in 17..34 {
                let d = Vec2::new(i as f32 - 25., j as f32 - 17.).length();
                if d < 4.6 {
                    let kind = if d > 3.6 { Stair } else { Mosaic };
                    self.fill(i..i + 1, j..j + 1, 2.5, kind);
                }
                // Lajes soltas e grama que voltou a crescer.
                let n = noise(i * 3, j * 5) % 100;
                if d > 5.2 && n < 9 {
                    self.fill(i..i + 1, j..j + 1, 3.5, Stone);
                }
                if d > 5.2 && drift(Vec2::new(i as f32, j as f32), 3.4, 6) > 0.66 {
                    self.fill(i..i + 1, j..j + 1, 3., Grass);
                }
            }
        }
        // Mureta partida: ela esconde a escada da mina, mas não a luta.
        self.ruin(17..18, 12..22, 6., 2.5);

        // Torres dos lançadores: uma de pedra e um barranco natural.
        self.fill(33..37, 11..15, 6., Brick);
        self.fill(34..36, 12..14, 5.5, Stone);
        self.fill(33..34, 13..14, 5.5, Stone);
        self.stairs(32..33, 13..17, 5., -0.5);
        self.fill(34..38, 16..21, 4., Grass);
        self.fill(35..38, 17..21, 5., Grass);

        // Mirante de oeste: dois blocos para subir, e dele sai a ponte.
        self.fill(8..15, 11..24, 5., Grass);
        self.fill(15..17, 13..17, 4., Rock);
        self.fill(14..15, 18..22, 4., Grass);
        self.fill(12..14, 14..24, 5., Cobble);
        self.fill(9..12, 15..18, 5., Cobble);
        self.ruin(8..9, 11..22, 8., 1.8);
        // Vão da porta de bobina, com o paredão logo atrás.
        self.fill(6..8, 13..20, 9., Brick);
        self.fill(8..9, 15..18, 5., Cobble);
        // Escada larga da praça para a margem.
        self.stairs(21..27, 23..28, 2.5, -0.5);
        for x in [20, 27] {
            self.stairs(x..x + 1, 22..28, 4., -0.5);
            self.fill(x..x + 1, 22..23, 4.5, Brick);
        }
        self.fill(21..27, 28..30, 0., Cobble);

        // Mirante do sul, só alcançado pela ponte. Dele se pula para a clareira.
        self.fill(8..15, 37..42, 5., Grass);
        self.fill(15..17, 38..41, 3., Rock);
        self.fill(17..18, 39..41, 2., Grass);
        self.fill(12..16, 42..44, 2., Rock);
        self.fill(16..18, 41..43, 2., Grass);
        for j in 24..37 {
            for i in 12..14 {
                self.decks.insert(IVec2::new(i, j), 5.);
            }
        }

        // Clareira: montes de meia laje e de um bloco nas beiradas.
        for j in 36..46 {
            for i in 9..38 {
                let p = Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
                let c = IVec2::new(i, j);
                let Some(old) = self
                    .get(c)
                    .filter(|k| !k.wild && k.top <= 1. && k.kind != Bed)
                else {
                    continue;
                };
                let rim = (along(EAST, p.y) - p.x).min(p.x - along(WEST, p.y));
                let n = drift(p, 4.2, 7) + (4. - rim).max(0.) * 0.14;
                let h: f32 = if n > 0.98 {
                    1.
                } else if n > 0.6 {
                    0.5
                } else {
                    0.
                };
                let loose = noise(i * 11, j * 7) % 100 < 5;
                let h = if (21..28).contains(&i) { 0. } else { h };
                let h = if loose { h.max(0.5) } else { h };
                if h > 0. {
                    self.fill(i..i + 1, j..j + 1, old.top + h, old.kind);
                }
            }
        }
        // Barranco do pátio de entrada e a escada de lajes no meio.
        self.stairs(21..27, 45..48, -1.5, -0.5);
        self.fill(19..30, 48..58, -2.5, Stone);
        self.fill(22..26, 48..58, -2.5, Cobble);
        self.ruin(18..19, 48..56, 1.5, 2.);
        self.fill(20..21, 45..49, -0.5, Brick);
        self.fill(27..28, 45..49, -0.5, Brick);
    }
}

/// Chão da faixa ou paisagem: morro a oeste e ao norte, vale a leste e ao sul.
/// O alto fica sempre do lado oposto ao da câmera, para nunca tapar a dupla.
fn wild_or_floor(c: IVec2, flat: bool) -> Cell {
    let p = c.as_vec2() + 0.5;
    let level = |z: f32| if flat { 0. } else { floor(z) };
    let bend = (drift(Vec2::new(p.x, 0.), 3.4, 1) - 0.5) * 2.2;
    let zz = p.y + bend;
    let patch = drift(p, 4., 8);
    // Dentro da clareira a borda das lajes também serpenteia.
    let here = level(zz + if p.y > 36. { (patch - 0.5) * 3.4 } else { 0. });
    let rough = drift(p, 5.5, 2) * 0.65 + drift(p, 2.1, 3) * 0.35;
    let jag = (drift(Vec2::new(0., p.y), 2.4, 4) - 0.5) * 2.4;
    let west = along(WEST, p.y) + jag - p.x;
    let north = 3. - p.y;
    let east = p.x - along(EAST, p.y) - jag;
    let south = p.y - 57.5;
    if west.max(east).max(north).max(south) <= 0. {
        let trail = (p.x - 24.5 - bend * 0.5).abs();
        let kind =
            if trail < 1.8 + patch * 1.6 + (noise(c.x, c.y) % 7) as f32 * 0.16 || patch > 0.78 {
                Kind::Dirt
            } else {
                Kind::Grass
            };
        return Cell {
            top: here,
            kind,
            wild: false,
        };
    }
    let (top, kind) = if (west > 0. || north > 0.) && p.x < 38. + jag {
        let d = west.max(north);
        let reach = if flat { 1.2 } else { 1.6 + d * 0.75 };
        let h = here + (reach + rough * 4.2).min(8.5 + rough * 3.);
        let kind = if rough > 0.62 {
            Kind::Rock
        } else {
            Kind::Grass
        };
        (h, kind)
    } else {
        let d = east.max(south).max(0.5);
        let shelf = if d < 2. + rough * 2. { 0.4 } else { 1.9 };
        let deep = VALLEY + rough * 3.;
        let h = (here - 0.6 - d * shelf - rough * 1.5).max(deep);
        let kind = if h > deep + 0.5 && rough < 0.45 {
            Kind::Rock
        } else {
            Kind::Grass
        };
        (h, kind)
    };
    Cell {
        top: snap(top, if west > 0. && west < 3. { 0.5 } else { 1. }),
        kind,
        wild: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Anda casa a casa com a regra de degrau e devolve onde chegou.
    fn walk(land: &Land, from: Vec2) -> HashMap<(IVec2, i32), f32> {
        let y = land.top(from);
        let mut seen = HashMap::from([((Land::cell(from), (y * 2.) as i32), y)]);
        let mut open = vec![(Land::cell(from), y)];
        while let Some((c, y)) = open.pop() {
            for d in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                let next = c + d;
                if let Some(h) = land.stand(next.as_vec2() + 0.5, y)
                    && seen.insert((next, (h * 2.) as i32), h).is_none()
                {
                    open.push((next, h));
                }
            }
        }
        seen
    }

    #[test]
    fn steps_lead_from_the_courtyard_to_the_gate_and_the_lookouts() {
        let land = Land::sculpt(false);
        let seen = walk(&land, Vec2::new(24.5, 54.5));
        let at = |x: i32, z: i32, h: f32| seen.contains_key(&(IVec2::new(x, z), (h * 2.) as i32));
        assert!(at(26, 5, 5.), "portão");
        assert!(at(11, 15, 5.), "mirante de oeste");
        assert!(at(12, 30, 5.), "ponte");
        assert!(at(10, 38, 5.), "mirante do sul");
        assert!(at(35, 13, 5.5), "torre");
    }

    #[test]
    fn the_south_lookout_needs_the_bridge() {
        let mut land = Land::sculpt(false);
        land.decks.clear();
        let seen = walk(&land, Vec2::new(24.5, 54.5));
        assert!(!seen.contains_key(&(IVec2::new(10, 38), 10)));
    }

    #[test]
    fn heights_are_whole_slabs() {
        for (c, cell) in Land::sculpt(false).cells() {
            if !cell.wild && cell.kind != Kind::Bed {
                assert_eq!(cell.top * 2., (cell.top * 2.).round(), "{c}");
            }
        }
    }
}
