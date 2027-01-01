//! Onde fica cada parte da mesa nesta janela. No monitor cabe tudo, em letra miúda. Na
//! tela de mão cada coisa cresce até o tamanho do dedo, e sai o que não faz falta.
use super::bench::SIZE;
use bevy::prelude::*;

/// Lado e altura de uma peça da estante, no tamanho do monitor.
pub const TILE: Vec2 = Vec2::new(66., 72.);
/// Altura da barra do topo na tela de mão.
pub const BAR: f32 = 104.;
/// O pé da coluna da direita, onde ficam os botões redondos.
pub const FEET: f32 = 172.;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub size: Vec2,
    /// É a tela de mão?
    pub big: bool,
    /// Margem dos lados. No celular comprido, foge do furo da câmera.
    pub edge: f32,
    /// Onde a estante começa, quantas peças por fileira, quanto elas crescem, a folga
    /// entre elas e a altura do nome de cada família.
    pub shelf: f32,
    pub cols: usize,
    pub tile: f32,
    pub gap: Vec2,
    pub title: f32,
    /// O lugar da bancada e do livro, e quanto eles crescem.
    pub middle: Rect,
    pub z: f32,
    /// O pé do meio que fica livre para a frase da vez.
    pub foot: f32,
    pub right: Rect,
}

impl Floor {
    /// `groups` diz quantas peças tem cada família da estante.
    pub fn new(size: Vec2, big: bool, groups: &[usize]) -> Self {
        let (w, h) = (size.x, size.y);
        if !big {
            let y = 74. + (h - 720.) / 2.;
            return Self {
                size,
                big,
                edge: 24.,
                shelf: y - 1.,
                cols: 4,
                tile: 1.,
                gap: Vec2::new(5.5, 6.),
                title: 20.,
                middle: Rect::new(316., y, w - 428., y + SIZE.y),
                z: 1.,
                foot: 0.,
                right: Rect::new(w - 416., y, w - 24., y + 536.),
            };
        }
        let edge = if w > h * 2. { 70. } else { 24. };
        let (gap, title) = (Vec2::splat(10.), 32.);
        let shelf = BAR + 14.;
        let grown = |cols: usize| {
            let rows: usize = groups.iter().map(|n| n.div_ceil(cols)).sum();
            let free = h - shelf - 10. - title * groups.len() as f32;
            ((free / rows.max(1) as f32 - gap.y) / TILE.y).min(1.75)
        };
        let cols = if grown(2) >= 1.55 { 2 } else { 3 };
        let wide = if w < 1440. { 330. } else { 374. };
        let right = Rect::new(w - edge - wide, BAR, w - edge, h);
        // Três peças grandes por fileira não podem espremer a bancada.
        let rest = right.min.x - 24. - SIZE.x * 0.97 - edge - 14.;
        let most = (rest / cols as f32 - gap.x) / TILE.x;
        let tile = grown(cols).min(most.max(1.3));
        let left = edge + cols as f32 * (TILE.x * tile + gap.x) + 14.;
        let middle = Rect::new(left, BAR, right.min.x - 24., h);
        let foot = 62.;
        let room = (middle.size() - Vec2::Y * foot) / SIZE;
        Self {
            size,
            big,
            edge,
            shelf,
            cols,
            tile,
            gap,
            title,
            middle,
            z: room.min_element().min(1.8),
            foot,
            right,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::{Tab, sizes, stock},
        *,
    };
    use crate::game::prologue::kit::{Kit, Level};

    #[test]
    fn everything_fits_on_every_screen() {
        // Como a estante cresce ao longo do prólogo, na Oficina e no Grimório.
        let shelves: Vec<Vec<usize>> = (0..8)
            .flat_map(|area| {
                let kit = Kit::arriving(area, Level::Normal);
                [Tab::Shop, Tab::Book].map(|tab| sizes(&stock(&kit, tab)))
            })
            .collect();
        for (w, h) in [
            (1280., 720.),
            (1600., 720.),
            (1560., 720.),
            (1707., 720.),
            (1280., 800.),
            (1280., 960.),
        ] {
            for groups in &shelves {
                let f = Floor::new(Vec2::new(w, h), true, groups);
                let at = format!("{w}×{h} com {groups:?}: {f:?}");
                assert!(f.tile >= 1.3, "peça pequena em {at}");
                assert!(f.z >= 0.95, "bancada pequena em {at}");
                let rows: usize = groups.iter().map(|n| n.div_ceil(f.cols)).sum();
                let tall = rows as f32 * (TILE.y * f.tile + f.gap.y);
                assert!(
                    f.shelf + tall + f.title * groups.len() as f32 <= h,
                    "a estante passa do pé em {at}"
                );
                assert!(f.right.max.x <= w && f.middle.max.x < f.right.min.x, "{at}");
            }
        }
        // No monitor de 16:9 nada mudou de lugar.
        let f = Floor::new(Vec2::new(1280., 720.), false, &[4]);
        assert_eq!(f.middle, Rect::new(316., 74., 852., 552.));
        assert_eq!(f.right, Rect::new(864., 74., 1256., 610.));
    }
}
