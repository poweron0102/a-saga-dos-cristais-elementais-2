//! Câmera em perspectiva estreita, a mesma do protótipo de relevo aprovado. Na fuga
//! ela olha para trás: a dupla corre para a tela com a Caldeira no encalço.
use super::{Body, Pose, Stage, canvas::Canvas};
use crate::game::{
    camera::{ANGLE, MainCamera, TILT},
    prologue::{
        city,
        cutscene::{Anchor, Lens},
        game::{Game, Vista},
        rooms,
    },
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
/// Na praça do relógio a câmera vira quase para o norte, o olhar sobe, o quadro abre e o
/// meio dele se ergue, em blocos. A torre cabe inteira, entre as duas guildas.
const TOWER_TURN: f32 = -0.05;
const TOWER_TILT: f32 = 0.06;
const TOWER_OPEN: f32 = 31.;
const TOWER_RISE: f32 = 19.5;
/// Quantos blocos à frente do carro fica o meio do quadro. O caminho é o que importa.
const CHASE_AHEAD: f32 = 3.;

/// Segundos para a câmera dar a volta e olhar para trás, ou voltar.
const SWING: f32 = 1.35;

/// Giro da câmera, com `swing` de 0, o de sempre, a 1, o da fuga.
pub fn turn(swing: f32) -> f32 {
    ANGLE + (PI - 0.12 - ANGLE) * swing
}
/// Até onde vai a sombra do sol, com `gaze` de 0 a 1 para a torre do relógio.
pub fn shadows(swing: f32, gaze: f32) -> f32 {
    // Em degraus: cada mudança refaz a luz inteira.
    62. + 12. * swing + 72. * (gaze * 6.).ceil() / 6.
}

/// Onde a câmera está agora, antes do tremor.
#[derive(Default)]
pub struct Rig {
    at: Vec3,
    height: f32,
    room: u32,
    /// Quanto da volta já deu, em tempo.
    swing: f32,
    /// Quanto o olhar já subiu para a torre do relógio, de 0 a 1.
    gaze: f32,
    film: Film,
}

/// De onde se olha, para onde e com que abertura.
#[derive(Clone, Copy)]
struct View {
    eye: Vec3,
    at: Vec3,
    fov: f32,
}

impl View {
    fn toward(self, to: Self, k: f32) -> Self {
        Self {
            eye: self.eye.lerp(to.eye, k),
            at: self.at.lerp(to.at, k),
            fov: self.fov + (to.fov - self.fov) * k,
        }
    }
}

/// Segundos para a câmera da cena virar a do jogo.
const RETURN: f32 = 2.6;

/// As tomadas de uma cena: a de agora, a de antes, e há quanto tempo foi a troca.
#[derive(Default)]
struct Film {
    take: u32,
    now: Option<Lens>,
    old: Option<(Lens, f32)>,
    t: f32,
}

impl Film {
    /// A câmera que vale neste quadro. `None` é a do jogo.
    fn view(&mut self, stage: &Stage, g: &Game, game: View, dt: f32) -> Option<View> {
        if g.lens.is_none() && self.now.is_some() || g.lens.is_some() && self.take != g.takes {
            self.old = self.now.map(|l| (l, self.t));
            (self.now, self.take, self.t) = (g.lens, g.takes, 0.);
        }
        self.t += dt;
        let solve = |l: &Lens, t: f32| {
            let base = match l.on {
                Anchor::Spot => Vec3::ZERO,
                Anchor::Pair => (seat(stage, g, RUDEUS) + seat(stage, g, MINE)) / 2.,
                Anchor::Car => seat(stage, g, RUDEUS),
            };
            let (eye, at) = (base + l.eye * SCALE, base + l.at * SCALE);
            // Um resto de mão segurando a câmera, para a tomada parada não parecer foto.
            let sway = Vec3::new((t * 0.9).sin(), (t * 1.3).sin() * 0.6, (t * 0.7).cos()) * 0.012;
            View {
                eye: eye + (at - eye).normalize_or_zero() * l.push * SCALE * t + sway,
                at,
                fov: l.fov,
            }
        };
        let smooth = |k: f32| {
            let k = k.clamp(0., 1.);
            k * k * (3. - 2. * k)
        };
        match (&self.now, &self.old) {
            (Some(l), old) => {
                let to = solve(l, self.t);
                let k = smooth(self.t / l.ease.max(1e-3));
                Some(match old {
                    Some((o, t)) if k < 1. => solve(o, t + self.t).toward(to, k),
                    _ => to,
                })
            }
            (None, Some((o, t))) if self.t < RETURN => {
                let k = smooth(self.t / RETURN);
                Some(solve(o, t + self.t).toward(game, k))
            }
            _ => None,
        }
    }
}

/// Onde este herói está na tela, a pé ou no carro.
fn seat(stage: &Stage, g: &Game, i: usize) -> Vec3 {
    let h = &g.world.heroes[i];
    let (who, at) = match h.ride.and_then(|id| g.world.machine(id)) {
        Some(m) => (Body::Machine(m.id), m.pos()),
        None => (Body::Hero(i), h.pos()),
    };
    stage.seen(who, Pose { at, angle: 0. }).0
}

/// Quanto a câmera quer erguer o olhar, de onde está quem o jogador controla. A dois, só
/// quando os dois chegam: com o olhar erguido, quem ficou na rua sairia do quadro.
fn gaze(stage: &Stage, g: &Game) -> f32 {
    if g.room != city::TOWN {
        return 0.;
    }
    let of = |i: usize| city::gaze(seat(stage, g, i).xz());
    if g.coop {
        of(RUDEUS).min(of(MINE))
    } else {
        of(g.who)
    }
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

/// Onde a câmera fica com o olhar erguido para a torre do relógio, com a dupla em `at`.
pub fn belvedere(at: Vec3) -> Vec3 {
    let look = yaw(TOWER_TURN) * pitch(-TOWER_TILT);
    let zoom = city::AREAS[0].zoom;
    stand(at + Vec3::Y * TOWER_RISE, zoom + TOWER_OPEN, look)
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
    if let Some((tall, boss)) = stage.zoomed {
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
    if points.len() < 3 && !g.coop {
        // Sem chefe, quem o jogador controla puxa o quadro. A dois, ninguém puxa: a altura
        // do quadro é a conta certa para os dois, com o meio entre eles.
        middle = middle.lerp(me.xz(), 0.55);
        y = me.y;
    }
    // A mira abre um pouco o olhar para onde se aponta.
    let i = if g.coop { RUDEUS } else { g.who };
    if let Some(a) = g.orders.aim[i].filter(|_| !g.coop && !g.scene) {
        let to = (a.xz() * SCALE - me.xz()).clamp_length_max(9.);
        middle += to * 0.13;
    }
    let mut height = (size.y * 0.76)
        .max(size.x / aspect.max(0.5))
        .clamp(g.zoom(), g.zoom() + 9.);
    // No pátio do portão o quadro abre e sobe um pouco, para ele caber inteiro.
    if g.room == rooms::GATE && rooms::before_gate(me.xz() / SCALE) {
        middle.y -= 2.6;
        height += 3.;
    }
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
            gaze: gaze(&stage, &g),
            film: std::mem::take(&mut rig.film),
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
    let up = gaze(&stage, &g);
    rig.gaze += (up - rig.gaze) * ease(2.4);
    if up == 0. && rig.gaze < 0.0005 {
        // Só por aproximação nunca chegaria a zero, e a sombra ficaria esticada.
        rig.gaze = 0.;
    }
    let level = TILT + (TOWER_TILT - TILT) * rig.gaze;
    let tilt = if vista.is_some() {
        VISTA_TILT
    } else {
        CHASE_TILT
    };
    let round = turn(swing) + (TOWER_TURN - ANGLE) * rig.gaze * (1. - swing);
    let look = yaw(round) * pitch(-(level + (tilt - level) * swing));
    let back = look * Vec3::Z;
    let t = time.elapsed_secs();
    let force = if settings.shake {
        g.shake * g.shake * 0.5
    } else {
        0.
    };
    let jitter = Vec3::new((t * 61.).sin(), (t * 47.).cos(), (t * 53.).sin()) * force;
    let middle = rig.at + Vec3::Y * TOWER_RISE * rig.gaze;
    let wide = rig.height + TOWER_OPEN * rig.gaze;
    let game = View {
        eye: stand(middle, wide, look),
        at: middle + Vec3::Y * 0.6,
        fov: FOV,
    };
    let film = rig.film.view(&stage, &g, game, dt);
    let (eye, look, back) = match film {
        Some(v) => {
            let look = Transform::from_translation(v.eye).looking_at(v.at, Vec3::Y);
            (v.eye, look.rotation, look.rotation * Vec3::Z)
        }
        None => (game.eye, look, back),
    };
    // De perto o mesmo tremor balançaria demais.
    let jitter = jitter * if film.is_some() { 0.35 } else { 1. };
    *camera.0 = Transform::from_translation(eye + jitter).with_rotation(look);
    *camera.1 = Projection::Perspective(PerspectiveProjection {
        fov: film.map_or(FOV, |v| v.fov),
        near: if film.is_some() { 0.2 } else { 1. },
        aspect_ratio: aspect,
        ..default()
    });
    canvas.right = look * Vec3::X;
    canvas.up = look * Vec3::Y;
    canvas.toward = back;
    let here = film.map_or(rig.at, |v| v.at);
    let round = film.map_or(round, |_| back.x.atan2(back.z));
    drop(g);
    stage.close = film.is_some();
    (stage.turn, stage.swing, stage.eye) = (round, swing, here);
    stage.gaze = rig.gaze;
}
