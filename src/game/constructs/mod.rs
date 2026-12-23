pub mod grid;
use super::{
    Tick,
    campaign::Progress,
    combat::{Layer, Pulse, Shot, ray},
    decay,
    enemies::Enemy,
    ground,
    hazards::{Area, Strike},
    heroes::{Hero, HeroId, survival::Vitality},
    intent::PlayerIntent,
    magic::Effect,
    maps::Terrain,
    persistence::Loadout,
    tutorial::{PLATE, RoomEntity, Run, Salvage},
};
use avian3d::prelude::*;
use bevy::prelude::*;
use grid::{BlockKind, ConstructGrid, Summary};
use std::{collections::VecDeque, f32::consts::FRAC_PI_2};

pub const MAX_CHARGE: u32 = 16;
pub const UNIT: f32 = 0.93;

#[derive(Resource, Default)]
pub struct Workshop {
    pub scrap: u32,
    pub slot: usize,
    pub yaw: u8,
    pub preview: bool,
    pub recycle: f32,
}

#[derive(Resource)]
pub struct CargaPool {
    pub used: u32,
    pub max: u32,
    order: VecDeque<(Entity, u32, u32)>,
}

impl Default for CargaPool {
    fn default() -> Self {
        Self {
            used: 0,
            max: MAX_CHARGE,
            order: default(),
        }
    }
}

impl CargaPool {
    pub fn with(max: u32) -> Self {
        Self { max, ..default() }
    }

    fn reserve(&mut self, entity: Entity, cost: &Summary) -> Vec<(Entity, u32)> {
        assert!(cost.charge <= self.max);
        let mut removed = vec![];
        while self.used + cost.charge > self.max {
            let (old, charge, scrap) = self.order.pop_front().expect("reserva de carga");
            self.used -= charge;
            removed.push((old, scrap / 2));
        }
        self.used += cost.charge;
        self.order.push_back((entity, cost.charge, cost.scrap));
        removed
    }

    fn release(&mut self, entity: Entity) -> u32 {
        let mut refund = 0;
        self.order.retain(|&(e, c, scrap)| {
            if entity == e {
                self.used -= c;
                refund = scrap / 2;
            }
            entity != e
        });
        refund
    }
}

#[derive(Component)]
pub struct ConstructRoot {
    pub grid: ConstructGrid,
    pub assembly: f32,
}

#[derive(Component)]
pub struct ConstructBlock {
    pub kind: BlockKind,
    pub coord: UVec3,
    pub pos: Vec2,
    pub hp: f32,
    pub element: Option<Effect>,
    pub remaining: f32,
    pub cooldown: f32,
    pub bearing: Option<Vec2>,
    /// Dos glifos da infusão: dispara mais rápido, virotes atravessam.
    pub haste: bool,
    pub pierce: bool,
}

impl ConstructBlock {
    pub fn damage(&mut self, damage: f32, heat: bool) {
        self.hp -= if heat && self.element.is_some_and(Effect::cold) {
            damage * 0.15
        } else {
            damage
        };
    }
}

pub fn offset(p: UVec3, size: UVec3, yaw: u8) -> Vec3 {
    let center = Vec3::new(size.x as f32 - 1., -1., size.z as f32 - 1.) * 0.5;
    Quat::from_rotation_y(yaw as f32 * FRAC_PI_2) * ((p.as_vec3() - center) * UNIT)
}

pub fn placement(pos: Vec2, input: &PlayerIntent, run: &Run) -> Vec2 {
    let at = pos + input.aim * input.distance.clamp(1.9, 5.5);
    if (run.room == 2 || run.room == 3)
        && !run.engaged
        && at.distance(PLATE) < 1.65
        && pos.length() < 6.
    {
        PLATE
    } else {
        at
    }
}

pub struct ConstructsPlugin;
impl Plugin for ConstructsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Workshop>()
            .init_resource::<CargaPool>()
            .add_systems(FixedUpdate, (deploy, operate).chain().in_set(Tick::Builds))
            .add_systems(
                FixedUpdate,
                collapse
                    .after(Tick::Enemies)
                    .before(Tick::Impacts)
                    .run_if(super::simulating),
            );
    }
}

type Obstacle = Or<(With<Salvage>, With<Enemy>)>;

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Site<'w, 's> {
    heroes: Query<
        'w,
        's,
        (
            &'static Hero,
            &'static Vitality,
            &'static Transform,
            &'static PlayerIntent,
        ),
    >,
    blocks: Query<'w, 's, (&'static ChildOf, &'static ConstructBlock)>,
    obstacles: Query<'w, 's, &'static Transform, Obstacle>,
    terrain: Res<'w, Terrain>,
}

impl Site<'_, '_> {
    pub(super) fn check(
        &self,
        grid: &ConstructGrid,
        pos: Vec2,
        rotation: u8,
    ) -> Result<(), &'static str> {
        for (coord, _) in grid.blocks() {
            let p = pos + offset(coord, grid.size, rotation).xz();
            if !self.terrain.fits(p, UNIT * 0.5) {
                return Err("Escolha um trecho de chão firme para implantar");
            }
            if self
                .blocks
                .iter()
                .any(|(_, b)| (b.pos - p).abs().max_element() < UNIT - 0.01)
                || self
                    .obstacles
                    .iter()
                    .any(|t| t.translation.xz().distance(p) < 1.)
                || self
                    .heroes
                    .iter()
                    .any(|(_, _, t, _)| t.translation.xz().distance(p) < 0.89)
                || p.distance(self.terrain.gate) < 1.35
            {
                return Err("Espaço ocupado   •   Mude de posição ou desmonte com H / B");
            }
        }
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn deploy(
    mut commands: Commands,
    mut run: ResMut<Run>,
    mut shop: ResMut<Workshop>,
    gear: Res<Loadout>,
    mut pool: ResMut<CargaPool>,
    time: Res<Time<Fixed>>,
    progress: Res<Progress>,
    site: Site,
) {
    let heroes = &site.heroes;
    let blocks = &site.blocks;
    if run.room < 2 {
        return;
    }
    // A peça de maior custo também precisa de uma sucata para o núcleo.
    if shop.scrap <= pool.max {
        shop.recycle += time.delta_secs();
        if shop.recycle >= 1. {
            shop.scrap += 1;
            shop.recycle = 0.;
        }
    }
    let Some((_, _, t, input)) = heroes
        .iter()
        .find(|(h, v, _, _)| h.id == HeroId::Rudeus && v.downed.is_none())
    else {
        return;
    };
    // Quem ataca ou se defende não está construindo. O projeto continua escolhido.
    if input.primary || input.secondary {
        shop.preview = false;
    }
    if let Some(i @ 0..3) = input.selection {
        shop.slot = i;
        shop.preview = true;
    }
    if input.rotate {
        shop.yaw = (shop.yaw + 1) % 4;
        shop.preview = true;
    }
    if input.dismantle {
        let pos = t.translation.xz();
        let target = pos + input.aim * input.distance.min(7.);
        if let Some((parent, b)) = blocks
            .iter()
            .filter(|(_, b)| b.pos.distance(pos) < 7. && b.pos.distance(target) < 2.2)
            .min_by(|(_, a), (_, b)| {
                a.pos
                    .distance_squared(target)
                    .total_cmp(&b.pos.distance_squared(target))
            })
        {
            let refund = pool.release(parent.parent());
            commands.entity(parent.parent()).despawn();
            shop.scrap += refund;
            Pulse::ring(&mut commands, b.pos, 1.3, 0xffb565);
            run.notify(format!("Estrutura desmontada   +{refund} sucata"));
        } else {
            run.notify("Mire na estrutura que deseja desmontar");
        }
        return;
    }
    if !input.special {
        return;
    }
    if run.room == 2 && !run.configured {
        run.notify("Abra a Oficina antes de implantar");
        return;
    }
    let grid = &gear.projects(run.upgraded)[shop.slot];
    let Ok(cost) = grid.validate(run.upgraded) else {
        return;
    };
    let pieces = progress.pieces();
    if grid.blocks().any(|(_, b)| !pieces.contains(&b.kind)) {
        run.notify("Este projeto usa uma peça que ainda não foi liberada");
        return;
    }
    if cost.charge > pool.max || cost.charge == 0 {
        run.notify("Projeto acima da Carga disponível   •   Ajuste na Oficina");
        return;
    }
    if shop.scrap < cost.scrap {
        run.notify("Falta sucata   •   Quebre caixotes ou aguarde a reciclagem");
        return;
    }
    let pos = placement(t.translation.xz(), input, &run);
    if let Err(error) = site.check(grid, pos, shop.yaw) {
        run.notify(error);
        return;
    }
    let root = commands
        .spawn((
            RoomEntity,
            ConstructRoot {
                grid: grid.clone(),
                assembly: 0.18 + grid.blocks().count() as f32 * 0.16,
            },
            Transform::from_translation(ground(pos, 0.)),
            Visibility::default(),
            RigidBody::Static,
        ))
        .id();
    shop.scrap -= cost.scrap;
    for (old, refund) in pool.reserve(root, &cost) {
        commands.entity(old).despawn();
        shop.scrap += refund;
        run.notify(format!(
            "Limite de carga   •   Estrutura reciclada   +{refund} sucata"
        ));
    }
    for (coord, cell) in grid.blocks() {
        let delta = offset(coord, grid.size, shop.yaw);
        commands.spawn((
            ChildOf(root),
            ConstructBlock {
                kind: cell.kind,
                coord,
                pos: pos + delta.xz(),
                hp: cell.kind.spec().hp,
                element: None,
                remaining: 0.,
                cooldown: 0.,
                bearing: None,
                haste: false,
                pierce: false,
            },
            Transform::from_translation(delta).with_rotation(Quat::from_rotation_y(
                (shop.yaw + cell.yaw_steps) as f32 * FRAC_PI_2,
            )),
            Visibility::default(),
            Collider::cuboid(UNIT, UNIT, UNIT),
            Layer::ConstructBlock.layers(),
        ));
    }
    shop.preview = false;
    Pulse::ring(&mut commands, pos, 1.5, 0xfac65f);
}

fn collapse(
    mut commands: Commands,
    mut blocks: Query<(Entity, &ChildOf, &ConstructBlock)>,
    mut roots: Query<&mut ConstructRoot>,
    mut pool: ResMut<CargaPool>,
) {
    for (e, parent, b) in &mut blocks {
        if b.hp > 0. {
            continue;
        }
        Pulse::ring(&mut commands, b.pos, 1.1, 0xff8640);
        let root = parent.parent();
        if b.kind == BlockKind::Core {
            commands.entity(root).despawn();
            pool.release(root);
        } else if let Ok(mut r) = roots.get_mut(root) {
            r.grid.set(b.coord, None);
            commands.entity(e).try_despawn();
        }
    }
}

fn operate(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    mut roots: Query<(Entity, &mut ConstructRoot, &Children)>,
    mut blocks: Query<&mut ConstructBlock>,
    mut enemies: Query<(&Transform, &mut Enemy)>,
    mut heroes: Query<(&Transform, &mut Vitality)>,
    spatial: SpatialQuery,
) {
    let dt = time.delta_secs();
    for (_, mut r, children) in &mut roots {
        decay(&mut r.assembly, dt);
        if r.assembly > 0. {
            continue;
        }
        for child in children {
            let Ok(mut b) = blocks.get_mut(*child) else {
                continue;
            };
            decay(&mut b.remaining, dt);
            decay(&mut b.cooldown, dt);
            if b.remaining == 0. && b.element.is_some() {
                b.element = None;
                b.haste = false;
                b.pierce = false;
            }
            if b.cooldown > 0. {
                continue;
            }
            let pos = b.pos;
            let pace = if b.haste { 0.62 } else { 1. };
            match b.kind {
                BlockKind::MiniBallista => {
                    let target = enemies
                        .iter()
                        .filter(|(_, e)| e.arrive <= 0.)
                        .map(|(t, _)| t.translation.xz() - pos)
                        .filter(|d| {
                            d.length() < 10.
                                && ray(
                                    &spatial,
                                    pos,
                                    *d,
                                    1.2,
                                    SpatialQueryFilter::from_mask([
                                        Layer::Environment,
                                        Layer::ConstructBlock,
                                    ])
                                    .with_excluded_entities(children.iter()),
                                )
                                .is_none()
                        })
                        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
                    if let Some(d) = target {
                        b.bearing = Some(d);
                        Shot::bolt(
                            &mut commands,
                            pos,
                            d,
                            b.element,
                            children.iter().collect(),
                            b.pierce,
                        );
                        b.cooldown = 0.72 * pace;
                    }
                }
                BlockKind::Mortar => {
                    // Passa por cima de paredes, mas não alcança quem está colado.
                    let target = enemies
                        .iter()
                        .filter(|(_, e)| e.arrive <= 0. && !e.airborne)
                        .map(|(t, _)| t.translation.xz() - pos)
                        .filter(|d| (3.5..12.5).contains(&d.length()))
                        .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
                    if let Some(d) = target {
                        b.bearing = Some(d);
                        Strike::friendly(Area::Circle(2.1), 0.75, 46., b.element)
                            .spawn(&mut commands, pos + d);
                        b.cooldown = 2.7 * pace;
                    }
                }
                BlockKind::Coil => {
                    let mut worked = false;
                    for (t, mut e) in &mut enemies {
                        let d = t.translation.xz() - pos;
                        if d.length() < 3.6 && !e.airborne && e.arrive <= 0. {
                            e.hit(8., b.element, d);
                            if !e.boss {
                                e.push += d.normalize_or_zero() * 10.;
                            }
                            worked = true;
                        }
                    }
                    if worked {
                        Pulse::ring(&mut commands, pos, 3.6, 0xbfe9ff);
                        b.cooldown = 1.9 * pace;
                    }
                }
                BlockKind::HealingVaporizer => {
                    for (t, mut v) in &mut heroes {
                        if t.translation.xz().distance(pos) < 3.3 {
                            v.recover(9.);
                        }
                    }
                    Pulse::ring(&mut commands, pos, 3.3, 0x5affbd);
                    b.cooldown = 3. * pace;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fifo_refund_and_core_loss() {
        let mut pool = CargaPool::default();
        let mut world = World::new();
        let mut next = || world.spawn_empty().id();
        let a = next();
        let b = next();
        let c = next();
        let d = next();
        let cost = Summary {
            charge: 5,
            scrap: 5,
            hp: 0.,
        };
        for e in [a, b, c] {
            assert!(pool.reserve(e, &cost).is_empty());
        }
        assert_eq!(
            pool.reserve(d, &Summary { charge: 9, ..cost }),
            vec![(a, 2), (b, 2)]
        );
        assert_eq!(pool.used, 14);
        pool.release(c);
        assert_eq!(pool.used, 9);
    }
}
