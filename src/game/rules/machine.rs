//! Máquinas do Rudeus em campo: um corpo rígido no plano feito de peças, cada uma
//! com vida própria. Sobem meia laje, caem de barranco e afundam no que não aguenta.
use super::*;
use foe::Again;
use parts::{CORE, FRONT, Plan, SIDES};
use spell::Form;

/// De quão longe uma máquina sem piloto vê um inimigo.
pub(super) const SIGHT: f32 = 15.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// As peças se juntam no ar.
    Building,
    Falling,
    Live,
    /// Velha e desligada: três marteladas a acordam.
    Dormant,
}

/// O que quem dirige está pedindo.
#[derive(Clone, Copy, Debug, Default)]
pub struct Command {
    pub dir: Vec2,
    pub fire: bool,
    pub aim: Option<Vec2>,
}

/// Magia guardada num Relicário.
#[derive(Clone, Debug)]
pub struct Charge {
    pub spell: Arc<Spell>,
    pub left: f32,
    pub max: f32,
    lance: u32,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub key: Key,
    pub part: Part,
    /// Lado para onde aponta, de 0 a 5.
    pub face: u8,
    pub hp: f32,
    pub max: f32,
    /// 0 inteira, 1 amassada, 2 quase caindo.
    pub wear: u8,
    /// Lugar em relação ao centro de massa, com a máquina virada para o norte.
    pub local: Vec2,
    pub at: Vec2,
    pub vel: Vec2,
    /// Altura absoluta do centro.
    pub h: f32,
    pub dir: Vec2,
    pub cutting: bool,
    pub shake: f32,
    /// Dardo carregado: elemento, força e até quando vale.
    pub dose: Option<(Effect, f32)>,
    dose_end: f32,
    pub charge: Option<Charge>,
    wait: f32,
    fresh: bool,
}

#[derive(Clone, Debug)]
pub struct Machine {
    pub id: u32,
    pub slot: Option<usize>,
    pub name: String,
    pub at: Vec2,
    pub vel: Vec2,
    pub ground: f32,
    pub y: f32,
    vy: f32,
    pub angle: f32,
    pub spin: f32,
    pub phase: Phase,
    pub t: f32,
    pub plan: Plan,
    /// Como foi chamada, para o conserto saber o que falta.
    pub blueprint: Plan,
    pub blocks: Vec<Block>,
    pub mass: f32,
    center: Vec2,
    inertia: f32,
    pub radius: f32,
    pub wheels: u32,
    speed: f32,
    skew: f32,
    pub charge: u32,
    pub effect: Option<Effect>,
    pub effect_left: f32,
    pub turbo: f32,
    /// Casca de pedra.
    pub shell: f32,
    /// Fornalha em pane: segundos até explodir.
    pub panic: f32,
    boost: f32,
    pub(super) echo: f32,
    tempered: f32,
    pub command: Option<Command>,
    /// Impulso da largada, na fuga.
    pub rush: f32,
    stuck: f32,
    reverse: f32,
    reverse_side: f32,
    beats: u32,
    /// Atolada na areia.
    pub mired: bool,
    /// Muda quando a tela precisa remontar as peças.
    pub version: u32,
}

impl Machine {
    pub fn holds(&self, part: Part) -> bool {
        self.blocks.iter().any(|b| b.part == part)
    }
    pub fn seat(&self, hero: usize) -> Option<&Block> {
        let part = if hero == RUDEUS {
            Part::Driver
        } else {
            Part::Rider
        };
        self.blocks.iter().find(|b| b.part == part)
    }
    /// Fração da vida que resta, contando as peças que caíram.
    pub fn health(&self) -> f32 {
        let now: f32 = self.blocks.iter().map(|b| b.hp.max(0.)).sum();
        now / self.blueprint.hp()
    }
    pub fn pos(&self) -> Vec3 {
        Vec3::new(self.at.x, self.ground + self.y, self.at.y)
    }
    fn block(&self, key: Key) -> Option<&Block> {
        self.blocks.iter().find(|b| b.key == key)
    }
    fn block_mut(&mut self, key: Key) -> Option<&mut Block> {
        self.blocks.iter_mut().find(|b| b.key == key)
    }

    /// Refaz massa, raio e peças a partir do projeto. Quem já existia guarda a vida.
    fn build(&mut self, plan: Plan, seed: f32) {
        let old = std::mem::take(&mut self.blocks);
        let had = !old.is_empty();
        self.mass = plan.mass();
        let place = |k: Key| Vec2::new(k[0] as f32, k[2] as f32) * BLOCK;
        let center = plan
            .0
            .iter()
            .map(|(k, p)| place(*k) * p.part.sheet().mass)
            .sum::<Vec2>()
            / self.mass;
        let shift = center - self.center;
        self.center = center;
        self.inertia = 0.;
        self.radius = 0.;
        for (k, p) in &plan.0 {
            let sheet = p.part.sheet();
            let local = place(*k) - center;
            self.inertia += sheet.mass * (local.length_squared() + 0.06);
            self.radius = self.radius.max(local.length() + BLOCK * 0.7);
            let kept = old.iter().find(|b| b.key == *k && b.part == p.part);
            let mut b = kept.cloned().unwrap_or(Block {
                key: *k,
                part: p.part,
                face: p.dir,
                hp: sheet.hp,
                max: sheet.hp,
                wear: 0,
                local,
                at: self.at,
                vel: Vec2::ZERO,
                h: 0.,
                dir: Vec2::NEG_Y,
                cutting: false,
                shake: 0.,
                dose: None,
                dose_end: 0.,
                charge: None,
                wait: 0.6 + seed * 0.5,
                fresh: true,
            });
            b.local = local;
            b.face = p.dir;
            b.fresh = true;
            self.blocks.push(b);
        }
        self.wheels = plan.wheels();
        self.speed = plan.speed();
        self.skew = if self.wheels > 0 {
            let side = |b: &Block| {
                if b.part == Part::Wheel && b.face == FRONT {
                    b.local.x
                } else {
                    0.
                }
            };
            self.blocks.iter().map(side).sum::<f32>() / self.wheels as f32
        } else {
            0.
        };
        self.charge = plan.charge();
        self.plan = plan;
        self.version += 1;
        if had {
            self.at += turn(shift, self.angle);
        }
    }

    /// Leva cada peça para o lugar dela no mundo.
    fn arrange(&mut self, dt: f32) {
        let base = self.ground + self.y;
        for b in &mut self.blocks {
            let at = self.at + turn(b.local, self.angle);
            b.vel = if dt > 0. && !b.fresh {
                (at - b.at) / dt
            } else {
                Vec2::ZERO
            };
            b.fresh = false;
            b.at = at;
            b.h = base + (b.key[1] as f32 + 0.5) * BLOCK;
            let s = SIDES[b.face as usize];
            b.dir = turn(Vec2::new(s[0] as f32, s[2] as f32), self.angle);
        }
    }

    fn base(&self) -> impl Iterator<Item = &Block> {
        self.blocks.iter().filter(|b| b.key[1] == 0)
    }

    /// 0 inteira, 1 amassada, 2 quase caindo. Devolve o ponto se piorou.
    fn rate(&mut self, key: Key) -> Option<(Vec3, u8)> {
        let b = self.block_mut(key)?;
        let f = b.hp / b.max;
        let wear = match f {
            f if f < 0.34 => 2,
            f if f < 0.67 => 1,
            _ => 0,
        };
        let old = std::mem::replace(&mut b.wear, wear);
        let at = Vec3::new(b.at.x, b.h, b.at.y);
        if old != wear {
            self.version += 1;
        }
        (wear > old).then_some((at, wear))
    }
}

/// Altura em que uma base se apoia: o chão mais alto que segura peças bastantes.
fn level(land: &Land, base: &[Vec2], feet: f32) -> Option<f32> {
    let mut floors: Vec<f32> = base
        .iter()
        .filter_map(|p| {
            let i = land.find(*p)?;
            let floor = land.floor_of(i, feet + CURB);
            let holds = land.firm(i) || land.cells[i].deck == Some(floor);
            (holds && floor <= feet + CURB).then_some(floor)
        })
        .collect();
    floors.sort_by(|a, b| b.total_cmp(a));
    floors.iter().copied().find(|g| {
        let held = floors
            .iter()
            .filter(|f| (g - CURB..=g + 0.01).contains(*f))
            .count();
        held as f32 >= base.len() as f32 * 0.38
    })
}

impl World {
    // ---------- chamar e recolher ----------
    /// O lugar mais perto onde a máquina cabe inteira, no mesmo nível, num chão que
    /// aguenta o peso. O fantasma e a queda usam a mesma conta.
    pub fn find_room(&self, plan: &Plan, at: Vec2, angle: f32, feet: f32) -> Option<(Vec2, f32)> {
        let mass = plan.mass();
        let place = |k: Key| Vec2::new(k[0] as f32, k[2] as f32) * BLOCK;
        let center = plan
            .0
            .iter()
            .map(|(k, p)| place(*k) * p.part.sheet().mass)
            .sum::<Vec2>()
            / mass;
        let locals: Vec<Vec2> = plan
            .keys()
            .filter(|k| k[1] == 0)
            .map(|k| turn(place(k) - center, angle))
            .collect();
        let fits = |p: Vec2| -> Option<f32> {
            let first = self.land.floor(p, feet + STEP);
            if (first - feet).abs() > STEP {
                return None;
            }
            let mut high = first;
            for l in &locals {
                let i = self.land.find(p + *l)?;
                let c = &self.land.cells[i];
                let floor = self.land.floor_of(i, first + CURB);
                let weak = c
                    .over
                    .is_some_and(|o| o.kind.frail() || o.kind == Crossing::Sand);
                let holds = self.land.firm(i) && !weak || c.deck == Some(floor);
                if !holds || self.land.solid(i) || (floor - first).abs() > CURB {
                    return None;
                }
                high = high.max(floor);
            }
            Some(high)
        };
        for r in 0..=6 {
            let r = r as f32 * 0.5;
            for i in 0..if r > 0. { 12 } else { 1 } {
                let p = at + Vec2::from_angle(i as f32 * 0.524) * r;
                if let Some(y) = fits(p) {
                    return Some((p, y));
                }
            }
        }
        None
    }

    /// As peças se juntam no ar e a máquina cai em cima de quem estiver embaixo.
    pub fn summon(
        &mut self,
        plan: &Plan,
        at: Vec2,
        angle: f32,
        slot: Option<usize>,
        feet: f32,
    ) -> Result<u32, &'static str> {
        if !plan.ready() {
            return Err("Projeto vazio");
        }
        let (at, ground) = self
            .find_room(plan, at, angle, feet)
            .ok_or("Sem espaço aqui")?;
        let id = self.id();
        let mut m = Machine {
            id,
            slot,
            name: plan.name(),
            at,
            vel: Vec2::ZERO,
            ground,
            y: 2.1,
            vy: 0.,
            angle,
            spin: 0.,
            phase: Phase::Building,
            t: 0.,
            plan: plan.clone(),
            blueprint: plan.clone(),
            blocks: vec![],
            mass: 1.,
            center: Vec2::ZERO,
            inertia: 1.,
            radius: 1.,
            wheels: 0,
            speed: 0.,
            skew: 0.,
            charge: 0,
            effect: None,
            effect_left: 0.,
            turbo: 0.,
            shell: 0.,
            panic: 0.,
            boost: 1.,
            echo: 0.,
            tempered: 0.,
            command: None,
            rush: 0.,
            stuck: 0.,
            reverse: 0.,
            reverse_side: 1.,
            beats: 0,
            mired: false,
            version: 0,
        };
        // Chamar de novo traz a mesma máquina, com os estragos e a magia guardada.
        let twins: Vec<u32> = self
            .machines
            .iter()
            .filter(|q| slot.is_some() && q.slot == slot)
            .map(|q| q.id)
            .collect();
        for q in twins {
            let old = self.machine(q).unwrap();
            if old.blueprint.same(plan) && old.phase == Phase::Live && old.panic <= 0. {
                m.blocks = old.blocks.clone();
                m.center = old.center;
                m.build(old.plan.clone(), 0.);
                m.at = at;
            }
            self.recall(q, true);
        }
        if m.blocks.is_empty() {
            let seed = self.rng.next();
            m.build(plan.clone(), seed);
        }
        while self.machines.iter().map(|q| q.charge).sum::<u32>() + m.charge > self.limits.field {
            let Some(first) = self.machines.first().map(|q| q.id) else {
                break;
            };
            self.recall(first, false);
        }
        m.arrange(0.);
        self.machines.push(m);
        self.cue(Cue::Summon(id));
        Ok(id)
    }

    /// Máquina velha largada no chão.
    pub fn leave(&mut self, plan: &Plan, at: Vec2, angle: f32, slot: usize) -> u32 {
        let feet = self.land.floor(at, 99.);
        let id = self
            .summon(plan, at, angle, Some(slot), feet)
            .expect("lugar para a máquina velha");
        let m = self.machine_mut(id).unwrap();
        m.phase = Phase::Dormant;
        m.y = 0.;
        for k in m.plan.clone().keys() {
            let b = m.block_mut(k).unwrap();
            b.hp = b.max * if b.part == Part::Furnace { 0.3 } else { 0.55 };
            m.rate(k);
        }
        m.arrange(0.);
        self.cues.clear();
        id
    }

    pub fn recall(&mut self, id: u32, swap: bool) {
        let Some(k) = self.machines.iter().position(|m| m.id == id) else {
            return;
        };
        self.empty_seats(id);
        let m = self.machines.remove(k);
        self.cue(Cue::Recall {
            slot: m.slot,
            swap,
            health: m.health(),
            blocks: m
                .blocks
                .iter()
                .map(|b| (b.part, Vec3::new(b.at.x, b.h, b.at.y)))
                .collect(),
        });
    }

    fn empty_seats(&mut self, id: u32) {
        for i in 0..2 {
            if self.heroes[i].ride == Some(id) {
                self.dismount(i);
            }
        }
    }

    /// Põe a máquina de pé num ponto, já andando. É como a fuga começa.
    pub fn ready_car(&mut self, id: u32, at: Vec2, angle: f32) {
        let ground = self.land.floor(at, 99.);
        let m = self.machine_mut(id).unwrap();
        m.phase = Phase::Live;
        m.at = at;
        m.ground = ground;
        m.y = 0.;
        m.vy = 0.;
        m.angle = angle;
        m.arrange(0.);
    }

    // ---------- andar ----------
    pub(super) fn step_machine(&mut self, id: u32, dt: f32) {
        let Some(k) = self.machines.iter().position(|m| m.id == id) else {
            return;
        };
        let now = self.time;
        let m = &mut self.machines[k];
        m.t += dt;
        match m.phase {
            Phase::Dormant => {
                m.arrange(0.);
                return self.push_heroes(id, dt);
            }
            Phase::Building => {
                if m.t > 0.42 {
                    m.phase = Phase::Falling;
                }
                return;
            }
            Phase::Falling => {
                m.vy -= 40. * dt;
                m.y += m.vy * dt;
                let down = m.y <= 0.;
                if down {
                    m.y = 0.;
                    m.vy = 0.;
                    m.phase = Phase::Live;
                }
                m.arrange(0.);
                if down {
                    self.land_machine(id);
                }
                return;
            }
            Phase::Live => {}
        }
        for b in &mut m.blocks {
            b.shake = (b.shake - dt).max(0.);
        }
        for t in [&mut m.effect_left, &mut m.turbo, &mut m.shell, &mut m.rush] {
            *t = (*t - dt).max(0.);
        }
        if m.effect_left <= 0. {
            m.effect = None;
        }
        if m.panic > 0. {
            m.panic -= dt;
            if m.panic <= 0. {
                return self.blow_up(id);
            }
        }
        m.boost = if m.panic > 0. {
            1.7
        } else if m.turbo > 0. {
            1.45
        } else {
            1.
        };
        self.drive(k, dt);
        if !self.rest(k, dt) {
            return;
        }
        let m = &mut self.machines[k];
        m.angle += m.spin * dt;
        m.at += m.vel * dt;
        m.arrange(dt);
        if m.y > -0.5 {
            self.walls(id);
        }
        self.contacts(id, now);
        let Some(m) = self.machine(id) else { return };
        for (key, part) in m.blocks.iter().map(|b| (b.key, b.part)).collect::<Vec<_>>() {
            match part {
                Part::Saw => self.saw(id, key, dt),
                Part::Reliquary => self.reliquary(id, key, dt),
                _ => {}
            }
            if self.machine(id).is_none() {
                return;
            }
        }
        self.push_heroes(id, dt);
    }

    fn land_machine(&mut self, id: u32) {
        let m = self.machine(id).unwrap();
        let (at, feet, r) = (m.at, m.ground, m.radius);
        self.cue(Cue::Landed(m.pos(), r + 0.8));
        for q in self.foes_near(at, r + 1.4, None) {
            let f = self.foe(q).unwrap();
            let to = f.at - at;
            if to.length() >= r + 0.8 + f.r || (f.feet() - feet).abs() > 1.5 {
                continue;
            }
            if f.kind != Kind::Barrel {
                self.hurt(q, Hit::new(16., Mode::Impact));
            }
            self.fling(q, to + Vec2::X * 0.1, 9., 5.);
        }
        for h in &mut self.heroes {
            let to = h.at - at;
            if h.ride.is_none() && to.length() < r && (h.feet() - feet).abs() < 1.5 {
                h.shove(unit(to + Vec2::X * 0.1), 5.);
            }
        }
    }

    /// Chão embaixo da máquina: sobe meia laje, cai de barranco, quebra o que é
    /// frágil. Devolve `false` se ela se foi.
    fn rest(&mut self, k: usize, dt: f32) -> bool {
        let m = &self.machines[k];
        let base: Vec<Vec2> = m.base().map(|b| b.at).collect();
        let feet = m.ground + m.y;
        let found = level(&self.land, &base, feet);
        let cells: Vec<usize> = base.iter().filter_map(|p| self.land.find(*p)).collect();
        let on =
            |i: &usize, kind: Crossing| self.land.cells[*i].over.is_some_and(|o| o.kind == kind);
        let mired = cells.iter().any(|i| on(i, Crossing::Sand));
        if m.y < 0.1 {
            let mut weak = cells.clone();
            weak.sort_unstable();
            weak.dedup();
            for i in weak {
                self.strain(i, dt);
            }
        }
        let m = &mut self.machines[k];
        m.mired = mired;
        if let Some(g) = found.filter(|g| *g != m.ground) {
            m.y = (feet - g).max(0.);
            m.ground = g;
        }
        if m.y > 0. || m.vy > 0. || found.is_none() {
            m.vy -= GRAVITY * dt;
            m.y += m.vy * dt;
            if m.y <= 0. && m.y > -0.6 && found.is_some() {
                let hard = m.vy < -6.;
                m.y = 0.;
                m.vy = 0.;
                if hard {
                    let (at, r) = (m.pos(), m.radius);
                    self.cue(Cue::Landed(at, r));
                }
            }
        }
        let m = &mut self.machines[k];
        let (id, y) = (m.id, m.y);
        if y < -0.6 {
            m.spin += dt * 3.;
            self.empty_seats(id);
        }
        if y < -4. {
            let m = self.machines.remove(k);
            let wet = self.land.cell(m.at).is_some_and(|c| c.tile == Tile::River);
            self.cue(if wet {
                Cue::Splash(m.pos())
            } else {
                Cue::Abyss(m.pos())
            });
            self.cue(Cue::MachineLost {
                slot: m.slot,
                name: m.name,
                fell: true,
            });
            return false;
        }
        true
    }

    /// Motor e direção. Sem piloto, caça sozinha e evita beirada e barranco.
    fn drive(&mut self, k: usize, dt: f32) {
        let m = &self.machines[k];
        let front = facing(m.angle);
        let (mut gas, mut helm) = (0., 0.);
        if let Some(c) = m.command.filter(|_| m.wheels > 0) {
            if c.dir != Vec2::ZERO {
                let d = gap(angle_of(c.dir), m.angle);
                if d.abs() > 2.3 && m.vel.length() < 2. {
                    gas = -0.7;
                    helm = -(gap(d + std::f32::consts::PI, 0.) * 3.).clamp(-1., 1.);
                } else {
                    helm = (d * 3.4).clamp(-1., 1.);
                    gas = if d.abs() > 1.1 { 0.45 } else { 1. };
                }
            }
        } else if m.wheels > 0 {
            (gas, helm) = self.hunt_foes(k, dt);
        }
        let m = &mut self.machines[k];
        if m.y > 0.15 {
            return;
        }
        let mut along = m.vel.dot(front);
        let mut side = m.vel.x * front.y - m.vel.y * front.x;
        if m.wheels > 0 {
            let slow = if m.mired { 0.1 } else { 1. };
            let want = gas * m.speed * m.boost * slow * if m.rush > 0. { 1.3 } else { 1. };
            along += (want - along) * (dt * (2. + m.wheels as f32 * 5. / m.mass)).min(1.);
            side *= (-7. * dt).exp();
            let turn = helm * (2.9 + 2. / (m.mass * 0.2).max(1.));
            let grip = if m.wheels > 1 { 9. } else { 3. };
            m.spin += (turn - m.spin) * (dt * grip).min(1.);
            m.spin -= m.skew * along * dt * 5.;
        } else {
            let v = along.hypot(side);
            let q = (v - dt * 13.).max(0.) / v.max(1e-4);
            along *= q;
            side *= q;
            m.spin *= (-5. * dt).exp();
        }
        m.vel = front * along + Vec2::new(front.y, -front.x) * side;
        m.vel = m.vel.clamp_length_max(14.);
        if m.command.is_some() && m.wheels > 0 {
            self.brake(k);
        }
    }

    fn hunt_foes(&mut self, k: usize, dt: f32) -> (f32, f32) {
        let m = &self.machines[k];
        let (at, feet) = (m.at, m.ground);
        let near = self
            .foes
            .iter()
            .filter(|f| f.fights() && f.ready())
            .map(|f| (f.at.distance(at), f.at))
            .filter(|f| f.0 < SIGHT)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let (goal, stop) = match near {
            Some((_, p)) if self.land.straight(at, feet, p, CURB, false) => (p, 0.),
            Some((_, p)) => {
                let one = self.land.descend(&self.hunt, at, feet);
                let two = one.and_then(|q| {
                    self.land
                        .descend(&self.hunt, q, self.land.floor(q, feet + CURB))
                        .or(Some(q))
                });
                (two.unwrap_or(p), 0.)
            }
            None => {
                let h = self.heroes.iter().find(|h| h.down <= 0.);
                (h.unwrap_or(&self.heroes[0]).at, 3.2)
            }
        };
        let to = goal - at;
        let turn_by = gap(angle_of(to), m.angle);
        let mut gas = 0.;
        let mut helm = (turn_by * 3.).clamp(-1., 1.);
        if to.length() > stop {
            gas = match turn_by.abs() {
                a if a > 1.3 => 0.35,
                a if a > 0.6 => 0.6,
                _ => 1.,
            };
        } else {
            helm = (turn_by * 2.).clamp(-1., 1.);
        }
        let front = facing(m.angle);
        let side = Vec2::new(front.y, -front.x);
        let speed = m.vel.length();
        let look = m.radius * 0.75 + 0.35 + speed * 0.3;
        let rough = |p: Vec2| !self.land.smooth(at, feet, p);
        let edge = [-0.5, 0., 0.5]
            .iter()
            .any(|l| rough(at + front * look + side * *l));
        let behind = rough(at - front * (m.radius + 0.4));
        let flip = if self.rng.next() < 0.5 { -1. } else { 1. };
        let m = &mut self.machines[k];
        if edge {
            m.reverse = m.reverse.max(0.35);
        }
        m.stuck = if gas != 0. && speed < 0.35 {
            m.stuck + dt
        } else {
            (m.stuck - dt * 2.).max(0.)
        };
        if m.stuck > 0.9 {
            m.stuck = 0.;
            m.reverse = 0.8;
            m.reverse_side = flip;
        }
        if m.reverse > 0. {
            m.reverse -= dt;
            gas = if behind { 0. } else { -0.75 };
            helm = if helm != 0. { -helm } else { m.reverse_side };
        }
        (gas, helm)
    }

    /// Com piloto, o carro para na beirada e desliza ao longo dela.
    fn brake(&mut self, k: usize) {
        let m = &self.machines[k];
        let feet = m.ground + m.y;
        let base: Vec<Vec2> = m.base().map(|b| b.at).collect();
        let hold = |by: Vec2| {
            base.iter()
                .filter(|p| {
                    self.land.find(**p + by).is_none_or(|i| {
                        // Na fuga ele também desvia de pilar. Parede rachada, não.
                        self.land.solid(i) && (!self.fleeing || self.land.cells[i].tile.brittle())
                            || self.land.stands(i, feet)
                                && feet - self.land.floor_of(i, feet) <= DROP
                    })
                })
                .count()
        };
        let (now, least) = (hold(Vec2::ZERO), base.len() as f32 * 0.7);
        let free = |by: Vec2| {
            let q = hold(by);
            q as f32 >= least || (now as f32) < least && q >= now
        };
        let by = m.vel * 0.16;
        // Na fuga ele também desvia de pilar e de muro. Parede rachada, não. `slack` é
        // a folga que ele quer de cada lado.
        let bare = |by: Vec2, slack: f32| {
            base.iter().all(|p| {
                [-slack, slack].into_iter().all(|x| {
                    self.land
                        .find(*p + by + Vec2::X * x)
                        .is_some_and(|i| !self.land.solid(i) || self.land.cells[i].tile.brittle())
                })
            })
        };
        let runs = |by: Vec2, slack: f32| hold(by) as f32 >= least && bare(by, slack);
        const EASY: f32 = 0.3;
        let ahead = Vec2::new(by.x, by.y.min(-0.5));
        // O escorregão para o lado acaba logo. O chão reto à frente também conta.
        if self.fleeing && !(runs(ahead, EASY) && runs(Vec2::new(0., ahead.y), EASY)) {
            // Na fuga ele não para: raspa a beirada até a faixa livre mais perto. Faixa
            // do outro lado de um pilar não serve, porque ele não o atravessa. Num
            // aperto, vale a que só deixa passar raspando.
            let lane = [EASY, 0.05].into_iter().find_map(|slack| {
                let mut open = [1., -1.].map(Some);
                (1..40).find_map(|n| {
                    open.iter_mut().find_map(|side| {
                        let x = (*side)? * n as f32 * 0.25;
                        if !bare(Vec2::new(x, 0.), 0.) {
                            *side = None;
                            return None;
                        }
                        runs(Vec2::new(x, -0.8), slack).then_some(x)
                    })
                })
            });
            // Beirada ao lado: segue reto rente a ela, quase sem perder velocidade.
            let along = runs(Vec2::new(0., -0.6), EASY)
                || lane.is_none() && runs(Vec2::new(0., -0.6), 0.05);
            let lane = lane.or(along.then_some(0.));
            if let Some(x) = lane {
                let at = m.pos();
                let m = &mut self.machines[k];
                m.vel = if along {
                    Vec2::new(0., -m.vel.length() * 0.97)
                } else {
                    Vec2::new(x.signum() * m.vel.x.abs().max(3.6), 0.)
                };
                if self.rng.next() < 0.25 {
                    self.cue(Cue::Spark(at));
                }
                return;
            }
        }
        let m = &mut self.machines[k];
        if free(by) {
        } else if free(Vec2::new(by.x, 0.)) {
            m.vel.y = 0.;
        } else if free(Vec2::new(0., by.y)) {
            m.vel.x = 0.;
        } else {
            m.vel = Vec2::ZERO;
        }
    }

    /// Peça contra parede: empurra de volta, com giro. Pancada forte amassa.
    fn walls(&mut self, id: u32) {
        const R: f32 = 0.33;
        let keys: Vec<Key> = self
            .machine(id)
            .unwrap()
            .blocks
            .iter()
            .filter(|b| b.key[1] <= 1)
            .map(|b| b.key)
            .collect();
        for key in keys {
            let Some(b) = self.machine(id).and_then(|m| m.block(key)) else {
                continue;
            };
            // Numa escada de lajes o degrau seguinte se mede do chão embaixo da peça.
            let mut low = b.h - BLOCK / 2.;
            if key[1] == 0 {
                low = low.max(self.land.floor(b.at, low + CURB));
            }
            let part = b.part;
            let from = ((b.at - R) / CELL).floor().as_ivec2();
            let to = ((b.at + R) / CELL).floor().as_ivec2();
            for j in from.y..=to.y {
                for i in from.x..=to.x {
                    let cell = self.land.index(i, j);
                    if cell.is_some_and(|c| {
                        !(self.land.solid(c) && self.land.cells[c].barrier() > low
                            || self.land.bars(c, low, CURB) && !self.land.solid(c))
                    }) {
                        continue;
                    }
                    if !self.bump(id, key, part, cell, Vec2::new(i as f32, j as f32) * CELL, R) {
                        return;
                    }
                }
            }
        }
        self.machines_apart(id);
    }

    /// Resolve uma peça contra um bloco. Devolve `false` se a máquina mudou.
    fn bump(
        &mut self,
        id: u32,
        key: Key,
        part: Part,
        cell: Option<usize>,
        corner: Vec2,
        r: f32,
    ) -> bool {
        let cracked = cell.is_some_and(|c| self.land.cells[c].tile.brittle());
        let fleeing = self.fleeing;
        let m = self.machine_mut(id).unwrap();
        let Some(b) = m.block(key).map(|b| (b.at, b.h)) else {
            return false;
        };
        let touch = b.0.clamp(corner, corner + CELL);
        let away = b.0 - touch;
        let mut d = away.length();
        if d > r {
            return true;
        }
        let normal = if d < 0.001 {
            d = -0.2;
            unit(m.at - b.0)
        } else {
            away / d
        };
        let push = normal * (r - d);
        m.at += push;
        for q in &mut m.blocks {
            q.at += push;
        }
        let arm = b.0 + push - m.at;
        let v = m.vel + Vec2::new(arm.y, -arm.x) * m.spin;
        let into = -v.dot(normal);
        if into <= 0. {
            return true;
        }
        let heavy = matches!(part, Part::Spikes | Part::Fist | Part::Plate);
        // Na fuga até um carro aos pedaços atravessa a parede: não há como dar ré.
        let hard = if fleeing { 6. } else { 40. };
        if let Some(c) = cell
            && cracked
            && into * m.mass * if heavy { 1.8 } else { 1. } > hard
        {
            m.vel *= 0.7;
            self.crumble(c);
            self.topple(c);
            return true;
        }
        let lever = normal.x * arm.y - normal.y * arm.x;
        let j = 1.2 * into / (1. / m.mass + lever * lever / m.inertia);
        m.vel += normal * j / m.mass;
        m.spin += j * lever / m.inertia;
        if into > 3.5 {
            self.cue(Cue::Crash(Vec3::new(touch.x, b.1, touch.y), into));
        }
        if part == Part::Barrel && into > 4. {
            self.lose_block(id, key);
            return false;
        }
        if into > 6.5 && !matches!(part, Part::Spikes | Part::Fist) {
            let k = if part == Part::Plate { 5. } else { 9. };
            self.hurt_block(id, key, (into - 5.5) * k);
        }
        self.machine(id).is_some()
    }

    fn machines_apart(&mut self, id: u32) {
        let m = self.machine(id).unwrap().clone();
        let mut push = Vec2::ZERO;
        for o in &self.machines {
            if o.id == id || o.phase != Phase::Live || o.at.distance(m.at) > o.radius + m.radius {
                continue;
            }
            for a in &m.blocks {
                for b in &o.blocks {
                    let to = a.at - b.at;
                    let d = to.length();
                    if (a.h - b.h).abs() <= 0.5 && (0.01..0.6).contains(&d) {
                        push += to / d * (0.6 - d) * 0.5;
                    }
                }
            }
        }
        let m = self.machine_mut(id).unwrap();
        m.at += push;
        m.vel += push * 6.;
    }

    /// Atropelar: a peça que encosta empurra, prensa e fere.
    fn contacts(&mut self, id: u32, now: f32) {
        let Some(m) = self.machine(id) else { return };
        let (at, radius) = (m.at, m.radius);
        let near: Vec<u32> = self
            .foes
            .iter()
            .filter(|f| f.ready() && f.at.distance(at) <= radius + f.r + 0.5)
            .map(|f| f.id)
            .collect();
        for q in near {
            let keys: Vec<Key> = match self.machine(id) {
                Some(m) => m.blocks.iter().map(|b| b.key).collect(),
                None => return,
            };
            for key in keys {
                if !self.contact(id, key, q, now) {
                    break;
                }
            }
        }
    }

    fn contact(&mut self, id: u32, key: Key, q: u32, now: f32) -> bool {
        let Some(m) = self.machine(id) else {
            return false;
        };
        let Some(b) = m.block(key).cloned() else {
            return true;
        };
        let (mass, effect) = (m.mass, m.effect);
        let Some(k) = self.foe_index(q).filter(|&k| !self.foes[k].dead) else {
            return false;
        };
        let f = &self.foes[k];
        if b.h - 0.33 > f.feet() + f.tall + 0.05 || b.h + 0.33 < f.feet() - 0.1 {
            return true;
        }
        let to = f.at - b.at;
        let reach = f.r + 0.32;
        let d = to.length().max(0.01);
        if d > reach {
            return true;
        }
        let normal = to / d;
        let total = mass + f.mass;
        let pen = reach - d;
        let behind = f.at + normal * (pen + f.r * 0.85);
        let feet = f.feet();
        let stuck = self
            .land
            .find(behind)
            .is_none_or(|i| self.land.bars(i, feet, STEP));
        let (foe_mass, foe_vel, barrel) = (f.mass, f.vel, f.kind == Kind::Barrel);
        if !stuck {
            self.foes[k].at += normal * pen * mass / total;
            self.settle_foe(k);
        }
        let back = if stuck { pen } else { pen * foe_mass / total };
        self.machine_mut(id).unwrap().at -= normal * back;
        let v = (b.vel - foe_vel).dot(normal);
        if v < 0.6 {
            return true;
        }
        let point = self.foes[k].pos();
        if stuck && v > 1.5 && self.foes[k].again(Again::Press, now, 0.25) {
            self.hurt(q, Hit::new(6. + v * 2.5, Mode::Impact));
            self.cue(Cue::Thump(point + Vec3::Y * 0.5, 6.));
            if self.foe(q).is_none_or(|f| f.dead) {
                return false;
            }
        }
        let f = &mut self.foes[k];
        if f.vel.dot(normal) < v && f.limb.is_none() {
            f.vel += normal * v * 1.1 * mass / total;
        }
        let j = v * foe_mass / total * 0.7;
        self.machine_mut(id).unwrap().vel -= normal * j;
        if v <= 3. || !self.foes[k].again(Again::Ram(id), now, 0.3) {
            return true;
        }
        if b.part == Part::Barrel && v > 4. {
            self.lose_block(id, key);
            return false;
        }
        let strong = if b.part == Part::Plate { 1.4 } else { 1. };
        let hit = Hit::new((v - 2.2) * 3.6 * strong, Mode::Impact).along(normal);
        self.hurt(q, hit);
        self.cue(Cue::Thump(Vec3::new(point.x, b.h, point.z), v));
        if barrel {
            return self.foe(q).is_some_and(|f| !f.dead);
        }
        self.fling(q, normal, v * 1.35 * strong, (v * 0.75).min(6.));
        if let Some(e) = effect {
            self.gauge(q, e, 0.6, normal);
        }
        true
    }

    /// A máquina é sólida para quem está a pé. Quem ficou dentro dela sai inteiro
    /// pelo lado livre mais perto, em vez de ser espremido entre as peças.
    fn push_heroes(&mut self, id: u32, dt: f32) {
        const HALF: f32 = BLOCK / 2. + 0.24;
        /// Passo de saída: rápido, mas sem teleporte.
        const HASTE: f32 = 12.;
        let m = self.machine(id).unwrap();
        let (vel, angle, middle, reach) = (m.vel, m.angle, m.at, m.radius + 0.4);
        let blocks: Vec<(Vec2, f32)> = m
            .blocks
            .iter()
            .filter(|b| b.key[1] <= 1)
            .map(|b| (b.local, b.h))
            .collect();
        for i in 0..2 {
            let hero = &self.heroes[i];
            if hero.ride.is_some() || hero.sinking > 0. || hero.at.distance(middle) > reach {
                continue;
            }
            let tall = hero.feet() - 0.4..hero.feet() + 1.4;
            let near: Vec<Vec2> = blocks
                .iter()
                .filter(|(_, h)| tall.contains(h))
                .map(|b| b.0)
                .collect();
            // No espaço da máquina as peças são quadrados alinhados.
            let at = turn(hero.at - middle, -angle);
            let inside = |p: Vec2| {
                near.iter()
                    .copied()
                    .find(|b| (p - *b).abs().max_element() < HALF - 1e-3)
            };
            if inside(at).is_none() {
                continue;
            }
            let mut ways: Vec<Vec2> = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                .into_iter()
                .map(|way| {
                    let mut p = at;
                    while let Some(b) = inside(p) {
                        p += way * (HALF - (p - b).dot(way));
                    }
                    turn(p - at, angle)
                })
                .collect();
            ways.sort_by(|a, b| a.length_squared().total_cmp(&b.length_squared()));
            let free = ways.iter().find(|w| self.fits(hero, hero.at + **w, false));
            let out = *free.unwrap_or(&ways[0]);
            let mut step = out.clamp_length_max(vel.length() * dt + HASTE * dt);
            // Na frente de um carro andando, também escorrega para o lado.
            if vel.length() > 0.8 && out.dot(vel) > 0. {
                let side = unit(vel).perp();
                let flank = (hero.at - middle).dot(side);
                step += side * if flank < 0. { -3. } else { 3. } * dt;
            }
            self.slide(i, step, false);
        }
    }

    // ---------- magia na máquina ----------
    /// Todas as armas passam a bater com o elemento, e alguns mexem na própria máquina.
    pub fn temper(&mut self, id: u32, e: Effect, _dir: Vec2) {
        let now = self.time;
        let Some(m) = self.machine_mut(id) else {
            return;
        };
        if e == Effect::Arcane || m.tempered > now || m.phase != Phase::Live {
            return;
        }
        m.tempered = now + 0.4;
        let fresh = m.effect != Some(e);
        m.effect = Some(e);
        m.effect_left = 12.;
        match e {
            Effect::Fire | Effect::Magma => m.turbo = 6.,
            Effect::Earth => {
                m.shell = 10.;
                m.panic = 0.;
                for k in m.plan.clone().keys() {
                    let b = m.block_mut(k).unwrap();
                    b.hp = (b.hp + b.max * 0.5).min(b.max);
                    m.rate(k);
                }
            }
            Effect::Air if m.wheels > 0 => m.vel += facing(m.angle) * 7.,
            Effect::Blast => {
                let barrel = m.blocks.iter().find(|b| b.part == Part::Barrel);
                if let Some(k) = barrel.map(|b| b.key) {
                    return self.lose_block(id, k);
                }
            }
            _ => {}
        }
        if fresh {
            self.cue(Cue::Temper(id, e));
        }
    }

    /// O Dardo carrega a arma mais perto de onde bateu.
    pub(super) fn load(&mut self, id: u32, e: Effect, force: f32, at: Vec2) {
        let Some(m) = self.machine_mut(id) else {
            return;
        };
        let near = m
            .blocks
            .iter_mut()
            .filter(|b| matches!(b.part, Part::Saw | Part::Plate))
            .min_by(|a, b| {
                let d = |b: &Block| b.at.distance(at) + f32::from(b.dose.is_some());
                d(a).total_cmp(&d(b))
            });
        if let Some(b) = near {
            b.dose = Some((e, force));
            b.dose_end = 0.;
            let at = Vec3::new(b.at.x, b.h, b.at.y);
            self.cue(Cue::Loaded(at, e));
        }
    }

    /// O Relicário guarda a magia inteira. Magia perdida só entra se ele estiver
    /// vazio; mirada na máquina, troca.
    pub(super) fn swallow(&mut self, id: u32, spell: &Arc<Spell>, lance: u32, aimed: bool) -> bool {
        let Some(m) = self.machine_mut(id).filter(|_| !spell.only_links()) else {
            return false;
        };
        let mut jars: Vec<&mut Block> = m
            .blocks
            .iter_mut()
            .filter(|b| b.part == Part::Reliquary)
            .collect();
        let Some(first) = jars.first() else {
            return false;
        };
        if first.charge.as_ref().is_some_and(|c| c.lance == lance) {
            return true;
        }
        if !aimed && jars.iter().any(|b| b.charge.is_some()) {
            return false;
        }
        // Magia barata enche mais que magia cara.
        let uses = (110. / (spell.mana as f32 + 6.)).round().clamp(4., 8.);
        for b in &mut jars {
            b.charge = Some(Charge {
                spell: spell.clone(),
                left: uses,
                max: uses,
                lance,
            });
            b.wait = b.wait.min(0.3);
        }
        let e = spell.first().map_or(Effect::Arcane, |n| n.effect);
        self.cue(Cue::Filled(id, e));
        true
    }

    /// Gasta um uso do Relicário e devolve a magia.
    fn spend(&mut self, id: u32, key: Key) -> Option<Arc<Spell>> {
        let b = self.machine_mut(id)?.block_mut(key)?;
        let c = b.charge.as_mut()?;
        c.left -= 1.;
        let (spell, empty) = (c.spell.clone(), c.left <= 0.01);
        if empty {
            b.charge = None;
            let at = Vec3::new(b.at.x, b.h, b.at.y);
            self.cue(Cue::Emptied(at));
        }
        Some(spell)
    }

    #[allow(clippy::too_many_arguments)]
    fn launch(
        &mut self,
        id: u32,
        key: Key,
        spell: &Arc<Spell>,
        at: Vec3,
        dir: Vec2,
        depth: u8,
        aim: Vec3,
        skip: Option<Who>,
    ) {
        self.spells += 1;
        let o = cast::Origin {
            at: at.xz(),
            y: at.y,
            dir: unit(dir),
            aim,
            sure: false,
            dive: false,
            owner: Who::Piece(id, key),
            depth,
            force: 1.,
            ally: false,
            skip,
            host: None,
            spell: spell.clone(),
            lance: self.spells,
            loose: false,
            from_machine: true,
        };
        for root in &spell.roots {
            self.release(root, &o, false);
        }
    }

    /// Todo golpe de arma passa por aqui: gasta a dose do Dardo e a magia do
    /// Relicário encostado. Devolve o reforço do dano.
    fn strike_with(&mut self, id: u32, key: Key, at: Vec3, dir: Vec2, foe: Option<u32>) -> f32 {
        let now = self.time;
        let Some(m) = self.machine_mut(id) else {
            return 1.;
        };
        let jars: Vec<Key> = m
            .blocks
            .iter()
            .filter(|b| b.part == Part::Reliquary && b.charge.is_some())
            .map(|b| b.key)
            .filter(|k| m.plan.fed_by(*k).contains(&key))
            .collect();
        let Some(b) = m.block_mut(key) else {
            return 1.;
        };
        let mut boost = 1.;
        let mut burst = None;
        if let Some(dose) = b.dose {
            if b.dose_end == 0. {
                // A serra corta sem parar, então a dose dela dura mais.
                b.dose_end = now + if b.part == Part::Saw { 1.2 } else { 0. };
                burst = Some(dose);
            }
            boost = 2.5;
            if now >= b.dose_end {
                b.dose = None;
                b.dose_end = 0.;
            }
        }
        let rest = if b.part == Part::Plate { 1.2 } else { 0.9 };
        let cast = !jars.is_empty() && b.wait <= now;
        if cast {
            b.wait = now + rest;
        }
        if let Some((e, force)) = burst {
            self.detonate(at, e, force, dir);
        }
        for jar in jars.into_iter().filter(|_| cast) {
            let Some(spell) = self.spend(id, jar) else {
                continue;
            };
            if let Some(q) = foe {
                let e = spell.first().map_or(Effect::Arcane, |n| n.effect);
                self.gauge(q, e, 1., dir);
            }
            let aim = at + Vec3::new(dir.x, 0., dir.y) * 3.;
            self.launch(id, jar, &spell, at, dir, 1, aim, foe.map(Who::Foe));
        }
        boost
    }

    fn detonate(&mut self, at: Vec3, e: Effect, force: f32, dir: Vec2) {
        const R: f32 = 1.5;
        self.cue(Cue::Detonate(at, e));
        for i in self.around(at.xz(), R) {
            self.on_cell(i, e, Self::dose_none(), dir);
        }
        for q in self.foes_near(at.xz(), R + 0.3, None) {
            let way = self.foe(q).unwrap().at - at.xz();
            self.hurt(q, Hit::new(e.damage() * force, Mode::Magic));
            self.affect(q, e, way);
            self.fling(q, dir + way * 0.1, 4., 2.);
        }
    }

    // ---------- peças ----------
    fn saw(&mut self, id: u32, key: Key, dt: f32) {
        let now = self.time;
        let m = self.machine_mut(id).unwrap();
        let (center, boost, effect) = (m.at, m.boost, m.effect);
        let Some(b) = m.block_mut(key) else { return };
        b.cutting = false;
        let b = b.clone();
        let up = SIDES[b.face as usize][1] as f32;
        let at = b.at + b.dir * 0.42;
        let h = b.h + up * 0.42;
        let mut cutting = false;
        for q in self.foes_near(at, 1.2, None) {
            let Some(f) = self.foe_mut(q).filter(|f| !f.dead) else {
                continue;
            };
            if f.at.distance(at) >= 0.46 + f.r
                || h + 0.3 <= f.feet()
                || h - 0.35 >= f.feet() + f.tall
            {
                continue;
            }
            cutting = true;
            if !f.again(Again::Blade(id, key), now, 0.1 / boost) {
                continue;
            }
            if f.kind == Kind::Barrel {
                self.burst_barrel(q);
                continue;
            }
            let (p, dir) = (f.at, unit(f.at - center));
            let point = Vec3::new(p.x, h, p.y);
            let strong = self.strike_with(id, key, point, dir, Some(q));
            let damage = (4.2 + b.vel.length() * 0.4) * boost * strong;
            self.hurt(q, Hit::new(damage, Mode::Cut).along(dir).quiet());
            let middle = (p + at) / 2.;
            let side = Vec2::new(-b.dir.y, b.dir.x);
            self.cue(Cue::Slice(Vec3::new(middle.x, h, middle.y), side));
            if let Some(e) = effect {
                self.gauge(q, e, 0.22, dir);
            }
            if let Some(f) = self.foe_mut(q) {
                f.vel *= 0.8;
            }
            if self.machine(id).is_none() {
                return;
            }
        }
        if b.key[1] < 2 {
            for c in self.around(at + b.dir * 0.2, 0.4) {
                let tile = self.land.cells[c].tile;
                if tile.brittle() {
                    cutting = true;
                    self.chip(c, dt * 5., 5.);
                    if self.rng.next() < dt * 10. {
                        self.cue(Cue::Spark(Vec3::new(at.x, h, at.y)));
                    }
                } else if tile == Tile::Root && self.land.cells[c].fire == 0. {
                    cutting = true;
                    self.chip(c, dt * 22., 6.);
                }
            }
        }
        if let Some(b) = self.machine_mut(id).and_then(|m| m.block_mut(key)) {
            b.cutting = cutting;
        }
    }

    /// Relicário sem arma encostada lança sozinho, para a frente.
    fn reliquary(&mut self, id: u32, key: Key, dt: f32) {
        let m = self.machine_mut(id).unwrap();
        let (command, boost, front, feet) = (m.command, m.boost, facing(m.angle), m.ground + m.y);
        let alone = m.plan.fed_by(key).is_empty();
        let Some(b) = m.block_mut(key).filter(|b| b.charge.is_some() && alone) else {
            return;
        };
        b.wait -= dt * boost;
        if b.wait > 0. {
            return;
        }
        let at = b.at;
        let form = b.charge.as_ref().unwrap().spell.first().map(|n| n.form);
        let far = match form {
            Some(Form::Wave) => 2.7,
            Some(Form::Breath) => 4.3,
            _ => 8.,
        };
        let round = form == Some(Form::Wave);
        let goal = self
            .foes
            .iter()
            .filter(|f| f.fights() && f.ready())
            .filter(|f| {
                let to = f.at - at;
                to.length() - f.r < far
                    && (round || to.dot(front) / to.length().max(0.01) > 0.6f32.cos())
            })
            .map(|f| (f.at.distance(at), f.chest()))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if goal.is_none() && !command.is_some_and(|c| c.fire) {
            return;
        }
        let b = self.machine_mut(id).unwrap().block_mut(key).unwrap();
        b.wait = 1.15 * 1.35;
        let Some(spell) = self.spend(id, key) else {
            return;
        };
        let from = Vec3::new(at.x, feet + EYE, at.y);
        let ahead = from + Vec3::new(front.x, 0., front.y) * 3.;
        let aim = goal.map_or(ahead, |g| g.1);
        self.launch(id, key, &spell, from, front, 0, aim, None);
    }

    // ---------- quebrar e consertar ----------
    pub fn hurt_block(&mut self, id: u32, key: Key, damage: f32) {
        if self.immortal {
            return;
        }
        let damage = damage * self.rigor.wreck;
        let Some(m) = self.machine(id) else { return };
        let Some(b) = m.block(key).filter(|_| m.panic <= 0.) else {
            return;
        };
        if m.phase != Phase::Live {
            return;
        }
        let at = Vec3::new(b.at.x, b.h, b.at.y);
        if b.part == Part::Plate {
            let (dir, ahead) = (b.dir, at + Vec3::new(b.dir.x, 0., b.dir.y) * 0.7);
            self.strike_with(id, key, ahead, dir, None);
        }
        let Some(m) = self.machine_mut(id) else {
            return;
        };
        let shell = if m.shell > 0. { 0.35 } else { 1. };
        let Some(b) = m.block_mut(key) else { return };
        b.hp -= damage * shell;
        b.shake = 0.15;
        let gone = b.hp <= 0.;
        self.cue(Cue::Spark(at));
        if gone {
            return self.lose_block(id, key);
        }
        if let Some((at, wear)) = self.machine_mut(id).unwrap().rate(key) {
            self.cue(Cue::Dented(at, wear));
        }
    }

    fn lose_block(&mut self, id: u32, key: Key) {
        let Some(m) = self.machine_mut(id) else {
            return;
        };
        let Some(lost) = m.block(key).cloned() else {
            return;
        };
        if lost.part == Part::Furnace {
            // Ainda dá uma última arrancada. Dá tempo de pular ou de salvar no martelo.
            let b = m.block_mut(key).unwrap();
            b.hp = 1.;
            b.wear = 2;
            m.version += 1;
            m.panic = 2.4;
            return self.cue(Cue::Panic(id));
        }
        let mut plan = m.plan.clone();
        plan.remove(key);
        let fallen = plan.settle();
        let (angle, effect) = (m.angle, m.effect);
        let mut out = vec![lost.clone()];
        out.extend(fallen.iter().filter_map(|(k, _)| m.block(*k).cloned()));
        m.build(plan, 0.);
        m.arrange(0.);
        let at = Vec3::new(lost.at.x, lost.h, lost.at.y);
        for b in out {
            if b.part == Part::Barrel {
                continue;
            }
            self.scrap(b.part, Vec3::new(b.at.x, b.h, b.at.y), b.vel, angle, 1.);
        }
        if lost.part == Part::Barrel {
            let r = if effect == Some(Effect::Blast) {
                3.8
            } else {
                2.9
            };
            self.explode_with(at, r, 85., 11., true, effect, None);
        } else {
            self.cue(Cue::Dropped(at));
        }
    }

    pub(super) fn scrap(&mut self, part: Part, at: Vec3, vel: Vec2, angle: f32, size: f32) {
        self.cue(Cue::Scrap {
            part,
            at,
            vel: Vec3::new(vel.x, 0., vel.y),
            angle,
            size,
        });
    }

    fn blow_up(&mut self, id: u32) {
        let riders: Vec<usize> = (0..2)
            .filter(|&i| self.heroes[i].ride == Some(id))
            .collect();
        self.empty_seats(id);
        let k = self.machines.iter().position(|m| m.id == id).unwrap();
        let m = self.machines.remove(k);
        for i in riders {
            let h = &mut self.heroes[i];
            h.dash = 0.;
            h.pain = 0.;
            let way = h.at - m.at;
            self.hurt_hero(i, 22., way);
            self.heroes[i].shove(unit(way + Vec2::X * 0.1), 8.);
        }
        for b in &m.blocks {
            let out = b.vel + (b.at - m.at) * 5.;
            self.scrap(b.part, Vec3::new(b.at.x, b.h, b.at.y), out, m.angle, 1.);
        }
        self.cue(Cue::MachineLost {
            slot: m.slot,
            name: m.name.clone(),
            fell: false,
        });
        let at = m.pos() + Vec3::Y * 0.6;
        self.explode_with(at, 2.2, 35., 9., false, m.effect, None);
    }

    /// Martelo: cuida das três peças piores. Sem nenhuma ruim, ou a cada três
    /// batidas, põe de volta uma que caiu.
    pub fn mend(&mut self, id: u32) {
        let Some(m) = self.machine_mut(id) else {
            return;
        };
        m.beats += 1;
        if m.phase == Phase::Dormant {
            let mut points = vec![];
            for k in m.plan.clone().keys() {
                let b = m.block_mut(k).unwrap();
                b.hp = (b.hp + b.max * 0.25).min(b.max);
                points.push(Vec3::new(b.at.x, b.h, b.at.y));
                m.rate(k);
            }
            let woke = m.beats >= 3;
            if woke {
                m.phase = Phase::Live;
                m.turbo = 3.;
            }
            self.cues.extend(points.into_iter().map(Cue::Mended));
            if woke {
                self.cue(Cue::Revived(id));
            }
            return;
        }
        m.turbo = m.turbo.max(2.);
        if m.panic > 0. {
            m.panic = 0.;
            let b = m.block_mut(CORE).unwrap();
            b.hp = b.max * 0.4;
            m.rate(CORE);
            return self.cue(Cue::Saved(id));
        }
        let mut bad: Vec<(f32, Key)> = m
            .blocks
            .iter()
            .filter(|b| b.hp < b.max * 0.98)
            .map(|b| (b.hp / b.max, b.key))
            .collect();
        bad.sort_by(|a, b| a.0.total_cmp(&b.0));
        bad.truncate(3);
        let mut points = vec![];
        for (_, k) in &bad {
            let b = m.block_mut(*k).unwrap();
            b.hp = (b.hp + 32.).min(b.max);
            points.push(Vec3::new(b.at.x, b.h, b.at.y));
            m.rate(*k);
        }
        self.cues.extend(points.into_iter().map(Cue::Mended));
        let m = self.machine_mut(id).unwrap();
        if !bad.is_empty() && !m.beats.is_multiple_of(3) {
            return;
        }
        let missing = m.blueprint.0.iter().find(|(k, p)| {
            !m.plan.has(*k) && p.part != Part::Barrel && p.on.is_some_and(|on| m.plan.has(on))
        });
        let Some((k, piece)) = missing.copied() else {
            return;
        };
        let mut plan = m.plan.clone();
        plan.put(k, piece);
        m.build(plan, 0.5);
        m.arrange(0.);
        let b = m.block_mut(k).unwrap();
        b.hp = b.max * 0.5;
        let at = Vec3::new(b.at.x, b.h, b.at.y);
        m.rate(k);
        self.cue(Cue::Rebuilt(at));
    }
}
