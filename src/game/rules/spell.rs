//! O círculo de magia da Mine: casas de seis lados e uma regra só, **o que
//! encosta, liga**. Porte de `prototipos/magia/src/magia.js`.
use crate::game::lang::t;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::Arc};

/// Casa do círculo em coordenadas axiais. `(0, 0)` é a Mine.
pub type Hex = (i8, i8);
pub const FOCUS: Hex = (0, 0);
/// Mana máxima de uma magia.
pub const LIMIT: u32 = 60;
const SIDES: [Hex; 6] = [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)];

pub fn around(k: Hex) -> [Hex; 6] {
    SIDES.map(|(a, b)| (k.0 + a, k.1 + b))
}

pub fn ring(k: Hex) -> i8 {
    k.0.abs().max(k.1.abs()).max((k.0 + k.1).abs())
}

/// Todas as casas de um círculo com `radius` anéis.
pub fn hexes(radius: i8) -> Vec<Hex> {
    (-radius..=radius)
        .flat_map(|r| (-radius..=radius).map(move |q| (q, r)))
        .filter(|&k| ring(k) <= radius)
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Gem {
    Fire,
    Water,
    Earth,
    Air,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Form {
    Dart,
    Breath,
    Wave,
    Wall,
    Seal,
    Orbit,
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Trigger {
    Touch,
    End,
    Pulse,
}

impl Trigger {
    pub const ALL: [Self; 3] = [Self::Touch, Self::End, Self::Pulse];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Glyph {
    Enlarge,
    Split,
    Ricochet,
    Pierce,
    Swift,
    Echo,
    Trail,
    Guide,
}

impl Glyph {
    pub const ALL: [Self; 8] = [
        Self::Enlarge,
        Self::Split,
        Self::Ricochet,
        Self::Pierce,
        Self::Swift,
        Self::Echo,
        Self::Trail,
        Self::Guide,
    ];
}

/// Uma peça do círculo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Rune {
    Gem(Gem),
    Form(Form),
    Trigger(Trigger),
    Glyph(Glyph),
}

/// O que a magia faz com quem ela toca. Dois cristais diferentes se fundem.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Effect {
    Arcane,
    Fire,
    Water,
    Earth,
    Air,
    Steam,
    Magma,
    Blast,
    Ice,
    Roots,
    Shards,
}

impl Rune {
    pub const ALL: [Self; 22] = [
        Self::Gem(Gem::Fire),
        Self::Gem(Gem::Water),
        Self::Gem(Gem::Earth),
        Self::Gem(Gem::Air),
        Self::Form(Form::Dart),
        Self::Form(Form::Breath),
        Self::Form(Form::Wave),
        Self::Form(Form::Wall),
        Self::Form(Form::Seal),
        Self::Form(Form::Orbit),
        Self::Form(Form::Link),
        Self::Trigger(Trigger::Touch),
        Self::Trigger(Trigger::End),
        Self::Trigger(Trigger::Pulse),
        Self::Glyph(Glyph::Enlarge),
        Self::Glyph(Glyph::Split),
        Self::Glyph(Glyph::Ricochet),
        Self::Glyph(Glyph::Pierce),
        Self::Glyph(Glyph::Swift),
        Self::Glyph(Glyph::Echo),
        Self::Glyph(Glyph::Trail),
        Self::Glyph(Glyph::Guide),
    ];

    /// Nome curto, o mesmo dos protótipos, dos arquivos de imagem e da tabela de textos.
    pub fn id(self) -> &'static str {
        match self {
            Self::Gem(g) => g.effect().id(),
            Self::Form(f) => f.id(),
            Self::Trigger(Trigger::Touch) => "tocar",
            Self::Trigger(Trigger::End) => "acabar",
            Self::Trigger(Trigger::Pulse) => "pulso",
            Self::Glyph(Glyph::Enlarge) => "ampliar",
            Self::Glyph(Glyph::Split) => "dividir",
            Self::Glyph(Glyph::Ricochet) => "ricochete",
            Self::Glyph(Glyph::Pierce) => "atravessar",
            Self::Glyph(Glyph::Swift) => "acelerar",
            Self::Glyph(Glyph::Echo) => "eco",
            Self::Glyph(Glyph::Trail) => "rastro",
            Self::Glyph(Glyph::Guide) => "guiar",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|r| r.id() == id)
    }

    /// Onde ela está na tabela de textos.
    fn key(self) -> String {
        let topic = match self {
            Self::Gem(_) => "efeito",
            Self::Form(_) => "forma",
            Self::Trigger(_) => "gatilho",
            Self::Glyph(_) => "glifo",
        };
        format!("{topic}.{}", self.id())
    }

    pub fn name(self) -> &'static str {
        t!(&self.key())
    }

    pub fn mana(self) -> u32 {
        match self {
            Self::Gem(_) => 3,
            Self::Form(Form::Dart) => 6,
            Self::Form(Form::Breath) => 8,
            Self::Form(Form::Wave) => 10,
            Self::Form(Form::Wall) => 12,
            Self::Form(Form::Seal | Form::Link) => 7,
            Self::Form(Form::Orbit) => 11,
            Self::Trigger(Trigger::Pulse) => 6,
            Self::Trigger(_) => 2,
            Self::Glyph(Glyph::Split | Glyph::Echo) => 6,
            Self::Glyph(Glyph::Enlarge | Glyph::Pierce | Glyph::Trail) => 4,
            Self::Glyph(_) => 3,
        }
    }

    pub fn about(self) -> &'static str {
        match self {
            Self::Gem(_) => t!("cristal.sobre"),
            _ => t!(&format!("{}.sobre", self.key())),
        }
    }
}

impl Gem {
    pub fn effect(self) -> Effect {
        match self {
            Self::Fire => Effect::Fire,
            Self::Water => Effect::Water,
            Self::Earth => Effect::Earth,
            Self::Air => Effect::Air,
        }
    }
}

impl Form {
    pub fn id(self) -> &'static str {
        match self {
            Self::Dart => "dardo",
            Self::Breath => "sopro",
            Self::Wave => "onda",
            Self::Wall => "muro",
            Self::Seal => "selo",
            Self::Orbit => "orbita",
            Self::Link => "elo",
        }
    }

    pub fn name(self) -> &'static str {
        Rune::Form(self).name()
    }
    /// O nome da magia que não tem cristal nenhum.
    pub fn bare(self) -> &'static str {
        t!(&format!("forma.{}.arcana", self.id()))
    }
}

impl Effect {
    pub const ALL: [Self; 11] = [
        Self::Arcane,
        Self::Fire,
        Self::Water,
        Self::Earth,
        Self::Air,
        Self::Steam,
        Self::Magma,
        Self::Blast,
        Self::Ice,
        Self::Roots,
        Self::Shards,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::Arcane => "arcano",
            Self::Fire => "fogo",
            Self::Water => "agua",
            Self::Earth => "terra",
            Self::Air => "ar",
            Self::Steam => "vapor",
            Self::Magma => "magma",
            Self::Blast => "explosao",
            Self::Ice => "gelo",
            Self::Roots => "raizes",
            Self::Shards => "estilhacos",
        }
    }

    pub fn name(self) -> &'static str {
        t!(&format!("efeito.{}", self.id()))
    }

    pub fn color(self) -> u32 {
        match self {
            Self::Arcane => 0xe9b8ff,
            Self::Fire => 0xff5626,
            Self::Water => 0x369fff,
            Self::Earth => 0x8ce440,
            Self::Air => 0xf1fffa,
            Self::Steam => 0xbecfff,
            Self::Magma => 0xff3215,
            Self::Blast => 0xffb32f,
            Self::Ice => 0x51ffff,
            Self::Roots => 0x3cab57,
            Self::Shards => 0xcb92ff,
        }
    }

    /// Dano que a magia causa antes da força da forma.
    pub fn damage(self) -> f32 {
        match self {
            Self::Arcane | Self::Roots => 7.,
            Self::Fire => 12.,
            Self::Water | Self::Steam => 6.,
            Self::Earth => 16.,
            Self::Air => 5.,
            Self::Magma => 18.,
            Self::Blast => 22.,
            Self::Ice => 10.,
            Self::Shards => 17.,
        }
    }

    /// O que faz com um inimigo, numa palavra ou duas.
    pub fn deed(self) -> &'static str {
        t!(&format!("efeito.{}.feito", self.id()))
    }

    /// Acende o que queima e derrete gelo.
    pub fn hot(self) -> bool {
        matches!(self, Self::Fire | Self::Magma | Self::Blast)
    }

    pub fn cold(self) -> bool {
        matches!(self, Self::Water | Self::Ice)
    }
}

/// Dois elementos diferentes viram um terceiro. `gems` já vem sem repetição.
fn fuse(gems: &[Gem]) -> Effect {
    use Gem::*;
    match gems {
        [] => Effect::Arcane,
        [a] => a.effect(),
        [Fire, Water] => Effect::Steam,
        [Fire, Earth] => Effect::Magma,
        [Fire, Air] => Effect::Blast,
        [Water, Air] => Effect::Ice,
        [Water, Earth] => Effect::Roots,
        [Earth, Air] => Effect::Shards,
        _ => Effect::Arcane,
    }
}

/// O que um glifo muda numa forma. `None` quando não muda nada.
pub fn glyph_on(glyph: Glyph, form: Form) -> Option<&'static str> {
    use Form::*;
    use Glyph::*;
    let works = match glyph {
        Enlarge => true,
        Split => form != Link,
        Ricochet => matches!(form, Dart | Seal),
        Pierce => matches!(form, Dart | Breath | Orbit),
        Swift => form != Wave,
        Echo => true,
        Trail => matches!(form, Dart | Wave | Orbit | Link),
        Guide => form == Dart,
    };
    works.then(|| t!(&format!("{}.{}", Rune::Glyph(glyph).key(), form.id())))
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Glyphs(u8);

impl Glyphs {
    pub fn has(self, g: Glyph) -> bool {
        self.0 & (1 << g as u8) != 0
    }
    pub fn add(&mut self, g: Glyph) {
        self.0 |= 1 << g as u8;
    }
    pub fn drop(mut self, g: Glyph) -> Self {
        self.0 &= !(1 << g as u8);
        self
    }
    pub fn iter(self) -> impl Iterator<Item = Glyph> {
        Glyph::ALL.into_iter().filter(move |g| self.has(*g))
    }
}

/// Quantos cristais de cada elemento alimentam a forma.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dose(pub [u8; 4]);

impl Dose {
    pub fn of(self, g: Gem) -> u8 {
        self.0[g as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub key: Hex,
    pub trigger: Trigger,
    pub child: Arc<Node>,
}

/// Uma forma ligada à Mine, com o que ela solta depois.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub key: Hex,
    pub form: Form,
    pub effect: Effect,
    pub level: u8,
    pub dose: Dose,
    pub glyphs: Glyphs,
    pub links: Vec<Link>,
}

impl Node {
    pub fn title(&self) -> String {
        if self.effect == Effect::Arcane {
            return self.form.bare().into();
        }
        let mut title = t!(
            "magia.nome",
            forma = self.form.name(),
            efeito = self.effect.name()
        );
        if self.level > 1 {
            title.push(' ');
            title.push_str(&"I".repeat(self.level as usize));
        }
        title
    }

    /// Solta alguma coisa quando `t` acontece?
    pub fn fires(&self, t: Trigger) -> bool {
        self.links.iter().any(|l| l.trigger == t)
    }
}

/// O que a leitura do círculo diz de cada forma, ligada ou não.
#[derive(Clone, Debug)]
pub struct Reading {
    pub node: Node,
    /// Distância da Mine em gatilhos. `None` está solta.
    pub order: Option<u8>,
    pub gems: Vec<Hex>,
    pub marks: Vec<Hex>,
    /// Glifos que encostam e não mudam nada.
    pub idle: Vec<Hex>,
    pub brawl: bool,
    links: Vec<(Hex, Trigger, Hex)>,
}

#[derive(Clone, Debug)]
pub struct Note {
    pub key: Hex,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct Spell {
    pub roots: Vec<Arc<Node>>,
    pub forms: BTreeMap<Hex, Reading>,
    pub problems: Vec<Note>,
    pub warnings: Vec<Note>,
    pub used: Vec<Hex>,
    pub mana: u32,
}

/// As peças de uma magia, casa por casa.
pub type Circle = BTreeMap<Hex, Rune>;

pub fn circle(pieces: &[(Hex, &str)]) -> Circle {
    pieces
        .iter()
        .filter_map(|(k, id)| Some((*k, Rune::from_id(id)?)))
        .collect()
}

impl Spell {
    pub fn valid(&self) -> bool {
        self.problems.is_empty()
    }

    pub fn first(&self) -> Option<&Arc<Node>> {
        self.roots.first()
    }

    pub fn name(&self) -> String {
        let Some(a) = self.roots.first() else {
            return t!("grimorio.vazia").into();
        };
        if self.roots.len() > 1 {
            let all: Vec<_> = self.roots.iter().map(|n| n.title()).collect();
            return all.join(" + ");
        }
        match a.links.first() {
            Some(l) => format!("{} › {}", a.title(), l.child.title()),
            None => a.title(),
        }
    }

    /// Só Elo: não serve para guardar num Relicário.
    pub fn only_links(&self) -> bool {
        self.roots.iter().all(|n| n.form == Form::Link)
    }

    /// O que ela ainda soltaria depois do primeiro acerto. Magia de uma forma só acaba ali.
    pub fn after(&self) -> Option<Self> {
        let links = self.roots.iter().flat_map(|n| &n.links);
        let roots: Vec<_> = links.map(|l| l.child.clone()).collect();
        (!roots.is_empty()).then(|| Self {
            roots,
            mana: self.mana,
            ..Self::default()
        })
    }

    /// Lê o círculo.
    pub fn read(circle: &Circle) -> Self {
        let mut out = Self::default();
        let note = |key, text: String| Note { key, text };
        for (&key, &rune) in circle {
            let Rune::Form(form) = rune else {
                continue;
            };
            let (mut gems, mut marks, mut idle) = (vec![], vec![], vec![]);
            let (mut kinds, mut dose, mut glyphs) = (vec![], Dose::default(), Glyphs::default());
            for v in around(key) {
                match circle.get(&v) {
                    Some(Rune::Gem(g)) => {
                        gems.push(v);
                        kinds.push(*g);
                        dose.0[*g as usize] += 1;
                    }
                    Some(Rune::Glyph(g)) if glyph_on(*g, form).is_some() => {
                        marks.push(v);
                        glyphs.add(*g);
                    }
                    Some(Rune::Glyph(_)) => idle.push(v),
                    _ => {}
                }
            }
            kinds.sort();
            kinds.dedup();
            let brawl = kinds.len() > 2;
            if brawl {
                out.problems
                    .push(note(key, t!("circulo.briga", forma = form.name())));
            }
            let level = (gems.len() + 1).saturating_sub(kinds.len()).clamp(1, 3) as u8;
            out.forms.insert(
                key,
                Reading {
                    node: Node {
                        key,
                        form,
                        effect: if brawl { Effect::Arcane } else { fuse(&kinds) },
                        level,
                        dose,
                        glyphs,
                        links: vec![],
                    },
                    order: None,
                    gems,
                    marks,
                    idle,
                    brawl,
                    links: vec![],
                },
            );
        }
        // Da Mine para fora, um gatilho por vez.
        let roots: Vec<Hex> = around(FOCUS)
            .into_iter()
            .filter(|k| out.forms.contains_key(k))
            .collect();
        for k in &roots {
            out.forms.get_mut(k).unwrap().order = Some(0);
        }
        let mut used = vec![];
        let (mut front, mut n) = (roots.clone(), 0u8);
        while !front.is_empty() {
            let mut next = vec![];
            for &k in &front {
                for g in around(k) {
                    let Some(Rune::Trigger(t)) = circle.get(&g) else {
                        continue;
                    };
                    for f in around(g) {
                        if f == k {
                            continue;
                        }
                        let Some(target) = out.forms.get_mut(&f) else {
                            continue;
                        };
                        match target.order {
                            None => {
                                target.order = Some(n + 1);
                                next.push(f);
                            }
                            Some(o) if o == n + 1 => {}
                            _ => continue,
                        }
                        out.forms.get_mut(&k).unwrap().links.push((g, *t, f));
                        used.push(g);
                    }
                }
            }
            front = next;
            n += 1;
        }
        for (k, f) in &out.forms {
            if f.order.is_some() {
                used.push(*k);
                used.extend(&f.gems);
                used.extend(&f.marks);
            }
        }
        used.sort();
        used.dedup();
        if circle.is_empty() {
            out.problems.push(note(FOCUS, t!("circulo.comece").into()));
        } else if roots.is_empty() {
            out.problems
                .push(note(FOCUS, t!("circulo.sem_mine").into()));
        }
        for (k, f) in &out.forms {
            if f.order.is_none() && !roots.is_empty() {
                out.warnings
                    .push(note(*k, t!("circulo.solta", forma = f.node.form.name())));
            }
        }
        for (k, r) in circle {
            if used.contains(k) || matches!(r, Rune::Form(_)) {
                continue;
            }
            let near = around(*k).into_iter().find_map(|v| out.forms.get(&v));
            let text = match (r, near) {
                (Rune::Glyph(_), Some(f)) => {
                    let form = f.node.form.name();
                    t!("circulo.nao_muda", runa = r.name(), forma = form)
                }
                (Rune::Trigger(_), Some(f)) if f.order.is_some() => {
                    t!("circulo.gatilho_vazio", gatilho = r.name())
                }
                (_, None) => t!("circulo.longe", runa = r.name()),
                _ => continue,
            };
            out.warnings.push(note(*k, text));
        }
        out.mana = used.iter().map(|k| circle[k].mana()).sum();
        if out.mana > LIMIT {
            out.problems.push(note(
                FOCUS,
                t!("circulo.limite", mana = out.mana, limite = LIMIT),
            ));
        }
        out.used = used;
        out.roots = roots.iter().map(|k| out.tree(*k)).collect();
        out
    }

    fn tree(&self, k: Hex) -> Arc<Node> {
        let f = &self.forms[&k];
        let mut node = f.node.clone();
        node.links = f
            .links
            .iter()
            .map(|&(key, trigger, child)| Link {
                key,
                trigger,
                child: self.tree(child),
            })
            .collect();
        Arc::new(node)
    }
}

/// O que o gatilho `t` solta depois de `form`. Sem `next`, ele ainda espera uma forma.
pub fn when(t: Trigger, form: Form, next: Option<&str>) -> String {
    let (id, form) = (Rune::Trigger(t).id(), form.name());
    match next {
        Some(next) => t!(&format!("previa.solta.{id}"), forma = form, magia = next),
        None => t!(&format!("previa.espera.{id}"), forma = form),
    }
}

/// O tom do aviso na faixa do Grimório.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Good,
    Idle,
    Bad,
}

/// O que muda se `rune` entrar em `key`, numa frase.
pub fn foresee(circle: &Circle, key: Hex, rune: Rune) -> (Tone, String) {
    let before = Spell::read(circle);
    let mut next = circle.clone();
    next.insert(key, rune);
    let after = Spell::read(&next);
    let fresh = after
        .problems
        .iter()
        .find(|p| !before.problems.iter().any(|q| q.text == p.text));
    if let Some(p) = fresh
        && !circle.is_empty()
    {
        return (Tone::Bad, p.text.clone());
    }
    let parent = |child: Hex| {
        after.forms.values().find_map(|f| {
            let (_, t, _) = f.links.iter().find(|l| l.2 == child)?;
            Some((f, *t))
        })
    };
    match rune {
        Rune::Form(form) => {
            let f = &after.forms[&key];
            match (f.order, parent(key)) {
                (Some(0), _) => (Tone::Good, t!("previa.encosta", magia = f.node.title())),
                (Some(_), Some((p, t))) => {
                    (Tone::Good, when(t, p.node.form, Some(&f.node.title())))
                }
                _ => (
                    Tone::Idle,
                    t!("previa.precisa_gatilho", forma = form.name()),
                ),
            }
        }
        Rune::Gem(_) => {
            let lines: Vec<String> = after
                .forms
                .iter()
                .filter(|(_, f)| f.gems.contains(&key))
                .map(|(k, f)| match before.forms.get(k) {
                    Some(old) => t!(
                        "previa.vira",
                        antes = old.node.title(),
                        depois = f.node.title()
                    ),
                    None => f.node.title(),
                })
                .collect();
            if lines.is_empty() {
                (Tone::Idle, t!("previa.sem_cristal").into())
            } else {
                (Tone::Good, format!("{}.", lines.join(". ")))
            }
        }
        Rune::Glyph(g) => {
            let lines: Vec<String> = after
                .forms
                .values()
                .filter(|f| f.marks.contains(&key))
                .filter_map(|f| {
                    let change = glyph_on(g, f.node.form)?;
                    Some(t!(
                        "previa.muda",
                        forma = f.node.form.name(),
                        mudanca = change
                    ))
                })
                .collect();
            if !lines.is_empty() {
                return (Tone::Good, format!("{}.", lines.join(". ")));
            }
            let idle = after.forms.values().find(|f| f.idle.contains(&key));
            let text = match idle {
                Some(f) => {
                    let form = f.node.form.name();
                    t!("circulo.nao_muda", runa = rune.name(), forma = form)
                }
                None => t!("previa.sem_glifo").into(),
            };
            (Tone::Idle, text)
        }
        Rune::Trigger(t) => {
            let found = after
                .forms
                .values()
                .find(|f| f.links.iter().any(|l| l.0 == key));
            if let Some(f) = found {
                let to: Vec<_> = f
                    .links
                    .iter()
                    .filter(|l| l.0 == key)
                    .map(|l| after.forms[&l.2].node.title())
                    .collect();
                return (
                    Tone::Good,
                    t!(
                        "previa.liga",
                        forma = f.node.form.name(),
                        magias = to.join(t!("previa.e"))
                    ),
                );
            }
            let near = around(key)
                .into_iter()
                .filter_map(|v| after.forms.get(&v))
                .find(|f| f.order.is_some());
            match near {
                Some(f) => (Tone::Good, when(t, f.node.form, None)),
                None => (Tone::Idle, t!("previa.sem_gatilho").into()),
            }
        }
    }
}
