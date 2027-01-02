//! Quem o jogador não controla: segue, luta, conserta, sobe no carro, sai da marca
//! vermelha e atende aos pedidos de magia.
use super::game::{Game, Notice};
use crate::game::rules::{
    MINE, Phase, RUDEUS, Who, facing,
    land::{EYE, STEP},
    parts::Part,
    spell::{Effect, Form},
};
use bevy::prelude::*;

/// Magia que o Rudeus pediu à Mine.
#[derive(Clone, Copy, Debug)]
pub struct Ask {
    pub slot: usize,
    pub aim: Vec3,
    pub on: Option<Who>,
    left: f32,
    reach: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Mind {
    pub request: Option<Ask>,
    /// Do lado de lá desta linha, o Rudeus vai sozinho até o ponto.
    pub errand: Option<(f32, Vec2)>,
    path: Vec<Vec2>,
    replan: f32,
    auto: f32,
    apart: f32,
}

/// De quão perto cada forma precisa sair.
fn reach(form: Form, radius: Option<f32>) -> f32 {
    match (form, radius) {
        (Form::Wave, Some(r)) => 1.3 + r,
        (Form::Wave, None) => 1.7,
        (Form::Breath, Some(_)) => 3.3,
        (Form::Breath, None) => 3.6,
        (_, Some(_)) => 7.,
        _ => 8.,
    }
}

impl Game {
    pub(super) fn ask(&mut self, slot: usize, aim: Vec3, on: Option<Who>, own: bool) {
        let Some(first) = self.spells[slot].first().cloned() else {
            return;
        };
        let at = self.world.heroes[RUDEUS].at;
        let target = if own {
            self.world.heroes[RUDEUS].ride.or_else(|| {
                self.world
                    .machines
                    .iter()
                    .filter(|m| m.phase == Phase::Live)
                    .min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)))
                    .map(|m| m.id)
            })
        } else {
            match on {
                Some(Who::Machine(id) | Who::Piece(id, _)) => Some(id),
                _ => None,
            }
        };
        if own && target.is_none() {
            return self.tell(Notice::Says("aviso.sem_maquina"));
        }
        let car = target.and_then(|id| self.world.machine(id));
        let far = match car {
            Some(m) if m.holds(Part::Reliquary) => 99.,
            car => reach(first.form, car.map(|m| m.radius)),
        };
        self.mind.request = Some(Ask {
            slot,
            aim,
            on: target.map(Who::Machine).or(on),
            left: if target.is_some() { 4. } else { 3. },
            reach: far,
        });
    }

    /// Passo do parceiro.
    pub(super) fn think(&mut self, dt: f32) {
        if self.coop || self.world.fleeing || self.scene {
            return;
        }
        let i = 1 - self.who;
        let w = &mut self.world;
        w.heroes[i].walk = Vec2::ZERO;
        w.heroes[i].guard = false;
        let me = w.heroes[i].clone();
        if !me.able() {
            return;
        }
        let near = w
            .foes
            .iter()
            .filter(|f| f.fights() && f.born <= 0.)
            .map(|f| (f.at.distance(me.at), f.id))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let near = near.map(|(d, id)| (d, self.world.foe(id).unwrap().clone()));
        if me.ride.is_none() && self.leave_mark(i) {
            return;
        }
        if i == MINE {
            if self.mind.request.is_some() && me.ride.is_none() && self.attend(dt) {
                return;
            }
            self.mind.auto -= dt;
            if self.mind.auto <= 0.
                && self.mind.request.is_none()
                && let Some((d, f)) = &near
                && *d < 7.5
                && self.world.mana > 50.
            {
                self.shoot_alone(f.id, f.at, f.chest());
            }
        }
        let lead = self.world.heroes[1 - i].clone();
        if let Some(id) = me.ride {
            if i == MINE && lead.ride != Some(id) {
                self.world.dismount(MINE);
            }
            return;
        }
        // O carro com lugar vago chama: cada um sobe no banco que é seu.
        if let Some(id) = lead.ride
            && let Some(m) = self.world.machine(id)
            && m.phase == Phase::Live
            && m.seat(i).is_some()
        {
            let (at, r, y) = (m.at, m.radius, m.ground);
            if at.distance(me.at) < r + 1.1 {
                self.world.mount(i, id);
                return;
            }
            return self.go(i, at, y, 0.4, dt);
        }
        if i == RUDEUS
            && let Some((line, goal)) = self.mind.errand
            && me.at.y < line
        {
            return self.go(i, goal, me.ground, 0.15, dt);
        }
        let boss = lead.ride.and_then(|id| self.world.machine(id));
        let (mut to, mut y, mut stop) = match boss {
            Some(m) => (m.at, m.ground, 4.2),
            None => (lead.at, lead.ground, 2.1),
        };
        let lead_at = to;
        if i == MINE {
            // Inimigo colado: abre distância.
            if let Some((d, f)) = &near
                && *d < 2.3
                && self.mind.request.is_none()
            {
                let away = (me.at - f.at) / d.max(0.01);
                let land = &self.world.land;
                if land.straight(me.at, me.ground, me.at + away * 0.9, STEP, false) {
                    self.world.heroes[i].walk = away;
                    return;
                }
            }
            if let Some(r) = self.mind.request {
                (to, y, stop) = (r.aim.xz(), r.aim.y, 0.6);
            }
            // Dois no mesmo lugar: ela dá um passo para trás dele.
            let land = &self.world.land;
            let back = me.at - lead.dir * 0.8;
            if me.at.distance(lead.at) < 0.8
                && lead.ride.is_none()
                && land.straight(me.at, me.ground, back, STEP, false)
            {
                self.world.heroes[i].walk = -lead.dir;
                return;
            }
        } else {
            let far = near.as_ref().is_none_or(|(d, _)| *d > 3.2);
            if far && self.repair(i) {
                return;
            }
            if let Some((d, f)) = &near
                && f.at.distance(lead_at) < 6.5
            {
                self.world.heroes[i].dir = (f.at - me.at) / d.max(0.01);
                if *d < 1.25 + f.r && (f.feet() - me.feet()).abs() < 1.2 {
                    return self.world.hammer(i);
                }
                (to, y, stop) = (f.at, f.ground, 1.);
            }
        }
        self.go(i, to, y, stop, dt);
        let h = &mut self.world.heroes[i];
        if near.is_none_or(|(d, _)| d > 6.) && h.walk != Vec2::ZERO {
            h.dir = h.walk;
        }
        self.catch_up(i, lead_at, lead.ground, dt);
    }

    /// Separados de verdade por muito tempo: o parceiro dá um jeito e aparece.
    fn catch_up(&mut self, i: usize, lead: Vec2, y: f32, dt: f32) {
        let l = &self.world.heroes[1 - i];
        let me = self.world.heroes[i].at;
        let blocked = me.distance(lead) > 6.
            && !l.airborne
            && l.sinking <= 0.
            && !self.mind.path.iter().any(|p| p.distance(lead) < 3.);
        self.mind.apart = if blocked { self.mind.apart + dt } else { 0. };
        if self.mind.apart < 7. {
            return;
        }
        self.mind.apart = 0.;
        self.appear(i, lead, y);
    }

    /// Este aparece ao lado do outro.
    pub(super) fn beside_of(&mut self, i: usize, other: usize) {
        let h = &self.world.heroes[other];
        self.appear(i, h.at, h.ground);
    }
    fn appear(&mut self, i: usize, lead: Vec2, y: f32) {
        let land = &self.world.land;
        let spot = land.nearest(lead, |k, d| {
            let level = (land.cells[k].top - y).abs() < STEP;
            (land.firm(k) && !land.solid(k) && level && d > 1.).then_some(d)
        });
        if let Some(k) = spot {
            let (at, top) = (land.spot(k), land.cells[k].top);
            self.world.heroes[i].place(at, top);
            let p = self.world.heroes[i].pos();
            self.world.cue(crate::game::rules::Cue::Back(p));
        }
    }

    fn go(&mut self, i: usize, to: Vec2, y: f32, stop: f32, dt: f32) {
        let h = &self.world.heroes[i];
        let (at, ground) = (h.at, h.ground);
        if at.distance(to) < stop && (ground - y).abs() < STEP * 2. {
            self.mind.path.clear();
            // Parado, o próximo destino ganha caminho na hora. Sem isso a Mine soltava
            // o vento de onde estava, em vez de ir para trás do Rudeus.
            self.mind.replan = 0.;
            return;
        }
        self.mind.replan -= dt;
        if self.mind.replan <= 0. {
            self.mind.replan = 0.3;
            self.mind.path = self.world.way(i, to, y);
            // O alvo pode estar no rio ou do outro lado dele, e o caminho até lá dá a
            // volta no mapa. De perto de quem pediu ela lança do mesmo jeito.
            let lead = &self.world.heroes[1 - i];
            let aimed = self.mind.request.is_some_and(|r| r.aim.xz() == to);
            if aimed && lead.at.distance(to) < 7. {
                let beside = self.world.way(i, lead.at, lead.ground);
                if beside.len() < self.mind.path.len() {
                    self.mind.path = beside;
                }
            }
        }
        while self.mind.path.first().is_some_and(|p| p.distance(at) < 0.3) {
            self.mind.path.remove(0);
        }
        let Some(p) = self.mind.path.first() else {
            return;
        };
        let way = (*p - at).normalize_or_zero();
        let h = &mut self.world.heroes[i];
        h.walk = way;
        if i == RUDEUS {
            h.dir = way;
        }
    }

    /// Por onde sair da marca vermelha, com um instante de atraso.
    pub(super) fn way_out(&self, i: usize) -> Option<Vec2> {
        let w = &self.world;
        let (at, y) = (w.heroes[i].at, w.heroes[i].ground);
        let caught =
            |p: Vec2, slack: f32| w.notices.iter().any(|n| n.t >= 0.3 && n.holds(p, slack));
        if !caught(at, 0.4) {
            return None;
        }
        [1.5, 3., 4.5]
            .into_iter()
            .flat_map(|r| (0..16).map(move |k| (r, Vec2::from_angle(k as f32 * 0.393))))
            .find(|(r, way)| {
                let to = at + *way * *r;
                !caught(to, 0.6) && w.land.straight(at, y, to, STEP, false)
            })
            .map(|(_, way)| way)
    }

    fn leave_mark(&mut self, i: usize) -> bool {
        let out = self.way_out(i);
        if let Some(way) = out {
            self.world.heroes[i].walk = way;
        }
        out.is_some()
    }

    /// Chega na distância certa e lança o que foi pedido.
    fn attend(&mut self, dt: f32) -> bool {
        let mut r = self.mind.request.unwrap();
        if let Some(Who::Machine(id)) = r.on {
            let Some(m) = self.world.machine(id) else {
                self.mind.request = None;
                return false;
            };
            r.aim = m.pos() + Vec3::Y * 0.5;
        } else if let Some(who) = r.on
            && let Some((at, feet, _)) = self.world.place(who)
        {
            r.aim = Vec3::new(at.x, feet + 0.5, at.y);
        }
        r.left -= dt;
        self.mind.request = Some(r);
        if r.left <= 0. {
            self.mind.request = None;
            return false;
        }
        if r.on == Some(Who::Hero(RUDEUS)) && self.get_behind(r, dt) {
            return true;
        }
        let to = r.aim.xz() - self.world.heroes[MINE].at;
        let d = to.length();
        // Quem pediu viu o bloco, mas ela pode não ver de onde está: anda até lá.
        let hand = self.world.heroes[MINE].pos() + Vec3::Y * EYE;
        let land = &self.world.land;
        let goal = land.find(r.aim.xz()).filter(|&i| land.solid(i));
        let hidden = r.on.is_none() && goal.is_some_and(|i| !land.reaches(hand, i));
        if (d >= r.reach || hidden) && r.left >= 1.1 {
            // Longe da distância boa, ela corre: esquiva no rumo do pedido.
            if d > r.reach + 1.2
                && let Some(p) = self.mind.path.first()
            {
                let h = &mut self.world.heroes[MINE];
                h.walk = (*p - h.at).normalize_or_zero();
                // Sem beirada na frente: a esquiva passa do ponto.
                let (at, ground, far) = (h.at, h.ground, h.at + h.walk * 2.);
                if self.world.land.straight(at, ground, far, STEP, false) {
                    self.world.dodge(MINE);
                }
            }
            return false;
        }
        self.world.heroes[MINE].dir = to / d.max(0.01);
        if self.cast_wait <= 0. {
            self.mind.request = None;
            self.cast(r.slot, r.aim, r.on, false);
        }
        true
    }

    /// Vento no Rudeus joga ele para onde ele olha. Então ela vai para trás dele.
    fn get_behind(&mut self, r: Ask, dt: f32) -> bool {
        let wind = self.spells[r.slot]
            .first()
            .is_some_and(|n| matches!(n.effect, Effect::Air | Effect::Blast));
        let (him, me) = (&self.world.heroes[RUDEUS], &self.world.heroes[MINE]);
        let from = (him.at - me.at).normalize_or_zero();
        let near = him.at.distance(me.at);
        if !wind || from.dot(him.dir) > 0.94 && near > 0.5 || r.left < 0.5 {
            return false;
        }
        let y = him.ground;
        let land = &self.world.land;
        let spot = [1.6, 1.2, 0.8]
            .map(|d| him.at - him.dir * d)
            .into_iter()
            .find(|p| {
                land.find(*p)
                    .is_some_and(|i| land.firm(i) && !land.solid(i))
            });
        let Some(spot) = spot else { return false };
        self.go(MINE, spot, y, 0.12, dt);
        self.world.heroes[MINE].walk != Vec2::ZERO
    }

    /// Tiro por conta própria: só magia que fere, com a linha livre, e nunca vento.
    fn shoot_alone(&mut self, id: u32, at: Vec2, chest: Vec3) {
        let slot = self.spells.iter().position(|s| {
            s.valid()
                && s.first().is_some_and(|n| {
                    matches!(n.form, Form::Dart | Form::Breath)
                        && !matches!(
                            n.effect,
                            Effect::Air | Effect::Blast | Effect::Arcane | Effect::Steam
                        )
                })
        });
        let Some(slot) = slot else { return };
        let me = self.world.heroes[MINE].clone();
        let hand = me.pos() + Vec3::Y * EYE;
        let clear = self.world.land.clear(hand, chest);
        let car = self.world.machines.iter().any(|m| {
            let way = at - me.at;
            let t = ((m.at - me.at).dot(way) / way.length_squared().max(0.01)).clamp(0., 1.);
            Some(m.id) != me.ride && m.at.distance(me.at + way * t) < m.radius
        });
        if !clear || car {
            return;
        }
        self.world.heroes[MINE].dir = (at - me.at).normalize_or(facing(0.));
        if self.cast(slot, chest, Some(Who::Foe(id)), true) {
            self.mind.auto = 1.9;
        }
    }

    /// O Rudeus cuida das máquinas quando há folga.
    fn repair(&mut self, i: usize) -> bool {
        let (at, y) = (self.world.heroes[i].at, self.world.heroes[i].ground);
        let bad = self
            .world
            .machines
            .iter()
            .filter(|m| {
                m.phase == Phase::Live
                    && (m.panic > 0. || m.health() < 0.9)
                    && m.at.distance(at) < 9.
            })
            .min_by(|a, b| a.health().total_cmp(&b.health()));
        let Some(p) = bad.and_then(|m| {
            m.blocks
                .iter()
                .map(|b| b.at)
                .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
        }) else {
            return false;
        };
        let (d, way) = (p.distance(at), (p - at).normalize_or(Vec2::NEG_Y));
        self.world.heroes[i].dir = way;
        if d < 1.25 {
            self.world.hammer(i);
            return true;
        }
        if !self.world.land.straight(at, y, p, STEP, false) {
            return false;
        }
        self.world.heroes[i].walk = way;
        true
    }
}
