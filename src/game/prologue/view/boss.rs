//! A Caldeira na tela. O corpo e os movimentos vêm do arquivo do modelo; o fogo, o
//! vapor e a água são as partículas do jogo e a água do mapa, e o canudo estica até
//! tocar nela.
use super::{
    Body, Pose, Stage,
    actors::{Models, Reel, Take, reels},
    canvas::Ink,
    fx::{Bit, Look as Kind, Swarm, hues},
    ground,
};
use crate::game::{
    rules::{
        boiler::{AIR, Act, STEAM, STEAM_WIDE, TORCH},
        land::SCALE,
        spell::Effect,
    },
    visuals::{
        Look,
        art::{Painter, v, yaw},
        mine::Wardrobe,
    },
};
use bevy::{
    animation::AnimationTargetId, gltf::Gltf, prelude::*, world_serialization::WorldInstanceReady,
};
use std::f32::consts::PI;

const CLIPS: [&str; 16] = [
    "Repouso",
    "Andar",
    "Correr",
    "Fogo",
    "Vapor",
    "Beber.L",
    "Beber.R",
    "Presa.L",
    "Presa.R",
    "Soco.L",
    "Soco.R",
    "Pulinhos.L",
    "Pulinhos.R",
    "Investida",
    "Tonta",
    "Exposta",
];
/// Quanto ela anda, em unidades do modelo, a cada segundo do clipe.
const STRIDE: [(&str, f32); 4] = [
    ("Andar", 2.25 / 1.417),
    ("Correr", 3.93 / 0.75),
    ("Investida", 4.56 / 0.583),
    ("Pulinhos", 0.86 / 1.333),
];
/// Efeitos de demonstração que vieram no arquivo. O jogo desenha os dele.
const DEMO: [&str; 7] = [
    "Fogo", "Vapor", "Névoa", "Espiral", "Faíscas", "Canal", "Ondas",
];
/// Quanto a ponta do canudo entra na água.
const DEEP: f32 = 0.16;

fn clip(name: &str) -> usize {
    CLIPS
        .iter()
        .position(|c| *c == name)
        .unwrap_or_else(|| panic!("clipe {name} da Caldeira"))
}

#[derive(Component)]
pub struct Giant {
    player: Option<Entity>,
    /// Braços e corpo: na fuga ela corre com os braços e cospe com a barriga.
    reels: [Reel; 2],
    /// Osso de onde saem fogo e vapor.
    jet: Option<Entity>,
    straws: [Option<(Entity, Entity)>; 2],
    /// Tronco, e os ossos de cada braço: ombro, antebraço, pulso e mão.
    trunk: Option<Entity>,
    bones: [[Option<Entity>; 4]; 2],
    /// Quanto cada braço está esticado para o vapor.
    point: [f32; 2],
    /// Quanto o corpo sem braços desce para assentar no chão.
    sit: f32,
    /// Malhas que somem quando a parte cai: braços e placa.
    arms: [Vec<Entity>; 2],
    plate: Vec<Entity>,
    /// Fica cheio de azul enquanto ela tem água.
    gauge: Option<Entity>,
    last: Vec3,
    pace: f32,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Lair>().add_systems(
        OnExit(crate::game::GameState::Prologue),
        |mut lair: ResMut<Lair>| lair.0 = None,
    );
}

/// O boneco da Caldeira, quando ela está em cena.
#[derive(Resource, Default)]
pub struct Lair(pub Option<Entity>);

fn dress(
    scene: On<WorldInstanceReady>,
    mut wardrobe: Wardrobe,
    models: Res<Models>,
    stage: Option<Res<Stage>>,
    gltfs: Res<Assets<Gltf>>,
    parents: Query<&ChildOf>,
    bones: Query<(&Name, Option<&AnimationTargetId>)>,
    mut giants: Query<&mut Giant>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let (Some(stage), Ok(outer)) = (stage, parents.get(scene.entity).map(|c| c.0)) else {
        return;
    };
    let (Ok(mut giant), Some(gltf)) = (giants.get_mut(outer), gltfs.get(&models.boiler)) else {
        return;
    };
    let mood = stage.mood;
    let (player, _) = wardrobe.dress(scene.entity, Some(outer), mood, Vec4::new(0., 0., 0., 0.05));
    let mut graph = AnimationGraph::new();
    let mut tips = [None; 2];
    let mut tubes = [None; 2];
    let nodes: Vec<Entity> = wardrobe.children.iter_descendants(scene.entity).collect();
    for e in nodes {
        let Ok((name, target)) = bones.get(e) else {
            continue;
        };
        let name = name.as_str();
        let side = usize::from(name.ends_with(".R"));
        let sided = name.ends_with(".L") || name.ends_with(".R");
        if let Some(target) = target {
            let body = !(sided || name == "Raiz" || name == "Vaso");
            graph.add_target_to_mask_group(*target, u32::from(body));
        }
        if let Some(mesh) = name.strip_prefix("Malha ") {
            let base = mesh.trim_end_matches(".L").trim_end_matches(".R");
            if DEMO.contains(&base) {
                wardrobe.commands.entity(e).insert(Visibility::Hidden);
            } else if matches!(
                base,
                "Antebraço" | "Pulso" | "Mão" | "Dedos" | "Polegar" | "Canudo" | "Bocal"
            ) {
                giant.arms[side].push(e);
            } else if base == "Placa" {
                giant.plate.push(e);
            }
        }
        match name {
            "Jato" => giant.jet = Some(e),
            // O azul entre os dentes, que nos clipes só aparece ao beber.
            "Vaporizador" => giant.gauge = Some(e),
            "Vaso" => giant.trunk = Some(e),
            _ if name.starts_with("Braço") => giant.bones[side][0] = Some(e),
            _ if name.starts_with("Antebraço") => giant.bones[side][1] = Some(e),
            _ if name.starts_with("Pulso") => giant.bones[side][2] = Some(e),
            _ if name.starts_with("Mão") => giant.bones[side][3] = Some(e),
            _ if name.starts_with("Canudo") => tubes[side] = Some(e),
            _ if name.starts_with("Bocal") => tips[side] = Some(e),
            _ if name.starts_with("Ondas") || name.starts_with("Canal") => {
                wardrobe.commands.entity(e).insert(Visibility::Hidden);
            }
            _ => {}
        }
    }
    giant.straws = std::array::from_fn(|i| tubes[i].zip(tips[i]));
    giant.reels = reels(&mut graph, gltf, &CLIPS, true);
    giant.player = player;
    if let Some(player) = player {
        wardrobe
            .commands
            .entity(player)
            .insert(AnimationGraphHandle(graphs.add(graph)));
    }
}

/// Momento do clipe em que a pancada acontece, no soco e na barriga.
const SLAM: f32 = 1.08;
const OPEN: f32 = 1.36;

/// Tempo do clipe durante o aviso: arma depressa, segura a pose, e solta de uma vez.
fn windup(t: f32, hit: f32, strike: f32) -> f32 {
    const SNAP: f32 = 0.2;
    let held = strike - 0.26;
    let calm = (hit - SNAP).max(0.1);
    if t < calm {
        let k = (t / calm * 1.6).min(1.);
        held * (1. - (1. - k) * (1. - k))
    } else if t < hit {
        held + (strike - held) * (t - calm) / SNAP
    } else {
        strike + t - hit
    }
}

/// Clipe de cada metade: qual, se repete, e o relógio ou a velocidade.
fn choose(b: &crate::game::rules::Boiler, t: f32, speed: f32, chase: bool) -> [Take; 2] {
    let side = |k: usize| if b.hands[k].side < 0. { "L" } else { "R" };
    let named = |name: &str, k: usize| clip(&format!("{name}.{}", side(k)));
    let timed = |i: usize, at: f32| Take {
        at: Some(at),
        fade: 0.14,
        ..Take::new(i, false)
    };
    let left = (0..2).find(|&k| b.hands[k].alive).unwrap_or(0);
    let going = |name: &str, i: usize| {
        let stride = STRIDE.iter().find(|s| s.0 == name).unwrap().1 * b.size * SCALE;
        Take {
            speed: (speed / stride).clamp(0.35, 2.2),
            fade: 0.22,
            ..Take::new(i, true)
        }
    };
    let gait = match b.arms() {
        0 => Take::new(clip("Exposta"), true),
        1 if speed > 0.25 => going("Pulinhos", named("Pulinhos", left)),
        2 if speed > 4.6 => going("Correr", clip("Correr")),
        2 if speed > 0.35 => going("Andar", clip("Andar")),
        _ => Take::new(clip("Repouso"), true),
    };
    if chase {
        let spit = b.chase.map_or(0., |c| c.spit);
        let belly = if b.open {
            timed(clip("Fogo"), windup(t, b.hit, OPEN))
        } else if spit > 0. {
            timed(clip("Fogo"), OPEN + 0.7 - spit)
        } else {
            gait
        };
        return [gait, belly];
    }
    let whole = match b.act {
        Act::Punch => timed(named("Soco", b.arm), windup(t, b.hit, SLAM)),
        Act::Stuck => timed(named("Soco", b.arm), SLAM + t),
        Act::Fire => timed(clip("Fogo"), windup(t, b.hit, OPEN)),
        // O braço estica por conta própria. Ver `reach`.
        Act::Steam => Take::new(clip("Repouso"), true),
        Act::Leap if b.arms() == 1 => {
            timed(named("Pulinhos", left), if b.lift > 0. { 0.6 } else { 0. })
        }
        Act::Leap if b.lift > 0. => timed(clip("Investida"), 0.29),
        Act::Leap => Take::new(clip("Repouso"), true),
        Act::Spin => Take::new(clip("Exposta"), true),
        Act::Drink => timed(named("Beber", b.arm), t.min(6.3)),
        Act::Held => Take {
            speed: 1.25,
            ..Take::new(named("Presa", b.arm), true)
        },
        // Arma a corrida no lugar, cada vez mais depressa.
        Act::Charge if t < b.hit => Take {
            speed: 0.25 + t * 0.7,
            ..Take::new(clip("Investida"), true)
        },
        Act::Charge => going("Investida", clip("Investida")),
        Act::Dizzy => Take::new(clip("Tonta"), true),
        Act::Panic => Take {
            speed: 1.7,
            ..Take::new(clip("Tonta"), true)
        },
        _ => gait,
    };
    [whole; 2]
}

pub fn stand(
    time: Res<Time>,
    stage: Res<Stage>,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    mut lair: ResMut<Lair>,
    mut swarm: ResMut<Swarm>,
    mut p: Painter,
    mut giants: Query<(&mut Giant, &mut Transform, &mut Look)>,
    mut players: Query<&mut AnimationPlayer>,
    mut shown: Query<&mut Visibility>,
    places: Query<&GlobalTransform>,
) {
    let g = stage.game();
    let w = &g.world;
    let Some(b) = w.boiler.as_ref().filter(|b| !b.over) else {
        if let Some(e) = lair.0.take() {
            p.commands.entity(e).despawn();
        }
        return;
    };
    let Some(e) = lair.0 else {
        let Some(scene) = gltfs
            .get(&models.boiler)
            .and_then(|f| f.default_scene.clone())
        else {
            return;
        };
        let outer = p
            .commands
            .spawn((
                ChildOf(stage.root),
                Transform::default(),
                Visibility::default(),
                Look::default(),
                Giant {
                    player: None,
                    reels: default(),
                    jet: None,
                    straws: default(),
                    trunk: None,
                    bones: default(),
                    point: [0.; 2],
                    sit: 0.,
                    arms: default(),
                    plate: vec![],
                    gauge: None,
                    last: Vec3::ZERO,
                    pace: 0.,
                },
            ))
            .id();
        p.commands
            .spawn((
                WorldAssetRoot(scene),
                Transform::from_scale(Vec3::splat(SCALE)),
                ChildOf(outer),
            ))
            .observe(dress);
        lair.0 = Some(outer);
        return;
    };
    let Ok((mut giant, mut place, mut look)) = giants.get_mut(e) else {
        return;
    };
    let dt = time.delta_secs().max(1e-4);
    let now = time.elapsed_secs();
    let (at, angle) = stage.seen(
        Body::Boss,
        Pose {
            at: b.pos(),
            angle: b.angle,
        },
    );
    let speed = ((at - giant.last).xz().length() / dt).min(24.);
    let speed = if giant.last.distance(at) > 4. {
        0.
    } else {
        speed
    };
    giant.last = at;
    giant.pace += (speed - giant.pace) * (1. - (-10. * dt).exp());
    *place = Transform::from_translation(at)
        .with_rotation(yaw(angle + PI))
        .with_scale(Vec3::splat(b.size));
    if b.act == Act::Leap {
        // Agacha antes de pular e estica no ar.
        let k = ((b.hit - AIR - b.t) / (b.hit - AIR)).clamp(0., 1.);
        let squash = if b.lift > 0. {
            0.06
        } else {
            -0.2 * (1. - k * k)
        };
        place.scale *= Vec3::new(1. - squash * 0.5, 1. + squash, 1. - squash * 0.5);
    }
    let low = b.arms() == 0 && matches!(b.act, Act::Fire | Act::Dizzy | Act::Panic);
    giant.sit += (f32::from(low) - giant.sit) * (1. - (-9. * dt).exp());
    place.translation.y -= giant.sit * 0.4 * SCALE;
    for k in 0..2 {
        let on = f32::from(b.spout == Some(k) && b.hands[k].alive);
        giant.point[k] += (on - giant.point[k]) * (1. - (-9. * dt).exp());
    }
    if b.act == Act::Panic || matches!(b.act, Act::Charge | Act::Spin) && b.t < b.hit {
        let k = if b.act == Act::Panic {
            0.03 + b.t * 0.02
        } else {
            0.035
        };
        place.translation += v((now * 83.).sin(), 0., (now * 71.).cos()) * k;
    }
    let chase = b.chase.is_some();
    let takes = choose(b, b.t, giant.pace, chase);
    {
        let giant = &mut *giant;
        if let Some(mut player) = giant.player.and_then(|e| players.get_mut(e).ok()) {
            for (reel, take) in giant.reels.iter_mut().zip(takes) {
                reel.run(&mut player, take, dt);
            }
        }
    }
    // Partes que já caíram.
    let mut show = |list: &[Entity], on: bool| {
        for e in list {
            if let Ok(mut vis) = shown.get_mut(*e) {
                vis.set_if_neq(if on {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    };
    for k in 0..2 {
        // `.L` do modelo é a mão -1 das regras.
        show(&giant.arms[k], b.hands[k].alive);
    }
    show(&giant.plate, b.plated(w));

    let lit = p.lamps.sample(at + Vec3::Y * 1.8);
    let flash = if p.settings.flashes {
        (b.shake / 0.15).clamp(0., 1.) * 0.32
    } else {
        0.
    };
    let hot = b.act == Act::Panic;
    look.set_if_neq(Look {
        lit,
        flash: if hot {
            0.2 + (now * 24.).sin() * 0.2
        } else {
            flash
        },
        kind: if hot { 2 } else { 0 },
        force: if hot { 0.55 } else { 0. },
        ..default()
    });

    // ---------- efeitos ----------
    let front = yaw(angle) * Vec3::NEG_Z;
    let mouth = giant
        .jet
        .and_then(|j| places.get(j).ok())
        .map_or(b.muzzle() * SCALE, |t| t.translation());
    if b.jet {
        // O jato desce de leve: sai da barriga e lambe o chão na ponta.
        let reach = 4.8 * SCALE;
        let dir = (front - Vec3::Y * 1.1 / reach).normalize();
        swarm.fire_jet(mouth, dir, reach, 0.5, dt);
    } else if b.open {
        gather(&mut swarm, mouth, front, false, b.t / b.hit.max(0.1), dt);
    }
    if let Some(k) = b.spout {
        let dir = yaw(b.aim) * Vec3::NEG_Z;
        let bone = giant.bones[k][if b.hands[k].alive { 2 } else { 1 }];
        let tip = bone
            .and_then(|e| places.get(e).ok())
            .map_or(at + dir * 2.5 + Vec3::Y * 2.6, |t| t.translation())
            + dir * 0.5;
        if b.steaming {
            let reach = STEAM * SCALE;
            let down = (dir - Vec3::Y * (tip.y - at.y - 0.9) / reach).normalize();
            swarm.steam_jet(tip, down, reach, STEAM_WIDE * SCALE * 1.25, dt);
            wet_path(&mut swarm, &g, tip, dir, reach, STEAM_WIDE * SCALE, dt);
        } else {
            gather(&mut swarm, tip, dir, true, 0.4 + b.t / b.hit.max(1.), dt);
        }
    }
    if b.act == Act::Spin {
        let k = (b.t / b.hit.max(0.1)).min(1.);
        for side in [-1., 1.] {
            let dir = yaw(angle) * Vec3::X * side;
            let from = at + dir * 2.1 * SCALE * b.size + Vec3::Y * 1.5 * SCALE;
            if b.torches {
                let reach = (TORCH - 2.1) * SCALE;
                let down = (dir - Vec3::Y * 1.5 / reach).normalize();
                swarm.fire_jet(from, down, reach, 0.26, dt);
            } else {
                gather(&mut swarm, from, dir, false, k, dt);
            }
        }
    }
    if b.act == Act::Drink || b.act == Act::Held {
        drink(&mut swarm, &g, &giant, b, &places, dt);
    }
    if giant.pace > 3. && swarm.count(dt * 14.) > 0 {
        let side = if (now * 6.).sin() > 0. { 1. } else { -1. };
        let foot = at + yaw(angle) * v(side * 2.6, 0.1, -0.6) * b.size;
        swarm.dust(foot, 1.5, 0.8, 0xc7a58a);
    }
    // Ferida, ela solta fumaça pelos buracos.
    let wounds = 2. - b.arms() as f32 + f32::from(!b.plated(w)) + f32::from(b.mouth <= 0);
    if wounds > 0. && swarm.count(dt * 5. * wounds) > 0 {
        let k = swarm.rng.swing();
        let from = at + yaw(angle) * v(k * 1.6, 2.6, 0.) * b.size;
        swarm.smoke(from, 1., 0.8);
        if swarm.rng.next() < 0.3 {
            swarm.sparks(from, 5., 0xffc050);
        }
    }
    // Os tiros da fuga racham a placa, e a brasa de dentro aparece.
    let worn = if b.plated(w) { b.dents(w) } else { 0. };
    if worn > 0.2 && swarm.count(dt * 16. * worn) > 0 {
        let off = Vec3::new(swarm.rng.swing(), swarm.rng.swing(), 0.) * 0.9;
        swarm.sparks(mouth + yaw(angle) * off, 2., 0xffb04a);
        swarm.smoke(mouth + yaw(angle) * off, 0.6 * worn, 0.6);
    }
    if b.full && swarm.count(dt * 9.) > 0 {
        let from = at + v(0., 3.9 * b.size, 0.);
        swarm.steam(from, 1., 0.5);
    }
    if hot {
        if swarm.count(dt * 26.) > 0 {
            let k = Vec3::new(swarm.rng.swing(), swarm.rng.next(), swarm.rng.swing());
            swarm.burst(at + Vec3::Y * 1.4 + k * 1.8, Effect::Fire, 0.7);
        }
        swarm.blaze(at + Vec3::Y * 2.2, 0xff7a2a, 3.2 + b.t, 0.05);
    }
    // Parte à mostra brilha, para se ler onde bater.
    if b.exposed(w) && !hot {
        let k = 0.5 + 0.5 * (now * 6.).sin();
        swarm.blaze(
            at + front * 1.2 + Vec3::Y * 2.1,
            0xffa040,
            1.6 + k * 0.7,
            0.04,
        );
    }
    p.flush();
}

/// O ar corre para dentro da barriga antes do jato, e a boca clareia.
fn gather(swarm: &mut Swarm, mouth: Vec3, front: Vec3, steam: bool, k: f32, dt: f32) {
    let e = if steam { Effect::Steam } else { Effect::Fire };
    let [core, body, _] = hues(e);
    for _ in 0..swarm.count(dt * (14. + 46. * k)) {
        let off = Vec3::new(swarm.rng.swing(), swarm.rng.swing(), swarm.rng.swing());
        let from = mouth + front * (0.9 + swarm.rng.next()) + off * 1.1;
        let life = 0.3;
        swarm.add(
            Bit::new(Kind::Dash, from, (mouth - from) / life, 0.07, life, core)
                .fades(body)
                .grows(0.4),
        );
    }
    let color = if steam { 0xbfe8ff } else { 0xff8a34 };
    swarm.blaze(mouth, color, 0.5 + 1.7 * k.min(1.), 0.05);
    if swarm.count(dt * 12.) > 0 {
        if steam {
            swarm.steam(mouth + Vec3::Y * 0.4, 1., 0.35);
        } else {
            swarm.smoke(mouth + Vec3::Y * 0.4, 1., 0.3);
        }
    }
}

/// O vapor levanta respingo quando passa por cima da água, e assenta em poça no chão.
fn wet_path(
    swarm: &mut Swarm,
    g: &crate::game::prologue::game::Game,
    from: Vec3,
    front: Vec3,
    reach: f32,
    wide: f32,
    dt: f32,
) {
    let side = Vec3::Y.cross(front);
    for _ in 0..swarm.count(dt * 26.) {
        let far = reach * swarm.rng.next();
        let p = from + front * far + side * swarm.rng.swing() * wide * 0.5;
        let q = p.xz() / SCALE;
        if let Some(y) = ground::surface(&g.world.land, q) {
            swarm.splash(Vec3::new(p.x, y, p.z), 0.35);
        } else {
            let y = g.world.ground(q, 0.).y * SCALE;
            swarm.ripple(
                Vec3::new(p.x, y + 0.06, p.z),
                0.7,
                0.5,
                0.3,
                Ink::lit(0xcdeeff, 0.4),
                0.35,
            );
        }
    }
}

/// Água subindo pelo canudo, ondas e bolhas em volta da ponta.
fn drink(
    swarm: &mut Swarm,
    g: &crate::game::prologue::game::Game,
    giant: &Giant,
    b: &crate::game::rules::Boiler,
    places: &Query<&GlobalTransform>,
    dt: f32,
) {
    let Some((tube, tip)) = giant.straws[b.arm] else {
        return;
    };
    let (Ok(tube), Ok(tip)) = (places.get(tube), places.get(tip)) else {
        return;
    };
    let (top, end) = (tube.translation(), tip.translation());
    let water = ground::surface(&g.world.land, end.xz() / SCALE);
    let Some(y) = water else { return };
    let spot = Vec3::new(end.x, y, end.z);
    let [core, body, _] = hues(Effect::Water);
    if b.sipping() {
        // Redemoinho: anéis que fecham na ponta e fios de água que sobem.
        for _ in 0..swarm.count(dt * 7.) {
            let reach = 1.2 + swarm.rng.next() * 0.9;
            swarm.ripple(spot + Vec3::Y * 0.03, reach, 0.8, 0.14, body, 0.55);
        }
        for _ in 0..swarm.count(dt * 34.) {
            let a = swarm.rng.next() * std::f32::consts::TAU;
            let far = 0.9 + swarm.rng.next() * 0.9;
            let from = spot + Vec3::new(a.cos() * far, 0.05, a.sin() * far);
            let around = Vec3::new(-a.sin(), 0., a.cos()) * 1.6;
            let life = 0.4;
            swarm.add(
                Bit::new(
                    Kind::Dash,
                    from,
                    (spot - from) / life + around,
                    0.08,
                    life,
                    core,
                )
                .fades(body),
            );
        }
        for _ in 0..swarm.count(dt * 30.) {
            let k = swarm.rng.next();
            let off = Vec3::new(swarm.rng.swing(), 0., swarm.rng.swing()) * 0.16;
            let life = 0.35;
            swarm.add(Bit::new(
                Kind::Gem,
                end.lerp(top, k * 0.5) + off,
                (top - end) / life * 0.6,
                0.13,
                life,
                core,
            ));
        }
        swarm.blaze(spot, 0x58c8ff, 0.9, 0.05);
    } else if b.act == Act::Held && swarm.count(dt * 9.) > 0 {
        let off = Vec3::new(swarm.rng.swing(), 0.3, swarm.rng.swing());
        swarm.burst(spot + off, Effect::Ice, 0.4);
    }
}

/// Depois do movimento, estica o canudo até a água do mapa. A ponta guarda o tamanho.
pub fn reach(
    stage: Res<Stage>,
    giants: Query<&Giant>,
    mut parts: ParamSet<(TransformHelper, Query<&mut Transform>)>,
) {
    let g = stage.game();
    let Some(b) = g.world.boiler.as_ref() else {
        return;
    };
    for giant in &giants {
        if b.full
            && let Some(gauge) = giant.gauge
            && let Ok(mut t) = parts.p1().get_mut(gauge)
        {
            t.scale = Vec3::ONE;
        }
        for k in 0..2 {
            aim_arm(giant, b, k, &mut parts);
        }
        if !matches!(b.act, Act::Drink | Act::Held) {
            continue;
        }
        let Some((tube, tip)) = giant.straws[b.arm] else {
            continue;
        };
        let helper = parts.p0();
        let (Ok(a), Ok(z)) = (
            helper.compute_global_transform(tube),
            helper.compute_global_transform(tip),
        ) else {
            continue;
        };
        let (top, end) = (a.translation(), z.translation());
        let Some(y) = ground::surface(&g.world.land, end.xz() / SCALE) else {
            continue;
        };
        let long = top.y - end.y;
        if long < 0.2 {
            continue;
        }
        let k = ((top.y - (y - DEEP)) / long).clamp(0.5, 3.);
        let mut all = parts.p1();
        if let Ok(mut t) = all.get_mut(tube) {
            t.scale.y *= k;
        }
        if let Ok(mut t) = all.get_mut(tip) {
            t.scale.y /= k;
        }
    }
}

/// Estica o braço `k` para o lado do vapor. A mão some dentro do bico. O ombro sem
/// braço fica apontado para fora, que é de onde saem o vapor e o fogo.
fn aim_arm(
    giant: &Giant,
    b: &crate::game::rules::Boiler,
    k: usize,
    parts: &mut ParamSet<(TransformHelper, Query<&mut Transform>)>,
) {
    let alive = b.hands[k].alive;
    let force = if alive { giant.point[k] } else { 1. };
    let (Some(trunk), [Some(arm), Some(fore), Some(wrist), Some(hand)]) =
        (giant.trunk, giant.bones[k])
    else {
        return;
    };
    if force < 0.01 {
        return;
    }
    let way = if alive {
        yaw(b.aim) * Vec3::NEG_Z - Vec3::Y * 0.1
    } else {
        yaw(b.angle) * Vec3::X * b.hands[k].side + Vec3::Y * 0.05
    };
    let helper = parts.p0();
    let (Ok(base), Ok(now)) = (
        helper.compute_global_transform(trunk),
        helper.compute_global_transform(arm),
    ) else {
        return;
    };
    let mut all = parts.p1();
    if !alive {
        if let Ok(mut t) = all.get_mut(arm) {
            t.rotation =
                base.rotation().inverse() * Quat::from_rotation_arc(Vec3::Y, way.normalize());
            t.scale = Vec3::new(1., 0.72, 1.);
        }
        return;
    }
    let turned = now.rotation();
    let whole = Quat::from_rotation_arc((turned * Vec3::Y).normalize(), way.normalize()) * turned;
    if let Ok(mut t) = all.get_mut(arm) {
        t.rotation = t.rotation.slerp(base.rotation().inverse() * whole, force);
    }
    for e in [fore, wrist] {
        if let Ok(mut t) = all.get_mut(e) {
            t.rotation = t.rotation.slerp(Quat::IDENTITY, force);
        }
    }
    if let Ok(mut t) = all.get_mut(hand) {
        t.scale *= 1. - force;
    }
    if let Some((tube, _)) = giant.straws[k]
        && let Ok(mut t) = all.get_mut(tube)
    {
        t.scale = Vec3::splat(force);
    }
}
