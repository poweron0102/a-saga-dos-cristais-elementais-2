pub mod companion_ai;
pub mod survival;

use super::{
    Tick,
    campaign::{
        Progress,
        terrain::{Relic, Rock},
    },
    combat::{Echo, Layer, Pulse, Repeat, Shot, burst, slide, tint},
    constructs::{ConstructBlock, ConstructRoot, Workshop, grid::BlockKind},
    decay,
    enemies::Enemy,
    ground,
    intent::{Binding, ControlMode, PlayerIntent, TacticalPing},
    magic::{CastForm, Effect, Glyph, Rune, RuneQueue},
    maps::Terrain,
    persistence::Loadout,
    tutorial::{self, RoomEntity, Run, Salvage},
};
use avian3d::prelude::*;
use bevy::prelude::*;
use survival::Vitality;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeroId {
    Rudeus,
    Mine,
}

impl HeroId {
    pub fn partner(self) -> Self {
        match self {
            Self::Rudeus => Self::Mine,
            Self::Mine => Self::Rudeus,
        }
    }
    pub fn color(self) -> u32 {
        match self {
            Self::Rudeus => 0xffc258,
            Self::Mine => 0xff80ba,
        }
    }
    fn health(self) -> f32 {
        match self {
            Self::Rudeus => 140.,
            Self::Mine => 100.,
        }
    }
}

#[derive(Component)]
pub struct Hero {
    pub id: HeroId,
    pub facing: Vec2,
    pub shield: bool,
    pub parry: f32,
    pub dashing: f32,
    pub dash_cd: f32,
    pub dash_dir: Vec2,
    pub attack: f32,
    pub attack_duration: f32,
    pub mana: f32,
    /// Mana máxima e recarga por segundo.
    pub pool: (f32, f32),
    pub runes: RuneQueue,
    pub infusion: Option<Effect>,
    pub infused_time: f32,
    pub order: Option<(TacticalPing, Vec2)>,
    pub order_time: f32,
}

pub fn spawn_duo(commands: &mut Commands, terrain: &Terrain, progress: &Progress, at: Vec2) {
    for (id, side) in [(HeroId::Rudeus, -1.), (HeroId::Mine, 1.)] {
        // Num ponto de retorno estreito, a dupla nasce mais junta.
        let x = [1., 0.6, 0.]
            .into_iter()
            .map(|d| at.x + d * side)
            .find(|x| terrain.fits(Vec2::new(*x, at.y), 0.4))
            .unwrap_or(at.x);
        let pool = progress.mana();
        commands.spawn((
            RoomEntity,
            Hero {
                id,
                facing: Vec2::NEG_Y,
                shield: false,
                parry: 0.,
                dashing: 0.,
                dash_cd: 0.,
                dash_dir: Vec2::ZERO,
                attack: 0.,
                attack_duration: 0.53,
                mana: pool.0,
                pool,
                runes: default(),
                infusion: None,
                infused_time: 0.,
                order: None,
                order_time: 0.,
            },
            Vitality::new(id.health() * progress.health()),
            PlayerIntent::default(),
            Binding::default(),
            Transform::from_xyz(x, 0., at.y),
            Visibility::default(),
            Collider::cylinder(0.4, 2.6),
            Layer::Hero.layers(),
        ));
    }
}

pub struct HeroesPlugin;
impl Plugin for HeroesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<companion_ai::Autopilot>()
            .add_systems(Update, empower.run_if(resource_changed::<Progress>))
            .add_systems(FixedUpdate, companion_ai::think.in_set(Tick::Intents))
            .add_systems(
                FixedUpdate,
                (move_heroes, support, hammer, cast)
                    .chain()
                    .in_set(Tick::Heroes),
            )
            .add_systems(
                FixedUpdate,
                consume
                    .after(Tick::Builds)
                    .before(Tick::Progress)
                    .run_if(super::simulating),
            );
    }
}

/// Melhorias compradas valem na hora.
fn empower(
    progress: Res<Progress>,
    mut heroes: Query<(&mut Hero, &mut Vitality)>,
    mut pool: ResMut<super::constructs::CargaPool>,
) {
    for (mut h, mut v) in &mut heroes {
        let max = h.id.health() * progress.health();
        if v.max != max {
            v.hp += max - v.max;
            v.max = max;
        }
        if h.pool != progress.mana() {
            h.pool = progress.mana();
        }
    }
    if pool.max != progress.charge() {
        pool.max = progress.charge();
    }
}

fn consume(mut heroes: Query<&mut PlayerIntent>) {
    for mut input in &mut heroes {
        input.consume();
    }
}

fn move_heroes(
    time: Res<Time<Fixed>>,
    spatial: SpatialQuery,
    terrain: Res<Terrain>,
    mode: Res<ControlMode>,
    enemies: Query<(&Transform, &Enemy), Without<Hero>>,
    mut heroes: Query<(&mut Hero, &mut Vitality, &mut Transform, &PlayerIntent)>,
) {
    let dt = time.delta_secs();
    for (mut h, mut v, mut t, input) in &mut heroes {
        let h = &mut *h;
        v.tick(dt);
        v.soft = !mode.human(h.id);
        for cd in [
            &mut h.parry,
            &mut h.dashing,
            &mut h.dash_cd,
            &mut h.attack,
            &mut h.infused_time,
            &mut h.order_time,
        ] {
            decay(cd, dt);
        }
        if h.infused_time == 0. {
            h.infusion = None;
        }
        if h.order_time == 0. {
            h.order = None;
        }
        if v.downed.is_some() {
            h.shield = false;
            continue;
        }
        h.mana = (h.mana + dt * h.pool.1).min(h.pool.0);
        if let Some(dir) = input.aim.try_normalize() {
            h.facing = dir;
        }
        let guard = h.id == HeroId::Rudeus && input.secondary;
        if guard && !h.shield {
            h.parry = 0.25;
        }
        h.shield = guard;
        if input.dash && h.dash_cd == 0. {
            h.dashing = 0.19;
            h.dash_cd = 1.25;
            h.dash_dir = input.movement.try_normalize().unwrap_or(h.facing);
        }
        let velocity = if h.dashing > 0. {
            h.dash_dir * 14.
        } else {
            input.movement * if h.shield { 2.5 } else { 5. }
        };
        let mut pos = slide(&spatial, &terrain, t.translation.xz(), velocity * dt, 0.36);
        if h.dashing == 0. {
            for (at, enemy) in enemies.iter().filter(|(_, e)| !e.airborne) {
                let diff = pos - at.translation.xz();
                let overlap = enemy.radius() + 0.42 - diff.length();
                if overlap > 0. {
                    let step = diff.try_normalize().unwrap_or(Vec2::X) * overlap.min(dt * 9.);
                    pos = slide(&spatial, &terrain, pos, step, 0.36);
                }
            }
        }
        t.translation = ground(pos, 0.);
    }
}

fn support(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mode: Res<ControlMode>,
    mut run: ResMut<Run>,
    mut heroes: Query<(&Hero, &Transform, &mut Vitality, &PlayerIntent)>,
) {
    let mut iter = heroes.iter_mut();
    let (Some(a), Some(b)) = (iter.next(), iter.next()) else {
        return;
    };
    let (ha, ta, mut va, ia) = a;
    let (hb, tb, mut vb, ib) = b;
    let dist = ta.translation.distance(tb.translation);
    heal(&mut commands, &mut run, ha, ta, &mut va, ia, tb, &mut vb);
    heal(&mut commands, &mut run, hb, tb, &mut vb, ib, ta, &mut va);
    let dt = time.delta_secs();
    if va.rescue(dist < 2. && ib.interact && vb.downed.is_none(), dt)
        || vb.rescue(dist < 2. && ia.interact && va.downed.is_none(), dt)
    {
        run.notify("Reanimação   •   10% de vida. Segure a cura para ajudar!");
    }
    // Jogando só, o parceiro se levanta por conta própria depois de um tempo.
    for (h, v) in [(ha, &mut va), (hb, &mut vb)] {
        if !mode.human(h.id) && v.downed.is_some_and(|t| t < 8.) {
            v.stand(0.3);
            run.notify("Seu parceiro se levantou");
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn heal(
    commands: &mut Commands,
    run: &mut Run,
    h: &Hero,
    t: &Transform,
    v: &mut Vitality,
    input: &PlayerIntent,
    other: &Transform,
    ally: &mut Vitality,
) {
    if !input.heal_self && !input.heal_ally {
        return;
    }
    if input.heal_ally && t.translation.distance(other.translation) > 6. {
        run.notify("Aproxime-se para curar seu aliado");
        return;
    }
    if v.heal(input.heal_ally.then_some(ally)) {
        let pos = if input.heal_ally { other } else { t }.translation.xz();
        Pulse::ring(
            commands,
            pos,
            1.6,
            if h.id == HeroId::Rudeus {
                0xffd470
            } else {
                0xff82ec
            },
        );
        Pulse::ring(commands, pos, 0.95, 0x6effb4);
    }
}

fn hammer(
    mut commands: Commands,
    mut heroes: Query<(&mut Hero, &Transform, &Vitality, &PlayerIntent)>,
    mut enemies: Query<(&Transform, &mut Enemy)>,
    mut salvage: Query<(Entity, &Transform, &mut Salvage)>,
    mut rocks: Query<(&Transform, &mut Rock)>,
    run: Res<Run>,
    mut progress: ResMut<Progress>,
    mut shop: ResMut<Workshop>,
    mut blocks: Query<(&ChildOf, &mut ConstructBlock)>,
    mut roots: Query<&mut ConstructRoot>,
) {
    let Some((mut h, t, _, _)) = heroes.iter_mut().find(|(h, _, v, i)| {
        h.id == HeroId::Rudeus && v.downed.is_none() && i.primary && h.attack == 0. && !h.shield
    }) else {
        return;
    };
    h.attack = h.attack_duration;
    let pos = t.translation.xz();
    let center = pos + h.facing * 1.25;
    let radius = if h.infusion == Some(Effect::Blast) {
        2.5
    } else {
        1.38
    };
    if let Some(effect) = h.infusion {
        burst(&mut commands, center, effect, radius);
    } else {
        Pulse::ring(&mut commands, center, 1.06, 0xffc372);
    }
    for (at, mut e) in &mut enemies {
        if !e.airborne && at.translation.xz().distance(center) < radius + e.radius() * 0.6 {
            e.hit(
                if h.infusion.is_some() { 53. } else { 36. },
                h.infusion,
                h.facing,
            );
            shop.scrap += 1;
        }
    }
    for (e, t, mut item) in &mut salvage {
        if t.translation.xz().distance(center) < radius {
            item.0 -= 36.;
            if item.0 <= 0. {
                commands.entity(e).despawn();
                shop.scrap += 5;
                if run.room >= 10 {
                    progress.fragments += 2;
                }
            }
        }
    }
    for (t, mut rock) in &mut rocks {
        if t.translation.xz().distance(center) < radius + 0.9 {
            rock.hp -= 36.;
        }
    }
    for (parent, mut block) in &mut blocks {
        if block.pos.distance(center) < radius {
            block.hp = (block.hp + 25.).min(block.kind.spec().hp);
            if let Ok(mut root) = roots.get_mut(parent.parent()) {
                decay(&mut root.assembly, 0.6);
            }
        }
    }
}

/// Consultas de `cast` que não mudam durante o lançamento.
#[derive(bevy::ecs::system::SystemParam)]
struct Spellbook<'w, 's> {
    gear: Res<'w, Loadout>,
    progress: Res<'w, Progress>,
    roots: Query<'w, 's, &'static ConstructRoot>,
    relics: Query<'w, 's, &'static Transform, With<Relic>>,
}

type Caster<'a> = (&'a mut Hero, &'a Transform, &'a Vitality, &'a PlayerIntent);

fn cast(
    mut commands: Commands,
    mut heroes: Query<Caster>,
    mut enemies: Query<(&Transform, &mut Enemy)>,
    mut run: ResMut<Run>,
    book: Spellbook,
    mut blocks: Query<(&ChildOf, &mut ConstructBlock)>,
) {
    use CastForm::*;
    let mut iter = heroes.iter_mut();
    let (Some(a), Some(b)) = (iter.next(), iter.next()) else {
        return;
    };
    let ((mut mine, t, v, i), (mut ally, other, _, _)) = if a.0.id == HeroId::Mine {
        (a, b)
    } else {
        (b, a)
    };
    if v.downed.is_some() {
        return;
    }
    if let Some(r) = i.selection.and_then(|n| Rune::ALL.get(n)) {
        mine.runes.push(*r);
    }
    if mine.attack > 0. {
        return;
    }
    let (form, cost) = if i.special {
        (Infusion, 18.)
    } else if i.secondary {
        (Area, 24.)
    } else if i.primary {
        (Projectile, 9.)
    } else {
        return;
    };
    if mine.mana < cost {
        return;
    }
    let pos = t.translation.xz();
    let effect = mine.runes.effect(book.gear.book.favorite);
    let glyph = book.gear.book.glyphs[form as usize]
        .filter(|g| run.upgraded && book.progress.glyphs().contains(g));
    let wide = glyph == Some(Glyph::Enlarge);
    let bounce = glyph == Some(Glyph::Ricochet);
    let facing = mine.facing;
    match form {
        Projectile => {
            let dir = blocks
                .iter()
                .filter(|(_, b)| b.kind == BlockKind::CrystalPrism)
                .map(|(_, b)| b.pos)
                .chain(book.relics.iter().map(|t| t.translation.xz()))
                .map(|p| p - pos)
                .filter(|d| {
                    d.length() < 13.
                        && d.normalize_or_zero().dot(facing) > 0.86
                        && (d.length() - i.distance).abs() < 3.5
                })
                .min_by(|a, b| {
                    a.distance_squared(facing * i.distance)
                        .total_cmp(&b.distance_squared(facing * i.distance))
                })
                .map_or(facing, |d| d.normalize_or_zero());
            Shot::spell(&mut commands, pos, dir, effect, glyph);
        }
        Area => {
            let radius = if wide { 5.2 } else { 3.4 };
            if run.room == 3 && run.plate && pos.length() < radius {
                tutorial::engage(&mut commands, &mut run);
            }
            burst(&mut commands, pos, effect, radius);
            let mut extra = None;
            for (t, mut e) in &mut enemies {
                let d = t.translation.xz() - pos;
                if d.length() < radius + e.radius() * 0.5 {
                    // Atravessar ignora escudos e a blindagem das placas.
                    if glyph == Some(Glyph::Pierce) {
                        e.melted = e.melted.max(0.05);
                    }
                    e.hit(43., Some(effect), d);
                } else if bounce && d.length() < radius + 4. {
                    extra = Some(d);
                }
            }
            if let Some(d) = extra {
                Shot::spell(&mut commands, pos, d.normalize_or_zero(), effect, None);
            }
            match glyph {
                Some(Glyph::Echo) => {
                    Echo::later(&mut commands, pos, effect, Repeat::Wave(radius));
                }
                Some(Glyph::Split) => {
                    for i in 0..4 {
                        let d =
                            Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_2).rotate(facing);
                        Shot::spell(&mut commands, pos, d, effect, None);
                    }
                }
                _ => {}
            }
        }
        Infusion => {
            let range = if wide { 11. } else { 7.5 };
            let mut targets: Vec<_> = blocks
                .iter()
                .filter(|(_, b)| {
                    let d = b.pos - pos;
                    d.length() < range
                        && (d.normalize_or_zero().dot(facing) > 0.55 || d.length() < 2.5)
                })
                .map(|(parent, b)| (parent.parent(), b.coord, b.pos))
                .collect();
            let score = |p: Vec2| p.distance_squared(pos + facing * i.distance.min(range));
            targets.sort_by(|a, b| score(a.2).total_cmp(&score(b.2)));
            let target = targets.first().copied();
            // Dividir alcança também a segunda estrutura mais próxima da mira.
            let second = target.and_then(|(first, ..)| {
                targets
                    .iter()
                    .copied()
                    .find(|(e, ..)| glyph == Some(Glyph::Split) && *e != first)
            });
            for (entity, coord, p) in target.into_iter().chain(second) {
                let Ok(root) = book.roots.get(entity) else {
                    continue;
                };
                let connected = root.grid.connected(coord);
                for (parent, mut block) in &mut blocks {
                    if parent.parent() == entity && connected.contains(&block.coord) {
                        block.element = Some(effect);
                        block.remaining = if glyph == Some(Glyph::Echo) { 24. } else { 12. };
                        block.haste = glyph == Some(Glyph::Swift);
                        block.pierce = glyph == Some(Glyph::Pierce);
                        if run.room == 2
                            && run.locks == [true; 2]
                            && block.kind == BlockKind::MiniBallista
                        {
                            run.infused = true;
                        }
                    }
                }
                Pulse::beam(&mut commands, pos, p, tint(effect));
                run.notify(format!("Estrutura infundida   •   {}", effect.name()));
            }
            if target.is_none() && pos.distance(other.translation.xz()) > range {
                run.notify("Mire em uma estrutura ou aproxime-se de Rudeus");
                return;
            }
            if (target.is_none() || bounce) && pos.distance(other.translation.xz()) <= range {
                ally.infusion = Some(effect);
                ally.infused_time = 12.;
                Pulse::beam(&mut commands, pos, other.translation.xz(), tint(effect));
                run.notify(format!("Martelo infundido   •   {}", effect.name()));
            }
        }
    }
    mine.mana -= cost;
    let rush = if glyph == Some(Glyph::Swift) {
        0.62
    } else {
        1.
    };
    mine.attack_duration = if form == Projectile { 0.38 } else { 0.72 } * rush;
    mine.attack = mine.attack_duration;
    mine.runes = default();
}
