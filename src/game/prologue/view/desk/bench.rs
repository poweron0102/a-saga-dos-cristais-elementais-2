//! A bancada: a máquina de verdade em cima de um prato que gira, desenhada por uma
//! câmera própria. O raio do mouse acha a peça e a face.
use super::{super::actors::seat_of, Desk, Tab};
use crate::game::{
    prologue::view::Stage,
    rules::parts::{Key, Part, Piece, Plan, SIDES, beside, mirror},
    visuals::{
        Look,
        art::{DAY, Painter, Shape::*, pitch, v, yaw},
        machines,
        surfaces::Gloss,
    },
};
use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::TextureFormat,
};
use std::f32::consts::TAU;

/// Longe do mapa e do estúdio das fotos, na mesma camada deles.
const FAR: Vec3 = Vec3::new(0., 600., 0.);
pub const SIZE: Vec2 = Vec2::new(536., 478.);
const SHARP: f32 = 1.5;

#[derive(Resource)]
pub struct Bench {
    pub image: Handle<Image>,
    root: Option<Entity>,
    plan: Option<Plan>,
    cubes: HashMap<Key, Entity>,
    ghosts: Vec<Entity>,
    trial: Option<(Vec<(Key, Piece)>, bool)>,
    day: bool,
}

#[derive(Component)]
pub struct Lens;

pub fn build(mut commands: Commands, mut images: ResMut<Assets<Image>>, mut desk: ResMut<Desk>) {
    *desk = Desk::default();
    let size = (SIZE * SHARP).as_uvec2();
    let image = images.add(Image::new_target_texture(
        size.x,
        size.y,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    commands.spawn((
        Lens,
        Camera3d::default(),
        bevy::light::cluster::ClusterConfig::Single,
        Camera {
            order: -1,
            is_active: false,
            clear_color: crate::game::visuals::art::color(0x0d1b2f).into(),
            ..default()
        },
        Msaa::Sample4,
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        RenderTarget::Image(image.clone().into()),
        Transform::from_translation(FAR),
        Projection::Perspective(PerspectiveProjection {
            fov: 0.5,
            near: 1.,
            ..default()
        }),
        RenderLayers::layer(1),
    ));
    commands.insert_resource(Bench {
        image,
        root: None,
        plan: None,
        cubes: default(),
        ghosts: vec![],
        trial: None,
        day: false,
    });
}

pub fn close(
    mut commands: Commands,
    bench: Option<Res<Bench>>,
    lens: Query<Entity, With<Lens>>,
    mut desk: ResMut<Desk>,
) {
    if let Some(root) = bench.and_then(|b| b.root) {
        commands.entity(root).despawn();
    }
    for e in &lens {
        commands.entity(e).despawn();
    }
    if let Some(sheet) = desk.sheet.take() {
        commands.entity(sheet.root).despawn();
    }
    desk.open = None;
    commands.remove_resource::<Bench>();
}

fn spot(k: Key) -> Vec3 {
    Vec3::new(k[0] as f32, k[1] as f32 + 0.56, k[2] as f32)
}

/// Prato com a grade, o aro e a seta que diz qual é a frente.
fn plate(p: &mut Painter, root: Entity) {
    p.piece(root, Tube, 0x14233c, v(0., -0.14, 0.), v(5.9, 0.2, 5.9));
    p.piece(root, Tube, 0xc98a3c, v(0., -0.17, 0.), v(6.08, 0.2, 6.08));
    p.piece(root, Tube, 0x0b1526, v(0., -0.42, 0.), v(6.5, 0.3, 6.5));
    for i in -2..=3 {
        // Cada linha vai só até o aro.
        let at = i as f32 - 0.5;
        let long = (2.66f32.powi(2) - at * at).sqrt().min(2.5) * 2.;
        p.piece(root, Box, 0x3f5473, v(at, -0.035, 0.), v(0.025, 0.02, long));
        p.piece(root, Box, 0x3f5473, v(0., -0.035, at), v(long, 0.02, 0.025));
    }
    for i in 0..14 {
        let turn = yaw(i as f32 / 14. * TAU);
        let at = turn * v(0., -0.03, 2.78);
        p.part(root, Box, 0xf0ab4c, at, v(0.07, 0.03, 0.26), turn);
    }
    for (x, a) in [(-0.13, 0.62), (0.13, -0.62)] {
        let at = v(x, -0.02, -2.42);
        p.part(root, Box, 0xffc65f, at, v(0.11, 0.03, 0.42), yaw(-a));
    }
}

/// Primeira peça que o raio acerta e a face por onde entra.
fn pick(plan: &Plan, ray: Ray3d) -> Option<(Key, u8)> {
    let mut best: Option<(f32, Key, u8)> = None;
    for k in plan.keys() {
        let from = ray.origin - spot(k);
        let dir = *ray.direction;
        let (mut near, mut far, mut face) = (f32::MIN, f32::MAX, 0);
        for axis in 0..3 {
            let d = if dir[axis].abs() < 1e-5 {
                1e-5
            } else {
                dir[axis]
            };
            let (a, b) = ((-0.5 - from[axis]) / d, (0.5 - from[axis]) / d);
            if a.min(b) > near {
                near = a.min(b);
                let sign = if d > 0. { -1 } else { 1 };
                face = (0..6)
                    .find(|&i| SIDES[i as usize][axis] == sign)
                    .unwrap_or(0);
            }
            far = far.min(a.max(b));
        }
        if near < far && far > 0. && best.is_none_or(|(d, ..)| near < d) {
            best = Some((near, k, face));
        }
    }
    best.map(|(_, k, d)| (k, d))
}

pub fn run(
    mut p: Painter,
    stage: Res<Stage>,
    mut desk: ResMut<Desk>,
    mut bench: ResMut<Bench>,
    mut lens: Single<(&mut Camera, &mut Transform, &GlobalTransform), With<Lens>>,
    mut looks: Query<&mut Look>,
    mut materials: ResMut<Assets<Gloss>>,
) {
    let on = desk.open == Some(Tab::Shop);
    if bench.day != on {
        // A bancada tem luz de dia. O mapa, escondido, recebe a dele de volta depois.
        bench.day = on;
        let mood = if on {
            DAY
        } else {
            let g = stage.game();
            crate::game::prologue::view::ground::mood(g.theme, g.world.fleeing)
        };
        let settings = p.settings.clone();
        p.art.tune(&mut materials, Some(mood), &settings);
    }
    if lens.0.is_active != on {
        lens.0.is_active = on;
    }
    if !on {
        return;
    }
    let g = stage.game();
    let plan = &g.kit.plans[desk.slots[0]];
    *p.preview = true;
    let root = *bench.root.get_or_insert_with(|| {
        let root = p
            .commands
            .spawn((Transform::from_translation(FAR), Visibility::default()))
            .id();
        plate(&mut p, root);
        root
    });
    // ---------- câmera e raio ----------
    let look = yaw(desk.orbit.x) * pitch(-desk.orbit.y);
    let middle = FAR + Vec3::Y * 0.75;
    let at =
        Transform::from_translation(middle + look * Vec3::Z * desk.orbit.z).with_rotation(look);
    lens.1.set_if_neq(at);
    if let Some(point) = desk.point {
        let at = (point + 0.5) * SIZE * SHARP;
        let found = lens
            .0
            .viewport_to_world(lens.2, at)
            .ok()
            .and_then(|mut ray| {
                ray.origin -= FAR;
                pick(plan, ray)
            });
        if desk.face != found {
            if desk.face.map(|f| f.1) != found.map(|f| f.1) {
                desk.dir = None;
            }
            desk.face = found;
        }
    }
    // ---------- peças ----------
    let old = bench.plan.take();
    let fresh = old.as_ref() != Some(plan);
    if fresh {
        for (_, e) in bench.cubes.drain() {
            p.commands.entity(e).despawn();
        }
        for (k, piece) in &plan.0 {
            let e = p.actor(root, spot(*k), Quat::IDENTITY);
            let cell = p.group(e, Vec3::ZERO, seat_of(piece.part, piece.dir));
            machines::part(&mut p, cell, piece.part, !plan.has(beside(*k, 4)));
            bench.cubes.insert(*k, e.entity);
        }
    }
    bench.plan = Some(plan.clone());
    // ---------- o que um clique faria ----------
    let trial = desk.trial(&g).map(|t| match t {
        Ok((next, new)) => {
            let all = new.iter().filter_map(|k| Some((*k, next.get(*k)?)));
            (all.collect::<Vec<_>>(), true)
        }
        Err(_) => {
            // Mostra em vermelho onde ela não entra.
            let spot = desk.face.zip(desk.part).and_then(|((on, d), part)| {
                let k = beside(on, d);
                let dir = desk.dir.unwrap_or(if d < 4 { d } else { 0 });
                let piece = Piece {
                    part,
                    dir,
                    on: Some(on),
                };
                (!plan.has(k) && k[1] >= 0).then_some((k, piece))
            });
            (spot.into_iter().collect(), false)
        }
    });
    if bench.trial != trial {
        for e in bench.ghosts.drain(..) {
            p.commands.entity(e).despawn();
        }
        if let Some((all, good)) = &trial {
            for (k, piece) in all {
                let e = p.actor(root, spot(*k), Quat::IDENTITY);
                let cell = p.nest(
                    e,
                    Vec3::ZERO,
                    seat_of(piece.part, piece.dir),
                    Vec3::splat(0.97),
                );
                machines::part(&mut p, cell, piece.part, true);
                p.commands.entity(e.entity).insert(Look {
                    fade: 0.42,
                    kind: if *good { 1 } else { 2 },
                    force: if *good { 0.55 } else { 0.95 },
                    ..default()
                });
                bench.ghosts.push(e.entity);
            }
        }
        bench.trial = trial;
    }
    p.flush();
    *p.preview = false;
    // De mão vazia, a peça embaixo do mouse clareia, junto com a gêmea.
    let lit = desk.face.filter(|_| desk.part.is_none()).map(|f| f.0);
    let twin = lit.filter(|_| desk.mirror).map(mirror).filter(|k| {
        let part = |k: Key| plan.get(k).map(|p| p.part);
        lit.is_some_and(|l| part(l) == part(*k) && part(l) != Some(Part::Furnace))
    });
    for (k, e) in &bench.cubes {
        if let Ok(mut look) = looks.get_mut(*e) {
            let flash = if Some(*k) == lit || Some(*k) == twin {
                0.34
            } else {
                0.
            };
            if look.flash != flash {
                look.flash = flash;
            }
        }
    }
}
