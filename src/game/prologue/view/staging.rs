//! As coisas de uma cena: o baú que se abre e o que os dois pegam e largam.
use super::{Stage, actors::Troupe};
use crate::game::{
    prologue::cutscene::Thing,
    rules::{RUDEUS, land::SCALE, parts::Part},
    visuals::{
        Look,
        art::{Painter, pitch},
        machines::{self, Links},
        scenery,
    },
};
use bevy::prelude::*;

/// O que já está montado: a raiz e a tampa do baú.
#[derive(Default)]
pub struct Set {
    chest: Option<(Entity, Entity)>,
    relic: Option<Entity>,
    meal: Option<Entity>,
}

/// Até onde a tampa abre.
const WIDE: f32 = 2.2;

pub fn dress(
    stage: Res<Stage>,
    troupe: Res<Troupe>,
    mut p: Painter,
    mut set: Local<Set>,
    mut places: Query<(&mut Transform, Option<&mut Look>)>,
) {
    let g = stage.game();
    let mut seen = [false; 3];
    for piece in &g.pieces {
        // Na mão, acompanha o boneco, que anda entre um passo e outro das regras.
        let hero = g.grasp.at.filter(|_| piece.held).zip(troupe.hero(RUDEUS));
        let hand = hero.and_then(|(at, e)| Some((at, *places.get(e).ok()?.0)));
        let (at, spin) = match hand {
            Some((at, hero)) => (hero.transform_point(at), hero.rotation),
            None => (piece.at * SCALE, Quat::IDENTITY),
        };
        let root = match piece.thing {
            Thing::Meal => {
                seen[2] = true;
                *set.meal.get_or_insert_with(|| {
                    let root = p.actor(stage.root, at, Quat::IDENTITY);
                    for x in [-0.55, 0.55] {
                        super::indoors::bowl(&mut p, root, Vec3::X * x, true);
                    }
                    root.entity
                })
            }
            Thing::Chest(open) => {
                seen[0] = true;
                let (root, lid) = *set.chest.get_or_insert_with(|| {
                    let root = p.actor(stage.root, at, Quat::IDENTITY);
                    let lid = scenery::coffer(&mut p, root);
                    (root.entity, lid)
                });
                if let Ok((mut t, _)) = places.get_mut(lid) {
                    t.rotation = pitch(-open * WIDE);
                }
                root
            }
            Thing::Relic => {
                seen[1] = true;
                let root = *set.relic.get_or_insert_with(|| {
                    let root = p.actor(stage.root, at, Quat::IDENTITY);
                    let inside = p.nest(root, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.55));
                    machines::part(&mut p, inside, Part::Reliquary, &Links::default());
                    root.entity
                });
                if let Ok((mut t, _)) = places.get_mut(root) {
                    (t.translation, t.rotation) = (at, spin);
                }
                root
            }
        };
        if let Ok((_, Some(mut look))) = places.get_mut(root) {
            let lit = p.lamps.sample(at + Vec3::Y * 0.4);
            if look.lit != lit {
                look.lit = lit;
            }
        }
    }
    if !seen[0]
        && let Some((e, _)) = set.chest.take()
    {
        p.commands.entity(e).despawn();
    }
    if !seen[1]
        && let Some(e) = set.relic.take()
    {
        p.commands.entity(e).despawn();
    }
    if !seen[2]
        && let Some(e) = set.meal.take()
    {
        p.commands.entity(e).despawn();
    }
    p.flush();
}
