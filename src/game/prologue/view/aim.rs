//! Onde se mira. Com o mouse é um raio: primeiro procura um corpo, depois o terreno.
//! No controle a alavanca dá a direção, e a mira gruda no que faz sentido ali. Sem
//! alavanca, vale o inimigo por perto e o que está na frente de quem anda.
use crate::game::{
    prologue::game::Game,
    rules::{
        DIVE, Foe, Kind, Limb, MINE, Phase, RUDEUS, Who,
        boiler::Act,
        facing,
        land::{CELL, EYE, SCALE, STEP, Tile},
        parts::Part,
        spell::{Effect, Form, Gem, Node, Spell},
    },
};
use bevy::prelude::*;
use std::sync::Arc;

/// Dá para mirar neste inimigo? A Fornalha só entra quando está à mostra.
fn bare(g: &Game, f: &Foe) -> bool {
    let w = &g.world;
    let shut = f.limb == Some(Limb::Furnace) && w.boiler.as_ref().is_some_and(|b| !b.exposed(w));
    f.ready() && !shut
}

// ---------- mouse ----------
/// Quem a mira pode pegar, e a que distância do raio, em passos.
pub fn body_at(g: &Game, ray: Ray3d, me: usize) -> Option<(Who, Vec3)> {
    let w = &g.world;
    let near = |p: Vec3, r: f32| {
        let to = p * SCALE - ray.origin;
        let along = to.dot(*ray.direction);
        let off = (to - *ray.direction * along).length() / SCALE;
        (off < r).then_some((off / r, along))
    };
    let mut best: Option<(f32, Who, Vec3)> = None;
    let mut offer = |score: Option<(f32, f32)>, who, p| {
        if let Some((s, _)) = score
            && best.as_ref().is_none_or(|b| s < b.0)
        {
            best = Some((s, who, p));
        }
    };
    for f in w.foes.iter().filter(|f| bare(g, f)) {
        let p = f.chest();
        offer(near(p, f.r + 0.28), Who::Foe(f.id), p);
    }
    let i = 1 - me;
    let h = &w.heroes[i];
    if h.ride.is_none() && h.down <= 0. {
        let p = h.pos() + Vec3::Y * 0.75;
        offer(near(p, 0.42), Who::Hero(i), p);
    }
    for m in w.machines.iter().filter(|m| !w.fleeing || m.panic > 0.) {
        let p = m.pos() + Vec3::Y * 0.5;
        offer(near(p, m.radius * 0.8), Who::Machine(m.id), p);
    }
    best.map(|b| (b.1, b.2))
}

/// Primeiro ponto do terreno que o raio toca, em passos.
pub fn ground_at(g: &Game, ray: Ray3d, me: usize) -> Option<Vec3> {
    let land = &g.world.land;
    let mut t = 6.;
    while t < 110. {
        let p = ray.get_point(t);
        let q = p / SCALE;
        if let Some(c) = land.cell(q.xz()) {
            let deck = c.deck.map(|d| d * SCALE);
            // A pedra em pé se mira pelo corpo inteiro.
            let top = match c.tile {
                Tile::Leaning => c.barrier(),
                _ => c.top,
            };
            if p.y <= top * SCALE || deck.is_some_and(|d| p.y <= d && p.y > d - 0.5) {
                return Some(q);
            }
        }
        if p.y < -14. {
            break;
        }
        t += 0.08;
    }
    // No abismo, vale a altura de quem mira.
    let feet = g.world.heroes[me].feet() * SCALE;
    let k = (feet - ray.origin.y) / ray.direction.y;
    (k > 0.).then(|| ray.get_point(k) / SCALE)
}

/// A magia voa na altura da mão. Num chão da altura de quem lança, vale onde o raio
/// cruza essa altura: mirando o próprio chão, ela passaria acima do cursor. Num ponto bem
/// mais alto ou mais baixo ela sobe ou desce até lá, e vale ele mesmo.
pub fn level(g: &Game, ray: Ray3d, me: usize, at: Vec3) -> Vec3 {
    let feet = g.world.heroes[me].feet();
    let k = ((feet + EYE) * SCALE - ray.origin.y) / ray.direction.y;
    if (at.y - feet).abs() > STEP * 0.6 || !k.is_finite() || k <= 0. {
        return at;
    }
    let p = ray.get_point(k) / SCALE;
    Vec3::new(p.x, at.y, p.z)
}

// ---------- controle ----------
/// O que a mira do controle pegou.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub at: Vec3,
    pub on: Option<Who>,
    /// Pedaço do cenário que reage a esta magia.
    pub scenery: bool,
}

/// Até onde a alavanca acha um inimigo, e até onde a mira solta procura um sozinha.
const LONG: f32 = 13.;
const SHORT: f32 = 9.;
/// Na fuga ela vem de longe, atrás do carro.
const CHASE: f32 = 30.;
/// Quão longe o cenário puxa a mira.
const REACH: f32 = 10.;
/// Sem nada para pegar, a magia vai a esta distância.
const AHEAD: f32 = 5.;

/// Peso de um alvo: perto ganha, e fora da direção custa.
fn weigh(d: f32, off: f32) -> f32 {
    d * (1.6 - off)
}

/// Um inimigo na mira do controle.
#[derive(Clone, Copy, Debug)]
pub struct Prey {
    pub id: u32,
    pub at: Vec3,
    /// Está de pé e à vista. Quem dorme ou se esconde perde a vez para o cenário.
    ready: bool,
}

/// O inimigo em que a mira do controle gruda. `look` é a direção da alavanca, e `front`
/// para onde se vai ou se olha.
pub fn foe(g: &Game, i: usize, look: Option<Vec2>, front: Vec2) -> Option<Prey> {
    let w = &g.world;
    let me = &w.heroes[i];
    let eye = me.pos() + Vec3::Y * EYE;
    let far = match look {
        _ if w.fleeing => CHASE,
        Some(_) => LONG,
        None => SHORT,
    };
    let dir = look.unwrap_or(front);
    let held = w.boiler.as_ref().filter(|b| b.act == Act::Held);
    let held = held.map(|b| b.hands[b.arm].part);
    w.foes
        .iter()
        .filter(|f| bare(g, f))
        .filter_map(|f| {
            let to = f.at - me.at;
            let d = to.length();
            // Na fuga a frente do carro é a pista, e o perigo vem de trás.
            let blind = w.fleeing && look.is_none();
            let off = if blind { 0. } else { dir.dot(to / d.max(0.01)) };
            // Barril e quem dorme só entram na mira de quem aponta para eles.
            let calm = f.kind == Kind::Barrel || f.asleep;
            let seen = look.is_none() && !calm || off > 0.9;
            // Atrás do muro só se não houver outro.
            let clear = w.land.clear(eye, f.chest());
            let hidden = if clear { 1. } else { 3. };
            // A chance que some logo: a Fornalha aberta ou, com ela presa, o braço.
            let open = held.map_or(f.limb == Some(Limb::Furnace), |id| id == f.id);
            let prize = if open { 0.5 } else { 1. };
            let prey = Prey {
                id: f.id,
                at: f.chest(),
                ready: clear && !calm,
            };
            // Quem já está na mira só sai por alguém bem melhor, para ela não piscar.
            let kept = g.orders.on[i] == Some(Who::Foe(f.id));
            let kept = if kept { 0.75 } else { 1. };
            (d < far && seen).then_some((weigh(d, off) * hidden * prize * kept, prey))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|p| p.1)
}

/// Este bloco muda se a magia encostar nele?
fn reacts(g: &Game, i: usize, n: &Node) -> bool {
    let land = &g.world.land;
    let c = &land.cells[i];
    let (e, two) = (n.effect, |a, b| n.dose.of(a) >= 2 && n.dose.of(b) >= 2);
    let burns = e.hot() && land.catches(i);
    match c.tile {
        Tile::Root => burns || e == Effect::Shards,
        Tile::Cracked | Tile::Leaning => e == Effect::Blast,
        Tile::Loose => e == Effect::Earth && c.soil.is_some_and(|s| s.since.is_none()),
        Tile::Vane => matches!(e, Effect::Air | Effect::Blast) && land.spun.is_none(),
        Tile::River => match e {
            Effect::Ice => c.over.is_none(),
            Effect::Roots => c.over.is_none(),
            Effect::Magma => c.over.is_none() && two(Gem::Fire, Gem::Earth),
            Effect::Earth => c.over.is_none() && two(Gem::Earth, Gem::Earth),
            // A ponte de raízes queima, mas ninguém quer isso sem apontar.
            _ => false,
        },
        _ => burns || e.cold() && c.fire > 0.,
    }
}

/// O pedaço do cenário, mais ou menos nesta direção, que reage à magia.
fn scenery(g: &Game, i: usize, dir: Vec2, wide: f32, spell: &Spell) -> Option<(f32, Vec3)> {
    let w = &g.world;
    let me = &w.heroes[i];
    let eye = me.pos() + Vec3::Y * EYE;
    let r = (REACH / CELL) as i32;
    let c = (me.at / CELL).floor().as_ivec2();
    // O Dardo passa por cima da beirada e mergulha: a casa funda, como a estrada
    // afundada, não precisa estar à vista.
    let darts = spell.roots.iter().any(|n| n.form == Form::Dart);
    let dives = |k: usize| {
        let p = w.land.spot(k);
        let deep = w.land.cells[k].top < me.feet() - STEP * 0.6;
        darts && deep && !w.land.solid(k) && w.land.clear(eye, Vec3::new(p.x, eye.y, p.y))
    };
    // Mergulhando ele ainda avança um pouco, e tem de cair no mesmo trecho.
    let patch = |k: usize| w.land.cells[k].soil.map(|s| s.patch);
    let slips = |k: usize, way: Vec2| {
        let fall = way * (eye.y - w.land.cells[k].top) / DIVE;
        darts
            && patch(k).is_some()
            && w.land.find(w.land.spot(k) + fall).and_then(patch) != patch(k)
    };
    let mut best: Option<(f32, usize)> = None;
    for y in -r..=r {
        for x in -r..=r {
            let Some(k) = w.land.index(c.x + x, c.y + y) else {
                continue;
            };
            let to = w.land.spot(k) - me.at;
            let d = to.length();
            let off = dir.dot(to / d.max(0.01));
            // Colado nele, qualquer lado serve.
            if d > REACH || off < wide && d > 0.9 {
                continue;
            }
            let slip = if slips(k, to / d.max(0.01)) { 10. } else { 0. };
            let score = (1. - off) * 20. + d * 0.35 + slip;
            if best.is_some_and(|b| b.0 <= score)
                || !spell.roots.iter().any(|n| reacts(g, k, n))
                || !(w.land.reaches(eye, k) || dives(k))
            {
                continue;
            }
            best = Some((score, k));
        }
    }
    best.map(|(score, k)| {
        let (p, top) = (w.land.spot(k), w.land.cells[k].top);
        // Parede se mira na altura do peito, e chão no próprio chão. A terra fofa, um
        // pouco abaixo, para o Dardo entrar nela em vez de passar rente.
        let up = match w.land.cells[k].tile {
            Tile::Loose => -0.45,
            _ if w.land.solid(k) => 0.5,
            _ => 0.,
        };
        (score, Vec3::new(p.x, top + up, p.y))
    })
}

/// Reto em frente, até o primeiro muro.
fn ahead(g: &Game, i: usize, dir: Vec2) -> Vec3 {
    let me = &g.world.heroes[i];
    let mut at = me.at;
    for k in 1..=20 {
        let next = me.at + dir * AHEAD * k as f32 / 20.;
        at = next;
        if g.world
            .land
            .find(next)
            .is_none_or(|c| g.world.land.solid(c))
        {
            break;
        }
    }
    Vec3::new(at.x, me.feet(), at.y)
}

/// Com a Caldeira bebendo, gelo e raiz só servem na mão que está na água: a magia que já
/// ia nela vai ali.
fn straw(g: &Game, spell: &Spell, prey: Prey) -> Prey {
    let w = &g.world;
    let grips = |n: &Arc<Node>| matches!(n.effect, Effect::Ice | Effect::Roots);
    let hand = w
        .boiler
        .as_ref()
        .filter(|b| b.sipping() && spell.roots.iter().any(grips))
        .filter(|_| w.foe(prey.id).is_some_and(|f| f.limb.is_some()))
        .and_then(|b| w.foe(b.hands[b.arm].part));
    hand.map_or(prey, |f| Prey {
        id: f.id,
        at: f.chest(),
        ..prey
    })
}

/// Para onde vai uma magia saída do controle. `look` é a alavanca da mira, quando está
/// inclinada, e `front` a frente de quem joga.
pub fn cast(g: &Game, i: usize, look: Option<Vec2>, front: Vec2, spell: &Spell) -> Shot {
    let w = &g.world;
    let me = &w.heroes[i];
    let prey = foe(g, i, look, front).map(|p| straw(g, spell, p));
    let hit = |p: Prey| Shot {
        at: p.at,
        on: Some(Who::Foe(p.id)),
        scenery: false,
    };
    let wide = if look.is_some() { 0.9 } else { 0.7 };
    let dir = look.unwrap_or(front);
    let place = scenery(g, i, dir, wide, spell);
    let land = place.map(|(_, at)| Shot {
        at,
        on: None,
        scenery: true,
    });
    // Na fuga a terra afundada à frente não espera, e a Caldeira continua lá.
    if let Some(shot) = land.filter(|_| w.fleeing && look.is_none()) {
        return shot;
    }
    if let Some(p) = prey.filter(|p| p.ready || land.is_none()) {
        return hit(p);
    }
    // Quem aponta também acha o parceiro e as máquinas. O cenário vem primeiro.
    if let Some(dir) = look {
        let offer = |p: Vec2| {
            let to = p - me.at;
            let d = to.length();
            let off = dir.dot(to / d.max(0.01));
            (d < REACH && off > 0.95).then_some((1. - off) * 20. + d * 0.35 + 1.)
        };
        let him = &w.heroes[RUDEUS];
        let ally = (i == MINE && him.ride.is_none() && him.down <= 0.)
            .then(|| offer(him.at))
            .flatten()
            .map(|s| (s, Who::Hero(RUDEUS), him.pos() + Vec3::Y * 0.75));
        let cars = w
            .machines
            .iter()
            .filter(|m| m.phase == Phase::Live && !w.fleeing && me.ride != Some(m.id))
            .filter_map(|m| Some((offer(m.at)?, Who::Machine(m.id), m.pos() + Vec3::Y * 0.5)));
        let best = cars.chain(ally).min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((s, who, at)) = best
            && place.is_none_or(|p| s < p.0)
        {
            return Shot {
                at,
                on: Some(who),
                scenery: false,
            };
        }
    }
    if let Some(shot) = land {
        return shot;
    }
    let empty = Shot {
        at: ahead(g, i, dir),
        on: None,
        scenery: false,
    };
    // Sem alvo nenhum, a magia fica em casa: no Relicário da máquina em que se está ou, no
    // pedido do Rudeus, no martelo dele.
    let vault = |id: u32| w.machine(id).is_some_and(|m| m.holds(Part::Reliquary));
    let home = match me.ride {
        _ if look.is_some() || w.fleeing => None,
        Some(id) => vault(id).then_some(Who::Machine(id)),
        None => (i == RUDEUS).then_some(Who::Hero(RUDEUS)),
    };
    home.map_or(empty, |on| Shot {
        at: me.pos() + Vec3::Y * 0.75,
        on: Some(on),
        scenery: false,
    })
}

/// Em quem o Rudeus se vira para bater ou se proteger, sem precisar mirar.
pub fn swing(g: &Game, guard: bool) -> Option<Vec2> {
    let w = &g.world;
    let me = &w.heroes[RUDEUS];
    w.foes
        .iter()
        .filter(|f| bare(g, f) && !f.asleep && f.kind != Kind::Barrel)
        .filter_map(|f| {
            let to = f.at - me.at;
            let d = to.length() - f.r;
            let off = me.dir.dot(to.normalize_or_zero());
            let (far, tall) = if guard { (7., 3.) } else { (1.9, 1.2) };
            // Golpe que já vem vindo chama o escudo.
            let soon = if guard && f.windup > 0. { 0.3 } else { 1. };
            let ok = d < far && (f.feet() - me.feet()).abs() < tall;
            ok.then_some((weigh(d.max(0.1), off) * soon, to))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, to)| to.normalize_or(me.dir))
}

/// A frente de quem não está andando: no carro, é a do carro.
pub fn front(g: &Game, i: usize) -> Vec2 {
    let h = &g.world.heroes[i];
    let car = h.ride.and_then(|id| g.world.machine(id));
    car.map_or(h.dir, |m| facing(m.angle))
}
