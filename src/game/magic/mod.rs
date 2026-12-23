use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rune {
    Fire,
    Water,
    Earth,
    Air,
}

impl Rune {
    pub const ALL: [Self; 4] = [Self::Fire, Self::Water, Self::Earth, Self::Air];

    pub fn name(self) -> &'static str {
        resolve_element(self, None).name()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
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

impl Effect {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fire => "Fogo",
            Self::Water => "Água",
            Self::Earth => "Terra",
            Self::Air => "Ar",
            Self::Steam => "Vapor",
            Self::Magma => "Magma",
            Self::Blast => "Explosão",
            Self::Ice => "Gelo",
            Self::Roots => "Raízes",
            Self::Shards => "Estilhaços",
        }
    }

    /// Runas que compõem o efeito.
    pub fn runes(self) -> [Option<Rune>; 2] {
        use Rune::*;
        let (a, b) = match self {
            Self::Fire => (Fire, None),
            Self::Water => (Water, None),
            Self::Earth => (Earth, None),
            Self::Air => (Air, None),
            Self::Steam => (Fire, Some(Water)),
            Self::Magma => (Fire, Some(Earth)),
            Self::Blast => (Fire, Some(Air)),
            Self::Ice => (Water, Some(Air)),
            Self::Roots => (Water, Some(Earth)),
            Self::Shards => (Earth, Some(Air)),
        };
        [Some(a), b]
    }

    /// Frase curta do que o efeito faz ao acertar.
    pub fn verb(self) -> &'static str {
        match self {
            Self::Fire => "queima por 2,5 s",
            Self::Water => "empurra e esfria",
            Self::Earth => "prende por um instante",
            Self::Air => "empurra longe",
            Self::Steam => "cega e deixa uma nuvem quente",
            Self::Magma => "derrete armaduras e deixa uma poça",
            Self::Blast => "explode em área",
            Self::Ice => "congela por 1,8 s",
            Self::Roots => "imobiliza por 2 s",
            Self::Shards => "atravessa escudos e inimigos",
        }
    }

    pub fn cold(self) -> bool {
        matches!(self, Self::Water | Self::Ice)
    }
}

pub fn resolve_element(first: Rune, second: Option<Rune>) -> Effect {
    use Rune::*;
    match (first, second.unwrap_or(first)) {
        (Fire, Fire) => Effect::Fire,
        (Water, Water) => Effect::Water,
        (Earth, Earth) => Effect::Earth,
        (Air, Air) => Effect::Air,
        (Fire, Water) | (Water, Fire) => Effect::Steam,
        (Fire, Earth) | (Earth, Fire) => Effect::Magma,
        (Fire, Air) | (Air, Fire) => Effect::Blast,
        (Water, Air) | (Air, Water) => Effect::Ice,
        (Water, Earth) | (Earth, Water) => Effect::Roots,
        (Earth, Air) | (Air, Earth) => Effect::Shards,
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct RuneQueue(pub [Option<Rune>; 2]);

impl RuneQueue {
    pub fn push(&mut self, rune: Rune) {
        if self.0[0].is_none() || self.0[1].is_some() {
            self.0 = [Some(rune), None];
        } else {
            self.0[1] = Some(rune);
        }
    }

    pub fn effect(&self, favorite: Favorite) -> Effect {
        match self.0[0] {
            Some(first) => resolve_element(first, self.0[1]),
            None => favorite.effect(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastForm {
    Projectile,
    Area,
    Infusion,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Glyph {
    Ricochet,
    Enlarge,
    Split,
    Echo,
    Pierce,
    Swift,
}

impl Glyph {
    pub const ALL: [Self; 6] = [
        Self::Ricochet,
        Self::Enlarge,
        Self::Split,
        Self::Echo,
        Self::Pierce,
        Self::Swift,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Ricochet => "Ricochete",
            Self::Enlarge => "Ampliar",
            Self::Split => "Dividir",
            Self::Echo => "Eco",
            Self::Pierce => "Atravessar",
            Self::Swift => "Acelerar",
        }
    }
}

/// O que a forma faz com o glifo equipado, em uma frase.
pub fn describe(form: usize, glyph: Option<Glyph>) -> &'static str {
    use Glyph::*;
    let list = match glyph {
        None => [
            "Um disparo rápido na direção da mira.",
            "Uma onda ao redor de Mine, com 3,4 m de raio.",
            "Carrega uma estrutura ou o martelo por 12 s.",
        ],
        Some(Ricochet) => [
            "Rebate uma vez, em parede ou em outro inimigo.",
            "A onda também dispara em quem ficou de fora.",
            "Carrega o martelo de Rudeus junto com a estrutura.",
        ],
        Some(Enlarge) => [
            "Projétil mais largo e explosão maior.",
            "A onda cresce de 3,4 m para 5,2 m.",
            "Alcança estruturas a 11 m, em vez de 7,5 m.",
        ],
        Some(Split) => [
            "Três projéteis em leque, cada um mais fraco.",
            "A onda solta quatro projéteis em cruz.",
            "Carrega duas estruturas de uma vez.",
        ],
        Some(Echo) => [
            "O disparo se repete logo em seguida, mais fraco.",
            "A onda se repete quase um segundo depois.",
            "A carga dura 24 s, o dobro.",
        ],
        Some(Pierce) => [
            "Atravessa todos os inimigos no caminho.",
            "Ignora escudos e couraças.",
            "Os virotes da torre atravessam os inimigos.",
        ],
        Some(Swift) => [
            "Projétil veloz e recarga bem mais curta.",
            "Recarga bem mais curta.",
            "A torre dispara muito mais rápido.",
        ],
    };
    list[form.min(2)]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Grimoire {
    pub glyphs: [Option<Glyph>; 3],
    /// Combinação lançada quando nenhuma runa foi escolhida.
    #[serde(default)]
    pub favorite: Favorite,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Favorite(pub Rune, pub Option<Rune>);

impl Default for Favorite {
    fn default() -> Self {
        Self(Rune::Fire, None)
    }
}

impl Favorite {
    pub fn effect(self) -> Effect {
        resolve_element(self.0, self.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_reactions_are_symmetric() {
        use Effect::*;
        let expected = [
            [Fire, Steam, Magma, Blast],
            [Steam, Water, Roots, Ice],
            [Magma, Roots, Earth, Shards],
            [Blast, Ice, Shards, Air],
        ];
        for (i, a) in Rune::ALL.into_iter().enumerate() {
            assert_eq!(resolve_element(a, None), expected[i][i]);
            for (j, b) in Rune::ALL.into_iter().enumerate() {
                assert_eq!(resolve_element(a, Some(b)), expected[i][j]);
            }
        }
    }
}
