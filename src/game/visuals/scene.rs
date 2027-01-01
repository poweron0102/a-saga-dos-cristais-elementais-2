use super::art::{Shape::*, *};
use bevy::prelude::*;

#[derive(Component)]
pub struct Title;
#[derive(Component)]
pub struct Chest;
#[derive(Component)]
pub struct Door;
#[derive(Component)]
pub struct Receptor(pub usize);
#[derive(Component)]
pub struct Spark(Vec3);

/// Fagulhas soltas no ar, que sobem devagar, nestas cores.
pub(super) fn sparks(p: &mut Painter, root: Entity, count: i32, spread: Vec2, inks: &[u32]) {
    for i in 0..count {
        let seed = i as f32;
        let at = v(
            (seed * 9.137).sin() * spread.x,
            (seed * 3.18).cos() * 2. + 2.,
            (seed * 1.7).sin() * spread.y,
        );
        let e = p.solo(
            root,
            Orb,
            GLOW | inks[i as usize % inks.len()],
            at,
            Vec3::splat(0.024 + (i % 5) as f32 * 0.007),
            Quat::IDENTITY,
        );
        p.commands.entity(e).insert(Spark(at));
    }
}

pub fn ambience(time: Res<Time>, mut sparks: Query<(&Spark, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (s, mut tr) in &mut sparks {
        tr.translation.y = (s.0.y + t * 0.38).rem_euclid(5.) - 1.;
        tr.translation.x = s.0.x + 0.25 * (s.0.z + t).sin();
    }
}
