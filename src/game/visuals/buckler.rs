//! O escudo do Rudeus. Os movimentos dele torcem o antebraço para virar a palma, e um
//! escudo preso ao osso daria a volta junto e entraria no corpo. Aqui ele corre em
//! volta do antebraço: a face olha sempre para fora e, na defesa, para a frente.
use super::{
    art::{At, Painter, Shape::*, *},
    clasp, models,
};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

const LEATHER: u32 = 0x4a2c22;

/// Onde o escudo fica ao longo do antebraço e quanto se afasta dele. A altura do
/// boneco é 1.
const ALONG: f32 = 0.05;
/// O punho da luva tem raio 0,06 e não pode entrar no disco.
const OFF: f32 = 0.078;
/// Da mão à cabeça do martelo, e a folga dela até o meio do disco.
const HEAD: f32 = 0.37;
const APART: f32 = 0.3;
/// O martelo nas costas: a mão do cabo, contada do peito, e para onde a cabeça aponta.
const SLUNG: (Vec3, Vec3) = (Vec3::new(-0.08, 0.14, -0.15), Vec3::new(0.447, -0.894, 0.));

#[derive(Component)]
pub struct Buckler {
    pub rig: Entity,
    forearm: Entity,
    hand: Option<Entity>,
    /// Osso que segura o martelo.
    hammer: Option<Entity>,
    /// O próprio martelo, e se ele está nas costas.
    haft: Option<Entity>,
    pub slung: bool,
    /// Erguido na defesa.
    pub raised: bool,
    up: f32,
    /// Para onde a face olha, no espaço do boneco.
    face: Vec3,
}

impl Buckler {
    /// A mão e a cabeça do martelo, no mundo.
    pub fn shaft(&self, places: &Query<&GlobalTransform>) -> Option<[Vec3; 2]> {
        let grip = places.get(self.hammer?).ok()?;
        Some([grip.translation(), grip.transform_point(Vec3::Y * HEAD)])
    }
}

/// Põe o martelo e o escudo nos ossos que os esperam: `pega_D` e `antebraco_E`.
/// Devolve se pôs algum.
pub fn equip(p: &mut Painter, rig: Entity, grips: &mut [Option<Entity>; 2]) -> bool {
    let [hammer, shield] = grips.each_mut().map(Option::take);
    let haft = hammer.map(|bone| {
        let g = p.node(At::held(bone, rig), Vec3::ZERO, Quat::IDENTITY);
        models::rudeus_hammer(p, g);
        g.entity
    });
    if let Some(bone) = shield {
        let g = p.node(At::held(bone, rig), Vec3::ZERO, Quat::IDENTITY);
        p.piece(g, Tube, 0x55708c, Vec3::ZERO, v(0.25, 0.03, 0.25));
        p.piece(g, Tube, GOLD, v(0., 0.005, 0.), v(0.275, 0.022, 0.275));
        p.piece(g, Tube, 0x1b7290, v(0., 0.016, 0.), v(0.2, 0.02, 0.2));
        p.piece(g, Orb, GOLD, v(0., 0.03, 0.), v(0.09, 0.05, 0.09));
        // Correias no antebraço, perto do cotovelo, e no punho da luva.
        for (z, r) in [(-0.034, 0.037), (0.02, 0.06)] {
            strap(p, g, z, r);
        }
        p.commands.entity(g.entity).insert(Buckler {
            rig,
            forearm: bone,
            hand: None,
            hammer,
            haft,
            slung: false,
            raised: false,
            up: 0.,
            face: Vec3::X,
        });
    }
    hammer.is_some() || shield.is_some()
}

/// Alça de couro em volta do braço, com fivela, presa nas costas do disco.
fn strap(p: &mut Painter, g: At, z: f32, r: f32) {
    const SIDES: usize = 12;
    let wide = 2. * r * (PI / SIDES as f32).tan() * 1.12;
    for i in 0..SIDES {
        let a = i as f32 / SIDES as f32 * TAU;
        let at = v(a.cos() * r, a.sin() * r - OFF, z);
        p.part(g, Box, LEATHER, at, v(0.01, wide, 0.026), roll(a));
    }
    // Calço entre a alça e o disco.
    let gap = OFF - r;
    p.piece(g, Box, LEATHER, v(0., -gap / 2., z), v(0.05, gap, 0.03));
    for s in [-1., 1.] {
        p.piece(g, Orb, GOLD, v(s * 0.034, -0.017, z), Vec3::splat(0.016));
    }
    let a = -0.9f32;
    let at = v(a.cos() * (r + 0.005), a.sin() * (r + 0.005) - OFF, z);
    p.part(g, Box, GOLD, at, v(0.01, 0.026, 0.036), roll(a));
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (clasp::reach, carry)
            .chain()
            .after(bevy::app::AnimationSystems)
            .before(TransformSystems::Propagate),
    );
}

/// Giro e lugar de um osso no espaço do boneco.
pub(super) fn within(
    bone: Entity,
    rig: Entity,
    parents: &Query<&ChildOf>,
    places: &Query<&mut Transform>,
) -> Option<Transform> {
    let mut all = *places.get(bone).ok()?;
    for e in parents.iter_ancestors(bone) {
        if e == rig {
            return Some(all);
        }
        all = *places.get(e).ok()? * all;
    }
    None
}

/// Gira `bone` até o eixo Y de `by`, que é ele ou um osso abaixo, apontar para `to`.
fn turn(
    parents: &Query<&ChildOf>,
    places: &mut Query<&mut Transform>,
    rig: Entity,
    (bone, by, to): (Entity, Entity, Vec3),
    k: f32,
) {
    if let Some(now) = within(bone, rig, parents, places)
        && let Some(guide) = within(by, rig, parents, places)
        && let Ok(mut tr) = places.get_mut(bone)
    {
        let arc = Quat::from_rotation_arc(guide.rotation * Vec3::Y, to.normalize());
        let turned = tr.rotation * now.rotation.inverse() * arc * now.rotation;
        tr.rotation = tr.rotation.slerp(turned, k);
    }
}

fn carry(
    // Com a vitrine parada num quadro, o braço ainda termina de subir.
    time: Res<Time<Real>>,
    parents: Query<&ChildOf>,
    children: Query<&Children>,
    names: Query<&Name>,
    mut shields: Query<(Entity, &mut Buckler)>,
    mut places: Query<&mut Transform>,
) {
    let dt = time.delta_secs();
    let above = |e: Entity| parents.get(e).ok().map(|c| c.0);
    for (e, mut b) in &mut shields {
        let rig = b.rig;
        let Some(upper) = above(b.forearm) else {
            continue;
        };
        // Nas costas, de cabeça para baixo, ele não acompanha a mão.
        if let Some((grip, haft)) = b.hammer.zip(b.haft) {
            let back = b.slung.then(|| {
                let chest = parents
                    .iter_ancestors(b.forearm)
                    .find(|e| names.get(*e).is_ok_and(|n| n.as_str() == "peito"))?;
                let hand = within(grip, rig, &parents, &places)?;
                let chest = within(chest, rig, &parents, &places)?;
                let place = Transform::from_translation(SLUNG.0)
                    .with_rotation(Quat::from_rotation_arc(Vec3::Y, SLUNG.1) * yaw(PI / 2.));
                let local = hand.to_matrix().inverse() * (chest * place).to_matrix();
                Some(Transform::from_matrix(local))
            });
            let place = back.flatten().unwrap_or_default();
            if let Ok(mut t) = places.get_mut(haft)
                && *t != place
            {
                *t = place;
            }
        }
        let hammer = b
            .hammer
            .filter(|_| !b.slung)
            .and_then(|grip| Some((grip, above(grip)?)));
        b.up += (f32::from(b.raised) - b.up) * (1. - (-20. * dt).exp());
        if b.up > 0.01 {
            // Escudo na frente do peito, com o punho para dentro.
            turn(
                &parents,
                &mut places,
                rig,
                (upper, upper, v(0.06, -0.3, 0.95)),
                b.up,
            );
            turn(
                &parents,
                &mut places,
                rig,
                (b.forearm, b.forearm, v(-0.93, 0.3, 0.2)),
                b.up,
            );
            // O martelo espera ao lado, de cabeça para cima.
            if let Some((grip, hand)) = hammer {
                turn(
                    &parents,
                    &mut places,
                    rig,
                    (hand, grip, v(-0.45, 0.8, 0.35)),
                    b.up,
                );
            }
        }
        let Some(arm) = within(b.forearm, rig, &parents, &places) else {
            continue;
        };
        let along = arm.rotation * Vec3::Y;
        let middle = arm.translation + along * ALONG * arm.scale.x;
        let out = v(middle.x, 0., middle.z).normalize_or(Vec3::X);
        let want = out.lerp(Vec3::Z, b.up).reject_from_normalized(along);
        // Com o braço apontando para onde a face olharia, vale a de antes.
        let want = if want.length() > 0.2 {
            want.normalize()
        } else {
            b.face
        };
        let k = 1. - (-22. * dt).exp();
        let face = b.face.lerp(want, if dt > 0. { k } else { 1. });
        b.face = face.reject_from_normalized(along).normalize_or(want);
        let face = b.face;
        let local = arm.rotation.inverse();
        if let Ok(mut tr) = places.get_mut(e) {
            let side = Mat3::from_cols(face.cross(along), face, along);
            tr.rotation = local * Quat::from_mat3(&side);
            tr.translation = Vec3::Y * ALONG + local * face * OFF;
        }
        // A mão do escudo não dobra através dele.
        if b.hand.is_none() {
            let mut below = children.get(b.forearm).into_iter().flatten().copied();
            b.hand = below.find(|c| names.get(*c).is_ok_and(|n| n.as_str() == "mao_E"));
        }
        if let Some(hand) = b.hand
            && let Some(at) = within(hand, rig, &parents, &places)
        {
            let way = at.rotation * Vec3::Y;
            // Na defesa o punho fica reto, atrás do disco.
            let way = way.normalize().lerp(along, b.up);
            let over = way.dot(face) + 0.12;
            if over > 0. || b.up > 0.01 {
                turn(
                    &parents,
                    &mut places,
                    rig,
                    (hand, hand, way - face * over.max(0.)),
                    1.,
                );
            }
        }
        // A cabeça do martelo desvia do disco.
        if let Some((grip, hand)) = hammer
            && let Some(at) = within(grip, rig, &parents, &places)
        {
            let size = at.scale.x;
            let head = at.translation + at.rotation * Vec3::Y * HEAD * size;
            let gap = head - (middle + face * OFF * size);
            if gap.length() < APART * size {
                let gap = (gap + v(-0.1, 0.06, 0.04) * size).normalize_or(Vec3::Y);
                let to = middle + face * OFF * size + gap * APART * size;
                turn(
                    &parents,
                    &mut places,
                    rig,
                    (hand, grip, to - at.translation),
                    1.,
                );
            }
        }
    }
}
