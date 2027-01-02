//! As façanhas: jeitos de vencer que valem um prêmio no quadro do pátio. As regras só
//! avisam que uma aconteceu. O que ela paga está em `prologue/feats.rs`.
//!
//! Só conta o que a dupla faz: a pé, na magia ou dirigindo. Uma máquina sem ninguém nela
//! briga sozinha, mas não ganha desafio.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Feat {
    /// Jogar alguém no abismo.
    Pit,
    /// Jogar alguém nos espetos.
    Spike,
    /// Derrotar com a queda.
    Fall,
    /// Acertar um inimigo com outro.
    Bowl,
    /// Um barril estoura outro.
    Chain,
    /// Devolver uma pedrada em alguém.
    Return,
    /// Quebrar um inimigo congelado.
    Shatter,
    /// Vento que passa o fogo adiante.
    Flames,
    /// Três cortados em dois segundos.
    Slice,
    /// Salvar uma máquina em pane com o martelo.
    Rescue,
    /// Explodir uma máquina em pane no meio de três inimigos.
    Blaze,
    /// Vencer alguém com a magia que a máquina lança.
    Relay,
    // Daqui para baixo, o que ainda espera a peça ou a forma de um setor: as regras delas
    // não existem, e por isso ninguém as avisa.
    /// Um Sopro que passa por um Ventilador.
    Dragon,
    /// Um Muro de Gelo perto de uma Bobina.
    Fence,
    /// Raio em três molhados de uma vez.
    Short,
    /// Prensar alguém contra um Muro.
    Anvil,
    /// Levar um Selo no carro até alguém.
    Lift,
}

/// Em quantos segundos os três cortes têm de acontecer.
const SWIFT: f32 = 2.;

impl World {
    pub(super) fn feat(&mut self, f: Feat) {
        self.cue(Cue::Feat(f));
    }
    /// Este caiu deste jeito. É façanha?
    pub(super) fn judge(&mut self, id: u32, mode: Mode) {
        let ours = self.foe(id).is_some_and(|f| !f.alone);
        match mode {
            Mode::Pit if ours => self.feat(Feat::Pit),
            Mode::Spike if ours => self.feat(Feat::Spike),
            Mode::Fall if ours => self.feat(Feat::Fall),
            Mode::Cut if !self.unmanned => {
                let now = self.time;
                self.cuts.retain(|t| now - t < SWIFT);
                self.cuts.push(now);
                if self.cuts.len() >= 3 {
                    self.feat(Feat::Slice);
                }
            }
            _ => {}
        }
    }
}
