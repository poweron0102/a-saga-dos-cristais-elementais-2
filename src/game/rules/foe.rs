//! Inimigos: autômatos, ratos de corda, lançadores e barris. Todos têm massa, e o
//! arremesso é metade da luta.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Automaton,
    Rat,
    Thrower,
    Barrel,
    /// Pedaço da Caldeira. Quem anda e bate é o chefe.
    Part,
}

/// Parte da Caldeira que apanha em separado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Limb {
    /// -1 é a mão esquerda dela, 1 a direita.
    Hand(i8),
    Plate,
    Furnace,
    Mouth,
    /// Pedra que ela arremessou na fuga.
    Rock,
}

struct Sheet {
    hp: f32,
    mass: f32,
    speed: f32,
    r: f32,
    tall: f32,
    damage: f32,
    /// Estrago numa peça de máquina.
    wreck: f32,
    rhythm: f32,
    windup: f32,
    /// Alcance de quem ataca de longe.
    far: Option<f32>,
}

impl Kind {
    fn sheet(self) -> Sheet {
        let row = |hp, mass, speed, r, tall, damage, wreck, rhythm, windup, far| Sheet {
            hp,
            mass,
            speed,
            r,
            tall,
            damage,
            wreck,
            rhythm,
            windup,
            far,
        };
        match self {
            Self::Automaton => row(72., 1., 2.4, 0.34, 1.05, 12., 15., 1., 0.3, None),
            Self::Rat => row(16., 0.35, 3.8, 0.22, 0.5, 3., 6., 0.7, 0.12, None),
            Self::Thrower => row(58., 0.9, 2., 0.32, 1.2, 12., 26., 2.4, 0.55, Some(8.5)),
            Self::Barrel => row(6., 0.8, 0., 0.34, 0.8, 0., 0., 9., 9., None),
            Self::Part => row(1., 60., 0., 0.6, 1.2, 0., 0., 9., 9., None),
        }
    }
}

/// O que não pode acertar duas vezes seguidas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Again {
    Bump,
    Press,
    Ram(u32),
    Blade(u32, Key),
}

#[derive(Clone, Debug)]
pub struct Foe {
    pub id: u32,
    pub kind: Kind,
    pub limb: Option<Limb>,
    pub at: Vec2,
    pub vel: Vec2,
    pub ground: f32,
    /// Acima do chão. Negativo é caindo no buraco.
    pub y: f32,
    pub(super) vy: f32,
    pub angle: f32,
    /// Cambalhota de quem foi arremessado.
    pub tumble: f32,
    spin: f32,
    pub r: f32,
    pub tall: f32,
    pub mass: f32,
    pub hp: f32,
    pub max: f32,
    pub dead: bool,
    /// Segundos até terminar de nascer.
    pub born: f32,
    pub burn: f32,
    burn_tick: f32,
    pub frozen: f32,
    pub rooted: f32,
    pub blind: f32,
    pub stunned: f32,
    pub wet: f32,
    pub melted: f32,
    pub afloat: f32,
    pub shake: f32,
    /// Ainda no ar por causa de um arremesso.
    thrown: f32,
    pub floored: f32,
    /// O último tranco foi de uma máquina sem ninguém nela.
    pub(super) alone: bool,
    pub swing: f32,
    /// Armando o golpe.
    pub windup: f32,
    pub(super) wait: f32,
    pub pace: f32,
    ice_resist: i32,
    ice_until: f32,
    gauges: [f32; 11],
    /// Desligado, à espera de alguém chegar perto.
    pub asleep: bool,
    pub squad: Option<char>,
    pub fuse: bool,
    hits: Vec<(Again, f32)>,
}

impl Foe {
    pub fn feet(&self) -> f32 {
        self.ground + self.y
    }
    pub fn pos(&self) -> Vec3 {
        Vec3::new(self.at.x, self.feet(), self.at.y)
    }
    pub fn chest(&self) -> Vec3 {
        self.pos() + Vec3::Y * self.tall * 0.6
    }
    /// Conta como luta?
    pub fn fights(&self) -> bool {
        !self.dead && !self.asleep && self.limb.is_none() && self.kind != Kind::Barrel
    }
    /// Já nasceu e ainda está de pé.
    pub fn ready(&self) -> bool {
        !self.dead && self.born <= 0.
    }
    /// Dono de si: um golpe armado agora sai mesmo.
    pub(super) fn awake(&self) -> bool {
        self.stunned <= 0. && self.frozen <= 0. && self.floored <= 0. && self.afloat <= 0.
    }
    /// Marca a pancada e diz se ela vale.
    pub(super) fn again(&mut self, key: Again, now: f32, wait: f32) -> bool {
        match self.hits.iter_mut().find(|h| h.0 == key) {
            Some(h) if h.1 > now => return false,
            Some(h) => h.1 = now + wait,
            None => self.hits.push((key, now + wait)),
        }
        true
    }
    pub(super) fn settle(&mut self, land: &Land) {
        let Some(i) = land.find(self.at) else { return };
        if land.cells[i].tile == Tile::Void && land.cells[i].deck.is_none() {
            return;
        }
        let feet = self.feet();
        let floor = land.floor_of(i, feet);
        self.y = feet - floor;
        if (-STEP..0.).contains(&self.y) && self.vy <= 0. && self.ground != floor {
            self.y = 0.;
        }
        self.ground = floor;
    }
}

/// Em quem o inimigo está de olho.
struct Target {
    at: Vec2,
    feet: f32,
    chest: f32,
    who: Who,
    d: f32,
}

impl World {
    pub fn spawn(&mut self, kind: Kind, at: Vec2) -> u32 {
        let s = kind.sheet();
        let id = self.id();
        let hp = match kind {
            Kind::Barrel | Kind::Part => s.hp,
            _ => s.hp * self.toughness(),
        };
        let ground = self.ground(at, 0.).y;
        self.foes.push(Foe {
            id,
            kind,
            limb: None,
            at,
            vel: Vec2::ZERO,
            ground,
            y: 0.,
            vy: 0.,
            angle: self.rng.next() * 6.,
            tumble: 0.,
            spin: 0.,
            r: s.r,
            tall: s.tall,
            mass: s.mass,
            hp,
            max: hp,
            dead: false,
            born: 0.55,
            burn: 0.,
            burn_tick: 0.,
            frozen: 0.,
            rooted: 0.,
            blind: 0.,
            stunned: 0.,
            wet: 0.,
            melted: 0.,
            afloat: 0.,
            shake: 0.,
            thrown: 0.,
            floored: 0.,
            alone: false,
            swing: 0.,
            windup: 0.,
            wait: 0.4 + self.rng.next(),
            pace: 0.,
            ice_resist: 0,
            ice_until: 0.,
            gauges: [0.; 11],
            asleep: false,
            squad: None,
            fuse: false,
            hits: vec![],
        });
        id
    }

    pub(super) fn arrive(&mut self, a: Arrival) {
        for _ in 0..12 {
            let at = a.at + Vec2::new(self.rng.swing(), self.rng.swing()) * a.spread;
            let Some(i) = self.land.find(at) else {
                continue;
            };
            if self.land.firm(i) && !self.land.solid(i) {
                let id = self.spawn(a.kind, at);
                let at = self.foe(id).unwrap().pos();
                return self.cue(Cue::Portal(at));
            }
        }
    }

    // ---------- dano, impulso e estados ----------
    pub(super) fn hurt(&mut self, id: u32, hit: Hit) -> f32 {
        let Some(f) = self.foe_mut(id).filter(|f| !f.dead) else {
            return 0.;
        };
        if f.limb.is_some() {
            let Some(mut boss) = self.boiler.take() else {
                return 0.;
            };
            let d = boss.hurt(self, id, hit);
            self.boiler = Some(boss);
            return d;
        }
        if f.kind == Kind::Barrel {
            if hit.damage >= 5. || hit.mode == Mode::Fire {
                if self.bursting && !self.unmanned {
                    self.feat(Feat::Chain);
                }
                self.burst_barrel(id);
            }
            return 0.;
        }
        let mut damage = hit.damage;
        if f.melted > 0. {
            damage *= 1.4;
        }
        let blunt = matches!(
            hit.mode,
            Mode::Cut | Mode::Impact | Mode::Blast | Mode::Shot | Mode::Fall
        );
        let shatter = f.frozen > 0. && blunt && damage >= 3.;
        if shatter {
            f.frozen = 0.;
            damage = damage * 3. + 8.;
        }
        f.hp -= damage;
        f.shake = 0.15;
        let (at, dead) = (f.pos(), f.hp <= 0.);
        let top = at + Vec3::Y * f.tall;
        if shatter {
            self.cue(Cue::Shatter(at + Vec3::Y * 0.6));
            self.feat(Feat::Shatter);
            for q in self.foes_near(at.xz(), 1.7, Some(id)) {
                self.hurt(q, Hit::new(9., Mode::Magic));
            }
        }
        if !hit.quiet || dead {
            self.cue(Cue::Hurt {
                foe: id,
                at: top,
                damage,
                boss: false,
                dead,
            });
        }
        if dead {
            self.kill(id, hit.mode);
        }
        damage
    }

    pub fn kill(&mut self, id: u32, mode: Mode) {
        let Some(f) = self.foe_mut(id).filter(|f| !f.dead) else {
            return;
        };
        f.dead = true;
        let (kind, at) = (f.kind, f.pos());
        *self.falls.entry(mode).or_default() += 1;
        self.judge(id, mode);
        self.cue(Cue::Died {
            foe: id,
            kind,
            at,
            mode,
        });
    }

    pub(super) fn burst_barrel(&mut self, id: u32) {
        let Some(f) = self.foe_mut(id).filter(|f| !f.dead) else {
            return;
        };
        f.dead = true;
        let at = f.pos() + Vec3::Y * 0.4;
        self.burst(at, 2.7, 75., 10.);
    }
    /// O estouro de um barril, solto ou preso numa máquina.
    pub(super) fn burst(&mut self, at: Vec3, r: f32, damage: f32, push: f32) {
        let before = std::mem::replace(&mut self.bursting, true);
        self.explode(at, r, damage, push, true);
        self.bursting = before;
    }

    pub(super) fn foes_near(&self, p: Vec2, r: f32, but: Option<u32>) -> Vec<u32> {
        self.foes
            .iter()
            .filter(|f| f.ready() && Some(f.id) != but && f.at.distance(p) < r)
            .map(|f| f.id)
            .collect()
    }

    /// Joga o corpo. A massa segura, flutuar solta.
    pub(super) fn fling(&mut self, id: u32, dir: Vec2, push: f32, up: f32) {
        let side = if self.rng.next() < 0.5 { -1. } else { 1. };
        let alone = self.unmanned;
        let Some(f) = self.foe_mut(id).filter(|f| !f.dead && f.limb.is_none()) else {
            return;
        };
        f.alone = alone;
        let k = f.mass.powf(-0.75)
            * if f.afloat > 0. { 1.9 } else { 1. }
            * if f.rooted > 0. { 0.25 } else { 1. };
        let dir = unit(dir);
        let (now, v) = (f.vel.dot(dir), (push * k).min(17.));
        if now < v {
            f.vel += dir * (v - now.max(0.));
        }
        if up > 0. {
            f.vy = f.vy.max((up * k.powf(0.6)).min(12.));
        }
        if v > 3. || f.vy > 3. {
            f.floored = f.floored.max(0.55);
            f.thrown = 2.5;
            f.windup = 0.;
            f.spin = side * (4. + v);
        }
    }

    pub(super) fn affect(&mut self, id: u32, e: Effect, dir: Vec2) {
        let now = self.time;
        let Some(f) = self.foe_mut(id).filter(|f| !f.dead) else {
            return;
        };
        if f.limb.is_some() {
            if let Some(mut boss) = self.boiler.take() {
                boss.affect(self, id, e);
                self.boiler = Some(boss);
            }
            return;
        }
        if f.kind == Kind::Barrel {
            if e.hot() {
                self.burst_barrel(id);
            }
            return;
        }
        let at = f.pos();
        match e {
            Effect::Ice => {
                if f.frozen <= 0. {
                    f.ice_resist = if now < f.ice_until {
                        (f.ice_resist + 1).min(3)
                    } else {
                        0
                    };
                }
                f.ice_until = now + 8.;
                f.frozen = f.frozen.max(3. * 0.55f32.powi(f.ice_resist));
                f.burn = 0.;
                f.windup = 0.;
                self.cue(Cue::Freeze(at));
            }
            Effect::Fire if f.wet > 0. => {
                f.wet = 0.;
                self.cue(Cue::Douse(at));
            }
            Effect::Fire | Effect::Magma => {
                f.frozen = 0.;
                f.burn = if e == Effect::Magma { 5. } else { 3.2 };
                if e == Effect::Magma {
                    f.melted = 8.;
                }
            }
            Effect::Water => {
                f.wet = 7.;
                f.burn = 0.;
            }
            Effect::Roots => f.rooted = 3.,
            Effect::Earth => f.stunned = f.stunned.max(0.9),
            Effect::Steam => {
                f.afloat = 2.;
                f.blind = 1.;
            }
            Effect::Air => self.fling(id, dir, 7., 3.),
            Effect::Blast => {
                self.cue(Cue::Boom {
                    at: at + Vec3::Y * 0.5,
                    r: 1.,
                    effect: None,
                });
                self.fling(id, dir, 8., 6.);
            }
            Effect::Arcane | Effect::Shards => {}
        }
    }

    /// Arma temperada soma elemento aos poucos. Molhado congela três vezes mais rápido.
    pub(super) fn gauge(&mut self, id: u32, e: Effect, q: f32, dir: Vec2) {
        if e == Effect::Arcane {
            return;
        }
        let Some(f) = self.foe_mut(id).filter(|f| !f.dead) else {
            return;
        };
        let k = if e == Effect::Ice && f.wet > 0. {
            3.
        } else {
            1.
        };
        let g = &mut f.gauges[e as usize];
        *g += q * k;
        if *g >= 1. {
            *g = 0.;
            self.affect(id, e, dir);
        }
    }

    /// Magia que encosta num inimigo.
    pub(super) fn touch_foe(&mut self, id: u32, e: Effect, force: f32, dir: Vec2) {
        let Some(f) = self.foe_mut(id).filter(|f| f.ready()) else {
            return;
        };
        let dir = unit(dir);
        if e == Effect::Ice && f.wet > 0. {
            f.frozen = 0.;
        }
        let mode = match e {
            Effect::Blast => Mode::Blast,
            Effect::Shards => Mode::Cut,
            Effect::Earth => Mode::Impact,
            _ => Mode::Magic,
        };
        // Para a boca da Caldeira, magia é magia.
        let mode = if f.limb.is_some() { Mode::Magic } else { mode };
        self.hurt(id, Hit::new(e.damage() * force, mode).along(dir));
        match e {
            Effect::Air => {
                if self.foe(id).is_some_and(|f| f.burn > 0.) {
                    self.fan_fire(id);
                }
                self.fling(id, dir, 8.5 * force, 4.);
            }
            Effect::Blast => self.fling(id, dir, 9.5, 7.),
            e => {
                self.affect(id, e, dir);
                if e == Effect::Water {
                    self.fling(id, dir, 4., 0.);
                }
            }
        }
    }

    /// O vento passa o fogo de um inimigo para os vizinhos.
    fn fan_fire(&mut self, id: u32) {
        let from = self.foe(id).unwrap().chest();
        for q in self.foes_near(from.xz(), 1.9, Some(id)) {
            let f = self.foe(q).unwrap();
            if f.burn > 0. || f.wet > 0. || f.kind == Kind::Barrel {
                continue;
            }
            self.feat(Feat::Flames);
            let f = self.foe(q).unwrap();
            let to = f.chest();
            self.affect(q, Effect::Fire, Vec2::ZERO);
            self.cue(Cue::Flare(from, to));
        }
    }

    // ---------- mexer ----------
    pub(super) fn step_foe(&mut self, id: u32, dt: f32) {
        let Some(f) = self.foe_mut(id).filter(|f| !f.dead) else {
            return;
        };
        f.shake = (f.shake - dt).max(0.);
        if f.limb.is_some() {
            return;
        }
        if f.born > 0. {
            f.born -= dt;
            return;
        }
        for t in [
            &mut f.frozen,
            &mut f.rooted,
            &mut f.blind,
            &mut f.stunned,
            &mut f.wet,
            &mut f.melted,
            &mut f.afloat,
            &mut f.thrown,
            &mut f.swing,
        ] {
            *t = (*t - dt).max(0.);
        }
        if f.burn > 0. {
            f.burn -= dt;
            f.burn_tick += dt;
            if f.burn_tick > 0.4 {
                f.burn_tick = 0.;
                self.hurt(id, Hit::new(3., Mode::Fire).quiet());
            }
        }
        let Some(air) = self.fall_foe(id, dt) else {
            return;
        };
        if !self.push_foe(id, air, dt) {
            return;
        }
        let Some(f) = self.foe_mut(id).filter(|f| !f.dead) else {
            return;
        };
        if air || f.floored > 0. {
            f.tumble += f.spin * dt;
            if !air {
                f.spin *= (-7. * dt).exp();
                f.floored -= dt;
                if f.floored <= 0. {
                    f.tumble = 0.;
                    f.spin = 0.;
                }
            }
        } else {
            f.tumble = 0.;
        }
        f.pace = 0.;
        let idle =
            air || f.floored > 0. || f.vel.length() >= 2.6 || f.frozen > 0. || f.stunned > 0.;
        if !idle && f.kind != Kind::Barrel {
            self.think(id, dt);
        }
        self.unstick(id);
    }

    /// Altura do corpo. Devolve se está no ar, ou `None` se morreu.
    fn fall_foe(&mut self, id: u32, dt: f32) -> Option<bool> {
        let k = self.foe_index(id).filter(|&k| !self.foes[k].dead)?;
        let f = &mut self.foes[k];
        let cell = self.land.find(f.at);
        let firm = cell.is_some_and(|i| {
            self.land.firm(i) || self.land.cells[i].deck.is_some() && self.land.stands(i, f.feet())
        });
        if f.afloat > 0. {
            f.y = ease(f.y, 1.15, dt * 4.);
            f.vy = 0.;
            return Some(true);
        }
        if f.y <= 0.001 && f.vy <= 0. && firm {
            return Some(false);
        }
        f.vy -= GRAVITY * dt;
        f.y += f.vy * dt;
        if f.y <= 0. && firm && f.y > -0.5 {
            let v = -f.vy;
            f.y = 0.;
            let tossed = f.thrown > 0. || f.floored > 0. || v > 7.5;
            f.vy = if tossed && v > 5. { v * 0.28 } else { 0. };
            if tossed && v > 4. {
                f.floored = f.floored.max(0.5);
            }
            if v > 7.5 {
                let (at, barrel) = (f.pos(), f.kind == Kind::Barrel);
                self.cue(Cue::Thump(at, v));
                self.hurt(id, Hit::new((v - 6.) * 4.5, Mode::Fall));
                if barrel && v > 8. {
                    self.burst_barrel(id);
                }
            }
            return self.foe(id).filter(|f| !f.dead).map(|_| true);
        }
        let river = cell.is_some_and(|i| self.land.cells[i].tile == Tile::River);
        if f.y < -3.2 || f.y < -0.4 && river {
            let at = f.pos();
            let barrel = f.kind == Kind::Barrel;
            self.cue(if river {
                Cue::Splash(at)
            } else {
                Cue::Abyss(at)
            });
            if barrel {
                self.foes[k].dead = true;
            } else {
                self.kill(id, if river { Mode::River } else { Mode::Pit });
            }
            return None;
        }
        Some(true)
    }

    fn wall_for_foe(&self, f: &Foe, p: Vec2) -> Option<Option<usize>> {
        let Some(i) = self.land.find(p) else {
            return Some(None);
        };
        let sunk = f.y < -0.05 && self.land.firm(i);
        (sunk || self.land.bars(i, f.feet(), STEP)).then_some(Some(i))
    }

    /// Anda com o impulso que tem, batendo em parede. Devolve se continua vivo.
    fn push_foe(&mut self, id: u32, air: bool, dt: f32) -> bool {
        let Some(f) = self.foe(id) else { return false };
        if f.vel.length() <= 0.02 {
            return true;
        }
        let mut to = f.at + f.vel * dt;
        let edge = Vec2::new(f.vel.x.signum(), f.vel.y.signum()) * f.r * 0.8;
        for side in [Vec2::X, Vec2::Y] {
            let Some(f) = self.foe(id).filter(|f| !f.dead) else {
                return false;
            };
            // Um eixo por vez, para escorregar pela parede.
            let free = if side == Vec2::X {
                Vec2::new(to.x + edge.x, f.at.y)
            } else {
                Vec2::new(to.x, to.y + edge.y)
            };
            let Some(cell) = self.wall_for_foe(f, free) else {
                continue;
            };
            let v = f.vel.dot(side).abs();
            let at = f.at;
            self.bang(id, v, cell);
            let Some(f) = self.foe_mut(id).filter(|f| !f.dead) else {
                return false;
            };
            f.vel -= side * f.vel.dot(side) * 1.35;
            to += side * (at - to).dot(side);
        }
        let k = self.foe_index(id).unwrap();
        let f = &mut self.foes[k];
        f.at = to;
        f.settle(&self.land);
        let frost = self.land.cell(f.at).is_some_and(|c| c.frost > 0.);
        let drag = match f.kind {
            _ if air => 0.5,
            Kind::Barrel => 1.4,
            _ if frost => 1.,
            _ => 5.5,
        };
        f.vel *= (-drag * dt).exp();
        true
    }

    /// Bateu na parede. Espeto mata, pancada forte fere.
    fn bang(&mut self, id: u32, v: f32, cell: Option<usize>) {
        let f = self.foe(id).unwrap();
        let at = f.pos() + Vec3::Y * 0.5;
        if f.kind == Kind::Barrel {
            if v > 5. {
                self.burst_barrel(id);
            }
        } else if v > 4. && cell.is_some_and(|i| self.land.cells[i].spikes) {
            self.cue(Cue::Impale(at));
            self.hurt(id, Hit::new(999., Mode::Spike));
        } else if v > 5. {
            self.hurt(id, Hit::new((v - 3.4) * 4.4, Mode::Impact));
            self.cue(Cue::Thump(at, v));
        }
    }

    /// Tira do meio da parede quem foi parar dentro dela.
    fn unstick(&mut self, id: u32) {
        let Some(f) = self.foe(id).filter(|f| !f.dead && f.y < 0.9) else {
            return;
        };
        let at = f.at;
        if self.land.find(at).is_some_and(|i| !self.land.solid(i)) {
            return;
        }
        let free = |i, d| (self.land.firm(i) && !self.land.solid(i)).then_some(d);
        if let Some(i) = self.land.nearest(at, free) {
            let p = self.land.spot(i);
            let k = self.foe_index(id).unwrap();
            let f = &mut self.foes[k];
            f.at += (p - at) * 0.3;
            f.settle(&self.land);
        }
    }

    // ---------- cabeça ----------
    fn target_of(&self, f: &Foe) -> Option<Target> {
        let mut best = None;
        let mut least = f32::INFINITY;
        for h in &self.heroes {
            if h.ride.is_some() || !h.able() {
                continue;
            }
            let d = h.at.distance(f.at);
            if d < least {
                least = d;
                best = Some(Target {
                    at: h.at,
                    feet: h.feet(),
                    chest: h.feet() + 0.6,
                    who: Who::Hero(h.who),
                    d,
                });
            }
        }
        for m in &self.machines {
            if m.phase != Phase::Live || m.at.distance(f.at) - m.radius - 0.6 >= least {
                continue;
            }
            for b in &m.blocks {
                if b.h - m.ground > 1.5 && f.kind != Kind::Thrower {
                    continue;
                }
                let d = b.at.distance(f.at) - 0.3;
                // Cada inimigo tem uma peça preferida.
                let taste = match f.kind {
                    Kind::Rat if b.part == Part::Wheel => 1.6,
                    Kind::Thrower if b.part.shoots() || b.part == Part::Reliquary => 1.5,
                    _ => 0.,
                };
                if d - 0.6 - taste < least {
                    least = d - 0.6 - taste;
                    best = Some(Target {
                        at: b.at,
                        feet: m.ground,
                        chest: b.h,
                        who: Who::Piece(m.id, b.key),
                        d,
                    });
                }
            }
        }
        best
    }

    fn think(&mut self, id: u32, dt: f32) {
        let k = self.foe_index(id).unwrap();
        if self.foes[k].asleep {
            return self.stir(k);
        }
        let s = self.foes[k].kind.sheet();
        let Some(a) = self.target_of(&self.foes[k]) else {
            return;
        };
        let f = &mut self.foes[k];
        let dir = (a.at - f.at) / a.d.max(1e-3);
        f.angle += gap(angle_of(dir), f.angle).clamp(-dt * 9., dt * 9.);
        f.wait -= dt;
        if f.blind > 0. {
            return;
        }
        if f.windup > 0. {
            f.windup -= dt;
            if f.windup <= 0. {
                self.strike(id, &s, a);
            }
            return;
        }
        let (at, feet) = (f.at, f.feet());
        let reach = s.far.unwrap_or(f.r + 0.62);
        let level = s.far.is_some() || (a.feet - feet).abs() <= STEP;
        let eye = Vec3::new(at.x, feet + 0.8, at.y);
        let seen = s.far.is_none() || self.land.clear(eye, Vec3::new(a.at.x, a.chest, a.at.y));
        let f = &mut self.foes[k];
        if a.d < reach && seen && level && f.wait <= 0. {
            f.windup = s.windup;
            f.wait = s.rhythm * (0.85 + self.rng.next() * 0.3);
            return;
        }
        if f.rooted > 0. {
            return;
        }
        if s.far.is_some_and(|far| a.d < far * 0.55) {
            return self.walk_foe(k, -dir, s.speed * 0.8 * dt);
        }
        if a.d < reach * 0.85 && seen && level {
            return;
        }
        let quick = if f.burn > 0. { 1.2 } else { 1. };
        let mut way = dir;
        let direct =
            a.d < 1.6 && level || a.d < 5. && self.land.straight(at, feet, a.at, STEP, false);
        if !direct && let Some(p) = self.land.descend(&self.prey, at, feet) {
            way = unit(p - at);
        }
        self.walk_foe(k, way, s.speed * dt * quick);
        self.foes[k].pace = s.speed;
    }

    /// Autômato desligado: acorda com alguém perto ou com pancada, e chama a turma.
    fn stir(&mut self, k: usize) {
        let f = &self.foes[k];
        if f.hp >= f.max && !self.near(f.at, 4.4) {
            return;
        }
        let (squad, at) = (f.squad, f.pos());
        for q in &mut self.foes {
            if q.squad == squad {
                q.asleep = false;
            }
        }
        self.foes[k].asleep = false;
        self.cue(Cue::Woke(at));
    }

    fn walk_foe(&mut self, k: usize, dir: Vec2, d: f32) {
        for step in [Vec2::new(dir.x * d, 0.), Vec2::new(0., dir.y * d)] {
            let f = &self.foes[k];
            let (to, feet) = (f.at + step, f.feet());
            let nose = to + Vec2::new(dir.x.signum(), dir.y.signum()) * f.r * 0.7;
            let ok = [to, nose].iter().all(|p| {
                self.land
                    .find(*p)
                    .is_some_and(|i| !self.land.bars(i, feet, STEP))
            }) && self.land.find(to).is_some_and(|i| {
                self.land.stands(i, feet) && feet - self.land.floor_of(i, feet) <= DROP
            });
            if ok {
                let f = &mut self.foes[k];
                f.at = to;
                f.settle(&self.land);
            }
        }
    }

    /// O golpe que ele está armando vai pegar este herói? Pedra ainda não conta.
    pub(super) fn threatens(&self, f: &Foe, i: usize) -> bool {
        let level = |t: &Target| t.d < f.r + 1.3 && (t.feet - f.feet()).abs() <= STEP;
        f.kind.sheet().far.is_none()
            && f.limb.is_none()
            && self
                .target_of(f)
                .is_some_and(|t| t.who == Who::Hero(i) && level(&t))
    }

    fn strike(&mut self, id: u32, s: &Sheet, a: Target) {
        let f = self.foe_mut(id).unwrap();
        f.swing = 0.25;
        let (at, feet) = (f.at, f.feet());
        if s.far.is_some() {
            const V: f32 = 7.5;
            let dir = unit(a.at - at);
            let from = at + facing(f.angle) * 0.5;
            let t = a.d.max(1.) / V;
            self.stones.push(Stone {
                at: from,
                y: feet + 1.,
                vel: dir * V,
                // Sobe em arco e desce em cima do alvo, em qualquer altura.
                vy: (a.chest - feet - 1.) / t + 0.5 * STONE_FALL * t,
                left: 2.4,
                damage: s.damage,
                back: false,
            });
            return self.cue(Cue::Toss(Vec3::new(from.x, feet + 1., from.y)));
        }
        if a.d > f.r + 1.2 || (a.feet - feet).abs() > STEP {
            return;
        }
        match a.who {
            Who::Hero(i) => {
                let way = self.heroes[i].at - at;
                self.hurt_hero(i, s.damage, way);
            }
            Who::Piece(m, key) => self.hurt_block(m, key, s.wreck),
            _ => {}
        }
    }

    /// Inimigo contra inimigo: separa, e quem vem voando derruba os outros.
    pub(super) fn collide(&mut self) {
        let now = self.time;
        let near: Vec<usize> = (0..self.foes.len())
            .filter(|&k| self.zone.contains(self.foes[k].at))
            .collect();
        for (n, &i) in near.iter().enumerate() {
            for &j in &near[n + 1..] {
                let (a, b) = (&self.foes[i], &self.foes[j]);
                if a.dead || b.dead || a.limb.is_some() || b.limb.is_some() {
                    continue;
                }
                let (to, reach) = (b.at - a.at, a.r + b.r);
                let d = to.length().max(0.01);
                if d > reach || (a.feet() - b.feet()).abs() > 0.9 {
                    continue;
                }
                let dir = to / d;
                let (ma, mb) = (a.mass, b.mass);
                let p = (reach - d) * 0.5 * 1.6 / (ma + mb);
                self.nudge(i, -dir * p * mb);
                self.nudge(j, dir * p * ma);
                let (a, b) = (&self.foes[i], &self.foes[j]);
                let v = (a.vel - b.vel).dot(dir);
                if v <= 4.5 {
                    continue;
                }
                let (hit, by, way) = if a.vel.length() > b.vel.length() {
                    (j, i, dir)
                } else {
                    (i, j, -dir)
                };
                if !self.foes[hit].again(Again::Bump, now, 0.3) {
                    continue;
                }
                let (hit_id, by_id) = (self.foes[hit].id, self.foes[by].id);
                let (hit_mass, by_mass) = (self.foes[hit].mass, self.foes[by].mass);
                let at = self.foes[hit].pos() + Vec3::Y * 0.5;
                self.cue(Cue::Thump(at, v));
                let alone = self.foes[by].alone;
                if self.foes[by].fights() && self.foes[hit].fights() && !alone {
                    self.feat(Feat::Bowl);
                }
                let k = (by_mass / hit_mass).min(1.6);
                self.hurt(hit_id, Hit::new((v - 2.5) * 3. * k, Mode::Impact));
                self.fling(hit_id, way, v * 0.8 * by_mass, 3.);
                if let Some(f) = self.foe_mut(hit_id) {
                    f.alone = alone;
                }
                if self.foes[by].kind == Kind::Barrel {
                    self.burst_barrel(by_id);
                } else {
                    self.foes[by].vel *= 0.6;
                    self.hurt(by_id, Hit::new((v - 3.) * 2., Mode::Impact).quiet());
                }
            }
        }
    }

    pub(super) fn settle_foe(&mut self, k: usize) {
        self.foes[k].settle(&self.land);
    }

    fn nudge(&mut self, k: usize, by: Vec2) {
        let f = &self.foes[k];
        let (to, feet) = (f.at + by, f.feet());
        let ok = self.land.find(to).is_some_and(|i| {
            !self.land.bars(i, feet, STEP) && (self.land.stands(i, feet) || f.y > 0.1)
        });
        if ok {
            let f = &mut self.foes[k];
            f.at = to;
            f.settle(&self.land);
        }
    }

    // ---------- pedras ----------
    pub(super) fn step_stones(&mut self, dt: f32) {
        for k in (0..self.stones.len()).rev() {
            let s = &mut self.stones[k];
            s.left -= dt;
            if !s.back {
                s.vy -= STONE_FALL * dt;
            }
            s.y += s.vy * dt;
            s.at += s.vel * dt;
            let s = s.clone();
            let mut gone = s.left <= 0.;
            if s.back {
                let hit = self.foes.iter().find(|f| {
                    !f.dead
                        && f.at.distance(s.at) < f.r + 0.25
                        && (f.feet() - 0.3..f.feet() + f.tall + 0.3).contains(&s.y)
                });
                if let Some(id) = hit.map(|f| f.id) {
                    self.feat(Feat::Return);
                    self.hurt(id, Hit::new(24., Mode::Shot).along(unit(s.vel)));
                    self.fling(id, s.vel, 6., 0.);
                    gone = true;
                }
            } else {
                gone |= self.stone_hits(k, &s);
            }
            let wall = self
                .land
                .cell(s.at)
                .is_none_or(|c| c.barrier() > s.y - 0.1 && c.tile != Tile::River);
            if (gone || wall) && k < self.stones.len() {
                self.stones.remove(k);
                self.cue(Cue::Spark(Vec3::new(s.at.x, s.y, s.at.y)));
            }
        }
    }

    /// Acertou alguém da dupla ou uma peça? O escudo devolve.
    fn stone_hits(&mut self, k: usize, s: &Stone) -> bool {
        for i in 0..2 {
            let h = &self.heroes[i];
            if h.down > 0.
                || h.ride.is_some()
                || h.at.distance(s.at) >= 0.42
                || !(-0.2..1.3).contains(&(s.y - h.feet()))
            {
                continue;
            }
            let dir = h.dir;
            if h.guard && -unit(s.vel).dot(dir) > 0.2 {
                let s = &mut self.stones[k];
                s.back = true;
                s.vel = dir * 13.;
                s.vy = 0.;
                s.left = 2.;
                let at = Vec3::new(s.at.x, s.y, s.at.y);
                self.cue(Cue::Spark(at));
                return false;
            }
            self.hurt_hero(i, s.damage, s.vel);
            return true;
        }
        let hit = self.machines.iter().find_map(|m| {
            let b = m
                .blocks
                .iter()
                .find(|b| b.at.distance(s.at) < 0.45 && (b.h - s.y).abs() < 0.5)?;
            Some((m.id, b.key))
        });
        if let Some((m, key)) = hit {
            self.hurt_block(m, key, Kind::Thrower.sheet().wreck);
        }
        hit.is_some()
    }
}

const STONE_FALL: f32 = 9.;
