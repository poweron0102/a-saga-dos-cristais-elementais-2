//! As regras do prólogo como simulação pura: um [`World`] com vetores e números,
//! passo fixo de 60 por segundo e uma fila de [`Cue`] que a tela lê e esvazia.
//! Nada aqui depende da engine além dos vetores.
//!
//! Vem dos protótipos do navegador, com a altura por cima. `Vec2` é sempre o plano
//! do chão: `x` para o leste e `y` para o sul. Frente é o norte, `-y`.
pub mod boiler;
mod cast;
mod feats;
mod foe;
pub mod hammer;
mod hero;
pub mod land;
pub mod machine;
pub mod parts;
pub mod spell;
#[cfg(test)]
mod tests;

pub use boiler::Boiler;
#[allow(unused_imports)]
pub use cast::{Cast, DIVE, Shape};
pub use feats::Feat;
pub use foe::{Foe, Kind, Limb};
pub use hero::{HEAL_WAIT, Hero};
pub use land::Land;
pub use machine::{Machine, Phase};

use bevy::prelude::*;
use land::*;
use parts::{Key, Limits, Part};
use spell::{Dose, Effect, Node, Spell};
use std::sync::Arc;

/// Um passo da simulação.
pub const TICK: f32 = 1. / 60.;
pub const GRAVITY: f32 = 24.;
/// Lado de uma peça de máquina.
pub const BLOCK: f32 = 0.62;
pub const RUDEUS: usize = 0;
pub const MINE: usize = 1;

/// Vira `v` em torno do eixo de altura, como a rotação Y da engine.
pub fn turn(v: Vec2, a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    Vec2::new(v.x * c + v.y * s, -v.x * s + v.y * c)
}
/// Ângulo de quem olha para `d`.
pub fn angle_of(d: Vec2) -> f32 {
    (-d.x).atan2(-d.y)
}
pub fn facing(a: f32) -> Vec2 {
    -Vec2::new(a.sin(), a.cos())
}
/// Diferença entre dois ângulos, de -π a π.
pub fn gap(a: f32, b: f32) -> f32 {
    let d = a - b;
    d.sin().atan2(d.cos())
}
pub(super) fn unit(v: Vec2) -> Vec2 {
    v / v.length().max(1e-4)
}
/// Caminha de `a` até `b` numa fração `k`, sem passar do ponto.
pub(super) fn ease(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k.min(1.)
}

#[derive(Clone, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed | 1)
    }
    /// De 0 a 1.
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    /// De -1 a 1.
    pub fn swing(&mut self) -> f32 {
        self.next() * 2. - 1.
    }
}

/// A dificuldade inteira. Ninguém mais guarda número de dificuldade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rigor {
    /// Dano que a dupla recebe.
    pub damage: f32,
    /// Vida de inimigos e chefes.
    pub hp: f32,
    /// Quantos vêm em cada leva.
    pub crowd: f32,
    /// Quanto dura a marca vermelha.
    pub notice: f32,
    /// Quanto as peças das máquinas estragam.
    pub wreck: f32,
    /// Pressa da Caldeira na fuga.
    pub chase: f32,
}

impl Rigor {
    pub const EASY: Self = Self {
        damage: 1.,
        hp: 1.,
        crowd: 1.,
        notice: 1.,
        wreck: 0.55,
        chase: 1.,
    };
    pub const NORMAL: Self = Self {
        damage: 1.4,
        hp: 1.25,
        crowd: 1.2,
        notice: 0.85,
        wreck: 1.,
        chase: 1.25,
    };
    pub const HARD: Self = Self {
        damage: 1.9,
        hp: 1.5,
        crowd: 1.4,
        notice: 0.7,
        wreck: 1.7,
        chase: 1.4,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Who {
    Hero(usize),
    Foe(u32),
    Machine(u32),
    Piece(u32, Key),
}

/// De que jeito a pancada chegou.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    Cut,
    Impact,
    Shot,
    Fire,
    Magic,
    Fall,
    Spike,
    Blast,
    Pit,
    River,
}

/// Uma pancada: quanto, como e de que lado.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub damage: f32,
    pub mode: Mode,
    pub dir: Option<Vec2>,
    /// Não vira número nem som.
    pub quiet: bool,
}

impl Hit {
    pub fn new(damage: f32, mode: Mode) -> Self {
        Self {
            damage,
            mode,
            dir: None,
            quiet: false,
        }
    }
    pub fn along(mut self, dir: Vec2) -> Self {
        self.dir = Some(dir);
        self
    }
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }
}

/// O que aconteceu, para a tela e o som. As alturas são absolutas.
#[derive(Clone, Debug)]
pub enum Cue {
    // Magia
    Conjure(Vec3, Effect),
    Burst(Vec3, Effect),
    Infuse(usize, Effect),
    Ignite(Vec3),
    Douse(Vec3),
    Melt(Vec3),
    Bridge(Vec3, Effect),
    /// A travessia estala sob peso.
    Creak(Vec3),
    Collapse(Vec3),
    Crumble(Vec3),
    /// A terra fofa sobe.
    Heave(Vec3),
    Cut(Vec3),
    // Terreno e quedas
    Plate(Vec3),
    Gate(Vec3),
    /// O moinho pegou vento.
    Mill(Vec3),
    Splash(Vec3),
    Abyss(Vec3),
    Back(Vec3),
    Portal(Vec3),
    // Pancadas
    Spark(Vec3),
    /// Metal que não cede.
    Clink(Vec3),
    Thump(Vec3, f32),
    Crash(Vec3, f32),
    Shatter(Vec3),
    Freeze(Vec3),
    Flare(Vec3, Vec3),
    Boom {
        at: Vec3,
        r: f32,
        effect: Option<Effect>,
    },
    Impale(Vec3),
    Stomp(Vec3, f32),
    Toss(Vec3),
    Hurt {
        foe: u32,
        at: Vec3,
        damage: f32,
        boss: bool,
        dead: bool,
    },
    Died {
        foe: u32,
        kind: Kind,
        at: Vec3,
        mode: Mode,
    },
    Woke(Vec3),
    // Heróis
    HeroHurt(usize, Vec3, f32),
    HeroDown(usize, Vec3),
    HeroUp(usize, Vec3),
    Heal(usize, Vec3),
    Dodge(Vec3),
    Whoosh(Vec3),
    /// Golpe do martelo que acertou: qual dos três, e se pegou em alguém.
    Blow(Vec3, usize, bool),
    /// O escudo devolveu um ataque, para este lado.
    Parry(Vec3, Vec2),
    Picked(u32, Vec3),
    // Máquinas
    Summon(u32),
    Landed(Vec3, f32),
    Recall {
        slot: Option<usize>,
        /// Trocada por outra do mesmo projeto.
        swap: bool,
        health: f32,
        blocks: Vec<(Part, Vec3)>,
    },
    MachineLost {
        slot: Option<usize>,
    },
    Mounted(usize),
    /// A magia escorreu da máquina.
    Slipped(Vec3, Effect),
    Dented(Vec3, u8),
    Dropped(Vec3),
    Scrap {
        part: Part,
        at: Vec3,
        vel: Vec3,
        angle: f32,
        size: f32,
    },
    Panic(u32),
    Saved(u32),
    Mended(Vec3),
    Rebuilt(Vec3),
    Revived(u32),
    Slice(Vec3, Vec2),
    Filled(u32, Effect),
    /// A magia se gastou só para abrir o Relicário.
    Spent(Vec3, Effect),
    Emptied(Vec3),
    // Caldeira
    Grabbed(Vec3, Effect),
    Choked(Vec3),
    PartLost(Limb, Vec3),
    BossPanic(Vec3),
    BossDown(Vec3),
    MouthOpen(Vec3),
    /// Ela vai atacar: onde brilha, e se é com água.
    Warn(Vec3, bool),
    Gulp(Vec3),
    Drank(Vec3),
    Dust(Vec3, f32),
    Hurl {
        from: Vec3,
        to: Vec3,
        lasts: f32,
        /// Brasa, e não pedra.
        hot: bool,
    },
    /// A Mine quebrou a pedra no ar.
    Swatted(Vec3),
    /// Aconteceu uma façanha.
    Feat(Feat),
}

/// Marca vermelha no chão, que enche até a pancada.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Circle { r: f32 },
    Cone { r: f32, half: f32 },
    Strip { long: f32, wide: f32 },
}

#[derive(Clone, Copy, Debug)]
pub struct Notice {
    pub id: u32,
    pub mark: Mark,
    pub at: Vec2,
    pub angle: f32,
    pub t: f32,
    pub lasts: f32,
}

impl Notice {
    /// O ponto está dentro da marca, com uma folga?
    pub fn holds(&self, p: Vec2, slack: f32) -> bool {
        let to = p - self.at;
        let front = facing(self.angle);
        let along = to.dot(front);
        match self.mark {
            Mark::Circle { r } => to.length() < r + slack,
            Mark::Cone { r, half } => {
                let d = to.length();
                d < r + slack && (d < 0.6 || along / d > (half + slack * 0.3).cos())
            }
            Mark::Strip { long, wide } => {
                along > -1. && along < long + slack && to.perp_dot(front).abs() < wide / 2. + slack
            }
        }
    }
}

/// Um lugar no chão com alguma coisa para pegar.
#[derive(Clone, Copy, Debug)]
pub struct Item {
    pub id: u32,
    pub at: Vec2,
    pub y: f32,
    pub chest: bool,
    /// Baú do outro lado, que ninguém alcança ainda.
    pub locked: bool,
    pub t: f32,
}

#[derive(Clone, Debug)]
pub struct Stone {
    pub at: Vec2,
    /// Altura absoluta.
    pub y: f32,
    pub vel: Vec2,
    pub vy: f32,
    pub left: f32,
    pub damage: f32,
    /// Devolvida pelo escudo: agora fere inimigo.
    pub back: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    pub t: f32,
    pub kind: Kind,
    pub at: Vec2,
    /// A que distância desse ponto ele pode aparecer, em passos.
    pub spread: f32,
}

/// O que a dupla ganhou para sempre. Cada número é um nível.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Boons {
    /// 10% a mais de vida para os dois.
    pub life: u32,
    /// 15 a mais de mana, e 1,5 a mais por segundo.
    pub mana: u32,
    /// 10% a mais de dano em tudo. Por dentro, o inimigo nasce com menos vida.
    pub force: u32,
    /// 2 a mais de Carga por máquina e 4 a mais em campo.
    pub load: u32,
}

pub(super) type Later = Box<dyn FnOnce(&mut World) + Send + Sync>;

/// A área que uma pancada do chefe atinge.
pub(super) struct Smash {
    pub damage: f32,
    pub wreck: f32,
    pub push: f32,
    pub at: Vec2,
    /// Não fere os próprios ratos.
    pub spare: bool,
}

pub struct World {
    pub land: Land,
    pub time: f32,
    pub mana: f32,
    pub rigor: Rigor,
    pub limits: Limits,
    boons: Boons,
    pub heroes: [Hero; 2],
    pub foes: Vec<Foe>,
    pub machines: Vec<Machine>,
    pub casts: Vec<Cast>,
    pub stones: Vec<Stone>,
    pub notices: Vec<Notice>,
    pub items: Vec<Item>,
    pub arrivals: Vec<Arrival>,
    pub boiler: Option<Boiler>,
    pub cues: Vec<Cue>,
    /// Segundos sem inimigo por perto.
    pub calm: f32,
    /// Na fuga ninguém desce do carro e a Caldeira corre atrás.
    pub fleeing: bool,
    /// Durante as cenas: nem a dupla nem as máquinas se machucam.
    pub immortal: bool,
    /// Enquanto vale, só magia pedida pelo jogador acende raiz.
    pub keep_roots: bool,
    /// Quando o jogador pediu a última magia.
    pub asked: f32,
    /// Alguma raiz já pegou fogo.
    pub burned: bool,
    /// Quantos caíram de cada jeito.
    pub falls: std::collections::HashMap<Mode, u32>,
    /// Quando cada um dos últimos foi cortado.
    cuts: Vec<f32>,
    /// Um barril está estourando agora.
    bursting: bool,
    /// Quem age agora é uma máquina sem ninguém nela.
    unmanned: bool,
    pub rng: Rng,
    pub(super) echoes: Vec<(f32, Arc<Node>, cast::Origin)>,
    later: Vec<(f32, Later)>,
    /// Distância até a dupla e as máquinas, para os inimigos.
    prey: Field,
    /// O pedaço do mapa que está andando, em passos. Ver [`REACH`].
    zone: Rect,
    replan: f32,
    ids: u32,
    pub(super) spells: u32,
}

impl World {
    pub fn new(land: Land, rigor: Rigor) -> Self {
        let spot = |c| land.mark(c);
        let heroes = [
            Hero::new(RUDEUS, spot('r'), &land),
            Hero::new(MINE, spot('m'), &land),
        ];
        let mut world = Self {
            time: 0.,
            mana: 100.,
            rigor,
            limits: Limits::PROLOGUE,
            boons: default(),
            heroes,
            foes: vec![],
            machines: vec![],
            casts: vec![],
            stones: vec![],
            notices: vec![],
            items: vec![],
            arrivals: vec![],
            boiler: None,
            cues: vec![],
            calm: 0.,
            fleeing: false,
            immortal: false,
            keep_roots: false,
            asked: -9.,
            burned: false,
            falls: default(),
            cuts: vec![],
            bursting: false,
            unmanned: false,
            rng: Rng::new(0x5eed_1234),
            echoes: vec![],
            later: vec![],
            prey: default(),
            zone: default(),
            replan: 0.,
            ids: 0,
            spells: 0,
            land,
        };
        world.zone = world.surround();
        for at in world.land.all('E').to_vec() {
            let id = world.spawn(Kind::Barrel, at);
            world.foe_mut(id).unwrap().born = 0.;
        }
        world
    }

    /// Passa a valer o que a dupla ganhou. Quem ganha vida já fica com ela cheia na parte
    /// nova.
    pub fn empower(&mut self, b: Boons) {
        let mana = self.mana_max();
        self.boons = b;
        self.mana += (self.mana_max() - mana).max(0.);
        let Limits { project, field } = Limits::PROLOGUE;
        self.limits = Limits {
            project: project + 2 * b.load,
            field: field + 4 * b.load,
        };
        let max = 100. * (1. + 0.1 * b.life as f32);
        for h in &mut self.heroes {
            h.hp = if h.down > 0. {
                h.hp
            } else {
                h.hp + (max - h.max).max(0.)
            }
            .min(max);
            h.max = max;
        }
    }
    pub fn mana_max(&self) -> f32 {
        100. + 15. * self.boons.mana as f32
    }
    /// Vida de quem nasce agora, em partes da que está na ficha dele.
    pub(super) fn toughness(&self) -> f32 {
        self.rigor.hp / (1. + 0.1 * self.boons.force as f32)
    }

    pub fn id(&mut self) -> u32 {
        self.ids += 1;
        self.ids
    }
    pub fn cue(&mut self, cue: Cue) {
        self.cues.push(cue);
    }
    pub fn after(&mut self, t: f32, f: impl FnOnce(&mut Self) + Send + Sync + 'static) {
        self.later.push((t, Box::new(f)));
    }
    /// Ponto do chão em 3D, `up` acima dele.
    pub fn ground(&self, p: Vec2, up: f32) -> Vec3 {
        let y = self
            .heroes
            .iter()
            .map(|h| h.ground)
            .fold(f32::NEG_INFINITY, f32::max);
        Vec3::new(p.x, self.land.floor(p, y + STEP) + up, p.y)
    }

    // ---------- achar gente ----------
    /// Lugar do inimigo na lista. Ela só cresce pelo fim e os números só sobem,
    /// então está sempre em ordem.
    pub(super) fn foe_index(&self, id: u32) -> Option<usize> {
        self.foes.binary_search_by_key(&id, |f| f.id).ok()
    }
    pub fn foe(&self, id: u32) -> Option<&Foe> {
        self.foe_index(id).map(|k| &self.foes[k])
    }
    pub fn foe_mut(&mut self, id: u32) -> Option<&mut Foe> {
        self.foe_index(id).map(|k| &mut self.foes[k])
    }
    fn surround(&self) -> Rect {
        let [a, b] = &self.heroes;
        Rect::from_corners(a.at, b.at).inflate(REACH)
    }
    /// Inimigos perto da dupla, que são os que andam e aparecem. As partes do chefe
    /// vão sempre junto com ele.
    pub fn around_us(&self) -> impl Iterator<Item = &Foe> {
        self.foes
            .iter()
            .filter(|f| f.limb.is_some() || self.zone.contains(f.at))
    }
    pub fn machine(&self, id: u32) -> Option<&Machine> {
        self.machines.iter().find(|m| m.id == id)
    }
    pub fn machine_mut(&mut self, id: u32) -> Option<&mut Machine> {
        self.machines.iter_mut().find(|m| m.id == id)
    }
    /// Inimigos que contam como luta. Quem dorme e as partes do chefe não contam.
    pub fn living(&self) -> usize {
        self.foes.iter().filter(|f| f.fights()).count()
    }
    pub fn fighting(&self) -> bool {
        !self.arrivals.is_empty() || self.around_us().any(|f| f.fights())
    }
    pub fn near(&self, p: Vec2, r: f32) -> bool {
        self.heroes
            .iter()
            .any(|h| h.down <= 0. && h.at.distance(p) < r)
    }
    /// Onde alguém está, com os pés em altura absoluta, e para onde olha.
    pub fn place(&self, who: Who) -> Option<(Vec2, f32, Vec2)> {
        match who {
            Who::Hero(i) => {
                let h = &self.heroes[i];
                Some((h.at, h.feet(), h.dir))
            }
            Who::Foe(id) => self.foe(id).map(|f| (f.at, f.feet(), facing(f.angle))),
            Who::Machine(id) => self
                .machine(id)
                .map(|m| (m.at, m.ground + m.y, facing(m.angle))),
            Who::Piece(id, key) => {
                let m = self.machine(id)?;
                let b = m.blocks.iter().find(|b| b.key == key)?;
                Some((b.at, m.ground + m.y, b.dir))
            }
        }
    }

    // ---------- terreno ----------
    /// Abre os portões de um tipo num pedaço do mapa.
    pub fn open(&mut self, tile: Tile, area: Area) {
        let cells: Vec<usize> = self
            .land
            .within(area)
            .filter(|&i| self.land.cells[i].tile == tile)
            .collect();
        let Some(&first) = cells.first() else {
            return;
        };
        let last = *cells.last().unwrap();
        for i in cells {
            self.land.cells[i].tile = Tile::Floor;
        }
        self.land.changed();
        let middle = (self.land.spot(first) + self.land.spot(last)) / 2.;
        let at = self.ground(middle, 0.);
        self.cue(Cue::Gate(at));
    }
    /// Fecha a passagem com um portão ou um desabamento.
    pub fn shut(&mut self, tile: Tile, area: Area) {
        for i in self.land.within(area) {
            self.land.cells[i].tile = tile;
        }
        self.land.changed();
    }

    fn cell_at(&self, i: usize, up: f32) -> Vec3 {
        let p = self.land.spot(i);
        Vec3::new(p.x, self.land.cells[i].top + up, p.y)
    }

    pub(super) fn light(&mut self, i: usize) {
        if self.keep_roots && self.time - self.asked >= 4. {
            return;
        }
        self.land.burn(i);
        self.burned = true;
        let at = self.cell_at(i, 0.);
        self.cue(Cue::Ignite(at));
        let near = self.land.spot(i);
        let barrels: Vec<u32> = self
            .foes
            .iter_mut()
            .filter(|f| f.kind == Kind::Barrel && !f.dead && !f.fuse && f.at.distance(near) < 1.5)
            .map(|f| {
                f.fuse = true;
                f.id
            })
            .collect();
        for id in barrels {
            self.after(0.5, move |w| w.burst_barrel(id));
        }
    }

    /// Derruba a parede rachada inteira, de vizinho em vizinho.
    pub fn crumble(&mut self, i: usize) {
        let mut queue = vec![i];
        while let Some(i) = queue.pop() {
            if self.land.cells[i].tile != Tile::Cracked {
                continue;
            }
            self.land.cells[i].tile = Tile::Floor;
            let at = self.cell_at(i, 0.5);
            self.cue(Cue::Crumble(at));
            let (a, b) = self.land.column(i);
            for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                queue.extend(self.land.index(a + x, b + y));
            }
        }
        self.land.changed();
    }

    /// Terra fofa sobe, com tudo o que é do mesmo trecho.
    pub fn heave(&mut self, i: usize) {
        if self.land.cells[i].soil.is_none_or(|s| s.since.is_some()) {
            return;
        }
        // Na fuga não há tempo a perder.
        let slow = if self.fleeing { 0.03 } else { 0.09 };
        for (k, d) in self.land.patch(i) {
            let wait = d * slow;
            self.land.heave(k, wait);
            self.after(wait, move |w| {
                let at = w.cell_at(k, 0.);
                w.cue(Cue::Heave(at));
            });
        }
    }

    /// Quebra o pé da pedra alta, e ela tomba sobre o vão.
    pub fn topple(&mut self, i: usize) {
        let (x, y) = self.land.column(i);
        let now = self.land.time;
        let Some(k) =
            (self.land.leans.iter()).position(|l| l.since.is_none() && l.base.holds(x, y))
        else {
            return;
        };
        self.land.leans[k].since = Some(now);
        for i in self.land.within(self.land.leans[k].base) {
            let at = self.cell_at(i, 0.3);
            self.cue(Cue::Crumble(at));
        }
        self.after(land::TUMBLE, move |w| {
            let under = w.land.lay_down(k);
            let at = w.land.spot(under[under.len() / 2]);
            let smash = Smash {
                damage: 20.,
                wreck: 20.,
                push: 5.,
                at,
                spare: false,
            };
            let Lean { lie, .. } = w.land.leans[k];
            let spot = lie.low.as_vec2() * CELL;
            let shade = Rect::from_corners(spot, spot + lie.size.as_vec2() * CELL);
            w.smash(|p| shade.contains(p), smash);
            w.carry(&under);
            // O baque é na ponta que bate do lado de cá.
            let tip = Vec2::new(shade.max.x - CELL, shade.center().y);
            w.cue(Cue::Stomp(
                Vec3::new(tip.x, w.land.floor(tip, 99.), tip.y),
                1.6,
            ));
        });
    }

    /// O chão destas casas subiu: quem estava nelas sobe junto.
    fn carry(&mut self, cells: &[usize]) {
        let land = &self.land;
        let floor = |p: Vec2| {
            land.find(p)
                .filter(|i| cells.contains(i))
                .map(|i| land.cells[i].top)
        };
        let lift = |ground: &mut f32, y: &mut f32, top: f32| {
            (*ground, *y) = (top, (*ground + *y - top).max(0.));
        };
        for h in &mut self.heroes {
            if let Some(top) = floor(h.at).filter(|_| h.ride.is_none() && h.sinking <= 0.) {
                lift(&mut h.ground, &mut h.y, top);
            }
        }
        for f in &mut self.foes {
            if let Some(top) = floor(f.at) {
                lift(&mut f.ground, &mut f.y, top);
            }
        }
        for m in &mut self.machines {
            if let Some(top) = floor(m.at) {
                lift(&mut m.ground, &mut m.y, top);
            }
        }
        for it in &mut self.items {
            if let Some(top) = floor(it.at) {
                it.y = it.y.max(top);
            }
        }
    }

    /// Pancada em rocha rachada ou raiz seca. `hard` é a vida da casa.
    pub(super) fn chip(&mut self, i: usize, damage: f32, hard: f32) {
        let c = &mut self.land.cells[i];
        let left = c.wear.unwrap_or(hard) - damage;
        c.wear = Some(left);
        if left > 0. {
            return;
        }
        match c.tile {
            Tile::Cracked => self.crumble(i),
            Tile::Leaning => self.topple(i),
            Tile::Root => self.clear_root(i),
            _ => {}
        }
    }

    pub(super) fn clear_root(&mut self, i: usize) {
        self.land.cells[i].tile = Tile::Floor;
        self.land.changed();
        let at = self.cell_at(i, 0.4);
        self.cue(Cue::Cut(at));
    }

    /// Travessia frágil sob peso: estala por quase meio segundo e cede.
    pub(super) fn strain(&mut self, i: usize, dt: f32) {
        let at = self.cell_at(i, 0.);
        let Some(over) = &mut self.land.cells[i].over else {
            return;
        };
        if !over.kind.frail() {
            return;
        }
        if over.strain == 0. {
            self.cues.push(Cue::Creak(at));
        }
        over.strain += dt / 0.45;
        let gone = over.strain >= 1.;
        self.land.wake(i);
        if gone {
            self.land.cells[i].over = None;
            self.land.changed();
            self.cue(Cue::Collapse(at));
        }
    }

    // ---------- marcas vermelhas ----------
    pub(super) fn notice(&mut self, mark: Mark, at: Vec2, angle: f32, lasts: f32) -> u32 {
        let id = self.id();
        self.notices.push(Notice {
            id,
            mark,
            at,
            angle,
            t: 0.,
            lasts,
        });
        id
    }
    pub(super) fn move_notice(&mut self, id: u32, at: Vec2, angle: f32) {
        if let Some(n) = self.notices.iter_mut().find(|n| n.id == id) {
            (n.at, n.angle) = (at, angle);
        }
    }
    pub(super) fn drop_notice(&mut self, id: u32) {
        self.notices.retain(|n| n.id != id);
    }

    /// Fere heróis, peças e quem mais estiver no lugar errado.
    pub(super) fn smash(&mut self, inside: impl Fn(Vec2) -> bool, s: Smash) -> usize {
        let mut caught = 0;
        for i in 0..2 {
            let h = &self.heroes[i];
            if h.ride.is_some() || h.down > 0. || h.sinking > 0. || !inside(h.at) {
                continue;
            }
            let (way, hp) = (h.at - s.at, h.hp);
            self.hurt_hero(i, s.damage, way);
            if self.heroes[i].hp < hp {
                caught += 1;
                if s.push > 0. {
                    self.heroes[i].shove(unit(way), s.push);
                }
            }
        }
        for id in self.machines.iter().map(|m| m.id).collect::<Vec<_>>() {
            let Some(m) = self.machine(id) else { continue };
            let keys: Vec<Key> = m
                .blocks
                .iter()
                .filter(|b| inside(b.at))
                .map(|b| b.key)
                .collect();
            for k in &keys {
                self.hurt_block(id, *k, s.wreck);
            }
            if let Some(m) = self.machine_mut(id).filter(|_| !keys.is_empty()) {
                m.vel += unit(m.at - s.at) * s.push * 3. / m.mass;
            }
            caught += keys.len();
        }
        if !s.spare {
            let ids: Vec<u32> = self
                .foes
                .iter()
                .filter(|f| f.limb.is_none() && f.ready() && inside(f.at))
                .map(|f| f.id)
                .collect();
            for id in ids {
                self.hurt(id, Hit::new(s.damage, Mode::Impact));
                if let Some(f) = self.foe(id) {
                    let way = f.at - s.at;
                    self.fling(id, way, s.push, 3.);
                }
            }
        }
        caught
    }

    /// Estouro em volta de um ponto. Com `all`, também fere a dupla e as máquinas.
    pub(super) fn explode(&mut self, at: Vec3, r: f32, damage: f32, push: f32, all: bool) {
        self.explode_with(at, r, damage, push, all, None, None);
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn explode_with(
        &mut self,
        at: Vec3,
        r: f32,
        damage: f32,
        push: f32,
        all: bool,
        effect: Option<Effect>,
        owner: Option<u32>,
    ) {
        self.cue(Cue::Boom { at, r, effect });
        for i in self.around(at.xz(), r + 0.2) {
            match self.land.cells[i].tile {
                Tile::Cracked => self.crumble(i),
                Tile::Leaning => self.topple(i),
                Tile::Root if self.land.cells[i].fire == 0. => self.light(i),
                _ => {}
            }
        }
        for id in self.foes.iter().map(|f| f.id).collect::<Vec<_>>() {
            let Some(f) = self.foe(id).filter(|f| !f.dead) else {
                continue;
            };
            let to = f.at - at.xz();
            let d = to.length().hypot((f.feet() + 0.4 - at.y) * 0.6);
            let reach = r + f.r;
            if d > reach {
                continue;
            }
            let k = 1. - 0.55 * d / reach;
            self.hurt(id, Hit::new(damage * k, Mode::Blast));
            self.fling(id, to + Vec2::X * 0.01, push * k, push * 0.75 * k);
            if let Some(e) = effect {
                self.gauge(id, e, 1., to);
            }
        }
        if !all {
            return;
        }
        for id in self.machines.iter().map(|m| m.id).collect::<Vec<_>>() {
            if Some(id) == owner {
                continue;
            }
            let Some(m) = self.machine(id) else { continue };
            let keys: Vec<Key> = m
                .blocks
                .iter()
                .filter(|b| b.at.distance(at.xz()) < r * 0.8)
                .map(|b| b.key)
                .collect();
            for k in keys {
                self.hurt_block(id, k, damage * 0.35);
            }
        }
        for i in 0..2 {
            let h = &self.heroes[i];
            let way = h.at - at.xz();
            if way.length() < r * 0.8 && h.ride.is_none() {
                self.hurt_hero(i, 14., way);
                self.heroes[i].shove(unit(way), 7.);
            }
        }
    }

    /// Casas com o centro a menos de `r` do ponto.
    pub fn around(&self, p: Vec2, r: f32) -> Vec<usize> {
        let low = ((p - r) / CELL).floor().as_ivec2();
        let high = ((p + r) / CELL).ceil().as_ivec2();
        let mut out = vec![];
        for j in low.y..=high.y {
            for i in low.x..=high.x {
                if let Some(k) = self.land.index(i, j)
                    && self.land.spot(k).distance(p) < r
                {
                    out.push(k);
                }
            }
        }
        out
    }

    // ---------- itens ----------
    pub fn put(&mut self, at: Vec2, chest: bool, locked: bool) -> u32 {
        let id = self.id();
        let y = self.ground(at, 0.).y;
        self.items.push(Item {
            id,
            at,
            y,
            chest,
            locked,
            t: if chest { 1. } else { 0. },
        });
        id
    }
    pub fn lies(&self, item: u32) -> bool {
        self.items.iter().any(|i| i.id == item)
    }

    // ---------- passo ----------
    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.zone = self.surround();
        let gain = 15. + 1.5 * self.boons.mana as f32;
        self.mana = (self.mana + dt * gain).min(self.mana_max());
        self.replan(dt);
        self.foes.retain(|f| !f.dead);
        self.step_casts(dt);
        self.react(dt);
        for i in 0..2 {
            self.step_hero(i, dt);
        }
        for id in self.around_us().map(|f| f.id).collect::<Vec<_>>() {
            self.step_foe(id, dt);
        }
        self.press_plate();
        for k in (0..self.arrivals.len()).rev() {
            self.arrivals[k].t -= dt;
            if self.arrivals[k].t <= 0. {
                let a = self.arrivals.remove(k);
                self.arrive(a);
            }
        }
        self.collide();
        for id in self.machines.iter().map(|m| m.id).collect::<Vec<_>>() {
            self.step_machine(id, dt);
        }
        self.step_stones(dt);
        self.step_later(dt);
        for n in &mut self.notices {
            n.t += dt;
        }
        self.notices.retain(|n| n.t < n.lasts);
        if let Some(mut b) = self.boiler.take() {
            b.step(self, dt);
            self.boiler = Some(b);
        }
        self.pick_items(dt);
        self.recover(dt);
    }

    fn step_later(&mut self, dt: f32) {
        for l in &mut self.later {
            l.0 -= dt;
        }
        let (due, wait): (Vec<_>, Vec<_>) = std::mem::take(&mut self.later)
            .into_iter()
            .partition(|l| l.0 <= 0.);
        self.later = wait;
        for (_, f) in due {
            f(self);
        }
    }

    fn react(&mut self, dt: f32) {
        let (spread, gone) = self.land.age(dt);
        if !self.land.grown.is_empty() {
            let grown = std::mem::take(&mut self.land.grown);
            self.carry(&grown);
        }
        for i in spread {
            self.light(i);
        }
        for i in gone {
            let at = self.cell_at(i, 0.);
            self.cue(Cue::Melt(at));
        }
    }

    fn press_plate(&mut self) {
        if self.land.lowered.is_some() {
            return;
        }
        let Some(i) = self.heroes.iter().find_map(|h| {
            let i = self.land.find(h.at)?;
            (h.sinking <= 0. && self.land.cells[i].tile == Tile::Plate).then_some(i)
        }) else {
            return;
        };
        let end = (0..self.land.cells.len())
            .filter(|&i| self.land.cells[i].tile == Tile::Span)
            .map(|i| self.land.column(i).1)
            .max()
            .unwrap_or(0);
        self.land.lowered = Some((self.land.time, end));
        self.land.changed();
        let at = self.cell_at(i, 0.);
        self.cue(Cue::Plate(at));
    }

    /// Não há caminho a pé dali até a dupla nem até as máquinas dela.
    pub fn cut_off(&self, p: Vec2) -> bool {
        self.land.find(p).is_none_or(|i| {
            let (x, y) = self.land.column(i);
            (0..2).all(|storey| self.prey.get(x, y, storey) >= land::FAR)
        })
    }

    /// Refaz os mapas de caminho quatro vezes por segundo.
    fn replan(&mut self, dt: f32) {
        self.replan -= dt;
        if self.replan > 0. {
            return;
        }
        self.replan = 0.25;
        let land = &self.land;
        let on_foot = |i: usize| land.firm(i) && !land.solid(i);
        let prey = self
            .heroes
            .iter()
            .filter(|h| h.down <= 0. && h.ride.is_none())
            .map(|h| (h.at, h.feet()))
            .chain(self.machines.iter().map(|m| (m.at, m.ground)));
        self.prey = land.field(land.area(self.zone), prey, on_foot, STEP, false);
    }

    fn pick_items(&mut self, dt: f32) {
        for k in (0..self.items.len()).rev() {
            let it = &mut self.items[k];
            it.t += dt;
            if it.t < 0.5 || it.locked {
                continue;
            }
            let (at, y) = (it.at, it.y);
            let on_foot = self.heroes.iter().any(|h| {
                h.down <= 0.
                    && h.sinking <= 0.
                    && h.at.distance(at) < 1.
                    && (h.ground - y).abs() < 1.
            });
            let by_car = self.machines.iter().any(|m| {
                m.phase == Phase::Live
                    && m.at.distance(at) < m.radius + 0.3
                    && (m.ground - y).abs() < 1.
            });
            if on_foot || by_car {
                let it = self.items.remove(k);
                self.cue(Cue::Picked(it.id, Vec3::new(at.x, y + 0.5, at.y)));
            }
        }
    }

    /// Sem inimigo por perto a dupla se recupera.
    fn recover(&mut self, dt: f32) {
        let boss = self.boiler.as_ref().is_some_and(|b| !b.over);
        self.calm = if self.fighting() || boss {
            0.
        } else {
            self.calm + dt
        };
        if self.calm > 2. {
            for h in &mut self.heroes {
                if h.down <= 0. {
                    h.hp = (h.hp + 14. * dt).min(h.max);
                }
            }
        }
    }

    // ---------- lançar ----------
    /// A Mine lança. `target` é o corpo na mira; sem ele, vale o ponto do chão.
    pub fn conjure(&mut self, spell: &Arc<Spell>, aim: Vec3, target: Option<Who>, alone: bool) {
        cast::conjure(self, spell, aim, target, alone);
    }
    pub(super) fn dose_none() -> Dose {
        Dose::default()
    }
}
