//! Para onde vai o cursor da mesa quando se aponta um lado da tela. Só contas: quem
//! chama diz onde está cada coisa.
use super::book::center;
use crate::game::{
    prologue::kit::RINGS,
    rules::spell::{FOCUS, Hex, around, ring},
};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_4;

/// O quanto um lugar se mostra.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Veil {
    Clear,
    /// Peça cercada de peças: não aparece de lado nenhum. O cursor passa por ela como se
    /// desse para ver, ou nunca chegaria lá.
    Shut,
    /// De costas para a câmera ou atrás de outra peça. Girando, aparece.
    Hidden,
}

/// Um lugar onde o cursor pode parar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop<T> {
    pub what: T,
    pub at: Vec2,
    pub veil: Veil,
}

/// A alavanca vira um de oito lados, com para baixo positivo. Enquanto ela não volta
/// ao meio, só um desvio grande muda de lado: o polegar nunca anda reto.
pub fn lean(stick: Vec2, was: IVec2) -> IVec2 {
    let need = if was == IVec2::ZERO { 0.6 } else { 0.4 };
    if stick.length() < need {
        return IVec2::ZERO;
    }
    let way = Vec2::new(stick.x, -stick.y).normalize();
    if was != IVec2::ZERO && way.dot(was.as_vec2().normalize()) > 0.8 {
        return was;
    }
    let turn = (way.to_angle() / FRAC_PI_4).round() * FRAC_PI_4;
    Vec2::from_angle(turn).round().as_ivec2()
}

/// O vizinho daquele lado: o mais perto, e fugir da direção conta como distância. O
/// escondido só entra quando não há nenhum à vista para lá.
pub fn toward<T>(from: Vec2, dir: Vec2, all: &[Stop<T>]) -> Option<usize> {
    let dir = dir.normalize_or_zero();
    let best = |hidden: bool| {
        let near = |(i, s): (usize, &Stop<T>)| {
            let by = s.at - from;
            let (along, aside) = (by.dot(dir), by.perp_dot(dir).abs());
            // Uns 60 graus para cada lado. Mais que isso já é outra direção.
            ((s.veil == Veil::Hidden) == hidden && along > 1. && aside < along * 1.75)
                .then_some((along + aside * 2., i))
        };
        let all = all.iter().enumerate().filter_map(near);
        all.min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
    };
    best(false).or_else(|| best(true))
}

/// Por onde começar: o que está à vista mais perto do meio.
pub fn central<T>(middle: Vec2, all: &[Stop<T>]) -> Option<usize> {
    let far = |s: &Stop<T>| (s.veil, s.at.distance(middle));
    (0..all.len()).min_by(|&a, &b| {
        let (a, b) = (far(&all[a]), far(&all[b]));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    })
}

/// Anda pela paleta, que tem fileiras de tamanhos diferentes. `lane` é a coluna de
/// quem desce: passar por uma fileira curta não a perde.
pub fn shelf(all: &[Vec2], now: usize, by: IVec2, lane: &mut f32) -> usize {
    let here = all[now];
    let by = by.as_vec2();
    let pick = |far: &dyn Fn(Vec2) -> Option<(f32, f32)>| {
        let all = all
            .iter()
            .enumerate()
            .filter_map(|(i, p)| Some((far(*p)?, i)));
        all.min_by(|(a, _), (b, _)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
            .map(|x| x.1)
    };
    if by.x != 0. {
        let next = pick(&|p| {
            let gap = (p.x - here.x) * by.x;
            (gap > 1. && (p.y - here.y).abs() < 1.).then_some((gap, 0.))
        });
        let next = next.unwrap_or(now);
        *lane = all[next].x;
        return next;
    }
    let lane = *lane;
    let next = pick(&|p| {
        let gap = (p.y - here.y) * by.y;
        (gap > 1.).then_some((gap, (p.x - lane).abs()))
    });
    next.unwrap_or(now)
}

/// A casa do livro para aquele lado. Reto para cima ou para baixo cai entre duas, e vai
/// para a que existe. A do meio é da Mine: passa por cima dela.
pub fn hex(from: Option<Hex>, by: IVec2) -> Option<Hex> {
    let here = from.unwrap_or(FOCUS);
    let dir = by.as_vec2().normalize_or_zero();
    let off = |k: Hex| (center(k) - center(here)).normalize().dot(dir);
    let mut ways: Vec<Hex> = around(here)
        .into_iter()
        .filter(|k| off(*k) > 0.77)
        .collect();
    ways.sort_by(|a, b| off(*b).total_cmp(&off(*a)));
    let open = |k: &Hex| *k != FOCUS && ring(*k) <= RINGS;
    let over = |k: &Hex| (*k == FOCUS).then_some((-here.0, -here.1));
    ways.iter()
        .copied()
        .find(open)
        .or_else(|| ways.iter().find_map(over).filter(open))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::rules::spell::hexes;

    /// Os oito lados, na ordem do relógio a partir da direita.
    fn sides() -> [IVec2; 8] {
        [0, 1, 2, 3, 4, 5, 6, 7].map(|i| Vec2::from_angle(i as f32 * FRAC_PI_4).round().as_ivec2())
    }
    fn stop(x: f32, y: f32, hidden: bool) -> Stop<()> {
        Stop {
            what: (),
            at: Vec2::new(x, y),
            veil: if hidden { Veil::Hidden } else { Veil::Clear },
        }
    }

    #[test]
    fn the_stick_has_eight_sides_and_does_not_shake() {
        for way in sides() {
            let stick = Vec2::new(way.x as f32, -way.y as f32).normalize();
            assert_eq!(lean(stick, IVec2::ZERO), way);
        }
        assert_eq!(lean(Vec2::X * 0.5, IVec2::ZERO), IVec2::ZERO);
        // Já inclinada, afrouxar um pouco ou entortar um pouco não muda nada.
        assert_eq!(lean(Vec2::X * 0.5, IVec2::X), IVec2::X);
        assert_eq!(lean(Vec2::from_angle(0.6), IVec2::X), IVec2::X);
        assert_eq!(lean(Vec2::from_angle(0.8), IVec2::X), IVec2::new(1, -1));
        assert_eq!(lean(Vec2::X * 0.3, IVec2::X), IVec2::ZERO);
    }

    #[test]
    fn on_a_grid_every_step_can_be_undone() {
        let all: Vec<_> = (0..12)
            .map(|i| stop((i % 4) as f32 * 40., (i / 4) as f32 * 40., false))
            .collect();
        for (i, s) in all.iter().enumerate() {
            for way in sides() {
                let to = IVec2::new(i as i32 % 4, i as i32 / 4) + way;
                let there = (0..4).contains(&to.x) && (0..3).contains(&to.y);
                let next = toward(s.at, way.as_vec2(), &all);
                if there {
                    assert_eq!(next, Some((to.y * 4 + to.x) as usize), "{i} para {way}");
                    assert_eq!(toward(all[next.unwrap()].at, -way.as_vec2(), &all), Some(i));
                } else if way.x == 0 || way.y == 0 {
                    assert_eq!(next, None, "não há nada depois da borda");
                }
            }
        }
    }

    #[test]
    fn hidden_faces_are_the_last_resort() {
        let here = Vec2::ZERO;
        let mut all = vec![stop(30., 0., true), stop(90., 10., false)];
        assert_eq!(toward(here, Vec2::X, &all), Some(1), "a que se vê ganha");
        assert_eq!(central(here, &all), Some(1));
        all.pop();
        assert_eq!(toward(here, Vec2::X, &all), Some(0), "só há a escondida");
        assert_eq!(toward(here, Vec2::NEG_X, &all), None);
        assert_eq!(toward(here, Vec2::Y, &all), None, "está para o lado");
        assert_eq!(toward::<()>(here, Vec2::X, &[]), None);
        assert_eq!(central::<()>(here, &[]), None);
    }

    #[test]
    fn the_shelf_walks_by_rows_and_keeps_the_column() {
        // Uma peça, três peças, uma, e quatro com a segunda fileira de uma família.
        let rows = [(0., 1), (100., 3), (200., 1), (300., 4), (378., 2)];
        let all: Vec<Vec2> = rows
            .iter()
            .flat_map(|&(y, n)| (0..n).map(move |i| Vec2::new(i as f32 * 71.5, y)))
            .collect();
        let mut lane = 0.;
        let mut now = 0;
        let mut go = |by: IVec2| {
            now = shelf(&all, now, by, &mut lane);
            now
        };
        let (left, right, up, down) = (IVec2::NEG_X, IVec2::X, IVec2::NEG_Y, IVec2::Y);
        assert_eq!([go(right), go(down), go(right), go(right)], [0, 1, 2, 3]);
        assert_eq!(go(right), 3, "acaba a fileira, fica");
        assert_eq!([go(down), go(down), go(down)], [4, 7, 10]);
        assert_eq!([go(up), go(up), go(up)], [7, 4, 3], "a coluna volta");
        assert_eq!([go(left), go(up), go(up)], [2, 0, 0]);
    }

    #[test]
    fn hexes_follow_the_screen() {
        let ring: Vec<Hex> = hexes(RINGS).into_iter().filter(|k| *k != FOCUS).collect();
        for &k in &ring {
            for way in sides() {
                let Some(to) = hex(Some(k), way) else {
                    continue;
                };
                assert!(ring.contains(&to), "{k:?} para {way} saiu do círculo");
                let by = (center(to) - center(k))
                    .normalize()
                    .dot(way.as_vec2().normalize());
                assert!(by > 0.7, "{k:?} para {way} foi para {to:?}");
                assert_eq!(hex(Some(to), -way), Some(k), "{k:?} para {way} e volta");
            }
        }
        // As diagonais são vizinhas de verdade, e do meio se chega a todas.
        let first: Vec<_> = sides().iter().filter_map(|w| hex(None, *w)).collect();
        assert!(ring.iter().all(|k| first.contains(k)));
        assert_eq!(
            hex(Some((1, 0)), IVec2::NEG_X),
            Some((-1, 0)),
            "por cima da Mine"
        );
        assert_eq!(hex(Some((1, 0)), IVec2::X), None);
        // Para cima vai em zigue-zague pela direita: embaixo, meio, alto.
        assert_eq!(hex(Some((0, 1)), IVec2::NEG_Y), Some((1, 0)));
        assert_eq!(hex(Some((1, 0)), IVec2::NEG_Y), Some((1, -1)));
        assert_eq!(hex(Some((1, -1)), IVec2::NEG_Y), None);
    }
}
