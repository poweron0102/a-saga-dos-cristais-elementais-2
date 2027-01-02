//! O quadro de desafios do pátio de treino: o que cada façanha paga e do que ela precisa. O
//! que conta como feito está em `rules/feats.rs`.
use super::kit::{Good, Kit, Perk};
use crate::game::{
    lang::t,
    rules::{
        Feat,
        parts::Part,
        spell::{Form, Rune},
    },
};

/// O que falta para uma façanha ser possível.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Need {
    Good(Good),
    /// Magia que fica presa no Relicário, o que só vem depois da biblioteca.
    Bound,
}

impl Need {
    fn met(self, kit: &Kit) -> bool {
        match self {
            Self::Good(g) => kit.has(g) > 0,
            Self::Bound => false,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Good(g) => g.name(),
            Self::Bound => t!("desafio.magia_presa"),
        }
    }
}

const fn part(p: Part) -> Need {
    Need::Good(Good::Part(p))
}
const fn form(f: Form) -> Need {
    Need::Good(Good::Rune(Rune::Form(f)))
}

impl Feat {
    /// Na ordem do quadro: primeiro o que já dá para fazer com as peças do prólogo.
    pub const ALL: [Self; 17] = [
        Self::Pit,
        Self::Spike,
        Self::Bowl,
        Self::Return,
        Self::Chain,
        Self::Shatter,
        Self::Flames,
        Self::Slice,
        Self::Fall,
        Self::Rescue,
        Self::Blaze,
        Self::Relay,
        Self::Dragon,
        Self::Fence,
        Self::Short,
        Self::Anvil,
        Self::Lift,
    ];
    /// O nome nas tabelas de texto e no arquivo do desenho, `ui/quadro/<id>.png`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Pit => "abismo",
            Self::Spike => "espeto",
            Self::Fall => "queda",
            Self::Bowl => "boliche",
            Self::Chain => "cadeia",
            Self::Return => "devolvida",
            Self::Shatter => "estilhaco",
            Self::Flames => "labareda",
            Self::Slice => "fatiador",
            Self::Rescue => "triz",
            Self::Blaze => "viagem",
            Self::Relay => "repeteco",
            Self::Dragon => "bafo",
            Self::Fence => "cerca",
            Self::Short => "curto",
            Self::Anvil => "bigorna",
            Self::Lift => "carona",
        }
    }
    pub fn name(self) -> &'static str {
        t!(&format!("desafio.{}", self.id()))
    }
    pub fn about(self) -> &'static str {
        t!(&format!("desafio.{}.sobre", self.id()))
    }
    pub fn prize(self) -> Good {
        match self {
            Self::Return | Self::Spike => Good::Perk(Perk::Life),
            Self::Shatter | Self::Flames => Good::Perk(Perk::Mana),
            Self::Fall | Self::Chain => Good::Perk(Perk::Force),
            Self::Rescue | Self::Blaze | Self::Relay => Good::Perk(Perk::Load),
            Self::Pit | Self::Bowl | Self::Slice => Good::Part(Part::Saw),
            Self::Dragon => Good::Part(Part::Emitter),
            Self::Fence => Good::Part(Part::Coil),
            Self::Short | Self::Anvil | Self::Lift => Good::Part(Part::Fist),
        }
    }
    fn needs(self) -> &'static [Need] {
        const FENCE: [Need; 2] = [part(Part::Coil), form(Form::Wall)];
        match self {
            Self::Relay => &[Need::Bound],
            Self::Dragon => const { &[part(Part::Fan)] },
            Self::Fence => &FENCE,
            Self::Short => const { &[part(Part::Coil)] },
            Self::Anvil => const { &[form(Form::Wall)] },
            Self::Lift => const { &[form(Form::Seal)] },
            _ => &[],
        }
    }
    /// O que a dupla ainda não tem para tentar. Vazio, já dá.
    pub fn lacks(self, kit: &Kit) -> Vec<Need> {
        let all = self.needs().iter().copied();
        all.filter(|n| !n.met(kit)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::prologue::{kit::Level, rooms};
    use std::collections::{BTreeMap, HashSet};

    /// A conta do quadro, que está em `docs/REGRAS.md`.
    #[test]
    fn os_dezessete_pagam_o_que_as_regras_dizem() {
        let ids: HashSet<_> = Feat::ALL.iter().map(|f| f.id()).collect();
        assert_eq!(ids.len(), 17);
        let mut all: BTreeMap<Good, u32> = BTreeMap::new();
        for f in Feat::ALL {
            *all.entry(f.prize()).or_default() += 1;
        }
        let want = [
            (Good::Part(Part::Saw), 3),
            (Good::Part(Part::Fist), 3),
            (Good::Part(Part::Emitter), 1),
            (Good::Part(Part::Coil), 1),
            (Good::Perk(Perk::Life), 2),
            (Good::Perk(Perk::Mana), 2),
            (Good::Perk(Perk::Force), 2),
            (Good::Perk(Perk::Load), 3),
        ];
        assert_eq!(all, want.into());
    }

    /// Nenhum prêmio adianta a peça nova de um setor a quem ainda não foi lá.
    #[test]
    fn o_que_ja_da_para_fazer_nao_paga_arma_de_setor() {
        let kit = Kit::arriving(rooms::HEART, Level::Normal);
        let open: Vec<_> = Feat::ALL
            .into_iter()
            .filter(|f| f.lacks(&kit).is_empty())
            .collect();
        assert_eq!(open.len(), 11, "{open:?}");
        for f in open {
            match f.prize() {
                Good::Perk(_) => {}
                g => assert!(kit.has(g) > 0, "{f:?} dá {g:?}, que é de um setor"),
            }
        }
    }

    #[test]
    fn todo_desafio_tem_desenho() {
        for f in Feat::ALL {
            let path = format!("assets/ui/quadro/{}.png", f.id());
            assert!(std::path::Path::new(&path).exists(), "falta {path}");
        }
    }
}
