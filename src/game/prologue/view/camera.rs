//! Câmera em perspectiva estreita, a mesma do protótipo de relevo aprovado. Na fuga
//! ela olha para trás: a dupla corre para a tela com a Caldeira no encalço.
use super::{Body, Pose, Stage, canvas::Canvas};
use crate::game::{
    camera::{ANGLE, MainCamera, TILT},
    prologue::game::{Game, Vista},
    rules::{MINE, RUDEUS, land::SCALE},
    settings::Settings,
    visuals::art::{pitch, yaw},
};
use bevy::prelude::*;
use std::f32::consts::PI;

pub const FOV: f32 = 0.48;
/// Na fuga a câmera fica mais baixa, para a Caldeira caber em pé.
const CHASE_TILT: f32 = 0.6;
/// No mirante o olhar sobe até o horizonte entrar no quadro.
const VISTA_TILT: f32 = 0.14;
/// Quantos blocos à frente do carro fica o meio do quadro. O caminho é o que importa.
const CHASE_AHEAD: f32 = 3.;

/// Segundos para a câmera dar a volta e olhar para trás, ou voltar.
const SWING: f32 = 1.35;

/// Giro da câmera, com `swing` de 0, o de sempre, a 1, o da fuga.
pub fn turn(swing: f32) -> f32 {
    ANGLE + (PI - 0.12 - ANGLE) * swing
}
/// Até onde vai a sombra do sol.
pub fn shadows(swing: f32) -> f32 {
    62. + 12. * swing
}

/// Onde a câmera está agora, antes do tremor.
#[derive(Default)]
pub struct Rig {
    at: Vec3,
    height: f32,
    room: u32,
    /// Quanto da volta já deu, em tempo.
    swing: f32,
}

/// O quadro do mirante: a dupla de um lado, de costas, e o vale do outro.
fn overlook(g: &Game, v: &Vista) -> (Vec3, f32) {
    let middle = (v.posts[0] + v.posts[1]) / 2.;
    let floor = g.world.land.floor(middle, 99.);
    let right = yaw(turn(1.)) * Vec3::X;
    let at = Vec3::new(middle.x, floor, middle.y) * SCALE;
    (at + right * 2.8 + Vec3::Y * 1.1, 9.)
}

/// Onde a câmera fica para ver este quadro.
fn stand(at: Vec3, height: f32, look: Quat) -> Vec3 {
    let distance = height * 0.5 / (FOV * 0.5).tan();
    at + Vec3::Y * 0.6 + look * Vec3::Z * distance
}

/// Onde a câmera vai parar no mirante, para a tela adiantar o cenário e pôr o vale.
pub fn lookout(g: &Game, v: &Vista) -> Transform {
    let (at, height) = overlook(g, v);
    let look = yaw(turn(1.)) * pitch(-VISTA_TILT);
    Transform::from_translation(stand(at, height, look)).with_rotation(look)
}

/// O que precisa caber: centro e altura do quadro, em blocos.
fn frame(stage: &Stage, g: &Game, aspect: f32) -> (Vec3, f32) {
    let w = &g.world;
    let hero = |i: usize| {
        let h = &w.heroes[i];
        let now = Pose {
            at: h.pos(),
            angle: 0.,
        };
        stage.seen(Body::Hero(i), now).0
    };
    #[cfg(feature = "lab")]
    if let Some((tall, boss)) = stage.close {
        let at = match w.boiler.as_ref().filter(|_| boss) {
            Some(b) => {
                let now = Pose {
                    at: b.pos(),
                    angle: 0.,
                };
                stage.seen(Body::Boss, now).0 + Vec3::Y * 1.2
            }
            None => (hero(RUDEUS) + hero(MINE)) / 2. + Vec3::Y * 0.4,
        };
        return (at, tall);
    }
    if w.fleeing {
        let car = hero(RUDEUS);
        let boss = w
            .boiler
            .as_ref()
            .map_or(12., |b| (b.at.y - w.heroes[RUDEUS].at.y).abs() * SCALE);
        // O carro fica no meio da tela, ela no alto, e a metade de baixo é caminho.
        return (
            car + Vec3::new(0., 1.2, -CHASE_AHEAD),
            (21. + (boss - 10.) * 0.5).clamp(22.5, 25.),
        );
    }
    if let Some(v) = g.vista.filter(|v| v.open) {
        return overlook(g, &v);
    }
    if let Some(p) = g.focus {
        // Na entrada da Caldeira o quadro é dela.
        if let Some(b) = w.boiler.as_ref().filter(|b| b.at.distance(p) < 16.) {
            let at = Vec3::new(b.at.x, b.ground, b.at.y).lerp(Vec3::new(p.x, b.ground, p.y), 0.25);
            return (at * SCALE + Vec3::Y * 1.4, 16.5);
        }
        let y = w.ground(p, 0.).y;
        return (Vec3::new(p.x, y, p.y) * SCALE, g.zoom().min(13.5));
    }
    let me = hero(if g.coop { RUDEUS } else { g.who });
    let mut points = vec![me];
    let other = hero(if g.coop { MINE } else { 1 - g.who });
    // No jogo a dois os dois precisam aparecer sempre.
    if g.coop || other.distance(me) < 11. {
        points.push(other);
    }
    let mut pad = Vec2::new(9., 8.);
    if let Some(b) = w.boiler.as_ref().filter(|b| !b.over) {
        let now = Pose {
            at: b.pos(),
            angle: 0.,
        };
        points.push(stage.seen(Body::Boss, now).0);
        pad = Vec2::new(11., 10.5);
    }
    // Caixa que guarda todo mundo, vista pela câmera.
    let turn = Vec2::from_angle(ANGLE);
    let (mut lo, mut hi, mut y) = (Vec2::MAX, Vec2::MIN, 0.);
    for p in &points {
        let q = turn.rotate(p.xz());
        (lo, hi) = (lo.min(q), hi.max(q));
        y += p.y / points.len() as f32;
    }
    let size = hi - lo + pad;
    let mut middle = Vec2::from_angle(-ANGLE).rotate((lo + hi) / 2.);
    if points.len() < 3 {
        // Sem chefe, quem o jogador controla puxa o quadro.
        middle = middle.lerp(me.xz(), 0.55);
        y = me.y;
    }
    // A mira abre um pouco o olhar para onde se aponta.
    let i = if g.coop { RUDEUS } else { g.who };
    if let Some(a) = g.orders.aim[i].filter(|_| !g.coop && !g.scene) {
        let to = (a.xz() * SCALE - me.xz()).clamp_length_max(9.);
        middle += to * 0.13;
    }
    let height = (size.y * 0.76)
        .max(size.x / aspect.max(0.5))
        .clamp(g.zoom(), g.zoom() + 9.);
    (Vec3::new(middle.x, y, middle.y), height)
}

pub fn follow(
    time: Res<Time>,
    mut stage: ResMut<Stage>,
    settings: Res<Settings>,
    window: Option<Single<&Window>>,
    mut canvas: ResMut<Canvas>,
    mut camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
    mut rig: Local<Rig>,
) {
    let shared = stage.shared.clone();
    let g = shared.lock().unwrap();
    let dt = time.delta_secs();
    let aspect = window.map_or(16. / 9., |w| w.width() / w.height().max(1.));
    let (goal, height) = frame(&stage, &g, aspect);
    let chase = g.world.fleeing;
    let vista = g.vista;
    let back = if g.behind || vista.is_some_and(|v| v.open) {
        1.
    } else {
        0.
    };
    if rig.room != g.serial || rig.height == 0. || rig.at.distance(goal) > 30. {
        *rig = Rig {
            at: goal,
            height,
            room: g.serial,
            swing: back,
        };
    }
    let ease = |rate: f32| 1. - (-rate * dt).exp();
    // Atrás do carro a câmera não pode ficar para trás.
    rig.swing += (back - rig.swing).clamp(-dt / SWING, dt / SWING);
    let swing = rig.swing * rig.swing * (3. - 2. * rig.swing);
    let turning = rig.swing > 0. && rig.swing < 1.;
    let rate = match (chase, g.scene, g.world.boiler.is_some()) {
        (true, ..) => 12.,
        _ if turning => 5.,
        (_, true, _) => 2.6,
        (_, _, true) => 3.6,
        _ => 6.,
    };
    rig.at = rig.at.lerp(goal, ease(rate));
    rig.height += (height - rig.height) * ease(2.4);
    let tilt = if vista.is_some() {
        VISTA_TILT
    } else {
        CHASE_TILT
    };
    let look = yaw(turn(swing)) * pitch(-(TILT + (tilt - TILT) * swing));
    let back = look * Vec3::Z;
    let t = time.elapsed_secs();
    let force = if settings.shake {
        g.shake * g.shake * 0.5
    } else {
        0.
    };
    let jitter = Vec3::new((t * 61.).sin(), (t * 47.).cos(), (t * 53.).sin()) * force;
    *camera.0 =
        Transform::from_translation(stand(rig.at, rig.height, look) + jitter).with_rotation(look);
    *camera.1 = Projection::Perspective(PerspectiveProjection {
        fov: FOV,
        near: 1.,
        aspect_ratio: aspect,
        ..default()
    });
    canvas.right = look * Vec3::X;
    canvas.up = look * Vec3::Y;
    canvas.toward = back;
    let here = rig.at;
    drop(g);
    (stage.turn, stage.swing, stage.eye) = (turn(swing), swing, here);
}
