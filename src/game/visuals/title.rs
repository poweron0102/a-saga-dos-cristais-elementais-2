//! O cenário do menu principal: um mirante de pedra no alto do vale, com a dupla de frente
//! e a Cidadela acesa lá embaixo. O vale é o mesmo do prólogo e vem de
//! `prologue::view::vista`; aqui ficam o chão, a luz e a câmera.
use super::{
    art::{Shape::*, *},
    dungeon::crystals,
    scene::{Title, sparks},
    scenery::{MOSS, toned, tufts},
    surfaces::{COBBLE, GRASS, Gloss, MOSAIC, Mood, ROCK, SLATE, noise},
    title_cast::{PointerTrack, TitleHero},
};
use crate::game::{
    GameState,
    camera::{ANGLE, MainCamera},
    heroes::HeroId,
    settings::Settings,
    ui::Screen,
};
use bevy::{
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder},
    prelude::*,
};
use std::f32::consts::PI;

/// Onde cada herói fica, e para onde olha. A cidade aparece no vão entre os dois.
pub const HOMES: [(HeroId, Vec3, f32); 2] = [
    (HeroId::Rudeus, Vec3::new(-0.78, 0., 0.1), 0.2),
    (HeroId::Mine, Vec3::new(1.86, 0., 0.1), -0.24),
];

/// O sol do fim da tarde vem da frente, à direita, e a sombra cai para trás.
const TURN: f32 = PI - 0.35;

/// A luz do mirante. A névoa embaixo dele é a mesma do vale.
pub fn light() -> Mood {
    let c = |c: u32, k: f32, a: f32| {
        let [r, g, b, _] = color(c).to_linear().to_f32_array();
        Vec4::new(r * k, g * k, b * k, a)
    };
    Mood {
        sky: c(0xb4b0ec, 0.66, 1.),
        earth: c(0x7a5a8c, 0.7, 1.1),
        sun: c(0xffcf9e, 1.5, TURN),
        abyss: c(0x6d5a9c, 0.75, 0.12),
        level: 0.,
    }
}

/// O que há em cada casa do chão: a cor de cima, a do lado e a altura.
fn cell(x: i32, z: i32) -> Option<(u32, u32, f32)> {
    let seed = noise(x + 40, z + 90);
    let p = Vec2::new(x as f32 + 0.5, z as f32 + 0.5);
    // A beirada de trás é gasta, com uma pedra a mais ou a menos.
    let edge = -2 - i32::from(seed.is_multiple_of(3) && !(-2..3).contains(&x));
    if z < edge {
        return None;
    }
    let r = p.distance(Vec2::new(0.5, 0.6));
    let wall = z == edge && !(-3..=4).contains(&x);
    let (top, side, h) = if wall {
        let h = [0.5, 0.92, 0.66][(seed >> 3) as usize % 3];
        (0xc4d0e2 | SLATE, 0x9aa9c2 | SLATE, h)
    } else if r < 1.9 {
        (0x9ad4e6 | MOSAIC, 0x9fadc4 | SLATE, 0.)
    } else if r < 3.2 {
        (0xd2dcea | SLATE, 0x9fadc4 | SLATE, 0.)
    } else if noise(x.div_euclid(2), z.div_euclid(2) + 7).is_multiple_of(3) {
        (0xd9dfec | COBBLE, 0xa3b0c6 | SLATE, -0.06)
    } else {
        (0x9cc98e | GRASS, 0x9aa6b8 | ROCK, -0.12)
    };
    let k = 0.93 + (seed % 16) as f32 * 0.009;
    Some((toned(top, k), toned(side, k), h))
}

fn terrace(p: &mut Painter, root: At) {
    let height = |x: i32, z: i32| cell(x, z).map(|c| c.2);
    for z in -4..7 {
        for x in -9..8 {
            let Some((face, side, top)) = cell(x, z) else {
                continue;
            };
            let near = [(0, -1), (1, 0), (0, 1), (-1, 0)];
            let drop = near.map(|(a, b)| (top - height(x + a, z + b).unwrap_or(-3.)).max(0.));
            let at = v(x as f32 + 0.5, top, z as f32 + 0.5);
            p.tower(root, (face, side), at, 0.5, drop, 0.);
            let seed = noise(x + 311, z + 97);
            let green = top < -0.1;
            // Na frente o mato fica fora: dali ele taparia os dois.
            if green && z < 3 && !seed.is_multiple_of(3) {
                tufts(p, root, at, seed);
            }
            if top > 0.3 && seed.is_multiple_of(2) {
                let moss = toned(MOSS, 0.8 + (seed % 5) as f32 * 0.06) | super::surfaces::LEAF;
                p.piece(root, Box, moss, at + v(-0.2, 0.03, 0.22), v(0.5, 0.1, 0.44));
            }
        }
    }
    // Uma laje embaixo de tudo: a câmera é baixa, e pelos cantos chanfrados se via o vale.
    // Tem luz própria, que ali embaixo é tudo sombra.
    let slab = v(16.9, 0.3, 8.9);
    p.piece(root, Box, 0x6f6875 | GLOW, v(-0.5, -0.3, 2.5), slab);
}

pub fn title(
    mut p: Painter,
    settings: Res<Settings>,
    mut materials: ResMut<Assets<Gloss>>,
    mut clear: ResMut<ClearColor>,
    mut sun: Single<(&mut Transform, &mut CascadeShadowConfig), With<DirectionalLight>>,
) {
    p.lamps.clear();
    p.art.eye = 0.;
    p.art.tune(&mut materials, Some(light()), &settings);
    clear.0 = color(0x2a2450);
    *sun.0 =
        Transform::from_translation(yaw(TURN) * v(-6., 10., -4.)).looking_at(Vec3::ZERO, Vec3::Y);
    *sun.1 = shadows(24.);
    let entity = p
        .commands
        .spawn((
            DespawnOnExit(GameState::MainMenu),
            Title,
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    let root = p.stage(entity);
    // Primeiro as lâmpadas, para o chão já nascer com a luz delas.
    let lit = |p: &mut Painter, root: At| {
        crystals(p, root, v(3.95, -0.1, -1.5), 0x58cfff, 2);
        p.lamp(root, v(0.5, 2.2, 1.2), 0xffd9b0, 60000., 0.);
        p.lamp(root, v(-2.2, 1.5, -1.), 0xff9a50, 30000., 0.);
    };
    p.scout(lit);
    terrace(&mut p, root);
    lit(&mut p, root);
    for d in [3.86, 6.3] {
        p.ring(
            root,
            if d < 5. { GOLD } else { BRASS },
            v(0.5, 0.012, 0.6),
            d,
        );
    }
    for (id, home, angle) in HOMES {
        p.commands.spawn((
            ChildOf(entity),
            Transform::from_translation(home).with_rotation(yaw(angle)),
            Visibility::default(),
            super::Look {
                lit: v(0.34, 0.28, 0.24),
                ..default()
            },
            TitleHero::new(id, home, angle),
        ));
    }
    let count = 72 * p.settings.particles as i32 / 100;
    let inks = [0xff983c, 0xffc978, 0x8fe8ff, 0xffb0d8];
    sparks(&mut p, entity, count, Vec2::new(6., 4.), &inks);
    p.flush();
}

fn shadows(far: f32) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: 1,
        maximum_distance: far,
        ..default()
    }
    .build()
}

/// Devolve a luz e o giro que o resto do jogo espera.
pub fn leave(
    mut art: ResMut<Art>,
    mut sun: Single<(&mut Transform, &mut CascadeShadowConfig), With<DirectionalLight>>,
) {
    art.eye = ANGLE;
    *sun.0 = Transform::from_xyz(-6., 10., -4.).looking_at(Vec3::ZERO, Vec3::Y);
    *sun.1 = shadows(46.);
}

/// Abertura vertical da câmera, em radianos. É a mesma dos mirantes do prólogo.
const FOV: f32 = 0.48;
/// Quanto a câmera olha para baixo. O horizonte fica no alto da tela.
const TILT: f32 = 0.125;
/// Para onde ela olha: a dupla fica à direita, e o menu à esquerda.
const LOOK: Vec3 = Vec3::new(-1.5, 1.46, 0.);

/// Lugar e lente da câmera do menu.
pub fn camera() -> (Transform, Projection) {
    let away = 5.3 * 0.5 / (FOV * 0.5).tan();
    let turn = pitch(-TILT);
    let at = LOOK + turn * Vec3::Z * away;
    (
        Transform::from_translation(at).with_rotation(turn),
        Projection::Perspective(PerspectiveProjection {
            fov: FOV,
            near: 0.5,
            far: 20_000.,
            ..default()
        }),
    )
}

/// A lente nesta janela. Numa tela mais quadrada que 16:9 ela abre, para a Mine não sair
/// pela direita. Aberta demais, mostraria onde o piso acaba.
fn lens_for(screen: Vec2) -> f32 {
    let wide = (16. / 9. * screen.y / screen.x).clamp(1., 2.2);
    2. * ((FOV * 0.5).tan() * wide).atan()
}

/// A câmera acompanha o mouse de leve e respira sozinha. O vale fica parado, e a
/// diferença dá a profundidade.
pub fn sway(
    time: Res<Time>,
    screen: Res<Screen>,
    track: Res<PointerTrack>,
    camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
    mut lean: Local<Vec2>,
) {
    let (mut place, mut lens) = camera.into_inner();
    let fov = lens_for(screen.0);
    if matches!(&*lens, Projection::Perspective(p) if (p.fov - fov).abs() > 1e-4)
        && let Projection::Perspective(p) = &mut *lens
    {
        p.fov = fov;
    }
    let t = time.elapsed_secs();
    let want = track.lean(screen.0);
    let k = 1. - (-3. * time.delta_secs().min(0.1)).exp();
    *lean = lean.lerp(want, k);
    let idle = Vec2::new((t * 0.23).sin() * 0.05, (t * 0.31).cos() * 0.025);
    let by = Vec2::new(lean.x * 0.2, -lean.y * 0.07) + idle;
    let home = self::camera().0;
    place.translation = home.translation + home.rotation * by.extend(0.);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_fit_in_every_window() {
        let (place, _) = camera();
        for (w, h) in [
            (1280., 720.),
            (1024., 768.),
            (1280., 1024.),
            (900., 405.),
            (800., 800.),
        ] {
            let fov = lens_for(Vec2::new(w, h));
            for (_, home, _) in HOMES {
                // A beirada do cabelo, a 0,55 do meio.
                for side in [-0.55, 0.55] {
                    let at = home + Vec3::new(side, 1.6, 0.);
                    let seen = place.to_matrix().inverse().transform_point3(at);
                    let edge = -seen.z * (fov * 0.5).tan() * w / h;
                    assert!(seen.x.abs() < edge * 0.98, "{w}x{h}: {}", seen.x / edge);
                }
            }
        }
    }
}
