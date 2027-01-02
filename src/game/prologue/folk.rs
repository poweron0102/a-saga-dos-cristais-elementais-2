//! Quem mora na Cidadela-Forja: onde cada um fica, para onde anda, o que faz parado e como
//! se fala com ele. As missões ficam em `city/story.rs`, e o boneco, em `view/folk.rs`.
use super::{
    city::{CELLAR, TAVERN, TOWN, yard},
    game::{Game, Voice},
    kit::{Errands, Step},
    rooms::{Map, spot},
};
use crate::game::rules::{
    MINE, Phase, RUDEUS,
    land::{CELL, Land, STEP},
};
use bevy::prelude::*;

/// Alguém da cidade.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Soul {
    Varga,
    Odete,
    Brasa,
    Selenio,
    Tico,
    Nilo,
    Iris,
    Faisca,
    /// Figurante, pelo lugar dele em [`EXTRAS`].
    Extra(u8),
}

/// Os figurantes, na ordem de `assets/data/figurantes.ron`.
pub const EXTRAS: [&str; 26] = [
    "lavadeira",
    "lenhador",
    "avo_do_gorro",
    "avo_do_lenco",
    "padeira",
    "carregador",
    "viajante",
    "feirante",
    "viuva",
    "menino",
    "menina",
    "ferreiro",
    "montadora",
    "mestre_de_obra",
    "aprendiz",
    "caldeireira",
    "relojoeiro",
    "novico",
    "copista",
    "leitora",
    "arquivista",
    "runista",
    "escriba",
    "guarda_da_muralha",
    "guarda_do_portao",
    "sargento",
];

/// Um figurante pelo nome.
pub fn extra(name: &str) -> Soul {
    let n = EXTRAS.iter().position(|e| *e == name);
    Soul::Extra(n.unwrap_or_else(|| panic!("não há o figurante {name}")) as u8)
}

impl Soul {
    /// Os que têm modelo próprio, com o nome do arquivo.
    pub const RESIDENTS: [(Self, &'static str); 8] = [
        (Self::Varga, "varga"),
        (Self::Odete, "odete"),
        (Self::Brasa, "brasa"),
        (Self::Selenio, "selenio"),
        (Self::Tico, "tico"),
        (Self::Nilo, "nilo"),
        (Self::Iris, "iris"),
        (Self::Faisca, "faisca"),
    ];
    /// A altura, em partes da de um adulto. A dos figurantes está na ficha de cada um.
    pub fn size(self) -> f32 {
        match self {
            Self::Tico => 0.72,
            Self::Faisca => 0.5,
            Self::Odete => 0.9,
            Self::Nilo => 0.94,
            Self::Varga => 1.03,
            Self::Extra(9 | 10) => 0.7,
            _ => 1.,
        }
    }
    /// Um movimento que só este morador tem: o nome, e se ele se repete.
    pub fn own(self, clip: &str) -> Option<bool> {
        let all: &[(&str, bool)] = match self {
            Self::Brasa => &[
                ("martelar", true),
                ("limpar_testa", false),
                ("cruzar_bracos", true),
            ],
            Self::Varga => &[
                ("continencia", false),
                ("barrar", false),
                ("ordenar", false),
            ],
            Self::Selenio => &[("cofiar", true), ("conjurar", false), ("estudar", true)],
            Self::Odete => &[("servir", true), ("limpar_maos", true), ("ralhar", true)],
            Self::Tico => &[
                ("pular", true),
                ("ajeitar_oculos", false),
                ("cocar_cabeca", false),
            ],
            Self::Nilo => &[
                ("pescar", true),
                ("lancar", false),
                ("fisgar", false),
                ("ajeitar_chapeu", false),
            ],
            Self::Iris => &[("tocar", true), ("cantar", true), ("lembrar", false)],
            Self::Faisca => &[
                ("sentar", true),
                ("deitar", true),
                ("cheirar", true),
                ("sacudir", false),
                ("chamar", false),
            ],
            Self::Extra(_) => &[
                ("frio", true),
                ("frio_maos", true),
                ("sentada", true),
                ("sentada_comer", true),
                ("sentada_conversa", true),
            ],
        };
        all.iter().find(|c| c.0 == clip).map(|c| c.1)
    }
}

/// A que distância de alguém se fala com ele, em passos.
pub const REACH: f32 = 1.5;
/// O corpo de alguém, em passos: ninguém passa por dentro.
const BODY: f32 = 0.5;
/// Quanto se anda por segundo, em passos: devagar e com pressa.
const PACE: [f32; 2] = [0.95, 3.1];

#[derive(Clone, Debug)]
pub struct Person {
    pub soul: Soul,
    /// A sala em que está.
    pub room: usize,
    pub at: Vec2,
    pub y: f32,
    pub dir: Vec2,
    /// O lugar dele e para onde olha quando está lá.
    pub home: Vec2,
    pub look: Vec2,
    /// O que faz parado, e com que cara.
    pub pose: &'static str,
    pub mood: &'static str,
    /// Quanto o banco o ergue do chão, em blocos. Sentado ele não se vira.
    pub seat: Option<f32>,
    /// O que diz a quem puxa conversa, uma de cada vez.
    pub chat: &'static [&'static str],
    told: usize,
    /// Tem uma missão para dar, ou espera a dupla voltar dela.
    pub calls: bool,
    /// A ronda dele, e em que ponto dela está.
    beat: Vec<Vec2>,
    turn: usize,
    rest: f32,
    path: Vec<Vec2>,
    hurry: bool,
    /// Passos por segundo agora.
    pub pace: f32,
    /// Um gesto pedido pela cena: quantos já foram, e qual.
    pub act: (u32, &'static str),
    /// Há quanto tempo saiu do caminho de um carro.
    dodged: f32,
}

impl Person {
    /// Alguém de pé neste ponto da sala, virado para `look`, tudo em blocos dela.
    pub fn new(g: &Game, soul: Soul, room: usize, at: (f32, f32), look: (f32, f32)) -> Self {
        let (at, look) = (spot(room, at.0, at.1), spot(room, look.0, look.1));
        Self {
            soul,
            room,
            at,
            y: g.world.land.floor(at, 99.),
            dir: (look - at).normalize_or(Vec2::Y),
            home: at,
            look,
            pose: "parada",
            mood: "neutra",
            seat: None,
            chat: &[],
            told: 0,
            calls: false,
            beat: vec![],
            turn: 0,
            rest: 0.,
            path: vec![],
            hurry: false,
            pace: 0.,
            act: (0, ""),
            dodged: 9.,
        }
    }
    fn posed(mut self, pose: &'static str, mood: &'static str) -> Self {
        (self.pose, self.mood) = (pose, mood);
        self
    }
    fn says(mut self, chat: &'static [&'static str]) -> Self {
        self.chat = chat;
        self
    }
    fn sits(mut self, up: f32) -> Self {
        self.seat = Some(up);
        self
    }
    /// Anda de um ponto ao outro desta lista, e volta.
    fn strolls(mut self, beat: &[(f32, f32)]) -> Self {
        self.beat = beat.iter().map(|p| spot(self.room, p.0, p.1)).collect();
        self
    }
    /// O meio do corpo, para a tela e para o caminho.
    pub fn pos(&self) -> Vec3 {
        Vec3::new(self.at.x, self.y, self.at.y)
    }
    /// Está parado no lugar dele, sem nada a fazer?
    fn settled(&self) -> bool {
        self.path.is_empty() && self.at.distance(self.home) < 0.2
    }
    /// Anda até lá, e é lá que passa a ficar.
    pub fn goes(&mut self, land: &Land, to: Vec2, hurry: bool) {
        self.home = to;
        self.path = route(land, self.at, to);
        self.hurry = hurry;
        self.beat.clear();
    }
    /// Aparece já no lugar.
    pub fn stands(&mut self, land: &Land, room: usize, at: Vec2, look: Vec2) {
        (self.room, self.at, self.home, self.look) = (room, at, at, look);
        self.y = land.floor(at, 99.);
        self.dir = (look - at).normalize_or(self.dir);
        self.path.clear();
        self.beat.clear();
        self.seat = None;
        self.dodged = 9.;
    }
    pub fn does(&mut self, clip: &'static str) {
        self.act = (self.act.0 + 1, clip);
    }
}

/// O caminho de um ponto a outro, a pé.
pub fn route(land: &Land, from: Vec2, to: Vec2) -> Vec<Vec2> {
    let goal = [(to, land.floor(to, 99.))];
    let field = land.field(
        land.whole(),
        goal.into_iter(),
        |i| land.walkable(i),
        STEP,
        false,
    );
    let (mut at, mut y, mut path) = (from, land.floor(from, 99.), vec![]);
    while at.distance(to) > CELL && path.len() < 600 {
        let Some(next) = land.descend(&field, at, y) else {
            break;
        };
        at = next;
        y = land.floor(at, y);
        path.push(at);
    }
    path.push(to);
    path
}

/// Quem está em cada lugar, com a cidade no ponto em que as missões estão.
pub fn people(g: &Game) -> Vec<Person> {
    use Soul::*;
    let e: &Errands = &g.kit.errands;
    let at = |soul, room, at, look| Person::new(g, soul, room, at, look);
    let town = |name: &str, p, look| at(extra(name), TOWN, p, look);
    let mut all = vec![];

    // ---------- os moradores ----------
    let varga = at(Varga, TOWN, (45.8, 77.), (48., 76.)).posed("parada", "neutra");
    all.push(varga.says(if e.coat == Step::Done {
        &["papo-varga2"]
    } else {
        &["papo-varga"]
    }));
    let odete = at(Odete, TAVERN, (10.9, 4.6), (10.6, 7.)).posed("limpar_maos", "neutra");
    all.push(odete.says(if e.soup == Step::Done {
        &["papo-odete2"]
    } else {
        &["papo-odete"]
    }));
    all.push(
        at(Brasa, TAVERN, (7.5, 6.8), (9.6, 7.4))
            .posed("cruzar_bracos", "brava")
            .says(&["papo-brasa"]),
    );
    all.push(
        at(Selenio, TAVERN, (12.5, 6.9), (10.4, 7.5))
            .posed("cofiar", "pensativa")
            .says(&["papo-selenio"]),
    );
    all.push(
        at(Iris, TAVERN, (2.6, 11.4), (6., 11.8))
            .posed("tocar", "alegre")
            .says(&["papo-iris"]),
    );
    all.push(
        at(Nilo, TOWN, (11.5, 72.), (4., 73.4))
            .posed("triste", "triste")
            .says(&["papo-nilo"]),
    );
    let (tico, look) = match e.spark {
        // Atrás da Faísca, na frente da oficina.
        Step::Going => ((42.4, 64.2), (40., 61.)),
        _ => ((60.4, 65.2), (60., 68.)),
    };
    let tico = at(Tico, TOWN, tico, look);
    all.push(match e.spark {
        Step::Done => tico.posed("pular", "alegre").says(&["papo-tico2"]),
        _ => tico.posed("triste", "triste").says(&["papo-tico"]),
    });
    all.push(if e.spark == Step::Done {
        at(Faisca, TOWN, (61.8, 65.7), (60., 68.)).posed("sentar", "alegre")
    } else {
        at(Faisca, CELLAR, (3., 7.6), (6., 7.4)).posed("deitar", "medo")
    });

    // ---------- a taverna: a Ordem de um lado, o Conclave do outro ----------
    const BENCH: f32 = 0.2;
    for (name, x, z, pose, mood, chat) in [
        ("ferreiro", 3.6, 5., "sentada_comer", "neutra", None),
        ("montadora", 3.6, 7., "sentada_conversa", "alegre", None),
        (
            "caldeireira",
            6.4,
            6.9,
            "sentada",
            "brava",
            Some("papo-caldeireira"),
        ),
        ("mestre_de_obra", 6.4, 9., "sentada_comer", "neutra", None),
        ("arquivista", 16.4, 7., "sentada_comer", "neutra", None),
        ("leitora", 16.4, 8.8, "sentada_conversa", "alegre", None),
        (
            "runista",
            13.6,
            8.9,
            "sentada",
            "triste",
            Some("papo-runista"),
        ),
        ("escriba", 13.6, 10.4, "sentada_comer", "neutra", None),
    ] {
        let table = if x < 10. { 5. } else { 15. };
        let p = at(extra(name), TAVERN, (x, z), (table, z)).posed(pose, mood);
        let p = p.sits(BENCH);
        all.push(match chat {
            Some("papo-runista") => p.says(&["papo-runista"]),
            Some(_) => p.says(&["papo-caldeireira"]),
            None => p,
        });
    }

    // ---------- a muralha ----------
    let cold = |p: Person| p.posed("frio", "triste");
    all.push(town("guarda_do_portao", (54.8, 88.4), (52.4, 93.)).says(&["papo-portao"]));
    all.push(cold(town("guarda_da_muralha", (22., 83.), (22., 90.))));
    // O que recebe o casaco: depois dele, não treme mais.
    let guard = town("guarda_da_muralha", (26., 83.), (26., 90.)).says(&["papo-muralha"]);
    all.push(if matches!(e.coat, Step::New | Step::Going) {
        cold(guard)
    } else {
        guard.posed("parada", "alegre")
    });
    all.push(
        town("sargento", (46.6, 72.7), (43., 76.))
            .posed("conversa_brava", "brava")
            .says(&["patio"]),
    );

    // ---------- as três casas da sopa ----------
    for (k, (name, p, chat)) in SOUP.into_iter().enumerate() {
        let waits = !e.served[k] && e.soup != Step::Done;
        let who = town(name, p, (p.0, p.1 + 3.));
        all.push(if waits {
            who.posed("frio_maos", "triste").says(chat)
        } else {
            who.posed("parada", "alegre").says(&["papo-sopa"])
        });
    }

    // ---------- a rua ----------
    all.push(
        town("padeira", (57.4, 69.3), (57.4, 66.))
            .posed("frio_maos", "neutra")
            .says(&["papo-padeira"]),
    );
    all.push(
        town("feirante", (74.4, 69.5), (74.4, 66.))
            .posed("tedio", "neutra")
            .says(&["papo-feirante"]),
    );
    all.push(
        town("lavadeira", (31., 59.4), (32.4, 58.4))
            .posed("conversa", "neutra")
            .says(&["papo-lavadeira"]),
    );
    all.push(
        town("lenhador", (47.8, 60.4), (46.4, 61.2))
            .posed("pensar", "neutra")
            .says(&["papo-lenhador"]),
    );
    all.push(town("carregador", (51.6, 73.), (51.6, 79.)).strolls(&[(51.6, 79.), (51.4, 64.8)]));
    all.push(town("menina", (59.6, 47.2), (62., 46.)).posed("rir", "riso"));
    all.push(town("menino", (62., 46.9), (59.6, 47.2)).posed("comemorar", "alegre"));
    all.push(town("aprendiz", (31.4, 38.4), (28., 40.)).strolls(&[(31.4, 38.4), (43.6, 39.4)]));
    all.push(town("novico", (66.2, 38.4), (69., 41.)).strolls(&[(66.2, 38.4), (57., 39.6)]));
    all.push(
        town("copista", (72.4, 37.8), (72.4, 41.))
            .posed("pensar", "neutra")
            .says(&["papo-copista"]),
    );
    all.push(
        town("relojoeiro", (46.6, 20.4), (50., 11.))
            .posed("pensar", "triste")
            .says(&["papo-relojoeiro"]),
    );

    // ---------- o povoado de fora do muro ----------
    all.push(town("avo_do_gorro", (29., 98.), (32., 100.)).posed("tedio", "neutra"));
    all.push(town("carregador", (41., 95.), (44., 97.)).posed("frio", "triste"));
    all.push(
        town("lavadeira", (58.5, 94.), (56., 96.))
            .posed("acenar", "alegre")
            .says(&["papo-povoado"]),
    );
    all.push(town("lenhador", (73., 97.), (70., 99.)).posed("frio_maos", "neutra"));
    all.push(town("menino", (55.6, 99.4), (52., 99.)).posed("tedio", "neutra"));
    all
}

/// Quem mora nas casas da sopa, na ordem das marcas `A`, e o que diz enquanto espera.
pub const SOUP: [(&str, (f32, f32), &[&str]); 3] = [
    ("avo_do_lenco", (27., 63.2), &["papo-frio"]),
    ("viuva", (41., 37.), &["papo-frio"]),
    ("avo_do_gorro", (79., 80.1), &["papo-frio"]),
];

/// A que distância a entrega acontece sozinha, em passos. De carro, conta da lataria.
const GIVE: f32 = 1.9;

impl Game {
    /// O morador vai até lá, e é lá que passa a ficar, virado para `look`.
    pub fn send(&mut self, soul: Soul, to: Vec2, look: Vec2, hurry: bool) {
        let land = &self.world.land;
        if let Some(p) = self.folk.iter_mut().find(|p| p.soul == soul) {
            p.goes(land, to, hurry);
            p.look = look;
        }
    }
    /// O morador já aparece ali.
    pub fn bring(&mut self, soul: Soul, room: usize, at: Vec2, look: Vec2) {
        let land = &self.world.land;
        if let Some(p) = self.folk.iter_mut().find(|p| p.soul == soul) {
            p.stands(land, room, at, look);
        }
    }
    /// Quem mora mais perto deste ponto, entre os figurantes com esta cara.
    pub fn keeper(&self, name: &str, at: Vec2) -> usize {
        let soul = extra(name);
        let all = self.folk.iter().enumerate().filter(|(_, p)| p.soul == soul);
        let near = all.min_by(|a, b| {
            let far = |p: &Person| p.home.distance(at);
            far(a.1).total_cmp(&far(b.1))
        });
        near.expect("todo figurante das missões está na cidade").0
    }
    /// O primeiro com esta cara, nesta cidade.
    pub fn person(&mut self, soul: Soul) -> Option<&mut Person> {
        self.folk.iter_mut().find(|p| p.soul == soul)
    }
    #[cfg(test)]
    pub fn person_of(&self, soul: Soul) -> Vec2 {
        self.folk.iter().find(|p| p.soul == soul).unwrap().at
    }
    /// Com quem este herói falaria agora, se quisesse.
    pub fn beside(&self, i: usize) -> Option<usize> {
        let h = &self.world.heroes[i];
        let busy = self.scene || self.fight.is_some();
        if !h.able() || h.ride.is_some() || !self.quiet() || busy {
            return None;
        }
        let near = |p: &Person| (p.at.distance(h.at), (p.y - h.feet()).abs());
        let all = self.folk.iter().enumerate();
        let all = all.filter(|(_, p)| p.room == self.room && (p.calls || !p.chat.is_empty()));
        all.map(|(k, p)| (k, near(p)))
            .filter(|(_, (d, up))| *d < REACH && *up < 1.)
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|p| p.0)
    }
    /// A mesma coisa, mas um carro mais perto ganha a vez.
    pub fn listener(&self, i: usize) -> Option<usize> {
        let k = self.beside(i)?;
        let h = &self.world.heroes[i];
        let car = self.car_beside(i).and_then(|id| self.world.machine(id));
        let gap = car.map_or(99., |m| m.at.distance(h.at) - m.radius);
        (self.folk[k].at.distance(h.at) < gap + BODY).then_some(k)
    }
    /// Alguém puxou conversa com este morador? Cada pedido vale uma vez.
    pub fn asked(&mut self, soul: Soul) -> bool {
        let yes = self.asked.is_some_and(|k| self.folk[k].soul == soul);
        if yes {
            self.asked = None;
        }
        yes
    }
    /// O Rudeus, que leva a carga, está perto o bastante deste morador? Vale a pé ou de
    /// carro, se o carro estiver devagar.
    pub fn hands_to(&self, k: usize) -> bool {
        let p = &self.folk[k];
        p.room == self.room
            && self.world.heroes.iter().any(|h| {
                let wide = h.ride.and_then(|id| self.world.machine(id));
                let (r, slow) = wide.map_or((0., true), |m| (m.radius, m.vel.length() < 2.4));
                let level = (h.ground - p.y).abs() < 1.;
                h.who == RUDEUS && slow && level && h.at.distance(p.at) < GIVE + r
            })
    }
    /// O pedido que nenhuma missão quis no passo anterior vira um papo qualquer, que se
    /// repete quantas vezes se quiser.
    pub(super) fn gossip(&mut self) {
        let Some(k) = self.asked.take() else { return };
        // Com o sargento se escolhe o treino. Na primeira vez ele se apresenta antes.
        if self.folk[k].soul == yard::sergeant() {
            if !self.introduce() {
                self.yard.open = Some(yard::Leaf::Drills);
            }
            return;
        }
        let p = &mut self.folk[k];
        let Some(id) = p.chat.get(p.told % p.chat.len().max(1)) else {
            return;
        };
        p.told += 1;
        self.chatting = Some(k);
        self.queue(id);
    }

    /// Um passo de quem mora na cidade.
    pub(super) fn dwell(&mut self, dt: f32) {
        if self.map() != Map::City {
            return;
        }
        if self.chatting.is_some() && self.quiet() && !self.scene {
            self.chatting = None;
        }
        let w = &self.world;
        let cars: Vec<(Vec2, f32, Vec2, f32)> = w
            .machines
            .iter()
            .filter(|m| m.phase == Phase::Live)
            .map(|m| (m.at, m.radius, m.vel, m.ground))
            .collect();
        let us = w.heroes.each_ref().map(|h| (h.at, h.ground));
        let who = [RUDEUS, MINE].map(|i| i == self.lead() || self.coop);
        for (k, p) in self.folk.iter_mut().enumerate() {
            if p.room != self.room {
                continue;
            }
            let land = &self.world.land;
            p.dodged += dt;
            // Um carro vem vindo: sai da frente, e depois volta.
            let hit = cars.iter().find_map(|(at, r, vel, y)| {
                let off = p.at - *at;
                let deep = r + BODY + 0.1 - off.length();
                let rolls = vel.length() > 0.6 && (y - p.y).abs() < 1.;
                (deep > 0. && p.seat.is_none() && rolls).then_some((off, deep, *vel))
            });
            if let Some((off, deep, vel)) = hit.filter(|_| !self.scene) {
                // Para o lado do carro, e não para a frente dele.
                let side = vel.normalize_or(Vec2::X).perp();
                let way = side * off.dot(side).signum() + off.normalize_or(side) * 0.4;
                let to = p.at + way.normalize() * deep.min(0.12);
                if land.straight(p.at, p.y, to, STEP, false) {
                    p.at = to;
                    p.y = land.floor(to, p.y);
                }
                if p.dodged > 1.5 {
                    p.does("susto");
                }
                p.dodged = 0.;
                p.pace = 0.;
                continue;
            }
            if p.dodged > 2.2 && p.path.is_empty() && p.at.distance(p.home) > 0.3 {
                p.path = route(land, p.at, p.home);
            }
            let near = (0..2)
                .filter(|i| who[*i] && (us[*i].1 - p.y).abs() < 1.)
                .map(|i| us[i].0)
                .min_by(|a, b| a.distance(p.at).total_cmp(&b.distance(p.at)))
                .filter(|at| at.distance(p.at) < 2.);
            let talks = self.chatting == Some(k);
            // Quem passeia para quando alguém chega perto.
            let waits = !p.beat.is_empty() && (near.is_some() || talks);
            if p.settled() && !p.beat.is_empty() && !waits {
                p.rest -= dt;
                if p.rest <= 0. {
                    p.turn = (p.turn + 1) % p.beat.len();
                    p.rest = 3. + (k % 4) as f32;
                    p.home = p.beat[p.turn];
                    p.path = route(land, p.at, p.home);
                }
            }
            while p.path.first().is_some_and(|q| q.distance(p.at) < 0.12) {
                p.path.remove(0);
            }
            p.pace = 0.;
            let mut face = None;
            if let Some(q) = p.path.first().filter(|_| !waits) {
                let way = *q - p.at;
                p.pace = PACE[usize::from(p.hurry)];
                p.at += way.clamp_length_max(p.pace * dt);
                p.y = land.floor(p.at, p.y + STEP);
                face = Some(way);
            } else if p.seat.is_none() {
                // Parado, olha para quem chega para falar com ele.
                let listens = (talks || p.calls || !p.chat.is_empty()) && !self.scene;
                face = near
                    .filter(|_| listens)
                    .or((p.path.is_empty() && p.beat.is_empty()).then_some(p.look))
                    .map(|to| to - p.at);
            }
            if let Some(way) = face.filter(|w| w.length() > 0.05) {
                let rate = if p.pace > 0. { 9. } else { 4. } * dt;
                let turn = p.dir.angle_to(way).clamp(-rate, rate);
                p.dir = Vec2::from_angle(turn).rotate(p.dir);
            }
        }
        if !self.scene {
            self.elbow();
        }
    }

    /// Ninguém anda por dentro de ninguém: a dupla contorna quem está parado.
    fn elbow(&mut self) {
        for h in &mut self.world.heroes {
            if h.ride.is_some() || h.airborne {
                continue;
            }
            for p in self.folk.iter().filter(|p| p.room == self.room) {
                let off = h.at - p.at;
                let deep = BODY * p.soul.size().max(0.7) - off.length();
                if deep <= 0. || (p.y - h.ground).abs() > 1. {
                    continue;
                }
                let way = off.normalize_or(-h.dir);
                // Um pouco para o lado também, senão quem anda reto fica preso nele.
                let way = (way + way.perp() * 0.35).normalize();
                let to = h.at + way * deep;
                if self.world.land.straight(h.at, h.ground, to, STEP, false) {
                    h.at = to;
                    h.ground = self.world.land.floor(to, h.ground);
                }
            }
        }
    }

    /// De quem é esta fala, entre os moradores.
    pub fn speaker(&self, who: Voice) -> Option<usize> {
        let Voice::Folk(soul) = who else { return None };
        let near = self.chatting.filter(|k| self.folk[*k].soul == soul);
        near.or_else(|| {
            let here = |p: &Person| p.soul == soul && p.room == self.room;
            self.folk.iter().position(here)
        })
    }
}
