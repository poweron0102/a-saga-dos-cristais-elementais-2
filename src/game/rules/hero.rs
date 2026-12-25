//! A Mine e o Rudeus: andar, esquivar, martelar, cair e subir em máquina.
use super::*;

/// Espera da cura, em segundos.
pub const HEAL_WAIT: f32 = 24.;
const HEAL: f32 = 45.;

#[derive(Clone, Debug)]
pub struct Hero {
    pub who: usize,
    pub at: Vec2,
    pub vel: Vec2,
    /// Altura do chão em que está, e quanto está acima dele.
    pub ground: f32,
    pub y: f32,
    vy: f32,
    pub dir: Vec2,
    /// Para onde quer andar, com força de 0 a 1.
    pub walk: Vec2,
    pub pace: f32,
    pub hp: f32,
    pub max: f32,
    /// Segundos até levantar.
    pub down: f32,
    pub dash: f32,
    pub dash_wait: f32,
    pub pain: f32,
    /// Golpe de martelo em andamento.
    pub swing: f32,
    pub guard: bool,
    /// Caiu no abismo ou na água.
    pub sinking: f32,
    paid: bool,
    pub afloat: f32,
    pub infused: Option<Effect>,
    pub infusion: f32,
    pub ride: Option<u32>,
    pub airborne: bool,
    /// Último lugar seguro.
    pub safe: Vec2,
    pub safe_ground: f32,
    pub heal_wait: f32,
}

impl Hero {
    pub fn new(who: usize, at: Vec2, land: &Land) -> Self {
        let ground = land.floor(at, 99.);
        Self {
            who,
            at,
            vel: Vec2::ZERO,
            ground,
            y: 0.,
            vy: 0.,
            dir: Vec2::NEG_Y,
            walk: Vec2::ZERO,
            pace: 0.,
            hp: 100.,
            max: 100.,
            down: 0.,
            dash: 0.,
            dash_wait: 0.,
            pain: 0.,
            swing: 0.,
            guard: false,
            sinking: 0.,
            paid: false,
            afloat: 0.,
            infused: None,
            infusion: 0.,
            ride: None,
            airborne: false,
            safe: at,
            safe_ground: ground,
            heal_wait: 0.,
        }
    }

    pub fn feet(&self) -> f32 {
        self.ground + self.y
    }
    pub fn pos(&self) -> Vec3 {
        Vec3::new(self.at.x, self.feet(), self.at.y)
    }
    /// Pode agir: em pé e fora do buraco.
    pub fn able(&self) -> bool {
        self.down <= 0. && self.sinking <= 0.
    }
    pub(super) fn shove(&mut self, dir: Vec2, v: f32) {
        if !self.guard {
            self.vel = dir * v.max(self.vel.dot(dir));
        }
    }
    /// Põe em outro lugar, parado e inteiro.
    pub fn place(&mut self, at: Vec2, ground: f32) {
        self.at = at;
        self.ground = ground;
        self.safe = at;
        self.safe_ground = ground;
        self.vel = Vec2::ZERO;
        self.y = 0.;
        self.vy = 0.;
        self.sinking = 0.;
        self.afloat = 0.;
    }
}

impl World {
    pub fn hurt_hero(&mut self, i: usize, damage: f32, way: Vec2) {
        let damage = damage * self.rigor.damage;
        let h = &mut self.heroes[i];
        if h.down > 0. || h.dash > 0. || h.pain > 0. || h.ride.is_some() || self.immortal {
            return;
        }
        let at = h.pos();
        if h.guard && -unit(way).dot(h.dir) > 0.2 {
            let at = at + Vec3::new(h.dir.x * 0.5, 0.6, h.dir.y * 0.5);
            return self.cue(Cue::Spark(at));
        }
        h.hp -= damage;
        h.pain = 0.45;
        let fell = h.hp <= 0.;
        if fell {
            h.hp = 0.;
            h.down = 6.;
            h.guard = false;
        }
        self.cue(Cue::HeroHurt(i, at, damage));
        if fell {
            self.cue(Cue::HeroDown(i, at));
        }
    }

    pub fn dodge(&mut self, i: usize) {
        let h = &mut self.heroes[i];
        if h.dash_wait > 0. || !h.able() || h.ride.is_some() {
            return;
        }
        let way = if h.walk == Vec2::ZERO {
            h.dir
        } else {
            unit(h.walk)
        };
        h.dash = 0.24;
        h.dash_wait = 0.75;
        h.guard = false;
        h.shove(way, 7.4);
        let at = h.pos();
        self.cue(Cue::Dodge(at));
    }

    /// Cura quem usa ou, segurando o botão, o parceiro. Levanta quem caiu.
    pub fn heal(&mut self, i: usize, ally: bool) -> bool {
        let to = if ally { 1 - i } else { i };
        if self.heroes[i].heal_wait > 0. || self.heroes[i].down > 0. {
            return false;
        }
        let h = &mut self.heroes[to];
        if h.down <= 0. && h.hp >= h.max {
            return false;
        }
        h.hp = (h.hp + HEAL).min(h.max);
        h.down = 0.;
        let at = h.pos();
        self.heroes[i].heal_wait = HEAL_WAIT;
        self.cue(Cue::Heal(to, at));
        true
    }

    pub(super) fn step_hero(&mut self, i: usize, dt: f32) {
        let other = self.heroes[1 - i].clone();
        let h = &mut self.heroes[i];
        for t in [
            &mut h.dash,
            &mut h.dash_wait,
            &mut h.pain,
            &mut h.swing,
            &mut h.heal_wait,
            &mut h.infusion,
        ] {
            *t = (*t - dt).max(0.);
        }
        if h.infusion <= 0. {
            h.infused = None;
        }
        if let Some(id) = h.ride {
            return self.keep_seat(i, id);
        }
        if h.down > 0. {
            let near = other.down <= 0. && other.at.distance(h.at) < 1.4;
            h.walk = Vec2::ZERO;
            h.down -= dt * if near { 2.5 } else { 1. };
            if h.down <= 0. {
                h.down = 0.;
                h.hp = 45.;
                let at = h.pos();
                self.cue(Cue::HeroUp(i, at));
            }
        }
        self.move_hero(i, dt);
        let h = &mut self.heroes[i];
        if h.sinking > 0. && !h.paid {
            h.paid = true;
            if !self.immortal {
                h.hp = (h.hp - 15.).max(1.);
            }
        }
        if h.sinking <= 0. {
            h.paid = false;
        }
    }

    fn move_hero(&mut self, i: usize, dt: f32) {
        let h = &mut self.heroes[i];
        if h.sinking > 0. {
            h.y -= dt * 6.;
            h.sinking -= dt;
            if h.sinking <= 0. {
                let (at, ground) = (h.safe, h.safe_ground);
                h.place(at, ground);
                let at = h.pos();
                self.cue(Cue::Back(at));
            }
            return;
        }
        let speed = h.vel.length();
        let air = speed > 3.2 || h.afloat > 0.;
        h.airborne = air;
        h.pace = 0.;
        if h.walk != Vec2::ZERO && speed < 2. {
            let force = h.walk.length();
            h.pace = if h.guard { 1.7 } else { 3.7 } * force.min(1.);
            let step = h.walk / force * h.pace * dt;
            let float = h.afloat > 0.;
            self.slide(i, step, float);
        }
        let h = &mut self.heroes[i];
        if speed > 0.05 {
            let icy = self
                .land
                .cell(h.at)
                .is_some_and(|c| c.frost > 0. || c.over.is_some_and(|o| o.kind.icy()));
            let k = match (air, icy) {
                (true, _) => 1.9,
                (_, true) => 0.8,
                _ => 4.5,
            };
            let step = h.vel * dt;
            self.slide(i, step, air);
            self.heroes[i].vel *= (-k * dt).exp();
        } else {
            h.vel = Vec2::ZERO;
        }
        let h = &mut self.heroes[i];
        h.afloat = (h.afloat - dt).max(0.);
        // Empurrão levanta um pouco. Degrau abaixo é queda de verdade.
        let lift = if h.afloat > 0. { 0.55 } else { 0. };
        let high = ((speed - 3.2).max(0.) * 0.16).min(0.8).max(lift);
        if h.y > high + 0.03 {
            h.vy -= GRAVITY * dt;
            h.y = (h.y + h.vy * dt).max(high);
        } else {
            h.vy = 0.;
            h.y = ease(h.y, high, dt * 12.);
        }
        let Some(cell) = self.land.find(h.at) else {
            return h.at = h.safe;
        };
        if air {
            return;
        }
        if self.land.stands(cell, h.feet()) {
            if matches!(self.land.cells[cell].tile, Tile::Floor | Tile::Plate) {
                (h.safe, h.safe_ground) = (h.at, h.ground);
            }
            return;
        }
        if self.land.solid(cell) {
            let (at, ground) = (h.safe, h.safe_ground);
            return h.place(at, ground);
        }
        h.sinking = 0.75;
        let at = h.pos();
        let wet = self.land.cells[cell].tile == Tile::River;
        self.cue(if wet { Cue::Splash(at) } else { Cue::Abyss(at) });
    }

    pub(super) fn fits(&self, h: &Hero, to: Vec2, fly: bool) -> bool {
        const R: f32 = 0.2;
        let feet = h.feet();
        let corners = [(-R, -R), (R, -R), (-R, R), (R, R)];
        if corners.iter().any(|&(x, y)| {
            self.land
                .find(to + Vec2::new(x, y))
                .is_none_or(|i| self.land.bars(i, feet, STEP))
        }) {
            return false;
        }
        let here = self
            .land
            .find(h.at)
            .is_some_and(|i| self.land.stands(i, feet));
        let there = self.land.find(to).is_some_and(|i| {
            self.land.stands(i, feet) && h.ground - self.land.floor_of(i, feet) <= DROP
        });
        fly || there || !here
    }

    pub(super) fn slide(&mut self, i: usize, by: Vec2, fly: bool) {
        for step in [Vec2::new(by.x, 0.), Vec2::new(0., by.y)] {
            let h = &self.heroes[i];
            let to = h.at + step;
            let ok = self.fits(h, to, fly);
            let floor = self.land.floor(to, h.feet());
            let h = &mut self.heroes[i];
            if ok {
                h.at = to;
                h.y = (h.feet() - floor).max(0.);
                h.ground = floor;
            } else if step.x != 0. && h.vel.x.abs() > 1. {
                h.vel.x = 0.;
            } else if step.y != 0. && h.vel.y.abs() > 1. {
                h.vel.y = 0.;
            }
        }
    }

    /// Caminho a pé do herói até um ponto, dando a volta em máquinas e barris.
    pub fn way(&self, i: usize, to: Vec2, y: f32) -> Vec<Vec2> {
        let h = &self.heroes[i];
        let level = |g: f32| (g - h.ground).abs() < 3.;
        let mut taken: Vec<(Vec2, f32)> = self
            .machines
            .iter()
            .filter(|m| level(m.ground))
            .flat_map(|m| m.blocks.iter().map(|b| (b.at, 0.6)))
            .collect();
        let barrels = self
            .foes
            .iter()
            .filter(|f| f.kind == Kind::Barrel && !f.dead);
        taken.extend(barrels.map(|f| (f.at, f.r + 0.2)));
        self.land.route(h.at, h.ground, to, y, |p| {
            taken.iter().any(|(q, r)| q.distance(p) < *r)
        })
    }

    // ---------- máquina ----------
    fn keep_seat(&mut self, i: usize, id: u32) {
        let Some((at, y, angle)) = self.machine(id).and_then(|m| {
            let b = m.seat(i)?;
            Some((b.at, b.h - 0.1, m.angle))
        }) else {
            return self.dismount(i);
        };
        let h = &mut self.heroes[i];
        h.at = at;
        h.ground = y;
        h.y = 0.;
        h.vel = Vec2::ZERO;
        h.pace = 0.;
        h.swing = 0.;
        h.airborne = false;
        // Quem dirige olha para a frente. Quem vai de carona olha para a mira.
        if i == RUDEUS {
            h.dir = facing(angle);
        }
    }

    /// Senta no banco que é seu. Sem banco, não sobe.
    pub fn mount(&mut self, i: usize, id: u32) -> bool {
        let free = self
            .machine(id)
            .is_some_and(|m| m.phase == Phase::Live && m.seat(i).is_some());
        if !free || !self.heroes[i].able() {
            return false;
        }
        self.heroes[i].ride = Some(id);
        self.heroes[i].guard = false;
        if i == RUDEUS {
            self.machine_mut(id).unwrap().command = Some(default());
        }
        self.cue(Cue::Mounted(i));
        true
    }

    pub fn dismount(&mut self, i: usize) {
        let Some(id) = self.heroes[i].ride.take() else {
            return;
        };
        if i == RUDEUS
            && let Some(m) = self.machine_mut(id)
        {
            m.command = None;
        }
        let (from, level, radius) = match self.machine(id) {
            Some(m) => (m.at, m.ground, m.radius),
            None => (self.heroes[i].at, self.heroes[i].ground - 1., 0.4),
        };
        let spot = (0..self.land.cells.len())
            .filter(|&k| self.land.firm(k) && !self.land.solid(k))
            .map(|k| {
                let c = &self.land.cells[k];
                let d = self.land.spot(k).distance(from);
                (k, d + (c.top - level).abs() * 3., d)
            })
            .filter(|(_, _, d)| *d > radius * 0.8)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((k, ..)) = spot {
            let (at, ground) = (self.land.spot(k), self.land.cells[k].top);
            self.heroes[i].place(at, ground);
        }
    }

    // ---------- martelo ----------
    pub fn hammer(&mut self, i: usize) {
        let h = &mut self.heroes[i];
        if h.swing > 0. || !h.able() || h.ride.is_some() {
            return;
        }
        h.swing = 0.38;
        let (at, dir, feet, effect) = (h.at + h.dir * 0.8, h.dir, h.feet(), h.infused);
        let mut caught = false;
        let reach: Vec<(u32, Kind)> = self
            .foes
            .iter()
            .filter(|f| {
                !f.dead
                    && (-1.1..1.3).contains(&(f.feet() - feet))
                    && f.at.distance(at) < 0.85 + f.r
            })
            .map(|f| (f.id, f.kind))
            .collect();
        for (id, kind) in reach {
            caught = true;
            if kind == Kind::Barrel {
                self.fling(id, dir, 11., 4.);
                continue;
            }
            self.hurt(id, Hit::new(15., Mode::Impact).along(dir));
            self.fling(id, dir, 7.5, 4.5);
            if let Some(e) = effect {
                self.gauge(id, e, 1., dir);
            }
        }
        for c in self.around(at, 0.5) {
            let tile = self.land.cells[c].tile;
            if tile == Tile::Cracked {
                let p = self.cell_at(c, 0.6);
                self.cue(Cue::Spark(p));
                self.chip(c, 1., 5.);
            } else if tile == Tile::Root && self.land.cells[c].fire == 0. {
                self.chip(c, 1., 6.);
            }
        }
        if let Some(id) = self.machine_near(at, 0.78, feet) {
            caught = true;
            self.mend(id);
            if let Some(e) = effect
                && self.machine(id).is_some_and(|m| m.phase == Phase::Live)
            {
                self.temper(id, e, dir);
                self.heroes[i].infused = None;
                self.heroes[i].infusion = 0.;
            }
        }
        let p = Vec3::new(at.x, feet + 0.6, at.y);
        self.cue(if caught {
            Cue::Thump(p, 7.)
        } else {
            Cue::Whoosh(p)
        });
        if let Some(e) = effect.filter(|_| !caught) {
            self.cue(Cue::Burst(p, e));
        }
    }

    /// Máquina com alguma peça perto do ponto.
    fn machine_near(&self, at: Vec2, r: f32, feet: f32) -> Option<u32> {
        self.machines
            .iter()
            .find(|m| {
                matches!(m.phase, Phase::Live | Phase::Dormant)
                    && (m.ground - feet).abs() < 1.1
                    && m.blocks.iter().any(|b| b.at.distance(at) < r)
            })
            .map(|m| m.id)
    }

    /// A dupla volta inteira para `at`, um de cada lado.
    pub fn restore(&mut self, at: Vec2) {
        for i in 0..2 {
            let to = at + Vec2::X * if i == RUDEUS { -0.8 } else { 0.8 };
            let ground = self.land.floor(to, 99.);
            let h = &mut self.heroes[i];
            h.ride = None;
            h.hp = h.max;
            h.down = 0.;
            h.place(to, ground);
        }
    }
}
