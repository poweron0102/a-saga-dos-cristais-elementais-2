//! Parceiro controlado pelo jogo no modo solo.
//!
//! Regras: nunca atrapalha, desvia do que está marcado no chão, usa a runa que
//! vence o alvo e obedece às ordens. Quem decide o ritmo é a pessoa que joga.
use super::*;
use crate::game::{
    campaign::{
        counter,
        stages::{Goal, stage},
        terrain::{Geyser, Phase, Plate, Totem},
    },
    combat::ray,
    enemies::{BossKind, Kind, Pattern},
    hazards::{Area, Strike},
};

/// Memória curta do parceiro.
#[derive(Default)]
pub struct Brain {
    /// Tempo sem conseguir se aproximar de quem lidera.
    lost: f32,
    gap: f32,
    /// Tempo desde que o escudo ou as placas do chefe subiram. Quem joga tem
    /// a primeira chance de resolver.
    ward: f32,
    /// Esconderijo escolhido contra um golpe que só paredes seguram.
    refuge: Option<Vec2>,
    /// Espera entre construções do piloto automático.
    build: f32,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct Surroundings<'w, 's> {
    terrain: Res<'w, Terrain>,
    enemies: Query<'w, 's, (&'static Transform, &'static Enemy), Without<Hero>>,
    blocks: Query<'w, 's, &'static ConstructBlock>,
    strikes: Query<'w, 's, (&'static Strike, &'static Transform), Without<Hero>>,
    totems: Query<'w, 's, (&'static Totem, &'static Phase, &'static Transform), Without<Hero>>,
    plates: Query<'w, 's, (&'static Plate, &'static Phase, &'static Transform), Without<Hero>>,
    geysers: Query<'w, 's, (&'static Geyser, &'static Transform), Without<Hero>>,
    relics: Query<'w, 's, &'static Transform, (With<Relic>, Without<Hero>)>,
}

impl Surroundings<'_, '_> {
    /// Tempo até o primeiro golpe que atinge `p`.
    fn danger(&self, p: Vec2) -> Option<f32> {
        self.strikes
            .iter()
            .filter(|(s, t)| !s.ally && !s.cover_all() && s.threatens(t.translation.xz(), p))
            .map(|(s, _)| s.left.max(0.))
            .chain(
                self.geysers
                    .iter()
                    .filter(|(g, t)| {
                        (g.warning() > 0. || g.burning()) && t.translation.xz().distance(p) < 1.35
                    })
                    .map(|_| 0.4),
            )
            .min_by(f32::total_cmp)
    }

    fn escape(&self, pos: Vec2, wish: Vec2) -> Option<Vec2> {
        (0..16)
            .map(|i| {
                let d = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_8 * 1.);
                d * if i % 2 == 0 { 2.2 } else { 3.6 }
            })
            .filter(|d| self.terrain.clear(pos, pos + *d, 0.36) && self.danger(pos + *d).is_none())
            .min_by(|a, b| {
                let cost = |d: Vec2| d.length() - d.normalize().dot(wish) * 1.2;
                cost(*a).total_cmp(&cost(*b))
            })
    }
}

impl Strike {
    /// Golpe do qual não se foge correndo, só com cobertura.
    pub fn cover_all(&self) -> bool {
        self.cover && matches!(self.area, Area::Circle(r) if r > 10.)
    }
}

/// Runas que o parceiro escolhe contra um alvo.
/// Distância em que a tela mostra as runas de um totem e a ordem o alcança.
pub const TOTEM_SIGHT: f32 = 15.;

fn answer(e: &Enemy, patient: bool) -> [Option<Rune>; 2] {
    if e.ward.is_some() || e.plates > 0 {
        let rune = e.ward.or(e.affinity).filter(|_| !patient);
        return [rune.map(counter).or(Some(Rune::Fire)), None];
    }
    match (e.kind, e.pattern) {
        (Kind::Boss(BossKind::Caldeira), Pattern::Overheat) => [Some(Rune::Water), None],
        (Kind::Boss(BossKind::Mare), Pattern::Open) => [Some(Rune::Water), Some(Rune::Air)],
        (Kind::Boss(BossKind::Zefira), Pattern::Open) => [Some(Rune::Earth), None],
        (Kind::Golem, _) if e.guarded => [Some(Rune::Fire), Some(Rune::Earth)],
        _ => [e.affinity.map(counter), None],
    }
}

/// Escolhe as runas uma por tique. Verdadeiro quando a fila já é a desejada.
fn prepare(h: &Hero, input: &mut PlayerIntent, runes: [Option<Rune>; 2]) -> bool {
    let index = |r: Rune| Rune::ALL.iter().position(|x| *x == r);
    let [Some(first), second] = runes else {
        return true;
    };
    match (h.runes.0, second) {
        ([Some(a), None], None) if a == first => true,
        ([Some(a), Some(b)], Some(second)) if a == first && b == second => true,
        ([Some(a), None], Some(second)) if a == first => {
            // A segunda escolha e o disparo cabem no mesmo tique.
            input.selection = index(second);
            true
        }
        // Uma terceira escolha recomeça a fila, então serve para limpá-la.
        ([Some(_), None], _) => {
            input.selection = index(first);
            false
        }
        (_, None) => {
            input.selection = index(first);
            true
        }
        _ => {
            input.selection = index(first);
            false
        }
    }
}

type Pair<'a> = (
    &'a mut Hero,
    &'a mut PlayerIntent,
    &'a mut Transform,
    &'a Vitality,
);

/// Faz o jogo controlar também o herói ativo. Só para testes e medições.
#[derive(Resource, Default)]
pub struct Autopilot(pub bool);

/// Quem está sendo guiado neste tique e o que sabe do outro.
struct Seat<'a> {
    /// Verdadeiro para o herói que seria de quem joga.
    lead: bool,
    pos: Vec2,
    leader: Vec2,
    delta: Vec2,
    post: Option<Vec2>,
    life: &'a Vitality,
    ally: &'a Vitality,
    dt: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn think(
    time: Res<Time<Fixed>>,
    mode: Res<ControlMode>,
    run: Res<Run>,
    around: Surroundings,
    gear: Res<Loadout>,
    spatial: SpatialQuery,
    pilot: Res<Autopilot>,
    mut brains: Local<[Brain; 2]>,
    mut heroes: Query<Pair>,
) {
    let ControlMode::Solo(active) = *mode else {
        return;
    };
    let dt = time.delta_secs();
    let mut iter = heroes.iter_mut();
    let (Some(mut a), Some(mut b)) = (iter.next(), iter.next()) else {
        return;
    };
    if a.0.id != active {
        std::mem::swap(&mut a, &mut b);
    }
    let [first, second] = &mut *brains;
    if pilot.0 {
        steer(&around, &run, &gear, &spatial, first, &mut a, &b, None, dt);
    }
    let ping = a.1.ping.map(|order| {
        let at = a.2.translation.xz() + a.1.aim * a.1.distance.clamp(1.8, 9.);
        (order, at)
    });
    steer(
        &around,
        &run,
        &gear,
        &spatial,
        second,
        &mut b,
        &a,
        Some(ping),
        dt,
    );
}

type Order = Option<(TacticalPing, Vec2)>;

/// Um tique de decisão. `order` é `None` para o herói que lidera.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn steer(
    around: &Surroundings,
    run: &Run,
    gear: &Loadout,
    spatial: &SpatialQuery,
    brain: &mut Brain,
    me: &mut (Mut<Hero>, Mut<PlayerIntent>, Mut<Transform>, &Vitality),
    other: &(Mut<Hero>, Mut<PlayerIntent>, Mut<Transform>, &Vitality),
    order: Option<Order>,
    dt: f32,
) {
    let (h, input, t, v) = me;
    let (at, ally) = (&other.2, other.3);
    let lead = order.is_none();
    **input = default();
    if v.downed.is_some() {
        return;
    }
    let terrain = &*around.terrain;
    let pos = t.translation.xz();
    let leader = if lead { pos } else { at.translation.xz() };
    let delta = at.translation.xz() - pos;
    let follow = |d: Vec2, range: f32| {
        if d.length() > range {
            terrain.heading(pos, pos + d)
        } else {
            Vec2::ZERO
        }
    };
    input.aim = delta.normalize_or(h.facing);
    input.movement = if lead {
        Vec2::ZERO
    } else if delta.length() < 1.35 {
        -delta.try_normalize().unwrap_or(Vec2::X)
    } else {
        follow(delta, 2.6)
    };
    // Trocar de herói sobre uma placa deixa o parceiro de guarda nela.
    let duty = around
        .plates
        .iter()
        .filter(|(_, phase, _)| phase.0 == run.step)
        .map(|(plate, _, t)| (plate.pressed, t.translation.xz()))
        .collect::<Vec<_>>();
    let post = if lead {
        None
    } else {
        post(around, &duty, pos, leader)
    };
    // Perdido ou preso: reaparece ao lado de quem lidera.
    let stuck = delta.length() > 12.
        || (delta.length() > 4.5 && (delta.length() - brain.gap).abs() < dt * 0.6);
    brain.gap = delta.length();
    brain.lost = if stuck && !lead && post.is_none() && h.order.is_none() {
        brain.lost + dt
    } else {
        (brain.lost - dt * 2.).max(0.)
    };
    if brain.lost > 3. && ally.downed.is_none() {
        brain.lost = 0.;
        let spot = (0..8)
            .map(|i| leader + Vec2::from_angle(i as f32 * 0.785) * 1.4)
            .find(|p| terrain.fits(*p, 0.4) && around.danger(*p).is_none());
        if let Some(p) = spot {
            t.translation = ground(p, 0.);
            return;
        }
    }
    if let Some((ping, point)) = order.flatten() {
        h.order = Some((ping, point));
        h.order_time = if ping == TacticalPing::Follow { 9. } else { 5. };
    }
    let seat = Seat {
        lead,
        pos,
        leader,
        delta,
        post,
        life: v,
        ally,
        dt,
    };
    act(around, run, gear, h, input, &seat, brain);
    // O chão tem a palavra final: nada vale ficar numa marca.
    let looming = around
        .strikes
        .iter()
        .find(|(s, t)| s.cover_all() && !s.live() && t.translation.xz().distance(pos) < 17.5);
    if let Some((s, origin)) = looming {
        let origin = origin.translation.xz();
        let covered = |p: Vec2| {
            ray(
                spatial,
                origin,
                p - origin,
                0.5,
                SpatialQueryFilter::from_mask([Layer::ConstructBlock, Layer::Environment]),
            )
            .is_some()
        };
        // Só corre para o abrigo na segunda metade, depois de tentar a resposta.
        if s.left < s.total * 0.42 && !covered(pos) {
            if brain.refuge.is_none_or(|p| !covered(p)) {
                brain.refuge = terrain
                    .cells()
                    .map(|c| c.0)
                    .filter(|p| p.distance(pos) < 9. && terrain.fits(*p, 0.5) && covered(*p))
                    .min_by(|a, b| a.distance_squared(pos).total_cmp(&b.distance_squared(pos)));
            }
            if let Some(p) = brain.refuge {
                input.movement = terrain.heading(pos, p);
                input.dash = h.dash_cd == 0. && p.distance(pos) > 2.5;
            }
        } else if covered(pos) && s.left < s.total * 0.5 {
            input.movement = Vec2::ZERO;
        }
        return;
    }
    brain.refuge = None;
    if let Some(left) = around.danger(pos) {
        let wish = input.movement;
        if let Some(d) = around.escape(pos, wish) {
            input.movement = d.normalize();
            input.dash = left < 0.38 && h.dash_cd == 0.;
        } else if h.id == HeroId::Rudeus {
            input.secondary = left < 0.4;
        }
        return;
    }
    if input.movement != Vec2::ZERO
        && !input.dash
        && around.danger(pos + input.movement * 0.9).is_some()
    {
        input.movement = Vec2::ZERO;
    }
    // Desvia lateralmente quando o caminho direto está bloqueado.
    if input.movement != Vec2::ZERO
        && around
            .blocks
            .iter()
            .any(|b| b.pos.distance(pos + input.movement * 0.85) < 0.8)
    {
        input.movement = input.movement.perp();
    }
}

/// Placa que cabe ao parceiro: a que ele já ocupa, ou a que sobrou.
fn post(around: &Surroundings, duty: &[(bool, Vec2)], pos: Vec2, leader: Vec2) -> Option<Vec2> {
    let held = |p: Vec2| leader.distance(p) < 1.05;
    let safe = |p: Vec2| {
        around
            .geysers
            .iter()
            .all(|(g, t)| g.idle() || t.translation.xz().distance(p) > 1.2)
    };
    if let Some((_, p)) = duty
        .iter()
        .find(|(_, p)| pos.distance(*p) < 1.05 && !held(*p))
    {
        return safe(*p).then_some(*p);
    }
    if duty.len() < 2 || !duty.iter().any(|(_, p)| held(*p)) {
        return None;
    }
    duty.iter()
        .find(|(pressed, p)| !pressed && !held(*p) && safe(*p))
        .map(|(_, p)| *p)
}

fn act(
    around: &Surroundings,
    run: &Run,
    gear: &Loadout,
    h: &mut Hero,
    input: &mut PlayerIntent,
    seat: &Seat,
    brain: &mut Brain,
) {
    let &Seat {
        lead,
        pos,
        leader,
        delta,
        post,
        life: v,
        ally,
        dt,
    } = seat;
    let terrain = &*around.terrain;
    let follow = |d: Vec2, range: f32| {
        if d.length() > range {
            terrain.heading(pos, pos + d)
        } else {
            Vec2::ZERO
        }
    };
    if ally.downed.is_some() {
        input.movement = follow(delta, 1.3);
        input.interact = true;
        return;
    }
    if v.heal_cd == 0. {
        input.heal_ally = ally.hp < ally.max * 0.35 && delta.length() < 5.9;
        input.heal_self = !input.heal_ally && v.hp < v.max * 0.4;
    }
    let goal = stage(run.room).map(|s| s.steps[run.step].goal);
    if let Some((ping, point)) = h.order {
        use TacticalPing::*;
        let d = point - pos;
        input.aim = d.normalize_or_zero();
        input.distance = d.length();
        match (ping, h.id) {
            (Follow, _) => return,
            (Protect | Infuse, HeroId::Rudeus) if run.room >= 2 => {
                let prism = matches!(goal, Some(Goal::Locks(_)));
                let project = |kind| gear.projects(run.upgraded).iter().position(|g| g.has(kind));
                input.selection = prism
                    .then(|| project(BlockKind::CrystalPrism))
                    .flatten()
                    .or_else(|| project(BlockKind::MiniBallista));
                input.movement = follow(d, 4.);
                if d.length() <= 4. {
                    input.special = true;
                    h.order = None;
                }
                return;
            }
            (Infuse, HeroId::Mine) if !around.blocks.is_empty() => {
                if let Some(b) = around.blocks.iter().min_by(|a, b| {
                    a.pos
                        .distance_squared(point)
                        .total_cmp(&b.pos.distance_squared(point))
                }) {
                    let d = b.pos - pos;
                    input.aim = d.normalize_or_zero();
                    input.distance = d.length();
                    if d.length() > 6.5 {
                        input.movement = follow(d, 6.);
                        return;
                    }
                }
                if h.attack == 0. && h.mana >= 18. {
                    let runes = target(around, pos, leader, h.id)
                        .map(|(_, e)| answer(e, false))
                        .filter(|r| r[0].is_some())
                        .unwrap_or([Some(Rune::Water), None]);
                    if prepare(h, input, runes) {
                        input.special = true;
                        h.order = None;
                    }
                }
                return;
            }
            (Protect, HeroId::Mine) => {
                input.heal_ally = v.heal_cd == 0.;
                input.movement = follow(delta, 2.);
                return;
            }
            // Ordem sobre um totem: Mine lança o elemento gravado nele.
            (Combo | Infuse, HeroId::Mine) => {
                let nearest = |to: Vec2, reach: f32| {
                    around
                        .totems
                        .iter()
                        .filter(|(t, phase, _)| !t.lit && phase.0 == run.step)
                        .map(|(t, _, at)| (t.effect, at.translation.xz()))
                        .filter(|(_, p)| p.distance(to) < reach)
                        .min_by(|a, b| {
                            a.1.distance_squared(to)
                                .total_cmp(&b.1.distance_squared(to))
                        })
                };
                // Sem totem na mira, a ordem vale para o inimigo: a resposta certa.
                // Sem inimigos, vale para o totem que a tela está apontando.
                let near = nearest(point, 4.5);
                let foe = near
                    .is_none()
                    .then(|| target(around, pos, point, h.id))
                    .flatten();
                let totem = near.or_else(|| {
                    foe.is_none()
                        .then(|| nearest(leader, TOTEM_SIGHT))
                        .flatten()
                });
                let (aim, runes) = match (totem, foe) {
                    (Some((e, p)), _) => (p - pos, e.runes()),
                    (_, Some((d, e))) => (d, answer(e, false)),
                    _ => (d, [None; 2]),
                };
                input.aim = aim.normalize_or_zero();
                input.distance = aim.length();
                input.movement = follow(aim, 5.);
                if aim.length() < 9. && h.attack == 0. && prepare(h, input, runes) {
                    input.primary = true;
                    if totem.is_some() {
                        h.order_time = h.order_time.min(0.6);
                    } else {
                        h.order = None;
                    }
                }
                return;
            }
            _ => {
                input.movement = follow(d, 1.);
                input.primary = d.length() < 2.4;
                return;
            }
        }
    }
    if let Some(p) = post {
        input.movement = follow(p - pos, 0.25);
    }
    if h.id == HeroId::Mine {
        // Esfria a placa quente que a dupla está tentando ocupar.
        let hot = around.geysers.iter().find(|(g, t)| {
            let p = t.translation.xz();
            !g.idle()
                && p.distance(leader) < 4.5
                && around.plates.iter().any(|(_, phase, at)| {
                    phase.0 == run.step && at.translation.xz().distance(p) < 0.5
                })
        });
        if let Some((_, t)) = hot {
            let d = t.translation.xz() - pos;
            input.aim = d.normalize_or_zero();
            input.movement = follow(d, 2.8);
            if d.length() < 3.2 && h.attack == 0. && h.mana >= 24. {
                input.secondary = prepare(h, input, [Some(Rune::Water), None]);
            }
            return;
        }
        let ward = around
            .enemies
            .iter()
            .any(|(_, e)| e.ward.is_some() || e.plates > 0);
        brain.ward = if ward { brain.ward + dt } else { 0. };
        // Demorou demais para o escudo cair: mostra o caminho pelo prisma antigo.
        if brain.ward > 6.
            && let Some(relic) = around.relics.iter().next()
        {
            let d = relic.translation.xz() - pos;
            input.aim = d.normalize_or_zero();
            input.distance = d.length();
            input.movement = follow(d, 7.);
            input.primary = d.length() < 9. && h.attack == 0. && h.mana > 9.;
            return;
        }
    }
    let Some((d, e)) = target(around, pos, leader, h.id) else {
        return;
    };
    if delta.length() > 9. {
        return;
    }
    let boss = e.boss;
    input.aim = d.normalize_or_zero();
    input.distance = d.length();
    let place = |input: &mut PlayerIntent, m: Vec2| {
        if post.is_none() {
            input.movement = m;
        }
    };
    match h.id {
        HeroId::Rudeus => {
            // Quem lidera sem mãos humanas também constrói, como uma pessoa faria.
            if lead && run.room >= 4 && brain.build <= 0. && d.length() < 9. {
                input.special = true;
                input.selection = Some(0);
                input.distance = 2.2;
                brain.build = 7.;
                return;
            }
            brain.build -= dt;
            if e.airborne {
                // Fora de alcance: segura o escudo na direção dos projéteis.
                place(input, follow(delta, 2.2));
                input.secondary = d.length() < 9. && e.pattern == Pattern::Cast;
                return;
            }
            place(input, follow(d, e.radius() + 0.85));
            input.secondary = d.length() < 5.
                && matches!(e.pattern, Pattern::Swing | Pattern::Heat | Pattern::Charge);
            input.primary = d.length() < e.radius() + 1.7;
        }
        HeroId::Mine => {
            place(
                input,
                if d.length() < 2.8 {
                    -input.aim
                } else {
                    follow(d, 6.5)
                },
            );
            let window = matches!(e.pattern, Pattern::Open | Pattern::Overheat);
            // Na janela do chefe, deixa a vez para quem joga e só completa.
            if window && !lead && e.timer > 1.9 {
                return;
            }
            let reserve = if window {
                9.
            } else if boss {
                32.
            } else {
                24.
            };
            if d.length() < 10.5 && h.attack == 0. && h.mana > reserve {
                input.primary = prepare(h, input, answer(e, !lead && brain.ward < 7.));
            }
        }
    }
}

/// Inimigo mais perto, com preferência por quem ameaça quem lidera.
fn target<'a>(
    around: &'a Surroundings,
    pos: Vec2,
    leader: Vec2,
    id: HeroId,
) -> Option<(Vec2, &'a Enemy)> {
    around
        .enemies
        .iter()
        .filter(|(_, e)| e.arrive <= 0. && e.kind != Kind::Dummy)
        .map(|(t, e)| {
            let p = t.translation.xz();
            let mut score = p.distance(pos) + p.distance(leader) * 0.4;
            // Sentinelas primeiro para Mine: elas curam os outros.
            if id == HeroId::Mine && e.kind == Kind::Sentry {
                score -= 4.;
            }
            if id == HeroId::Rudeus && e.airborne {
                score += 6.;
            }
            (score, p - pos, e)
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, d, e)| (d, e))
}
