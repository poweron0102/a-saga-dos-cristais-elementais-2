//! O Autômato Caldeira. Não tem pernas: anda, corre e pula com os braços. A barriga
//! cospe fogo curto. A água vira vapor: uma mão bebe no canal e a outra solta o jato,
//! que atravessa a arena. Sem um braço, o vapor sai pelo ombro. Sem os dois, só resta
//! o fogo, e ela gira empurrada pelas labaredas dos ombros.
use super::*;

/// Vida de cada parte, na dificuldade fácil. São quatro, e cada uma vale um quarto.
/// O que faz uma durar mais que a outra é quanto do golpe ela sente.
const PART: f32 = 400.;
/// Quantas magias abertas a boca engole, e quanto cada uma dói.
pub const MOUTH: i32 = 3;
const GULP: f32 = 45.;

/// Onde as mãos ficam, com o corpo virado para o norte. O `x` é do lado direito.
const REST: Vec2 = Vec2::new(2.06, -0.75);
const PUNCH: Vec2 = Vec2::new(1.56, -2.55);
const STRAW: Vec2 = Vec2::new(2.16, -1.47);
/// Bico do vapor: a ponta do braço esticado, ou o ombro sem braço.
const NOZZLE: f32 = 3.6;
const STUMP: f32 = 2.2;
/// O fogo vai até aqui. O vapor vai mais que o dobro.
const FLAME: f32 = 4.8;
pub const STEAM: f32 = 10.6;
pub const STEAM_WIDE: f32 = 2.;
/// As labaredas dos ombros, medidas do meio dela.
pub const TORCH: f32 = 4.4;
pub const TORCH_WIDE: f32 = 1.5;
/// Quanto dura o jato da barriga, e o de vapor longe do canal.
const JET: f32 = 1.36;
const SPRAY: f32 = 2.2;
/// Raio do soco e do pulo. A marca no chão tem este mesmo tamanho.
const FIST: f32 = 1.8;
const CRUSH: f32 = 2.5;
/// Quanto do pulo é no ar.
pub const AIR: f32 = 0.75;
/// Segundos seguindo o alvo antes de travar a mira. Depois disso ver [`lead`].
const TRACK: f32 = 0.5;
const DIP: f32 = 1.;
const SIP: f32 = 4.25;
const RISE: f32 = 1.05;
const RADIUS: f32 = 1.45;

const BELLY: Mark = Mark::Cone {
    r: FLAME,
    half: 0.5,
};
const SPOUT: Mark = Mark::Strip {
    long: STEAM,
    wide: STEAM_WIDE,
};

/// Da mira travada até a pancada. É o tempo de sair da frente.
fn lead(w: &World) -> f32 {
    w.rigor.notice.clamp(0.72, 1.)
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
    /// Solta a água guardada, longe do canal.
    Steam,
    Charge,
    /// Pula com os braços e cai em cima.
    Leap,
    /// Sem braços: roda pela arena com fogo saindo dos ombros.
    Spin,
    /// Vai até a margem.
    Seek,
    /// A mão virou canudo, e a outra solta vapor.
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

/// Brasa no ar, com o lugar marcado no chão.
#[derive(Clone, Copy, Debug)]
struct Ember {
    at: Vec2,
    left: f32,
    notice: u32,
}

/// Pedra no ar. É um alvo: a Mine pode quebrá-la.
#[derive(Clone, Copy, Debug)]
struct Rock {
    from: Vec3,
    to: Vec3,
    t: f32,
    lasts: f32,
    part: u32,
    notice: u32,
}

/// A perseguição na fuga.
#[derive(Clone, Copy, Debug)]
pub struct Chase {
    pub car: u32,
    /// Quanto falta para alcançar.
    pub distance: f32,
    slow: f32,
    fist: f32,
    embers: [Option<Ember>; 3],
    rock: Option<Rock>,
    /// Segundos de barriga aberta que ainda faltam depois de cuspir.
    pub spit: f32,
    /// Quantas vezes engasgou.
    pub choked: u32,
    /// O carro parou ou quebrou.
    pub caught: bool,
    /// Já não alcança ninguém. Ver [`Boiler::lag`].
    weary: bool,
    /// Largura livre da pista. Pilar no meio dela não conta.
    sides: Option<(f32, f32)>,
}

/// Quanto de um tiro da fuga entra na placa.
const DENT: f32 = 0.3;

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
    /// Fogo da barriga aceso.
    pub jet: bool,
    /// Vapor saindo, e as labaredas dos ombros.
    pub steaming: bool,
    pub torches: bool,
    /// Momento da pancada no ato de agora. Antes dele é aviso.
    pub hit: f32,
    /// Braço que aponta o vapor, e para que lado do mundo.
    pub spout: Option<usize>,
    pub aim: f32,
    /// Altura no meio do pulo.
    pub lift: f32,
    /// Com água: os dentes ficam azuis e o próximo ataque é o vapor.
    pub full: bool,
    pub sips: u32,
    pub pressure: f32,
    pub grabbed: bool,
    wait: f32,
    /// Recupera o fôlego parada.
    rest: f32,
    /// Ataques desde o último gole, e o último deles.
    dry: u32,
    last: Act,
    /// Ato pedido pelo laboratório.
    next: Option<Act>,
    /// Lado para que ela rodeia o alvo.
    orbit: f32,
    from: Vec2,
    /// Margem em que bebeu por último.
    bank: Option<Vec2>,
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
        let hp = PART * k;
        let mut part = |limb, r, tall| {
            let id = w.spawn(Kind::Part, at);
            let f = w.foe_mut(id).unwrap();
            (f.limb, f.hp, f.max) = (Some(limb), hp, hp);
            (f.r, f.tall, f.born) = (r, tall, 0.);
            id
        };
        let hands = [-1, 1].map(|side| Hand {
            side: side as f32,
            alive: true,
            at,
            part: part(Limb::Hand(side), 0.72, 1.3),
        });
        let plate = part(Limb::Plate, 0.95, 1.9);
        let furnace = part(Limb::Furnace, 1.2, 2.2);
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
            steaming: false,
            torches: false,
            hit: 0.,
            spout: None,
            aim: angle,
            lift: 0.,
            full: false,
            sips: 0,
            pressure: 0.,
            grabbed: false,
            wait: 0.8,
            rest: 0.,
            dry: 0,
            last: Act::Arrive,
            next: None,
            orbit: 1.,
            from: at,
            bank: None,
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
        self.angle = 0.;
        self.wait = 2.6;
        self.chase = Some(Chase {
            car,
            distance: 10.,
            slow: 0.,
            fist: 0.,
            embers: [None; 3],
            rock: None,
            spit: 0.,
            choked: 0,
            caught: false,
            weary: false,
            sides: None,
        });
    }

    /// Quanto da placa já se foi, de 0 a 1. É o que passa da fuga para a luta.
    pub fn dents(&self, w: &World) -> f32 {
        match w.foe(self.plate).filter(|f| !f.dead) {
            Some(f) => 1. - f.hp / f.max,
            None => 1.,
        }
    }
    /// Já chega com a placa amassada assim.
    pub fn dented(&mut self, w: &mut World, k: f32) {
        if let Some(f) = w.foe_mut(self.plate) {
            f.hp = f.max * (1. - k);
            f.dead = k >= 1.;
        }
    }

    /// Fim da fuga: ela para de atacar e vai ficando para trás.
    pub fn lag(&mut self, w: &mut World) {
        self.open = false;
        self.jet = false;
        self.hush(w);
        self.wait = f32::INFINITY;
        self.drop_rock(w);
        if let Some(c) = &mut self.chase {
            for e in c.embers.iter().flatten() {
                w.drop_notice(e.notice);
            }
            c.embers = [None; 3];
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
        Vec3::new(self.at.x, self.ground + self.lift, self.at.y)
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
    /// De onde sai o vapor do braço `k`, no chão.
    fn nozzle(&self, k: usize) -> Vec2 {
        let side = self.hands[k].side;
        let shoulder = self.beside(side, Vec2::new(1.43, 0.));
        let long = if self.hands[k].alive {
            NOZZLE - 1.43
        } else {
            STUMP - 1.43
        };
        shoulder + facing(self.aim) * long * self.size
    }
    /// Lado do mundo em que `p` fica para quem mira do ombro `k`.
    fn sight(&self, k: usize, p: Vec2) -> f32 {
        angle_of(p - self.beside(self.hands[k].side, Vec2::new(1.43, 0.)))
    }
    /// Lado do mundo para que o ombro `k` aponta.
    fn outward(&self, k: usize) -> f32 {
        self.angle - self.hands[k].side * std::f32::consts::FRAC_PI_2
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
            return 0.6;
        }
        let open = match self.act {
            Act::Dizzy | Act::Held => 0.08 + 0.08 * (2 - self.arms()) as f32,
            _ => 0.,
        };
        open + if self.plated(w) { 0.06 } else { 0.18 }
    }
    fn change(&mut self, act: Act, lasts: f32) {
        self.act = act;
        self.t = 0.;
        self.lasts = lasts;
        self.open = false;
        self.jet = false;
        self.steaming = false;
        self.torches = false;
        self.spout = None;
        self.lift = 0.;
        self.hit = 0.;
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
        if limb == Limb::Rock {
            self.drop_rock(w);
            w.cue(Cue::Swatted(at));
            return 1.;
        }
        if hit.mode == Mode::Magic && self.open && self.mouth > 0 && limb != Limb::Furnace {
            return self.choke(w);
        }
        self.shake = 0.12;
        if let Some(c) = &mut self.chase {
            // O estouro pega todas as partes de uma vez, e só vale uma.
            if hit.mode == Mode::Blast && limb != Limb::Plate {
                return 0.;
            }
            // Cada tiro a segura um pouco, e tudo o que entra é na placa.
            c.distance += (hit.damage * 0.012).min(0.5);
            return self.dent(w, hit.damage * DENT);
        }
        let k = match limb {
            Limb::Hand(s) => {
                let mine = self.hands[self.arm].side == f32::from(s);
                match self.act {
                    Act::Held if mine => 3.5,
                    Act::Stuck if mine => 0.92,
                    _ => 0.18,
                }
            }
            Limb::Furnace => self.guard(w),
            _ if hit.mode == Mode::Magic => 0.5,
            _ => 1.,
        };
        let damage = hit.damage * k;
        let top = at + Vec3::Y * w.foe(id).unwrap().tall;
        if k < 0.19 {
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

    /// Pancada na placa durante a fuga. Quebrou, o resto só a atrasa.
    fn dent(&mut self, w: &mut World, damage: f32) -> f32 {
        let Some(f) = w.foe_mut(self.plate).filter(|f| !f.dead) else {
            return damage;
        };
        f.hp -= damage;
        f.shake = 0.15;
        let (at, gone, top) = (f.pos(), f.hp <= 0., f.tall);
        w.cue(Cue::Hurt {
            foe: self.plate,
            at: at + Vec3::Y * top,
            damage,
            boss: true,
            dead: false,
        });
        if gone {
            self.lose(w, self.plate, Limb::Plate, at);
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
        self.hush(w);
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
            self.choose(2.);
            self.dent(w, GULP);
            return 1.;
        }
        self.mouth -= 1;
        if self.mouth <= 0 {
            w.cue(Cue::PartLost(Limb::Mouth, at));
        }
        self.change(Act::Dizzy, 1.6);
        let (id, limb) = if self.plated(w) {
            (self.plate, Limb::Plate)
        } else {
            (self.furnace, Limb::Furnace)
        };
        let f = w.foe_mut(id).unwrap();
        f.hp -= GULP;
        let (gone, foot) = (f.hp <= 0., f.pos());
        w.cue(Cue::Hurt {
            foe: id,
            at: at + Vec3::Y,
            damage: GULP,
            boss: true,
            dead: false,
        });
        if gone {
            self.lose(w, id, limb, foot);
        }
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
            self.dry = 0;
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
                Act::Punch if mine && self.t > self.hit - 0.1 => PUNCH,
                Act::Stuck if mine => PUNCH,
                Act::Drink | Act::Held if mine => STRAW,
                _ => REST,
            };
            self.hands[k].at = self.beside(self.hands[k].side, spot);
        }
        let raised = self.act == Act::Punch && self.t < self.hit;
        let lift = self.lift;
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
                f.y = lift + if up { 1.6 } else { 0. };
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
                        self.choose(0.7);
                    }
                }
                Act::Fire => self.step_jet(w, dt),
                Act::Steam => self.step_spray(w, dt),
                Act::Charge => self.step_charge(w, dt),
                Act::Leap => self.step_leap(w, dt),
                Act::Spin => self.step_spin(w, dt),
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
            if self.lift <= 0.1 {
                self.shoulder(w);
            }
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
        self.rest = 0.;
        match what {
            "soco" => self.next = Some(Act::Punch),
            "fogo" => self.next = Some(Act::Fire),
            "beber" => self.next = Some(Act::Seek),
            "investida" => self.next = Some(Act::Charge),
            "pulo" => self.next = Some(Act::Leap),
            "giro" => self.next = Some(Act::Spin),
            "vapor" => (self.full, self.next) = (true, Some(Act::Steam)),
            "mao" => {
                // A primeira que ainda houver.
                let Some(h) = self.hands.iter().find(|h| h.alive).copied() else {
                    return;
                };
                let at = w.foe(h.part).map_or(Vec3::ZERO, |f| f.pos());
                self.lose(w, h.part, Limb::Hand(h.side as i8), at);
            }
            "gelo" => self.hold(w, Effect::Ice),
            _ => self.wait = 9.,
        }
    }

    // ---------- escolher ----------
    /// Entre um golpe e outro ela rodeia o alvo, e não fica plantada na frente dele.
    fn step_choose(&mut self, w: &mut World, dt: f32) {
        let Some(a) = self.target(w) else { return };
        if self.rest > 0. {
            self.rest -= dt;
            return;
        }
        let far = a.distance(self.at);
        let arms = self.arms();
        self.face(a, if arms == 0 { 1.6 } else { 2.8 }, dt);
        let speed = match arms {
            2 if far > 7. => 4.6,
            2 => 2.9 + self.pressure * 0.4,
            1 => 1.1,
            _ => 0.,
        };
        let post = if far > 7. {
            a
        } else {
            a + turn(unit(self.at - a), self.orbit * 0.7) * 3.9
        };
        if speed > 0. && post.distance(self.at) > 0.4 && self.walk(w, post, speed, dt) {
            self.orbit = -self.orbit;
        }
        self.wait -= dt * (1. + self.pressure * 0.25) * if arms == 0 { 1.4 } else { 1. };
        if self.wait > 0. {
            return;
        }
        let next = self.next.take().unwrap_or_else(|| self.pick(w, far));
        self.last = next;
        self.dry += 1;
        self.orbit = if w.rng.next() < 0.5 { -1. } else { 1. };
        match next {
            Act::Punch => self.raise(w, a),
            Act::Fire => self.breathe(w),
            Act::Steam => self.spray(w),
            Act::Charge => self.aim_charge(w, a),
            Act::Leap => self.crouch(w, a),
            Act::Spin => self.wind_up(w),
            Act::Seek => self.seek(w),
            _ => self.choose(0.6),
        }
    }

    /// O golpe depende da distância, e nunca é o mesmo duas vezes seguidas.
    fn pick(&self, w: &mut World, far: f32) -> Act {
        let arms = self.arms();
        if self.full && arms > 0 {
            return Act::Steam;
        }
        if self.dry >= 4 && arms > 0 {
            return Act::Seek;
        }
        let near = far < 4.4;
        let all: &[Act] = match arms {
            2 if near => &[Act::Punch, Act::Fire, Act::Leap],
            2 => &[Act::Leap, Act::Charge],
            1 if near => &[Act::Punch, Act::Fire],
            1 => &[Act::Leap],
            _ if far < FLAME => &[Act::Spin, Act::Fire],
            _ => &[Act::Spin],
        };
        let fit = |a: &Act| *a != Act::Fire || self.mouth > 0;
        let new: Vec<Act> = all
            .iter()
            .copied()
            .filter(|a| fit(a) && *a != self.last)
            .collect();
        match new.len() {
            0 => all[0],
            n => new[(w.rng.next() * n as f32) as usize % n],
        }
    }

    /// Começa um ataque com aviso: segue o alvo por um instante e trava.
    fn threaten(&mut self, w: &mut World, act: Act, hit: f32, wet: bool) {
        self.change(act, 0.);
        self.hit = hit;
        let at = self.muzzle() + Vec3::Y * 1.2;
        w.cue(Cue::Warn(at, wet));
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
        self.threaten(w, Act::Punch, TRACK + lead(w), false);
        let spot = self.beside(self.hands[self.arm].side, PUNCH);
        self.notice = Some(w.notice(Mark::Circle { r: FIST }, spot, 0., self.hit));
    }

    fn step_punch(&mut self, w: &mut World, dt: f32) {
        let side = self.hands[self.arm].side;
        if self.t < TRACK
            && let Some(a) = self.target(w)
        {
            // Vira o ombro para o punho cair em cima do alvo.
            let to = a - self.at;
            let lean = angle_of(Vec2::new(PUNCH.x * side, PUNCH.y));
            self.turn_to(angle_of(to) - lean, 4., dt);
            if to.length() > 3.1 {
                let speed = if self.arms() == 2 { 3.2 } else { 1.1 };
                self.walk(w, a, speed, dt);
            }
        }
        let spot = self.beside(side, PUNCH);
        if let Some(n) = self.notice {
            w.move_notice(n, spot, 0.);
        }
        if self.t < self.hit {
            return;
        }
        self.notice = None;
        self.change(Act::Stuck, 1.5);
        w.cue(Cue::Stomp(Vec3::new(spot.x, self.ground, spot.y), FIST));
        w.smash(
            |p| p.distance(spot) < FIST,
            Smash {
                damage: 22.,
                wreck: 46.,
                push: 8.,
                at: self.at,
                spare: false,
            },
        );
    }

    // ---------- fogo ----------
    /// A barriga abre. Magia jogada ali dentro volta.
    fn breathe(&mut self, w: &mut World) {
        self.threaten(w, Act::Fire, TRACK + lead(w), false);
        self.open = true;
        self.notice = Some(w.notice(BELLY, self.at, self.angle, self.hit));
        w.cue(Cue::MouthOpen(self.muzzle()));
    }

    fn step_jet(&mut self, w: &mut World, dt: f32) {
        if let Some(a) = self.target(w) {
            let rate = match self.t {
                t if t < TRACK => 3.,
                t if t < self.hit => 0.,
                _ => 0.35,
            };
            self.face(a, rate, dt);
        }
        if let Some(n) = self.notice {
            w.move_notice(n, self.at, self.angle);
        }
        if self.t < self.hit {
            return;
        }
        self.jet = true;
        self.notice = None;
        if self.pulse(dt, 0.28) {
            let (from, at) = (self.muzzle(), self.at);
            self.blast(w, BELLY, from, at, self.angle, Effect::Fire);
        }
        if self.t > self.hit + JET {
            self.choose(0.8);
        }
    }

    /// Um golpe a cada `every` segundos.
    fn pulse(&mut self, dt: f32, every: f32) -> bool {
        self.tick -= dt;
        let now = self.tick <= 0.;
        if now {
            self.tick = every;
        }
        now
    }

    /// Fogo ou vapor na área da marca, até onde a parede deixa.
    fn blast(&self, w: &mut World, mark: Mark, from: Vec3, at: Vec2, angle: f32, e: Effect) {
        let notice = Notice {
            id: 0,
            mark,
            at,
            angle,
            t: 0.,
            lasts: 1.,
        };
        let far = match mark {
            Mark::Circle { r } | Mark::Cone { r, .. } => r,
            Mark::Strip { long, wide } => long + wide,
        };
        let cells: Vec<usize> = w
            .around(at, far + 0.5)
            .into_iter()
            .filter(|&i| notice.holds(w.land.spot(i), 0.) && w.land.reaches(from, i))
            .collect();
        let reached: std::collections::HashSet<usize> = cells.iter().copied().collect();
        let width = w.land.w;
        let inside = move |p: Vec2| {
            let (i, j) = ((p.x / CELL).floor() as i32, (p.y / CELL).floor() as i32);
            i >= 0 && j >= 0 && i < width && reached.contains(&((j * width + i) as usize))
        };
        let (damage, wreck, push) = if e == Effect::Steam {
            (9., 11., 7.)
        } else {
            (11., 13., 2.)
        };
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
        for i in cells {
            w.on_cell(i, e, World::dose_none(), facing(angle));
        }
    }

    // ---------- vapor ----------
    /// Larga a água guardada. Com os dois braços ela aponta um deles. Com um só, o
    /// vapor sai pelo ombro vazio e ela gira o corpo para apontar.
    fn spray(&mut self, w: &mut World) {
        let k = (0..2).find(|&k| !self.hands[k].alive).unwrap_or_else(|| {
            // O braço do lado em que o alvo está.
            let a = self.target(w).unwrap_or(self.at);
            usize::from(gap(angle_of(a - self.at), self.angle) < 0.)
        });
        self.threaten(w, Act::Steam, TRACK + lead(w), true);
        self.spout = Some(k);
        self.aim = self.outward(k);
        let from = self.nozzle(k);
        self.notice = Some(w.notice(SPOUT, from, self.aim, self.hit));
    }

    fn step_spray(&mut self, w: &mut World, dt: f32) {
        let Some(k) = self.spout else {
            return self.choose(0.5);
        };
        let on = self.t >= self.hit;
        if let Some(a) = self.target(w) {
            let to = angle_of(a - self.at);
            if self.hands[k].alive {
                let rate = match self.t {
                    t if t < TRACK => 6.,
                    _ if on => 0.5,
                    _ => 0.,
                };
                self.aim += gap(self.sight(k, a), self.aim).clamp(-rate * dt, rate * dt);
                if self.t < TRACK {
                    self.face(a, 1.4, dt);
                }
            } else if self.t < TRACK {
                let body = to - (self.outward(k) - self.angle);
                self.turn_to(body, 6., dt);
                self.way = gap(body, self.angle);
            } else if on {
                // Vira só para um lado, o do alvo na hora em que o jato saiu.
                if self.way.abs() < 9. {
                    let left = gap(to - (self.outward(k) - self.angle), self.angle);
                    self.way = 10. * if left < 0. { -1. } else { 1. };
                }
                self.angle += self.way.signum() * 0.75 * dt;
            }
        }
        if !self.hands[k].alive {
            self.aim = self.outward(k);
        }
        self.gush(w, k, on, dt);
        if self.t > self.hit + SPRAY {
            self.full = false;
            self.choose(0.9);
        }
    }

    /// Marca enquanto é aviso, e jato depois.
    fn gush(&mut self, w: &mut World, k: usize, on: bool, dt: f32) {
        let from = self.nozzle(k);
        if let Some(n) = self.notice {
            w.move_notice(n, from, self.aim);
        }
        self.steaming = on;
        if on {
            self.notice = None;
            if self.pulse(dt, 0.28) {
                let eye = Vec3::new(from.x, self.ground + 1.3, from.y);
                self.blast(w, SPOUT, eye, from, self.aim, Effect::Steam);
            }
        }
    }

    // ---------- pulo ----------
    /// Um lugar perto do alvo em que ela cabe, a até um pulo daqui.
    fn landing(&self, w: &World, a: Vec2) -> Vec2 {
        let far = if self.arms() == 2 { 9. } else { 5.5 };
        let to = (a - self.at).clamp_length_max(far);
        (0..=10)
            .map(|k| self.at + to * (1. - k as f32 / 10.))
            .find(|p| self.fits(w, *p))
            .unwrap_or(self.at)
    }

    fn crouch(&mut self, w: &mut World, a: Vec2) {
        self.threaten(w, Act::Leap, 0.35 + lead(w).max(AIR + 0.1), false);
        self.goal = self.landing(w, a);
        self.notice = Some(w.notice(Mark::Circle { r: CRUSH }, self.goal, 0., self.hit));
    }

    fn step_leap(&mut self, w: &mut World, dt: f32) {
        if self.t < 0.35
            && let Some(a) = self.target(w)
        {
            self.goal = self.landing(w, a);
            if let Some(n) = self.notice {
                w.move_notice(n, self.goal, 0.);
            }
        }
        let k = (self.t - (self.hit - AIR)) / AIR;
        if k <= 0. {
            self.from = self.at;
            if self.goal.distance(self.at) > 0.5 {
                self.face(self.goal, 5., dt);
            }
            return;
        }
        if k < 1. {
            self.at = self.from.lerp(self.goal, k);
            self.lift = (k * std::f32::consts::PI).sin() * 2.6;
            return;
        }
        self.at = self.goal;
        self.ground = w.land.floor(self.at, self.ground);
        self.notice = None;
        let at = self.at;
        self.choose(0.5);
        self.rest = 0.9;
        w.cue(Cue::Stomp(self.pos(), CRUSH));
        w.smash(
            |p| p.distance(at) < CRUSH,
            Smash {
                damage: 24.,
                wreck: 44.,
                push: 9.,
                at,
                spare: false,
            },
        );
    }

    // ---------- giro ----------
    /// Sem braços, as labaredas dos ombros a fazem rodar e andar.
    fn wind_up(&mut self, w: &mut World) {
        self.threaten(w, Act::Spin, TRACK + lead(w), false);
        self.notice = Some(w.notice(Mark::Circle { r: TORCH }, self.at, 0., self.hit));
    }

    fn step_spin(&mut self, w: &mut World, dt: f32) {
        const TURN: f32 = 2.9;
        let to = self.target(w).map(|a| angle_of(a - self.at));
        if self.t < self.hit {
            self.angle += self.orbit * TURN * (self.t / self.hit).powi(2) * dt;
            self.way = to.unwrap_or(self.way);
            return;
        }
        self.notice = None;
        self.torches = true;
        self.angle += self.orbit * TURN * dt;
        if let Some(to) = to {
            self.way += gap(to, self.way).clamp(-0.8 * dt, 0.8 * dt);
        }
        let next = self.at + facing(self.way) * 3.3 * dt;
        if self.fits(w, next) {
            self.at = next;
            self.ground = w.land.floor(self.at, self.ground);
            self.pace = 3.3;
        } else {
            let nose = self.at + facing(self.way) * (RADIUS + 0.2);
            if w.around(nose, 0.9).into_iter().any(|i| w.land.solid(i)) {
                let at = Vec3::new(nose.x, self.ground + 0.8, nose.y);
                w.cue(Cue::Crash(at, 12.));
                w.cue(Cue::Stomp(at, 1.4));
                return self.change(Act::Dizzy, 3.2);
            }
            // Na beira do canal ela só volta.
            self.way += std::f32::consts::PI - 0.5 * self.orbit;
        }
        if self.pulse(dt, 0.22) {
            let mark = Mark::Strip {
                long: TORCH,
                wide: TORCH_WIDE,
            };
            let eye = Vec3::new(self.at.x, self.ground + 1.3, self.at.y);
            for k in 0..2 {
                self.blast(w, mark, eye, self.at, self.outward(k), Effect::Fire);
            }
        }
        if self.t > self.hit + 5.5 {
            // O fôlego acaba, e ela fica zonza de tanto rodar.
            self.change(Act::Dizzy, 2.2);
        }
    }

    // ---------- investida ----------
    /// Corre em linha reta sobre as mãos. Bateu na parede, fica tonta.
    fn aim_charge(&mut self, w: &mut World, a: Vec2) {
        self.way = angle_of(a - self.at);
        self.threaten(w, Act::Charge, TRACK + lead(w), false);
        let mark = Mark::Strip {
            long: 15.,
            wide: 4.2,
        };
        self.notice = Some(w.notice(mark, self.at, self.way, self.hit));
    }

    fn step_charge(&mut self, w: &mut World, dt: f32) {
        let front = facing(self.way);
        if self.t < self.hit {
            if self.t < TRACK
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
                |p| p.distance(at) < 2.1,
                Smash {
                    damage: 26.,
                    wreck: 42.,
                    push: 11.,
                    at,
                    spare: false,
                },
            );
        }
        if self.t > self.hit + 1.12 {
            self.choose(0.8);
        }
    }

    // ---------- beber ----------
    /// Procura uma margem em que o canudo caia bem dentro da água.
    fn seek(&mut self, w: &mut World) {
        let arms: Vec<usize> = (0..2).filter(|&k| self.hands[k].alive).collect();
        if arms.is_empty() {
            return self.choose(0.6);
        }
        self.arm = arms[self.sips as usize % arms.len()];
        let wet = |i: i32, j: i32| {
            w.land
                .index(i, j)
                .is_some_and(|k| w.land.cells[k].tile == Tile::River)
        };
        let mut best = None;
        let mut least = f32::INFINITY;
        // Com os dois braços ela troca de canal. Com um só, vai ao mais perto.
        let stale = self.bank.filter(|_| arms.len() == 2);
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
                let again = stale.is_some_and(|b| b.distance(c) < 9.);
                let d = c.distance(self.at) + if again { 60. } else { 0. };
                if d < least && self.fits(w, c) {
                    least = d;
                    best = Some((c, dir));
                }
            }
        }
        let Some((c, dir)) = best else {
            self.dry = 0;
            return self.choose(0.6);
        };
        self.goal = c;
        self.bank = Some(c);
        let side = self.hands[self.arm].side;
        self.way = angle_of(dir) - angle_of(Vec2::new(STRAW.x * side, STRAW.y));
        self.change(Act::Seek, 6.);
    }

    fn step_seek(&mut self, w: &mut World, dt: f32) {
        let goal = self.goal;
        let far = goal.distance(self.at) > 0.15;
        if far {
            self.face(goal, 4., dt);
            let speed = if self.arms() == 2 { 5.2 } else { 1.5 };
            let stopped = self.walk(w, goal, speed, dt);
            if stopped && goal.distance(self.at) > 0.4 || self.t > 14. {
                self.dry = 0;
                self.choose(0.3);
            }
            return;
        }
        if self.turn_to(self.way, 3.5, dt) < 0.05 {
            self.angle = self.way;
            self.dry = 0;
            self.change(Act::Drink, DIP + SIP + RISE);
        }
    }

    fn step_drink(&mut self, w: &mut World, dt: f32) {
        let at = self.hands[self.arm].at;
        let point = Vec3::new(at.x, self.ground - WATER, at.y);
        let before = self.t - dt;
        self.drain(w, before, dt);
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
            self.steaming = false;
            self.spout = None;
            self.full = true;
            self.pressure = (self.pressure + 1.).min(2.);
            w.cue(Cue::Drank(self.pos()));
        }
        if self.t >= self.lasts {
            self.choose(0.25);
        }
    }

    /// Enquanto uma mão bebe, a outra varre a arena com vapor. Do lado do canudo o
    /// jato não chega: é por ali que se ataca.
    fn drain(&mut self, w: &mut World, before: f32, dt: f32) {
        let k = 1 - self.arm;
        let start = DIP + lead(w);
        let from = start - lead(w) * 0.9;
        if self.t < from || self.t >= DIP + SIP {
            return;
        }
        let out = self.outward(k);
        let goal = match self.target(w) {
            _ if !self.hands[k].alive => out + (self.t * 1.4).sin() * 0.4,
            Some(a) => out + gap(self.sight(k, a), out).clamp(-1.1, 1.1),
            None => out,
        };
        if before < from || self.spout.is_none() {
            self.spout = Some(k);
            self.aim = goal;
            let at = self.nozzle(k);
            self.notice = Some(w.notice(SPOUT, at, goal, start - self.t));
            w.cue(Cue::Warn(Vec3::new(at.x, self.ground + 1.6, at.y), true));
        }
        let on = self.t >= start;
        if on {
            self.aim += gap(goal, self.aim).clamp(-0.55 * dt, 0.55 * dt);
        }
        self.gush(w, k, on, dt);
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
        // Mais longe que isso ela sairia da tela.
        c.distance = (c.distance - dt * gain).clamp(3.6, 11.);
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
        self.at.x = ease(self.at.x, inside(at.x, 2.4), dt * 1.4);
        self.at.y = ease(self.at.y, at.y + c.distance, dt * 6.);
        // Ela passa por cima do trecho afundado, sem descer.
        let floor = w.land.floor(self.at, self.ground + STEP);
        if (floor - self.ground).abs() < STEP * 1.6 {
            self.ground = floor;
        }
        self.pace = vel.length().max(3.);
        self.angle = (w.time * 3.).sin() * 0.04;
        if c.distance < 4.4 && c.fist <= 0. {
            c.fist = 1.1;
            w.cue(Cue::Warn(self.muzzle() + Vec3::Y * 1.5, false));
        }
        if c.fist > 0. {
            let before = c.fist;
            c.fist -= dt;
            if before > 0.2 && c.fist <= 0.2 && c.distance < 5.4 {
                let p = at + Vec2::Y * 0.9;
                w.cue(Cue::Stomp(w.ground(p, 0.), 1.6));
                self.batter(w, c.car, p, 34.);
                c.distance = 8.5;
            }
        }
        for slot in &mut c.embers {
            let Some(e) = slot else { continue };
            e.left -= dt;
            if e.left > 0. {
                continue;
            }
            let p = w.ground(e.at, 0.4);
            w.explode_with(p, 1.5, 30., 5., false, Some(Effect::Fire), None);
            if e.at.distance(at) < 1.4 + radius * 0.5 {
                self.batter(w, c.car, e.at, 18.);
                c.distance -= 0.8;
            }
            *slot = None;
        }
        if let Some(r) = &mut c.rock {
            r.t += dt;
            let k = (r.t / r.lasts).min(1.);
            let p = r.from.lerp(r.to, k) + Vec3::Y * k * (1. - k) * 16.;
            if let Some(f) = w.foe_mut(r.part) {
                (f.at, f.ground, f.y) = (p.xz(), 0., p.y - 0.6);
            }
            // Mirar em pedra que voa já é difícil: passar perto basta.
            let struck = w
                .casts
                .iter()
                .any(|f| f.at.distance(p.xz()) < 1.5 && (f.y - p.y).abs() < 1.8);
            if struck {
                if let Some(f) = w.foe_mut(r.part) {
                    f.dead = true;
                }
                w.drop_notice(r.notice);
                w.cue(Cue::Swatted(p));
                c.rock = None;
            } else if k >= 1. {
                let (to, part) = (r.to, r.part);
                if let Some(f) = w.foe_mut(part) {
                    f.dead = true;
                }
                w.explode(to, 1.7, 40., 6., false);
                if to.xz().distance(at) < 1.6 + radius * 0.5 {
                    self.batter(w, c.car, to.xz(), 30.);
                }
                c.rock = None;
            }
        }
        c.spit = (c.spit - dt).max(0.);
        self.chase = Some(c);
        self.trample(w);
        self.wait -= dt;
        if self.open {
            if self.t >= self.hit {
                self.open = false;
                self.spit(w, at, vel, (left, right));
            }
            return;
        }
        if self.wait > 0. || c.weary {
            return;
        }
        // Uma pedra a cada duas cuspidas.
        self.dry += 1;
        if self.dry.is_multiple_of(3) {
            self.wait = 3.2;
            self.hurl(w, at, vel, (left, right));
        } else {
            self.wait = 4.4;
            self.t = 0.;
            self.hit = 0.6 + lead(w);
            self.open = true;
            w.cue(Cue::MouthOpen(self.muzzle()));
        }
    }

    /// Nem todo lugar serve de alvo: onde a pista já aperta, ela não aperta mais.
    fn roomy(w: &World, at: Vec2, (left, right): (f32, f32)) -> bool {
        (-3..=3).all(|k| {
            let z = at.y + k as f32 * CELL;
            let mut x = left + CELL / 2.;
            let mut free = 0;
            while x < right {
                let cell = w.land.cell(Vec2::new(x, z));
                free += i32::from(cell.is_some_and(|c| c.tile == Tile::Floor));
                x += CELL;
            }
            free >= 13
        })
    }

    /// Três brasas caem na pista, à frente do carro, onde ele vai passar.
    fn spit(&mut self, w: &mut World, car: Vec2, vel: Vec2, sides: (f32, f32)) {
        let from = self.muzzle();
        let first = w.rng.swing().signum();
        let mut embers = [None; 3];
        for (k, slot) in embers.iter_mut().enumerate() {
            let left = 1.25 + k as f32 * 0.3;
            let aside = [0., first * 3.4, first * -3.][k];
            let x = (car.x + vel.x * 0.4 + aside).clamp(sides.0 + 1., sides.1 - 1.);
            let at = Vec2::new(x, car.y + vel.y * left);
            if !Self::roomy(w, at, sides) {
                continue;
            }
            let notice = w.notice(Mark::Circle { r: 1.4 }, at, 0., left);
            let to = w.ground(at, 0.2);
            w.cue(Cue::Hurl {
                from,
                to,
                lasts: left,
                hot: true,
            });
            *slot = Some(Ember { at, left, notice });
        }
        let c = self.chase.as_mut().unwrap();
        c.embers = embers;
        c.spit = 0.7;
    }

    fn hurl(&mut self, w: &mut World, car: Vec2, vel: Vec2, sides: (f32, f32)) {
        const LASTS: f32 = 1.7;
        let x = (car.x + vel.x * 0.6).clamp(sides.0 + 1., sides.1 - 1.);
        let at = Vec2::new(x, car.y + vel.y * LASTS);
        if !Self::roomy(w, at, sides) {
            self.wait = 0.6;
            self.dry -= 1;
            return;
        }
        let from = self.muzzle() + Vec3::Y * 1.5;
        let to = w.ground(at, 0.3);
        let part = w.spawn(Kind::Part, from.xz());
        let f = w.foe_mut(part).unwrap();
        (f.limb, f.r, f.tall, f.born) = (Some(Limb::Rock), 0.75, 1.2, 0.);
        let notice = w.notice(Mark::Circle { r: 1.6 }, at, 0., LASTS);
        w.cue(Cue::Hurl {
            from,
            to,
            lasts: LASTS,
            hot: false,
        });
        self.chase.as_mut().unwrap().rock = Some(Rock {
            from,
            to,
            t: 0.,
            lasts: LASTS,
            part,
            notice,
        });
    }

    fn drop_rock(&mut self, w: &mut World) {
        let Some(r) = self.chase.as_mut().and_then(|c| c.rock.take()) else {
            return;
        };
        w.drop_notice(r.notice);
        if let Some(f) = w.foe_mut(r.part) {
            f.dead = true;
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

    /// Nada na pista segura a Caldeira. Barril que ficou para trás estoura nela.
    fn trample(&mut self, w: &mut World) {
        let track = Rect::new(self.at.x - 9., self.at.y - 3., self.at.x + 9., self.at.y);
        for i in w.land.within(w.land.area(track)) {
            if w.land.cells[i].tile == Tile::Cracked {
                w.crumble(i);
            }
        }
        let at = self.at;
        let barrels: Vec<u32> = w
            .foes
            .iter()
            .filter(|f| f.kind == Kind::Barrel && !f.dead)
            .filter(|f| (f.at.y - at.y).abs() < 1.6 && (f.at.x - at.x).abs() < 3.2)
            .map(|f| f.id)
            .collect();
        for id in barrels {
            w.burst_barrel(id);
            self.dent(w, 12.);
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
