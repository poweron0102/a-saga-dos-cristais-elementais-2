//! O Autômato Caldeira. Não tem pernas: anda, corre e pula com os braços. Cospe
//! fogo curto pela barriga e, depois de beber no canal, um jato de vapor que
//! atravessa a arena. As medidas de cada golpe vêm dos clipes do modelo.
use super::*;

/// Vida de cada parte, na dificuldade fácil.
const HAND: f32 = 260.;
const PLATE: f32 = 400.;
const FURNACE: f32 = 850.;
/// Quantas magias abertas a boca engole.
pub const MOUTH: i32 = 3;

/// Onde as mãos ficam, com o corpo virado para o norte. O `x` é do lado direito.
const REST: Vec2 = Vec2::new(2.06, -0.75);
const PUNCH: Vec2 = Vec2::new(1.56, -2.55);
const STRAW: Vec2 = Vec2::new(2.16, -1.47);
/// O fogo vai até aqui. O vapor vai mais que o dobro.
const FLAME: f32 = 4.8;
const STEAM: f32 = 10.6;
/// Momentos dos clipes: boca aberta até o jato, e quanto o jato dura.
const OPEN: f32 = 1.36;
const JET: f32 = 1.36;
const SLAM: f32 = 1.08;
const DIP: f32 = 1.;
const SIP: f32 = 4.25;
const RISE: f32 = 1.05;
const RADIUS: f32 = 1.45;

/// Área do fogo curto ou do vapor comprido.
fn jet_mark(steam: bool) -> Mark {
    if steam {
        Mark::Strip {
            long: STEAM,
            wide: 2.6,
        }
    } else {
        Mark::Cone {
            r: FLAME,
            half: 0.5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Entra pela parede que derrubou.
    Arrive,
    /// À espera da dupla, depois que ela caiu.
    Wait,
    Choose,
    Punch,
    /// A mão ficou presa no chão por um instante.
    Stuck,
    Fire,
    Steam,
    Charge,
    /// Vai até a margem.
    Seek,
    /// A mão virou canudo.
    Drink,
    /// Gelo ou raiz segura o canudo na água.
    Held,
    Dizzy,
    Panic,
}

#[derive(Clone, Copy, Debug)]
pub struct Hand {
    /// -1 é a mão esquerda dela, 1 a direita.
    pub side: f32,
    pub alive: bool,
    pub at: Vec2,
    pub part: u32,
}

/// A perseguição na fuga.
#[derive(Clone, Copy, Debug)]
pub struct Chase {
    pub car: u32,
    /// Quanto falta para alcançar.
    pub distance: f32,
    lane: f32,
    burned: f32,
    slow: f32,
    fist: f32,
    throw: f32,
    landing: Vec2,
    /// Quantas vezes engasgou.
    pub choked: u32,
    /// O carro parou ou quebrou.
    pub caught: bool,
    /// Já não alcança ninguém. Ver [`Boiler::lag`].
    weary: bool,
    /// Largura livre da pista. Pilar no meio dela não conta.
    sides: Option<(f32, f32)>,
}

#[derive(Clone, Debug)]
pub struct Boiler {
    pub at: Vec2,
    pub ground: f32,
    pub angle: f32,
    pub act: Act,
    /// Segundos no ato, e quanto ele dura quando tem fim.
    pub t: f32,
    pub lasts: f32,
    pub hands: [Hand; 2],
    /// Mão do golpe ou do gole.
    pub arm: usize,
    pub plate: u32,
    pub furnace: u32,
    pub mouth: i32,
    /// Boca aberta: magia ali dentro volta.
    pub open: bool,
    /// Jato aceso.
    pub jet: bool,
    /// Com água: os dentes ficam azuis e o próximo ataque é o vapor.
    pub full: bool,
    pub sips: u32,
    pub pressure: f32,
    pub grabbed: bool,
    wait: f32,
    turn: usize,
    tick: f32,
    pub over: bool,
    /// Velocidade em que está andando, para a animação.
    pub pace: f32,
    pub shake: f32,
    pub size: f32,
    notice: Option<u32>,
    goal: Vec2,
    way: f32,
    clink: f32,
    pub chase: Option<Chase>,
}

impl Boiler {
    pub fn new(w: &mut World, at: Vec2, angle: f32) -> Self {
        let k = w.rigor.hp;
        let mut part = |limb, hp: f32, r, tall| {
            let id = w.spawn(Kind::Part, at);
            let f = w.foe_mut(id).unwrap();
            (f.limb, f.hp, f.max) = (Some(limb), hp * k, hp * k);
            (f.r, f.tall, f.born) = (r, tall, 0.);
            id
        };
        let hands = [-1, 1].map(|side| Hand {
            side: side as f32,
            alive: true,
            at,
            part: part(Limb::Hand(side), HAND, 0.72, 1.3),
        });
        let plate = part(Limb::Plate, PLATE, 0.95, 1.9);
        let furnace = part(Limb::Furnace, FURNACE, 1.2, 2.2);
        let mut b = Self {
            at,
            ground: w.land.floor(at, 99.),
            angle,
            act: Act::Arrive,
            t: 0.,
            lasts: 0.,
            hands,
            arm: 0,
            plate,
            furnace,
            mouth: MOUTH,
            open: false,
            jet: false,
            full: false,
            sips: 0,
            pressure: 0.,
            grabbed: false,
            wait: 0.8,
            turn: 0,
            tick: 0.,
            over: false,
            pace: 0.,
            shake: 0.,
            size: 1.,
            notice: None,
            goal: at,
            way: angle,
            clink: 0.,
            chase: None,
        };
        b.arrange(w);
        b
    }

    /// Corre atrás do carro.
    pub fn pursue(&mut self, car: u32) {
        self.act = Act::Choose;
        self.size = 1.3;
        self.full = true;
        self.angle = 0.;
        self.wait = 2.6;
        self.chase = Some(Chase {
            car,
            distance: 10.5,
            lane: self.at.x,
            burned: 0.,
            slow: 0.,
            fist: 0.,
            throw: 0.,
            landing: self.at,
            choked: 0,
            caught: false,
            weary: false,
            sides: None,
        });
    }

    /// Fim da fuga: ela para de atacar e vai ficando para trás.
    pub fn lag(&mut self) {
        self.open = false;
        self.jet = false;
        self.notice = None;
        self.wait = f32::INFINITY;
        if let Some(c) = &mut self.chase {
            c.throw = 0.;
            c.fist = 0.;
            c.slow = 0.;
            c.weary = true;
        }
    }
    /// Larga a perseguição e fica onde está, à espera do roteiro.
    pub fn halt(&mut self) {
        self.chase = None;
        self.change(Act::Arrive, 0.);
    }

    pub fn arms(&self) -> usize {
        self.hands.iter().filter(|h| h.alive).count()
    }
    pub fn pos(&self) -> Vec3 {
        Vec3::new(self.at.x, self.ground, self.at.y)
    }
    fn here(&self, local: Vec2) -> Vec2 {
        self.at + turn(local * self.size, self.angle)
    }
    fn beside(&self, side: f32, spot: Vec2) -> Vec2 {
        self.here(Vec2::new(spot.x * side, spot.y))
    }
    /// Boca do forno, de onde saem fogo e vapor.
    pub fn muzzle(&self) -> Vec3 {
        let p = self.here(Vec2::new(0., -1.3));
        Vec3::new(p.x, self.ground + 1.3 * self.size, p.y)
    }
    pub fn plated(&self, w: &World) -> bool {
        w.foe(self.plate).is_some_and(|f| !f.dead)
    }
    /// A Fornalha está à mostra?
    pub fn exposed(&self, w: &World) -> bool {
        self.arms() == 0 || !self.plated(w) || matches!(self.act, Act::Dizzy | Act::Held)
    }
    fn guard(&self, w: &World) -> f32 {
        if self.arms() == 0 {
            return 1.;
        }
        let open = match self.act {
            Act::Dizzy | Act::Held => 0.15 + 0.15 * (2 - self.arms()) as f32,
            _ => 0.,
        };
        open + if self.plated(w) { 0.12 } else { 0.35 }
    }
    fn change(&mut self, act: Act, lasts: f32) {
        self.act = act;
        self.t = 0.;
        self.lasts = lasts;
        self.open = false;
        self.jet = false;
    }
    fn choose(&mut self, wait: f32) {
        self.change(Act::Choose, 0.);
        self.wait = wait;
    }
    /// Acorda e volta à luta depois de `wait` segundos.
    pub fn wake(&mut self, wait: f32) {
        self.choose(wait);
    }
    fn hush(&mut self, w: &mut World) {
        if let Some(n) = self.notice.take() {
            w.drop_notice(n);
        }
    }
    /// Volta ao centro quando a dupla cai e recomeça.
    pub fn reset(&mut self, w: &mut World, at: Vec2) {
        self.hush(w);
        self.at = at;
        self.pressure = 0.;
        self.full = false;
        self.change(Act::Wait, 0.);
        self.arrange(w);
    }
    pub fn leave(&mut self, w: &mut World) {
        self.hush(w);
        self.over = true;
        w.foes.retain(|f| f.limb.is_none());
    }

    // ---------- apanhar ----------
    pub(super) fn hurt(&mut self, w: &mut World, id: u32, hit: Hit) -> f32 {
        if self.over || matches!(self.act, Act::Panic | Act::Arrive) {
            return 0.;
        }
        let f = w.foe(id).unwrap();
        let (limb, at) = (f.limb.unwrap(), f.pos());
        if hit.mode == Mode::Magic && self.open && self.mouth > 0 && limb != Limb::Furnace {
            return self.choke(w);
        }
        self.shake = 0.12;
        if let Some(c) = &mut self.chase {
            // Na fuga nada quebra nela, mas cada tiro a segura um pouco.
            c.distance = (c.distance + (hit.damage * 0.012).min(0.5)).min(13.);
            if w.time > self.clink {
                self.clink = w.time + 0.15;
                w.cue(Cue::Clink(at + Vec3::Y * 0.8));
            }
            return hit.damage;
        }
        let k = match limb {
            Limb::Hand(s) => {
                let mine = self.hands[self.arm].side == f32::from(s);
                match self.act {
                    Act::Held if mine => 2.3,
                    Act::Stuck if mine => 0.6,
                    _ => 0.12,
                }
            }
            Limb::Furnace => self.guard(w),
            _ if hit.mode == Mode::Magic => 0.5,
            _ => 1.,
        };
        let damage = hit.damage * k;
        let top = at + Vec3::Y * w.foe(id).unwrap().tall;
        if k < 0.3 {
            if w.time > self.clink {
                self.clink = w.time + 0.3;
                w.cue(Cue::Clink(at + Vec3::Y * 0.8));
            }
        } else if damage >= 1. {
            w.cue(Cue::Hurt {
                foe: id,
                at: top,
                damage,
                boss: true,
                dead: false,
            });
        }
        let f = w.foe_mut(id).unwrap();
        f.hp -= damage;
        f.shake = 0.15;
        if f.hp <= 0. {
            self.lose(w, id, limb, at);
        }
        damage
    }

    /// Gelo ou raiz só pegam o canudo que está dentro da água.
    pub(super) fn affect(&mut self, w: &mut World, id: u32, e: Effect) {
        let mine = self.hands[self.arm].part == id;
        if mine && self.sipping() && matches!(e, Effect::Ice | Effect::Roots) {
            self.hold(w, e);
        }
    }

    pub fn sipping(&self) -> bool {
        self.act == Act::Drink && (DIP..DIP + SIP).contains(&self.t)
    }

    fn hold(&mut self, w: &mut World, e: Effect) {
        let at = self.hands[self.arm].at;
        self.change(Act::Held, if e == Effect::Ice { 6. } else { 4. });
        self.grabbed = true;
        // A água em volta vira o que prendeu.
        for i in w.around(at, 1.1) {
            let kind = if e == Effect::Ice {
                Crossing::Ice
            } else {
                Crossing::Roots
            };
            if w.land.cells[i].tile == Tile::River {
                let over = Over {
                    kind,
                    left: self.lasts,
                    born: w.time,
                    strain: 0.,
                };
                w.land.lay(i, over);
            }
        }
        w.land.changed();
        w.cue(Cue::Grabbed(Vec3::new(at.x, self.ground, at.y), e));
    }

    fn choke(&mut self, w: &mut World) -> f32 {
        self.open = false;
        self.jet = false;
        self.hush(w);
        let at = self.muzzle();
        w.cue(Cue::Choked(at));
        if let Some(c) = &mut self.chase {
            c.choked += 1;
            c.distance += 2.6;
            self.wait = 2.;
            self.choose(2.);
            return 1.;
        }
        let steam = self.act == Act::Steam;
        self.full = false;
        self.mouth -= 1;
        if self.mouth <= 0 {
            w.cue(Cue::PartLost(Limb::Mouth, at));
        }
        self.change(Act::Dizzy, if steam { 2.2 } else { 1.4 });
        1.
    }

    fn lose(&mut self, w: &mut World, id: u32, limb: Limb, at: Vec3) {
        w.cue(Cue::PartLost(limb, at + Vec3::Y * 0.8));
        self.hush(w);
        if limb == Limb::Furnace {
            w.foe_mut(id).unwrap().hp = 1.;
            self.change(Act::Panic, 3.2);
            w.cue(Cue::BossPanic(self.pos()));
            w.notice(Mark::Circle { r: 5.4 }, self.at, 0., 3.2);
            return;
        }
        w.foe_mut(id).unwrap().dead = true;
        if let Limb::Hand(s) = limb {
            let k = usize::from(s > 0);
            self.hands[k].alive = false;
            self.arm = 1 - k;
            self.full = false;
            self.change(Act::Dizzy, 2.6);
        }
    }

    fn explode(&mut self, w: &mut World) {
        self.over = true;
        for f in &mut w.foes {
            f.dead |= f.limb.is_some();
        }
        let at = self.at;
        w.explode(self.pos() + Vec3::Y, 5.2, 120., 14., false);
        w.smash(
            |p| p.distance(at) < 5.2,
            Smash {
                damage: 34.,
                wreck: 40.,
                push: 11.,
                at,
                spare: true,
            },
        );
        w.cue(Cue::BossDown(self.pos()));
    }

    // ---------- mexer ----------
    /// Põe cada parte no lugar em que o modelo a desenha.
    fn arrange(&mut self, w: &mut World) {
        for k in 0..2 {
            let mine = k == self.arm;
            let spot = match self.act {
                Act::Punch if mine && self.t > SLAM - 0.1 => PUNCH,
                Act::Stuck if mine => PUNCH,
                Act::Drink | Act::Held if mine => STRAW,
                _ => REST,
            };
            self.hands[k].at = self.beside(self.hands[k].side, spot);
        }
        let raised = self.act == Act::Punch && self.t < SLAM;
        let spots = [
            (
                self.hands[0].part,
                self.hands[0].at,
                raised && self.arm == 0,
            ),
            (
                self.hands[1].part,
                self.hands[1].at,
                raised && self.arm == 1,
            ),
            (self.plate, self.here(Vec2::new(0., -0.95)), false),
            (self.furnace, self.here(Vec2::new(0., 0.2)), false),
        ];
        for (id, at, up) in spots {
            if let Some(f) = w.foe_mut(id) {
                f.at = at;
                f.vel = Vec2::ZERO;
                f.ground = self.ground;
                f.y = if up { 1.6 } else { 0. };
                f.angle = self.angle;
            }
        }
    }

    fn fits(&self, w: &World, p: Vec2) -> bool {
        (0..10).all(|i| {
            let q = p + Vec2::from_angle(i as f32 * 0.628) * RADIUS;
            w.land.find(q).is_some_and(|i| {
                w.land.firm(i)
                    && !w.land.solid(i)
                    && (w.land.cells[i].top - self.ground).abs() <= STEP
            })
        })
    }

    /// Anda até um ponto. Devolve `true` se chegou ou travou.
    fn walk(&mut self, w: &World, to: Vec2, speed: f32, dt: f32) -> bool {
        let way = to - self.at;
        let d = way.length();
        if d < 0.12 {
            return true;
        }
        let step = way / d * (speed * dt).min(d);
        let mut moved = false;
        for s in [Vec2::new(step.x, 0.), Vec2::new(0., step.y)] {
            if self.fits(w, self.at + s) {
                self.at += s;
                moved = true;
            }
        }
        self.ground = w.land.floor(self.at, self.ground);
        self.pace = if moved { speed } else { 0. };
        !moved
    }

    fn face(&mut self, to: Vec2, rate: f32, dt: f32) -> f32 {
        self.turn_to(angle_of(to - self.at), rate, dt)
    }
    fn turn_to(&mut self, angle: f32, rate: f32, dt: f32) -> f32 {
        let d = gap(angle, self.angle);
        self.angle += d.clamp(-rate * dt, rate * dt);
        d.abs()
    }

    /// Quem está mais perto. Carro com gente em cima conta como gente.
    fn target(&self, w: &World) -> Option<Vec2> {
        let heroes = w
            .heroes
            .iter()
            .filter(|h| h.able())
            .map(|h| (h.at.distance(self.at) - 1.5, h.at));
        let cars = w
            .machines
            .iter()
            .filter(|m| m.phase == Phase::Live)
            .map(|m| (m.at.distance(self.at) - 1., m.at));
        heroes
            .chain(cars)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|t| t.1)
    }

    pub(super) fn step(&mut self, w: &mut World, dt: f32) {
        if self.over {
            return;
        }
        self.t += dt;
        self.pace = 0.;
        self.shake = (self.shake - dt).max(0.);
        if self.chase.is_some() {
            self.step_chase(w, dt);
        } else {
            match self.act {
                Act::Arrive | Act::Wait => {}
                Act::Choose => self.step_choose(w, dt),
                Act::Punch => self.step_punch(w, dt),
                Act::Stuck => {
                    if self.t > 1.5 {
                        self.choose(0.9);
                    }
                }
                Act::Fire | Act::Steam => self.step_jet(w, dt),
                Act::Charge => self.step_charge(w, dt),
                Act::Seek => self.step_seek(w, dt),
                Act::Drink => self.step_drink(w, dt),
                Act::Held => self.step_held(w),
                Act::Dizzy => {
                    if self.t > self.lasts {
                        self.choose(0.5);
                    }
                }
                Act::Panic => {
                    if self.t > self.lasts {
                        return self.explode(w);
                    }
                }
            }
            self.shoulder(w);
        }
        self.arrange(w);
    }

    /// Ninguém fica dentro dela.
    fn shoulder(&self, w: &mut World) {
        const R: f32 = 1.75;
        for i in 0..2 {
            let h = &w.heroes[i];
            let to = h.at - self.at;
            let d = to.length().max(0.01);
            if h.ride.is_none() && h.down <= 0. && d < R {
                w.slide(i, to / d * (R - d), false);
            }
        }
    }

    /// Só para filmar: pede o próximo ato ou arranca uma parte.
    #[cfg(feature = "lab")]
    pub fn force(&mut self, w: &mut World, what: &str) {
        self.wait = 0.;
        match what {
            "soco" => self.turn = 0,
            "fogo" => self.turn = 1,
            "beber" => self.turn = 2,
            "investida" => self.turn = 3,
            "vapor" => self.full = true,
            "mao" => {
                let id = self.hands[0].part;
                let at = w.foe(id).map_or(Vec3::ZERO, |f| f.pos());
                self.lose(w, id, Limb::Hand(-1), at);
            }
            "gelo" => self.hold(w, Effect::Ice),
            _ => self.wait = 9.,
        }
    }

    // ---------- escolher ----------
    fn step_choose(&mut self, w: &mut World, dt: f32) {
        let Some(a) = self.target(w) else { return };
        let far = a.distance(self.at);
        let arms = self.arms();
        self.face(a, if arms == 0 { 1.6 } else { 2.6 }, dt);
        // Com os dois braços ela corre quando está longe. Com um, vai aos pulinhos.
        let speed = match arms {
            2 if far > 7. => 4.2,
            2 => 1.9 + self.pressure * 0.5,
            1 => 0.95,
            _ => 0.,
        };
        if far > 3. && speed > 0. {
            self.walk(w, a, speed, dt);
        }
        self.wait -= dt * (1. + self.pressure * 0.35) * if arms == 0 { 1.4 } else { 1. };
        if self.wait > 0. {
            return;
        }
        if self.full && self.mouth > 0 {
            return self.breathe(w, true);
        }
        let wheel: &[Act] = match arms {
            2 => &[
                Act::Punch,
                Act::Fire,
                Act::Seek,
                Act::Charge,
                Act::Punch,
                Act::Seek,
            ],
            1 => &[Act::Punch, Act::Seek, Act::Fire],
            _ => &[Act::Fire],
        };
        let mut next = wheel[self.turn % wheel.len()];
        if next == Act::Fire && self.mouth <= 0 {
            next = if arms > 0 { Act::Punch } else { Act::Wait };
        }
        // De perto ela bate e cospe fogo. De longe, chega mais perto antes.
        let reach = match next {
            Act::Punch => 4.,
            Act::Fire => FLAME + 0.4,
            _ => f32::INFINITY,
        };
        if far > reach && arms > 0 && self.t < 5. {
            return;
        }
        self.turn += 1;
        match next {
            Act::Punch => self.raise(w, a),
            Act::Fire => self.breathe(w, false),
            Act::Charge => self.aim_charge(w, a),
            Act::Seek => self.seek(w),
            _ => self.choose(1.),
        }
    }

    // ---------- soco ----------
    /// A mão sobe, a marca enche, e a mão fica cravada no chão por um instante.
    fn raise(&mut self, w: &mut World, a: Vec2) {
        self.arm = (0..2)
            .filter(|&k| self.hands[k].alive)
            .min_by(|&p, &q| {
                let d = |k: usize| self.hands[k].at.distance(a);
                d(p).total_cmp(&d(q))
            })
            .unwrap();
        self.change(Act::Punch, SLAM / w.rigor.notice.max(0.75));
        let spot = self.beside(self.hands[self.arm].side, PUNCH);
        self.notice = Some(w.notice(Mark::Circle { r: 1.7 }, spot, 0., SLAM));
    }

    fn step_punch(&mut self, w: &mut World, dt: f32) {
        let side = self.hands[self.arm].side;
        if self.t < 0.6
            && let Some(a) = self.target(w)
        {
            // Vira o ombro para o punho cair em cima do alvo.
            let to = a - self.at;
            let lean = angle_of(Vec2::new(PUNCH.x * side, PUNCH.y));
            self.turn_to(angle_of(to) - lean, 3., dt);
            if to.length() > 3.1 {
                let speed = if self.arms() == 2 { 2.2 } else { 0.95 };
                self.walk(w, a, speed, dt);
            }
        }
        let spot = self.beside(side, PUNCH);
        if let Some(n) = self.notice {
            w.move_notice(n, spot, 0.);
        }
        if self.t < SLAM {
            return;
        }
        self.notice = None;
        self.change(Act::Stuck, 1.5);
        w.cue(Cue::Stomp(Vec3::new(spot.x, self.ground, spot.y), 1.8));
        w.smash(
            |p| p.distance(spot) < 1.8,
            Smash {
                damage: 22.,
                wreck: 46.,
                push: 8.,
                at: self.at,
                spare: false,
            },
        );
    }

    // ---------- fogo e vapor ----------
    /// A barriga abre. Magia jogada ali dentro volta.
    fn breathe(&mut self, w: &mut World, steam: bool) {
        self.change(if steam { Act::Steam } else { Act::Fire }, OPEN + JET);
        self.open = true;
        self.notice = Some(w.notice(jet_mark(steam), self.at, self.angle, OPEN));
        w.cue(Cue::MouthOpen(self.muzzle(), steam));
    }

    fn step_jet(&mut self, w: &mut World, dt: f32) {
        let steam = self.act == Act::Steam;
        if let Some(a) = self.target(w) {
            let rate = match (self.jet, steam) {
                (true, true) => 0.3,
                (true, false) => 0.55,
                _ if self.t < 0.85 => 2.2,
                _ => 0.,
            };
            self.face(a, rate, dt);
        }
        if let Some(n) = self.notice {
            w.move_notice(n, self.at, self.angle);
        }
        if self.t < OPEN {
            return;
        }
        self.jet = true;
        self.notice = None;
        self.tick -= dt;
        if self.tick <= 0. {
            self.tick = 0.28;
            self.blast(w, steam);
        }
        if self.t > OPEN + JET {
            if steam {
                self.full = false;
            }
            self.choose(1.);
        }
    }

    fn blast(&self, w: &mut World, steam: bool) {
        let (front, from) = (facing(self.angle), self.muzzle());
        let at = self.at;
        let notice = Notice {
            id: 0,
            mark: jet_mark(steam),
            at,
            angle: self.angle,
            t: 0.,
            lasts: 1.,
        };
        let cells: Vec<usize> = w
            .around(at, if steam { STEAM } else { FLAME } + 0.5)
            .into_iter()
            .filter(|&i| notice.holds(w.land.spot(i), 0.) && w.land.reaches(from, i))
            .collect();
        let reached: std::collections::HashSet<usize> = cells.iter().copied().collect();
        let width = w.land.w;
        let inside = move |p: Vec2| {
            let (i, j) = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
            i >= 0 && j >= 0 && i < width && reached.contains(&((j * width + i) as usize))
        };
        let (damage, wreck, push) = if steam { (9., 11., 7.) } else { (11., 13., 2.) };
        w.smash(
            inside,
            Smash {
                damage,
                wreck,
                push,
                at,
                spare: false,
            },
        );
        let e = if steam { Effect::Steam } else { Effect::Fire };
        for i in cells {
            w.on_cell(i, e, World::dose_none(), front);
        }
    }

    // ---------- investida ----------
    /// Corre em linha reta sobre as mãos. Bateu na parede, fica tonta.
    fn aim_charge(&mut self, w: &mut World, a: Vec2) {
        self.way = angle_of(a - self.at);
        self.change(Act::Charge, 0.);
        let mark = Mark::Strip {
            long: 13.,
            wide: 3.4,
        };
        self.notice = Some(w.notice(mark, self.at, self.way, 1.15));
    }

    fn step_charge(&mut self, w: &mut World, dt: f32) {
        let front = facing(self.way);
        if self.t < 1.15 {
            if self.t < 0.45
                && let Some(a) = self.target(w)
            {
                self.way = angle_of(a - self.at);
            }
            if let Some(n) = self.notice {
                w.move_notice(n, self.at, self.way);
            }
            self.turn_to(self.way, 5., dt);
            return;
        }
        self.notice = None;
        self.angle = self.way;
        self.pace = 11.5;
        let next = self.at + front * self.pace * dt;
        if !self.fits(w, next) {
            let nose = self.at + front * 1.5;
            let at = Vec3::new(nose.x, self.ground + 0.8, nose.y);
            w.cue(Cue::Crash(at, 12.));
            w.cue(Cue::Stomp(at, 1.4));
            return self.change(Act::Dizzy, 3.1);
        }
        self.at = next;
        self.ground = w.land.floor(self.at, self.ground);
        self.tick -= dt;
        if self.tick <= 0. {
            self.tick = 0.3;
            let at = self.at;
            w.smash(
                |p| p.distance(at) < 2.2,
                Smash {
                    damage: 26.,
                    wreck: 42.,
                    push: 11.,
                    at,
                    spare: false,
                },
            );
        }
        if self.t > 2.35 {
            self.choose(0.8);
        }
    }

    // ---------- beber ----------
    /// Procura uma margem em que o canudo caia bem dentro da água.
    fn seek(&mut self, w: &mut World) {
        let arms: Vec<usize> = (0..2).filter(|&k| self.hands[k].alive).collect();
        self.arm = arms[self.sips as usize % arms.len()];
        let wet = |i: i32, j: i32| {
            w.land
                .index(i, j)
                .is_some_and(|k| w.land.cells[k].tile == Tile::River)
        };
        let mut best = None;
        let mut least = f32::INFINITY;
        for i in w.around(self.at, REACH) {
            let (a, b) = w.land.column(i);
            let deep = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];
            if !deep.iter().all(|(x, y)| wet(a + x, b + y)) {
                continue;
            }
            let p = w.land.spot(i);
            for k in 0..8 {
                let dir = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
                let c = p - dir * STRAW.length();
                let d = c.distance(self.at);
                if d < least && self.fits(w, c) {
                    least = d;
                    best = Some((c, dir));
                }
            }
        }
        let Some((c, dir)) = best else {
            return self.choose(0.6);
        };
        self.goal = c;
        let side = self.hands[self.arm].side;
        self.way = angle_of(dir) - angle_of(Vec2::new(STRAW.x * side, STRAW.y));
        self.change(Act::Seek, 6.);
    }

    fn step_seek(&mut self, w: &mut World, dt: f32) {
        let goal = self.goal;
        let far = goal.distance(self.at) > 0.15;
        if far {
            self.face(goal, 4., dt);
            let speed = if self.arms() == 2 { 4.2 } else { 1.25 };
            let stopped = self.walk(w, goal, speed, dt);
            if stopped && goal.distance(self.at) > 0.4 || self.t > 14. {
                self.choose(0.3);
            }
            return;
        }
        if self.turn_to(self.way, 3.5, dt) < 0.05 {
            self.angle = self.way;
            self.change(Act::Drink, DIP + SIP + RISE);
        }
    }

    fn step_drink(&mut self, w: &mut World, dt: f32) {
        let at = self.hands[self.arm].at;
        let point = Vec3::new(at.x, self.ground - WATER, at.y);
        let before = self.t - dt;
        if before < DIP && self.t >= DIP {
            // Quebra o que já estiver tampando a água.
            let mut broke = false;
            for i in w.around(at, 1.4) {
                broke |= w.land.cells[i].over.take().is_some();
            }
            if broke {
                w.land.changed();
                w.cue(Cue::Collapse(point));
            }
            w.cue(Cue::Splash(point));
        }
        if self.sipping() && self.t > DIP + 0.3 {
            let over = w.land.cell(at).and_then(|c| c.over);
            match over.map(|o| o.kind) {
                Some(Crossing::Ice | Crossing::HardIce) => return self.hold(w, Effect::Ice),
                Some(Crossing::Roots) => return self.hold(w, Effect::Roots),
                _ => {}
            }
        }
        if self.sipping() && (self.t / 0.55).floor() != (before / 0.55).floor() {
            w.cue(Cue::Gulp(point));
        }
        if before < DIP + SIP && self.t >= DIP + SIP {
            self.sips += 1;
            self.full = true;
            self.pressure = (self.pressure + 1.).min(2.);
            w.cue(Cue::Drank(self.pos()));
        }
        if self.t >= self.lasts {
            self.choose(0.25);
        }
    }

    fn step_held(&mut self, w: &mut World) {
        if self.t < self.lasts {
            return;
        }
        let at = self.hands[self.arm].at;
        for i in w.around(at, 1.4) {
            w.land.cells[i].over = None;
        }
        w.land.changed();
        w.cue(Cue::Collapse(Vec3::new(at.x, self.ground, at.y)));
        self.sips += 1;
        self.choose(0.8);
    }

    // ---------- fuga ----------
    fn step_chase(&mut self, w: &mut World, dt: f32) {
        let mut c = self.chase.unwrap();
        let car = w.machine(c.car).map(|m| (m.at, m.vel, m.radius, m.panic));
        let Some((at, vel, radius, panic)) = car else {
            // Com a fuga já vencida, perder o carro não é cair.
            self.chase.as_mut().unwrap().caught = !c.weary;
            return;
        };
        if panic > 0. {
            c.distance = c.distance.max(7.);
        }
        c.slow = if vel.length() < 1.6 { c.slow + dt } else { 0. };
        c.caught |= c.slow > 4.;
        let gain = if vel.length() < 2.5 {
            3.
        } else {
            0.42 * w.rigor.chase
        };
        c.distance = (c.distance - dt * gain).clamp(3.6, 13.);
        if c.weary {
            c.distance = (c.distance + dt * (gain + 3.5)).min(10.);
            c.caught = false;
        }
        let found = self.lane(w, at.y);
        let wide = |s: (f32, f32)| s.1 - s.0;
        let known = c
            .sides
            .filter(|s| !c.weary && wide(found) < wide(*s) * 0.95);
        let (left, right) = known.unwrap_or(found);
        c.sides = Some((left, right));
        let middle = (left + right) / 2.;
        let inside =
            |x: f32, slack: f32| x.clamp((left + slack).min(middle), (right - slack).max(middle));
        let lane = if self.open || self.jet { c.lane } else { at.x };
        self.at.x = ease(self.at.x, inside(lane, 2.4), dt * 1.4);
        self.at.y = ease(self.at.y, at.y + c.distance, dt * 6.);
        self.ground = w.land.floor(self.at, self.ground + STEP);
        self.pace = vel.length().max(3.);
        self.angle = (self.t * 3.).sin() * 0.04;
        self.trample(w);
        if c.distance < 4.4 && c.fist <= 0. {
            c.fist = 0.9;
        }
        if c.fist > 0. {
            let before = c.fist;
            c.fist -= dt;
            if before > 0.6 && c.fist <= 0.6 {
                let p = at + Vec2::Y * 0.9;
                w.cue(Cue::Stomp(w.ground(p, 0.), 1.6));
                self.batter(w, c.car, p, 34.);
                c.distance = 8.5;
            }
        }
        if c.throw > 0. {
            c.throw -= dt;
            let goal = Vec2::new(c.landing.x, at.y + vel.y * 0.3);
            if let Some(n) = self.notice {
                w.move_notice(n, goal, 0.);
            }
            if c.throw <= 0. {
                self.notice = None;
                let p = w.ground(goal, 0.5);
                w.explode(p, 1.6, 40., 6., false);
                if goal.distance(at) < 1.6 + radius * 0.5 {
                    self.batter(w, c.car, goal, 30.);
                }
            }
        }
        self.chase = Some(c);
        self.step_track_jet(w, at, dt);
        self.wait -= dt;
        if self.wait > 0. || self.chase.unwrap().throw > 0. || self.open || self.jet {
            return;
        }
        let c = self.chase.as_mut().unwrap();
        self.turn += 1;
        if !self.turn.is_multiple_of(3) {
            // O jato vem reto, na faixa em que o carro está agora.
            c.lane = inside(at.x, 2.4);
            self.t = 0.;
            self.open = true;
            self.wait = 4.1;
            let long = 30.;
            let from = Vec2::new(c.lane, self.at.y - 1.);
            self.notice = Some(w.notice(Mark::Strip { long, wide: 3.3 }, from, 0., 1.5));
            w.cue(Cue::MouthOpen(self.muzzle(), true));
        } else {
            c.landing = Vec2::new(inside(at.x + vel.x * 1.2, 1.), at.y);
            c.throw = 1.35;
            self.wait = 3.2;
            let goal = c.landing;
            self.notice = Some(w.notice(Mark::Circle { r: 1.6 }, goal, 0., 1.35));
            let to = w.ground(goal + vel * 0.3, 0.5);
            w.cue(Cue::Hurl {
                from: self.muzzle() + Vec3::Y * 1.5,
                to,
                lasts: 1.35,
            });
        }
    }

    /// Marca, abre a boca e solta o vapor pela pista inteira.
    fn step_track_jet(&mut self, w: &mut World, car: Vec2, dt: f32) {
        let c = self.chase.unwrap();
        if self.open {
            if let Some(n) = self.notice {
                w.move_notice(n, Vec2::new(c.lane, self.at.y - 1.), 0.);
            }
            if self.t >= 1.5 {
                self.open = false;
                self.jet = true;
                self.notice = None;
                self.t = 0.;
            }
        }
        if !self.jet {
            return;
        }
        let c = self.chase.as_mut().unwrap();
        c.burned -= dt;
        if (car.x - c.lane).abs() < 1.65 + 0.75 && c.burned <= 0. {
            c.burned = 1.;
            c.distance -= 0.8;
            let id = c.car;
            self.batter(w, id, car, 26.);
        }
        if self.t > 0.75 {
            self.jet = false;
        }
    }

    /// As paredes dos dois lados da pista, na altura `z`.
    fn lane(&self, w: &World, z: f32) -> (f32, f32) {
        let (x, row) = ((self.at.x / CELL) as i32, (z / CELL).floor() as i32);
        let edge = |way: i32| {
            (1..40)
                .map(|k| x + k * way)
                .find(|x| {
                    let i = w.land.index(*x, row);
                    i.is_none_or(|i| w.land.cells[i].tile == Tile::Wall)
                })
                .unwrap_or(x + 5 * way)
        };
        ((edge(-1) + 1) as f32 * CELL, edge(1) as f32 * CELL)
    }

    /// Nada na pista segura a Caldeira.
    fn trample(&self, w: &mut World) {
        let track = Rect::new(self.at.x - 9., self.at.y - 3., self.at.x + 9., self.at.y);
        for i in w.land.within(w.land.area(track)) {
            match w.land.cells[i].tile {
                Tile::Cracked => w.crumble(i),
                Tile::Root => w.clear_root(i),
                _ => {}
            }
        }
    }

    /// Amassa as peças do carro mais perto da pancada. Os bancos ficam.
    fn batter(&self, w: &mut World, car: u32, at: Vec2, wreck: f32) {
        let Some(m) = w.machine(car) else { return };
        let mut keys: Vec<(f32, Key)> = m
            .blocks
            .iter()
            .filter(|b| !b.part.seat())
            .map(|b| (b.at.distance(at), b.key))
            .collect();
        keys.sort_by(|a, b| a.0.total_cmp(&b.0));
        let p = m.pos();
        // Na pista não há como consertar: a dificuldade pesa só a metade.
        let wreck = wreck / w.rigor.wreck.max(1.).sqrt();
        for (_, key) in keys.into_iter().take(3) {
            w.hurt_block(car, key, wreck);
        }
        w.cue(Cue::HeroHurt(RUDEUS, p, wreck));
    }
}
