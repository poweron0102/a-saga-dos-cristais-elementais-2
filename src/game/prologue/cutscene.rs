//! Cena com câmera própria: tomadas, cortes e o que os dois pegam e largam. Aqui está a do
//! Relicário, que começa quando o baú se abre e acaba com a fuga andando.
use super::{
    game::{Cx, Game, Stand},
    kit::Good,
    rooms::{self, CHASE, GARAGE, spot},
    script::{crumble, patch_up, unlock},
};
use crate::game::rules::{
    Cue, MINE, Phase, RUDEUS, TICK,
    boiler::Boiler,
    land::CELL,
    parts::Part,
    spell::{Effect, Spell, circle},
};
use bevy::prelude::*;

/// A que uma tomada está presa. Presa a quem anda, a câmera anda junto.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anchor {
    Spot,
    /// O meio dos dois.
    Pair,
    Car,
}

/// Uma tomada. Os lugares são em passos, contados da âncora.
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    pub on: Anchor,
    pub eye: Vec3,
    pub at: Vec3,
    pub fov: f32,
    /// Segundos para chegar nela vindo da anterior. Zero é corte.
    pub ease: f32,
    /// Quanto ela se aproxima por segundo.
    pub push: f32,
}

impl Lens {
    pub fn on(on: Anchor, eye: Vec3, at: Vec3, fov: f32) -> Self {
        Self {
            on,
            eye,
            at,
            fov,
            ease: 0.,
            push: 0.,
        }
    }
    pub fn pushed(self, push: f32) -> Self {
        Self { push, ..self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Thing {
    /// O baú, e quanto a tampa já abriu, de 0 a 1.
    Chest(f32),
    Relic,
    /// As duas tigelas da Odete, na mesa do meio.
    Meal,
}

/// Uma coisa que só existe na cena.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub thing: Thing,
    pub at: Vec3,
    /// Nas mãos do Rudeus. Aí vale o lugar delas.
    pub held: bool,
}

/// O corpo do Rudeus numa cena. Os lugares são em blocos, contados dele: para a esquerda,
/// para cima e para a frente.
#[derive(Clone, Copy, Debug, Default)]
pub struct Grasp {
    /// O meio das duas mãos, quando elas seguram algo.
    pub at: Option<Vec3>,
    /// Do meio até cada palma.
    pub half: f32,
    pub knee: bool,
    /// O martelo está nas costas.
    pub slung: bool,
}

/// Um gesto que se faz uma vez.
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    /// Quantos já foram pedidos.
    pub serial: u32,
    pub clip: &'static str,
    /// Em que segundo dele começa.
    pub from: f32,
    pub speed: f32,
}

// ---------- o lugar ----------
/// O meio do santuário, em que tudo é contado: o baú ao norte, a marca no chão ao sul.
pub const SHRINE: f32 = 6.5;
/// O baú, e onde o Relicário vai parar no chão.
pub const CHEST: Vec2 = Vec2::new(SHRINE, 5.1);
const FLOOR: Vec2 = Vec2::new(SHRINE + 0.2, 9.3);
/// A altura do meio do Relicário quando ele está no chão.
const LOW: f32 = 0.3;
/// Onde o Rudeus se ajoelha para pegar no baú e no chão.
const AT_CHEST: (f32, f32) = (0., 5.75);
const AT_FLOOR: (f32, f32) = (-0.35, FLOOR.y);
/// O Relicário na frente do peito, e do meio dele até as palmas.
const HOLD: Vec3 = Vec3::new(0., 0.88, 0.44);
const WIDE: f32 = 0.24;
/// Onde o carro cai: a placa da porta de carga.
pub const DOCK: Vec2 = Vec2::new(18., -2.6);

fn at(p: Vec2) -> Vec2 {
    spot(GARAGE, p.x, p.y)
}
/// Um lugar do palco: blocos para o leste do santuário, acima do pátio e fileira.
fn on(floor: f32, x: f32, h: f32, z: f32) -> Vec3 {
    let p = spot(GARAGE, SHRINE + x, z);
    Vec3::new(p.x, floor + h * CELL, p.y)
}

/// Diz a conversa. Cada fala tem a tomada dela, ou continua na de antes, e `cut` é o que
/// fazer no corte de cada uma.
pub async fn talk_over(cx: &Cx, id: &str, shots: &[Option<Lens>], cut: impl Fn(usize)) {
    cx.say(id);
    for (n, shot) in shots.iter().enumerate() {
        cx.until(|g| {
            let on = |l: &super::game::Line| l.talk == id && l.at >= n;
            g.line.as_ref().is_some_and(on) || g.quiet()
        })
        .await;
        cut(n);
        if let Some(l) = shot {
            cx.with(|g| g.film(*l));
        }
    }
    cx.until(|g| g.quiet()).await;
}

/// Quem filma.
struct Film<'a> {
    cx: &'a Cx,
    /// Altura do pátio.
    floor: f32,
}

impl Film<'_> {
    fn p(&self, x: f32, h: f32, z: f32) -> Vec3 {
        on(self.floor, x, h, z)
    }
    fn lens(&self, eye: (f32, f32, f32), to: (f32, f32, f32), fov: f32) -> Lens {
        let [a, b] = [eye, to].map(|(x, h, z)| self.p(x, h, z));
        Lens::on(Anchor::Spot, a, b, fov)
    }
    fn shoot(&self, l: Lens) {
        self.cx.with(|g| g.film(l));
    }
    /// Diz a conversa. Cada fala tem a tomada dela, ou continua na de antes.
    async fn say(&self, id: &str, shots: &[Option<Lens>]) {
        self.say_with(id, shots, |_| ()).await;
    }
    /// A mesma coisa, com o que fazer no corte de cada fala.
    async fn say_with(&self, id: &str, shots: &[Option<Lens>], cut: impl Fn(usize)) {
        talk_over(self.cx, id, shots, cut).await;
    }
    /// Corta para os dois já nestes lugares, virados para `look`.
    fn place(&self, posts: [(f32, f32); 2], look: (f32, f32)) {
        self.cx.with(|g| {
            let posts = posts.map(|(x, z)| at(Vec2::new(SHRINE + x, z)));
            let look = at(Vec2::new(SHRINE + look.0, look.1));
            for (i, p) in posts.into_iter().enumerate() {
                let floor = g.world.land.floor(p, 99.);
                g.world.heroes[i].place(p, floor);
                g.world.heroes[i].dir = (look - p).normalize_or(Vec2::NEG_Y);
            }
        });
        self.walk(posts, look, false);
    }
    /// Os dois andam até estes lugares e olham para `look`.
    fn walk(&self, posts: [(f32, f32); 2], look: (f32, f32), hurry: bool) {
        self.cx.with(|g| {
            g.stand = Some(Stand {
                posts: posts.map(|(x, z)| at(Vec2::new(SHRINE + x, z))),
                look: at(Vec2::new(SHRINE + look.0, look.1)),
                hurry,
                t: 0.,
            });
        });
    }
    /// As mãos do Rudeus vão até `to`, com o que estiver nelas.
    async fn bring(&self, to: Vec3, secs: f32) {
        let from = self.cx.with(|g| g.grasp.at.unwrap_or(to));
        let mut t = 0.;
        self.cx
            .until(move |g| {
                t += TICK / secs;
                let k = t.min(1.);
                g.grasp.at = Some(from.lerp(to, k * k * (3. - 2. * k)));
                t >= 1.
            })
            .await;
    }
}

impl Game {
    /// Corta, ou desliza, para esta tomada.
    pub fn film(&mut self, l: Lens) {
        self.takes += 1;
        self.lens = Some(l);
    }
    /// O Relicário fica preso às mãos do Rudeus, ou solto onde elas o deixaram.
    fn hold(&mut self, on: bool) {
        let h = &self.world.heroes[RUDEUS];
        let (ahead, feet) = (h.dir.normalize(), h.pos());
        let at = self.grasp.at.unwrap_or(HOLD);
        let flat = ahead * at.z + Vec2::new(ahead.y, -ahead.x) * at.x;
        let place = feet + Vec3::new(flat.x, at.y, flat.y) * CELL;
        if let Some(r) = self.pieces.iter_mut().find(|p| p.thing == Thing::Relic) {
            (r.held, r.at) = (on, place);
        }
    }
    /// Um lugar do mundo contado do Rudeus, como as mãos dele contam.
    fn to_hands(&self, p: Vec3) -> Vec3 {
        let h = &self.world.heroes[RUDEUS];
        let (to, ahead) = ((p - h.pos()) / CELL, h.dir.normalize());
        let left = Vec2::new(ahead.y, -ahead.x);
        Vec3::new(to.xz().dot(left), to.y, to.xz().dot(ahead))
    }
    fn motion(&mut self, i: usize, clip: &'static str) {
        self.gesture(i, clip, 0., 1.);
    }
    fn gesture(&mut self, i: usize, clip: &'static str, from: f32, speed: f32) {
        self.motions[i] = Motion {
            serial: self.motions[i].serial + 1,
            clip,
            from,
            speed,
        };
    }
    /// Fica de pé, saindo do joelho no chão.
    fn rise(&mut self, speed: f32) {
        self.grasp.knee = false;
        self.gesture(RUDEUS, "levantar", 0.45, speed);
    }
}

fn tremble(g: &mut Game, at: Vec2, hard: f32) {
    let p = g.world.ground(at, 0.2);
    g.world.cue(Cue::Dust(p, hard));
    g.world.cue(Cue::Stomp(p, hard));
}

/// Ela corre atrás do carro durante a cena, a `gap` metros dele.
fn stalk(g: &mut Game, x: f32, gap: f32) {
    let car = g.world.heroes[RUDEUS].at;
    let Some(b) = &mut g.world.boiler else { return };
    let step = (b.at.y - car.y - gap).clamp(0., 7. * TICK);
    b.at.y -= step;
    b.at.x += (x - b.at.x) * 0.05;
    b.pace = step / TICK;
    b.ground = g.world.land.floor(b.at, b.ground + 1.);
}

// ---------- a cena ----------
/// Do baú até a pista ninguém tem os comandos. O Rudeus pega o Relicário e o põe no chão,
/// a Mine tenta guardar uma magia nele, a Caldeira sobe do vão atrás do que é dela, e os
/// dois fogem no carro.
pub async fn heist(cx: &Cx, relic: u32) {
    let f = Film {
        cx,
        floor: cx.with(|g| g.world.land.floor(at(FLOOR), 99.)),
    };
    let lid = f.p(0., 0.5, CHEST.y);
    cx.with(|g| {
        g.scene = true;
        g.clear_hints();
        g.found.clear();
        (g.mark, g.ghost, g.music, g.focus) = (None, None, None, None);
        g.who = RUDEUS;
        g.mind.request = None;
        let w = &mut g.world;
        w.immortal = true;
        w.arrivals.clear();
        w.casts.clear();
        w.foes.retain(|f| !f.fights());
        for i in [RUDEUS, MINE] {
            w.dismount(i);
            let h = &mut w.heroes[i];
            if h.down > 0. {
                (h.down, h.hp) = (0., h.hp.max(45.));
            }
        }
        for id in w.machines.iter().map(|m| m.id).collect::<Vec<_>>() {
            w.recall(id, true);
        }
        w.items.retain(|i| i.id != relic);
        g.pieces = vec![Piece {
            thing: Thing::Chest(0.),
            at: lid,
            held: false,
        }];
        // As duas mãos ficam livres até a fuga.
        g.grasp = Grasp {
            knee: true,
            slung: true,
            ..default()
        };
    });

    // De trás do baú: ele se ajoelha, ergue a tampa com as duas mãos e pega o que há dentro.
    f.place([AT_CHEST, (1.05, 6.3)], (0., CHEST.y));
    f.shoot(f.lens((0.5, 2., 4.12), (0.4, 1.15, 6.), 1.14));
    cx.secs(0.4).await;
    let edge = move |open: f32| {
        // A beirada da tampa gira em volta da dobradiça.
        let (y, z) = (open * 2.2).sin_cos();
        let hinge = Vec2::new(0.55, AT_CHEST.1 - CHEST.y + 0.35);
        Vec3::new(0., hinge.x + y * 0.75, hinge.y - z * 0.75)
    };
    cx.with(|g| {
        (g.grasp.at, g.grasp.half) = (Some(edge(0.)), 0.5);
    });
    cx.secs(0.25).await;
    cx.with(|g| {
        g.sound("metal", 0.35);
        g.pieces.push(Piece {
            thing: Thing::Relic,
            at: lid,
            held: false,
        });
    });
    let mut open = 0.;
    cx.until(move |g| {
        open += TICK / 0.6;
        let k = (open * open * (3. - 2. * open)).min(1.);
        g.pieces[0].thing = Thing::Chest(k);
        // Passou do alcance dele: a tampa acaba de cair sozinha para trás.
        g.grasp.at = (k < 0.3).then(|| edge(k));
        open >= 1.
    })
    .await;
    cx.with(|g| {
        (g.grasp.at, g.grasp.half) = (Some(g.to_hands(lid)), WIDE);
    });
    cx.secs(0.3).await;
    cx.with(|g| {
        // Entra na mochila agora: se algo der errado, a dupla não fica sem ele.
        g.take(relic);
        // O nome dele aparece quando ele aparece.
        g.found = vec![(Good::Part(Part::Reliquary), 1, 2.6)];
        g.hold(true);
        g.rise(1.);
    });
    f.shoot(Lens {
        ease: 0.6,
        ..f.lens((0.5, 2., 4.12), (0.45, 1.6, 6.), 1.18).pushed(0.02)
    });
    f.bring(HOLD, 0.6).await;

    // Cada um com a sua fala, de perto. No corte, um fica de frente para o outro.
    let mine = f.lens((-1.5, 2.25, 8.2), (0.5, 1.8, 6.65), 0.62);
    let rudeus = f.lens((0.5, 2.2, 8.7), (-0.4, 1.75, 6.5), 0.62);
    f.say_with(
        "cofre",
        &[None, Some(mine.pushed(0.05)), Some(rudeus.pushed(0.05))],
        |n| {
            if n == 1 {
                f.place([(-0.55, 6.5), (0.65, 6.7)], (0.05, 6.6));
            }
        },
    )
    .await;

    // Ele se ajoelha, o põe no meio da marca, solta e sai da frente.
    let down = f.p(0.2, LOW, FLOOR.y);
    f.place([AT_FLOOR, (1.9, 9.4)], (0.2, FLOOR.y));
    f.shoot(
        f.lens((1.7, 2.1, 13.9), (0.3, 0.95, 8.9), 0.66)
            .pushed(0.12),
    );
    cx.secs(0.2).await;
    let low = cx.with(|g| {
        g.grasp.knee = true;
        g.to_hands(down)
    });
    f.bring(low, 0.6).await;
    cx.with(|g| {
        g.hold(false);
        g.sound("metal", 0.25);
    });
    cx.secs(0.15).await;
    cx.with(|g| {
        g.grasp.at = None;
        g.rise(1.2);
    });
    cx.secs(0.4).await;
    f.walk([(-1.9, 8.3), (1.9, 9.4)], (0.2, FLOOR.y), false);
    let low = f.lens((-0.95, 0.36, 10.5), (1.5, 1.1, 9.35), 0.8);
    f.say("licenca", &[None]).await;

    // A magia chega, abre o cofre e acaba ali.
    f.shoot(low.pushed(0.08));
    cx.secs(0.5).await;
    cx.with(|g| {
        let dart = Spell::read(&circle(&[((1, 0), "dardo"), ((0, 1), "fogo")]));
        g.world.conjure(&dart.into(), down, None, true);
    });
    let mut t = 0.;
    cx.until(move |g| {
        t += TICK;
        let there = |p: Vec2| p.distance(down.xz()) < 0.35;
        t > 1. || g.world.casts.iter().any(|c| there(c.at))
    })
    .await;
    cx.with(|g| {
        g.world.casts.clear();
        g.world.cue(Cue::Spent(down, Effect::Fire));
    });
    cx.secs(1.3).await;
    let mine = f.lens((-0.2, 1.8, 11.), (1.8, 1.4, 9.4), 0.62);
    let rudeus = f.lens((0.25, 1.75, 10.2), (-1.85, 1.35, 8.3), 0.62);
    let spent = f.lens((1.0, 0.75, 10.6), (0.2, 0.3, 9.3), 0.6);
    f.say(
        "gastou",
        &[
            Some(mine.pushed(0.05)),
            Some(rudeus.pushed(0.05)),
            Some(spent.pushed(0.07)),
            Some(rudeus),
            Some(mine.pushed(0.1)),
        ],
    )
    .await;

    // Alguém deu falta dele.
    let pit = at(Vec2::new(SHRINE + 0.3, 14.8));
    f.shoot(f.lens((-0.6, 1.3, 13.6), (0., 1., 8.9), 0.7));
    cx.with(|g| {
        tremble(g, pit, 1.8);
        g.sound("rugido", 0.35);
        g.motion(RUDEUS, "susto");
        g.motion(MINE, "susto");
    });
    cx.secs(1.1).await;
    f.say("trovao", &[Some(mine), Some(rudeus.pushed(0.08))])
        .await;

    // Por trás deles: o que vem lá de baixo.
    f.place([(-1.25, 7.9), (1.25, 8.)], (0.3, 14.));
    f.shoot(
        f.lens((0.05, 1.6, 4.5), (0.15, 3.1, 13.), 1.05)
            .pushed(0.14),
    );
    cx.with(|g| {
        g.music = Some("chefe");
        tremble(g, pit, 1.4);
    });
    cx.secs(0.7).await;
    cx.with(|g| {
        for i in 0..8 {
            let p = at(Vec2::new(SHRINE - 2.6 + i as f32 * 0.75, 11.6));
            let p = g.world.ground(p, 0.3);
            g.world.cue(Cue::Crumble(p));
        }
        g.sound("rugido", 0.7);
        let mut b = Boiler::new(&mut g.world, pit, 0.);
        (b.ground, b.size, b.lift) = (f.floor, 1.3, -6.);
        g.world.boiler = Some(b);
    });
    let brink = at(Vec2::new(0., 13.6)).y;
    cx.until(move |g| {
        let Some(b) = &mut g.world.boiler else {
            return true;
        };
        b.pace = 3.;
        b.lift = (b.lift + 5.5 * TICK).min(0.);
        if b.lift > -2. {
            b.at.y = (b.at.y - 3. * TICK).max(brink);
        }
        b.lift >= 0. && b.at.y <= brink
    })
    .await;
    cx.with(|g| {
        tremble(g, at(Vec2::new(SHRINE, 11.)), 2.4);
        g.sound("rugido", 0.9);
    });
    cx.secs(1.1).await;
    let both = f.lens((0.1, 1.85, 10.5), (0., 1.35, 7.9), 0.8);
    let shock = f.lens((0.5, 1.75, 10.2), (1.2, 1.4, 8.), 0.64);
    f.say(
        "lenda",
        &[
            Some(both.pushed(0.06)),
            Some(shock.pushed(0.15)),
            Some(both),
        ],
    )
    .await;

    // Ele agarra o Relicário, e os dois correm.
    f.place([AT_FLOOR, (1.5, 8.6)], (0.2, FLOOR.y));
    f.shoot(f.lens((1.6, 1.25, 11.7), (0.1, 1.05, 9.1), 0.84));
    cx.with(|g| {
        g.grasp.knee = true;
        g.grasp.at = Some(g.to_hands(down));
    });
    cx.secs(0.3).await;
    cx.with(|g| {
        g.hold(true);
        g.rise(1.5);
    });
    f.bring(HOLD, 0.35).await;
    cx.with(|g| {
        g.pieces.retain(|p| p.thing != Thing::Relic);
        g.grasp = default();
        g.sound("fragmento", 0.4);
        g.behind = true;
    });
    let dock = at(DOCK);
    f.place([(4.2, 8.9), (3.5, 9.9)], (11.5, DOCK.y));
    f.walk([(8.3, -2.2), (8.7, 0.3)], (11.5, DOCK.y), true);
    let ahead = Lens::on(
        Anchor::Pair,
        Vec3::new(2.3, 1.2, -1.9),
        Vec3::new(-0.1, 0.7, 0.1),
        0.84,
    );
    f.shoot(ahead);
    cx.say("corre");
    let hunt = move |g: &mut Game| {
        let Some(b) = &mut g.world.boiler else { return };
        let to = at(Vec2::new(15.5, 8.5)) - b.at;
        b.at += to.clamp_length_max(1.7 * TICK);
        b.pace = 1.7;
    };
    cx.until(move |g| {
        hunt(g);
        let s = g.stand.unwrap();
        let near = |i: usize| g.world.heroes[i].at.distance(s.posts[i]) < 2.2;
        near(RUDEUS) && near(MINE) || s.t > 3.8
    })
    .await;

    // O carro se junta no ar e cai em cima da placa de carga.
    let car = cx.with(|g| {
        let (slot, plan) = g.duo_plan();
        let feet = g.world.land.floor(dock, 99.);
        g.world
            .summon(&plan, dock, 0., Some(slot), feet)
            .expect("a doca está livre")
    });
    f.shoot(f.lens((13.2, 1.1, 5.), (11.4, 1.35, -2.8), 0.8).pushed(0.1));
    cx.until(move |g| {
        hunt(g);
        let down = g.world.machine(car).is_some_and(|m| m.phase == Phase::Live);
        let s = g.stand.unwrap();
        let near = |i: usize| g.world.heroes[i].at.distance(s.posts[i]) < 0.5;
        down && (near(RUDEUS) && near(MINE) || s.t > 5.)
    })
    .await;
    cx.secs(0.15).await;
    cx.with(|g| {
        g.stand = None;
        for i in [RUDEUS, MINE] {
            g.world.mount(i, car);
        }
    });
    cx.secs(0.45).await;
    let seats = Lens::on(
        Anchor::Car,
        Vec3::new(0.6, 2.15, -1.9),
        Vec3::new(0.05, 1.2, 0.3),
        0.8,
    );
    cx.with(|g| {
        unlock(g, GARAGE);
        let p = g.world.ground(dock, 0.);
        g.world.cue(Cue::Plate(p));
        g.film(seats);
    });
    cx.shout("carga");
    let mut t = 0.;
    let x = dock.x;
    cx.until(move |g| {
        t += TICK;
        if t < 0.9 {
            hunt(g);
            return false;
        }
        drive(g, x, 5.5);
        g.world.heroes[RUDEUS].at.y < spot(GARAGE, 0., -8.).y
    })
    .await;
    cx.with(|g| g.arrive(CHASE));
}

/// O carro anda sozinho pelo meio do túnel, com ela atrás.
fn drive(g: &mut Game, x: f32, gap: f32) {
    let car = g.world.heroes[RUDEUS].at;
    g.haul = Some(Vec2::new(((x - car.x) * 1.2).clamp(-0.8, 0.8), -1.));
    stalk(g, x, gap);
}

/// O fim da cena: o carro sai do túnel, ela arrebenta a boca dele logo atrás, e a câmera
/// sobe aos poucos até virar a do jogo. Dali os comandos voltam.
pub async fn break_out(cx: &Cx) {
    cx.with(|g| {
        g.scene = true;
        g.clear_hints();
        patch_up(g);
    });
    let mouth = spot(CHASE, 10., rooms::LONG as f32 + 1.);
    let mut whole = true;
    cx.until(move |g| {
        let car = g.world.heroes[RUDEUS].at;
        // Na pista ela fica à distância em que a fuga começa.
        let out = mouth.y - car.y;
        drive(g, mouth.x, if out > 0. { 10. } else { 5.5 });
        if out > 1.2 {
            g.lens = None;
        }
        if whole
            && g.world
                .boiler
                .as_ref()
                .is_some_and(|b| b.at.y < mouth.y + 1.)
        {
            whole = false;
            for k in 0..7 {
                let side = Vec2::new((k as f32 - 3.) * 0.8, 0.);
                crumble(g, mouth + side, 0.8 + (k % 3) as f32 * 0.7);
            }
            let p = g.world.ground(mouth, 1.);
            g.world.cue(Cue::Boom {
                at: p,
                r: 3.2,
                effect: None,
            });
        }
        out > 10.5
    })
    .await;
    cx.with(|g| {
        (g.scene, g.haul, g.lens) = (false, None, None);
        g.pieces.clear();
        g.world.immortal = false;
        let car = g.world.heroes[RUDEUS].ride.unwrap();
        if let Some(b) = &mut g.world.boiler {
            b.pursue(car);
        }
    });
}

/// O baú do santuário, trancado até a ponte baixar.
pub fn shrine(cx: &Cx) -> u32 {
    let relic = cx.place(at(CHEST), true, &[(Good::Part(Part::Reliquary), 1)]);
    cx.with(|g| lock(g, relic, true));
    relic
}
/// Trancado, não se abre ao encostar.
pub fn lock(g: &mut Game, item: u32, on: bool) {
    if let Some(i) = g.world.items.iter_mut().find(|i| i.id == item) {
        i.locked = on;
    }
}
