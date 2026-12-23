use super::{
    Tick,
    campaign::{
        Progress,
        terrain::{Phase, Relic, Totem},
    },
    constructs::{ConstructBlock, ConstructRoot, grid::BlockKind},
    decay,
    enemies::{Enemy, Fallen, Kind},
    ground,
    hazards::Splash,
    magic::{Effect, Glyph},
    maps::{self, Terrain},
    tutorial::{Lock, RoomEntity, Run},
};
use avian3d::prelude::*;
use bevy::prelude::*;

#[derive(PhysicsLayer, Clone, Copy, Debug, Default)]
pub enum Layer {
    #[default]
    Environment,
    Hero,
    Enemy,
    ConstructBlock,
    Projectile,
    Sensor,
}

impl Layer {
    pub fn layers(self) -> CollisionLayers {
        let mask = match self {
            Self::Hero => LayerMask::from([
                Self::Environment,
                Self::ConstructBlock,
                Self::Enemy,
                Self::Sensor,
            ]),
            _ => LayerMask::ALL,
        };
        CollisionLayers::new(self, mask)
    }
}

pub fn ray(
    spatial: &SpatialQuery,
    origin: Vec2,
    delta: Vec2,
    height: f32,
    filter: SpatialQueryFilter,
) -> Option<RayHitData> {
    let dir = Dir3::new(ground(delta, 0.)).ok()?;
    spatial.cast_ray(ground(origin, height), dir, delta.length(), true, &filter)
}

/// Desliza por eixo no plano, sem bloquear o outro herói.
///
/// Vãos e canais não têm colisor: quem os barra é o próprio terreno.
pub fn slide(
    spatial: &SpatialQuery,
    terrain: &Terrain,
    pos: Vec2,
    delta: Vec2,
    radius: f32,
) -> Vec2 {
    let mut at = pos;
    let shape = Collider::sphere(radius);
    let filter = SpatialQueryFilter::from_mask([Layer::Environment, Layer::ConstructBlock]);
    let wedged = !terrain.fits(pos, radius);
    for step in [Vec2::X * delta.x, Vec2::Y * delta.y] {
        let next = at + step;
        let floor = terrain.fits(next, radius) || (wedged && maps::walkable(terrain.tile_at(next)));
        if step != Vec2::ZERO
            && floor
            && spatial
                .shape_intersections(&shape, ground(next, 0.48), Quat::IDENTITY, &filter)
                .is_empty()
        {
            at = next;
        }
    }
    at
}

pub fn tint(effect: Effect) -> u32 {
    use Effect::*;
    match effect {
        Fire => 0xff5626,
        Water => 0x369fff,
        Earth => 0x8ce440,
        Air => 0xf1fffa,
        Steam => 0xbecfff,
        Magma => 0xff3215,
        Blast => 0xffb32f,
        Ice => 0x51ffff,
        Roots => 0x3cab57,
        Shards => 0xcb92ff,
    }
}

#[derive(Component)]
pub struct Pulse {
    pub color: u32,
    pub radius: f32,
    pub end: Option<Vec2>,
    pub left: f32,
}

impl Pulse {
    pub fn ring(commands: &mut Commands, pos: Vec2, radius: f32, color: u32) {
        commands.spawn((
            RoomEntity,
            Self {
                color,
                radius,
                end: None,
                left: 0.38,
            },
            Transform::from_translation(ground(pos, 0.09)),
        ));
    }
    pub fn beam(commands: &mut Commands, from: Vec2, to: Vec2, color: u32) {
        commands.spawn((
            RoomEntity,
            Self {
                color,
                radius: 0.,
                end: Some(to),
                left: 0.38,
            },
            Transform::from_translation(ground(from, 1.1)),
        ));
    }
}

/// Projétil da dupla: magia de Mine, virote de torreta ou disparo aparado.
#[derive(Component)]
pub struct Shot {
    pub element: Option<Effect>,
    pub direction: Vec2,
    pub mine: bool,
    glyph: Option<Glyph>,
    damage: f32,
    speed: f32,
    pierce: bool,
    visited: Vec<Entity>,
    exclude: Vec<Entity>,
    life: f32,
    cell: Option<IVec2>,
}

impl Shot {
    fn spawn(self, commands: &mut Commands, pos: Vec2) {
        commands.spawn((
            RoomEntity,
            self,
            Visibility::default(),
            Transform::from_translation(ground(pos, 1.12)),
            Collider::sphere(0.1),
            Sensor,
            Layer::Projectile.layers(),
        ));
    }

    fn magic(d: Vec2, element: Effect, glyph: Option<Glyph>, damage: f32) -> Self {
        let swift = glyph == Some(Glyph::Swift);
        Self {
            element: Some(element),
            direction: d,
            mine: true,
            glyph,
            damage,
            speed: if swift { 21. } else { 13. },
            pierce: element == Effect::Shards || glyph == Some(Glyph::Pierce),
            visited: vec![],
            exclude: vec![],
            life: if swift { 1. } else { 1.55 },
            cell: None,
        }
    }

    pub fn spell(
        commands: &mut Commands,
        pos: Vec2,
        d: Vec2,
        element: Effect,
        glyph: Option<Glyph>,
    ) {
        match glyph {
            Some(Glyph::Split) => {
                for a in [-0.24, 0., 0.24] {
                    let d = Vec2::from_angle(a).rotate(d);
                    Self::magic(d, element, None, 15.).spawn(commands, pos);
                }
            }
            Some(Glyph::Echo) => {
                Self::magic(d, element, None, 27.).spawn(commands, pos);
                Echo::later(commands, pos, element, Repeat::Bolt(d));
            }
            _ => Self::magic(d, element, glyph, 27.).spawn(commands, pos),
        }
    }

    pub fn bolt(
        commands: &mut Commands,
        pos: Vec2,
        d: Vec2,
        element: Option<Effect>,
        exclude: Vec<Entity>,
        pierce: bool,
    ) {
        Self {
            element,
            direction: d.normalize_or_zero(),
            mine: false,
            glyph: None,
            damage: if element.is_some() { 20. } else { 12. },
            speed: 13.,
            pierce: pierce || element == Some(Effect::Shards),
            visited: vec![],
            exclude,
            life: 1.1,
            cell: None,
        }
        .spawn(commands, pos);
    }
}

/// Repetição mais fraca de uma magia, pelo glifo Eco.
#[derive(Component)]
pub struct Echo {
    left: f32,
    effect: Effect,
    repeat: Repeat,
}

#[derive(Clone, Copy)]
pub enum Repeat {
    Bolt(Vec2),
    Wave(f32),
}

impl Echo {
    pub fn later(commands: &mut Commands, pos: Vec2, effect: Effect, repeat: Repeat) {
        commands.spawn((
            RoomEntity,
            Self {
                left: if matches!(repeat, Repeat::Bolt(_)) {
                    0.24
                } else {
                    0.75
                },
                effect,
                repeat,
            },
            Transform::from_translation(ground(pos, 0.)),
        ));
    }
}

#[derive(Component)]
pub struct Field {
    pub effect: Effect,
    pub radius: f32,
    timer: f32,
    left: f32,
}

/// Efeito visível de uma magia. O `Splash` avisa o terreno do que o tocou.
pub fn burst(commands: &mut Commands, pos: Vec2, effect: Effect, radius: f32) {
    Pulse::ring(commands, pos, radius, tint(effect));
    Splash::spawn(commands, pos, effect, radius);
    if matches!(effect, Effect::Steam | Effect::Magma) {
        commands.spawn((
            RoomEntity,
            Visibility::default(),
            Field {
                effect,
                radius,
                timer: 0.,
                left: 3.,
            },
            Transform::from_translation(ground(pos, 0.06)),
        ));
    }
}

pub struct CombatPlugin;
impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (echoes, fly, fields, cleanup).chain().in_set(Tick::Impacts),
        );
    }
}

type Targets<'a> = (&'a Transform, &'a mut Enemy);

fn echoes(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut echoes: Query<(Entity, &Transform, &mut Echo)>,
    mut enemies: Query<Targets>,
) {
    for (id, t, mut echo) in &mut echoes {
        decay(&mut echo.left, time.delta_secs());
        if echo.left > 0. {
            continue;
        }
        let pos = t.translation.xz();
        match echo.repeat {
            Repeat::Bolt(d) => {
                Shot::magic(d, echo.effect, None, 16.).spawn(&mut commands, pos);
            }
            Repeat::Wave(radius) => {
                burst(&mut commands, pos, echo.effect, radius);
                for (at, mut e) in &mut enemies {
                    let d = at.translation.xz() - pos;
                    if d.length() < radius + e.radius() * 0.5 {
                        e.hit(26., Some(echo.effect), d);
                    }
                }
            }
        }
        commands.entity(id).despawn();
    }
}

fn fields(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut fields: Query<(Entity, &Transform, &mut Field)>,
    mut enemies: Query<Targets>,
) {
    let dt = time.delta_secs();
    for (e, t, mut f) in &mut fields {
        decay(&mut f.timer, dt);
        decay(&mut f.left, dt);
        if f.timer == 0. {
            for (at, mut enemy) in &mut enemies {
                if !enemy.airborne
                    && t.translation.distance(at.translation) < f.radius + enemy.radius() * 0.5
                {
                    let dmg = if f.effect == Effect::Magma { 8. } else { 4. };
                    enemy.hit(dmg, Some(f.effect), Vec2::ZERO);
                }
            }
            f.timer = 0.5;
        }
        if f.left == 0. {
            commands.entity(e).despawn();
        }
    }
}

/// Objetos do cenário que reagem a um projétil.
#[derive(bevy::ecs::system::SystemParam)]
struct Props<'w, 's> {
    terrain: Res<'w, Terrain>,
    locks: Query<
        'w,
        's,
        (
            Entity,
            &'static Transform,
            &'static Lock,
            Option<&'static Phase>,
        ),
        Without<Shot>,
    >,
    relics: Query<'w, 's, &'static Transform, (With<Relic>, Without<Shot>)>,
    totems: Query<'w, 's, (&'static Transform, &'static Totem), Without<Shot>>,
}

#[allow(clippy::too_many_arguments)]
fn fly(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut run: ResMut<Run>,
    spatial: SpatialQuery,
    props: Props,
    mut shots: Query<(Entity, &mut Transform, &mut Shot)>,
    mut enemies: Query<(Entity, &Transform, &mut Enemy), Without<Shot>>,
    blocks: Query<(&ConstructBlock, &ChildOf)>,
    roots: Query<&ConstructRoot>,
) {
    let dt = time.delta_secs();
    for (entity, mut t, mut shot) in &mut shots {
        let from = t.translation.xz();
        let delta = shot.direction * dt * shot.speed;
        t.translation += ground(delta, 0.);
        let pos = t.translation.xz();
        shot.life -= dt;
        if shot.life <= 0. {
            commands.entity(entity).despawn();
            continue;
        }
        let color = shot.element.map(tint).unwrap_or(0xffdb78);
        // Magia fria marca o chão por onde passa: congela canal e esfria gêiser.
        let cell = props.terrain.cell(pos);
        if shot.cell != Some(cell) {
            shot.cell = Some(cell);
            if let Some(effect) = shot.element.filter(|e| e.cold()) {
                Splash::spawn(&mut commands, props.terrain.center(cell), effect, 0.3);
            }
        }
        if let Some(effect) = shot.element
            && let Some((at, _)) = props
                .totems
                .iter()
                .find(|(at, t)| !t.lit && at.translation.xz().distance(pos) < 0.95)
        {
            burst(&mut commands, at.translation.xz(), effect, 0.6);
            commands.entity(entity).despawn();
            continue;
        }
        let prism = shot
            .mine
            .then(|| {
                blocks
                    .iter()
                    .filter(|(b, parent)| {
                        b.kind == BlockKind::CrystalPrism
                            && roots.get(parent.parent()).is_ok_and(|r| r.assembly <= 0.)
                    })
                    .map(|(b, _)| b.pos)
                    .chain(props.relics.iter().map(|t| t.translation.xz()))
                    .filter(|p| p.distance(pos) < 0.74)
                    .min_by(|a, b| a.distance_squared(pos).total_cmp(&b.distance_squared(pos)))
            })
            .flatten();
        if let Some(origin) = prism {
            let mut used = false;
            // Os receptores são passivos. Só o feixe refratado pode ligá-los.
            for (receiver, at, lock, phase) in &props.locks {
                if run.locks.get(lock.0) != Some(&false) || phase.is_some_and(|p| p.0 != run.step) {
                    continue;
                }
                let d = at.translation.xz() - origin;
                if d.length() > 20. {
                    continue;
                }
                let filter = SpatialQueryFilter::from_mask([Layer::Sensor, Layer::Environment]);
                let dir = Dir3::new(ground(d, 0.)).unwrap_or(Dir3::X);
                let hit = spatial.cast_ray_predicate(
                    ground(origin, 1.),
                    dir,
                    d.length() + 0.1,
                    true,
                    &filter,
                    &|e| e == receiver || (e != entity && !props.locks.contains(e)),
                );
                if hit.is_some_and(|h| h.entity == receiver) {
                    run.locks[lock.0] = true;
                    used = true;
                    Pulse::beam(&mut commands, origin, at.translation.xz(), color);
                }
            }
            if !used {
                let mut targets: Vec<_> = enemies
                    .iter()
                    .filter(|(_, _, e)| e.arrive <= 0.)
                    .map(|(e, t, _)| (e, t.translation.xz() - origin))
                    .collect();
                targets.sort_by(|a, b| a.1.length_squared().total_cmp(&b.1.length_squared()));
                for (e, d) in targets
                    .into_iter()
                    .filter(|(_, d)| {
                        ray(
                            &spatial,
                            origin,
                            *d,
                            1.,
                            SpatialQueryFilter::from_mask(Layer::Environment),
                        )
                        .is_none()
                    })
                    .take(2)
                {
                    if let Ok((_, _, mut enemy)) = enemies.get_mut(e) {
                        enemy.refract();
                        enemy.hit(shot.damage * 4. / 3., shot.element, d);
                        Pulse::beam(&mut commands, origin, origin + d, color);
                    }
                }
            }
            commands.entity(entity).despawn();
            continue;
        }
        let filter = SpatialQueryFilter::from_mask([Layer::Environment, Layer::ConstructBlock])
            .with_excluded_entities(shot.exclude.iter().copied());
        if let Some(hit) = ray(&spatial, from, delta, 1.12, filter) {
            if let Some(effect) = shot.element {
                Splash::spawn(&mut commands, from, effect, 0.5);
            }
            if shot.glyph == Some(Glyph::Ricochet) {
                shot.direction = shot.direction.reflect(hit.normal.xz().normalize_or_zero());
                shot.glyph = None;
                t.translation = ground(from, 1.12);
            } else {
                commands.entity(entity).despawn();
            }
            continue;
        }
        let wide = shot.glyph == Some(Glyph::Enlarge);
        let Some((target, _, _)) = enemies.iter().find(|(e, t, enemy)| {
            enemy.arrive <= 0.
                && !shot.visited.contains(e)
                && t.translation.xz().distance(pos)
                    < enemy.radius() + if wide { 0.64 } else { 0.26 }
        }) else {
            continue;
        };
        let aoe = shot.element == Some(Effect::Blast);
        let radius = if wide { 3. } else { 2. };
        for (e, at, mut enemy) in &mut enemies {
            if e == target || (aoe && at.translation.xz().distance(pos) < radius) {
                enemy.hit(
                    shot.damage,
                    shot.element,
                    if aoe {
                        at.translation.xz() - pos
                    } else {
                        shot.direction
                    },
                );
            }
        }
        if let Some(effect) = shot.element {
            burst(
                &mut commands,
                pos,
                effect,
                if aoe || matches!(effect, Effect::Magma | Effect::Steam) {
                    radius
                } else {
                    0.85
                },
            );
        } else {
            Pulse::ring(&mut commands, pos, 0.45, color);
        }
        shot.visited.push(target);
        if shot.glyph == Some(Glyph::Ricochet)
            && let Some(d) = enemies
                .iter()
                .filter(|(e, _, _)| !shot.visited.contains(e))
                .map(|(_, t, _)| t.translation.xz() - pos)
                .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        {
            shot.glyph = None;
            shot.direction = d.normalize_or_zero();
        } else if !shot.pierce {
            commands.entity(entity).despawn();
        }
    }
}

fn cleanup(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut pulses: Query<(Entity, &mut Pulse)>,
    enemies: Query<(Entity, &Enemy, &Transform)>,
    mut fallen: Query<(Entity, &mut Fallen)>,
    mut shop: ResMut<super::constructs::Workshop>,
    mut progress: ResMut<Progress>,
) {
    let dt = time.delta_secs();
    for (e, mut p) in &mut pulses {
        p.left -= dt;
        if p.left <= 0. {
            commands.entity(e).despawn();
        }
    }
    for (e, mut f) in &mut fallen {
        f.clock += dt;
        if f.clock > 0.8 && !matches!(f.kind, Kind::Boss(_)) {
            commands.entity(e).despawn();
        }
    }
    for (e, enemy, t) in &enemies {
        if enemy.hp <= 0. {
            commands.entity(e).despawn();
            commands.spawn((RoomEntity, Fallen::of(enemy), *t, Visibility::default()));
            shop.scrap += 3;
            let prize = enemy.kind.reward() * if enemy.elite { 2 } else { 1 };
            if prize > 0 {
                progress.fragments += prize;
            }
            Pulse::ring(&mut commands, t.translation.xz(), 1.8, 0xff8548);
        }
    }
}
