pub mod art;
pub mod buckler;
#[cfg(feature = "lab")]
pub mod cast;
pub mod clasp;
pub mod creatures;
pub mod dungeon;
mod effects;
pub mod foes;
#[cfg(feature = "lab")]
pub mod gallery;
pub mod liquids;
pub mod machines;
pub mod mine;
pub mod models;
pub mod motion;
pub mod outline;
mod props;
#[cfg(feature = "lab")]
pub mod relief;
pub mod scene;
pub mod scenery;
pub mod surfaces;
pub mod title;
pub mod title_cast;
mod village;

use super::{
    GameState,
    combat::{Field, Pulse, Shot, tint},
    constructs::{ConstructBlock, ConstructRoot, UNIT, Workshop, offset, placement},
    enemies::{Enemy, Pattern},
    ground,
    heroes::{Hero, HeroId, survival::Vitality},
    intent::{ControlMode, PlayerIntent},
    maps::Terrain,
    persistence::Loadout,
    tutorial::{LOCKS, Run, Salvage},
};
use art::{Joint, Shape::*, *};
use bevy::{mesh::MeshTag, prelude::*};
use std::f32::consts::FRAC_PI_2;
use surfaces::Gloss;

pub struct VisualPlugin;
impl Plugin for VisualPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(feature = "lab")]
        app.add_systems(
            Update,
            gallery::show
                .after(title::sway)
                .run_if(in_state(GameState::MainMenu)),
        );
        app.add_plugins((surfaces::plugin, title_cast::plugin, buckler::plugin))
            .init_resource::<Lamps>()
            .add_systems(PostUpdate, (light_actors, apply_looks, wear_looks).chain())
            .add_systems(
                OnEnter(GameState::MainMenu),
                (art::setup.run_if(run_once), title::title).chain(),
            )
            .add_systems(OnExit(GameState::MainMenu), title::leave)
            .add_systems(
                Update,
                // A vitrine do laboratório tira o cenário e fica com a câmera.
                title::sway.run_if(
                    in_state(GameState::MainMenu).and_then(any_with_component::<scene::Title>),
                ),
            )
            .add_systems(
                Update,
                scene::ambience.run_if(in_state(GameState::MainMenu).xor(super::simulating)),
            )
            .add_systems(Update, motion::animate)
            .add_systems(
                Update,
                (effects::spawn, effects::update)
                    .chain()
                    .run_if(super::simulating),
            )
            .add_systems(
                Update,
                (props::build, props::update, village::gems)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                (
                    dungeon::rooms,
                    (dungeon::animate, dungeon::flicker),
                    (liquids::animate, liquids::ebb),
                    dungeon::guide,
                    models,
                    mechanisms,
                    signals,
                    telegraphs,
                    construction,
                    hologram,
                    fade,
                )
                    .run_if(in_state(GameState::Playing)),
            );
    }
}

#[derive(Component)]
struct Model(Entity);
#[derive(Component)]
struct BlockModel(Entity);
/// Some com pontilhado quando fica na frente de um herói.
#[derive(Component, Default)]
struct Occluder {
    amount: f32,
    scenery_height: f32,
    /// Meia largura do que encobre. Zero usa a largura de uma célula.
    reach: f32,
}

/// Estado visual de um modelo, enviado às malhas dele num único inteiro.
#[derive(Component, Default, Clone, PartialEq)]
pub struct Look {
    pub fade: f32,
    pub flash: f32,
    /// 1 gelo, 2 calor, 3 vapor, 4 vida.
    pub kind: u32,
    pub force: f32,
    pub lit: Vec3,
    /// Quanto o rosto cora. Só vale para personagem com ossos.
    pub blush: f32,
}

/// Uma parte de 0 a 1, em `n` degraus.
fn bits(part: f32, n: u32) -> u32 {
    ((part.clamp(0., 1.) * n as f32).round() as u32).min(n)
}

impl Look {
    fn tag(&self) -> u32 {
        self.pack(bits(self.fade, 11))
    }
    /// Quem tem ossos nunca fica pontilhado: nos mesmos 4 bits vai o corado.
    fn worn_tag(&self) -> u32 {
        self.pack(bits(self.blush, 15))
    }
    fn pack(&self, low: u32) -> u32 {
        let lit = self.lit / 1.6;
        bits(self.flash, 15) << 4
            | self.kind << 8
            | bits(self.force, 15) << 12
            | bits(lit.z, 31) << 16
            | bits(lit.y, 63) << 21
            | bits(lit.x, 31) << 27
            | low
    }
}

/// Personagens recebem a mesma luz assada do cenário, avaliada na CPU.
fn light_actors(
    lamps: Res<Lamps>,
    settings: Res<super::settings::Settings>,
    actors: Query<(&GlobalTransform, Option<&Enemy>)>,
    mut looks: Query<(&Model, &mut Look)>,
) {
    for (model, mut look) in &mut looks {
        let Ok((at, enemy)) = actors.get(model.0) else {
            continue;
        };
        let mut next = look.clone();
        next.lit = lamps.sample(at.translation() + Vec3::Y * 0.9);
        if let Some(e) = enemy {
            next.flash = match (settings.flashes, e.boss) {
                (false, _) => 0.,
                (_, true) => e.flash / 0.11 * 0.3,
                _ => e.flash / 0.11 * 0.8,
            };
            (next.kind, next.force) = if e.frozen > 0. {
                (1, 0.85)
            } else if e.melted > 0. {
                (2, 0.45)
            } else if e.steam > 0. {
                (3, 0.5)
            } else if e.roots > 0. {
                (4, 0.4)
            } else {
                (0, 0.)
            };
            // O chefe mostra o estado sem perder as próprias cores.
            if e.boss {
                next.force *= 0.45;
            }
        }
        if *look != next {
            *look = next;
        }
    }
}

pub type Skins<'w, 's> = Query<
    'w,
    's,
    (
        &'static Skin,
        &'static mut MeshTag,
        &'static mut MeshMaterial3d<Gloss>,
    ),
>;

/// O mesmo estado, para os personagens com ossos.
pub fn wear_looks(looks: Query<&Look>, mut worn: Query<(&mine::Worn, &mut MeshTag)>) {
    for (rig, mut tag) in &mut worn {
        if let Ok(look) = looks.get(rig.0) {
            let value = look.worn_tag();
            if tag.value != value {
                tag.value = value;
            }
        }
    }
}

pub fn apply_looks(art: Option<Res<Art>>, looks: Query<Ref<Look>>, mut skins: Skins) {
    let Some(art) = art else {
        return;
    };
    for (skin, mut tag, mut material) in &mut skins {
        let Ok(look) = looks.get(skin.0) else {
            continue;
        };
        let value = look.tag();
        if tag.value != value {
            tag.value = value;
        }
        if material.0 != art.glass {
            let wanted = if value & 15 == 0 {
                &art.opaque
            } else {
                &art.faded
            };
            if material.0 != *wanted {
                material.0 = wanted.clone();
            }
        }
    }
}

fn models(
    mut p: Painter,
    heroes: Query<(Entity, &Hero), Added<Hero>>,
    enemies: Query<(Entity, &Enemy), Added<Enemy>>,
    blocks: Query<(Entity, &ConstructBlock), Added<ConstructBlock>>,
    crates: Query<Entity, Added<Salvage>>,
    shots: Query<(Entity, &Shot), Added<Shot>>,
    fields: Query<(Entity, &Field), Added<Field>>,
) {
    for (entity, h) in &heroes {
        let model = p.actor(entity, Vec3::ZERO, Quat::IDENTITY);
        models::hero(&mut p, model, h.id);
        p.commands
            .entity(model.entity)
            .insert((Model(entity), motion::Motion::default()));
        let arrow = p.node(entity, Vec3::ZERO, Quat::IDENTITY);
        p.commands
            .entity(arrow.entity)
            .insert((dungeon::Guide, Visibility::Hidden));
        for side in [-1., 1.] {
            p.part(
                arrow,
                Box,
                GLOW | 0x54ffac,
                v(side * 0.14, 0., 0.),
                v(0.095, 0.045, 0.42),
                yaw(-side * 0.78),
            );
        }
        ground_shadow(&mut p, entity, 0.95);
    }
    for (entity, enemy) in &enemies {
        let m = p.actor(entity, Vec3::ZERO, Quat::IDENTITY);
        p.commands
            .entity(m.entity)
            .insert((Model(entity), motion::Motion::default()));
        if enemy.boss {
            p.commands.entity(m.entity).insert(Occluder::default());
        }
        foes::paint(&mut p, m, enemy.kind, enemy.affinity, enemy.elite);
        ground_shadow(&mut p, entity, enemy.radius() * 2.2);
    }
    for (e, b) in &blocks {
        let m = p.actor(e, Vec3::ZERO, Quat::IDENTITY);
        models::block(&mut p, m, b.kind);
        p.commands
            .entity(m.entity)
            .insert((BlockModel(e), Occluder::default()));
    }
    for e in &crates {
        models::crate_box(&mut p, e);
    }
    for (e, shot) in &shots {
        let c = shot.element.map(tint).unwrap_or(GOLD);
        let size = if shot.mine { 0.375 } else { 0.22 };
        p.solo(
            e,
            Orb,
            c | GLOW,
            Vec3::ZERO,
            Vec3::splat(size),
            Quat::IDENTITY,
        );
        p.solo(
            e,
            Halo,
            c | GLOW | GLASS,
            Vec3::ZERO,
            Vec3::splat(size * 5.),
            billboard(),
        );
    }
    for (e, field) in &fields {
        p.solo(
            e,
            Disc,
            GLASS | tint(field.effect),
            Vec3::ZERO,
            Vec3::splat(field.radius * 2.),
            pitch(-FRAC_PI_2),
        );
    }
    p.flush();
}

/// Mancha escura sob o personagem. Dá apoio ao chão mesmo sem mapa de sombras.
fn ground_shadow(p: &mut Painter, entity: Entity, d: f32) {
    p.solo(
        entity,
        Halo,
        0x01030a | GLASS,
        Vec3::Y * 0.035,
        v(d * 1.5, d * 1.5, 1.),
        pitch(-FRAC_PI_2),
    );
}

type Mechanism<'a> = (
    &'a mut Visibility,
    Has<scene::Door>,
    Has<scene::Chest>,
    Option<&'a scene::Receptor>,
);

fn mechanisms(run: Res<Run>, mut objects: Query<Mechanism>) {
    for (mut visible, door, chest, lock) in &mut objects {
        if !door && !chest && lock.is_none() {
            continue;
        }
        let hide = (door && run.cleared)
            || (chest && run.upgraded)
            || lock.is_some_and(|l| run.locks.get(l.0) == Some(&true));
        visible.set_if_neq(if hide {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

fn circle(g: &mut Gizmos, at: Vec3, r: f32, c: u32) {
    g.circle(Isometry3d::new(at, pitch(-FRAC_PI_2)), r, color(c));
}

fn signals(
    mut g: Gizmos,
    heroes: Query<(&Transform, &Hero, &Vitality)>,
    mode: Res<ControlMode>,
    run: Res<Run>,
    terrain: Res<Terrain>,
    fields: Query<(&Transform, &Field)>,
) {
    for (t, h, v) in &heroes {
        let pos = t.translation + Vec3::Y * 0.085;
        let c = h.id.color();
        circle(&mut g, pos, 0.66, c);
        if mode.human(h.id) {
            circle(&mut g, pos, 0.736, c);
            let d = ground(h.facing, 0.);
            for sign in [-1., 1.] {
                g.line(
                    pos + d * 1.15,
                    pos + d * 0.86 + ground(h.facing.perp() * sign * 0.18, 0.),
                    color(c),
                );
            }
        }
        if h.shield {
            let d = ground(h.facing, 0.);
            let center = pos + d * 0.76 + Vec3::Y * 0.8;
            g.circle(
                Isometry3d::new(center, Quat::from_rotation_arc(Vec3::Z, d)),
                0.75,
                color(if h.parry > 0. { 0xffffff } else { AQUA }),
            );
        }
        if let Some(effect) = h.infusion {
            circle(&mut g, pos + Vec3::Y * 0.32, 0.82, tint(effect));
        }
        if v.downed.is_some() {
            circle(&mut g, pos, 1.26, 0xff3322);
        }
    }
    for (t, f) in &fields {
        circle(&mut g, t.translation, f.radius, tint(f.effect));
    }
    if run.cleared {
        for h in [0.1, 0.3, 0.5] {
            circle(&mut g, ground(terrain.gate, h), 1.22, 0x54ffab);
        }
    }
    for (i, at) in LOCKS.into_iter().enumerate() {
        if run.room == 2 && run.locks[i] {
            circle(&mut g, ground(at, 0.65), 0.66, 0x52ffaa);
        }
    }
}

fn telegraphs(mut g: Gizmos, enemies: Query<(&Transform, &Enemy)>) {
    use Pattern::*;
    for (at, e) in &enemies {
        let pos = at.translation + Vec3::Y * 0.095;
        let red = 0xffffff;
        let bar = at.translation + Vec3::Y * 1.91;
        if !e.boss && e.kind != super::enemies::Kind::Dummy && e.arrive <= 0. {
            let right = ground(super::camera::relative(Vec2::X), 0.);
            let a = bar - right * 0.56;
            for y in [0., 0.036, 0.072] {
                g.line(
                    a + Vec3::Y * y,
                    bar + right * 0.56 + Vec3::Y * y,
                    color(DARK),
                );
                g.line(
                    a + Vec3::Y * (y + 0.009),
                    a + right * 1.12 * (e.hp / e.max).max(0.) + Vec3::Y * (y + 0.009),
                    color(0xff634c),
                );
            }
        }
        if e.frozen > 0. || e.roots > 0. {
            circle(
                &mut g,
                pos,
                e.radius() + 0.33,
                if e.frozen > 0. { AQUA } else { 0x86fa52 },
            );
        }
        match e.pattern {
            Swing | Heat => {
                let (angle, radius) = if e.pattern == Swing {
                    ((-0.4_f32 / 2.15).acos(), 2.15)
                } else {
                    (0.75_f32.acos(), 8.)
                };
                let edge = |i: i32| {
                    pos + ground(
                        Vec2::from_angle(angle * i as f32 / 24.).rotate(e.facing) * radius,
                        0.,
                    )
                };
                for i in -24..24 {
                    g.line(edge(i), edge(i + 1), color(red));
                }
                if e.pattern == Swing {
                    g.line(edge(-24), edge(24), color(red));
                } else {
                    for i in [-24, 24] {
                        g.line(pos, edge(i), color(red));
                    }
                }
            }
            Piston => {
                for side in [-1., 1.] {
                    let a = pos + ground(e.facing.perp(), 0.) * side * 1.65;
                    g.line(a, a + ground(e.facing, 0.) * 10., color(red));
                }
            }
            Overheat | Stunned => {
                for radius in [1.65, 1.86, 2.04] {
                    circle(
                        &mut g,
                        pos,
                        radius,
                        if e.pattern == Stunned { AQUA } else { 0xffca29 },
                    );
                }
            }
            _ => {}
        }
    }
}

fn hologram(
    mut g: Gizmos,
    site: super::constructs::Site,
    shop: Res<Workshop>,
    gear: Res<Loadout>,
    run: Res<Run>,
    mode: Res<ControlMode>,
    heroes: Query<(&Transform, &Hero, &PlayerIntent)>,
) {
    if shop.preview
        && mode.human(HeroId::Rudeus)
        && let Some((t, _, i)) = heroes.iter().find(|(_, h, _)| h.id == HeroId::Rudeus)
    {
        let grid = &gear.projects(run.upgraded)[shop.slot];
        let pos = ground(placement(t.translation.xz(), i, &run), 0.);
        let valid =
            site.check(grid, pos.xz(), shop.yaw).is_ok() && shop.scrap >= grid.summary().scrap;
        let ink = if valid { AQUA } else { 0xff513d };
        for (coord, _) in grid.blocks() {
            let at = pos + offset(coord, grid.size, shop.yaw);
            g.cube(
                Transform::from_translation(at).with_scale(Vec3::splat(UNIT)),
                color(ink),
            );
        }
        circle(&mut g, pos + Vec3::Y * 0.083, 0.76, ink);
        g.line(
            pos + Vec3::Y * 0.07,
            pos + Vec3::Y * 0.07 + yaw(shop.yaw as f32 * FRAC_PI_2) * Vec3::NEG_Z * 1.7,
            color(GOLD),
        );
    }
}

fn construction(
    mut g: Gizmos,
    mut models: Query<(&BlockModel, &mut Transform)>,
    blocks: Query<(&ChildOf, &ConstructBlock, &Transform), Without<BlockModel>>,
    roots: Query<&ConstructRoot>,
) {
    for (m, mut t) in &mut models {
        let Ok((parent, b, block_transform)) = blocks.get(m.0) else {
            continue;
        };
        let Ok(root) = roots.get(parent.parent()) else {
            continue;
        };
        let p = ground(b.pos, b.coord.y as f32 * UNIT + 0.48);
        if let Some(e) = b.element {
            circle(&mut g, p, 0.69, tint(e));
        }
        if b.hp < b.kind.spec().hp * 0.55 {
            circle(&mut g, p, 0.55, ORANGE);
        }
        if let Some(d) = b.bearing {
            t.rotation = block_transform.rotation.inverse() * yaw((-d.x).atan2(-d.y));
        }
        let target = if root.assembly > 0. { 0.67 } else { 1. };
        if (t.scale.x - target).abs() > 0.001 {
            t.scale = t.scale.lerp(Vec3::splat(target), 0.14);
        }
    }
}

/// Pontilha o que encobre um herói, sem alterar a física nem usar mistura.
fn fade(
    time: Res<Time>,
    heroes: Query<&Transform, With<Hero>>,
    mut objects: Query<(&GlobalTransform, Has<BlockModel>, &mut Occluder, &mut Look)>,
) {
    let step = time.delta_secs() * 6.;
    let turn = Vec2::from_angle(super::camera::ANGLE);
    for (at, block, mut fade, mut look) in &mut objects {
        let pos = at.translation();
        let (width, height) = if block {
            (0.86, pos.y + 0.42)
        } else if fade.scenery_height > 0. {
            (fade.reach.max(1.64), fade.scenery_height)
        } else {
            (1.45, 3.3)
        };
        let occluded = heroes.iter().any(|t| {
            let d = turn.rotate(pos.xz() - t.translation.xz());
            d.x.abs() < width && d.y > 0. && d.y < height * 1.12
        });
        let amount = (fade.amount + if occluded { step } else { -step }).clamp(0., 1.);
        if fade.amount != amount {
            fade.amount = amount;
            look.fade = amount;
        }
    }
}
