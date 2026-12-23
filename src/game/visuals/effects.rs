use super::*;
use crate::game::enemies::{BossKind, Kind};
use std::f32::consts::{PI, TAU};

#[derive(Component)]
pub(super) enum Fx {
    Shard(Vec3),
    Wave,
    Beam(Vec3),
    Trail(f32),
    Threat(Pattern),
    Guard,
}

pub(super) fn spawn(
    mut p: Painter,
    pulses: Query<(Entity, &Transform, &Pulse), Added<Pulse>>,
    shots: Query<(Entity, &Shot), Added<Shot>>,
    enemies: Query<(Entity, &Enemy), Added<Enemy>>,
    heroes: Query<(Entity, &Hero), Added<Hero>>,
    lights: Query<(), With<PointLight>>,
) {
    for (e, at, pulse) in &pulses {
        let c = pulse.color;
        p.commands.entity(e).insert(Visibility::default());
        if let Some(end) = pulse.end {
            let delta = ground(end, 1.1) - at.translation;
            let beam = p.solo(
                e,
                Box,
                GLOW | c,
                delta * 0.5,
                Vec3::splat(0.01),
                Quat::IDENTITY,
            );
            p.commands.entity(beam).insert(Fx::Beam(delta));
            continue;
        }
        let ring = p.solo(
            e,
            Hoop,
            c | GLOW | GLASS,
            Vec3::ZERO,
            Vec3::splat(0.01),
            pitch(-FRAC_PI_2),
        );
        p.commands.entity(ring).insert(Fx::Wave);
        let shards = 3 + 6 * p.settings.particles as i32 / 100;
        for i in 0..shards {
            let a = i as f32 * TAU / shards as f32;
            let spread = (0.7 + (a * 4.).sin() * 0.3) * pulse.radius.min(2.6);
            let velocity = v(
                a.sin() * spread,
                0.48 + (i % 3) as f32 * 0.25,
                a.cos() * spread,
            );
            let bit = p.solo(
                e,
                Box,
                c | GLOW,
                Vec3::ZERO,
                Vec3::splat(0.06),
                Quat::IDENTITY,
            );
            p.commands.entity(bit).insert(Fx::Shard(velocity));
        }
    }
    for (e, s) in &shots {
        let c = s.element.map(tint).unwrap_or(GOLD);
        for i in 1..=4 {
            let bit = p.solo(
                e,
                Orb,
                c | GLOW | GLASS,
                Vec3::ZERO,
                Vec3::splat(0.31 - i as f32 * 0.055),
                Quat::IDENTITY,
            );
            p.commands.entity(bit).insert(Fx::Trail(i as f32));
        }
        if s.mine && lights.iter().count() < p.settings.lights as usize {
            p.commands.spawn((
                ChildOf(e),
                PointLight {
                    color: color(c),
                    intensity: 60000.,
                    range: 6.,
                    ..default()
                },
            ));
        }
    }
    for (e, enemy) in &enemies {
        // Os outros inimigos usam `Strike`, desenhado em `props`.
        let list = match enemy.kind {
            Kind::Boss(BossKind::Caldeira) => {
                &[(Pattern::Heat, ConeArea), (Pattern::Piston, Box)][..]
            }
            Kind::Automaton => &[(Pattern::Swing, StrikeArea)][..],
            _ => &[],
        };
        for &(pattern, shape) in list {
            let part = p.solo(
                e,
                shape,
                GLASS | GLOW | super::props::DANGER,
                Vec3::ZERO,
                Vec3::ONE,
                Quat::IDENTITY,
            );
            p.commands
                .entity(part)
                .insert((Fx::Threat(pattern), Visibility::Hidden));
        }
    }
    for (e, h) in &heroes {
        if h.id == HeroId::Rudeus {
            let barrier = p.solo(
                e,
                Disc,
                GLASS | GLOW | 0x36caed,
                Vec3::ZERO,
                Vec3::splat(1.48),
                Quat::IDENTITY,
            );
            p.commands
                .entity(barrier)
                .insert((Fx::Guard, Visibility::Hidden));
        }
    }
}

pub(super) fn update(
    mut parts: Query<(&ChildOf, &Fx, &mut Transform, &mut Visibility)>,
    pulses: Query<&Pulse>,
    shots: Query<&Shot>,
    enemies: Query<&Enemy>,
    heroes: Query<&Hero>,
) {
    for (parent, kind, mut tr, mut vis) in &mut parts {
        let parent = parent.parent();
        let visible = |on| {
            if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            }
        };
        match *kind {
            Fx::Threat(pattern) => {
                let Ok(enemy) = enemies.get(parent) else {
                    continue;
                };
                *vis = visible(enemy.pattern == pattern);
                if enemy.pattern != pattern {
                    continue;
                }
                // A marca enche até o golpe, como em todos os outros ataques.
                let total = match pattern {
                    Pattern::Swing => 0.66,
                    Pattern::Heat => 1.7,
                    _ => 1.55,
                };
                let k = (1. - enemy.timer / total).clamp(0.05, 1.);
                let d = enemy.facing;
                let angle = yaw((-d.x).atan2(-d.y));
                if pattern == Pattern::Piston {
                    tr.translation = ground(d * 5. * k, 0.08);
                    tr.rotation = angle;
                    tr.scale = v(3.3, 0.01, 10. * k);
                } else {
                    tr.translation = Vec3::Y * 0.08;
                    tr.rotation = angle * pitch(-FRAC_PI_2);
                    tr.scale = Vec3::splat(if pattern == Pattern::Heat { 8. } else { 2.15 } * k);
                }
            }
            Fx::Guard => {
                let Ok(h) = heroes.get(parent) else {
                    continue;
                };
                *vis = visible(h.shield);
                tr.rotation = yaw(h.facing.x.atan2(h.facing.y));
                tr.translation = ground(h.facing * 0.76, 0.885);
            }
            Fx::Trail(i) => {
                if let Ok(s) = shots.get(parent) {
                    tr.translation = ground(-s.direction * i * 0.173, 0.);
                }
            }
            _ => {
                let Ok(pulse) = pulses.get(parent) else {
                    continue;
                };
                let t = 1. - pulse.left / 0.38;
                match *kind {
                    Fx::Beam(delta) => {
                        let width = 0.14 * (1. - t);
                        tr.scale = v(width, width, delta.length().max(0.001));
                        if let Some(d) = delta.try_normalize() {
                            tr.rotation = Quat::from_rotation_arc(Vec3::Z, d);
                        }
                    }
                    Fx::Wave => {
                        let d = 2. * pulse.radius * (1. - (1. - t).powi(3));
                        tr.scale = v(d, d, 1.);
                        *vis = visible(t < 0.78);
                    }
                    Fx::Shard(dir) => {
                        tr.translation = dir * v(t, 4. * t * (1. - t), t);
                        tr.rotation = yaw(t * TAU) * roll(t * PI);
                        tr.scale = v(0.067, 0.19, 0.067) * (1. - t);
                    }
                    _ => unreachable!(),
                }
            }
        }
    }
}
