//! Um robô que joga o prólogo inteiro pelos mesmos comandos do jogador. Os testes o
//! usam sem janela, e o laboratório o usa para filmar.
use super::{
    cutscene,
    game::{Game, Orders},
    kit::Good,
    rooms::{self, CANAL, CHASE, GALE, GARAGE, GATE, QUARRY, SCRAPYARD},
};
use crate::game::rules::{
    Kind, MINE, Phase, RUDEUS, TICK, Who,
    boiler::Act,
    land::{CELL, DROP, STEP, Tile},
    machine::Machine,
    parts::{Part, duo_cart, saw_cart},
    spell::{Form, Gem, Rune, circle},
};
use bevy::prelude::*;

/// Quantas casas deste tipo há na área em que a dupla está.
fn left(g: &Game, tile: Tile) -> usize {
    g.world.land.count(rooms::bounds(g.room), tile)
}

#[derive(Default)]
pub struct Bot {
    path: Vec<Vec2>,
    goal: Vec2,
    replan: f32,
    /// Segundos até pedir outra magia.
    rest: f32,
    held: bool,
    /// Segundos com o carro preso, ou os que faltam da manobra, negativos.
    jam: f32,
    /// Aonde quer chegar a pé, e há quantos segundos tenta.
    tries: (Vec2, f32),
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
        // Ele não usa a Onda, e precisa da casa dela para as outras magias.
        for c in &mut g.kit.circles {
            if c.len() == 1 && c.values().all(|r| *r == Rune::Form(Form::Wave)) {
                c.clear();
            }
        }
        if g.scene || g.curtain.is_some() || !me.able() {
            return;
        }
        if g.who == MINE && g.room != CHASE {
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
            GATE => self.gate(g),
            QUARRY => self.quarry(g),
            SCRAPYARD => self.scrapyard(g),
            GALE => self.gale(g),
            CANAL => self.canal(g),
            GARAGE => self.garage(g),
            CHASE => self.chase(g),
            _ => self.heart(g),
        }
        // O próprio carro parou bem ali: recolhe, como qualquer um faria.
        if me.ride.is_some() || self.goal.distance(self.tries.0) > 1. {
            self.tries = (self.goal, 0.);
        }
        self.tries.1 += TICK;
        if self.tries.1 > 12. {
            g.orders.recall = true;
            self.tries.1 = 0.;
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
            // Inimigo bem embaixo da beirada: desce até ele.
            self.go(g, f.at, if level { 0.4 } else { 0.05 });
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
        // O caminho da saída leva à entrada da próxima área.
        let next = g.spots(g.room + 1, 'r').first().copied();
        self.go(g, next.unwrap_or(g.door()), 0.1);
    }

    // ---------- as salas ----------
    fn gate(&mut self, g: &mut Game) {
        let at = |x: f32, z: f32| rooms::spot(GATE, x, z);
        // Quem acordou lá em cima não desce, nem ele sobe, antes de queimar as raízes.
        let apart = !g.world.burned && g.squad('a') == 0;
        if !apart && (self.fight(g) || self.wake(g, 'a')) {
            return;
        }
        if !g.world.burned {
            if self.go(g, at(17., 39.6), 0.6) && left(g, Tile::Root) > 0 {
                let p = g.world.ground(at(17., 36.5), 0.3);
                self.ask(g, 0, p, None, 0.);
            }
            return;
        }
        if g.world.land.burning() {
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

    fn quarry(&mut self, g: &mut Game) {
        let at = |x: f32, z: f32| rooms::spot(QUARRY, x, z);
        // Do fundo da cava não se alcança quem ficou em cima: primeiro sai dela.
        let feet = g.world.heroes[RUDEUS].feet();
        let above = self
            .nearest(g)
            .and_then(|n| g.world.foe(n.1))
            .is_some_and(|f| f.feet() - feet > STEP * 1.5);
        if !above && (self.fight(g) || self.wake(g, 'q')) {
            return;
        }
        if g.kit.has(Good::Rune(Rune::Gem(Gem::Earth))) == 0 {
            if !self.wake(g, 's') {
                self.loot(g);
            }
            return;
        }
        if g.kit.circles[1].is_empty() {
            g.kit.circles[1] = circle(&[((1, 0), "dardo"), ((0, 1), "terra")]);
            g.reread();
        }
        // A escada, de dentro da cava, e a estrada, da beira do trecho já erguido.
        let work = [
            (rooms::steps(), at(30.8, 36.5), at(27.6, 36.5)),
            (rooms::stretch(0), at(36., 14.4), at(36., 11.5)),
            (rooms::stretch(1), at(36., 11.), at(36., 8.5)),
            (rooms::stretch(2), at(36., 8.), at(36., 6.)),
        ];
        let next = work
            .into_iter()
            .find(|w| g.world.land.count(w.0, Tile::Loose) > 0);
        let Some((_, from, to)) = next else {
            return self.leave(g);
        };
        if self.go(g, from, 0.4) {
            let p = g.world.ground(to, 0.);
            self.ask(g, 1, p, None, 0.);
        }
    }

    fn gale(&mut self, g: &mut Game) {
        let at = |x: f32, z: f32| rooms::spot(GALE, x, z);
        let air = g.kit.has(Good::Rune(Rune::Gem(Gem::Air))) > 0;
        let breath = g.kit.has(Good::Rune(Rune::Form(Form::Breath))) > 0;
        if air && breath && g.kit.circles[2].is_empty() && g.kit.circles[3].is_empty() {
            g.kit.circles[2] = circle(&[((1, 0), "sopro"), ((0, 1), "ar")]);
            g.reread();
        }
        if g.kit.said.contains("vento") && air && breath && g.fight.is_none() {
            // Ainda falta a emboscada: espera no pico.
            if !g.kit.said.contains("beirada") {
                return;
            }
        }
        if self.fight(g) || self.wake(g, 'v') || self.loot(g) {
            return;
        }
        // A pedra que tomba, e o baú atrás dela.
        if !g.kit.secrets.contains("Pedra bamba") {
            if g.kit.circles[3].is_empty() {
                // Os cristais são contados: tira das outras para montar esta.
                g.kit.circles[0].clear();
                g.kit.circles[2].clear();
                g.kit.circles[3] = circle(&[((1, 0), "dardo"), ((0, 1), "ar"), ((1, -1), "fogo")]);
                g.reread();
            }
            if g.world.land.leans[0].since.is_some() {
                self.go(g, at(1.5, 25.5), 0.2);
            } else if self.go(g, at(15.5, 25.5), 0.4) {
                let p = g.world.ground(at(5.5, 25.5), 0.);
                self.ask(g, 3, p, None, 0.);
            }
            return;
        }
        if g.kit.circles[0].is_empty() {
            g.kit.circles[3].clear();
            g.kit.circles[0] = circle(&[((1, 0), "dardo"), ((0, 1), "fogo")]);
            g.kit.circles[2] = circle(&[((1, 0), "sopro"), ((0, 1), "ar")]);
            g.reread();
        }
        if g.world.land.spun.is_none() {
            if g.fight.is_none() && self.go(g, at(17., 14.), 0.4) {
                let p = g.world.ground(at(17.5, 9.8), 0.5);
                self.ask(g, 2, p, None, 0.);
            }
        } else if left(g, Tile::Gate) == 0 {
            self.leave(g);
        }
    }

    fn scrapyard(&mut self, g: &mut Game) {
        let at = |x: f32, z: f32| rooms::spot(SCRAPYARD, x, z);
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
        let shut = left(g, Tile::Gate) > 0;
        let north = closed(g, at(17., 5.5));
        if !shut && north && !g.kit.said.contains("beco-0") {
            self.go(g, at(17., 15.), 0.6);
        } else if north {
            self.bash(g, at(17., 6.5), at(17., 5.));
        } else if !shut {
            self.leave(g);
        }
    }

    fn canal(&mut self, g: &mut Game) {
        let at = |x: f32, z: f32| rooms::spot(CANAL, x, z);
        let water = g.kit.has(Good::Rune(Rune::Gem(Gem::Water))) > 0;
        if water && g.kit.circles[2].len() < 3 {
            g.kit.circles[2] = circle(&[((1, 0), "sopro"), ((0, 1), "agua"), ((1, -1), "ar")]);
            g.reread();
        }
        let me = g.world.heroes[RUDEUS].clone();
        let south = me.at.y > at(0., 34.).y;
        let icy = {
            let land = &g.world.land;
            let mut cells = land.within(rooms::bounds(CANAL));
            cells.any(|i| land.cells[i].over.is_some())
        };
        // O gelo encosta na margem do sul?
        let joined = (8..27).any(|x| {
            let c = g.world.land.cell(at(x as f32 + 0.5, 35.5));
            c.is_some_and(|c| c.over.is_some())
        });
        if !water {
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
                self.ask(g, 2, p, None, 0.);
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
            } else if !icy || !joined {
                // A isca só serve inteira: se o gelo não chegou lá, sopra mais longe.
                // Anda pela margem: parado, a Mine pode ficar longe demais para acertar.
                let side = (g.kit.seconds / 6.) as i32 % 2;
                self.go(g, at(17. + side as f32 * 3., 29.3), 0.5);
                let p = g.world.ground(at(17., if icy { 38. } else { 35. }), 0.);
                self.ask(g, 2, p, None, 40.);
            } else {
                self.go(g, at(17., 25.), 0.5);
            }
            return;
        }
        if self.fight(g) || self.wake(g, 'n') || self.loot(g) {
            return;
        }
        if left(g, Tile::Gate) == 0 {
            self.leave(g);
        }
    }

    /// Dirige até o ponto. O pátio é aberto, então vai reto.
    fn drive(&mut self, g: &mut Game, to: Vec2) {
        let id = g.world.heroes[RUDEUS].ride.unwrap();
        let m = g.world.machine(id).unwrap();
        let way = (to - m.at).normalize_or_zero();
        // De nariz na parede: manobra para trás e de lado antes de tentar de novo.
        self.jam = match self.jam {
            t if t < 0. => t + TICK,
            t if m.vel.length() > 0.5 || m.at.distance(to) < 1. => (t - TICK).max(0.),
            t if t > 1.5 => -1.2,
            t => t + TICK,
        };
        let back = (way.perp() - way).normalize_or_zero();
        g.orders.walk[RUDEUS] = if self.jam < 0. { back } else { way };
    }

    fn garage(&mut self, g: &mut Game) {
        let at = |x: f32, z: f32| rooms::spot(GARAGE, x, z);
        if g.kit.built(&[Part::Driver, Part::Rider]).is_none() {
            if !self.loot(g) && g.kit.has(Good::Part(Part::Rider)) > 0 {
                g.kit.plans[0] = duo_cart();
                g.reread();
            }
            return;
        }
        let ride = g.world.heroes[RUDEUS].ride;
        let car = ride.and_then(|id| g.world.machine(id));
        if car.is_some_and(|m| m.wheels == 0) {
            g.orders.recall = true;
            return;
        }
        let car = car.map(|m| m.at);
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
            if g.kit.circles[3].is_empty() {
                g.kit.circles[2].clear();
                g.kit.circles[3] = circle(&[((1, 0), "dardo"), ((0, 1), "ar")]);
                g.reread();
            }
            if ride.is_some() {
                g.orders.mount[RUDEUS] = true;
                return;
            }
            let me = g.world.heroes[RUDEUS].clone();
            if me.at.y < at(0., 12.).y {
                self.go(g, at(18., 7.), 0.1);
            } else if g.mind.request.is_some() {
                // Pediu o vento: espera parado, de frente para o vão.
                let p = me.pos() + Vec3::new(0., 0.5, -3.);
                self.look(g, p, None);
            } else if self.go(g, at(18., 16.6), 0.2) {
                // Olha para o outro lado, e a Mine se põe atrás dele.
                let p = me.pos() + Vec3::Y * 0.5;
                if me.dir.y > -0.9 {
                    self.look(g, p - Vec3::Z * 3., None);
                } else {
                    self.ask(g, 3, p, Some(Who::Hero(RUDEUS)), 14.);
                }
            }
            return;
        }
        // O baú do santuário, e dali em diante é cena.
        if ride.is_some() {
            g.orders.mount[RUDEUS] = true;
        } else {
            self.go(g, at(cutscene::CHEST.x, cutscene::CHEST.y + 0.9), 0.2);
        }
    }

    /// Chama o carro, se não houver, e sobe nele.
    fn board(&mut self, g: &mut Game) {
        let at = |x: f32, z: f32| rooms::spot(GARAGE, x, z);
        let me = g.world.heroes[RUDEUS].clone();
        // O carro perdeu um banco ou as rodas na luta: recolhe e chama inteiro.
        // Chamar por cima traria os mesmos estragos.
        let live = g.world.machines.iter().find(|m| m.phase == Phase::Live);
        let whole =
            |m: &Machine| m.wheels > 0 && m.seat(RUDEUS).is_some() && m.seat(MINE).is_some();
        match live.map(|m| (m.at, m.radius, whole(m))) {
            Some((p, r, false)) => {
                g.orders.recall = self.go(g, p, r + 1.5);
            }
            Some((p, r, _)) => {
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
        // No túnel ela ainda não apareceu, e o carro anda sozinho.
        let Some(b) = &w.boiler else { return };
        let (car, ground) = (car.at, car.ground);
        let at = |x: f32, z: f32| rooms::spot(CHASE, x, z);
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
                        let deep = c.tile == Tile::Loose && c.top < ground - DROP;
                        w.land.solid(i) && c.tile != Tile::Cracked || c.tile == Tile::Void || deep
                    });
                    if bad {
                        k += (14. - d).max(0.) * 1.4;
                    }
                }
            }
            for n in &w.notices {
                // O que vai cair à frente também conta.
                let ahead = (car.y - n.at.y).clamp(0., 9.);
                if n.holds(Vec2::new(x, car.y - ahead), 1.1) {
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
        // Terra no trecho afundado que vem aí.
        let sunk = (4..14).find_map(|d| {
            let p = Vec2::new(car.x, car.y - d as f32 * CELL);
            [-4., 0., 4.].into_iter().find_map(|x| {
                let i = g.world.land.find(p + Vec2::X * x)?;
                let c = &g.world.land.cells[i];
                let still = c.soil.is_some_and(|s| s.since.is_none());
                (c.tile == Tile::Loose && still).then(|| Vec3::new(p.x + x, c.top, p.y))
            })
        });
        if let Some(p) = sunk {
            self.ask(g, 1, p, None, 0.);
            return;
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
        let at = |x: f32, z: f32| rooms::spot(rooms::HEART, x, z);
        if g.world.heroes[RUDEUS].ride.is_some() {
            // O que sobrou do carro da fuga volta para a oficina.
            g.orders.mount[RUDEUS] = true;
            return;
        }
        if g.kit.circles[2].is_empty() {
            g.kit.circles[3].clear();
            g.kit.circles[2] = circle(&[((1, 0), "sopro"), ((0, 1), "agua"), ((1, -1), "ar")]);
            g.reread();
        }
        let Some(b) = g.world.boiler.clone() else {
            if !self.loot(g) {
                self.go(g, at(21., 13.), 0.5);
            }
            return;
        };
        if b.over {
            if !self.loot(g) && left(g, Tile::Gate) == 0 {
                self.go(g, g.door(), 0.1);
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
                self.ask(g, 2, p, Some(Who::Foe(hand.part)), 0.);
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
    use crate::game::rules::{Boiler, Rng, parts::CORE};

    /// Joga da sala `from` até `to` e devolve os minutos e as quedas.
    fn run(level: Level, from: usize, to: usize, no_ice: bool) -> (f32, u32, Vec<String>) {
        lucky(level, from, to, no_ice, None)
    }

    /// O mesmo, com outra sorte nas lutas.
    fn lucky(
        level: Level,
        from: usize,
        to: usize,
        no_ice: bool,
        luck: Option<u32>,
    ) -> (f32, u32, Vec<String>) {
        let mut s = Session::new(Kit::arriving(from, level), false);
        if let Some(n) = luck {
            s.game.lock().unwrap().world.rng = Rng::new(n);
        }
        let mut bot = Bot {
            no_ice,
            ..default()
        };
        let mut log = vec![];
        let (mut room, mut since) = (from, 0.);
        let goal = to.min(rooms::COUNT - 1);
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
                if g.ended || room > goal {
                    return (g.kit.seconds / 60., g.kit.falls, log);
                }
            }
            if since > 420. {
                let h = &g.world.heroes;
                let blocks = |p: Vec2| (p - rooms::spot(room, 0., 0.)) / CELL;
                let last = g.kit.said.len();
                panic!(
                    "{level:?} {luck:?} parou na sala {room}: Rudeus {:.1} {:?}, Mine {:.1} {:?}, inimigos {:?}, \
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
        for n in 0..CHASE {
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

    /// Cruza a linha de chegada da fuga com o carro do jeito que `harm` o deixar, e
    /// devolve se a dupla entrou no coração da Forja e quantas vezes caiu.
    fn finish(x: f32, harm: impl Fn(&mut Game, u32), late: bool) -> (bool, u32) {
        let mut s = Session::new(Kit::arriving(CHASE, Level::Normal), false);
        for _ in 0..(2. / TICK) as usize {
            s.tick();
        }
        {
            let mut g = s.game.lock().unwrap();
            let car = g.world.heroes[RUDEUS].ride.unwrap();
            g.world.ready_car(car, rooms::spot(CHASE, x, 15.5), 0.);
            if !late {
                harm(&mut g, car);
            }
        }
        let mut hurt = !late;
        for _ in 0..(40. / TICK) as usize {
            s.tick();
            let mut g = s.game.lock().unwrap();
            if g.scene && !hurt {
                hurt = true;
                let car = g.world.heroes[RUDEUS].ride.unwrap();
                harm(&mut g, car);
            }
            if g.room == rooms::HEART {
                let there = g.world.heroes.iter().all(|h| {
                    h.at.y < rooms::spot(rooms::HEART, 0., 41.).y
                        && h.down <= 0.
                        && h.at.is_finite()
                });
                return (there && g.curtain.is_none(), g.kit.falls);
            }
        }
        (false, s.game.lock().unwrap().kit.falls)
    }

    /// O carro quebrava na cena da porta, ninguém refazia a fuga, e a tela ficava
    /// apagando e acendendo para sempre.
    #[test]
    fn fuga_acaba_com_o_carro_quebrado() {
        for x in [3.5, 10., 16.5] {
            assert_eq!(finish(x, |_, _| {}, false), (true, 0), "inteiro, em {x}");
        }
        let panic = |g: &mut Game, car: u32| g.world.hurt_block(car, CORE, 1e6);
        assert_eq!(finish(10., panic, false), (true, 0), "pânico na chegada");
        assert_eq!(finish(10., panic, true), (true, 0), "golpe na cena");
        let gone = |g: &mut Game, car: u32| g.world.recall(car, true);
        assert_eq!(finish(10., gone, true), (true, 0), "sem carro");
        let wedge = |g: &mut Game, car: u32| {
            g.world.machine_mut(car).unwrap().phase = Phase::Dormant;
        };
        assert_eq!(finish(10., wedge, true), (true, 0), "carro emperrado");
    }

    /// Mostra, trecho a trecho, onde a fuga é perdida e quanto da placa se vai.
    #[test]
    #[ignore = "só para olhar"]
    fn fuga_por_dentro() {
        for level in Level::ALL {
            for luck in 1..5u32 {
                let mut s = Session::new(Kit::arriving(CHASE, level), false);
                s.game.lock().unwrap().world.rng = Rng::new(luck.wrapping_mul(0x9e37_79b9));
                let mut gone = false;
                let (mut bot, mut falls, mut secs, mut stopped) = (Bot::default(), 0, 0., 0.);
                while secs < 200. {
                    s.tick();
                    let mut g = s.game.lock().unwrap();
                    g.cues.clear();
                    let z = (g.world.heroes[RUDEUS].at.y - rooms::spot(CHASE, 0., 0.).y) / CELL;
                    let bare = |b: &Boiler| b.dents(&g.world) >= 1.;
                    if g.world.boiler.as_ref().is_some_and(bare) && !gone {
                        gone = true;
                        println!("  a placa caiu na fileira {z:.0}");
                    }
                    g.sounds.clear();
                    secs += TICK;
                    if g.room != CHASE {
                        break;
                    }
                    let car = g.world.heroes[RUDEUS]
                        .ride
                        .and_then(|id| g.world.machine(id));
                    if let Some(m) = car {
                        let slow = m.vel.length() < 1.6;
                        stopped += if slow { TICK } else { 0. };
                    }
                    if g.kit.falls != falls {
                        falls = g.kit.falls;
                        let at = (g.world.heroes[RUDEUS].at - rooms::spot(CHASE, 0., 0.)) / CELL;
                        let b = g.world.boiler.as_ref().and_then(|b| b.chase);
                        println!(
                            "  caiu em {at:.0}, carro {:?}, faltavam {:?}",
                            car.map(|m| (m.vel, m.health(), m.panic)),
                            b.map(|c| c.distance)
                        );
                    }
                    bot.play(&mut g);
                }
                let g = s.game.lock().unwrap();
                println!(
                    "{level:?} {luck}: {secs:.0} s, {falls} quedas, {stopped:.1} s parado, placa {:.0}%",
                    g.kit.dents * 100.
                );
            }
        }
    }

    /// Por onde o carro andou no último segundo. A velocidade não serve para saber se ele
    /// travou: empurrado contra um pilar ela é alta, e ele não sai do lugar.
    #[derive(Default)]
    struct Trail(std::collections::VecDeque<Vec2>);

    impl Trail {
        fn stalled(&mut self, at: Vec2) -> bool {
            self.0.push_back(at);
            self.0.len() > 60 && self.0.pop_front().unwrap().distance(at) < 0.6
        }
    }

    /// Quem dirige mal raspa na beirada e perde tempo, mas o carro nunca empaca. Aqui
    /// ele vai encostado num lado, no outro, reto, e trocando de lado sem olhar.
    #[test]
    fn na_fuga_o_carro_nao_trava() {
        type Hand = fn(f32) -> f32;
        let hands: [(&str, Hand); 4] = [
            ("reto", |_| 0.),
            ("à esquerda", |_| -1.),
            ("à direita", |_| 1.),
            ("sem olhar", |t| (t * 1.7).sin().signum()),
        ];
        for (name, hand) in hands {
            let mut s = Session::new(Kit::arriving(CHASE, Level::Easy), false);
            let (mut t, mut trail) = (0., Trail::default());
            loop {
                s.tick();
                t += TICK;
                let mut g = s.game.lock().unwrap();
                g.cues.clear();
                g.sounds.clear();
                if g.scene || g.room != CHASE {
                    break;
                }
                // Só a pista importa aqui: ela não alcança, e o carro não se estraga.
                if let Some(c) = g.world.boiler.as_mut().and_then(|b| b.chase.as_mut()) {
                    c.distance = 10.;
                }
                if let Some(id) = g.world.heroes[RUDEUS].ride {
                    g.world.mend(id);
                    let m = g.world.machine(id).unwrap();
                    let stalled = trail.stalled(m.at) && t > 3.;
                    let at = (m.at - rooms::spot(CHASE, 0., 0.)) / CELL;
                    assert!(!stalled, "{name}: parado em {at:.0}");
                }
                g.orders.walk[RUDEUS].x = hand(t);
                let at = (g.world.heroes[RUDEUS].at - rooms::spot(CHASE, 0., 0.)) / CELL;
                let car = g.world.heroes[RUDEUS].ride.and_then(|i| g.world.machine(i));
                assert_eq!(
                    g.kit.falls,
                    0,
                    "{name}: caiu em {at:.0}, {:?}, {:?}",
                    car.map(|m| (m.health(), m.y, m.vel)),
                    g.world.boiler.as_ref().and_then(|b| b.chase)
                );
                assert!(t < 150., "{name}: parou em {at:.0}");
            }
        }
    }

    /// Entre um pilar e a mureta o carro cabe folgado. Ele chega nos pilares de cada
    /// ponto da largura, em cada direção, e nenhum deles o prende.
    #[test]
    fn nenhum_pilar_da_pista_prende_o_carro() {
        let corner = rooms::spot(CHASE, 0., 0.);
        let land = rooms::map().land;
        // A fileira do sul de cada pilar no meio da pista.
        let wall = |x: i32, z: i32| {
            let c = land.cell(corner + Vec2::new(x as f32 + 0.5, z as f32 + 0.5) * CELL);
            c.is_some_and(|c| c.tile == Tile::Wall)
        };
        let feet: Vec<i32> = (6..rooms::LONG - 6)
            .filter(|&z| (2..18).any(|x| wall(x, z) && !wall(x, z + 1)))
            .collect();
        assert!(feet.len() >= 4, "{feet:?}");
        let run = |foot: i32| -> Vec<String> {
            let mut held = vec![];
            for (x, hand, lean) in (0..14).flat_map(|i| {
                [
                    (-1., 0.),
                    (0., 0.),
                    (1., 0.),
                    (0., 0.5),
                    (0., -0.5),
                    (9., 0.),
                ]
                .map(|(hand, lean)| (3.5 + i as f32, hand, lean))
            }) {
                // Só de onde ele cabe inteiro na largada.
                let z = foot + 6;
                if (-3..3).any(|k| (-2..=1).any(|d| wall((x + d as f32) as i32, z + k))) {
                    continue;
                }
                let mut s = Session::new(Kit::arriving(CHASE, Level::Easy), false);
                for _ in 0..(1. / TICK) as usize {
                    s.tick();
                }
                {
                    let mut g = s.game.lock().unwrap();
                    let car = g.world.heroes[RUDEUS].ride.unwrap();
                    let from = rooms::spot(CHASE, x, z as f32);
                    g.world.ready_car(car, from, lean);
                }
                let mut trail = Trail::default();
                for k in 0..(4. / TICK) as usize {
                    s.tick();
                    let mut g = s.game.lock().unwrap();
                    g.cues.clear();
                    g.sounds.clear();
                    if let Some(c) = g.world.boiler.as_mut().and_then(|b| b.chase.as_mut()) {
                        c.distance = 10.;
                    }
                    let Some(id) = g.world.heroes[RUDEUS].ride else {
                        break;
                    };
                    g.world.mend(id);
                    let m = g.world.machine(id).unwrap();
                    if trail.stalled(m.at) {
                        let at = (m.at - corner) / CELL;
                        held.push(format!("de {x} com {hand} e {lean}: preso em {at:.1}"));
                        break;
                    }
                    // 9 é a mão que não se decide.
                    let t = k as f32 * TICK;
                    let sway = (t * 5.).sin().signum();
                    g.orders.walk[RUDEUS].x = if hand == 9. { sway } else { hand };
                }
            }
            held
        };
        let held: Vec<String> = std::thread::scope(|s| {
            let all: Vec<_> = feet.iter().map(|&z| s.spawn(move || run(z))).collect();
            all.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        assert!(held.is_empty(), "{}: {held:#?}", held.len());
    }

    /// Um dardo da Mine, mirado na pedra em voo, a quebra antes de cair.
    #[test]
    fn a_mine_quebra_a_pedra_no_ar() {
        use crate::game::rules::{Cue, Limb};
        let mut s = Session::new(Kit::arriving(CHASE, Level::Normal), false);
        let mut bot = Bot::default();
        let (mut thrown, mut broken, mut seen) = (0, 0, 0);
        for _ in 0..(70. / TICK) as usize {
            s.tick();
            let mut g = s.game.lock().unwrap();
            let cues = std::mem::take(&mut g.cues);
            broken += cues.iter().filter(|c| matches!(c, Cue::Swatted(_))).count();
            g.sounds.clear();
            if g.room != CHASE {
                break;
            }
            bot.play(&mut g);
            let rock = g.world.foes.iter().find(|f| f.limb == Some(Limb::Rock));
            if let Some((id, at)) = rock.map(|f| (f.id, f.chest())) {
                thrown += usize::from(id != seen);
                seen = id;
                g.world.mana = 100.;
                g.orders.aim = [Some(at); 2];
                g.orders.on = [Some(Who::Foe(id)); 2];
                g.orders.cast = [true, false, false, false];
            }
        }
        println!("{broken} de {thrown} pedras");
        assert!(thrown > 2 && broken * 2 > thrown, "{broken} de {thrown}");
    }

    /// O que se quebra na fuga chega quebrado na luta.
    #[test]
    fn a_placa_da_fuga_chega_na_luta() {
        let mut kit = Kit::arriving(rooms::HEART, Level::Normal);
        kit.dents = 0.4;
        let mut s = Session::new(kit, false);
        let mut bot = Bot::default();
        for _ in 0..(90. / TICK) as usize {
            s.tick();
            let mut g = s.game.lock().unwrap();
            g.cues.clear();
            g.sounds.clear();
            if let Some(b) = &g.world.boiler {
                assert!((b.dents(&g.world) - 0.4).abs() < 0.01);
                return;
            }
            bot.play(&mut g);
        }
        panic!("ela não entrou");
    }

    /// A história precisa chegar inteira a quem joga: cada conversa do caminho acontece, e
    /// nenhuma outra a corta no meio.
    #[test]
    fn a_historia_do_caminho_e_contada_inteira() {
        const TALE: [&str; 30] = [
            "chegada",
            "guardas",
            "portao1",
            "pedreira",
            "inteiros",
            "acordou",
            "invocados",
            "nome",
            "monte",
            "ar",
            "mirante",
            "girou",
            "quatro",
            "bloco",
            "margem",
            "bancos",
            "machucou",
            "sulcos",
            "cofre",
            "licenca",
            "gastou",
            "trovao",
            "lenda",
            "corre",
            "carga",
            "avo",
            "dentro",
            "luz",
            "moldes",
            "fim",
        ];
        let mut s = Session::new(Kit::arriving(GATE, Level::Normal), false);
        let mut bot = Bot::default();
        let (mut heard, mut last) = (vec![], 0);
        loop {
            s.tick();
            let mut g = s.game.lock().unwrap();
            g.cues.clear();
            g.sounds.clear();
            if let Some(l) = g.line.as_ref().filter(|l| l.shown > 0.) {
                let whole = l.shown >= l.text().chars().count() as f32;
                if l.serial != last {
                    last = l.serial;
                    let (area, secs) = (g.room + 1, g.kit.seconds);
                    println!("{secs:6.1} s, área {area}, {:?}: {}", l.who, l.text());
                }
                if whole && heard.last() != Some(&l.text()) {
                    heard.push(l.text());
                }
            }
            if g.ended {
                break;
            }
            assert!(g.kit.seconds < 2400., "parou na área {}", g.room + 1);
            bot.play(&mut g);
        }
        for id in TALE {
            for line in crate::game::lang::talk(id) {
                let text = crate::game::prologue::game::cue(line).3;
                assert!(heard.contains(&text), "{id}: ninguém ouviu \"{text}\"");
            }
        }
    }

    /// A cena do Relicário corre até o fim de qualquer jeito que se chegue a ela: abrindo o
    /// baú, com a Mine ainda do outro lado do vão, ou parando o carro direto na placa.
    #[test]
    fn a_cena_do_relicario_acaba_na_fuga() {
        for way in ["no baú", "sem esperar", "pela placa"] {
            let mut s = Session::new(Kit::arriving(GARAGE, Level::Normal), false);
            let at = |x: f32, z: f32| rooms::spot(GARAGE, x, z);
            let (mut bot, mut t, mut astray, mut seen) = (Bot::default(), 0., false, false);
            loop {
                s.tick();
                t += TICK;
                assert!(t < 200., "{way}: a cena não acabou");
                let mut g = s.game.lock().unwrap();
                g.cues.clear();
                g.sounds.clear();
                let down = g.world.land.lowered.is_some();
                if down && !astray && !g.scene {
                    let car = g.world.machines.first().map(|m| m.id);
                    match way {
                        "sem esperar" => {
                            let floor = g.world.land.floor(at(6.5, 6.), 99.);
                            g.world.heroes[RUDEUS].place(at(6.5, 6.), floor);
                            astray = true;
                        }
                        "pela placa" => {
                            if let Some(id) = car {
                                g.world.ready_car(id, at(18., -2.6), 0.);
                                astray = g.world.mount(RUDEUS, id) && g.world.mount(MINE, id);
                            }
                        }
                        _ => astray = true,
                    }
                }
                if g.scene && g.room == GARAGE {
                    seen = true;
                    assert!(g.world.immortal, "{way}: ninguém apanha na cena");
                    assert_eq!(g.kit.has(Good::Part(Part::Reliquary)), 1, "{way}");
                }
                if g.room == CHASE && !g.scene {
                    let w = &g.world;
                    let hunted = w.boiler.as_ref().is_some_and(|b| b.chase.is_some());
                    if hunted {
                        assert!(seen && g.rider_casts() && !w.immortal && w.fleeing, "{way}");
                        assert!(g.haul.is_none() && g.focus.is_none() && g.behind, "{way}");
                        assert!(
                            g.loot
                                .iter()
                                .all(|l| l.goods != [(Good::Part(Part::Reliquary), 1)])
                        );
                        break;
                    }
                }
                bot.play(&mut g);
            }
        }
    }

    /// No mirante os dois param na beirada, mesmo quem estava caído ou longe, e depois tudo
    /// volta a ser como era.
    #[test]
    fn o_mirante_junta_os_dois_e_devolve_os_comandos() {
        for astray in [false, true] {
            let mut s = Session::new(Kit::arriving(GALE, Level::Normal), false);
            let mut bot = Bot::default();
            let (mut together, mut t) = (false, 0.);
            loop {
                s.tick();
                t += TICK;
                assert!(t < 240., "o mirante não acabou");
                let mut g = s.game.lock().unwrap();
                g.cues.clear();
                g.sounds.clear();
                match g.vista.filter(|v| v.open) {
                    Some(v) if v.t <= TICK && astray => {
                        // Longe dali, e no chão.
                        let start = g.spot('m');
                        let floor = g.world.land.floor(start, 99.);
                        g.world.heroes[MINE].place(start, floor);
                        (g.world.heroes[MINE].down, g.world.heroes[MINE].hp) = (6., 0.);
                    }
                    Some(v) if v.t > 6. => {
                        let there = |i: usize| g.world.heroes[i].at.distance(v.posts[i]) < 0.35;
                        together |= there(RUDEUS) && there(MINE);
                        assert!(g.scene && g.world.immortal);
                    }
                    None if together && g.vista.is_none() => {
                        assert!(!g.scene && !g.world.immortal);
                        break;
                    }
                    _ => {}
                }
                bot.play(&mut g);
            }
        }
    }

    fn whole(level: Level) {
        let (minutes, falls, log) = run(level, GATE, rooms::HEART, false);
        println!("{level:?}: {minutes:.1} min, {falls} quedas\n{log:#?}");
        assert_eq!(log.len(), rooms::COUNT);
    }

    /// Oitenta partidas com sortes diferentes: nenhuma pode travar no caminho.
    #[test]
    #[ignore = "demora uns segundos em todos os núcleos"]
    fn joga_tudo_com_outras_sortes() {
        let play = |k: u32| {
            let level = [Level::Easy, Level::Normal, Level::Hard][k as usize % 3];
            let luck = Some(0x1234_5678 ^ k.wrapping_mul(0x9e37_79b9));
            let (minutes, falls, _) = lucky(level, GATE, rooms::HEART, false, luck);
            println!("{k} {level:?}: {minutes:.1} min, {falls} quedas");
        };
        let stuck: usize = std::thread::scope(|s| {
            let hands: Vec<_> = (0..8)
                .map(|h| {
                    s.spawn(move || {
                        let mine = (h..80).step_by(8);
                        mine.filter(|&k| std::panic::catch_unwind(|| play(k)).is_err())
                            .count()
                    })
                })
                .collect();
            hands.into_iter().map(|h| h.join().unwrap()).sum()
        });
        assert_eq!(stuck, 0, "partidas que travaram");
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
        let (minutes, falls, _) = run(Level::Normal, rooms::HEART, rooms::HEART, true);
        println!("sem gelo: {minutes:.1} min, {falls} quedas");
    }

    fn only(n: usize) {
        let (minutes, falls, _) = run(Level::Normal, n, n, false);
        println!("área {n}: {minutes:.1} min, {falls} quedas");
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
    #[test]
    fn sala_7() {
        only(6);
    }
    #[test]
    fn sala_8() {
        only(7);
    }
}
