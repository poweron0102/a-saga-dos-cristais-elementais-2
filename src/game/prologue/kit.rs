//! O que a dupla tem: peças e cristais contados, os quatro projetos, as quatro
//! magias e o que já foi visto. É também o que fica salvo.
use super::rooms::Map;
use crate::game::{
    lang::t,
    rules::{
        Boons, Feat, Rigor,
        parts::{self, Family, Part, Plan},
        spell::{Circle, Form, Gem, Rune, Spell, circle, ring},
    },
    settings::{read, write},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const SAVE: &str = "save/prologo.ron";
const OLD: &str = "save/prologo.antigo.ron";
/// Número do mapa de hoje, que fica no save.
const MAP: u32 = 1;
/// O livro do prólogo tem um anel só: sete casas com a Mine no meio.
pub const RINGS: i8 = 1;
/// Os segredos, pelo nome que têm nos saves. Não aparece na tela.
pub const SECRETS: [&str; 7] = [
    "Canto das raízes",
    "Poço da pedreira",
    "Nicho rachado",
    "Beirada do passo",
    "Pedra bamba",
    "Ilhota",
    "Atrás da parede",
];
/// Os lugares que ficam para outro dia: o nome nos saves e o texto na tela.
pub const LATER: [(&str, &str); 2] = [
    ("Baú do outro lado", "fim.bau"),
    ("Porta de bobina", "fim.bobina"),
];

/// Um desenho do Tobias: um projeto pronto, que a Oficina monta se houver as peças.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Sketch {
    /// O do porão da oficina fechada: chifres na frente e dois rojões atrás.
    JetBull,
}

impl Sketch {
    pub const ALL: [Self; 1] = [Self::JetBull];
    pub fn name(self) -> &'static str {
        match self {
            Self::JetBull => t!("desenho.touro"),
        }
    }
    pub fn plan(self) -> Plan {
        match self {
            Self::JetBull => parts::jet_bull(),
        }
    }
}

/// O que se ganha para sempre, em níveis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Perk {
    Life,
    Mana,
    Force,
    Load,
}

impl Perk {
    pub fn name(self) -> &'static str {
        t!(match self {
            Self::Life => "melhoria.vida",
            Self::Mana => "melhoria.mana",
            Self::Force => "melhoria.dano",
            Self::Load => "melhoria.carga",
        })
    }
}

/// Uma coisa que se acha: peça de máquina, peça de magia, desenho ou melhoria.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Good {
    Part(Part),
    Rune(Rune),
    Sketch(Sketch),
    Perk(Perk),
}

/// Em que ponto uma missão da cidade está.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Step {
    #[default]
    New,
    Going,
    /// O pedido está feito. Falta contar a quem pediu.
    Back,
    Done,
}

/// O que a dupla já fez pela cidade.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Errands {
    /// A conversa na taverna já aconteceu, e a dupla anda por conta própria.
    pub settled: bool,
    /// A Faísca do Tico, o casaco da Varga e a sopa da Odete.
    pub spark: Step,
    pub coat: Step,
    pub soup: Step,
    /// Em quais das três casas a sopa já chegou.
    pub served: [bool; 3],
    /// A tela de "continua" já apareceu.
    pub closed: bool,
}

impl Errands {
    pub fn all(&self) -> bool {
        [self.spark, self.coat, self.soup] == [Step::Done; 3]
    }
    /// A oficina fechada abre com a missão do Tico.
    pub fn workshop(&self) -> bool {
        self.spark != Step::New
    }
}

impl Good {
    pub fn name(self) -> &'static str {
        match self {
            Self::Part(p) => p.name(),
            Self::Rune(r) => r.name(),
            Self::Sketch(s) => s.name(),
            Self::Perk(p) => p.name(),
        }
    }
    /// Formas, desenhos e melhorias são aprendidos e não acabam. Toda máquina nasce com uma
    /// Fornalha.
    pub fn endless(self) -> bool {
        matches!(
            self,
            Self::Rune(Rune::Form(_)) | Self::Part(Part::Furnace) | Self::Sketch(_) | Self::Perk(_)
        )
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Level {
    Easy,
    #[default]
    Normal,
    Hard,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Easy, Self::Normal, Self::Hard];
    pub fn name(self) -> &'static str {
        t!(match self {
            Self::Easy => "nivel.leve",
            Self::Normal => "nivel.normal",
            Self::Hard => "nivel.dificil",
        })
    }
    pub fn about(self) -> &'static str {
        t!(match self {
            Self::Easy => "nivel.leve.sobre",
            Self::Normal => "nivel.normal.sobre",
            Self::Hard => "nivel.dificil.sobre",
        })
    }
    /// Quanto tempo a mais se tem quando o relógio corre.
    pub fn calm(self) -> f32 {
        match self {
            Self::Easy => 1.6,
            Self::Normal => 1.,
            Self::Hard => 0.8,
        }
    }
    pub fn rigor(self) -> Rigor {
        match self {
            Self::Easy => Rigor::EASY,
            Self::Normal => Rigor::NORMAL,
            Self::Hard => Rigor::HARD,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kit {
    /// Área em que se recomeça.
    pub room: usize,
    /// De que mapa é este save. Zero é o de antes, com uma sala separada por área.
    pub map: u32,
    pub level: Level,
    pub stock: BTreeMap<Good, u32>,
    pub plans: [Plan; 4],
    pub circles: [Circle; 4],
    /// A Oficina e o Grimório já podem abrir.
    pub bench: bool,
    pub book: bool,
    pub secrets: BTreeSet<String>,
    /// Lugares vistos que ficam para outro dia.
    pub seen: BTreeSet<String>,
    pub said: BTreeSet<String>,
    /// Os Veios que a dupla já soltou: Fogo, Água, Terra e Ar.
    pub freed: [bool; 4],
    /// O que a dupla já fez pela cidade.
    pub errands: Errands,
    /// Os desafios do quadro que ela já cumpriu.
    pub feats: BTreeSet<Feat>,
    /// O melhor tempo em cada treino do pátio, em segundos.
    pub records: BTreeMap<String, f32>,
    pub seconds: f32,
    pub falls: u32,
    /// Quanto da placa da Caldeira se foi na fuga, de 0 a 1.
    pub dents: f32,
    /// Partida de teste, que não grava por cima da de quem joga.
    #[serde(skip)]
    pub trial: bool,
}

impl Kit {
    pub fn load() -> Option<Self> {
        let kit: Self = read(SAVE)?;
        Some(kit.moved())
    }
    /// Save do tempo das seis salas: vai para a mesma sala no mapa novo. O que se
    /// ganha em outro lugar agora vem pronto.
    fn moved(self) -> Self {
        use super::rooms::{CANAL, CHASE, GARAGE, GATE, HEART, SCRAPYARD};
        if self.map == MAP {
            let mut kit = self;
            // O Relicário já esteve dentro da Caldeira. Agora quem foge dela já o leva.
            let relic = Good::Part(Part::Reliquary);
            if kit.room >= CHASE && kit.has(relic) == 0 {
                kit.gain(relic, 1);
            }
            // A Onda já foi achada no canal. Agora a Mine começa com ela.
            kit.gain(Good::Rune(Rune::Form(Form::Wave)), 1);
            if !kit.book && kit.circles[1].is_empty() {
                kit.circles[1] = circle(&[((1, 0), "onda")]);
            }
            // A Oficina já teve quatro projetos. Fica o que serve para a fuga, ou o
            // primeiro que anda, e as peças dos outros voltam para o estoque.
            let keep = kit
                .built(&[Part::Driver, Part::Rider])
                .or_else(|| kit.plans.iter().position(Plan::ready));
            let bays = kit.bays();
            if let Some(i) = keep.filter(|i| *i >= bays) {
                kit.plans.swap(0, i);
            }
            kit.plans[bays..].fill_with(Plan::default);
            return kit;
        }
        let old = [GATE, SCRAPYARD, CANAL, GARAGE, CHASE, HEART];
        Self {
            seconds: self.seconds,
            falls: self.falls,
            secrets: self.secrets,
            seen: self.seen,
            ..Self::arriving(old.get(self.room).copied().unwrap_or(GATE), self.level)
        }
    }
    pub fn save(&self) {
        if self.trial {
            return;
        }
        write(SAVE, self);
    }
    /// Guarda à parte a partida que já chegou à cidade, antes de começar outra.
    pub fn shelve() {
        if let Some(kit) = Self::load().filter(|k| Map::of(k.room) == Map::City) {
            write(OLD, &kit);
        }
    }
    pub fn erase() {
        write(SAVE, &Option::<Kit>::None);
    }

    pub fn has(&self, g: Good) -> u32 {
        self.stock.get(&g).copied().unwrap_or(0)
    }
    pub fn gain(&mut self, g: Good, n: u32) {
        let have = self.stock.entry(g).or_default();
        let known = matches!(g, Good::Rune(Rune::Form(_)) | Good::Sketch(_));
        *have = if known { 1 } else { *have + n };
    }
    /// O que as melhorias ganhas valem nas regras.
    pub fn boons(&self) -> Boons {
        let level = |p| self.has(Good::Perk(p));
        Boons {
            life: level(Perk::Life),
            mana: level(Perk::Mana),
            force: level(Perk::Force),
            load: level(Perk::Load),
        }
    }
    /// Quantos projetos a Oficina tem: um por Fornalha. O prólogo só dá uma.
    pub fn bays(&self) -> usize {
        (self.has(Good::Part(Part::Furnace)) as usize).clamp(1, self.plans.len())
    }
    /// Quantas estão em uso, somando os quatro projetos ou as quatro magias.
    fn used(&self, g: Good) -> u32 {
        match g {
            Good::Part(p) => self.plans.iter().map(|q| q.count(p)).sum(),
            Good::Rune(r) => self
                .circles
                .iter()
                .flat_map(|c| c.iter())
                .filter(|(k, x)| **x == r && ring(**k) <= RINGS)
                .count() as u32,
            Good::Sketch(_) | Good::Perk(_) => 0,
        }
    }
    /// Projetos e magias só usam o que existe?
    pub fn sound(&self) -> bool {
        let parts = self.plans.iter().flat_map(|p| p.0.iter());
        let runes = self.circles.iter().flat_map(|c| c.values());
        parts
            .map(|(_, p)| Good::Part(p.part))
            .chain(runes.map(|r| Good::Rune(*r)))
            .all(|g| {
                g == Good::Part(Part::Furnace)
                    || g.endless() && self.has(g) > 0
                    || self.used(g) <= self.has(g)
            })
    }
    /// Quantas sobram. A conta é uma só para tudo.
    pub fn left(&self, g: Good) -> u32 {
        if g.endless() {
            return self.has(g) * 9;
        }
        self.has(g).saturating_sub(self.used(g))
    }
    pub fn parts(&self) -> Vec<Part> {
        Part::ALL
            .into_iter()
            .filter(|p| *p != Part::Furnace && self.has(Good::Part(*p)) > 0)
            .collect()
    }
    pub fn families(&self) -> Vec<(Family, Vec<Part>)> {
        let known = self.parts();
        Family::SHOWN
            .into_iter()
            .map(|f| {
                let own = known.iter().copied().filter(|p| p.sheet().family == f);
                (f, own.collect::<Vec<_>>())
            })
            .filter(|(_, own)| !own.is_empty())
            .collect()
    }
    pub fn sketches(&self) -> Vec<Sketch> {
        let all = Sketch::ALL.into_iter();
        all.filter(|s| self.has(Good::Sketch(*s)) > 0).collect()
    }
    /// O que falta para montar este desenho na vaga `slot`, desmontando o que há nela.
    pub fn missing(&self, sketch: Sketch, slot: usize) -> Vec<(Part, u32)> {
        let plan = sketch.plan();
        let now = &self.plans[slot];
        let mut out = vec![];
        for p in Part::ALL.into_iter().filter(|p| *p != Part::Furnace) {
            let have = self.left(Good::Part(p)) + now.count(p);
            let need = plan.count(p);
            if need > have {
                out.push((p, need - have));
            }
        }
        out
    }
    pub fn runes(&self) -> Vec<Rune> {
        Rune::ALL
            .into_iter()
            .filter(|r| self.has(Good::Rune(*r)) > 0)
            .collect()
    }
    /// Algum projeto tem todas estas peças?
    pub fn built(&self, parts: &[Part]) -> Option<usize> {
        self.plans
            .iter()
            .position(|p| parts.iter().all(|x| p.count(*x) > 0))
    }
    pub fn spells(&self) -> [std::sync::Arc<Spell>; 4] {
        std::array::from_fn(|i| std::sync::Arc::new(Spell::read(&self.circles[i])))
    }

    /// O que a dupla teria ao chegar na área `n`, para começar dali.
    pub fn arriving(n: usize, level: Level) -> Self {
        use super::rooms::{CANAL, CHASE, GALE, GARAGE, GATE, SCRAPYARD};
        use crate::game::rules::parts::{duo_cart, saw_cart};
        use Good::{Part as P, Rune as R};
        let mut kit = Self {
            level,
            room: n,
            map: MAP,
            ..Self::default()
        };
        let form = |f| R(Rune::Form(f));
        let gem = |g| R(Rune::Gem(g));
        for i in 0..=n {
            match i {
                GATE => {
                    kit.gain(form(Form::Dart), 1);
                    kit.gain(gem(Gem::Fire), 1);
                    kit.circles[0] = circle(&[((1, 0), "dardo"), ((0, 1), "fogo")]);
                    kit.gain(form(Form::Wave), 1);
                    kit.circles[1] = circle(&[((1, 0), "onda")]);
                }
                SCRAPYARD => {
                    kit.gain(gem(Gem::Earth), 1);
                    kit.circles[3] = std::mem::take(&mut kit.circles[1]);
                    kit.circles[1] = circle(&[((1, 0), "dardo"), ((0, 1), "terra")]);
                    kit.book = true;
                }
                GALE => {
                    for (g, n) in [
                        (Part::Furnace, 1),
                        (Part::Block, 1),
                        (Part::Wheel, 4),
                        (Part::Saw, 1),
                    ] {
                        kit.gain(P(g), n);
                    }
                    kit.plans[0] = saw_cart();
                    kit.bench = true;
                }
                CANAL => {
                    kit.gain(gem(Gem::Air), 1);
                    kit.gain(form(Form::Breath), 1);
                    kit.circles[2] = circle(&[((1, 0), "sopro"), ((0, 1), "ar")]);
                }
                GARAGE => {
                    kit.gain(gem(Gem::Water), 1);
                    kit.gain(P(Part::Block), 1);
                    kit.circles[2] =
                        circle(&[((1, 0), "sopro"), ((0, 1), "agua"), ((1, -1), "ar")]);
                }
                CHASE => {
                    // Um bloco vem do baú daqui. Os que faltam são dos segredos.
                    kit.gain(P(Part::Block), 1);
                    kit.gain(P(Part::Driver), 1);
                    kit.gain(P(Part::Rider), 1);
                    kit.gain(P(Part::Reliquary), 1);
                    kit.plans[0] = duo_cart();
                }
                _ => {}
            }
        }
        kit
    }
}

/// Todas as peças de magia que existem no livro, para a paleta separar por tipo.
pub fn shelf(r: Rune) -> (&'static str, usize) {
    match r {
        Rune::Gem(_) => (t!("estante.cristais"), 0),
        Rune::Form(_) => (t!("estante.formas"), 1),
        Rune::Trigger(_) => (t!("estante.gatilhos"), 2),
        Rune::Glyph(_) => (t!("estante.glifos"), 3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conta_e_uma_so() {
        let mut kit = Kit::arriving(super::super::rooms::GARAGE, Level::Normal);
        let air = Good::Rune(Rune::Gem(Gem::Air));
        assert_eq!((kit.has(air), kit.left(air)), (1, 0), "o sopro já usa o Ar");
        kit.circles[2].clear();
        assert_eq!(kit.left(air), 1);
        let wheel = Good::Part(Part::Wheel);
        assert_eq!((kit.has(wheel), kit.left(wheel)), (4, 0));
    }

    #[test]
    fn projeto_com_peca_que_falta_nao_vale() {
        let mut kit = Kit::arriving(super::super::rooms::CHASE, Level::Normal);
        assert!(kit.sound());
        kit.stock.insert(Good::Part(Part::Wheel), 3);
        assert!(!kit.sound());
    }

    /// O desenho diz o que falta, conta o que a vaga já usa e cabe no limite do fim do jogo.
    #[test]
    fn desenho_monta_so_com_o_que_ha() {
        use crate::game::rules::parts::Limits;
        for s in Sketch::ALL {
            assert!(s.plan().ready() && s.plan().charge() <= Limits::FULL.project);
        }
        let mut kit = Kit::arriving(super::super::rooms::CHASE, Level::Normal);
        assert!(kit.sketches().is_empty());
        kit.gain(Good::Sketch(Sketch::JetBull), 1);
        kit.gain(Good::Sketch(Sketch::JetBull), 1);
        assert_eq!(
            kit.sketches(),
            [Sketch::JetBull],
            "o mesmo papel não se repete"
        );
        let lack = kit.missing(Sketch::JetBull, 0);
        assert!(lack.iter().any(|m| m.0 == Part::Rocket));
        // As rodas do carro que está na vaga servem para ele.
        assert!(lack.iter().all(|m| m.0 != Part::Wheel));
        for (part, n) in lack {
            kit.gain(Good::Part(part), n);
        }
        assert!(kit.missing(Sketch::JetBull, 0).is_empty());
        kit.plans[0] = Sketch::JetBull.plan();
        assert!(kit.sound());
        let text = ron::to_string(&kit).unwrap();
        assert_eq!(ron::from_str::<Kit>(&text).unwrap(), kit);
    }

    #[test]
    fn save_vai_e_volta() {
        let kit = Kit::arriving(super::super::rooms::HEART, Level::Hard);
        let text = ron::to_string(&kit).unwrap();
        assert_eq!(ron::from_str::<Kit>(&text).unwrap(), kit);
        assert_eq!(kit.clone().moved(), kit);
        // Quem já tinha passado da garagem quando o Relicário mudou de lugar o recebe.
        let relic = Good::Part(Part::Reliquary);
        let mut old = kit.clone();
        old.stock.remove(&relic);
        assert_eq!(old.moved().has(relic), 1);
        assert!(kit.built(&[Part::Driver, Part::Rider]).is_some());
    }

    #[test]
    fn cada_fornalha_da_um_projeto() {
        let mut kit = Kit::arriving(super::super::rooms::CHASE, Level::Normal);
        let cart = kit.plans[0].clone();
        assert_eq!(kit.bays(), 1);
        // Save do tempo dos quatro projetos: o carro da fuga estava no terceiro.
        kit.plans.swap(0, 2);
        let old = kit.clone().moved();
        assert!(old.plans[0] == cart && old.plans[1..].iter().all(|p| !p.ready()));
        kit.gain(Good::Part(Part::Furnace), 1);
        assert_eq!(kit.bays(), 2);
    }

    #[test]
    fn save_das_seis_salas_ainda_abre() {
        let old = "(room: 3, level: Hard, seconds: 90.0, falls: 2, secrets: [\"Ilhota\"])";
        let kit = ron::from_str::<Kit>(old).unwrap().moved();
        assert_eq!(kit.room, super::super::rooms::GARAGE);
        assert_eq!((kit.level, kit.falls), (Level::Hard, 2));
        assert!(kit.sound() && kit.secrets.contains("Ilhota"));
    }
}
