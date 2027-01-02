//! Uma partida do prólogo: o mundo das regras, o que a dupla tem, a conversa, as
//! lutas marcadas pelo roteiro e a passagem de uma área para a outra. O mapa é um só,
//! e só se refaz quando se continua uma partida salva. A tela só lê daqui.
use super::{
    city,
    companion::Mind,
    cutscene::{Grasp, Lens, Motion, Piece},
    folk::{Person, Soul},
    kit::{Good, Kit, Step},
    rooms::{self, Map, Prop},
    sculpt::{Marks, Room, Scape},
};
use crate::game::{
    lang,
    rules::{
        Arrival, Cue, Foe, Kind, MINE, Phase, RUDEUS, TICK, Who, World, angle_of,
        machine::Command,
        parts::{Part, Plan},
        spell::{Circle, Spell},
    },
    voice::{self, Take},
};
use bevy::prelude::*;
use std::{
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Waker},
};

pub type Shared = Arc<Mutex<Game>>;
pub type Task = Pin<Box<dyn Future<Output = ()> + Send>>;

/// O que um quadro de comandos pede, já no plano do chão.
#[derive(Clone, Copy, Debug, Default)]
pub struct Orders {
    pub walk: [Vec2; 2],
    /// Ponto mirado, em passos, e o corpo embaixo do cursor.
    pub aim: [Option<Vec3>; 2],
    pub on: [Option<Who>; 2],
    /// Para onde olhar quando não é para o ponto mirado. No controle, quem não mira
    /// olha para onde anda.
    pub face: [Option<Vec2>; 2],
    /// Pedaço do cenário que a mira do controle pegou, para a tela marcar.
    pub spot: [Option<Vec3>; 2],
    pub hammer: bool,
    pub guard: bool,
    pub dodge: [bool; 2],
    pub mount: [bool; 2],
    /// Segurar uma magia repete.
    pub cast: [bool; 4],
    /// O Rudeus pede uma magia à Mine.
    pub ask: [bool; 4],
    /// Manda a magia pedida para a própria máquina.
    pub own: bool,
    pub hold: Option<usize>,
    pub release: bool,
    pub cancel: bool,
    pub spin: bool,
    pub recall: bool,
    /// Recolhe a máquina desta casa, esteja onde estiver.
    pub stow: Option<usize>,
    pub swap: bool,
    pub heal: [bool; 2],
    pub heal_ally: [bool; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Rudeus,
    Mine,
    /// Alguém da cidade.
    Folk(Soul),
    /// Na tabela, quem passa na rua: é a pessoa com quem se está falando.
    Passer,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub who: Voice,
    /// Expressão e gesto do rosto de quem fala.
    pub mood: &'static str,
    pub act: &'static str,
    /// A conversa e a fala dela, na tabela de textos.
    pub talk: String,
    pub at: usize,
    /// Letras já ditas.
    pub shown: f32,
    left: f32,
    /// Há quanto tempo a voz está no ar.
    pub heard: f32,
    /// Muda a cada fala, para a tela saber que é outra.
    pub serial: u32,
}

impl Line {
    /// O que se diz. Vem da tabela a cada vez, porque a língua pode mudar na pausa.
    pub fn text(&self) -> &'static str {
        lang::talk(&self.talk).get(self.at).map_or("", |l| cue(l).3)
    }
    /// O nome do arquivo da voz.
    pub fn name(&self) -> String {
        format!("{}-{}", self.talk, self.at)
    }
}

/// Lê uma fala da tabela, `R alegre: texto` ou `M ironica/apontar: texto`: quem diz, o
/// rosto, o gesto e o texto. `P` é quem passa na rua.
pub fn cue(line: &str) -> (Voice, &str, &str, &str) {
    let (head, text) = line.split_once(": ").expect("fala com dois pontos");
    let (who, tone) = head.split_once(' ').expect("fala com rosto");
    let (mood, act) = tone.split_once('/').unwrap_or((tone, "conversa"));
    let who = match who {
        "R" => Voice::Rudeus,
        "M" => Voice::Mine,
        "P" => Voice::Passer,
        "V" => Voice::Folk(Soul::Varga),
        "O" => Voice::Folk(Soul::Odete),
        "B" => Voice::Folk(Soul::Brasa),
        "S" => Voice::Folk(Soul::Selenio),
        "T" => Voice::Folk(Soul::Tico),
        "N" => Voice::Folk(Soul::Nilo),
        "I" => Voice::Folk(Soul::Iris),
        _ => panic!("ninguém se chama {who}: {line}"),
    };
    (who, mood, act, text)
}

/// O que não deu para fazer. A tela mostra com um gesto no lugar certo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    /// A máquina desta casa ainda leva tantos segundos para voltar.
    Waits(usize, u32),
    /// A máquina desta casa se perdeu.
    Lost(Option<usize>),
    NoMana,
    /// Nenhuma máquina por perto, ou nenhum lugar nela.
    NoSeat,
    /// O resto se diz com palavras: a chave da tabela de textos.
    Says(&'static str),
}

/// Dica da primeira vez: ícone com a tecla. Some com o uso ou com o tempo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hint {
    Walk,
    Melee,
    Ask,
    Cast,
    Bench,
    Book,
    Guard,
    Drive,
    Flee,
}

impl Hint {
    /// De quem é a dica quando cada um tem o próprio aparelho: [Rudeus, Mine].
    /// Pedir magia não existe a dois, porque a Mine já tem quem a jogue.
    fn readers(self) -> [bool; 2] {
        match self {
            Self::Walk | Self::Flee => [true; 2],
            Self::Melee | Self::Guard | Self::Drive | Self::Bench => [true, false],
            Self::Cast | Self::Book => [false, true],
            Self::Ask => [false; 2],
        }
    }
    fn lasts(self) -> f32 {
        match self {
            Self::Bench | Self::Book => 60.,
            Self::Guard | Self::Melee => 6.,
            _ => 7.,
        }
    }
    fn times(self) -> u32 {
        match self {
            Self::Walk | Self::Melee => 1,
            Self::Guard | Self::Drive => 2,
            Self::Ask | Self::Cast => 3,
            _ => 9,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Loot {
    pub item: u32,
    pub goods: Vec<(Good, u32)>,
    pub secret: Option<&'static str>,
    /// Área em que a coisa está.
    pub area: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    /// Recomeça a luta de onde a dupla caiu.
    Respawn,
    /// Volta ao último ponto da fuga.
    Rewind,
    /// Recomeça a área com o que a dupla tinha ao entrar nela.
    Restart,
    /// Passa por uma porta: outra área do mesmo mapa.
    Door(usize),
    /// Vai para uma área de outro mapa, que é refeito.
    Travel(usize),
    End,
    /// As missões acabaram: a tela de "continua".
    Chapter,
}

/// Cortina preta que esconde a troca.
#[derive(Clone, Copy, Debug)]
pub struct Curtain {
    pub turn: Turn,
    secs: f32,
    t: f32,
    done: bool,
}

impl Curtain {
    pub fn alpha(&self) -> f32 {
        if self.done {
            1. - (self.t / self.secs).min(1.)
        } else {
            (self.t / self.secs).min(1.)
        }
    }
    /// A troca já foi feita, e ela está abrindo.
    pub fn opening(&self) -> bool {
        self.done
    }
}

/// Um lugar que a tela aponta: onde é, e o rosto de quem está lá.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    /// Em passos, com a altura do chão.
    pub at: Vec3,
    pub soul: Soul,
    /// É a própria pessoa, e não a porta que leva até ela.
    pub here: bool,
}

/// O que o Rudeus leva nas mãos.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cargo {
    pub coat: bool,
    pub pots: u32,
}

/// Inimigos de guarda, que voltam se a dupla cair.
#[derive(Clone, Debug)]
pub struct Guard {
    pub squad: char,
    pub groups: Vec<(Kind, usize)>,
    pub posts: Vec<Vec2>,
}

#[derive(Clone, Debug)]
pub struct Fight {
    pub waves: Vec<Vec<(Kind, usize)>>,
    pub posts: Vec<Vec2>,
    pub at: usize,
    /// Há quantos segundos alguém da onda está sem caminho até a dupla.
    astray: f32,
}

impl Fight {
    pub fn new(waves: Vec<Vec<(Kind, usize)>>, posts: Vec<Vec2>) -> Self {
        Self {
            waves,
            posts,
            at: 0,
            astray: 0.,
        }
    }
}

/// Um mirante: a dupla vai até a beirada, e a câmera dá a volta, ergue o olhar e mostra
/// o vale até a cidade.
#[derive(Clone, Copy, Debug)]
pub struct Vista {
    /// Onde cada um para: [Rudeus, Mine].
    pub posts: [Vec2; 2],
    /// Antes de abrir, a tela só adianta o cenário que a volta da câmera vai mostrar.
    pub open: bool,
    /// O do fim: de noite, mais alto e mais longe.
    pub last: bool,
    /// Há quantos segundos abriu.
    pub t: f32,
}

impl Vista {
    /// O vale fica ao sul de toda a montanha.
    pub const SOUTH: Vec2 = Vec2::Y;

    pub fn new(posts: [Vec2; 2], last: bool) -> Self {
        Self {
            posts,
            open: false,
            last,
            t: 0.,
        }
    }
}

/// Numa cena, onde cada um da dupla para e o ponto que os dois olham.
#[derive(Clone, Copy, Debug)]
pub struct Stand {
    /// [Rudeus, Mine].
    pub posts: [Vec2; 2],
    pub look: Vec2,
    pub hurry: bool,
    /// Há quantos segundos foi pedido.
    pub t: f32,
}

/// O fantasma da máquina, enquanto o número está apertado.
#[derive(Clone, Copy, Debug)]
pub struct Ghost {
    pub slot: usize,
    pub at: Vec2,
    pub y: f32,
    pub angle: f32,
    pub fits: bool,
}

pub struct Game {
    pub world: World,
    pub kit: Kit,
    /// O que a dupla tinha ao entrar na área.
    entry: Kit,
    /// A área em que a dupla está.
    pub room: usize,
    pub scape: Vec<Scape>,
    pub props: Vec<Prop>,
    marks: Vec<Marks>,
    /// Muda a cada mapa refeito, para a tela refazer o cenário.
    pub serial: u32,
    /// Áreas em que a dupla acabou de entrar andando, à espera do roteiro delas.
    arrived: Vec<usize>,
    pub spells: [Arc<Spell>; 4],
    /// Os círculos já lidos em `spells`.
    known: [Circle; 4],
    /// Quem o jogador controla. No jogo a dois não vale.
    pub who: usize,
    pub coop: bool,
    pub orders: Orders,
    pub mind: Mind,
    /// A máquina e a magia escolhidas, na ordem dos donos: [Rudeus, Mine]. É o que o
    /// controle chama e o que ele pede ao parceiro.
    pub pick: [usize; 2],
    pub waits: [f32; 4],
    pub wait_max: [f32; 4],
    /// Espera entre duas magias da Mine.
    pub cast_wait: f32,
    pub cast_max: f32,
    pub last_cast: Option<usize>,
    pub ghost: Option<Ghost>,
    ghost_turn: f32,
    pub time: f32,
    // Conversa
    pub line: Option<Line>,
    lines: std::collections::VecDeque<Line>,
    serials: u32,
    // Roteiro
    fresh: Vec<Task>,
    pub mark: Option<(Vec2, f32)>,
    /// Barras pretas e comandos parados.
    pub scene: bool,
    pub focus: Option<Vec2>,
    /// A câmera olha para trás, como na fuga.
    pub behind: bool,
    pub vista: Option<Vista>,
    /// Durante uma cena, para onde o carro anda sozinho.
    pub haul: Option<Vec2>,
    pub stand: Option<Stand>,
    /// A tomada da cena, e quantas já houve. Sem ela vale a câmera do jogo.
    pub lens: Option<Lens>,
    pub takes: u32,
    /// O que só existe na cena.
    pub pieces: Vec<Piece>,
    /// O gesto pedido pela cena a cada um.
    pub motions: [Motion; 2],
    pub grasp: Grasp,
    /// A dupla está sentada, e quanto o banco a ergue, em blocos.
    pub sat: Option<f32>,
    /// Quem mora na cidade.
    pub folk: Vec<Person>,
    /// Com quem se está falando, e quem acabou de ser chamado para uma conversa.
    pub chatting: Option<usize>,
    pub asked: Option<usize>,
    /// Quanto a sopa ainda está quente, de 0 a 1.
    pub heat: f32,
    /// Ele já está com a carga nas mãos.
    loaded: bool,
    /// O pátio de treino: o que se pediu, o treino de agora e os desafios cumpridos.
    pub yard: city::yard::Yard,
    /// As patas da Faísca no chão: o lugar, e para onde iam.
    pub trail: Vec<(Vec3, Vec2)>,
    trod: (usize, Step),
    /// Há quantos segundos os dois estão longe demais um do outro.
    parted: f32,
    /// Uma magia da Mine já escorreu de uma máquina.
    pub slipped: bool,
    /// A linha de cima, o título, os dois na tabela de textos, e se é má notícia.
    pub title: Option<(Option<&'static str>, &'static str, bool)>,
    pub titles: u32,
    /// A dica no ar. Com um jogador vale só a primeira; a dois, cada um tem a sua.
    hints: [Option<(Hint, f32)>; 2],
    hinted: std::collections::HashMap<Hint, u32>,
    pub found: Vec<(Good, u32, f32)>,
    pub loot: Vec<Loot>,
    pub notice: Option<(Notice, f32)>,
    /// De quem é o aviso, para ele aparecer em cima de quem errou.
    pub told: usize,
    pub sounds: Vec<(&'static str, f32)>,
    /// Quem joga ouve as falas. A tela é que sabe.
    pub voiced: bool,
    pub music: Option<&'static str>,
    pub guards: Vec<Guard>,
    pub fight: Option<Fight>,
    pub last_wave: bool,
    /// Onde a dupla volta se cair.
    pub back: Option<Vec2>,
    start: Vec2,
    pub curtain: Option<Curtain>,
    /// A porta em cuja soleira a dupla está.
    sill: Option<char>,
    lost: f32,
    /// A tela deve ensinar a chamar máquina.
    pub teach_summon: bool,
    pub fresh_part: bool,
    pub fresh_rune: bool,
    pub ended: bool,
    /// A tela de "continua" pode abrir.
    pub chapter: bool,
    pub rewind: bool,
    /// O que aconteceu desde o último quadro, para tela e som.
    pub cues: Vec<Cue>,
    pub shake: f32,
    /// Congela por um instante num golpe forte.
    pub freeze: f32,
}

impl Game {
    pub fn new(kit: Kit, coop: bool) -> Self {
        let spells = kit.spells();
        let (world, room) = found(&kit);
        let mut g = Self {
            world,
            known: kit.circles.clone(),
            entry: kit.clone(),
            room: kit.room,
            kit,
            scape: vec![],
            props: vec![],
            marks: vec![],
            serial: 0,
            arrived: vec![],
            spells,
            who: RUDEUS,
            coop,
            orders: Orders::default(),
            mind: Mind::default(),
            pick: [0; 2],
            waits: [0.; 4],
            wait_max: [1.; 4],
            cast_wait: 0.,
            cast_max: 1.,
            last_cast: None,
            ghost: None,
            ghost_turn: 0.,
            time: 0.,
            line: None,
            lines: default(),
            serials: 0,
            fresh: vec![],
            mark: None,
            scene: false,
            focus: None,
            behind: false,
            vista: None,
            haul: None,
            stand: None,
            lens: None,
            takes: 0,
            pieces: vec![],
            motions: default(),
            grasp: default(),
            sat: None,
            folk: vec![],
            chatting: None,
            asked: None,
            heat: 1.,
            loaded: false,
            yard: default(),
            trail: vec![],
            trod: (0, Step::New),
            parted: 0.,
            slipped: false,
            title: None,
            titles: 0,
            hints: [None; 2],
            hinted: default(),
            found: vec![],
            loot: vec![],
            notice: None,
            told: RUDEUS,
            sounds: vec![],
            voiced: false,
            music: None,
            guards: vec![],
            fight: None,
            last_wave: false,
            back: None,
            start: Vec2::ZERO,
            curtain: None,
            sill: None,
            lost: 0.,
            teach_summon: false,
            fresh_part: false,
            fresh_rune: false,
            ended: false,
            chapter: false,
            rewind: false,
            cues: vec![],
            shake: 0.,
            freeze: 0.,
        };
        g.furnish(room);
        g
    }

    fn furnish(&mut self, r: Room) {
        self.scape = r.scape;
        self.props = r.props;
        self.marks = r.marks;
        self.start = (self.world.heroes[0].at + self.world.heroes[1].at) / 2.;
        self.serial += 1;
        self.announce();
    }

    fn announce(&mut self) {
        if self.room != rooms::CHASE
            && let Some(a) = rooms::sheet(self.room)
            // Na cidade se entra e sai muito. O nome do lugar só aparece na primeira vez.
            && (self.map() != Map::City || self.kit.said.insert(a.name.into()))
        {
            self.show_title(a.over, a.name, false);
        }
    }

    /// Esquece o que é só do momento: roteiro da área passada, avisos e esperas.
    fn settle(&mut self) {
        self.mark = None;
        // No meio de uma cena a dupla troca de área, e a tomada continua.
        if !self.scene {
            (self.lens, self.pieces) = (None, vec![]);
            self.grasp = default();
        }
        self.scene = false;
        self.focus = None;
        self.vista = None;
        self.haul = None;
        self.stand = None;
        self.sat = None;
        self.clear_hints();
        self.last_wave = false;
        self.back = None;
        self.guards.clear();
        self.teach_summon = false;
        self.rewind = false;
    }

    /// Refaz o mapa e põe a dupla no começo da área em que ela estava.
    pub(super) fn rebuild(&mut self) {
        let (world, room) = found(&self.kit);
        self.world = world;
        self.settle();
        self.behind = false;
        self.fresh.clear();
        self.arrived.clear();
        self.lines.clear();
        self.loot.clear();
        self.found.clear();
        self.line = None;
        self.folk.clear();
        (self.chatting, self.asked) = (None, None);
        (self.heat, self.loaded) = (1., false);
        self.yard = default();
        self.trail.clear();
        self.trod = (0, Step::New);
        self.fight = None;
        self.ghost = None;
        self.waits = [0.; 4];
        self.cast_wait = 0.;
        self.mind = Mind::default();
        self.furnish(room);
    }

    /// A dupla entrou andando na área `n`. Nada some e nada se refaz: só o roteiro,
    /// o título e o ponto de volta passam a ser os de lá.
    pub fn arrive(&mut self, n: usize) {
        self.room = n;
        self.kit.room = n;
        self.settle();
        self.fight = None;
        self.start = (self.spot('r') + self.spot('m')) / 2.;
        // Quem ficou acordado lá para trás desiste.
        let us = self.world.heroes[self.who].at;
        self.world
            .foes
            .retain(|f| !f.fights() || f.at.distance(us) < 24.);
        self.entry = self.kit.clone();
        self.save();
        self.announce();
        self.arrived.push(n);
    }

    /// O mapa em que a dupla está.
    pub fn map(&self) -> Map {
        Map::of(self.room)
    }

    /// Quem está na soleira de uma porta passa por ela, e o outro vai junto. De porta
    /// trancada só vem o aviso.
    fn knock(&mut self) {
        /// A que distância da soleira já se está nela, em passos.
        const REACH: f32 = 0.66;
        let lead = self.lead();
        let feet: Vec<Vec2> = [RUDEUS, MINE]
            .into_iter()
            .filter(|i| self.coop || *i == lead)
            .map(|i| &self.world.heroes[i])
            .filter(|h| h.able() && h.ride.is_none())
            .map(|h| h.at)
            .collect();
        let on = |p: &Vec2| feet.iter().any(|at| at.distance(*p) < REACH);
        let here = |c: char| self.spots(self.room, c).first().is_some_and(on);
        let found = city::DOORS
            .iter()
            .find(|d| d.from == self.room && here(d.mark))
            .map(|d| (d.mark, d.to))
            .or_else(|| {
                let back = city::way_in(self.room).filter(|_| here('S'))?;
                Some(('S', back.from))
            });
        // Os quatro portões dos Veios, a pé ou de carro: ainda não abrem.
        let gates = self.spots(self.room, 'q').iter();
        let gate = gates
            .zip('W'..)
            .find(|(p, _)| self.world.heroes[lead].at.distance(**p) < 1.7);
        let found = found.or(gate.map(|(_, c)| (c, usize::MAX)));
        let now = found.map(|d| d.0);
        if self.sill == now {
            return;
        }
        self.sill = now;
        match found {
            Some((_, to)) if city::open(&self.kit, to) => self.draw(Turn::Door(to), 0.28),
            Some(_) => self.tell(Notice::Says("aviso.trancada")),
            None => {}
        }
    }

    /// Do outro lado da porta. O mapa continua o mesmo, e a rua fica como estava.
    fn pass(&mut self, to: usize) {
        // Quem volta reaparece na frente da porta por onde tinha entrado.
        let back = city::way_in(self.room).filter(|d| d.from == to);
        let posts = match back.and_then(|d| self.spots(to, d.mark).get(1)) {
            Some(out) => [*out - Vec2::X * 0.4, *out + Vec2::X * 0.4],
            None => ['r', 'm'].map(|c| self.spots(to, c)[0]),
        };
        for (i, at) in posts.into_iter().enumerate() {
            self.world.dismount(i);
            let ground = self.world.land.floor(at, 99.);
            self.world.heroes[i].place(at, ground);
        }
        self.world.casts.clear();
        self.mind = Mind::default();
        self.ghost = None;
        self.sill = None;
        self.start = (posts[0] + posts[1]) / 2.;
        (self.room, self.kit.room) = (to, to);
        self.entry = self.kit.clone();
        self.save();
        self.announce();
    }

    /// Chega a uma área de outro mapa com tudo o que a dupla tem.
    fn travel(&mut self, to: usize) {
        self.kit.room = to;
        self.kit.dents = 0.;
        self.room = to;
        self.ended = false;
        self.entry = self.kit.clone();
        self.rebuild();
        self.save();
    }

    /// Primeira marca com esta letra na área em que a dupla está.
    pub fn spot(&self, c: char) -> Vec2 {
        self.spots(self.room, c)
            .first()
            .copied()
            .unwrap_or_default()
    }
    pub fn spots(&self, area: usize, c: char) -> &[Vec2] {
        // O mapa de benchmark é uma área só.
        let area = match self.map() {
            Map::Bench => 0,
            _ => rooms::slot(area),
        };
        let marks = self.marks.get(area).and_then(|m| m.get(&c));
        marks.map_or(&[], Vec::as_slice)
    }
    /// Altura do enquadramento, em blocos.
    pub fn zoom(&self) -> f32 {
        rooms::sheet(self.room).map_or(17., |a| a.zoom)
    }

    /// O que vale guardar no meio da área: ela recomeça do início, então o que se
    /// achou nela fica para trás. Projetos e magias ficam, se as peças de antes dão.
    pub fn memory(&self) -> Kit {
        // Na cidade nada recomeça: o que se ganhou está ganho.
        if self.map() == Map::City {
            return self.kit.clone();
        }
        let old = &self.entry;
        let mut now = Kit {
            plans: self.kit.plans.clone(),
            circles: self.kit.circles.clone(),
            level: self.kit.level,
            seconds: self.kit.seconds,
            falls: self.kit.falls,
            ..old.clone()
        };
        if !now.sound() {
            now.plans = old.plans.clone();
            now.circles = old.circles.clone();
        }
        now
    }
    pub fn save(&self) {
        // O mapa de benchmark não vira a partida de ninguém.
        if self.room != rooms::BENCH_ROOM {
            self.memory().save();
        }
    }
    fn restart(&mut self) {
        self.kit = self.memory();
        self.spells = self.kit.spells();
        self.known = self.kit.circles.clone();
        for h in &mut self.world.heroes {
            h.hp = h.max;
        }
        self.rebuild();
        self.entry = self.kit.clone();
        self.save();
    }
    pub fn set_level(&mut self, level: super::kit::Level) {
        self.kit.level = level;
        self.world.rigor = level.rigor();
    }

    /// Relê magias e recolhe máquinas cujo projeto mudou. Vale ao fechar os menus.
    pub fn reread(&mut self) {
        let fresh = self.kit.spells();
        let changed = self.known != self.kit.circles;
        self.known = self.kit.circles.clone();
        self.spells = fresh;
        if changed {
            // Magia mexida no meio da luta leva três segundos para voltar.
            let wait = if self.world.fighting() { 3. } else { 0.3 };
            self.cast_wait = self.cast_wait.max(wait);
            self.cast_max = self.cast_wait.max(0.34);
        }
        let stale: Vec<u32> = self
            .world
            .machines
            .iter()
            .filter(|m| m.phase == Phase::Live)
            .filter(|m| {
                m.slot
                    .is_some_and(|s| !m.blueprint.same(&self.kit.plans[s]))
            })
            .map(|m| m.id)
            .collect();
        for id in stale {
            self.world.recall(id, false);
        }
        self.save();
    }

    // ---------- conversa ----------
    /// Cada conversa tem um nome, que é o dela na tabela de textos, e só acontece uma vez.
    pub fn say(&mut self, id: &str) {
        if self.kit.said.insert(id.into()) {
            self.queue(id);
        }
    }
    /// Conversa que se pode ter de novo: o papo de quem mora na cidade.
    pub fn queue(&mut self, id: &str) {
        let passer = self.chatting.map(|k| self.folk[k].soul);
        for (at, l) in lang::talk(id).iter().enumerate() {
            let (mut who, mood, act, text) = cue(l);
            if let (Voice::Passer, Some(soul)) = (who, passer) {
                who = Voice::Folk(soul);
            }
            self.serials += 1;
            self.lines.push_back(Line {
                who,
                mood,
                act,
                talk: id.into(),
                at,
                shown: 0.,
                heard: 0.,
                left: (0.7 + text.split(' ').count() as f32 * 0.3).max(1.5),
                serial: self.serials,
            });
        }
    }
    /// Fala urgente: corta a conversa que estiver no ar.
    pub fn shout(&mut self, id: &str) {
        if self.kit.said.contains(id) {
            return;
        }
        self.hush();
        self.say(id);
    }
    pub fn hush(&mut self) {
        self.lines.clear();
        self.line = None;
    }
    pub fn quiet(&self) -> bool {
        self.line.is_none() && self.lines.is_empty()
    }
    /// Passa a fala: primeiro completa a frase, depois vai para a próxima.
    pub fn skip(&mut self) -> bool {
        let Some(l) = &mut self.line else {
            return false;
        };
        let whole = l.text().chars().count() as f32;
        if l.shown < whole {
            l.shown = whole;
        } else {
            self.line = None;
        }
        true
    }
    /// A gravação da fala no ar, para quem ouve as vozes.
    pub fn recording(&self) -> Option<&'static Take> {
        let l = self.line.as_ref().filter(|_| self.voiced)?;
        voice::take(&l.name())
    }
    /// Os nomes das próximas falas.
    pub fn upcoming(&self) -> Vec<String> {
        self.lines.iter().take(2).map(Line::name).collect()
    }
    /// A voz andou: o texto vai com ela, e a fala acaba quando ela acaba.
    pub fn hear(&mut self, dt: f32) {
        let Some(take) = self.recording() else { return };
        let rest = if self.lines.is_empty() { 0.7 } else { 0.25 };
        let Some(l) = &mut self.line else { return };
        l.heard += dt;
        l.shown = l.shown.max(take.letters(l.text(), l.heard));
        if l.heard >= take.seconds() + rest {
            self.line = None;
        }
    }
    fn talk(&mut self, dt: f32) {
        const PACE: f32 = 46.;
        if self.line.is_none() {
            self.line = self.lines.pop_front();
        }
        // Com voz, quem conta o tempo é ela, em `hear`.
        if self.recording().is_some() {
            return;
        }
        let more = !self.lines.is_empty();
        let Some(l) = &mut self.line else { return };
        let whole = l.text().chars().count() as f32;
        let before = l.shown;
        l.shown = (l.shown + dt * PACE).min(whole);
        if (l.shown / 5.).floor() != (before / 5.).floor() && l.shown < whole {
            self.sounds.push(("fala", 0.12));
        }
        if l.shown >= whole {
            l.left -= dt * if more { 1.15 } else { 1. };
            if l.left <= 0. {
                self.line = None;
            }
        }
    }

    // ---------- tela ----------
    pub fn show_title(&mut self, over: Option<&'static str>, name: &'static str, bad: bool) {
        self.title = Some((over, name, bad));
        self.titles += 1;
    }
    pub fn hint(&mut self, h: Hint) {
        self.teach(
            h,
            if self.coop {
                h.readers()
            } else {
                [true, false]
            },
        );
    }
    /// Com quem o jogador está muda a dica. A dois, cada um vê a sua.
    pub fn hint_for(&mut self, rudeus: Hint, mine: Hint) {
        if self.coop {
            self.hint(rudeus);
            self.hint(mine);
        } else {
            self.hint(if self.who == MINE { mine } else { rudeus });
        }
    }
    fn teach(&mut self, h: Hint, to: [bool; 2]) {
        if to == [false; 2] {
            return;
        }
        let seen = self.hinted.entry(h).or_default();
        if *seen < h.times() {
            *seen += 1;
            for i in (0..2).filter(|&i| to[i]) {
                self.hints[i] = Some((h, h.lasts()));
            }
        }
    }
    pub fn clear_hints(&mut self) {
        self.hints = [None; 2];
    }
    pub fn drop_hint(&mut self, h: Hint) {
        for x in &mut self.hints {
            if x.is_some_and(|x| x.0 == h) {
                *x = None;
            }
        }
    }
    /// A dica para quem joga com este herói.
    pub fn hint_of(&self, i: usize) -> Option<Hint> {
        let slot = if self.coop {
            self.hints[i]
        } else {
            self.hints[0].filter(|_| i == self.who)
        };
        slot.map(|h| h.0)
    }
    pub fn tell(&mut self, what: Notice) {
        self.tell_to(self.lead(), what);
    }
    pub fn tell_to(&mut self, i: usize, what: Notice) {
        self.notice = Some((what, 2.2));
        self.told = i;
    }
    pub fn sound(&mut self, name: &'static str, volume: f32) {
        self.sounds.push((name, volume));
    }
    pub fn spawn(&mut self, f: impl Future<Output = ()> + Send + 'static) {
        self.fresh.push(Box::pin(f));
    }

    // ---------- itens ----------
    /// Coisa solta no chão ou baú. Devolve o item, para o roteiro esperar por ele.
    pub fn place(
        &mut self,
        area: usize,
        at: Vec2,
        chest: bool,
        goods: &[(Good, u32)],
        secret: Option<&'static str>,
    ) -> u32 {
        let locked = chest && goods.is_empty();
        let item = self.world.put(at, chest, locked);
        self.loot.push(Loot {
            item,
            goods: goods.to_vec(),
            secret,
            area,
        });
        item
    }
    pub(super) fn take(&mut self, item: u32) {
        let Some(k) = self.loot.iter().position(|l| l.item == item) else {
            return;
        };
        let loot = self.loot.remove(k);
        // Segredo de uma área já vencida não se perde ao recomeçar a de agora.
        let kept = loot.area != self.room;
        for (g, n) in loot.goods {
            self.gain(g, n);
            if kept {
                self.entry.gain(g, n);
            }
            self.found.push((g, n, 3.6));
        }
        self.sound("fragmento", 0.5);
        self.sound("confirmar", 0.4);
        if let Some(s) = loot.secret {
            self.kit.secrets.insert(s.into());
            self.sound("janela", 0.45);
            if kept {
                self.entry.secrets.insert(s.into());
                self.save();
            }
        }
    }

    /// A coisa vai para a mochila, e já vale.
    pub fn gain(&mut self, good: Good, n: u32) {
        self.kit.gain(good, n);
        match good {
            Good::Part(_) | Good::Sketch(_) => self.fresh_part = true,
            Good::Rune(_) => self.fresh_rune = true,
            Good::Perk(_) => self.world.empower(self.kit.boons()),
        }
    }

    // ---------- luta ----------
    /// Quantos vêm nesta dificuldade, de um grupo de `n`.
    pub fn headcount(&self, n: usize) -> usize {
        (n as f32 * self.world.rigor.crowd).round() as usize
    }
    pub fn call(&mut self, wave: &[(Kind, usize)], posts: &[Vec2]) {
        let mut n = 0;
        let spread = self.spread();
        for (kind, q) in wave {
            for _ in 0..self.headcount(*q) {
                self.world.arrivals.push(Arrival {
                    t: n as f32 * 0.06,
                    kind: *kind,
                    at: posts[n % posts.len()],
                    spread,
                });
                n += 1;
            }
        }
    }
    /// Na cidade eles saem de alçapões, e não de anéis abertos em qualquer lugar.
    fn spread(&self) -> f32 {
        if self.map() == Map::City { 0.7 } else { 2. }
    }
    /// Quem já está na sala, dormindo.
    pub fn post(&mut self, g: &Guard, asleep: bool) {
        let mut n = 0;
        for (kind, q) in &g.groups {
            let extra = *kind != Kind::Thrower;
            let q = if extra {
                (*q as f32 * self.world.rigor.crowd).round() as usize
            } else {
                *q
            };
            for _ in 0..q {
                let r = if n < g.posts.len() { 0. } else { 0.9 };
                let at = g.posts[n % g.posts.len()] + Vec2::from_angle(n as f32 * 2.4) * r;
                let id = self.world.spawn(*kind, at);
                let f = self.world.foe_mut(id).unwrap();
                f.born = 0.;
                f.asleep = asleep;
                f.squad = Some(g.squad);
                f.angle = std::f32::consts::PI;
                n += 1;
            }
        }
    }
    pub fn squad(&self, c: char) -> usize {
        self.world
            .foes
            .iter()
            .filter(|f| f.squad == Some(c) && !f.dead)
            .count()
    }
    pub fn awake(&self, c: char) -> bool {
        self.world
            .foes
            .iter()
            .any(|f| f.squad == Some(c) && !f.asleep)
    }
    pub fn won(&mut self) {
        for h in &mut self.world.heroes {
            h.hp = (h.hp + 35.).min(h.max);
        }
    }

    fn fell(&mut self) {
        if self.curtain.is_some() {
            return;
        }
        if !self.yield_bout() {
            self.kit.falls += 1;
        }
        if self.world.fleeing {
            self.draw(Turn::Rewind, 0.25);
        } else {
            self.draw(Turn::Respawn, 0.4);
        }
    }

    /// Fecha a cortina e faz a troca atrás dela. A que já está fechando fica com a troca
    /// que tinha. A que está abrindo volta a fechar, de onde estiver.
    pub fn draw(&mut self, turn: Turn, secs: f32) {
        let shut = match &self.curtain {
            Some(c) if !c.done => return,
            Some(c) => c.alpha(),
            None => 0.,
        };
        self.curtain = Some(Curtain {
            turn,
            secs,
            t: shut * secs,
            done: false,
        });
    }

    /// Acabou o prólogo e a dupla desce para a cidade.
    pub fn descend(&mut self) {
        self.ended = false;
        self.draw(Turn::Travel(city::TOWN), 0.5);
    }

    /// Fecha a tela de "continua": a dupla fica na cidade.
    pub fn linger(&mut self) {
        self.chapter = false;
        self.curtain = Some(Curtain {
            turn: Turn::Chapter,
            secs: 0.6,
            t: 0.,
            done: true,
        });
    }

    fn respawn(&mut self) {
        let w = &mut self.world;
        w.foes
            .retain(|f| f.limb.is_some() || f.kind == Kind::Barrel);
        w.arrivals.clear();
        w.stones.clear();
        w.notices.clear();
        w.casts.clear();
        let out: Vec<u32> = w
            .machines
            .iter()
            .filter(|m| m.phase != Phase::Dormant)
            .map(|m| m.id)
            .collect();
        for id in out {
            w.recall(id, false);
        }
        w.restore(self.back.unwrap_or(self.start));
        w.cues.clear();
        self.waits = [0.; 4];
        for g in self.guards.clone() {
            self.world.foes.retain(|f| f.squad != Some(g.squad));
            self.post(&g, false);
        }
        if let Some(f) = &mut self.fight {
            f.at = 0;
            self.last_wave = f.waves.len() == 1;
            let (wave, posts) = (f.waves[0].clone(), f.posts.clone());
            self.call(&wave, &posts);
        }
        if let Some(mut b) = self.world.boiler.take() {
            if !b.over {
                let at = self.spot('C');
                b.reset(&mut self.world, at);
            }
            self.world.boiler = Some(b);
        }
    }

    /// Avança a luta marcada. Devolve `true` quando ela acaba.
    pub fn fought(&mut self) -> bool {
        let Some(mut f) = self.fight.take() else {
            return true;
        };
        self.regroup(&mut f);
        // Quem ficou longe não segura a luta.
        let near = self.world.around_us().filter(|f| f.fights()).count();
        let n = near + self.world.arrivals.len();
        if f.at + 1 < f.waves.len() {
            if n <= 2 {
                f.at += 1;
                self.last_wave = f.at + 1 == f.waves.len();
                self.call(&f.waves[f.at].clone(), &f.posts);
            }
            self.fight = Some(f);
            return false;
        }
        if n > 0 {
            self.fight = Some(f);
            return false;
        }
        self.last_wave = false;
        self.won();
        true
    }

    /// Quem foi arremessado para trás de um portão ou para cima de um muro não volta
    /// nem é alcançado, e a luta não acabaria: entra de novo por onde a onda entrou.
    /// Se dali também não há caminho, a separação é da sala, como o rio do canal.
    fn regroup(&mut self, f: &mut Fight) {
        let w = &self.world;
        let stray =
            |x: &&Foe| x.fights() && x.squad.is_none() && x.limb.is_none() && w.cut_off(x.at);
        let lost: Vec<_> = w
            .around_us()
            .filter(stray)
            .map(|x| (x.id, x.kind))
            .collect();
        let doors: Vec<Vec2> = f.posts.iter().copied().filter(|p| !w.cut_off(*p)).collect();
        if lost.is_empty() || doors.is_empty() {
            f.astray = 0.;
            return;
        }
        f.astray += TICK;
        if f.astray < 8. {
            return;
        }
        f.astray = 0.;
        for (n, (id, kind)) in lost.into_iter().enumerate() {
            self.world.foes.retain(|x| x.id != id);
            self.world.arrivals.push(Arrival {
                t: n as f32 * 0.06,
                kind,
                at: doors[n % doors.len()],
                spread: self.spread(),
            });
        }
    }

    // ---------- a dupla ----------
    /// Quem puxa a dupla: o herói do jogador ou, a dois, o Rudeus.
    pub fn lead(&self) -> usize {
        if self.coop { RUDEUS } else { self.who }
    }
    /// De quem são os comandos que mexem com este herói quando ele está no carro ou na
    /// fuga. Sozinho, um jogador só dirige e lança, com qualquer um dos dois.
    fn hand(&self, i: usize) -> usize {
        if self.coop { i } else { self.who }
    }
    /// Os dois estão no mesmo carro.
    pub fn rider_casts(&self) -> bool {
        let ride = self.world.heroes[RUDEUS].ride;
        ride.is_some() && self.world.heroes[MINE].ride == ride
    }
    pub fn cast(&mut self, i: usize, aim: Vec3, on: Option<Who>, alone: bool) -> bool {
        let spell = self.spells[i].clone();
        let h = &self.world.heroes[MINE];
        if !spell.valid() || spell.roots.is_empty() || !h.able() || self.cast_wait > 0. {
            return false;
        }
        if self.world.mana < spell.mana as f32 {
            if !alone {
                self.tell_to(MINE, Notice::NoMana);
            }
            return false;
        }
        self.world.mana -= spell.mana as f32;
        self.cast_wait = 0.34;
        self.cast_max = 0.34;
        self.last_cast = Some(i);
        self.world.conjure(&spell, aim, on, alone);
        true
    }

    /// Máquina ao alcance da mão ou da mira.
    pub fn car_near(&self, i: usize, far: f32) -> Option<u32> {
        self.nearest_car(i, f32::INFINITY, far)
    }

    /// Máquina em que dá para subir. A mira só escolhe entre as que a mão alcança.
    pub fn car_beside(&self, i: usize) -> Option<u32> {
        self.nearest_car(i, 1.8, f32::INFINITY)
    }

    fn nearest_car(&self, i: usize, reach: f32, far: f32) -> Option<u32> {
        let h = &self.world.heroes[i];
        // A mira que o controle acha sozinho não aponta máquina nenhuma.
        let aim = self.orders.aim[i].filter(|_| self.orders.face[i].is_none());
        let aim = aim.map_or(h.at, |a| a.xz());
        self.world
            .machines
            .iter()
            .filter(|m| m.phase == Phase::Live && (m.ground - h.feet()).abs() < 1.2)
            .map(|m| (m.at.distance(h.at) - m.radius, m))
            .filter(|(hand, _)| *hand <= reach)
            .map(|(hand, m)| (hand.min(m.at.distance(aim) - m.radius + 0.6), m.id))
            .filter(|m| m.0 < far)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|m| m.1)
    }

    fn ride(&mut self, i: usize) {
        if self.world.fleeing {
            return;
        }
        if self.world.heroes[i].ride.is_some() {
            // Sozinho, quem desce leva o parceiro junto.
            let both = !self.coop && self.rider_casts();
            self.world.dismount(i);
            if both {
                self.world.dismount(1 - i);
            }
            return;
        }
        if let Some(k) = self.listener(i) {
            self.asked = Some(k);
            return;
        }
        // O carro segue a dupla e quase sempre está ao alcance: na frente do quadro se lê.
        if self.reads(i) {
            self.yard.open = Some(city::yard::Leaf::Feats);
            return;
        }
        match self.car_beside(i) {
            None => self.tell_to(i, Notice::NoSeat),
            Some(id) if self.world.mount(i, id) => self.sound("metal", 0.3),
            Some(_) => self.tell_to(i, Notice::NoSeat),
        }
    }

    pub fn swap(&mut self) {
        if self.world.fleeing || self.coop {
            return;
        }
        let old = self.who;
        self.world.heroes[old].walk = Vec2::ZERO;
        self.world.heroes[old].guard = false;
        // Quem sai da mão larga a mira, para não voltar olhando um ponto velho.
        (self.orders.aim[old], self.orders.on[old]) = (None, None);
        self.who = 1 - old;
        self.steer();
        self.mind.request = None;
        self.ghost = None;
        self.sound("runa", 0.25);
    }

    /// Alguém segura o volante? Com os dois a bordo, tanto faz quem o jogador controla.
    /// Só quando a Mine fica a pé é que o carro volta a caçar sozinho.
    fn steer(&mut self) {
        let held = self.coop || self.who == RUDEUS || self.world.fleeing || self.rider_casts();
        if let Some(id) = self.world.heroes[RUDEUS].ride
            && let Some(m) = self.world.machine_mut(id)
        {
            m.command = held.then(|| m.command.unwrap_or_default());
        }
    }

    /// Dá para chamar esta máquina, ou lançar esta magia?
    pub fn fits(&self, kind: usize, i: usize) -> bool {
        if kind == RUDEUS {
            self.kit.plans[i].ready()
        } else {
            self.spells[i].valid() && !self.spells[i].roots.is_empty()
        }
    }
    /// Escolhe a próxima máquina ou magia que serve. Com `by` zero, só confere se a
    /// escolhida ainda existe.
    pub fn choose(&mut self, kind: usize, by: i32) -> usize {
        let now = self.pick[kind];
        let step = if by < 0 { 3 } else { 1 };
        let from = usize::from(by != 0);
        let next = (from..4).map(|k| (now + k * step) % 4);
        if let Some(i) = next.into_iter().find(|&i| self.fits(kind, i)) {
            self.pick[kind] = i;
        }
        self.pick[kind]
    }

    fn aim_ghost(&mut self, slot: usize, i: usize) {
        let h = &self.world.heroes[i];
        let aim = self.orders.aim[i].map_or(h.at + h.dir * 3., |a| a.xz());
        let to = (aim - h.at).clamp_length_max(9.);
        let angle = angle_of(if to.length() > 0.1 { to } else { h.dir }) + self.ghost_turn;
        let (at, feet) = (h.at + to, h.feet());
        let room = self.world.find_room(&self.kit.plans[slot], at, angle, feet);
        let y = self.world.ground(at, 0.).y;
        self.ghost = Some(Ghost {
            slot,
            at: room.map_or(at, |r| r.0),
            y: room.map_or(y, |r| r.1),
            angle,
            fits: room.is_some(),
        });
    }

    /// Trata só o que a mão faz com o fantasma. Roda a cada quadro, para ele seguir
    /// a mira mesmo com o mundo em câmera lenta.
    pub fn handle_ghost(&mut self) {
        let o = self.orders;
        if self.ghost.is_none() && o.hold.is_none() || self.curtain.is_some() {
            return;
        }
        self.summon(&o);
        let o = &mut self.orders;
        o.hold = None;
        o.release = false;
        o.cancel = false;
        o.spin = false;
    }

    fn summon(&mut self, o: &Orders) {
        // Quem chama é o Rudeus, mesmo com o jogador na Mine.
        let by = self.lead();
        let ready = self.kit.bench
            && !self.scene
            && !self.world.fleeing
            && self.world.heroes[RUDEUS].able()
            && self.world.heroes[RUDEUS].ride.is_none();
        if !ready {
            self.ghost = None;
            return;
        }
        if let Some(slot) = o.hold {
            if !self.kit.plans[slot].ready() {
                return;
            }
            self.pick[RUDEUS] = slot;
            if self.waits[slot] > 0. {
                let left = self.waits[slot].ceil() as u32;
                return self.tell(Notice::Waits(slot, left));
            }
            self.ghost_turn = 0.;
            self.aim_ghost(slot, by);
        }
        let Some(ghost) = self.ghost else { return };
        if o.spin {
            self.ghost_turn += std::f32::consts::FRAC_PI_4;
        }
        if o.cancel {
            self.ghost = None;
            return;
        }
        self.aim_ghost(ghost.slot, by);
        if !o.release {
            return;
        }
        let g = self.ghost.take().unwrap();
        let feet = self.world.heroes[by].feet();
        let plan = self.kit.plans[g.slot].clone();
        match self.world.summon(&plan, g.at, g.angle, Some(g.slot), feet) {
            Ok(_) => {
                self.rest(g.slot, 4.);
                self.waits[g.slot] = 4.;
            }
            Err(e) => self.tell(Notice::Says(e)),
        }
    }

    /// Quanto mais quebrada, mais tempo de oficina.
    fn rest(&mut self, slot: usize, secs: f32) {
        self.waits[slot] = self.waits[slot].max(secs);
        self.wait_max[slot] = self.waits[slot].max(1.);
    }

    fn act(&mut self, dt: f32) {
        let o = self.orders;
        self.cast_wait = (self.cast_wait - dt).max(0.);
        for w in &mut self.waits {
            *w = (*w - dt).max(0.);
        }
        if self.scene {
            for h in &mut self.world.heroes {
                h.walk = Vec2::ZERO;
                h.guard = false;
            }
            self.stroll(dt);
            self.drive(self.haul.unwrap_or(Vec2::ZERO), None);
            return;
        }
        if o.swap {
            self.swap();
        }
        // Os dois no mesmo carro, ou na fuga: um jogador só dirige e lança.
        let aboard = self.world.fleeing || self.rider_casts();
        let (coop, who) = (self.coop, self.who);
        let held = move |i: usize| coop || who == i;
        for i in 0..2 {
            let from = self.hand(i);
            let h = &mut self.world.heroes[i];
            if held(i) {
                h.walk = if h.able() && h.ride.is_none() {
                    o.walk[i]
                } else {
                    Vec2::ZERO
                };
            }
            let way = o.face[from].or_else(|| o.aim[from].map(|a| a.xz() - h.at));
            if let Some(to) = way.filter(|_| held(i) || i == MINE && aboard) {
                let far = if o.face[from].is_some() { 0.01 } else { 0.3 };
                if to.length() > far && h.parry <= 0. && !(i == RUDEUS && h.ride.is_some()) {
                    h.dir = to.normalize();
                }
            }
            if held(i) && o.dodge[i] {
                self.world.dodge(i);
            }
            if held(i) && o.mount[i] {
                self.ride(i);
            }
            if held(i) && (o.heal[i] || o.heal_ally[i]) {
                self.world.heal(i, o.heal_ally[i]);
            }
        }
        if held(RUDEUS) {
            // De mãos cheias ele não bate nem se cobre.
            let free = !self.loaded;
            let h = &mut self.world.heroes[RUDEUS];
            h.guard = o.guard
                && free
                && self.ghost.is_none()
                && h.dash <= 0.
                && h.parry <= 0.
                && h.able()
                && h.ride.is_none();
            if o.hammer && free && !o.guard && self.ghost.is_none() {
                self.world.hammer(RUDEUS);
            }
        }
        self.steer();
        let wheel = self.hand(RUDEUS);
        let way = if self.world.fleeing {
            // Na fuga o carro sempre avança. Só se escolhe a faixa.
            Vec2::new(o.walk[wheel].x.clamp(-1., 1.) * 0.95, -1.)
        } else {
            o.walk[wheel]
        };
        self.drive(way, o.aim[wheel].map(|a| a.xz()));
        let ahead = |world: &World, i: usize| {
            let h = &world.heroes[i];
            let far = h.at + h.dir * 5.;
            Vec3::new(far.x, h.feet(), far.y)
        };
        if held(MINE) || aboard {
            let i = self.hand(MINE);
            let (aim, on) = (o.aim[i].unwrap_or_else(|| ahead(&self.world, i)), o.on[i]);
            if let Some(slot) = (0..4).find(|&k| o.cast[k]) {
                self.cast(slot, aim, on, false);
            }
        }
        if held(RUDEUS)
            && !self.coop
            && let Some(slot) = (0..4).find(|&k| o.ask[k])
        {
            let aim = o.aim[RUDEUS].unwrap_or_else(|| ahead(&self.world, RUDEUS));
            if self.world.heroes[MINE].ride.is_some() {
                self.cast(slot, aim, o.on[RUDEUS], false);
            } else {
                self.ask(slot, aim, o.on[RUDEUS], o.own);
            }
        }
        self.summon(&o);
        if (o.recall || o.stow.is_some()) && self.kit.bench && !self.world.fleeing {
            let by = self.lead();
            let own = match o.stow {
                Some(slot) => {
                    let live = |m: &&crate::game::rules::Machine| {
                        m.slot == Some(slot) && m.phase == Phase::Live
                    };
                    self.world.machines.iter().find(live).map(|m| m.id)
                }
                None => self.world.heroes[by].ride.or_else(|| self.car_near(by, 3.)),
            };
            if let Some(id) = own
                && self.world.machine(id).is_some_and(|m| m.panic <= 0.)
            {
                self.world.recall(id, false);
            }
        }
    }

    /// Abre o mirante marcado: a dupla larga o que tem na mão e a câmera dá a volta.
    pub fn overlook(&mut self) {
        let Some(v) = &mut self.vista else { return };
        (v.open, v.t) = (true, 0.);
        let posts = v.posts;
        self.scene = true;
        self.ghost = None;
        self.clear_hints();
        self.world.immortal = true;
        for i in [RUDEUS, MINE] {
            self.world.dismount(i);
            let h = &mut self.world.heroes[i];
            if h.down > 0. {
                (h.down, h.hp) = (0., h.hp.max(45.));
            }
        }
        // Máquina parada ali taparia a vista, ou o lugar de alguém.
        let near = |at: Vec2| posts.iter().any(|p| p.distance(at) < 7.);
        let ids = self.world.machines.iter().filter(|m| near(m.at));
        for id in ids.map(|m| m.id).collect::<Vec<_>>() {
            self.world.recall(id, true);
        }
    }
    /// A câmera volta. O mirante só some depois, quando ela já chegou.
    pub fn look_away(&mut self) {
        if let Some(v) = &mut self.vista {
            v.open = false;
        }
    }
    pub fn leave_vista(&mut self) {
        self.vista = None;
        self.scene = false;
        self.world.immortal = false;
    }

    /// Numa cena, cada um anda até o seu lugar e olha para onde deve. No mirante é o vale.
    /// Quem demora demais, ou caiu no caminho, aparece lá: a cena não pode esperar para
    /// sempre.
    fn stroll(&mut self, dt: f32) {
        const PATIENCE: f32 = 4.;
        let (posts, t, look, hurry) = if let Some(v) = self.vista.as_mut().filter(|v| v.open) {
            v.t += dt;
            (v.posts, v.t, None, false)
        } else if let Some(s) = &mut self.stand {
            s.t += dt;
            (s.posts, s.t, Some(s.look), s.hurry)
        } else {
            return;
        };
        for (i, &post) in posts.iter().enumerate() {
            if self.world.heroes[i].ride.is_some() {
                continue;
            }
            let h = &self.world.heroes[i];
            let gap = h.at.distance(post);
            if t > PATIENCE && gap > 0.3 {
                let floor = self.world.land.floor(post, 99.);
                self.world.heroes[i].place(post, floor);
            } else if gap > 0.12 {
                // De perto vai reto: o caminho passa pelo meio das casas.
                let path = if gap < 1. {
                    vec![]
                } else {
                    let floor = self.world.land.floor(post, 99.);
                    self.world.way(i, post, floor)
                };
                let next = path.into_iter().find(|p| p.distance(h.at) > 0.1);
                let way = (next.unwrap_or(post) - h.at).normalize_or_zero();
                let h = &mut self.world.heroes[i];
                // Chega andando devagar, para não passar do lugar.
                h.walk = way * (gap * 2.).clamp(0.3, if hurry { 1. } else { 0.8 });
                h.dir = way;
            } else {
                // Lado a lado, um pouco virados um para o outro.
                let other = (posts[1 - i] - post).normalize_or_zero();
                let to = match look {
                    Some(p) => (p - post).normalize_or(Vista::SOUTH),
                    None => (Vista::SOUTH + other * 0.4).normalize(),
                };
                let h = &mut self.world.heroes[i];
                let turn = h.dir.angle_to(to).clamp(-3. * dt, 3. * dt);
                h.dir = Vec2::from_angle(turn).rotate(h.dir);
            }
        }
    }

    fn drive(&mut self, dir: Vec2, aim: Option<Vec2>) {
        if let Some(id) = self.world.heroes[RUDEUS].ride
            && let Some(m) = self.world.machine_mut(id)
            && let Some(c) = &mut m.command
        {
            *c = Command {
                dir,
                fire: false,
                aim,
            };
        }
    }

    // ---------- passo ----------
    /// Um passo de 1/60 de segundo.
    pub fn tick(&mut self) {
        let dt = TICK;
        self.time += dt;
        self.kit.seconds += dt;
        self.shake = (self.shake - dt * 2.4).max(0.);
        if self.curtain(dt) {
            return;
        }
        for kind in [RUDEUS, MINE] {
            self.choose(kind, 0);
        }
        self.gossip();
        self.act(dt);
        self.think(dt);
        self.world.step(dt);
        self.dwell(dt);
        self.talk(dt);
        self.listen();
        self.watch(dt);
        // Botão que se aperta vale por um passo só. O que se segura continua.
        let o = &mut self.orders;
        o.dodge = [false; 2];
        o.mount = [false; 2];
        o.ask = [false; 4];
        o.heal = [false; 2];
        o.heal_ally = [false; 2];
        o.hold = None;
        o.release = false;
        o.cancel = false;
        o.spin = false;
        o.recall = false;
        o.stow = None;
        o.swap = false;
        for f in &mut self.found {
            f.2 -= dt;
        }
        self.found.retain(|f| f.2 > 0.);
        self.yard.fade(dt);
        let quiet = self.quiet();
        for hint in &mut self.hints {
            if let Some(h) = hint {
                // No controle só se pede magia sem conversa no ar: a dica espera.
                if h.0 == Hint::Ask && !quiet {
                    continue;
                }
                h.1 -= dt;
                if h.1 <= 0. {
                    *hint = None;
                }
            }
        }
        if let Some(n) = &mut self.notice {
            n.1 -= dt;
            if n.1 <= 0. {
                self.notice = None;
            }
        }
    }

    /// Passo da cortina. Devolve `true` enquanto o mundo fica parado.
    fn curtain(&mut self, dt: f32) -> bool {
        let Some(c) = &mut self.curtain else {
            return false;
        };
        c.t += dt;
        if c.t < c.secs {
            return !c.done;
        }
        if c.done {
            self.curtain = None;
            return false;
        }
        (c.done, c.t) = (true, 0.);
        match c.turn {
            Turn::Respawn => self.respawn(),
            Turn::Rewind => self.rewind = true,
            Turn::Restart => self.restart(),
            Turn::Door(to) => self.pass(to),
            Turn::Travel(to) => self.travel(to),
            Turn::End => self.ended = true,
            Turn::Chapter => self.chapter = true,
        }
        true
    }

    // ---------- as missões na tela ----------
    /// O que o Rudeus leva agora.
    pub fn cargo(&self) -> Cargo {
        let e = &self.kit.errands;
        let left = e.served.iter().filter(|s| !**s).count() as u32;
        Cargo {
            coat: e.coat == Step::Going,
            pots: if e.soup == Step::Going { left } else { 0 },
        }
    }
    /// Para onde as missões apontam, da sala em que a dupla está.
    pub fn goals(&self) -> Vec<Goal> {
        let e = &self.kit.errands;
        if self.map() != Map::City || !e.settled {
            return vec![];
        }
        let find = |soul: Soul| self.folk.iter().find(|p| p.soul == soul);
        let mut who: Vec<&Person> = vec![];
        who.extend(match e.spark {
            Step::New => find(Soul::Tico),
            Step::Going => find(Soul::Faisca),
            _ => None,
        });
        match e.coat {
            Step::New | Step::Back => who.extend(find(Soul::Varga)),
            Step::Going => {
                let post = rooms::spot(city::TOWN, 26., 83.);
                who.extend(self.folk.get(self.keeper("guarda_da_muralha", post)));
            }
            Step::Done => {}
        }
        match e.soup {
            Step::New | Step::Back => who.extend(find(Soul::Odete)),
            // Fria, ela volta para o fogão.
            Step::Going if self.heat <= 0. => who.extend(find(Soul::Odete)),
            Step::Going => {
                for (k, (name, at, _)) in super::folk::SOUP.into_iter().enumerate() {
                    if !e.served[k] {
                        let post = rooms::spot(city::TOWN, at.0, at.1);
                        who.extend(self.folk.get(self.keeper(name, post)));
                    }
                }
            }
            Step::Done => {}
        }
        let goal = |p: &&Person| {
            let here = p.room == self.room;
            let at = if here {
                p.pos()
            } else {
                let c = city::toward(self.room, p.room)?;
                let at = *self.spots(self.room, c).first()?;
                Vec3::new(at.x, self.world.land.floor(at, 99.), at.y)
            };
            Some(Goal {
                at,
                soul: p.soul,
                here,
            })
        };
        who.iter().filter_map(goal).collect()
    }
    /// As mãos do Rudeus seguem a carga, e as patas da Faísca, a missão do Tico.
    fn bear(&mut self) {
        let load = self.cargo();
        let loaded = load != Cargo::default();
        if loaded && !self.scene {
            // Com muita panela ele segura mais baixo, para enxergar por cima.
            let low = load.pots.saturating_sub(1) as f32 * 0.09;
            self.grasp = Grasp {
                at: Some(Vec3::new(0., 0.8 - low, 0.46)),
                half: 0.25,
                knee: false,
                slung: true,
            };
        } else if self.loaded {
            self.grasp = default();
        }
        self.loaded = loaded && !self.scene;
        let now = (self.room, self.kit.errands.spark);
        if self.trod == now {
            return;
        }
        self.trod = now;
        self.trail.clear();
        if now.1 != Step::Going {
            return;
        }
        let ends = match now.0 {
            city::TOWN => [rooms::spot(now.0, 58.6, 66.4), self.spot('2')],
            city::WORKSHOP => [self.spot('S'), self.spot('P')],
            _ => return,
        };
        let land = &self.world.land;
        let path = super::folk::route(land, ends[0], ends[1]);
        let mut last = ends[0];
        for (k, at) in path.into_iter().enumerate() {
            if at.distance(last) < 0.62 {
                continue;
            }
            let way = (at - last).normalize();
            let side = way.perp() * if k % 2 == 0 { 0.16 } else { -0.16 };
            last = at;
            let p = at + side;
            self.trail
                .push((Vec3::new(p.x, land.floor(p, 99.), p.y), way));
        }
    }
    /// A dois, na cidade, a tela só cabe os dois até certo ponto. Quem ficou para trás
    /// aparece perto do outro, como o parceiro do computador faz.
    fn gather(&mut self, dt: f32) {
        const FAR: f32 = 17.;
        let [a, b] = &self.world.heroes;
        let free = self.coop && !self.scene && a.able() && b.able();
        let far = free && a.at.distance(b.at) > FAR;
        self.parted = if far { self.parted + dt } else { 0. };
        if self.parted < 1.2 {
            return;
        }
        self.parted = 0.;
        // Fica quem está andando. Com os dois parados, ou os dois andando, é o Rudeus.
        let walks = |i: usize| self.orders.walk[i] != Vec2::ZERO;
        let stay = if walks(MINE) && !walks(RUDEUS) {
            MINE
        } else {
            RUDEUS
        };
        self.world.dismount(1 - stay);
        self.beside_of(1 - stay, stay);
    }

    /// Lê o que aconteceu no mundo e que muda o jogo, não só a tela.
    fn listen(&mut self) {
        for cue in std::mem::take(&mut self.world.cues) {
            match &cue {
                Cue::Recall {
                    slot: Some(s),
                    swap: false,
                    health,
                    ..
                } => self.rest(*s, 1.2 + 9. * (1. - health)),
                Cue::MachineLost { slot } => {
                    if let Some(s) = slot.filter(|_| !self.world.fleeing) {
                        self.rest(s, 10.);
                    }
                    self.tell(Notice::Lost(*slot));
                }
                Cue::Picked(item, _) => self.take(*item),
                Cue::Boom { r, .. } => self.shake = self.shake.max((r * 0.22).min(0.8)),
                Cue::Stomp(_, r) => self.shake = self.shake.max((r * 0.3).min(0.7)),
                Cue::Heave(_) => self.shake = self.shake.max(0.16),
                Cue::HeroHurt(..) => self.shake = self.shake.max(0.35),
                Cue::BossDown(_) => self.shake = 1.,
                Cue::PartLost(..) => {
                    self.shake = 0.8;
                    self.freeze = 0.09;
                }
                Cue::Shatter(_) => self.freeze = self.freeze.max(0.03),
                Cue::Slipped(..) => self.slipped = true,
                Cue::Feat(f) => self.boast(*f),
                _ => {}
            }
            self.cues.push(cue);
        }
    }

    /// Porta, queda da dupla e música da luta.
    fn watch(&mut self, dt: f32) {
        let down = self.world.heroes.iter().all(|h| h.down > 0.);
        self.lost = if down { self.lost + dt } else { 0. };
        if self.lost > 1.4 {
            self.lost = 0.;
            self.show_title(None, "titulo.queda", true);
            self.fell();
        }
        if self
            .world
            .boiler
            .as_ref()
            .is_some_and(|b| b.chase.is_some_and(|c| c.caught))
        {
            self.fell();
        }
        let us = self.leader();
        // Na fuga e no fim, quem diz a hora de passar é o roteiro.
        let next = self.room + 1;
        if next < rooms::CHASE && us.y < rooms::doorstep(next) {
            self.arrive(next);
        }
        if self.map() == Map::City {
            if !self.scene {
                self.knock();
            }
            self.bear();
            self.gather(dt);
        }
        if self.world.boiler.is_none() && !self.world.fleeing && !self.scene {
            self.music = Some(if self.world.fighting() {
                "combate"
            } else if self.map() == Map::City {
                "vila"
            } else {
                "aventura"
            });
        }
    }

    /// Onde está quem o jogador controla.
    fn leader(&self) -> Vec2 {
        self.world.heroes[self.lead()].at
    }

    /// A saída da área, em passos.
    pub fn door(&self) -> Vec2 {
        rooms::exit(self.room)
    }

    /// Projeto que tem os dois bancos e rodas, para a fuga.
    pub fn duo_plan(&self) -> (usize, Plan) {
        let slot = self
            .kit
            .plans
            .iter()
            .position(|p| p.count(Part::Driver) > 0 && p.count(Part::Rider) > 0 && p.wheels() > 1)
            .unwrap_or(0);
        (slot, self.kit.plans[slot].clone())
    }
}

/// O mundo com o mapa inteiro, e a dupla no começo da área em que parou.
fn found(kit: &Kit) -> (World, Room) {
    // Save de uma área que já não existe abre na última do mapa dela.
    let map = Map::of(kit.room);
    let mut room = map.carve();
    let n = rooms::slot(kit.room).min(room.marks.len() - 1);
    let mut land = std::mem::take(&mut room.land);
    if map == Map::Bench {
        land.marks = room.marks[0].clone();
    } else {
        for c in ['r', 'm'] {
            land.marks.insert(c, room.marks[n][&c].clone());
        }
    }
    if map == Map::Prologue {
        rooms::settle(&mut land, n);
        // Barril de área já vencida não volta.
        let barrels = room.marks[n..].iter().filter_map(|m| m.get(&'E'));
        land.marks.insert('E', barrels.flatten().copied().collect());
    }
    let mut world = World::new(land, kit.level.rigor());
    world.empower(kit.boons());
    (world, room)
}

/// Uma partida com o roteiro rodando junto.
pub struct Session {
    pub game: Shared,
    tasks: Vec<Task>,
    serial: u32,
}

impl Session {
    pub fn new(kit: Kit, coop: bool) -> Self {
        Self {
            game: Arc::new(Mutex::new(Game::new(kit, coop))),
            tasks: vec![],
            serial: 0,
        }
    }

    pub fn tick(&mut self) {
        let (whole, starts) = {
            let mut g = self.game.lock().unwrap();
            if self.serial != g.serial {
                self.serial = g.serial;
                self.tasks.clear();
                (true, vec![g.room])
            } else {
                g.tick();
                // O mapa acabou de ser refeito: o roteiro de antes não vale neste.
                if g.serial != self.serial {
                    return;
                }
                (false, std::mem::take(&mut g.arrived))
            }
        };
        let cx = |n: usize| Cx(self.game.clone(), n);
        if whole {
            super::script::begin(&cx);
        }
        for n in starts {
            self.tasks.push(super::script::room(cx(n), n));
        }
        // Atrás da cortina o roteiro espera.
        let closed = {
            let g = self.game.lock().unwrap();
            g.curtain.is_some_and(|c| !c.done)
        };
        if closed {
            return;
        }
        let mut cx = Context::from_waker(Waker::noop());
        let mut live = std::mem::take(&mut self.tasks);
        live.retain_mut(|t| t.as_mut().poll(&mut cx).is_pending());
        live.append(&mut self.game.lock().unwrap().fresh);
        self.tasks = live;
    }
}

/// O que o roteiro de uma área usa para mexer na partida e esperar por ela.
#[derive(Clone)]
pub struct Cx(pub Shared, pub usize);

impl Cx {
    pub fn with<R>(&self, f: impl FnOnce(&mut Game) -> R) -> R {
        f(&mut self.0.lock().unwrap())
    }
    /// Espera a condição valer. Olha uma vez por passo.
    pub fn until<F: FnMut(&mut Game) -> bool + Send + Unpin>(&self, f: F) -> Until<F> {
        Until {
            game: self.0.clone(),
            f,
            fresh: true,
        }
    }
    pub async fn secs(&self, s: f32) {
        let from = self.with(|g| g.time);
        self.until(move |g| g.time - from >= s).await;
    }
    pub async fn frame(&self) {
        self.until(|_| true).await;
    }
    /// Roda junto com o resto.
    pub fn along<F>(&self, f: impl FnOnce(Self) -> F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let task = f(self.clone());
        self.with(|g| g.spawn(task));
    }
    pub fn say(&self, id: &str) {
        self.with(|g| g.say(id));
    }
    pub fn shout(&self, id: &str) {
        self.with(|g| g.shout(id));
    }
    pub fn mark(&self, c: char) -> Vec2 {
        let area = self.1;
        self.with(|g| g.spots(area, c).first().copied().unwrap_or_default())
    }
    /// Todas as marcas destas letras, na ordem delas.
    pub fn posts(&self, marks: &str) -> Vec<Vec2> {
        let area = self.1;
        self.with(|g| {
            let all = marks.chars().flat_map(|c| g.spots(area, c).to_vec());
            all.collect()
        })
    }
    /// Põe uma coisa no chão desta área.
    pub fn place(&self, at: Vec2, chest: bool, goods: &[(Good, u32)]) -> u32 {
        let area = self.1;
        self.with(|g| g.place(area, at, chest, goods, None))
    }

    /// Conversa que vai ficando mais clara se a dupla demora. Só conta o tempo em
    /// silêncio e sem luta, e para assim que `done` valer. Cada passo é uma conversa da
    /// tabela: com `raizes` e três tempos, `raizes-0`, `raizes-1` e `raizes-2`.
    pub async fn clue(
        &self,
        id: &str,
        done: impl Fn(&mut Game) -> bool + Send + Sync + Copy + Unpin,
        steps: &[f32],
    ) {
        for (k, &secs) in steps.iter().enumerate() {
            let mut t = 0.;
            self.until(move |g| {
                if g.quiet() && !g.world.fighting() {
                    t += TICK;
                }
                done(g) || t >= secs
            })
            .await;
            if self.with(done) {
                return;
            }
            self.say(&format!("{id}-{k}"));
        }
    }

    /// Luta em levas. A próxima entra quando sobram dois.
    pub async fn fight(&self, waves: &[&[(Kind, usize)]], marks: &str) {
        let posts = self.posts(marks);
        self.with(|g| {
            let waves: Vec<Vec<_>> = waves.iter().map(|w| w.to_vec()).collect();
            g.last_wave = waves.len() == 1;
            g.call(&waves[0].clone(), &posts);
            g.fight = Some(Fight::new(waves, posts));
        });
        self.until(|g| g.fought()).await;
    }

    /// Turma que já está na sala, dormindo.
    pub fn guard(&self, squad: char, groups: &[(Kind, usize)], marks: &str) {
        let posts = self.posts(marks);
        let guard = self.with(|g| {
            let guard = Guard {
                squad,
                groups: groups.to_vec(),
                posts,
            };
            g.post(&guard, true);
            g.guards.push(guard.clone());
            guard
        });
        self.along(|cx| async move {
            let c = guard.squad;
            cx.until(move |g| g.squad(c) == 0 && g.curtain.is_none())
                .await;
            cx.with(|g| g.guards.retain(|x| x.squad != c));
        });
    }

    pub async fn taken(&self, item: u32) {
        self.until(move |g| !g.world.lies(item)).await;
    }
}

pub struct Until<F> {
    game: Shared,
    f: F,
    fresh: bool,
}

impl<F: FnMut(&mut Game) -> bool + Unpin> Future for Until<F> {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> {
        // Toda espera dura pelo menos um passo, como no protótipo.
        if std::mem::take(&mut self.fresh) {
            return Poll::Pending;
        }
        let me = &mut *self;
        let done = (me.f)(&mut me.game.lock().unwrap());
        if done { Poll::Ready(()) } else { Poll::Pending }
    }
}
