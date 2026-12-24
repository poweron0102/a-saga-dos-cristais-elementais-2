use super::*;
use crate::game::{
    campaign::village::Npc,
    enemies::{BossKind, Fallen, Kind},
};
use std::f32::consts::PI;

#[derive(Default, Component)]
pub(super) struct Motion {
    previous: Option<Vec3>,
    phase: f32,
    stride: f32,
    height: f32,
    facing: Quat,
    pose: Pose,
}

#[derive(Default)]
struct Pose {
    breath: f32,
    step: f32,
    lean: f32,
    hit: f32,
    dash: f32,
    swing: f32,
    cast: f32,
    guard: f32,
    telegraph: f32,
    collapse: f32,
    /// Abertura de caldeiras, peitos e coroas.
    open: f32,
    robot: bool,
}

#[cfg(feature = "lab")]
impl Motion {
    /// Pose congelada para a vitrine do laboratório.
    pub(super) fn posed(name: &str) -> Self {
        let mut pose = Pose::default();
        match name {
            "aviso" => pose.telegraph = 1.,
            "caido" => pose.collapse = 1.,
            "passo" => pose.step = 1.,
            "golpe" => (pose.swing, pose.cast) = (1., 1.),
            "aberto" => pose.open = 1.,
            _ => {}
        }
        Self { pose, ..default() }
    }

    /// Um instante de um movimento, para a vitrine: as mesmas contas de `animate`,
    /// sem precisar de luta. Devolve onde o corpo fica em relação ao chão.
    pub(super) fn perform(&mut self, feat: Feat, t: f32, build: Build) -> Transform {
        let Build {
            size, fly, robot, ..
        } = build;
        let heavy = build.boss;
        let ease = |rate: f32| 1. - (-rate * t).exp();
        let mut pose = Pose {
            breath: self.pose.breath,
            robot,
            ..default()
        };
        let (mut twist, mut lean, mut stride, mut grow, mut lift) = (0., 0., 0., 1., fly);
        match feat {
            Feat::Idle => {}
            Feat::Walk => stride = 1.,
            Feat::Swing | Feat::Cast => {
                let arc = blow(t / feat.length(build));
                if feat == Feat::Swing {
                    (pose.swing, twist, lean) = (arc, -0.45 * arc, 0.22 * arc);
                } else {
                    (pose.cast, twist, lean) = (arc, 0.31 * arc, -0.15 * arc);
                }
            }
            Feat::Dash => {
                pose.dash = (PI * (t / 0.19).min(1.)).sin();
                lean = 0.5 * pose.dash;
            }
            Feat::Guard => {
                pose.guard = ease(17.);
                lean = 0.1 * pose.guard;
            }
            Feat::Warn => {
                pose.telegraph = if t < WINDUP {
                    t / WINDUP
                } else {
                    (-22. * (t - WINDUP)).exp()
                };
                lean = -0.17 * pose.telegraph;
            }
            Feat::Charge => {
                pose.dash = 1.;
                lean = if robot { 0.4 } else { -0.17 * pose.telegraph };
            }
            Feat::Open => {
                pose.telegraph = 0.55 * ease(22.);
                pose.open = ease(17.);
                lean = -0.17 * pose.telegraph;
            }
            Feat::Hurt => pose.hit = (1. - t / 0.38).clamp(0., 1.).powi(3),
            Feat::Stun => {
                if heavy {
                    pose.open = ease(17.);
                    pose.collapse = 0.55 * ease(10.);
                }
                if !heavy || size > 2. {
                    lean = 0.34;
                }
            }
            Feat::Down => pose.collapse = ease(17.),
            Feat::Fall => {
                let k = (t / if heavy { 1.1 } else { 0.4 }).min(1.);
                pose.collapse = k * k;
                pose.open = if heavy { k } else { 0. };
                lift = fly * (1. - pose.collapse);
                if !heavy {
                    grow = (1.6 - t * 2.).clamp(0., 1.);
                }
            }
        }
        if feat == Feat::Walk {
            pose.step = (t * build.pace()).sin();
        }
        pose.lean = lean + 0.107 * stride - 0.13 * pose.hit;
        let place = Transform {
            translation: Vec3::Y * (lift + size * pose.rise(heavy)),
            rotation: pose.body(twist, heavy),
            scale: pose.stretch(size * grow),
        };
        self.pose = pose;
        place
    }

    /// Passada do herói do protótipo de relevo, de -1 a 1.
    pub(super) fn stroll(&mut self, step: f32) {
        self.pose.step = step;
    }
}

impl Pose {
    /// Giro do corpo inteiro: balanço do passo, pancada, tombo e inclinação.
    fn body(&self, twist: f32, heavy: bool) -> Quat {
        yaw(twist)
            * roll(
                self.step * 0.058
                    + self.hit * if heavy { 0.02 } else { 0.12 }
                    + self.collapse * if heavy { 0.13 } else { 1.49 },
            )
            * pitch(self.lean)
    }

    /// Quanto o corpo sobe do chão, na escala do modelo.
    fn rise(&self, heavy: bool) -> f32 {
        self.step.abs() * 0.075 + if heavy { -0.1 } else { 0.5 } * self.collapse + 0.13 * self.dash
    }

    fn stretch(&self, scale: f32) -> Vec3 {
        let tall = 1. + self.breath * 0.011 - 0.05 * self.hit;
        v(scale, scale * tall, scale)
    }

    fn joint(&self, j: Joint, t: f32) -> Quat {
        let gait = self.step;
        match j {
            Joint::Leg(s) => {
                pitch(gait * s * 0.73 + self.dash * s * 0.92)
                    * roll(s * (self.guard * 0.16 + self.collapse * 0.22))
            }
            Joint::Head => {
                pitch(-self.lean * 0.7 + self.breath * 0.036 + self.hit * 0.2)
                    * yaw(-self.swing * 0.27 + self.breath * 0.04)
            }
            Joint::Cloak => {
                pitch(0.05 + self.breath * 0.06 + self.lean * 1.7 + self.dash * 0.4)
                    * roll(gait * 0.15)
            }
            Joint::Arm(s) if self.robot => {
                pitch(-gait * s * 0.48 - self.telegraph * 2.43 + self.hit * 0.35)
                    * roll(s * self.telegraph * 0.23)
            }
            Joint::Arm(s) if s < 0. => {
                pitch(gait * 0.34 - self.swing * 1.05 - self.cast * 0.61 + self.breath * 0.055)
                    * roll(-self.cast * 0.37)
            }
            Joint::Arm(_) => {
                pitch(-gait * 0.34 - self.guard * 0.76 - self.cast * 0.9 - self.breath * 0.055)
                    * yaw(-self.guard * 0.81)
            }
            Joint::Hammer => pitch(self.swing * 2.56) * roll(-self.swing * 0.3),
            Joint::Shield => pitch(self.guard * 0.7) * yaw(self.guard * 0.35),
            Joint::Staff => pitch(self.cast * 1.86) * roll(self.breath * 0.07 + self.cast * 0.26),
            Joint::Hind(s) => {
                pitch(-gait * s * 0.73 - self.dash * s * 0.6) * roll(s * self.collapse * 0.22)
            }
            Joint::Jaw => pitch(self.telegraph * 0.62 + self.breath.max(0.) * 0.05),
            Joint::Tail(i) => {
                yaw((t * 1.9 - i * 0.7).sin() * (0.09 + 0.05 * i) + gait * 0.16)
                    * pitch((t * 1.3 - i * 0.5).cos() * 0.05 - self.telegraph * 0.12)
            }
            Joint::Neck(i) => {
                yaw((t * 1.4 - i * 0.6).sin() * 0.09)
                    * pitch(
                        (t * 1.1 - i * 0.4).cos() * 0.05 - self.telegraph * 0.2
                            + self.swing * 0.3
                            + self.collapse * 0.4,
                    )
            }
            Joint::Wing(s) => roll(
                s * ((t * 5.2).sin() * 0.42 * (1. - self.collapse) + 0.12 + self.telegraph * 0.5
                    - self.collapse * 0.7),
            ),
            Joint::WingTip(s) => {
                roll(s * ((t * 5.2 - 0.9).sin() * 0.4 * (1. - self.collapse) + 0.1))
            }
            Joint::Tuft(s) => {
                roll(s * (0.04 * self.breath + 0.08 * gait))
                    * pitch(self.lean * 0.9 + self.dash * 0.5 + (t * 2.1 + s).sin() * 0.04)
            }
            Joint::Spin(speed) => yaw(t * speed),
            Joint::Body => pitch(self.breath * 0.02 + self.telegraph * -0.12) * roll(gait * 0.04),
            Joint::Float(_) | Joint::Vent | Joint::Crown => Quat::IDENTITY,
        }
    }
}

type Actor<'a> = (
    &'a Transform,
    Option<&'a Hero>,
    Option<&'a Vitality>,
    Option<&'a Enemy>,
    Option<&'a Npc>,
    Option<&'a Fallen>,
);

/// Impacto curto seguido por uma recuperação mais longa.
fn blow(t: f32) -> f32 {
    if t < 0.19 {
        (t / 0.19 * FRAC_PI_2).sin()
    } else {
        0.5 + 0.5 * ((t.min(1.) - 0.19) / 0.81 * PI).cos()
    }
}

/// Movimentos dos bonecos feitos de peças, sem esqueleto.
#[cfg(feature = "lab")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Feat {
    Idle,
    Walk,
    Swing,
    Cast,
    Dash,
    Guard,
    Warn,
    Charge,
    Open,
    Hurt,
    Stun,
    Down,
    Fall,
}

/// Tempo que o inimigo leva armando o golpe.
#[cfg(feature = "lab")]
const WINDUP: f32 = 0.66;

#[cfg(feature = "lab")]
impl Feat {
    /// Segundos. Nos que repetem, uma volta completa.
    pub(super) fn length(self, build: Build) -> f32 {
        match self {
            Self::Idle => 2.2,
            Self::Walk => std::f32::consts::TAU / build.pace(),
            Self::Swing => 0.53,
            Self::Cast => 0.72,
            Self::Dash => 0.19,
            Self::Guard | Self::Charge => 1.2,
            Self::Warn => 1.,
            Self::Open | Self::Stun => 1.8,
            Self::Hurt => 0.38,
            Self::Down => 1.,
            Self::Fall if build.boss => 1.4,
            Self::Fall => 0.8,
        }
    }

    pub(super) fn looped(self) -> bool {
        matches!(self, Self::Idle | Self::Walk)
    }
}

/// Medidas de um boneco sem esqueleto.
#[cfg(feature = "lab")]
#[derive(Clone, Copy, Debug)]
pub(super) struct Build {
    pub(super) size: f32,
    pub(super) fly: f32,
    pub(super) robot: bool,
    pub(super) boss: bool,
}

#[cfg(feature = "lab")]
impl Build {
    /// Heróis e moradores.
    pub(super) const PERSON: Self = Self {
        size: 0.86,
        fly: 0.,
        robot: false,
        boss: false,
    };

    pub(super) fn of(kind: Kind) -> Self {
        let (size, fly, robot) = build(kind);
        let boss = matches!(kind, Kind::Boss(_));
        Self {
            size,
            fly,
            robot,
            boss,
        }
    }

    /// Avanço da passada por segundo, a três unidades por segundo.
    fn pace(self) -> f32 {
        3. * if self.robot { 4.54 } else { 3.32 } / self.size
    }
}

/// Escala do modelo, altura de voo e se mexe os braços como máquina.
fn build(kind: Kind) -> (f32, f32, bool) {
    match kind {
        Kind::Automaton | Kind::Shooter => (1., 0., true),
        Kind::Golem => (0.94, 0., true),
        Kind::Wasp => (1., 0.35, false),
        Kind::Sentry => (1., 0.1, false),
        Kind::Dummy => (1., 0., false),
        Kind::Boss(BossKind::Caldeira) => (2.1, 0., true),
        Kind::Boss(BossKind::Bragao) => (1., 0., true),
        Kind::Boss(BossKind::Zefira) => (1., 1.5, false),
        Kind::Boss(_) => (1., 0., false),
    }
}

type Rigs<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static Model>,
        &'static mut Motion,
        &'static mut Transform,
    ),
    Without<Limb>,
>;

pub(super) fn animate(
    time: Res<Time>,
    actors: Query<Actor, (Without<Motion>, Without<Limb>)>,
    mut models: Rigs,
    mut limbs: Query<(&Limb, &mut Transform), Without<Motion>>,
) {
    let dt = time.delta_secs().min(0.08);
    let now = time.elapsed_secs();
    let blend = 1. - (-17. * dt).exp();
    for (entity, model, mut motion, mut tr) in &mut models {
        let m = &mut *motion;
        let pose = &mut m.pose;
        pose.breath = (now * 2.85 + entity.index().index() as f32 * 0.72).sin();
        let Some((at, hero, life, enemy, npc, fallen)) = model.and_then(|m| actors.get(m.0).ok())
        else {
            continue;
        };
        let delta = at.translation - m.previous.unwrap_or(at.translation);
        let distance = delta.length().min(0.5);
        let mut scale = 0.86;
        let mut facing = Vec2::Y;
        let mut lean = 0.;
        let mut twist = 0.;
        let mut lift = 0.;
        // Quem é pesado não tomba de lado: afunda no lugar.
        let mut heavy = false;
        let mut grow = 1.;
        if let Some(n) = npc {
            facing = n.facing;
        }
        if let Some(f) = fallen {
            let (size, fly, robot) = build(f.kind);
            facing = f.facing;
            pose.robot = robot;
            scale = size * if f.elite { 1.2 } else { 1. };
            heavy = matches!(f.kind, Kind::Boss(_));
            let t = (f.clock / if heavy { 1.1 } else { 0.4 }).min(1.);
            pose.collapse = t * t;
            pose.open = if heavy { t } else { 0. };
            lift = fly * (1. - pose.collapse);
            if !heavy {
                grow = (1.6 - f.clock * 2.).clamp(0., 1.);
            }
        }
        if let (Some(h), Some(vital)) = (hero, life) {
            facing = h.facing;
            let t = (1. - h.attack / h.attack_duration).clamp(0., 1.);
            let arc = blow(t);
            if h.id == HeroId::Rudeus {
                pose.swing = arc;
                twist = -0.45 * arc;
            } else {
                pose.cast = arc;
                twist = 0.31 * arc;
            }
            pose.collapse += (f32::from(vital.downed.is_some()) - pose.collapse) * blend;
            pose.hit = if vital.grace <= 0.38 {
                (vital.grace / 0.38).powi(3)
            } else {
                0.
            };
            pose.guard += (f32::from(h.shield) - pose.guard) * blend;
            pose.dash = (PI * (h.dashing / 0.19)).sin();
            lean = 0.5 * pose.dash + 0.22 * pose.swing + 0.1 * pose.guard - 0.15 * pose.cast;
        }
        if let Some(e) = enemy {
            let (size, fly, robot) = build(e.kind);
            pose.robot = robot;
            facing = e.facing;
            scale = size * if e.elite { 1.2 } else { 1. };
            heavy = e.boss;
            let land = e.kind == Kind::Boss(BossKind::Zefira) && !e.airborne;
            m.height += (if land { 0.25 } else { fly } - m.height) * (blend * 0.4);
            lift = m.height;
            let dormant = e.arrive.min(1.);
            if e.kind == Kind::Boss(BossKind::Mare) {
                // Mergulha inteira antes de surgir em outro poço.
                lift -= dormant * 5.;
            } else {
                grow = 1. - dormant * 0.92;
            }
            let windup = match e.pattern {
                Pattern::Swing => 1. - e.timer / 0.66,
                Pattern::Heat | Pattern::Piston => 0.83,
                Pattern::Overheat | Pattern::Open => 0.55,
                Pattern::Cast => 0.9,
                _ => 0.,
            };
            pose.telegraph += (windup - pose.telegraph) * (1. - (-22. * dt).exp());
            let open = matches!(
                e.pattern,
                Pattern::Overheat | Pattern::Open | Pattern::Stunned
            );
            pose.open += (f32::from(open) - pose.open) * blend;
            let down = match e.pattern {
                Pattern::Stunned if e.boss => 0.55,
                Pattern::Tired => 0.25,
                _ => 0.,
            };
            pose.collapse += (down - pose.collapse) * blend * 0.6;
            pose.dash = f32::from(e.pattern == Pattern::Charge);
            pose.hit = e.flash / 0.11;
            lean = match e.pattern {
                Pattern::Charge if robot => 0.4,
                Pattern::Stunned if !e.boss || e.kind == Kind::Boss(BossKind::Caldeira) => 0.34,
                _ => -0.17 * pose.telegraph,
            };
        }
        let target = yaw(facing.x.atan2(facing.y));
        m.facing = if m.previous.is_none() {
            target
        } else {
            m.facing.slerp(target, 1. - (-26. * dt).exp())
        };
        m.previous = Some(at.translation);
        m.stride += ((distance / (dt.max(0.001) * 3.)).min(1.) - m.stride) * blend;
        m.phase += distance * (if pose.robot { 4.54 } else { 3.32 }) / scale;
        pose.step = m.phase.sin() * m.stride * (1. - pose.dash);
        pose.lean = lean + 0.107 * m.stride - 0.13 * pose.hit;
        tr.rotation = m.facing * pose.body(twist, heavy);
        tr.translation.y = lift + scale * pose.rise(heavy);
        tr.scale = pose.stretch(scale * grow);
    }
    for (limb, mut tr) in &mut limbs {
        let Ok((_, _, motion, _)) = models.get(limb.rig) else {
            continue;
        };
        tr.rotation = motion.pose.joint(limb.joint, now);
        match limb.joint {
            Joint::Float(k) => {
                tr.translation = limb.home + Vec3::Y * (now * 1.7 + k).sin() * 0.12;
            }
            Joint::Vent => tr.scale = Vec3::splat(1. + motion.pose.open * 1.1),
            Joint::Crown => {
                let k = motion.pose.open;
                tr.scale = Vec3::new(1. + k * 0.5, 1. + k * 0.2, 1. + k * 0.5);
            }
            _ => {}
        }
    }
}
