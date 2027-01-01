//! As duas mãos do Rudeus em volta de uma coisa. Por cima do movimento, cada braço se
//! dobra até a palma encostar nela, então o que ele pega nunca anda sozinho no ar.
use super::{buckler::within, mine::SIZE};
use bevy::prelude::*;

/// Da junta do pulso ao meio da palma: para a ponta dos dedos e para o lado que ela olha.
const PALM: Vec2 = Vec2::new(0.045 * SIZE, 0.035 * SIZE);

#[derive(Component)]
pub struct Clasp {
    rig: Entity,
    /// Braço, antebraço e mão. Primeiro os da direita.
    arms: [[Entity; 3]; 2],
    /// O meio do que ele segura, no espaço do boneco, e a distância até cada palma.
    pub hold: Option<(Vec3, f32)>,
    last: (Vec3, f32),
    k: f32,
}

/// Os ossos que `Clasp` move, na ordem em que os espera.
pub const BONES: [&str; 6] = [
    "braco_D",
    "antebraco_D",
    "mao_D",
    "braco_E",
    "antebraco_E",
    "mao_E",
];

impl Clasp {
    pub fn new(rig: Entity, bones: [Entity; 6]) -> Self {
        let [a, b, c, d, e, f] = bones;
        Self {
            rig,
            arms: [[a, b, c], [d, e, f]],
            hold: None,
            last: default(),
            k: 0.,
        }
    }
}

/// O giro que deixa o osso ao longo de `way`, com a palma virada para dentro. Nos três
/// ossos dos dois braços o X local corre da esquerda para a direita do boneco.
fn along(way: Vec3) -> Quat {
    let y = way.normalize_or(Vec3::NEG_Y);
    let x = Vec3::NEG_X.reject_from_normalized(y).normalize_or(Vec3::Z);
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

/// O cotovelo de um braço que vai de `from` a `to`, dobrado para o lado de `pole`.
fn elbow(from: Vec3, to: Vec3, upper: f32, fore: f32, pole: Vec3) -> Vec3 {
    let way = (to - from).normalize_or(Vec3::NEG_Y);
    let far = from
        .distance(to)
        .clamp((upper - fore).abs() + 0.001, (upper + fore) * 0.999);
    let ahead = (upper * upper - fore * fore + far * far) / (2. * far);
    let aside = (upper * upper - ahead * ahead).max(0.).sqrt();
    from + way * ahead + pole.reject_from_normalized(way).normalize_or(Vec3::Y) * aside
}

pub(super) fn reach(
    time: Res<Time>,
    parents: Query<&ChildOf>,
    mut clasps: Query<&mut Clasp>,
    mut places: Query<&mut Transform>,
) {
    let dt = time.delta_secs();
    for mut c in &mut clasps {
        let goal = f32::from(c.hold.is_some());
        c.k += (goal - c.k).clamp(-dt / 0.2, dt / 0.16);
        if let Some(hold) = c.hold {
            c.last = hold;
        }
        if c.k <= 0. {
            continue;
        }
        let k = c.k * c.k * (3. - 2. * c.k);
        let (at, half) = c.last;
        for (arm, side) in c.arms.into_iter().zip([-1., 1.]) {
            let seen = arm.map(|e| within(e, c.rig, &parents, &places));
            let [Some(upper), Some(fore), Some(hand)] = seen else {
                continue;
            };
            let fingers = Vec3::new(-0.22 * side, -0.2, 1.).normalize();
            let wrist = at + Vec3::X * side * (half + PALM.y) - fingers * PALM.x;
            let from = upper.translation;
            let bend = elbow(
                from,
                wrist,
                from.distance(fore.translation),
                fore.translation.distance(hand.translation),
                Vec3::new(0.7 * side, -0.8, -0.4),
            );
            let ways = [bend - from, wrist - bend, fingers];
            for (bone, way) in arm.into_iter().zip(ways) {
                let Some(above) = parents
                    .get(bone)
                    .ok()
                    .and_then(|p| within(p.0, c.rig, &parents, &places))
                else {
                    continue;
                };
                if let Ok(mut t) = places.get_mut(bone) {
                    let turned = above.rotation.inverse() * along(way);
                    t.rotation = t.rotation.slerp(turned, k).normalize();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_cotovelo_fica_a_um_braco_do_ombro_e_da_mao() {
        let (from, pole) = (Vec3::new(0.2, 1.3, 0.), Vec3::new(0.7, -0.8, -0.4));
        for to in [Vec3::new(0.3, 1., 0.35), Vec3::new(0.3, 0.9, 0.2)] {
            let e = elbow(from, to, 0.29, 0.25, pole);
            assert!((e.distance(from) - 0.29).abs() < 1e-3);
            assert!((e.distance(to) - 0.25).abs() < 1e-3);
        }
        // Longe demais, o braço só se estica.
        let e = elbow(from, from + Vec3::Z * 3., 0.29, 0.25, pole);
        assert!(e.distance(from + Vec3::Z * 0.29) < 0.05);
    }

    #[test]
    fn a_palma_olha_para_dentro() {
        let hand = along(Vec3::Z);
        assert!((hand * Vec3::Y).distance(Vec3::Z) < 1e-4);
        assert!((hand * Vec3::X).distance(Vec3::NEG_X) < 1e-4);
    }
}
