//! Progressão da campanha: setores, cristais, melhorias e gravação.
pub mod director;
pub mod script;
pub mod stages;
pub mod terrain;
pub mod village;

use super::{
    constructs::grid::BlockKind,
    magic::{Effect, Glyph, Rune},
    settings,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const VILLAGE: u8 = 5;
pub const REACTOR: u8 = 50;
pub const THRONE: u8 = 51;
const FILE: &str = "save/progresso.ron";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Sector {
    Fogo,
    Agua,
    Terra,
    Ar,
}

impl Sector {
    pub const ALL: [Self; 4] = [Self::Fogo, Self::Agua, Self::Terra, Self::Ar];

    pub fn of(room: u8) -> Option<Self> {
        match room {
            10..=13 => Some(Self::Fogo),
            20..=23 => Some(Self::Agua),
            30..=33 => Some(Self::Terra),
            40..=43 => Some(Self::Ar),
            _ => None,
        }
    }
    pub fn first(self) -> u8 {
        (self as u8 + 1) * 10
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Fogo => "Fornalha Abissal",
            Self::Agua => "Aquedutos Submersos",
            Self::Terra => "Catacumbas de Basalto",
            Self::Ar => "Torres do Ciclone",
        }
    }
    pub fn rune(self) -> Rune {
        Rune::ALL[self as usize]
    }
    pub fn color(self) -> u32 {
        match self {
            Self::Fogo => 0xff6a35,
            Self::Agua => 0x4aa8ff,
            Self::Terra => 0x8fd850,
            Self::Ar => 0xd9fff4,
        }
    }
    /// Peça e glifo entregues pelo chefe.
    pub fn reward(self) -> (BlockKind, Glyph) {
        match self {
            Self::Fogo => (BlockKind::Mortar, Glyph::Split),
            Self::Agua => (BlockKind::FieldShield, Glyph::Echo),
            Self::Terra => (BlockKind::ArcaneSteel, Glyph::Pierce),
            Self::Ar => (BlockKind::Coil, Glyph::Swift),
        }
    }
}

/// Fase seguinte ao atravessar o portal de saída.
pub fn next(room: u8) -> u8 {
    match room {
        1..=3 => room + 1,
        4 | 13 | 23 | 33 | 43 | THRONE => VILLAGE,
        _ => room + 1,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Upgrade {
    Vida,
    Dano,
    Mana,
    Carga,
}

impl Upgrade {
    pub const PRICES: [u32; 3] = [60, 120, 200];
    pub fn name(self) -> &'static str {
        match self {
            Self::Vida => "Vida",
            Self::Dano => "Dano",
            Self::Mana => "Mana",
            Self::Carga => "Carga",
        }
    }
    pub fn effect(self) -> &'static str {
        match self {
            Self::Vida => "+10% de vida para os dois",
            Self::Dano => "+10% em martelo, magias e torretas",
            Self::Mana => "+15 de mana e recarga mais rápida",
            Self::Carga => "+1 de Carga para manter mais peças em campo",
        }
    }
}

#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Progress {
    pub tutorial: bool,
    pub crystals: [bool; 4],
    pub cleared: Vec<u8>,
    pub fragments: u32,
    pub upgrades: [u8; 4],
    pub memories: Vec<u8>,
    /// Cenas e conversas já vistas.
    pub seen: Vec<String>,
    pub finished: bool,
    pub seconds: u32,
}

impl Progress {
    pub fn count(&self) -> usize {
        self.crystals.iter().filter(|c| **c).count()
    }
    pub fn level(&self, u: Upgrade) -> u8 {
        self.upgrades[u as usize]
    }
    pub fn price(&self, u: Upgrade) -> Option<u32> {
        // A primeira melhoria de Carga é o presente de boas-vindas.
        if u == Upgrade::Carga && self.level(u) == 0 {
            return Some(0);
        }
        Upgrade::PRICES.get(self.level(u) as usize).copied()
    }
    pub fn buy(&mut self, u: Upgrade) -> bool {
        match self.price(u) {
            Some(price) if price <= self.fragments => {
                self.fragments -= price;
                self.upgrades[u as usize] += 1;
                true
            }
            _ => false,
        }
    }
    pub fn health(&self) -> f32 {
        1. + 0.1 * f32::from(self.level(Upgrade::Vida))
    }
    pub fn power(&self) -> f32 {
        1. + 0.1 * f32::from(self.level(Upgrade::Dano))
    }
    pub fn mana(&self) -> (f32, f32) {
        let l = f32::from(self.level(Upgrade::Mana));
        (100. + 15. * l, 10. + 1.5 * l)
    }
    pub fn charge(&self) -> u32 {
        super::constructs::MAX_CHARGE
            + 2 * self.count() as u32
            + u32::from(self.level(Upgrade::Carga))
    }
    /// Inimigos crescem com os cristais obtidos, para a ordem dos setores ser livre.
    pub fn threat(&self, room: u8) -> (f32, f32) {
        if room < 10 {
            return (1., 1.);
        }
        if room >= REACTOR {
            return (1.4, 1.3);
        }
        let n = self.count().min(3) as f32;
        (1. + 0.1 * n, 1. + 0.08 * n)
    }
    pub fn pieces(&self) -> Vec<BlockKind> {
        let mut list = BlockKind::BASE.to_vec();
        list.extend(self.rewards().map(|r| r.0));
        list
    }
    pub fn glyphs(&self) -> Vec<Glyph> {
        let mut list = vec![Glyph::Ricochet, Glyph::Enlarge];
        list.extend(self.rewards().map(|r| r.1));
        list
    }
    fn rewards(&self) -> impl Iterator<Item = (BlockKind, Glyph)> + '_ {
        Sector::ALL
            .into_iter()
            .filter(|s| self.crystals[*s as usize])
            .map(Sector::reward)
    }
    pub fn witness(&mut self, key: &str) -> bool {
        let fresh = !self.saw(key);
        if fresh {
            self.seen.push(key.to_owned());
        }
        fresh
    }
    pub fn saw(&self, key: &str) -> bool {
        self.seen.iter().any(|s| s == key)
    }
    /// Fase liberada no portal: a primeira sempre, as outras em sequência.
    pub fn open(&self, room: u8) -> bool {
        match room {
            REACTOR => self.count() == 4,
            THRONE => self.cleared.contains(&REACTOR),
            _ => room.is_multiple_of(10) || self.cleared.contains(&(room - 1)),
        }
    }
    /// Registra a conclusão. Devolve os Fragmentos da primeira vez.
    pub fn complete(&mut self, room: u8) -> u32 {
        if room == 4 {
            self.tutorial = true;
        }
        if self.cleared.contains(&room) {
            return 0;
        }
        self.cleared.push(room);
        if room % 10 == 3
            && let Some(s) = Sector::of(room)
        {
            self.crystals[s as usize] = true;
        }
        if room == THRONE {
            self.finished = true;
        }
        let prize = match room {
            0..=9 => 0,
            REACTOR => 100,
            THRONE => 300,
            _ => [40, 50, 60, 90][(room % 10) as usize],
        };
        self.fragments += prize;
        prize
    }

    /// Guarda o jogo atual à parte antes de começar outro.
    pub fn shelve(&self) {
        if self.tutorial {
            settings::write("save/progresso.antigo.ron", self);
        }
    }
    pub fn load() -> Self {
        settings::read::<Self>(FILE)
            .map(Self::sane)
            .unwrap_or_default()
    }
    fn sane(mut self) -> Self {
        for u in &mut self.upgrades {
            *u = (*u).min(3);
        }
        self
    }
    pub fn save(&self) {
        settings::write(FILE, self);
    }
}

/// Runa que tem vantagem sobre `target`.
pub fn counter(target: Rune) -> Rune {
    match target {
        Rune::Fire => Rune::Water,
        Rune::Air => Rune::Fire,
        Rune::Earth => Rune::Air,
        Rune::Water => Rune::Earth,
    }
}

/// Multiplicador do ciclo Água > Fogo > Ar > Terra > Água.
pub fn affinity(effect: Effect, target: Rune) -> f32 {
    let runes = effect.runes();
    if runes.contains(&Some(counter(target))) {
        1.5
    } else if runes == [Some(target), None] {
        0.5
    } else {
        1.
    }
}

pub struct CampaignPlugin;
impl Plugin for CampaignPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Progress>().add_plugins((
            terrain::plugin,
            director::plugin,
            script::plugin,
            village::plugin,
        ));
    }
}

/// Gravação automática. Fica fora da simulação para os testes não tocarem no disco.
pub fn autosave(progress: Res<Progress>, mut last: Local<Option<Progress>>) {
    if !progress.is_changed() && last.is_some() {
        return;
    }
    // O relógio sozinho não justifica escrever no disco.
    let now = Progress {
        seconds: 0,
        ..progress.clone()
    };
    if last.as_ref().is_some_and(|l| *l != now) {
        progress.save();
    }
    *last = Some(now);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn economy_pays_for_almost_everything_before_the_finale() {
        let mut p = Progress::default();
        assert_eq!(p.price(Upgrade::Carga), Some(0));
        for s in Sector::ALL {
            assert!(p.open(s.first()) && !p.open(s.first() + 1));
            for k in 0..4 {
                assert!(p.complete(s.first() + k) > 0);
            }
            assert_eq!(p.complete(s.first()), 0);
        }
        assert!(p.open(REACTOR) && !p.open(THRONE));
        assert_eq!((p.fragments, p.count()), (960, 4));
        assert_eq!(p.pieces().len(), 9);
        assert!(p.buy(Upgrade::Vida) && p.buy(Upgrade::Vida) && p.buy(Upgrade::Vida));
        assert!(!p.buy(Upgrade::Vida));
        assert_eq!(p.charge(), 24);
        let copy: Progress = ron::from_str(&ron::to_string(&p).unwrap()).unwrap();
        assert_eq!(copy, p);
        assert_eq!(
            ron::from_str::<Progress>("()").unwrap(),
            Progress::default()
        );
    }

    #[test]
    fn affinity_follows_the_cycle_and_reactions_inherit_it() {
        assert_eq!(affinity(Effect::Water, Rune::Fire), 1.5);
        assert_eq!(affinity(Effect::Ice, Rune::Fire), 1.5);
        assert_eq!(affinity(Effect::Fire, Rune::Fire), 0.5);
        assert_eq!(affinity(Effect::Magma, Rune::Fire), 1.);
        assert_eq!(affinity(Effect::Roots, Rune::Water), 1.5);
        assert_eq!(affinity(Effect::Blast, Rune::Earth), 1.5);
    }
}
