//! A ponta do cajado da Mine, de onde a magia aparece. As regras soltam a forma do meio
//! do corpo, e é por ali que ela acerta. Aqui só a imagem muda: ela surge na ponta no fim do
//! bote e segue de lá, reta, até se juntar ao caminho das regras.
use super::{
    Body, Pose, Stage,
    actors::{LAUNCH, Lead},
    canvas::Ink,
    fx::{Swarm, glow_of},
};
use crate::game::rules::{Cast, MINE, Shape, TICK, land::SCALE, spell::Effect};
use bevy::{platform::collections::HashMap, prelude::*};

/// O meio do cristal, a partir do osso do cajado, na medida do arquivo.
const GEM: Vec3 = Vec3::new(0., 0.5, 0.);
/// Em quantos passos, no mínimo e no máximo, o Dardo se junta ao caminho das regras.
const MERGE: (f32, f32) = (1.5, 4.);

#[derive(Resource, Default)]
pub struct Wand {
    /// Onde a ponta está, em blocos. Só falta enquanto o modelo não abriu.
    tip: Option<Vec3>,
    /// Quanto cada Dardo saiu longe do caminho das regras, e com que idade.
    shots: HashMap<u32, (Vec3, f32)>,
    /// Clarão que espera o fim do bote: quanto falta, onde seria sem cajado e a cor.
    flash: Option<(f32, Vec3, Effect)>,
}

/// Um Dardo como ele aparece: lugar, velocidade e o tamanho do rastro.
pub struct Flight {
    pub at: Vec3,
    pub way: Vec3,
    pub tail: f32,
}

/// Idade da forma neste quadro, entre o passo passado e este.
fn age(stage: &Stage, c: &Cast) -> f32 {
    (c.t - TICK * (1. - stage.alpha)).max(0.)
}

fn seen(stage: &Stage, c: &Cast) -> Vec3 {
    let now = Pose {
        at: c.pos(),
        angle: 0.,
    };
    stage.seen(Body::Cast(c.id), now).0
}

/// Quanto do desvio ainda resta, e quanto ele encolhe por segundo.
fn fade(age: f32, from: f32, speed: f32, aimed: f32) -> (f32, f32) {
    let lasts = (aimed.clamp(MERGE.0, MERGE.1) / speed - from).max(0.05);
    let left = 1. - (age - from) / lasts;
    if left > 0. {
        (left, 1. / lasts)
    } else {
        (0., 0.)
    }
}

impl Wand {
    pub fn spark(&mut self, p: Vec3, e: Effect) {
        self.flash = Some((LAUNCH, p, e));
    }

    /// Antes do fim do bote ele ainda não aparece: o cajado está no meio do gesto.
    pub fn dart(&self, stage: &Stage, c: &Cast) -> Option<Flight> {
        const TAIL: f32 = 1.7;
        let at = seen(stage, c);
        let speed = match c.shape {
            Shape::Dart { speed, .. } => speed,
            _ => 0.,
        };
        let way = Vec3::new(c.dir.x, 0., c.dir.y) * speed * SCALE;
        let plain = Flight {
            at,
            way,
            tail: TAIL,
        };
        if self.tip.is_none() || !c.by_hand() {
            return Some(plain);
        }
        let age = age(stage, c);
        let &(off, from) = self.shots.get(&c.id)?;
        let (left, rate) = fade(age, from, speed, c.aimed());
        let way = way - off * rate;
        Some(Flight {
            at: at + off * left,
            way,
            // O rastro não passa para trás da ponta de onde saiu.
            tail: ((age - from) * way.length()).min(TAIL),
        })
    }

    /// De onde o Sopro sai e para onde vai, com o alcance no tamanho. Antes do fim do
    /// bote ele ainda não aparece.
    pub fn breath(&self, stage: &Stage, c: &Cast, reach: f32) -> Option<(Vec3, Vec3)> {
        let at = seen(stage, c);
        let way = Vec3::new(c.dir.x, 0., c.dir.y) * reach;
        match self.tip.filter(|_| c.by_hand()) {
            Some(_) if age(stage, c) < LAUNCH => None,
            Some(tip) => Some((tip, at + way - tip)),
            None => Some((at, way)),
        }
    }
}

pub fn track(
    time: Res<Time>,
    stage: Res<Stage>,
    leads: Query<&Lead>,
    places: TransformHelper,
    mut wand: ResMut<Wand>,
    mut swarm: ResMut<Swarm>,
) {
    let g = stage.game();
    let wand = &mut *wand;
    wand.tip = leads
        .iter()
        .find(|l| l.who == MINE)
        .and_then(|l| places.compute_global_transform(l.wand?).ok())
        .map(|t| t.transform_point(GEM));
    let casts = &g.world.casts;
    wand.shots.retain(|id, _| casts.iter().any(|c| c.id == *id));
    if let Some(tip) = wand.tip {
        for c in casts.iter().filter(|c| c.by_hand()) {
            let age = age(&stage, c);
            if age >= LAUNCH {
                let off = tip - seen(&stage, c);
                wand.shots.entry(c.id).or_insert((off, age));
            }
        }
    }
    if let Some((left, p, e)) = &mut wand.flash {
        *left -= if stage.halted { 0. } else { time.delta_secs() };
        if *left <= 0. {
            let at = wand.tip.unwrap_or(*p * SCALE);
            swarm.burst(at, *e, 0.5);
            swarm.ripple(at, 0.9, 0.25, 0.3, Ink::lit(glow_of(*e), 1.4), 0.6);
            wand.flash = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dart_leaves_the_tip_and_joins_the_path_of_the_rules() {
        let speed = 10.5;
        for aimed in [0.2, 1., 3., 12.] {
            assert_eq!(fade(LAUNCH, LAUNCH, speed, aimed).0, 1., "sai da ponta");
            let half = fade(LAUNCH + 0.02, LAUNCH, speed, aimed).0;
            assert!(half > 0. && half < 1.);
            let far = MERGE.1 / speed + 0.01;
            assert_eq!(
                fade(far, LAUNCH, speed, aimed),
                (0., 0.),
                "chega no caminho"
            );
        }
        // Com o alvo a 3 passos, junta-se bem em cima dele.
        assert!(fade(3. / speed - 0.005, LAUNCH, speed, 3.).0 > 0.);
        assert_eq!(fade(3. / speed + 0.001, LAUNCH, speed, 3.).0, 0.);
    }
}
