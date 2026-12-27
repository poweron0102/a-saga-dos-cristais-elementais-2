//! Vida em volta dos pés: um arco no chão que só aparece quando o número muda, ou
//! quando falta pouco.
use super::{
    Body, Pose, Stage,
    canvas::{Canvas, Ink},
};
use crate::game::{
    prologue::game::Game,
    rules::{Phase, RUDEUS, land::SCALE},
};
use bevy::{platform::collections::HashMap, prelude::*};

#[derive(Default)]
pub struct Rings(HashMap<Body, Ring>);

#[derive(Default)]
struct Ring {
    value: f32,
    until: f32,
    alpha: f32,
    used: bool,
}

/// Um arco pedido neste quadro.
struct Ask {
    who: Body,
    at: Vec3,
    r: f32,
    wide: f32,
    value: f32,
    tone: u32,
    /// Segundos na tela depois de mudar.
    lasts: f32,
    always: bool,
    hidden: bool,
}

fn tone(k: f32, metal: bool) -> u32 {
    match k {
        _ if k > 0.6 && metal => 0x7af0c0,
        _ if k > 0.6 => 0x7ddc6a,
        _ if k > 0.33 => 0xffc64a,
        _ => 0xff5a45,
    }
}

impl Rings {
    pub fn draw(&mut self, c: &mut Canvas, stage: &Stage, g: &Game, now: f32, dt: f32) {
        let w = &g.world;
        let see = stage.sees();
        let mut all = vec![];
        for (i, h) in w.heroes.iter().enumerate() {
            let pose = Pose {
                at: h.pos(),
                angle: 0.,
            };
            let at = stage.seen(Body::Hero(i), pose).0;
            let value = h.hp / h.max;
            let down = h.down > 0.;
            all.push(Ask {
                who: Body::Hero(i),
                at: Vec3::new(at.x, h.ground * SCALE + 0.075, at.z),
                r: 0.78,
                wide: 0.15,
                value: if down { 1. - h.down / 6. } else { value },
                tone: if down { 0xfff2d8 } else { tone(value, false) },
                lasts: 2.5,
                always: down || value < 0.35 || see,
                hidden: h.ride.is_some() || h.sinking > 0.,
            });
        }
        let me = &w.heroes[RUDEUS];
        for m in w.machines.iter().filter(|m| m.phase == Phase::Live) {
            let pose = Pose {
                at: m.pos(),
                angle: m.angle,
            };
            let at = stage.seen(Body::Machine(m.id), pose).0;
            let value = m.health();
            let panic = m.panic > 0.;
            let near = me.ride.is_none() && m.at.distance(me.at) - m.radius < 1.8;
            all.push(Ask {
                who: Body::Machine(m.id),
                at: Vec3::new(at.x, m.ground * SCALE + 0.08, at.z),
                r: m.radius * SCALE + 0.42,
                wide: if panic { 0.24 } else { 0.17 },
                value: if panic { m.panic / 2.4 } else { value },
                tone: if panic { 0xff4a2a } else { tone(value, true) },
                lasts: 3.,
                always: panic || see || value < 0.85 && near,
                hidden: w.fleeing && !panic,
            });
        }
        for ask in all {
            let fresh = !self.0.contains_key(&ask.who);
            let ring = self.0.entry(ask.who).or_default();
            if !fresh && (ring.value - ask.value).abs() > 0.004 {
                ring.until = now + ask.lasts;
            }
            ring.value = ask.value;
            ring.used = true;
            let on = !ask.hidden && !g.scene && (ask.always || ring.until > now);
            let rate = if on { 24. } else { 4. };
            ring.alpha += (f32::from(on) - ring.alpha) * (1. - (-rate * dt).exp());
            if ask.hidden || ring.alpha < 0.02 {
                continue;
            }
            let a = ring.alpha;
            let (r, wide) = (ask.r, ask.wide);
            c.arc(ask.at, [r, r + wide], 1., Ink::flat(0x070f1e), a * 0.62);
            let lift = Vec3::Y * 0.02;
            let inner = [r + 0.03, r + wide - 0.03];
            c.arc(ask.at + lift, inner, ask.value, Ink::lit(ask.tone, 0.9), a);
        }
        self.0.retain(|_, r| std::mem::take(&mut r.used));
    }
}
