//! O martelo do Rudeus em três golpes, e o contra-ataque com o escudo. Os dois
//! primeiros seguram o inimigo perto dele. Quem arremessa é o terceiro.
use super::*;

pub struct Blow {
    pub lasts: f32,
    /// Do pedido até acertar.
    pub lands: f32,
    damage: f32,
}

pub const BLOWS: [Blow; 3] = [
    Blow {
        lasts: 0.32,
        lands: 0.08,
        damage: 10.,
    },
    Blow {
        lasts: 0.36,
        lands: 0.1,
        damage: 12.,
    },
    Blow {
        lasts: 0.55,
        lands: 0.24,
        damage: 28.,
    },
];
/// O último, que arremessa.
pub const SLAM: usize = 2;

/// Tempo parado que ainda continua a sequência.
const LINK: f32 = 0.6;
/// Um toque adiantado assim ainda vale.
const EARLY: f32 = 0.15;
/// A batida trava com esta chance, e com a mesma chance só deixa tonto.
const TAP: f32 = 0.3;
/// A varrida trava e deixa tonto.
const SWEEP: f32 = 0.9;
const TOSS: f32 = 0.8;
/// Quanto antes do golpe inimigo a esquiva vira contra-ataque.
const PARRY: f32 = 0.2;

impl Hero {
    /// Sem andar: no contra-ataque, e na marretada até o martelo sair do chão.
    pub(super) fn planted(&self) -> bool {
        self.parry > 0.1 || self.blow == SLAM && self.swing > 0.14
    }
    /// Larga o golpe. Se ele não acertou, a sequência continua dele.
    fn drop_blow(&mut self) {
        if self.due > 0. {
            self.next = self.blow;
        }
        (self.due, self.swing, self.again) = (0., 0., false);
        if self.chain > 0. {
            self.chain = self.chain.max(LINK + 0.25);
        }
    }
}

impl World {
    pub fn hammer(&mut self, i: usize) {
        let h = &mut self.heroes[i];
        if !h.able() || h.ride.is_some() || h.parry > 0. {
            return;
        }
        if h.swing > 0. {
            h.again |= h.swing < EARLY;
            return;
        }
        let n = if h.chain > 0. { h.next } else { 0 };
        (h.blow, h.next, h.again) = (n, (n + 1) % BLOWS.len(), false);
        (h.swing, h.due) = (BLOWS[n].lasts, BLOWS[n].lands);
        h.chain = h.swing + LINK;
        let (me, dir, feet) = (h.at, h.dir, h.feet());
        // Um passo até quem está logo à frente.
        let gap = self
            .foes
            .iter()
            .filter(|f| f.ready() && f.kind != Kind::Barrel && (f.feet() - feet).abs() < 1.1)
            .filter(|f| unit(f.at - me).dot(dir) > 0.6)
            .map(|f| f.at.distance(me) - f.r)
            .min_by(f32::total_cmp);
        let h = &mut self.heroes[i];
        if gap.is_some_and(|d| (0.6..2.).contains(&d)) && h.vel.length() < 1. {
            h.vel = dir * 1.9;
        }
        let at = h.pos() + Vec3::Y * 0.6;
        self.cue(Cue::Whoosh(at));
    }

    /// O golpe armado chega, e o toque adiantado puxa o próximo.
    pub(super) fn step_hammer(&mut self, i: usize, dt: f32) {
        let h = &mut self.heroes[i];
        if !h.able() || h.ride.is_some() {
            (h.due, h.chain, h.again) = (0., 0., false);
            return;
        }
        if h.due > 0. {
            h.due -= dt;
            if h.due <= 0. {
                h.due = 0.;
                self.land_blow(i);
            }
        }
        let h = &mut self.heroes[i];
        if h.swing <= 0. && std::mem::take(&mut h.again) && !h.guard {
            self.hammer(i);
        }
    }

    fn land_blow(&mut self, i: usize) {
        let h = &self.heroes[i];
        let (n, me, dir, feet, effect) = (h.blow, h.at, h.dir, h.feet(), h.infused);
        let at = me + dir * 0.8;
        let core = me + dir;
        let eye = h.pos() + Vec3::Y * 0.8;
        let near: Vec<(u32, Kind, bool)> = self
            .foes
            .iter()
            .filter(|f| !f.dead && (-1.1..1.3).contains(&(f.feet() - feet)))
            .filter_map(|f| {
                let to = f.at - me;
                let d = to.length();
                let hit = match n {
                    0 => f.at.distance(at) < 0.85 + f.r,
                    1 => d < 1.6 + f.r && (d < 0.4 || to.dot(dir) > -0.15 * d),
                    _ => f.at.distance(core) < 1.3 + f.r,
                };
                // Na marretada, o elemento passa de onde o martelo pega.
                let bathed = n == SLAM && f.at.distance(core) < 2. + f.r;
                let open = d < 1. + f.r || f.limb.is_some() || self.land.clear(eye, f.chest());
                (open && (hit || bathed)).then_some((f.id, f.kind, hit))
            })
            .collect();
        let mut caught = false;
        for (id, kind, hit) in near {
            if hit {
                caught = true;
                self.strike_foe(id, kind, n, me, dir);
            }
            if let Some(e) = effect.filter(|_| kind != Kind::Barrel) {
                self.gauge(id, e, 1., dir);
            }
        }
        let bite = if n == SLAM { 2. } else { 1. };
        for c in self.around(at, 0.5) {
            let tile = self.land.cells[c].tile;
            if tile.brittle() {
                let p = self.cell_at(c, 0.6);
                self.cue(Cue::Spark(p));
                self.chip(c, bite, 5.);
            } else if tile == Tile::Root && self.land.cells[c].fire == 0. {
                self.chip(c, bite, 6.);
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
        let spot = if n == SLAM { core } else { at };
        let p = Vec3::new(spot.x, feet + 0.6, spot.y);
        if caught || n == SLAM {
            self.cue(Cue::Blow(p, n, caught));
        }
        if let Some(e) = effect.filter(|_| !caught || n == SLAM) {
            self.cue(Cue::Burst(p, e));
        }
    }

    fn strike_foe(&mut self, id: u32, kind: Kind, n: usize, me: Vec2, dir: Vec2) {
        if kind == Kind::Barrel {
            return self.fling(id, dir, 11., 4.);
        }
        self.hurt(id, Hit::new(BLOWS[n].damage, Mode::Impact).along(dir));
        let luck = self.rng.next();
        match n {
            0 if luck < TAP => self.halt(id),
            0 if luck < TAP * 2. => self.daze(id, 0.6),
            1 if luck < SWEEP => {
                self.halt(id);
                self.daze(id, 0.75);
            }
            SLAM if luck < TOSS => {
                let Some(f) = self.foe(id) else { return };
                let out = dir + unit(f.at - me) * 0.4;
                self.fling(id, out, 8.5, 4.8);
            }
            _ => {}
        }
    }

    /// Corta o golpe que ele estava armando.
    fn halt(&mut self, id: u32) {
        let Some(f) = self.fighter(id) else { return };
        f.wait = f.wait.max(0.5);
        if std::mem::take(&mut f.windup) > 0. {
            let at = f.chest();
            self.cue(Cue::Clink(at));
        }
    }

    fn daze(&mut self, id: u32, secs: f32) {
        if let Some(f) = self.fighter(id) {
            f.stunned = f.stunned.max(secs);
        }
    }

    fn fighter(&mut self, id: u32) -> Option<&mut Foe> {
        self.foe_mut(id).filter(|f| !f.dead && f.limb.is_none())
    }

    /// A esquiva apertada na hora em que o golpe chega: o escudo devolve pedra e
    /// arremessa quem atacou. Diz se havia golpe chegando.
    pub(super) fn parry(&mut self, i: usize) -> bool {
        let h = &self.heroes[i];
        let (me, feet) = (h.at, h.feet());
        let foes: Vec<u32> = self
            .foes
            .iter()
            .filter(|f| f.ready() && f.windup > 0. && f.windup <= PARRY && f.awake())
            .filter(|f| self.threatens(f, i))
            .map(|f| f.id)
            .collect();
        let stones: Vec<usize> = (0..self.stones.len())
            .filter(|&k| {
                let s = &self.stones[k];
                let to = me - s.at;
                let level = (-0.4..1.8).contains(&(s.y - feet));
                let soon = to.length() < s.vel.length() * PARRY + 0.42;
                !s.back && level && soon && unit(s.vel).dot(unit(to)) > 0.85
            })
            .collect();
        let from = foes
            .first()
            .and_then(|&id| self.foe(id))
            .map(|f| f.at - me)
            .or_else(|| stones.first().map(|&k| -self.stones[k].vel));
        let Some(from) = from else { return false };
        for k in stones {
            self.return_stone(k);
        }
        for id in foes {
            let Some(f) = self.foe_mut(id) else { continue };
            f.windup = 0.;
            let out = f.at - me;
            self.hurt(id, Hit::new(12., Mode::Impact).along(out));
            self.fling(id, out, 12., 5.);
        }
        let h = &mut self.heroes[i];
        h.drop_blow();
        h.dir = from.normalize_or(h.dir);
        (h.parry, h.dash_wait, h.guard) = (0.34, 0.35, false);
        h.vel = Vec2::ZERO;
        let (at, dir) = (h.pos() + Vec3::Y * 0.6, h.dir);
        self.cue(Cue::Parry(at, dir));
        true
    }

    /// Volta por onde veio, na altura de quem estiver no caminho.
    fn return_stone(&mut self, k: usize) {
        const SPEED: f32 = 13.;
        let s = &self.stones[k];
        let back = -unit(s.vel);
        let rise = self
            .foes
            .iter()
            .filter(|f| f.ready() && f.kind != Kind::Barrel)
            .filter(|f| unit(f.at - s.at).dot(back) > 0.95)
            .map(|f| (f.at.distance(s.at).max(1.), f.chest().y))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(0., |(d, y)| (y - s.y) / d * SPEED);
        let s = &mut self.stones[k];
        (s.back, s.vel, s.vy, s.left) = (true, back * SPEED, rise, 2.);
    }

    /// Larga o golpe para esquivar.
    pub(super) fn break_off(&mut self, i: usize) {
        self.heroes[i].drop_blow();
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
}
