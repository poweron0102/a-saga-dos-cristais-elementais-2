//! O que a dupla tem: peças e cristais contados, os quatro projetos, as quatro
//! magias e o que já foi visto. É também o que fica salvo.
use crate::game::{
    rules::{
        Rigor,
        parts::{Family, Part, Plan},
        spell::{Circle, Form, Gem, Rune, Spell, circle, ring},
    },
    settings::{read, write},
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const SAVE: &str = "save/prologo.ron";
/// O livro do prólogo tem um anel só: sete casas com a Mine no meio.
pub const RINGS: i8 = 1;
pub const SECRETS: [&str; 4] = [
    "Canto das raízes",
    "Nicho rachado",
    "Ilhota",
    "Atrás da parede",
];

/// Uma coisa que se acha: peça de máquina ou peça de magia.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Good {
    Part(Part),
    Rune(Rune),
}

impl Good {
    pub fn name(self) -> &'static str {
        match self {
            Self::Part(p) => p.sheet().name,
            Self::Rune(r) => r.name(),
        }
    }
    /// Formas são aprendidas e não acabam. Toda máquina nasce com uma Fornalha.
    pub fn endless(self) -> bool {
        matches!(self, Self::Rune(Rune::Form(_)) | Self::Part(Part::Furnace))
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
        match self {
            Self::Easy => "Leve",
            Self::Normal => "Normal",
            Self::Hard => "Difícil",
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
    pub room: usize,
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
    pub seconds: f32,
    pub falls: u32,
}

impl Kit {
    pub fn load() -> Option<Self> {
        read(SAVE)
    }
    pub fn save(&self) {
        // O robô de teste não mexe no save de quem joga.
        if cfg!(test) {
            return;
        }
        write(SAVE, self);
    }
    pub fn erase() {
        write(SAVE, &Option::<Kit>::None);
    }

    pub fn has(&self, g: Good) -> u32 {
        self.stock.get(&g).copied().unwrap_or(0)
    }
    pub fn gain(&mut self, g: Good, n: u32) {
        let have = self.stock.entry(g).or_default();
        *have = if g.endless() { 1 } else { *have + n };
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
    pub fn families(&self) -> Vec<(Family, &'static str, Vec<Part>)> {
        let known = self.parts();
        Family::SHOWN
            .into_iter()
            .map(|(f, name)| {
                let own = known.iter().copied().filter(|p| p.sheet().family == f);
                (f, name, own.collect::<Vec<_>>())
            })
            .filter(|(_, _, own)| !own.is_empty())
            .collect()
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

    /// O que a dupla teria ao chegar na sala `n`, para começar dali.
    pub fn arriving(n: usize, level: Level) -> Self {
        use crate::game::rules::parts::{duo_cart, saw_cart};
        use Good::{Part as P, Rune as R};
        let mut kit = Self {
            level,
            room: n,
            ..Self::default()
        };
        let form = |f| R(Rune::Form(f));
        let gem = |g| R(Rune::Gem(g));
        for i in 0..=n {
            match i {
                0 => {
                    kit.gain(form(Form::Dart), 1);
                    kit.gain(gem(Gem::Fire), 1);
                    kit.circles[0] = circle(&[((1, 0), "dardo"), ((0, 1), "fogo")]);
                }
                2 => {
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
                3 => {
                    for g in [Gem::Water, Gem::Earth, Gem::Air] {
                        kit.gain(gem(g), 1);
                    }
                    kit.gain(form(Form::Breath), 1);
                    kit.gain(form(Form::Wave), 1);
                    kit.circles[1] =
                        circle(&[((1, 0), "sopro"), ((0, 1), "agua"), ((1, -1), "ar")]);
                    kit.book = true;
                }
                4 => {
                    // O segundo bloco vem do baú, e o terceiro do segredo.
                    kit.gain(P(Part::Block), 1);
                    kit.gain(P(Part::Driver), 1);
                    kit.gain(P(Part::Rider), 1);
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
        Rune::Gem(_) => ("Cristais", 0),
        Rune::Form(_) => ("Formas", 1),
        Rune::Trigger(_) => ("Gatilhos", 2),
        Rune::Glyph(_) => ("Glifos", 3),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_conta_e_uma_so() {
        let mut kit = Kit::arriving(3, Level::Normal);
        let air = Good::Rune(Rune::Gem(Gem::Air));
        assert_eq!((kit.has(air), kit.left(air)), (1, 0), "o sopro já usa o Ar");
        kit.circles[1].clear();
        assert_eq!(kit.left(air), 1);
        let wheel = Good::Part(Part::Wheel);
        assert_eq!((kit.has(wheel), kit.left(wheel)), (4, 0));
    }

    #[test]
    fn projeto_com_peca_que_falta_nao_vale() {
        let mut kit = Kit::arriving(4, Level::Normal);
        assert!(kit.sound());
        kit.stock.insert(Good::Part(Part::Wheel), 3);
        assert!(!kit.sound());
    }

    #[test]
    fn save_vai_e_volta() {
        let kit = Kit::arriving(5, Level::Hard);
        let text = ron::to_string(&kit).unwrap();
        assert_eq!(ron::from_str::<Kit>(&text).unwrap(), kit);
        assert!(kit.built(&[Part::Driver, Part::Rider]).is_some());
    }
}
