use super::{
    Tick, campaign,
    combat::{Layer, Pulse, ray, slide},
    constructs::ConstructBlock,
    decay, ground,
    hazards::{Area, Bolt, Strike},
    heroes::{Hero, survival::Vitality},
    magic::{Effect, Rune},
    maps::Terrain,
    tutorial::RoomEntity,
};
use avian3d::prelude::*;
use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossKind {
    Caldeira,
    Ignara,
    Mare,
    Bragao,
    Zefira,
    Aurelia,
}

impl BossKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Caldeira => "Autômato Caldeira",
            Self::Ignara => "Ignara, a Salamandra-Rainha",
            Self::Mare => "Maré-Funda, o Leviatã",
            Self::Bragao => "Bragão, o Colosso de Basalto",
            Self::Zefira => "Zéfira, a Fênix da Tempestade",
            Self::Aurelia => "Aurélia, a Arconte Prismática",
        }
    }
    pub fn rune(self) -> Option<Rune> {
        match self {
            Self::Ignara => Some(Rune::Fire),
            Self::Mare => Some(Rune::Water),
            Self::Bragao => Some(Rune::Earth),
            Self::Zefira => Some(Rune::Air),
            _ => None,
        }
    }
    /// Runas mostradas sobre o chefe durante a janela de sinergia.
    pub fn answer(self) -> [Rune; 2] {
        match self {
            Self::Caldeira | Self::Ignara => [Rune::Water, Rune::Air],
            Self::Mare => [Rune::Water, Rune::Air],
            Self::Bragao => [Rune::Earth, Rune::Air],
            Self::Zefira | Self::Aurelia => [Rune::Water, Rune::Earth],
        }
    }
    fn hp(self) -> f32 {
        match self {
            Self::Caldeira => 3400.,
            Self::Ignara | Self::Bragao => 10500.,
            Self::Mare => 9500.,
            Self::Zefira => 9000.,
            Self::Aurelia => 21000.,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Automaton,
    Shooter,
    Golem,
    Wasp,
    Sentry,
    /// Boneco do pátio de treino.
    Dummy,
    Boss(BossKind),
}

impl Kind {
    pub fn reward(self) -> u32 {
        match self {
            Self::Wasp => 1,
            Self::Automaton | Self::Shooter => 2,
            Self::Sentry => 3,
            Self::Golem => 5,
            Self::Dummy | Self::Boss(_) => 0,
        }
    }
    fn body(self) -> (f32, f32) {
        // Vida e raio.
        match self {
            Self::Automaton => (120., 0.55),
            Self::Shooter => (75., 0.5),
            Self::Golem => (340., 0.85),
            Self::Wasp => (40., 0.42),
            Self::Sentry => (100., 0.5),
            Self::Dummy => (400., 0.5),
            Self::Boss(b) => (
                b.hp(),
                match b {
                    BossKind::Caldeira | BossKind::Aurelia => 1.15,
                    BossKind::Zefira => 1.3,
                    _ => 1.6,
                },
            ),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    Hunt,
    Swing,
    Piston,
    Charge,
    Heat,
    Overheat,
    /// Preparo de um ataque já marcado no chão.
    Cast,
    /// Janela de sinergia dos chefes da campanha.
    Open,
    /// Ofegante depois de uma janela perdida.
    Tired,
    Stunned,
}

#[derive(Component)]
pub struct Enemy {
    pub kind: Kind,
    pub boss: bool,
    pub hp: f32,
    pub max: f32,
    pub pattern: Pattern,
    pub facing: Vec2,
    pub timer: f32,
    pub frozen: f32,
    pub roots: f32,
    pub steam: f32,
    pub melted: f32,
    pub flash: f32,
    pub guarded: bool,
    pub affinity: Option<Rune>,
    pub elite: bool,
    /// Multiplicador de dano causado.
    pub power: f32,
    /// Tempo até terminar de surgir. Enquanto surge, não age nem sofre.
    pub arrive: f32,
    /// Fora do alcance do martelo.
    pub airborne: bool,
    /// Placas de pedra de Bragão.
    pub plates: u8,
    pub plate_wear: u8,
    /// Escudo prismático de Aurélia, na cor da runa atual.
    pub ward: Option<Rune>,
    pub ward_hits: u8,
    /// Projéteis devolvidos com aparo.
    pub parried: u8,
    /// Vida curada por Sentinela, só para o efeito visual.
    pub mended: f32,
    cycle: u8,
    pub push: Vec2,
    pub burn: f32,
}

impl Enemy {
    /// Inimigos do prólogo, com os valores originais por sala.
    pub fn new(room: u8) -> Self {
        let mut e = Self::of(if room == 4 {
            Kind::Boss(BossKind::Caldeira)
        } else {
            Kind::Automaton
        });
        if !e.boss {
            e.hp = [105., 140., 195.][(room.clamp(1, 3) - 1) as usize];
            e.max = e.hp;
        }
        e.guarded = room >= 3;
        e
    }

    pub fn of(kind: Kind) -> Self {
        let max = kind.body().0;
        Self {
            boss: matches!(kind, Kind::Boss(_)),
            hp: max,
            max,
            pattern: Pattern::Hunt,
            facing: Vec2::Y,
            timer: 1.5,
            frozen: 0.,
            roots: 0.,
            steam: 0.,
            melted: 0.,
            flash: 0.,
            guarded: matches!(kind, Kind::Golem | Kind::Boss(BossKind::Caldeira)),
            affinity: match kind {
                Kind::Boss(b) => b.rune(),
                _ => None,
            },
            elite: false,
            power: 1.,
            arrive: 0.,
            airborne: kind == Kind::Boss(BossKind::Zefira),
            plates: if kind == Kind::Boss(BossKind::Bragao) {
                3
            } else {
                0
            },
            plate_wear: 0,
            ward: None,
            ward_hits: 0,
            parried: 0,
            mended: 0.,
            cycle: 0,
            push: Vec2::ZERO,
            burn: 0.,
            kind,
        }
    }

    pub fn radius(&self) -> f32 {
        self.kind.body().1 * if self.elite { 1.2 } else { 1. }
    }

    pub fn boss_kind(&self) -> Option<BossKind> {
        match self.kind {
            Kind::Boss(b) => Some(b),
            _ => None,
        }
    }

    pub fn kind_name(&self) -> &'static str {
        self.boss_kind().map_or("", BossKind::name)
    }

    pub fn label(&self) -> &'static str {
        use Pattern::*;
        let Some(kind) = self.boss_kind() else {
            return "";
        };
        match (kind, self.pattern) {
            (BossKind::Caldeira, Piston | Charge) => "Investida de pistão",
            (BossKind::Caldeira, Heat) => "Rajada de calor",
            (BossKind::Caldeira, Overheat) => "Superaquecimento   •   Água / Gelo",
            (BossKind::Caldeira, Stunned) => "Choque térmico   •   Ataque agora!",
            (_, Stunned) => "Atordoado   •   Ataque agora!",
            (_, Tired) => "Ofegante",
            (BossKind::Ignara, Open) => "Supernova   •   Água / Gelo",
            (BossKind::Mare, Open) => "Cabeça exposta   •   Gelo / Terra / Raízes",
            (BossKind::Zefira, Open) => "Asas abertas   •   Terra / Raízes / Fogo",
            (BossKind::Bragao, _) if self.plates > 0 => {
                "Placas de pedra   •   Ar / Explosão / Estilhaços"
            }
            (BossKind::Aurelia, _) if self.ward.is_some() => "Escudo prismático",
            _ => kind.name(),
        }
    }

    pub fn stun(&mut self, seconds: f32) {
        self.pattern = Pattern::Stunned;
        self.timer = seconds;
        self.airborne = false;
    }

    pub fn hit(&mut self, amount: f32, element: Option<Effect>, direction: Vec2) {
        use Effect::*;
        if self.arrive > 0. {
            return;
        }
        let edge = element
            .zip(self.affinity)
            .map_or(1., |(e, rune)| campaign::affinity(e, rune));
        if self.pattern == Pattern::Overheat && element.is_some_and(Effect::cold) {
            self.stun(4.);
            self.hp -= 120.;
        }
        if self.pattern == Pattern::Open {
            let themed = match self.kind {
                Kind::Boss(BossKind::Mare) => element == Some(Ice),
                Kind::Boss(BossKind::Zefira) => matches!(element, Some(Earth | Roots)),
                _ => false,
            };
            if edge > 1. || themed {
                self.stun(4.);
                self.hp -= 120.;
            }
        }
        let mut armor = 1.;
        if self.plates > 0 {
            armor = 1. - 0.2 * f32::from(self.plates);
            self.plate_wear += if edge > 1. { 5 } else { 1 };
            if self.plate_wear >= 10 {
                self.plate_wear = 0;
                self.plates -= 1;
                if self.plates == 0 {
                    self.stun(4.);
                }
            }
        }
        if let Some(rune) = self.ward {
            armor = 0.15;
            self.ward_hits += u8::from(element.is_some());
            let key = element.is_some_and(|e| campaign::affinity(e, rune) > 1.);
            if key || self.ward_hits >= 6 {
                self.ward = None;
                self.ward_hits = 0;
                self.stun(3.5);
            }
        }
        let steady = self.boss || self.kind == Kind::Dummy;
        let force = match element {
            Some(Ice) if !steady => {
                self.frozen = 1.8;
                0.
            }
            Some(Roots) => {
                self.roots = 2.;
                0.
            }
            Some(Steam) => {
                self.steam = 3.;
                0.
            }
            Some(Magma) => {
                self.melted = 5.;
                0.
            }
            Some(Fire) => {
                self.burn = 2.5;
                0.
            }
            Some(Earth) => {
                self.roots = self.roots.max(0.6);
                1.
            }
            Some(Blast) => 12.,
            Some(Air) => 8.,
            Some(Water) => 3.,
            _ => 0.,
        };
        if !steady {
            let mass = if self.kind == Kind::Golem { 0.4 } else { 1. };
            self.push += direction.normalize_or_zero() * force * mass;
        }
        let blocked = self.guarded
            && self.melted <= 0.
            && element != Some(Shards)
            && (self.boss || self.facing.dot(direction.normalize_or_zero()) < -0.45);
        let factor = match self.pattern {
            Pattern::Stunned if self.kind == Kind::Boss(BossKind::Caldeira) => 2.4,
            Pattern::Stunned => 1.8,
            Pattern::Tired => 1.2,
            _ if blocked => 0.58,
            _ => 1.,
        };
        self.hp -= amount * factor * edge * armor;
        self.flash = 0.11;
    }

    /// Feixe de prisma: quebra o escudo prismático com qualquer cor.
    pub fn refract(&mut self) {
        if self.ward.take().is_some() {
            self.ward_hits = 0;
            self.stun(3.5);
        }
    }

    fn ready(&mut self) {
        self.pattern = Pattern::Hunt;
        self.timer = if self.boss { 1.65 } else { 1.05 };
    }
}

/// O que fica no lugar de quem caiu, só para a arte.
#[derive(Component)]
pub struct Fallen {
    pub kind: Kind,
    pub affinity: Option<Rune>,
    pub elite: bool,
    pub facing: Vec2,
    pub clock: f32,
}

impl Fallen {
    pub fn of(e: &Enemy) -> Self {
        Self {
            kind: e.kind,
            affinity: e.affinity,
            elite: e.elite,
            facing: e.facing,
            clock: 0.,
        }
    }
}

pub fn spawn(commands: &mut Commands, pos: Vec2, enemy: Enemy) -> Entity {
    commands
        .spawn((
            RoomEntity,
            Collider::cylinder(enemy.radius(), 3.),
            Layer::Enemy.layers(),
            Transform::from_translation(ground(pos, 0.)),
            Visibility::default(),
            enemy,
        ))
        .id()
}

pub fn spawn_enemy(commands: &mut Commands, pos: Vec2, room: u8) {
    spawn(commands, pos, Enemy::new(room));
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnemySteps;

pub struct EnemiesPlugin;
impl Plugin for EnemiesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            (afflict, brawl, skirmish)
                .chain()
                .in_set(EnemySteps)
                .in_set(Tick::Enemies),
        );
    }
}

/// Estados que valem para todos: queimadura, empurrão e o surgimento.
fn afflict(
    time: Res<Time<Fixed>>,
    spatial: SpatialQuery,
    terrain: Res<Terrain>,
    mut enemies: Query<(&mut Enemy, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (mut enemy, mut t) in &mut enemies {
        let e = &mut *enemy;
        if e.burn > 0. {
            e.hp -= dt * 4.;
        }
        for value in [
            &mut e.flash,
            &mut e.burn,
            &mut e.roots,
            &mut e.frozen,
            &mut e.steam,
            &mut e.melted,
            &mut e.arrive,
            &mut e.mended,
        ] {
            decay(value, dt);
        }
        if e.kind == Kind::Dummy {
            e.hp = (e.hp + dt * 60.).min(e.max).max(1.);
        }
        if e.push.length_squared() > 0.01 && e.frozen <= 0. {
            let pos = slide(
                &spatial,
                &terrain,
                t.translation.xz(),
                e.push * dt,
                e.radius() * 0.75,
            );
            e.push *= 0.89;
            t.translation = ground(pos, 0.);
        }
    }
}

impl Enemy {
    pub fn idle(&self) -> bool {
        self.frozen > 0. || self.hp <= 0. || self.arrive > 0. || self.kind == Kind::Dummy
    }
}

type Prey<'a> = (&'a Transform, &'a Hero, &'a mut Vitality);

/// Autômatos e a Caldeira do prólogo.
fn brawl(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    spatial: SpatialQuery,
    terrain: Res<Terrain>,
    mut enemies: Query<(&mut Enemy, &mut Transform), Without<Hero>>,
    mut heroes: Query<Prey>,
    mut blocks: Query<(Entity, &mut ConstructBlock)>,
) {
    use Pattern::*;
    let dt = time.delta_secs();
    for (mut enemy, mut t) in &mut enemies {
        let e = &mut *enemy;
        if !matches!(e.kind, Kind::Automaton | Kind::Boss(BossKind::Caldeira)) || e.idle() {
            continue;
        }
        let pos = t.translation.xz();
        let Some(target) = heroes
            .iter()
            .filter(|(_, _, v)| v.downed.is_none())
            .map(|(t, _, _)| t.translation.xz() - pos)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        else {
            continue;
        };
        decay(&mut e.timer, dt);
        if e.pattern == Hunt {
            e.facing = target.try_normalize().unwrap_or(e.facing);
            let obstacle = ray(
                &spatial,
                pos,
                e.facing * 1.65,
                0.5,
                SpatialQueryFilter::from_mask(Layer::ConstructBlock),
            );
            if e.timer == 0. && (e.boss || target.length() < 1.7 || obstacle.is_some()) {
                if e.steam > 0. {
                    e.facing = Vec2::from_angle(0.95).rotate(e.facing);
                }
                (e.pattern, e.timer) = if !e.boss {
                    (Swing, 0.66)
                } else {
                    e.cycle = (e.cycle + 1) % 3;
                    match e.cycle {
                        1 => (Piston, 1.55),
                        2 => (Heat, 1.7),
                        _ => (Overheat, 3.6),
                    }
                };
            } else if target.length() > if e.boss { 3. } else { 1.15 } && e.roots == 0. {
                let speed = if e.boss { 1.8 } else { 2.05 };
                let next = walk(
                    &spatial,
                    &terrain,
                    pos,
                    pos + target,
                    dt * speed,
                    e.radius(),
                );
                t.translation = ground(next, 0.);
            }
            continue;
        }
        if e.pattern == Piston && e.timer == 0. {
            e.pattern = Charge;
            e.timer = 0.62;
        }
        let charging = e.pattern == Charge;
        if !charging && e.timer > 0. {
            continue;
        }
        if matches!(e.pattern, Stunned | Overheat | Tired | Cast | Open) {
            e.ready();
            continue;
        }
        let heat = e.pattern == Heat;
        let in_attack = |d: Vec2| match e.pattern {
            Heat => d.length() < 8. && d.normalize_or_zero().dot(e.facing) > 0.75,
            Charge => d.length() < 1.65,
            _ => d.length() < 2.15 && d.dot(e.facing) > -0.4,
        };
        let mut stopped = false;
        for (id, mut block) in &mut blocks {
            let d = block.pos - pos;
            if !in_attack(d) {
                continue;
            }
            if ray(
                &spatial,
                pos,
                d,
                if charging {
                    0.52
                } else {
                    block.coord.y as f32 * super::constructs::UNIT + 0.46
                },
                SpatialQueryFilter::from_mask(Layer::ConstructBlock),
            )
            .is_some_and(|h| h.entity != id)
            {
                continue;
            }
            block.damage(
                if charging {
                    85.
                } else if heat {
                    52.
                } else {
                    18.
                },
                heat,
            );
            stopped |= charging;
        }
        let mut parried = false;
        for (at, h, mut life) in &mut heroes {
            let d = at.translation.xz() - pos;
            if !in_attack(d) || h.dashing > 0. || life.downed.is_some() {
                continue;
            }
            if ray(
                &spatial,
                pos,
                d,
                0.48,
                SpatialQueryFilter::from_mask([Layer::ConstructBlock, Layer::Environment]),
            )
            .is_some()
            {
                continue;
            }
            let blocking = h.shield && h.facing.dot(-d.normalize_or_zero()) > 0.3;
            if blocking && h.parry > 0. {
                parried = true;
                Pulse::ring(&mut commands, at.translation.xz(), 1.7, 0xffe598);
            } else {
                let damage = if e.boss { 36. } else { 15. } * e.power;
                life.hurt(if blocking { damage * 0.2 } else { damage });
            }
        }
        if parried {
            e.hit(34., None, -e.facing);
            e.frozen = 1.25;
            e.ready();
        } else if charging && e.timer > 0. && !stopped && e.roots == 0. {
            let next = slide(&spatial, &terrain, pos, e.facing * dt * 16., 0.86);
            t.translation = ground(next, 0.);
            if next == pos {
                e.ready();
            }
        } else {
            Pulse::ring(
                &mut commands,
                pos + e.facing,
                if heat { 5. } else { 1.25 },
                0xff5a20,
            );
            e.ready();
        }
    }
}

/// Um passo de perseguição, contornando paredes e estruturas.
pub fn walk(
    spatial: &SpatialQuery,
    terrain: &Terrain,
    pos: Vec2,
    goal: Vec2,
    step: f32,
    radius: f32,
) -> Vec2 {
    let delta = terrain.heading(pos, goal) * step;
    let next = slide(spatial, terrain, pos, delta, radius * 0.75);
    if next == pos {
        slide(spatial, terrain, pos, delta.perp(), radius * 0.75)
    } else {
        next
    }
}

/// Lançador, Golem, Vespa e Sentinela.
fn skirmish(
    mut commands: Commands,
    time: Res<Time<Fixed>>,
    spatial: SpatialQuery,
    terrain: Res<Terrain>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Transform), Without<Hero>>,
    heroes: Query<(&Transform, &Vitality), With<Hero>>,
) {
    use Pattern::*;
    let dt = time.delta_secs();
    // Alvos da Sentinela: quem está ferido, sem contar outras Sentinelas.
    let mut wounded: Vec<(Entity, Vec2, f32)> = enemies
        .iter()
        .filter(|(_, e, _)| !matches!(e.kind, Kind::Sentry | Kind::Dummy) && !e.boss)
        .map(|(id, e, t)| (id, t.translation.xz(), e.hp / e.max))
        .collect();
    wounded.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut healed: Vec<(Entity, f32)> = vec![];
    for (id, mut enemy, mut t) in &mut enemies {
        let e = &mut *enemy;
        if !matches!(
            e.kind,
            Kind::Shooter | Kind::Golem | Kind::Wasp | Kind::Sentry
        ) || e.idle()
        {
            continue;
        }
        let pos = t.translation.xz();
        let Some(target) = heroes
            .iter()
            .filter(|(_, v)| v.downed.is_none())
            .map(|(t, _)| t.translation.xz() - pos)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
        else {
            continue;
        };
        decay(&mut e.timer, dt);
        let dist = target.length();
        let dir = target.try_normalize().unwrap_or(e.facing);
        let speed = if e.roots > 0. { 0. } else { dt };
        let body = e.radius();
        let mut go = |goal: Vec2, pace: f32| {
            if speed > 0. {
                let next = walk(&spatial, &terrain, pos, goal, speed * pace, body);
                t.translation = ground(next, 0.);
            }
        };
        match e.kind {
            Kind::Shooter => {
                let sees = ray(
                    &spatial,
                    pos,
                    target,
                    1.1,
                    SpatialQueryFilter::from_mask(Layer::Environment),
                )
                .is_none();
                if e.pattern == Cast {
                    if e.timer == 0. {
                        let aim = if e.steam > 0. {
                            Vec2::from_angle(0.6).rotate(e.facing)
                        } else {
                            e.facing
                        };
                        Bolt::fire(
                            &mut commands,
                            id,
                            pos + aim * 0.7,
                            aim,
                            7.,
                            12. * e.power,
                            e.affinity,
                        );
                        e.pattern = Hunt;
                        e.timer = 2.1;
                    }
                } else {
                    e.facing = dir;
                    if sees && dist < 11. && e.timer == 0. {
                        e.pattern = Cast;
                        e.timer = 0.8;
                    } else if dist > 8.5 || !sees {
                        go(pos + target, 1.9);
                    } else if dist < 4.5 {
                        go(pos - dir * 3., 1.9);
                    }
                }
            }
            Kind::Golem => {
                if e.pattern == Cast {
                    if e.timer == 0. {
                        e.pattern = Hunt;
                        e.timer = 2.2;
                    }
                } else if dist < 2.7 && e.timer == 0. {
                    e.pattern = Cast;
                    e.timer = 1.1;
                    Strike::new(Area::Circle(3.1), 1.1, 24. * e.power)
                        .by(id)
                        .element(e.affinity)
                        .hits(60., 0.)
                        .spawn(&mut commands, pos);
                } else {
                    // Vira devagar: dar a volta é a resposta certa.
                    let turn = (1. - (-2.6 * dt).exp()).min(1.);
                    e.facing = e.facing.lerp(dir, turn).try_normalize().unwrap_or(dir);
                    if dist > 2. {
                        go(pos + target, 1.35);
                    }
                }
            }
            Kind::Wasp => match e.pattern {
                Cast if e.timer == 0. => {
                    e.pattern = Charge;
                    e.timer = 0.36;
                }
                Cast => {}
                Charge => {
                    if speed > 0. {
                        let next = pos + e.facing * dt * 15.;
                        if !super::maps::solid(terrain.tile_at(next)) {
                            t.translation = ground(next, 0.);
                        }
                    }
                    if e.timer == 0. {
                        e.pattern = Hunt;
                        e.timer = 1.7;
                    }
                }
                _ => {
                    e.facing = dir;
                    if dist < 5.8 && e.timer == 0. {
                        e.pattern = Cast;
                        e.timer = 0.75;
                        Strike::new(
                            Area::Line {
                                len: 6.,
                                half: 0.62,
                            },
                            0.75,
                            10. * e.power,
                        )
                        .by(id)
                        .toward(dir)
                        .element(e.affinity)
                        .hits(12., 0.)
                        .spawn(&mut commands, pos);
                    } else {
                        // Voa: cruza vãos e circula o alvo.
                        let orbit = if e.timer > 0.4 { dir.perp() } else { dir };
                        let hold = if dist < 3.6 { -dir } else { orbit };
                        let next = pos + (hold + dir * 0.35).normalize_or_zero() * speed * 3.1;
                        if !super::maps::solid(terrain.tile_at(next)) {
                            t.translation = ground(next, 0.);
                        }
                    }
                }
            },
            _ => {
                let friend = wounded
                    .iter()
                    .filter(|w| w.1.distance(pos) < 9.)
                    .find(|w| w.2 < 0.999)
                    .or(wounded.first());
                e.facing = dir;
                if let Some(&(friend, at, life)) = friend {
                    if life < 0.999 && at.distance(pos) < 7. {
                        healed.push((friend, dt * 8.));
                        e.pattern = Cast;
                        if e.timer == 0. {
                            Pulse::beam(&mut commands, pos, at, 0x7dffc0);
                            e.timer = 0.5;
                        }
                    } else {
                        e.pattern = Hunt;
                    }
                    if dist < 4.5 {
                        go(pos - dir * 3., 2.2);
                    } else if at.distance(pos) > 4. {
                        go(at, 1.9);
                    }
                } else if dist < 6. {
                    go(pos - dir * 3., 2.2);
                }
            }
        }
    }
    for (id, amount) in healed {
        if let Ok((_, mut e, _)) = enemies.get_mut(id)
            && e.hp > 0.
        {
            e.hp = (e.hp + amount).min(e.max);
            e.mended = 0.3;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn thermal_shock_requires_open_boiler_and_cold() {
        let mut e = Enemy::new(4);
        e.hit(1., Some(Effect::Ice), Vec2::X);
        assert_eq!(e.pattern, Pattern::Hunt);
        e.pattern = Pattern::Overheat;
        e.hit(1., Some(Effect::Steam), Vec2::X);
        assert_eq!(e.pattern, Pattern::Overheat);
        e.hit(1., Some(Effect::Water), Vec2::X);
        assert_eq!(e.pattern, Pattern::Stunned);
        let hp = e.hp;
        e.hit(10., None, Vec2::X);
        assert_eq!(hp - e.hp, 24.);
    }

    #[test]
    fn each_boss_window_accepts_its_own_answer() {
        use Effect::*;
        for (boss, good, bad) in [
            (BossKind::Ignara, Water, Fire),
            (BossKind::Ignara, Ice, Shards),
            (BossKind::Mare, Ice, Fire),
            (BossKind::Mare, Roots, Water),
            (BossKind::Zefira, Earth, Ice),
            (BossKind::Zefira, Fire, Air),
        ] {
            let mut e = Enemy::of(Kind::Boss(boss));
            e.pattern = Pattern::Open;
            e.hit(1., Some(bad), Vec2::X);
            assert_eq!(e.pattern, Pattern::Open, "{boss:?} com {bad:?}");
            e.hit(1., Some(good), Vec2::X);
            assert_eq!(e.pattern, Pattern::Stunned, "{boss:?} com {good:?}");
        }
    }

    #[test]
    fn colossus_plates_and_prismatic_ward_have_a_slow_way_out() {
        let mut e = Enemy::of(Kind::Boss(BossKind::Bragao));
        for _ in 0..2 {
            e.hit(10., Some(Effect::Blast), Vec2::X);
        }
        assert_eq!(e.plates, 2);
        for _ in 0..20 {
            e.hit(1., None, Vec2::X);
        }
        assert_eq!((e.plates, e.pattern), (0, Pattern::Stunned));
        let mut e = Enemy::of(Kind::Boss(BossKind::Aurelia));
        e.ward = Some(Rune::Fire);
        for _ in 0..5 {
            e.hit(1., Some(Effect::Magma), Vec2::X);
        }
        assert!(e.ward.is_some());
        e.hit(1., Some(Effect::Magma), Vec2::X);
        assert!(e.ward.is_none());
        e.ward = Some(Rune::Water);
        e.hit(1., Some(Effect::Roots), Vec2::X);
        assert!(e.ward.is_none());
    }
}
