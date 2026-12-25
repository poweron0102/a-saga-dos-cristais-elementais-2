//! Um robô que joga o prólogo inteiro pelos mesmos comandos do jogador. Os testes o
//! usam sem janela, e o laboratório o usa para filmar.
use super::{
    game::{Game, Orders},
    kit::Good,
    sculpt::MARGIN,
};
use crate::game::rules::{
    Kind, MINE, Phase, RUDEUS, TICK, Who, World,
    boiler::Act,
    land::{CELL, STEP, Tile},
    parts::{Part, duo_cart, saw_cart},
    spell::circle,
};
use bevy::prelude::*;

fn at(x: f32, z: f32) -> Vec2 {
    (Vec2::new(x, z) + MARGIN as f32) * CELL
}

#[derive(Default)]
pub struct Bot {
    path: Vec<Vec2>,
    goal: Vec2,
    replan: f32,
    /// Segundos até pedir outra magia.
    rest: f32,
    held: bool,
    /// Não usa gelo no chefe: prova que dá para vencer sem prender o braço.
    pub no_ice: bool,
}

impl Bot {
    pub fn play(&mut self, g: &mut Game) {
        let me = g.world.heroes[g.who].clone();
        let front = me.at + me.dir * 3.;
        let aim = g.world.ground(front, 0.);
        g.orders = Orders {
            aim: [Some(aim); 2],
            ..default()
        };
        self.rest -= TICK;
        if g.scene || g.curtain.is_some() || !me.able() {
            return;
        }
        if g.who == MINE && g.room != 4 {
            g.orders.swap = true;
            return;
        }
        let ally = &g.world.heroes[MINE];
        if ally.down > 0. {
            g.orders.heal_ally[RUDEUS] = true;
        } else if me.hp < 45. {
            g.orders.heal[RUDEUS] = true;
        }
        match g.room {
            0 => self.gate(g),
            1 => self.scrapyard(g),
            2 => self.canal(g),
            3 => self.garage(g),
            4 => self.chase(g),
            _ => self.heart(g),
        }
    }

    // ---------- o que serve para todas as salas ----------
    fn look(&self, g: &mut Game, p: Vec3, on: Option<Who>) {
        g.orders.aim = [Some(p); 2];
        g.orders.on = [on; 2];
    }

    fn go(&mut self, g: &mut Game, to: Vec2, stop: f32) -> bool {
        let me = g.world.heroes[RUDEUS].clone();
        if me.at.distance(to) < stop {
            return true;
        }
        self.replan -= TICK;
        if self.replan <= 0. || self.goal.distance(to) > 1. {
            self.replan = 0.25;
            self.goal = to;
            let y = g.world.land.floor(to, me.ground + STEP);
            self.path = g.world.way(RUDEUS, to, y);
        }
        while self.path.first().is_some_and(|p| p.distance(me.at) < 0.3) {
            self.path.remove(0);
        }
        let next = self.path.first().copied().unwrap_or(to);
        let way = (next - me.at).normalize_or_zero();
        g.orders.walk[RUDEUS] = way;
        let p = g.world.ground(me.at + way * 2., 0.);
        self.look(g, p, None);
        false
    }

    /// Pede uma magia à Mine quando ela pode atender.
    fn ask(&mut self, g: &mut Game, slot: usize, p: Vec3, on: Option<Who>, spare: f32) -> bool {
        let free = self.rest <= 0. && g.mind.request.is_none() && g.cast_wait <= 0.;
        if !free || g.world.mana < spare || !g.world.heroes[MINE].able() {
            return false;
        }
        self.look(g, p, on);
        if g.rider_casts() {
            g.orders.cast[slot] = true;
        } else {
            g.orders.ask[slot] = true;
        }
        self.rest = 0.7;
        true
    }

    fn nearest(&self, g: &Game) -> Option<(f32, u32)> {
        let me = &g.world.heroes[RUDEUS];
        g.world
            .foes
            .iter()
            .filter(|f| f.fights() && f.born <= 0.)
            .map(|f| (f.at.distance(me.at), f.id))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// Luta a pé: sai do vermelho, apara a pancada e bate no mais próximo.
    fn fight(&mut self, g: &mut Game) -> bool {
        let Some((d, id)) = self.nearest(g) else {
            return false;
        };
        let me = g.world.heroes[RUDEUS].clone();
        let f = g.world.foe(id).unwrap().clone();
        if let Some(way) = g.way_out(RUDEUS) {
            g.orders.walk[RUDEUS] = way;
            return true;
        }
        let level = (f.feet() - me.feet()).abs() < 1.1;
        if d < 1.2 + f.r && level {
            self.look(g, f.chest(), Some(Who::Foe(id)));
            if f.windup > 0. && f.windup < 0.2 {
                g.orders.guard = true;
            } else {
                g.orders.hammer = true;
            }
        } else {
            self.go(g, f.at, 0.4);
        }
        self.ask(g, 0, f.chest(), Some(Who::Foe(id)), 45.);
        true
    }

    fn wake(&mut self, g: &mut Game, squad: char) -> bool {
        let me = g.world.heroes[RUDEUS].at;
        let next = g
            .world
            .foes
            .iter()
            .filter(|f| f.squad == Some(squad) && !f.dead)
            .map(|f| f.at)
            .min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
        next.is_some_and(|p| {
            self.go(g, p, 1.);
            true
        })
    }

    fn loot(&mut self, g: &mut Game) -> bool {
        let me = g.world.heroes[RUDEUS].at;
        let next = g
            .world
            .items
            .iter()
            .filter(|i| !i.locked)
            .filter(|i| g.loot.iter().any(|l| l.item == i.id && l.secret.is_none()))
            .map(|i| i.at)
            .min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)));
        next.is_some_and(|p| {
            self.go(g, p, 0.2);
            true
        })
    }

    fn bash(&mut self, g: &mut Game, from: Vec2, to: Vec2) {
        if self.go(g, from, 0.25) {
            let p = g.world.ground(to, 0.5);
            self.look(g, p, None);
            g.orders.hammer = true;
        }
    }

    fn call(&mut self, g: &mut Game, to: Vec2) {
        if self.held {
            g.orders.release = true;
            self.held = false;
        } else if g.waits[0] <= 0. {
            g.orders.hold = Some(0);
            self.held = true;
        }
        let p = g.world.ground(to, 0.);
        self.look(g, p, None);
    }

    fn leave(&mut self, g: &mut Game) {
        let door = g.door();
        self.go(g, door - Vec2::Y * CELL * 0.4, 0.1);
    }

    // ---------- as salas ----------
    fn gate(&mut self, g: &mut Game) {
        if self.fight(g) || self.wake(g, 'a') {
            return;
        }
        let roots = |w: &World| w.land.count(Tile::Root);
        if !g.world.burned {
            if self.go(g, at(17., 38.), 0.6) && roots(&g.world) > 0 {
                let p = g.world.ground(at(17., 34.), 0.3);
                self.ask(g, 0, p, None, 0.);
            }
            return;
        }
        if g.world.land.cells.iter().any(|c| c.fire > 0.) {
            return;
        }
        if !g.kit.secrets.contains("Canto das raízes") {
            self.go(g, at(29.4, 31.), 0.2);
            return;
        }
        if !self.wake(g, 'b') {
            self.leave(g);
        }
    }

    fn scrapyard(&mut self, g: &mut Game) {
        let asleep = g
            .world
            .machines
            .iter()
            .find(|m| m.phase == Phase::Dormant)
            .map(|m| m.at);
        if let Some(p) = asleep {
            return self.bash(g, p + Vec2::Y * 1.3, p);
        }
        if g.kit.has(Good::Part(Part::Saw)) > 0 && g.kit.built(&[Part::Saw]).is_none() {
            g.kit.plans[0] = saw_cart();
            g.reread();
        }
        let fighting = g.world.fighting();
        if g.kit.bench && g.world.machines.is_empty() && (g.teach_summon || fighting) {
            let me = g.world.heroes[RUDEUS].at;
            self.call(g, me - Vec2::Y * 2.);
        }
        if self.fight(g) || self.loot(g) {
            return;
        }
        let closed = |g: &Game, p: Vec2| {
            g.world
                .land
                .cell(p)
                .is_some_and(|c| c.tile == Tile::Cracked)
        };
        if g.kit.built(&[Part::Saw]).is_none() {
            return;
        }
        if !g.kit.secrets.contains("Nicho rachado") {
            if closed(g, at(7.5, 38.)) {
                self.bash(g, at(9.2, 38.), at(7., 38.));
            } else {
                self.go(g, at(3.2, 38.), 0.2);
            }
            return;
        }
        let shut = g.world.land.count(Tile::Gate) > 0;
        if !shut && !g.kit.said.contains("beco-0") {
            self.go(g, at(17., 15.), 0.6);
        } else if closed(g, at(17., 5.5)) {
            self.bash(g, at(17., 6.5), at(17., 5.));
        } else if !shut {
            self.leave(g);
        }
    }

    fn canal(&mut self, g: &mut Game) {
        if g.kit.book && g.kit.circles[1].is_empty() {
            g.kit.circles[1] = circle(&[((1, 0), "sopro"), ((0, 1), "agua"), ((1, -1), "ar")]);
            g.reread();
        }
        let me = g.world.heroes[RUDEUS].clone();
        let south = me.at.y > at(0., 34.).y;
        let icy = g.world.land.cells.iter().any(|c| c.over.is_some());
        if !g.kit.book {
            self.loot(g);
            return;
        }
        if south && g.squad('n') > 0 || south && !g.world.fighting() {
            let goal = at(17., 28.);
            let to = g.world.land.floor(goal, 9.);
            let path = g.world.way(RUDEUS, goal, to);
            let crosses = path.last().is_some_and(|p| p.distance(goal) < 1.);
            if crosses {
                self.go(g, goal, 0.4);
                return;
            }
            // Do gelo já feito ela alcança o resto.
            let stop = path.last().copied().unwrap_or(me.at);
            let bank = Vec2::new(goal.x, stop.y.min(at(0., 37.).y).max(at(0., 32.).y));
            self.go(g, bank, 0.5);
            let first = (0..12).map(|k| at(17., 35.5 - k as f32 * 0.5)).find(|p| {
                let c = g.world.land.cell(*p).unwrap();
                c.tile == Tile::River && c.over.is_none()
            });
            if let Some(p) = first {
                let p = g.world.ground(p - Vec2::Y, 0.);
                self.ask(g, 1, p, None, 0.);
            }
            return;
        }
        let bank = at(0., 30.5).y;
        let across: Vec<(u32, Vec3, bool)> = g
            .world
            .foes
            .iter()
            .filter(|f| f.fights() && f.at.y > bank)
            .map(|f| {
                let wet = g.world.land.cell(f.at).unwrap().tile == Tile::River;
                (f.id, f.chest(), wet)
            })
            .collect();
        let near = self.nearest(g);
        if g.squad('n') == 0 && !across.is_empty() && near.is_none_or(|n| n.0 > 3.) {
            let wet: Vec<_> = across.iter().filter(|f| f.2).collect();
            if wet.len() >= 2 {
                self.ask(g, 0, wet[0].1, Some(Who::Foe(wet[0].0)), 12.);
            } else if !icy {
                self.go(g, at(17., 29.3), 0.5);
                let p = g.world.ground(at(17., 35.), 0.);
                self.ask(g, 1, p, None, 40.);
            } else {
                self.go(g, at(17., 25.), 0.5);
            }
            return;
        }
        if self.fight(g) || self.wake(g, 'n') || self.loot(g) {
            return;
        }
        if g.world.land.count(Tile::Gate) == 0 {
            self.leave(g);
        }
    }

    /// Dirige até o ponto. O pátio é aberto, então vai reto.
    fn drive(&self, g: &mut Game, to: Vec2) {
        let id = g.world.heroes[RUDEUS].ride.unwrap();
        let at = g.world.machine(id).unwrap().at;
        g.orders.walk[RUDEUS] = (to - at).normalize_or_zero();
    }

    fn garage(&mut self, g: &mut Game) {
        if g.kit.built(&[Part::Driver, Part::Rider]).is_none() {
            if !self.loot(g) && g.kit.has(Good::Part(Part::Rider)) > 0 {
                g.kit.plans[0] = duo_cart();
                g.reread();
            }
            return;
        }
        let ride = g.world.heroes[RUDEUS].ride;
        let car = ride.and_then(|id| g.world.machine(id)).map(|m| m.at);
        let won = g.back == Some(at(18., 19.));
        let down = g.world.land.lowered.is_some();
        if !won {
            let Some(car) = car else {
                // Sem carro na hora, luta a pé.
                let waiting = g.world.machines.is_empty() && g.waits[0] > 0.;
                if !waiting || !self.fight(g) {
                    self.board(g);
                }
                return;
            };
            if g.world.heroes[MINE].ride.is_none() {
                return;
            }
            if car.y > at(0., 37.).y {
                let x = at(18., 0.).x;
                let aside = (car.x - x).abs() > 0.8;
                let to = if aside {
                    Vec2::new(x, car.y)
                } else {
                    Vec2::new(x, car.y - 3.)
                };
                return self.drive(g, to);
            }
            if let Some((d, id)) = self.nearest(g) {
                let f = g.world.foe(id).unwrap().clone();
                self.drive(g, f.at);
                if d < 9. {
                    self.ask(g, 0, f.chest(), Some(Who::Foe(id)), 30.);
                }
            } else {
                self.drive(g, at(18., 27.));
            }
            return;
        }
        if !down {
            if g.kit.circles[2].is_empty() {
                g.kit.circles[1].clear();
                g.kit.circles[2] = circle(&[((1, 0), "dardo"), ((0, 1), "ar")]);
                g.reread();
            }
            if ride.is_some() {
                g.orders.mount[RUDEUS] = true;
                return;
            }
            let me = g.world.heroes[RUDEUS].clone();
            if me.at.y < at(0., 12.).y {
                self.go(g, at(18., 7.), 0.1);
            } else if self.go(g, at(18., 16.6), 0.2) {
                // Olha para o outro lado, e a Mine se põe atrás dele.
                let p = me.pos() + Vec3::Y * 0.5;
                if me.dir.y > -0.9 {
                    self.look(g, p - Vec3::Z * 3., None);
                } else {
                    self.ask(g, 2, p, Some(Who::Hero(RUDEUS)), 14.);
                }
            }
            return;
        }
        let Some(car) = car else {
            return self.board(g);
        };
        if g.world.heroes[MINE].ride.is_some() {
            let x = at(18., 0.).x;
            let straight = (car.x - x).abs() < 0.7 || car.y > at(0., 21.).y;
            let to = if straight {
                Vec2::new(x, car.y - 4.)
            } else {
                Vec2::new(x, car.y)
            };
            self.drive(g, to);
        }
    }

    /// Chama o carro, se não houver, e sobe nele.
    fn board(&mut self, g: &mut Game) {
        let me = g.world.heroes[RUDEUS].clone();
        let mut cars = g.world.machines.iter();
        match cars
            .find(|m| m.phase == Phase::Live)
            .map(|m| (m.at, m.radius))
        {
            Some((p, r)) => {
                if self.go(g, p, r + 1.) {
                    g.orders.mount[RUDEUS] = true;
                }
            }
            None if g.world.machines.is_empty() => {
                let to = if me.at.y < at(0., 16.).y {
                    at(18., 18.)
                } else {
                    Vec2::new(me.at.x, me.at.y - 2.2)
                };
                if me.at.y < at(0., 12.).y {
                    self.go(g, at(18., 18.), 0.5);
                } else {
                    self.call(g, to);
                }
            }
            None => {}
        }
    }

    /// Na fuga: procura a faixa livre à frente, foge do que está marcado e atira na
    /// boca aberta.
    fn chase(&mut self, g: &mut Game) {
        let w = &g.world;
        let Some(car) = w.heroes[RUDEUS].ride.and_then(|id| w.machine(id)) else {
            return;
        };
        let Some(b) = &w.boiler else { return };
        let car = car.at;
        let (left, right) = (at(3., 0.).x, at(17., 0.).x);
        let middle = (left + right) / 2.;
        let mut best = (f32::INFINITY, car.x);
        let mut x = left;
        while x <= right {
            let mut k = (x - car.x).abs() * 0.35 + (x - middle).abs() * 0.05;
            for d in 0..16 {
                let d = d as f32 * CELL;
                for side in [-0.85, 0., 0.85] {
                    let bad = w.land.find(Vec2::new(x + side, car.y - d)).is_none_or(|i| {
                        let c = &w.land.cells[i];
                        w.land.solid(i) && c.tile != Tile::Cracked || c.tile == Tile::Void
                    });
                    if bad {
                        k += (14. - d).max(0.) * 1.4;
                    }
                }
            }
            for n in &w.notices {
                if n.holds(Vec2::new(x, car.y), 0.95) {
                    k += 25.;
                }
            }
            for f in &w.foes {
                let ahead = car.y - f.at.y;
                if f.kind == Kind::Barrel && (0.0..8.).contains(&ahead) && (f.at.x - x).abs() < 1.4
                {
                    k += 8.;
                }
            }
            if k < best.0 {
                best = (k, x);
            }
            x += 0.3;
        }
        let (open, muzzle) = (b.open, b.muzzle());
        let dx = best.1 - car.x;
        if dx.abs() > 0.18 {
            g.orders.walk[RUDEUS].x = dx.signum();
        }
        if open || g.world.mana > 70. {
            self.look(
                g,
                muzzle,
                Some(Who::Foe(g.world.boiler.as_ref().unwrap().plate)),
            );
            g.orders.cast[0] = true;
        }
    }

    fn heart(&mut self, g: &mut Game) {
        if g.kit.circles[1].is_empty() {
            g.kit.circles[2].clear();
            g.kit.circles[1] = circle(&[((1, 0), "sopro"), ((0, 1), "agua"), ((1, -1), "ar")]);
            g.reread();
        }
        let Some(b) = g.world.boiler.clone() else {
            if !self.loot(g) {
                self.go(g, at(21., 13.), 0.5);
            }
            return;
        };
        if b.over {
            if !self.loot(g) && g.last_room {
                self.leave(g);
            }
            return;
        }
        if g.back.is_none() {
            return;
        }
        if b.act == Act::Wait {
            self.go(g, at(21., 19.), 0.5);
            return;
        }
        if b.act != Act::Held
            && let Some(way) = g.way_out(RUDEUS)
        {
            g.orders.walk[RUDEUS] = way;
            return;
        }
        let me = g.world.heroes[RUDEUS].clone();
        let hand = b.hands[b.arm];
        if b.act == Act::Drink && !self.no_ice {
            let p = Vec3::new(hand.at.x, b.ground + 0.2, hand.at.y);
            if b.sipping() {
                self.ask(g, 1, p, Some(Who::Foe(hand.part)), 0.);
            }
        }
        if b.open {
            let p = b.muzzle();
            self.ask(g, 0, p, Some(Who::Foe(b.plate)), 0.);
        }
        let rat = self.nearest(g).filter(|n| n.0 < 3.).map(|n| n.1);
        let loose = hand.alive && matches!(b.act, Act::Held | Act::Stuck);
        let target = rat.unwrap_or(if loose {
            hand.part
        } else if b.exposed(&g.world) {
            b.furnace
        } else {
            b.plate
        });
        let Some(f) = g.world.foe(target).cloned() else {
            return;
        };
        let d = f.at.distance(me.at);
        if d < f.r + 1.2 {
            self.look(g, f.chest(), Some(Who::Foe(f.id)));
            g.orders.hammer = true;
        } else {
            self.go(g, f.at, 0.3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        game::Session,
        kit::{Kit, Level},
    };
    use super::*;

    /// Joga da sala `from` até `to` e devolve os minutos e as quedas.
    fn run(level: Level, from: usize, to: usize, no_ice: bool) -> (f32, u32, Vec<String>) {
        let mut s = Session::new(Kit::arriving(from, level), false);
        let mut bot = Bot {
            no_ice,
            ..default()
        };
        let mut log = vec![];
        let (mut room, mut since) = (from, 0.);
        loop {
            s.tick();
            let mut g = s.game.lock().unwrap();
            g.cues.clear();
            g.sounds.clear();
            since += TICK;
            if g.room != room || g.ended {
                let (kit, w) = (&g.kit, &g.world);
                log.push(format!(
                    "sala {room}: {since:.0} s, {} quedas, {} segredos, vida {:.0}",
                    kit.falls,
                    kit.secrets.len(),
                    w.heroes[0].hp
                ));
                (room, since) = (g.room, 0.);
                if g.ended || room > to {
                    return (g.kit.seconds / 60., g.kit.falls, log);
                }
            }
            if since > 420. {
                let h = &g.world.heroes;
                let blocks = |p: Vec2| p / CELL - MARGIN as f32;
                let last = g.kit.said.len();
                panic!(
                    "{level:?} parou na sala {room}: Rudeus {:.1} {:?}, Mine {:.1} {:?}, inimigos {:?}, \
                     máquinas {}, chefe {:?}, {last} conversas, {} quedas, \
                     rumo {:?} por {:?}, ordens {:?}\n{log:#?}",
                    blocks(h[0].at),
                    (h[0].hp, h[0].ride, h[0].down),
                    blocks(h[1].at),
                    (h[1].hp, h[1].ride, h[1].down),
                    g.world
                        .foes
                        .iter()
                        .filter(|f| f.fights() || f.asleep)
                        .map(|f| (f.kind, blocks(f.at).round(), f.asleep))
                        .collect::<Vec<_>>(),
                    g.world.machines.len(),
                    g.world.boiler.as_ref().map(|b| (b.act, b.arms(), b.mouth)),
                    g.kit.falls,
                    blocks(bot.goal),
                    bot.path
                        .iter()
                        .take(3)
                        .map(|p| blocks(*p))
                        .collect::<Vec<_>>(),
                    g.orders,
                );
            }
            bot.play(&mut g);
        }
    }

    /// Quem para no começo da sala para ler a conversa não pode apanhar.
    #[test]
    fn parado_na_entrada_ninguem_apanha() {
        // A fuga e a Caldeira começam correndo, e não entram na conta.
        for n in 0..4 {
            let mut s = Session::new(Kit::arriving(n, Level::Hard), true);
            for _ in 0..(20. / TICK) as usize {
                s.tick();
            }
            let g = s.game.lock().unwrap();
            for h in &g.world.heroes {
                assert_eq!(h.hp, h.max, "sala {}: vida de quem ficou parado", n + 1);
            }
        }
    }

    fn whole(level: Level) {
        let (minutes, falls, log) = run(level, 0, 5, false);
        println!("{level:?}: {minutes:.1} min, {falls} quedas\n{log:#?}");
        assert_eq!(log.len(), 6);
    }

    #[test]
    fn joga_tudo_no_leve() {
        whole(Level::Easy);
    }
    #[test]
    fn joga_tudo_no_normal() {
        whole(Level::Normal);
    }
    #[test]
    fn joga_tudo_no_dificil() {
        whole(Level::Hard);
    }
    #[test]
    fn vence_a_caldeira_sem_gelo() {
        let (minutes, falls, _) = run(Level::Normal, 5, 5, true);
        println!("sem gelo: {minutes:.1} min, {falls} quedas");
    }

    fn only(n: usize) {
        let (minutes, falls, _) = run(Level::Normal, n, n, false);
        println!("sala {n}: {minutes:.1} min, {falls} quedas");
    }
    #[test]
    fn sala_1() {
        only(0);
    }
    #[test]
    fn sala_2() {
        only(1);
    }
    #[test]
    fn sala_3() {
        only(2);
    }
    #[test]
    fn sala_4() {
        only(3);
    }
    #[test]
    fn sala_5() {
        only(4);
    }
    #[test]
    fn sala_6() {
        only(5);
    }
}
