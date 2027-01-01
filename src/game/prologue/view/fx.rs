//! Partículas do prólogo. Cada elemento tem a sua cara, e tudo o que acontece nas
//! regras vira efeito e som aqui. O fogo e o vapor da Caldeira usam as mesmas
//! partículas das magias.
use super::canvas::{Canvas, Ink};
use crate::game::rules::{Rng, spell::Effect};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    /// Caco de caixa.
    Chip,
    /// Lasca comprida que segue a velocidade.
    Dash,
    /// Chama: cristal que nasce claro, fica laranja e some em vermelho.
    Flame,
    /// Lasca de gelo ou cristal.
    Gem,
    /// Fumaça, vapor e poeira. Cresce e se desfaz.
    Puff,
    /// Brilho redondo.
    Glow,
    /// Folha que gira.
    Leaf,
}

#[derive(Clone, Copy)]
pub struct Bit {
    pub look: Look,
    pub at: Vec3,
    pub vel: Vec3,
    pub pull: f32,
    /// Freio do ar.
    pub drag: f32,
    pub age: f32,
    pub life: f32,
    pub size: f32,
    /// Tamanho no fim da vida, em relação ao começo.
    pub grow: f32,
    pub ink: Ink,
    pub fade: Ink,
    pub alpha: f32,
    pub spin: f32,
    /// Altura em que para de cair.
    pub floor: f32,
}

impl Bit {
    pub fn new(look: Look, at: Vec3, vel: Vec3, size: f32, life: f32, ink: Ink) -> Self {
        Self {
            look,
            at,
            vel,
            pull: 0.,
            drag: 0.,
            age: 0.,
            life,
            size,
            grow: 0.2,
            ink,
            fade: ink,
            alpha: 0.,
            spin: 0.,
            floor: f32::NEG_INFINITY,
        }
    }
    pub fn falls(mut self, pull: f32, floor: f32) -> Self {
        (self.pull, self.floor) = (pull, floor);
        self
    }
    pub fn slows(mut self, drag: f32) -> Self {
        self.drag = drag;
        self
    }
    pub fn grows(mut self, k: f32) -> Self {
        self.grow = k;
        self
    }
    pub fn fades(mut self, to: Ink) -> Self {
        self.fade = to;
        self
    }
    pub fn clear(mut self, alpha: f32) -> Self {
        self.alpha = alpha;
        self
    }
    pub fn spins(mut self, k: f32) -> Self {
        self.spin = k;
        self
    }
}

/// Anel que se abre.
#[derive(Clone, Copy)]
struct Ripple {
    at: Vec3,
    age: f32,
    life: f32,
    reach: f32,
    wide: f32,
    ink: Ink,
    alpha: f32,
}

/// Risco que fica um instante: raio, corte, elo.
#[derive(Clone, Copy)]
struct Slash {
    a: Vec3,
    b: Vec3,
    age: f32,
    life: f32,
    wide: f32,
    ink: Ink,
    /// Quanto cada ponta cobre.
    veil: [f32; 2],
}

/// Luz dinâmica pedida neste quadro.
#[derive(Clone, Copy)]
pub struct Blaze {
    pub at: Vec3,
    pub color: u32,
    pub power: f32,
    left: f32,
    life: f32,
}

#[derive(Resource)]
pub struct Swarm {
    bits: Vec<Bit>,
    ripples: Vec<Ripple>,
    slashes: Vec<Slash>,
    pub blazes: Vec<Blaze>,
    pub rng: Rng,
    /// De 0 a 1, vem das opções.
    pub amount: f32,
}

impl Default for Swarm {
    fn default() -> Self {
        Self {
            bits: vec![],
            ripples: vec![],
            slashes: vec![],
            blazes: vec![],
            rng: Rng::new(0x51a7_33cd),
            amount: 1.,
        }
    }
}

/// Cores de cada elemento: miolo, corpo e fim.
pub fn hues(e: Effect) -> [Ink; 3] {
    let lit = |a, b, c| [Ink::lit(a, 1.7), Ink::lit(b, 1.3), Ink::lit(c, 0.7)];
    match e {
        Effect::Fire | Effect::Magma => [
            Ink::lit(0xffb23a, 1.7),
            Ink::lit(0xff7a1e, 1.3),
            Ink::lit(0xd02c14, 0.7),
        ],
        Effect::Water => lit(0xe4fbff, 0x58c8ff, 0x2a7ad8),
        Effect::Earth => [
            Ink::flat(0xd8a868),
            Ink::flat(0xb07c48),
            Ink::flat(0x7a5434),
        ],
        Effect::Air => lit(0xffffff, 0xc4fff0, 0x7be0cc),
        Effect::Ice => lit(0xffffff, 0xa8ecff, 0x5cb4f0),
        Effect::Steam => [
            Ink::lit(0xffffff, 0.5),
            Ink::lit(0xe4f2ff, 0.3),
            Ink::lit(0xb8d4ea, 0.12),
        ],
        Effect::Roots => [
            Ink::lit(0xd8ff8a, 0.8),
            Ink::flat(0x7fb84a),
            Ink::flat(0x5a7a34),
        ],
        Effect::Shards => lit(0xffffff, 0xd8c4ff, 0x9a7ae0),
        Effect::Blast => [
            Ink::lit(0xffd070, 2.),
            Ink::lit(0xff8a2a, 1.5),
            Ink::lit(0xe03c1a, 0.8),
        ],
        Effect::Arcane => lit(0xffffff, 0xff9ad0, 0xc05ae0),
    }
}
/// Cor de luz de cada elemento.
pub fn glow_of(e: Effect) -> u32 {
    e.color()
}

fn any(rng: &mut Rng) -> Vec3 {
    Vec3::new(rng.swing(), rng.swing(), rng.swing())
}

impl Swarm {
    pub fn clear(&mut self) {
        self.bits.clear();
        self.ripples.clear();
        self.slashes.clear();
        self.blazes.clear();
    }
    /// Quantos soltar, já com a opção de partículas. O resto da conta vira sorte,
    /// para jorro contínuo não depender do ritmo do quadro.
    pub fn count(&mut self, n: f32) -> usize {
        let n = n * self.amount;
        n as usize + usize::from(self.rng.next() < n.fract())
    }
    pub fn add(&mut self, bit: Bit) {
        if self.bits.len() < 1400 {
            self.bits.push(bit);
        }
    }
    pub fn ripple(&mut self, at: Vec3, reach: f32, life: f32, wide: f32, ink: Ink, alpha: f32) {
        self.ripples.push(Ripple {
            at,
            age: 0.,
            life,
            reach,
            wide,
            ink,
            alpha,
        });
    }
    pub fn slash(&mut self, a: Vec3, b: Vec3, wide: f32, life: f32, ink: Ink) {
        self.streak([a, b], wide, life, ink, [0.2, 0.9]);
    }
    /// Risco com as pontas escolhidas, para emendar vários num rastro só.
    pub fn streak(&mut self, [a, b]: [Vec3; 2], wide: f32, life: f32, ink: Ink, veil: [f32; 2]) {
        self.slashes.push(Slash {
            a,
            b,
            age: 0.,
            life,
            wide,
            ink,
            veil,
        });
    }
    pub fn blaze(&mut self, at: Vec3, color: u32, power: f32, life: f32) {
        self.blazes.push(Blaze {
            at,
            color,
            power,
            left: life,
            life,
        });
    }

    pub fn step(&mut self, dt: f32) {
        self.bits.retain_mut(|b| {
            b.age += dt;
            b.vel.y -= b.pull * dt;
            b.vel *= (-b.drag * dt).exp();
            b.at += b.vel * dt;
            if b.at.y < b.floor {
                b.at.y = b.floor;
                b.vel *= Vec3::new(0.5, -0.32, 0.5);
            }
            b.age < b.life
        });
        self.ripples.retain_mut(|r| {
            r.age += dt;
            r.age < r.life
        });
        self.slashes.retain_mut(|r| {
            r.age += dt;
            r.age < r.life
        });
        self.blazes.retain_mut(|b| {
            b.left -= dt;
            b.left > 0.
        });
    }

    pub fn draw(&self, c: &mut Canvas) {
        for b in &self.bits {
            let k = b.age / b.life;
            let size = b.size * (1. + (b.grow - 1.) * k);
            if size < 0.01 {
                continue;
            }
            let ink = b.ink.blend(b.fade, k);
            let turn = Quat::from_euler(
                EulerRot::YXZ,
                b.spin * b.age + b.size * 90.,
                b.spin * b.age * 0.7,
                0.,
            );
            // Aparece rápido e some devagar.
            let veil = b.alpha * (k * 7.).min(1.) * (1. - k).min(0.5) * 2.;
            match b.look {
                Look::Chip => c.cube(b.at, Vec3::splat(size), turn, ink, 0.),
                Look::Leaf => c.cube(b.at, Vec3::new(size, size * 0.2, size * 0.8), turn, ink, 0.),
                Look::Dash => {
                    let dir = b.vel.normalize_or(Vec3::Y);
                    let long = size * (1.5 + b.vel.length() * 0.09);
                    let turn = Quat::from_rotation_arc(Vec3::Z, dir);
                    c.cube(b.at, Vec3::new(size, size, long), turn, ink, 0.);
                }
                Look::Flame => {
                    let tall = Vec3::new(size, size * 1.5, size);
                    c.gem(b.at, tall, turn, ink, 0.);
                }
                Look::Gem => c.gem(b.at, Vec3::new(size, size * 1.8, size), turn, ink, 0.),
                Look::Puff => c.puff(b.at, size, ink, veil),
                Look::Glow => c.puff(b.at, size, ink, b.alpha * (1. - k)),
            }
        }
        for r in &self.ripples {
            let k = r.age / r.life;
            let open = 1. - (1. - k) * (1. - k);
            let outer = r.reach * open;
            c.ring(
                r.at,
                (outer - r.wide).max(0.),
                outer,
                r.ink,
                r.alpha * (1. - k),
            );
        }
        for s in &self.slashes {
            let k = 1. - s.age / s.life;
            c.streak(s.a, s.b, s.wide * k, s.ink, s.veil.map(|v| v * k));
        }
        for b in &self.blazes {
            let k = b.left / b.life;
            c.puff(
                b.at,
                b.power * 1.6 * (0.6 + 0.4 * k),
                Ink::lit(b.color, 1.6),
                0.3 * k,
            );
        }
    }

    // ---------- receitas ----------
    /// Estouro de um elemento num ponto. `force` 1 é um dardo.
    pub fn burst(&mut self, at: Vec3, e: Effect, force: f32) {
        let [core, body, end] = hues(e);
        let n = self.count(10. * force);
        self.blaze(at, glow_of(e), 1.1 * force.sqrt(), 0.2);
        for _ in 0..n {
            let way = any(&mut self.rng);
            let up = Vec3::Y * 1.6;
            let speed = 2.4 + self.rng.next() * 3.;
            let vel = (way * speed + up) * force.sqrt();
            let size = 0.13 + self.rng.next() * 0.14;
            let spin = self.rng.swing() * 14.;
            let bit = match e {
                Effect::Fire | Effect::Magma | Effect::Blast => {
                    Bit::new(Look::Flame, at, vel, size * 1.9, 0.42, core)
                        .slows(3.4)
                        .fades(end)
                        .grows(0.3)
                }
                Effect::Water => Bit::new(Look::Dash, at, vel * 1.1, size * 0.7, 0.55, body)
                    .falls(14., at.y - 1.)
                    .fades(end),
                Effect::Ice | Effect::Shards => Bit::new(Look::Gem, at, vel, size * 1.1, 0.6, body)
                    .falls(11., at.y - 0.9)
                    .fades(end)
                    .spins(spin),
                Effect::Earth => Bit::new(Look::Chip, at, vel, size * 1.2, 0.7, body)
                    .falls(15., at.y - 0.9)
                    .fades(end)
                    .spins(spin),
                Effect::Roots => Bit::new(Look::Leaf, at, vel, size * 1.5, 0.8, body)
                    .falls(5., at.y - 0.9)
                    .slows(1.6)
                    .fades(end)
                    .spins(spin),
                Effect::Air => Bit::new(Look::Dash, at, vel * 1.6, size * 0.5, 0.35, core)
                    .slows(2.)
                    .fades(end),
                Effect::Steam => Bit::new(Look::Puff, at, vel * 0.5, size * 5., 0.8, core)
                    .slows(2.4)
                    .fades(end)
                    .grows(2.4)
                    .clear(0.4),
                _ => Bit::new(Look::Gem, at, vel, size, 0.45, core)
                    .slows(2.6)
                    .fades(end)
                    .spins(spin),
            };
            self.add(bit);
        }
        if matches!(e, Effect::Fire | Effect::Magma | Effect::Blast) {
            self.smoke(at, 3. * force, 0.7);
        }
        if e == Effect::Ice {
            self.steam(at, 3. * force, 0.8);
        }
    }

    pub fn smoke(&mut self, at: Vec3, n: f32, size: f32) {
        for _ in 0..self.count(n) {
            let way = any(&mut self.rng) * 0.8 + Vec3::Y * (1. + self.rng.next());
            let life = 0.9 + self.rng.next() * 0.7;
            self.add(
                Bit::new(Look::Puff, at, way, size, life, Ink::flat(0x5a4c50))
                    .slows(1.1)
                    .fades(Ink::flat(0x2c2630))
                    .grows(2.4)
                    .clear(0.3),
            );
        }
    }
    pub fn steam(&mut self, at: Vec3, n: f32, size: f32) {
        let [core, _, end] = hues(Effect::Steam);
        for _ in 0..self.count(n) {
            let way = any(&mut self.rng) + Vec3::Y * (1. + self.rng.next());
            let life = 0.8 + self.rng.next() * 0.8;
            self.add(
                Bit::new(Look::Puff, at, way, size, life, core)
                    .slows(1.6)
                    .fades(end)
                    .grows(2.6)
                    .clear(0.32),
            );
        }
    }
    pub fn dust(&mut self, at: Vec3, n: f32, spread: f32, c: u32) {
        for _ in 0..self.count(n) {
            let way = any(&mut self.rng) * Vec3::new(1., 0.2, 1.);
            let life = 0.6 + self.rng.next() * 0.6;
            self.add(
                Bit::new(
                    Look::Puff,
                    at + way * spread * 0.3 + Vec3::Y * 0.15,
                    way * spread * 2.2 + Vec3::Y * 0.7,
                    0.45,
                    life,
                    Ink::flat(c),
                )
                .slows(3.)
                .grows(2.8)
                .clear(0.34),
            );
        }
    }
    /// Cacos de uma cor, para o que quebra.
    pub fn chips(&mut self, at: Vec3, n: f32, c: u32, force: f32, floor: f32) {
        for _ in 0..self.count(n) {
            let way = any(&mut self.rng) + Vec3::Y * 0.9;
            let speed = force * (0.5 + self.rng.next());
            let size = 0.1 + self.rng.next() * 0.16;
            let spin = self.rng.swing() * 16.;
            self.add(
                Bit::new(Look::Chip, at, way * speed, size, 0.8, Ink::flat(c))
                    .falls(17., floor)
                    .grows(0.6)
                    .spins(spin),
            );
        }
    }
    pub fn sparks(&mut self, at: Vec3, n: f32, c: u32) {
        for _ in 0..self.count(n) {
            let way = any(&mut self.rng) + Vec3::Y * 0.6;
            let speed = 4. + self.rng.next() * 4.;
            self.add(
                Bit::new(Look::Dash, at, way * speed, 0.06, 0.32, Ink::lit(c, 2.6))
                    .falls(12., at.y - 1.2)
                    .fades(Ink::lit(0xff5a1e, 0.8)),
            );
        }
        self.blaze(at, c, 0.5, 0.1);
    }
    /// Água jogada para cima, com anéis na superfície.
    pub fn splash(&mut self, at: Vec3, force: f32) {
        let [core, body, end] = hues(Effect::Water);
        for _ in 0..self.count(16. * force) {
            let mut way = any(&mut self.rng) * 1.5;
            way.y = 3. + self.rng.next() * 3.;
            let size = 0.08 + self.rng.next() * 0.08;
            self.add(
                Bit::new(Look::Dash, at, way * force.sqrt(), size, 0.8, core)
                    .falls(12., at.y - 0.05)
                    .fades(end),
            );
        }
        for k in 0..3 {
            self.ripple(
                at + Vec3::Y * (0.03 + k as f32 * 0.004),
                (0.9 + k as f32 * 0.6) * force.sqrt(),
                0.7 + k as f32 * 0.25,
                0.16,
                body,
                0.5,
            );
        }
        for _ in 0..self.count(4. * force) {
            let way = any(&mut self.rng) * 0.7 + Vec3::Y * 1.3;
            self.add(
                Bit::new(Look::Puff, at, way, 0.5 * force.sqrt(), 0.6, core)
                    .slows(1.5)
                    .grows(2.2)
                    .clear(0.28),
            );
        }
    }

    /// Explosão: clarão, chamas, cacos, fumaça e um anel no chão.
    pub fn boom(&mut self, at: Vec3, r: f32, e: Option<Effect>) {
        let e = e.unwrap_or(Effect::Blast);
        self.burst(at, e, 1.6 * r);
        self.smoke(at, 5. * r, 1.1 * r.sqrt());
        self.sparks(at, 8. * r, 0xffc050);
        self.blaze(at, glow_of(e), 2.6 * r.sqrt(), 0.35);
        self.ripple(
            at - Vec3::Y * 0.4,
            r * 1.7,
            0.4,
            0.7,
            Ink::lit(glow_of(e), 1.2),
            0.5,
        );
    }

    /// Fogo que sai da barriga: labareda larga e curta, com brasas e fumaça preta.
    pub fn fire_jet(&mut self, from: Vec3, dir: Vec3, reach: f32, half: f32, dt: f32) {
        let [core, body, end] = hues(Effect::Fire);
        let side = Vec3::Y.cross(dir).normalize_or(Vec3::X);
        for _ in 0..self.count(260. * dt) {
            let a = self.rng.swing() * half;
            let up = self.rng.swing() * 0.1 + 0.02;
            let way = (dir * a.cos() + side * a.sin() + Vec3::Y * up).normalize();
            // Vive o tempo de chegar na ponta do cone, e não mais do que isso.
            let life = 0.32 + self.rng.next() * 0.14;
            let speed = reach / life * (0.55 + 0.45 * self.rng.next());
            let size = 0.5 + self.rng.next() * 0.45;
            let spin = self.rng.swing() * 9.;
            let start = from + any(&mut self.rng) * 0.35;
            self.add(
                Bit::new(Look::Flame, start, way * speed, size, life, core)
                    .slows(1.2)
                    .fades(end)
                    .grows(1.9)
                    .spins(spin),
            );
        }
        for _ in 0..self.count(60. * dt) {
            let a = self.rng.swing() * half;
            let way = dir * a.cos() + side * a.sin();
            let far = reach * (0.3 + 0.7 * self.rng.next());
            self.add(
                Bit::new(
                    Look::Glow,
                    from + way * far * 0.5,
                    way * reach * 1.4,
                    2.2,
                    0.24,
                    body,
                )
                .grows(1.6)
                .fades(end)
                .clear(0.3),
            );
        }
        for _ in 0..self.count(40. * dt) {
            let a = self.rng.swing() * half;
            let way = dir * a.cos() + side * a.sin();
            let at = from + way * reach * (0.6 + 0.4 * self.rng.next());
            self.add(
                Bit::new(Look::Dash, at, way * 3. + Vec3::Y * 3., 0.07, 0.8, core)
                    .falls(4., from.y - 1.7)
                    .slows(1.)
                    .fades(end),
            );
            self.smoke(at, 0.5, 0.9);
        }
        self.blaze(from + dir * reach * 0.4, 0xff8a34, 3.4, 0.05);
    }

    /// Sopro de magia: um cone que se enche do elemento, da mão até a ponta.
    pub fn breath(&mut self, from: Vec3, dir: Vec3, reach: f32, half: f32, e: Effect, dt: f32) {
        let [core, body, end] = hues(e);
        let side = Vec3::Y.cross(dir).normalize_or(Vec3::X);
        for _ in 0..self.count(230. * dt) {
            let a = self.rng.swing() * half;
            let up = self.rng.swing() * 0.09;
            let way = (dir * a.cos() + side * a.sin() + Vec3::Y * up).normalize();
            let life = 0.32 + self.rng.next() * 0.12;
            let speed = reach / life * (0.6 + 0.4 * self.rng.next());
            let spin = self.rng.swing() * 10.;
            let vel = way * speed;
            let bit = match e {
                Effect::Fire | Effect::Magma | Effect::Blast => {
                    Bit::new(Look::Flame, from, vel, 0.34, life, core).grows(1.9)
                }
                Effect::Water => Bit::new(Look::Dash, from, vel, 0.1, life, core)
                    .falls(6., from.y - 1.4)
                    .grows(1.),
                Effect::Ice => Bit::new(Look::Gem, from, vel, 0.16, life, core)
                    .spins(spin)
                    .grows(1.4),
                Effect::Earth | Effect::Shards => Bit::new(Look::Chip, from, vel, 0.16, life, body)
                    .falls(6., from.y - 1.4)
                    .spins(spin)
                    .grows(1.1),
                Effect::Roots => Bit::new(Look::Leaf, from, vel, 0.24, life, body)
                    .spins(spin)
                    .grows(1.2),
                Effect::Steam => Bit::new(Look::Puff, from, vel, 0.4, life * 1.5, core)
                    .slows(1.4)
                    .grows(3.4)
                    .clear(0.34),
                Effect::Air => Bit::new(Look::Dash, from, vel * 1.1, 0.06, life, core).grows(1.),
                Effect::Arcane => Bit::new(Look::Gem, from, vel, 0.16, life, core).spins(spin),
            };
            self.add(bit.fades(end));
        }
        // Um véu por dentro dá corpo ao cone sem encher de peças.
        for _ in 0..self.count(40. * dt) {
            let a = self.rng.swing() * half * 0.8;
            let way = dir * a.cos() + side * a.sin();
            self.add(
                Bit::new(
                    Look::Glow,
                    from + way * 0.5,
                    way * reach * 2.4,
                    0.8,
                    0.36,
                    body,
                )
                .grows(3.)
                .fades(end)
                .clear(0.2),
            );
        }
        self.blaze(from + dir * reach * 0.45, glow_of(e), 1.8, 0.05);
    }

    /// Vapor da água que ela bebeu: um jato fino, comprido e branco, que abre no
    /// fim, com gotas que caem e molham o caminho.
    pub fn steam_jet(&mut self, from: Vec3, dir: Vec3, reach: f32, wide: f32, dt: f32) {
        let [core, body, end] = hues(Effect::Steam);
        let side = Vec3::Y.cross(dir).normalize_or(Vec3::X);
        for _ in 0..self.count(210. * dt) {
            let life = 0.5 + self.rng.next() * 0.16;
            let speed = reach / life * (0.7 + 0.45 * self.rng.next());
            let lean = side * self.rng.swing() * wide * 0.5 / life;
            let way = dir * speed + lean + Vec3::Y * self.rng.swing() * 0.7;
            let start = from + any(&mut self.rng) * 0.25;
            let size = 0.7 + self.rng.next() * 0.3;
            self.add(
                Bit::new(Look::Puff, start, way, size, life, core)
                    .fades(end)
                    .grows(3.4)
                    .clear(0.42),
            );
        }
        // Miolo do jato: riscos claros que dão a pressa.
        for _ in 0..self.count(90. * dt) {
            let spread = side * self.rng.swing() * wide * 0.3 + Vec3::Y * self.rng.swing() * 0.3;
            let start = from + spread * 0.4;
            let goal = from + dir * reach * (0.5 + 0.5 * self.rng.next()) + spread;
            let life = 0.2;
            self.add(
                Bit::new(
                    Look::Dash,
                    start,
                    (goal - start) / life,
                    0.11,
                    life,
                    Ink::lit(0xf4fcff, 1.2),
                )
                .fades(body)
                .grows(0.5),
            );
        }
        // Água que não virou vapor.
        let [_, drop, deep] = hues(Effect::Water);
        for _ in 0..self.count(46. * dt) {
            let along = reach * self.rng.next();
            let at = from + dir * along + side * self.rng.swing() * wide * 0.5;
            let way = dir * 5. + Vec3::Y * (1. + self.rng.next() * 1.5);
            self.add(
                Bit::new(Look::Dash, at, way, 0.07, 0.6, drop)
                    .falls(13., from.y - 1.75)
                    .fades(deep),
            );
        }
        self.blaze(from, 0xbfe8ff, 1.8, 0.05);
    }
}
