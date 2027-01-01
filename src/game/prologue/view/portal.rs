//! O portão da Forja Velha, como no último quadro da abertura: a muralha em ruínas, as
//! engrenagens dos dois lados, as tochas nos pilares e as folhas de bronze. Os blocos são
//! os mesmos dos outros muros, e as raízes que tapam a porta, as mesmas do corredor.
//!
//! As medidas daqui partem do meio da porta, na linha da muralha e na altura do pátio: `x`
//! para a direita, `y` para cima e `z` para quem chega. Na planta, a linha da muralha é a
//! fileira 36 da primeira área. O pé dos muros também é da planta, e aparece quando a
//! fachada some para mostrar quem passou para dentro.
use super::Stage;
use crate::game::{
    prologue::{
        rooms,
        sculpt::{drift, snap},
    },
    rules::land::{SCALE, Tile},
    visuals::{
        Look,
        art::{Shape::*, *},
        dungeon,
        scenery::*,
        surfaces::*,
    },
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

/// Altura do pé dos muros, que é da planta.
const FOOT: f32 = 3.5;
/// Onde começa a verga, por cima da porta.
const DOOR: f32 = 5.5;

/// Quanto cada folha corre para dentro da muralha.
const SLIDE: f32 = 2.95;

/// Tudo o que fica acima do pé dos muros.
#[derive(Component, Default)]
pub struct Front {
    /// Quanto já sumiu, de 0 a 1.
    gone: f32,
}

/// Uma folha da porta.
#[derive(Component)]
pub struct Leaf {
    side: f32,
    home: f32,
    /// Quanto já abriu. Vazio enquanto ninguém olhou as raízes.
    open: Option<f32>,
}

// ---------- a muralha ----------
/// O bloco da coluna `x` e da fileira `z`: de que altura a que altura ele vai. A porta tem
/// seis colunas, três de cada lado do zero, e a fileira 0 é a da frente dos pilares.
fn block(x: i32, z: i32) -> Option<(f32, f32)> {
    // Quantas colunas até o meio, igual dos dois lados.
    let from = if x < 0 { -1 - x } else { x };
    let front = if (3..6).contains(&from) { 0 } else { -1 };
    if !(-3..=front).contains(&z) {
        return None;
    }
    // Muro velho: o alto perde meio bloco ou um aqui e ali.
    let worn = |most: f32| snap(drift(Vec2::new(x as f32, z as f32), 1.7, 9) * most, 0.5);
    Some(match from {
        0 => (DOOR, 8.),
        1 | 2 => (DOOR, 7.5 - worn(0.9)),
        // O pilar, com o resto da torre atrás dele.
        3..6 if z >= -1 => (FOOT, 8.5),
        3 | 4 => (FOOT, 10. - worn(1.4)),
        5 => (FOOT, 9. - worn(1.4)),
        // O muro baixo atrás das engrenagens, e o contraforte.
        6..9 => (FOOT, 6.5 - worn(1.8)),
        9 | 10 => (FOOT, 7.5 - worn(0.7)),
        11 => (FOOT, 6.5 - worn(0.7)),
        _ => return None,
    })
}

/// A fachada em blocos, no jeito do terreno: topo, lateral e faixa do alto em `look`.
fn wall(p: &mut Painter, g: At, (face, side, lip): (u32, u32, f32)) {
    for z in -3..=0 {
        for x in -12..12 {
            let Some((foot, top)) = block(x, z) else {
                continue;
            };
            let at = |y: f32| v(x as f32 + 0.5, y, z as f32 + 0.5);
            let tone = 0.93 + (noise(x * 7, z * 13) % 16) as f32 * 0.009;
            let look = (toned(face, tone), toned(side, tone));
            let near = [(0, -1), (1, 0), (0, 1), (-1, 0)].map(|(a, b)| block(x + a, z + b));
            let drop = near.map(|n| (top - n.map_or(foot, |n| n.1)).max(0.));
            p.tower(g, look, at(top), 0.5, drop, lip);
            // Embaixo da verga, a lateral do pilar fica à mostra.
            let open = near.map(|n| n.map_or(0., |n| (n.0 - foot).max(0.)));
            if open.iter().any(|d| *d > 0.) {
                p.tower(g, look, at(DOOR), 0.5, open, 0.);
            }
        }
    }
}

/// Tocha presa no pilar.
fn sconce(p: &mut Painter, g: At, at: Vec3) {
    p.piece(g, Box, IRON, at + v(0., -0.1, 0.05), v(0.3, 0.9, 0.12));
    for y in [-0.36, 0.16] {
        p.piece(g, Box, IRON, at + v(0., y, 0.24), v(0.18, 0.12, 0.36));
    }
    let stick = at + v(0., 0., 0.4);
    p.piece(g, Tube, TIMBER, stick, v(0.2, 1.3, 0.2));
    p.piece(g, Tube, TARNISH, stick - Vec3::Y * 0.6, v(0.28, 0.16, 0.28));
    let cup = stick + Vec3::Y * 0.66;
    p.piece(g, Tube, IRON, cup, v(0.46, 0.26, 0.46));
    p.piece(g, Tube, BRONZE, cup + Vec3::Y * 0.12, v(0.54, 0.1, 0.54));
    let fire = p.nest(g, cup, Quat::IDENTITY, Vec3::splat(0.8));
    dungeon::flames(p, fire, Vec3::Y * 0.1, at.x);
    p.halo(g, 0xff8935, cup + v(0., 0.5, 0.1), 3.);
    p.lamp(g, cup + v(0., 0.6, 0.8), 0xff8935, 420000., 1.);
}

/// A folha da porta, com a grade de bronze e metade de uma roda.
fn leaf(p: &mut Painter, g: At, side: f32) {
    let home = side * 1.42;
    let at = p.node(g, v(home, 0., -1.), Quat::IDENTITY);
    p.commands.entity(at.entity).insert(Leaf {
        side,
        home,
        open: None,
    });
    p.piece(
        at,
        Box,
        0x9a8c80 | PLATE,
        v(0., 3.2, 0.),
        v(2.82, 4.9, 0.24),
    );
    // Moldura, e o montante do meio, onde as duas se encontram.
    for (x, wide) in [(-side * 1.31, 0.22), (side * 1.3, 0.18)] {
        p.piece(
            at,
            Box,
            BRONZE | PLASTER,
            v(x, 3.2, 0.13),
            v(wide, 4.9, 0.12),
        );
    }
    for y in [1., 3.5, 5.5] {
        p.piece(
            at,
            Box,
            TARNISH | PLASTER,
            v(0., y, 0.13),
            v(2.6, 0.18, 0.1),
        );
    }
    // Losangos em cima e, embaixo, meia roda que se completa na outra folha.
    for x in [-0.65, 0.65] {
        for turn in [-FRAC_PI_4, FRAC_PI_4] {
            p.part(
                at,
                Box,
                TARNISH,
                v(x, 4.5, 0.14),
                v(0.1, 1.75, 0.08),
                roll(turn),
            );
        }
    }
    let hub = v(-side * 1.36, 2.24, 0.14);
    for i in 0..9 {
        let a = PI * (i as f32 + 0.5) / 9.;
        let dir = v(side * a.sin(), a.cos(), 0.);
        let turn = Quat::from_rotation_arc(Vec3::Y, dir);
        p.part(at, Box, BRONZE, hub + dir * 1.02, v(0.4, 0.2, 0.1), turn);
        if i % 2 == 0 {
            p.part(at, Box, BRONZE, hub + dir * 1.16, v(0.2, 0.2, 0.1), turn);
            p.part(at, Box, TARNISH, hub + dir * 0.55, v(0.1, 0.9, 0.08), turn);
        }
    }
}

/// O portão inteiro. `at` é o meio da porta, na linha da muralha, e `look`, a cara do bloco.
pub fn front(p: &mut Painter, root: At, at: Vec3, look: (u32, u32, f32)) {
    let g = p.actor(root, at, Quat::IDENTITY);
    p.commands.entity(g.entity).insert(Front::default());
    wall(p, g, look);
    for s in [-1., 1.] {
        // As quatro rodas de cada lado, engrenadas: a maior passa por trás do pilar.
        let (big, low) = (4.7, 3.7);
        gear(p, g, v(s * 6.7, 5.8, 0.5), Quat::IDENTITY, big, s * 0.16);
        gear(
            p,
            g,
            v(s * 8.6, 2.55, 1.),
            Quat::IDENTITY,
            low,
            -s * 0.16 * big / low,
        );
        gear(
            p,
            g,
            v(s * 6.75, 3.35, 0.62),
            Quat::IDENTITY,
            1.9,
            -s * 0.16 * big / 1.9,
        );
        gear(
            p,
            g,
            v(s * 6.7, 1.5, 0.84),
            Quat::IDENTITY,
            1.9,
            s * 0.16 * big / 1.9,
        );
        // O suporte da roda de baixo.
        for (y, wide) in [(0.8, 1.05), (1.5, 0.85), (2.2, 0.66)] {
            p.piece(
                g,
                Box,
                toned(BRONZE, 0.9) | PLASTER,
                v(s * 8.6, y, 1.3),
                v(wide, 0.76, 0.2),
            );
        }
        for (c, d, z) in [(BRONZE, 0.76, 1.34), (TARNISH, 0.34, 1.42)] {
            p.part(
                g,
                Tube,
                c,
                v(s * 8.6, 2.55, z),
                v(d, 0.3, d),
                pitch(FRAC_PI_2),
            );
        }

        sconce(p, g, v(s * 4.5, 3.1, 1.));
        leaf(p, g, s);
    }
}

/// Some com a fachada quando alguém que se vê jogar passou para trás dela.
pub fn part(
    time: Res<Time>,
    stage: Res<Stage>,
    mut all: Query<(&GlobalTransform, &mut Front, &mut Look, &mut Visibility)>,
) {
    /// Segundos para sumir ou voltar.
    const FADE: f32 = 0.35;
    for (at, mut front, mut look, mut seen) in &mut all {
        let inside = {
            let g = stage.game();
            let line = (at.translation().z + 0.8) / SCALE;
            (0..2).any(|i| (g.coop || g.who == i) && g.world.heroes[i].at.y < line)
        };
        let goal = f32::from(inside);
        if front.gone == goal {
            continue;
        }
        let step = time.delta_secs() / FADE;
        front.gone += (goal - front.gone).clamp(-step, step);
        look.fade = front.gone;
        seen.set_if_neq(if front.gone >= 1. {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Sem raiz na boca do portão, as folhas correm para dentro da muralha.
pub fn slide(time: Res<Time>, stage: Res<Stage>, mut all: Query<(&mut Transform, &mut Leaf)>) {
    /// Segundos para abrir.
    const SECS: f32 = 1.8;
    for (mut place, mut leaf) in &mut all {
        let goal = {
            let land = &stage.game().world.land;
            f32::from(land.count(rooms::mouth(), Tile::Root) == 0)
        };
        // Quem volta a um portão já aberto o encontra aberto.
        let old = leaf.open.unwrap_or(goal);
        let step = time.delta_secs() / SECS;
        let now = old + (goal - old).clamp(-step, step);
        if leaf.open == Some(now) {
            continue;
        }
        leaf.open = Some(now);
        let k = now * now * (3. - 2. * now);
        place.translation.x = leaf.home + leaf.side * SLIDE * k;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::prologue::sculpt::MARGIN;

    /// A fachada pousa no pé dos muros da planta e deixa livre só a porta.
    #[test]
    fn a_fachada_encaixa_na_planta() {
        let map = rooms::map();
        let low = rooms::mouth().low;
        let mut blocks = 0;
        for z in -3..=0 {
            for x in -12..12 {
                // A boca do portão começa na terceira coluna antes do meio, duas fileiras
                // para trás da linha.
                let at = low + IVec2::new(x + 3, z + 2);
                let i = map.land.index(at.x, at.y).unwrap();
                let (tile, top) = (map.land.cells[i].tile, map.scape[i].top);
                let place = at - MARGIN;
                match block(x, z) {
                    Some((DOOR, high)) => {
                        assert!(top < DOOR - 3. && high > DOOR, "verga em {place}");
                        assert_ne!(tile, Tile::Wall, "porta em {place}");
                    }
                    Some((foot, high)) => {
                        assert_eq!((foot, tile), (top, Tile::Wall), "muro em {place}");
                        assert!(high > foot, "muro em {place}");
                        blocks += 1;
                    }
                    None => assert!(top < 1., "falta fachada em {place}"),
                }
            }
        }
        assert_eq!(blocks, 60);
    }
}
