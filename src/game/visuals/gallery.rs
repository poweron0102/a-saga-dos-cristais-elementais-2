//! Vitrine de modelos para o laboratório: mostra frente, três quartos e costas
//! no ângulo real da câmera do jogo. Não entra no jogo normal.
use super::{
    Look,
    art::{Shape::*, *},
    creatures, foes, models,
    motion::Motion,
    surfaces::*,
};
use crate::game::{
    camera,
    constructs::grid::BlockKind,
    enemies::{BossKind, Kind},
    heroes::HeroId,
    magic::Rune,
};
use bevy::prelude::*;
use std::f32::consts::PI;

/// Pedido do laboratório: nome do modelo, altura de enquadramento e pose.
#[derive(Resource)]
pub struct Showcase {
    pub name: String,
    pub height: f32,
    pub pose: String,
}

#[derive(Component)]
pub(super) struct Exhibit;

pub(super) fn show(
    mut p: Painter,
    request: Option<Res<Showcase>>,
    old: Query<Entity, Or<(With<Exhibit>, (With<Node>, Without<ChildOf>))>>,
    title: Query<Entity, With<super::scene::Title>>,
    mut camera: Single<(&mut Transform, &mut Projection), With<camera::MainCamera>>,
    mut materials: ResMut<Assets<Gloss>>,
) {
    let Some(request) = request.filter(|r| r.is_changed()) else {
        return;
    };
    for e in old.iter().chain(&title) {
        p.commands.entity(e).despawn();
    }
    // A luz do jogo, e não a do menu, que é de fim de tarde.
    p.art.eye = camera::ANGLE;
    p.art.tune(&mut materials, Some(DAY), &p.settings);
    p.commands.run_system_cached(super::title::leave);
    let root = p
        .commands
        .spawn((Exhibit, Transform::default(), Visibility::default()))
        .id();
    let floor = At::from(root);
    let h = request.height;
    p.piece(
        floor,
        Box,
        0x9aa7ad | SLATE,
        Vec3::Y * -0.2,
        v(h * 4., 0.4, h * 4.),
    );
    let right = crate::game::ground(camera::relative(Vec2::X), 0.);
    let shots: &[f32] = if h > 9. { &[0.] } else { &[-1., 0., 1.] };
    for &k in shots {
        let turn = camera::ANGLE + [PI, 0.25, 0.9][(k + 1.) as usize];
        let at = p.actor(root, right * k * h * 0.5, yaw(turn));
        if !paint(&mut p, at, &request.name) {
            error!("modelo desconhecido: {}", request.name);
        }
        p.commands.entity(at.entity).insert((
            Motion::posed(&request.pose),
            Look {
                lit: Vec3::splat(0.12),
                ..default()
            },
        ));
    }
    p.flush();
    *camera.0 = camera::position(Vec2::ZERO);
    camera.0.translation += Vec3::Y * (h * 0.36 - 0.6);
    *camera.1 = camera::ortho(h * 1.12);
}

fn paint(p: &mut Painter, at: At, name: &str) -> bool {
    match name {
        "rudeus" => models::hero(p, at, HeroId::Rudeus),
        "mine" => models::hero(p, at, HeroId::Mine),
        "automato" => foes::paint(p, at, Kind::Automaton, Some(Rune::Earth), true),
        "lancador" => foes::paint(p, at, Kind::Shooter, Some(Rune::Fire), false),
        "golem" => foes::paint(p, at, Kind::Golem, Some(Rune::Earth), false),
        "vespa" => foes::paint(p, at, Kind::Wasp, Some(Rune::Air), false),
        "sentinela" => foes::paint(p, at, Kind::Sentry, Some(Rune::Water), false),
        "boneco" => foes::paint(p, at, Kind::Dummy, None, false),
        "caldeira" => foes::paint(p, at, Kind::Boss(BossKind::Caldeira), None, false),
        "bragao" => {
            foes::bragao(p, at);
            for i in 0..3 {
                foes::slab(p, at, i);
            }
        }
        "aurelia" => foes::aurelia(p, at),
        "blocos" => {
            use BlockKind::*;
            let extra = [Mortar, FieldShield, ArcaneSteel, Coil];
            for (i, kind) in BlockKind::BASE.into_iter().chain(extra).enumerate() {
                let spot = p.group(at, v(i as f32 * 1.1 - 4.4, 0.5, 0.), Quat::IDENTITY);
                models::block(p, spot, kind);
            }
        }
        _ => return creatures::paint(p, at, name),
    }
    true
}
