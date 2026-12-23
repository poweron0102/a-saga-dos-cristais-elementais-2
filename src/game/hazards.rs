//! Perigos marcados no chão e projéteis inimigos.
//!
//! Todo ataque grande nasce como um `Strike`: a marca enche até o impacto. A
//! arte lê os mesmos dados, então o que se vê é exatamente o que acerta.
use super::{
    Tick,
    combat::{Layer, Pulse, Shot, ray},
    constructs::{ConstructBlock, ConstructRoot, grid::BlockKind},
    decay,
    enemies::Enemy,
    ground,
    heroes::{Hero, survival::Vitality},
    magic::{Effect, Rune, resolve_element},
    maps::{self, Terrain},
    tutorial::RoomEntity,
};
use avian3d::prelude::*;
use bevy::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Area {
    Circle(f32),
    /// Faixa que sai da origem na direção do golpe.
    Line {
        len: f32,
        half: f32,
    },
    /// Cone com cosseno da meia abertura.
    Cone {
        len: f32,
        cos: f32,
    },
    /// Anel: seguro dentro e fora.
    Ring {
        inner: f32,
        outer: f32,
    },
}

impl Area {
    pub fn contains(self, d: Vec2, dir: Vec2, body: f32) -> bool {
        match self {
            Self::Circle(r) => d.length() < r + body,
            Self::Line { len, half } => {
                let along = d.dot(dir);
                (-body..len + body).contains(&along) && d.perp_dot(dir).abs() < half + body
            }
            Self::Cone { len, cos } => {
                d.length() < len + body && (d.length() < 0.8 || d.normalize().dot(dir) > cos)
            }
            Self::Ring { inner, outer } => (inner - body..outer + body).contains(&d.length()),
        }
    }
}

#[derive(Component, Clone)]
pub struct Strike {
    pub area: Area,
    pub dir: Vec2,
    pub left: f32,
    pub total: f32,
    pub damage: f32,
    pub rune: Option<Rune>,
    /// Efeito de golpes aliados, como o do Morteiro.
    pub effect: Option<Effect>,
    pub ally: bool,
    /// Dano em blocos e em inimigos.
    pub blocks: f32,
    pub foes: f32,
    pub push: f32,
    /// Paredes e estruturas entre a origem e o alvo protegem.
    pub cover: bool,
    /// Deixa uma rocha no lugar, que serve de cobertura.
    pub rubble: bool,
    /// Tempo que continua ferindo depois do impacto. Cada alvo sofre uma vez.
    pub linger: f32,
    owner: Option<Entity>,
    struck: Vec<Entity>,
}

impl Strike {
    pub fn new(area: Area, delay: f32, damage: f32) -> Self {
        Self {
            area,
            dir: Vec2::Y,
            left: delay,
            total: delay.max(0.01),
            damage,
            rune: None,
            effect: None,
            ally: false,
            blocks: damage,
            foes: 0.,
            push: 0.,
            cover: false,
            rubble: false,
            linger: 0.,
            owner: None,
            struck: vec![],
        }
    }
    /// Marca da dupla: só fere inimigos.
    pub fn friendly(area: Area, delay: f32, damage: f32, effect: Option<Effect>) -> Self {
        Self {
            effect,
            ally: true,
            ..Self::new(area, delay, 0.).hits(0., damage)
        }
    }
    pub fn by(mut self, owner: Entity) -> Self {
        self.owner = Some(owner);
        self
    }
    pub fn toward(mut self, dir: Vec2) -> Self {
        self.dir = dir.try_normalize().unwrap_or(Vec2::Y);
        self
    }
    pub fn element(mut self, rune: Option<Rune>) -> Self {
        self.rune = rune;
        self
    }
    pub fn hits(mut self, blocks: f32, foes: f32) -> Self {
        (self.blocks, self.foes) = (blocks, foes);
        self
    }
    pub fn pushing(mut self, push: f32) -> Self {
        self.push = push;
        self
    }
    pub fn covered(mut self) -> Self {
        self.cover = true;
        self
    }
    pub fn lasting(mut self, linger: f32) -> Self {
        self.linger = linger;
        self
    }
    pub fn spawn(self, commands: &mut Commands, pos: Vec2) -> Entity {
        commands
            .spawn((
                RoomEntity,
                self,
                Transform::from_translation(ground(pos, 0.)),
                Visibility::default(),
            ))
            .id()
    }
    /// Já detonou e segue ferindo.
    pub fn live(&self) -> bool {
        self.left <= 0.
    }
    /// Um herói parado em `p` será atingido?
    pub fn threatens(&self, origin: Vec2, p: Vec2) -> bool {
        self.damage > 0. && self.area.contains(p - origin, self.dir, 0.45)
    }
}

#[derive(Component)]
pub struct Bolt {
    pub dir: Vec2,
    pub speed: f32,
    pub damage: f32,
    pub rune: Option<Rune>,
    pub size: f32,
    /// Persegue o herói mais próximo com esta curva, em radianos por segundo.
    pub homing: f32,
    life: f32,
    owner: Option<Entity>,
}

impl Bolt {
    pub fn fire(
        commands: &mut Commands,
        owner: Entity,
        pos: Vec2,
        dir: Vec2,
        speed: f32,
        damage: f32,
        rune: Option<Rune>,
    ) {
        Self {
            dir: dir.normalize_or(Vec2::Y),
            speed,
            damage,
            rune,
            size: 0.3,
            homing: 0.,
            life: 16. / speed,
            owner: Some(owner),
        }
        .spawn(commands, pos);
    }
    /// Tornado: lento, insistente e com vida curta.
    pub fn chase(
        commands: &mut Commands,
        owner: Entity,
        pos: Vec2,
        dir: Vec2,
        damage: f32,
        rune: Option<Rune>,
    ) {
        Self {
            dir: dir.normalize_or(Vec2::Y),
            speed: 2.6,
            damage,
            rune,
            size: 0.75,
            homing: 2.4,
            life: 5.,
            owner: Some(owner),
        }
        .spawn(commands, pos);
    }
    fn spawn(self, commands: &mut Commands, pos: Vec2) {
        commands.spawn((
            RoomEntity,
            self,
            Transform::from_translation(ground(pos, 1.)),
            Visibility::default(),
        ));
    }
}

pub struct HazardPlugin;
impl Plugin for HazardPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (strikes, bolts)
                .chain()
                .after(Tick::Enemies)
                .before(Tick::Impacts)
                .run_if(super::simulating),
        );
    }
}

type Victims<'a> = (Entity, &'a mut Transform, &'a mut Hero, &'a mut Vitality);

#[allow(clippy::too_many_arguments)]
fn strikes(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    spatial: SpatialQuery,
    terrain: Res<Terrain>,
    mut strikes: Query<(Entity, &Transform, &mut Strike), (Without<Hero>, Without<Enemy>)>,
    mut heroes: Query<Victims, Without<Enemy>>,
    mut enemies: Query<(Entity, &Transform, &mut Enemy), Without<Hero>>,
    mut blocks: Query<(Entity, &mut ConstructBlock)>,
) {
    let dt = time.delta_secs();
    for (id, at, mut strike) in &mut strikes {
        let s = &mut *strike;
        // Quem morre, congela ou é atordoado perde o golpe que preparava.
        if s.left > 0.
            && let Some(owner) = s.owner
            && enemies.get(owner).map_or(true, |(_, _, e)| {
                e.hp <= 0. || e.frozen > 0. || e.pattern == super::enemies::Pattern::Stunned
            })
        {
            commands.entity(id).despawn();
            continue;
        }
        let first = s.left > 0.;
        s.left -= dt;
        if s.left > 0. {
            continue;
        }
        let origin = at.translation.xz();
        if first {
            let color = s
                .rune
                .map_or(0xff4a5e, |r| super::combat::tint(resolve_element(r, None)));
            match s.area {
                Area::Circle(r) => {
                    if let Some(effect) = s.effect {
                        super::combat::burst(&mut commands, origin, effect, r);
                    } else {
                        let color = if s.ally { 0xffdb78 } else { color };
                        Pulse::ring(&mut commands, origin, r, color);
                    }
                }
                Area::Ring { outer, .. } => Pulse::ring(&mut commands, origin, outer, color),
                Area::Cone { len, .. } => {
                    Pulse::ring(&mut commands, origin + s.dir * len * 0.6, len * 0.4, color);
                }
                Area::Line { len, .. } => {
                    Pulse::beam(&mut commands, origin, origin + s.dir * len, color);
                }
            }
        }
        let shielded = |p: Vec2, skip: Option<Entity>| {
            s.cover
                && ray(
                    &spatial,
                    origin,
                    p - origin,
                    0.5,
                    SpatialQueryFilter::from_mask([Layer::ConstructBlock, Layer::Environment])
                        .with_excluded_entities(skip),
                )
                .is_some()
        };
        let mut parried = false;
        for (e, mut t, h, mut life) in &mut heroes {
            let p = t.translation.xz();
            let d = p - origin;
            if s.ally
                || s.struck.contains(&e)
                || h.dashing > 0.
                || life.downed.is_some()
                || !s.area.contains(d, s.dir, 0.3)
                || shielded(p, None)
            {
                continue;
            }
            s.struck.push(e);
            let source = if d.length() > 0.6 {
                -d.normalize()
            } else {
                -s.dir
            };
            let blocking = h.shield && h.facing.dot(source) > 0.2;
            if blocking && h.parry > 0. && s.owner.is_some() {
                parried = true;
                Pulse::ring(&mut commands, p, 1.7, 0xffe598);
                continue;
            }
            life.scorch(if blocking { s.damage * 0.25 } else { s.damage });
            if s.push > 0. && !blocking {
                let away = super::combat::slide(
                    &spatial,
                    &terrain,
                    p,
                    d.normalize_or(s.dir) * s.push,
                    0.36,
                );
                t.translation = ground(away, 0.);
            }
        }
        if parried && let Some((_, _, mut e)) = s.owner.and_then(|o| enemies.get_mut(o).ok()) {
            e.hit(34., None, -s.dir);
            if e.boss {
                e.parried += 1;
            } else {
                e.frozen = 1.25;
            }
        }
        if s.foes > 0. {
            for (e, t, mut foe) in &mut enemies {
                let d = t.translation.xz() - origin;
                if Some(e) != s.owner
                    && !s.struck.contains(&e)
                    && !foe.airborne
                    && s.area.contains(d, s.dir, foe.radius() * 0.5)
                {
                    s.struck.push(e);
                    let effect = s.effect.or(s.rune.map(|r| resolve_element(r, None)));
                    foe.hit(s.foes, effect, d);
                }
            }
        }
        if s.blocks > 0. {
            for (e, mut b) in &mut blocks {
                if !s.struck.contains(&e)
                    && s.area.contains(b.pos - origin, s.dir, 0.3)
                    && !shielded(b.pos, Some(e))
                {
                    s.struck.push(e);
                    b.damage(s.blocks, s.rune == Some(Rune::Fire));
                }
            }
        }
        if s.left <= -s.linger {
            commands.entity(id).despawn();
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn bolts(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    spatial: SpatialQuery,
    terrain: Res<Terrain>,
    mut bolts: Query<(Entity, &mut Transform, &mut Bolt), Without<Hero>>,
    mut heroes: Query<(&Transform, &Hero, &mut Vitality)>,
    mut enemies: Query<&mut Enemy>,
    mut blocks: Query<(&mut ConstructBlock, &ChildOf)>,
    roots: Query<&ConstructRoot>,
) {
    let dt = time.delta_secs();
    for (id, mut t, mut b) in &mut bolts {
        let pos = t.translation.xz();
        decay(&mut b.life, dt);
        if b.homing > 0.
            && let Some(d) = heroes
                .iter()
                .filter(|(_, _, v)| v.downed.is_none())
                .map(|(t, _, _)| t.translation.xz() - pos)
                .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        {
            let turn = b.dir.angle_to(d).clamp(-b.homing * dt, b.homing * dt);
            b.dir = Vec2::from_angle(turn).rotate(b.dir);
        }
        let next = pos + b.dir * b.speed * dt;
        if b.life == 0. || maps::solid(terrain.tile_at(next)) {
            Pulse::ring(&mut commands, pos, 0.5, 0xffb0a0);
            commands.entity(id).despawn();
            continue;
        }
        t.translation = ground(next, 1.);
        // A redoma segura projéteis antes que cheguem à dupla.
        let mut absorbed = false;
        for (mut block, parent) in &mut blocks {
            let reach = match block.kind {
                BlockKind::FieldShield
                    if roots.get(parent.parent()).is_ok_and(|r| r.assembly <= 0.) =>
                {
                    2.6
                }
                _ => continue,
            };
            if block.pos.distance(next) < reach {
                block.damage(b.damage * 0.5, false);
                Pulse::ring(&mut commands, next, 0.7, 0x7df6ff);
                absorbed = true;
                break;
            }
        }
        if absorbed {
            commands.entity(id).despawn();
            continue;
        }
        if let Some(hit) = ray(
            &spatial,
            pos,
            b.dir * (b.speed * dt + b.size),
            0.6,
            SpatialQueryFilter::from_mask(Layer::ConstructBlock),
        ) {
            if let Ok((mut block, _)) = blocks.get_mut(hit.entity) {
                block.damage(b.damage, b.rune == Some(Rune::Fire));
            }
            Pulse::ring(&mut commands, next, 0.5, 0xffb0a0);
            commands.entity(id).despawn();
            continue;
        }
        for (at, h, mut life) in &mut heroes {
            let d = at.translation.xz() - next;
            if d.length() > b.size + 0.42 || h.dashing > 0. || life.downed.is_some() {
                continue;
            }
            let blocking = h.shield && h.facing.dot(-b.dir) > 0.2;
            if blocking && h.parry > 0. {
                // Aparar devolve o projétil.
                Pulse::ring(&mut commands, at.translation.xz(), 1.5, 0xffe598);
                Shot::bolt(
                    &mut commands,
                    next,
                    -b.dir,
                    b.rune.map(|r| resolve_element(r, None)),
                    vec![],
                    false,
                );
                if let Some(mut e) = b.owner.and_then(|o| enemies.get_mut(o).ok()) {
                    e.parried += 1;
                }
            } else {
                life.hurt(if blocking { b.damage * 0.2 } else { b.damage });
                Pulse::ring(&mut commands, next, 0.6, 0xff8a70);
            }
            commands.entity(id).despawn();
            break;
        }
    }
}

/// Efeito mágico que tocou o cenário neste passo. Some no passo seguinte.
#[derive(Component, Clone, Copy)]
pub struct Splash {
    pub effect: Effect,
    pub radius: f32,
}

impl Splash {
    pub fn spawn(commands: &mut Commands, pos: Vec2, effect: Effect, radius: f32) {
        commands.spawn((
            RoomEntity,
            Self { effect, radius },
            Transform::from_translation(ground(pos, 0.)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn areas_match_their_drawings() {
        let line = Area::Line { len: 6., half: 0.6 };
        assert!(line.contains(Vec2::new(0., 5.), Vec2::Y, 0.));
        assert!(!line.contains(Vec2::new(1., 5.), Vec2::Y, 0.));
        assert!(!line.contains(Vec2::new(0., -1.), Vec2::Y, 0.));
        let ring = Area::Ring {
            inner: 3.,
            outer: 5.,
        };
        assert!(!ring.contains(Vec2::X * 2., Vec2::Y, 0.));
        assert!(ring.contains(Vec2::X * 4., Vec2::Y, 0.));
        let cone = Area::Cone { len: 7., cos: 0.76 };
        assert!(cone.contains(Vec2::new(0., 6.), Vec2::Y, 0.));
        assert!(!cone.contains(Vec2::new(6., 0.5), Vec2::Y, 0.));
    }
}
