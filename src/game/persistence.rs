use super::{
    constructs::grid::{BlockKind, ConstructGrid, LARGE, SMALL},
    magic::Grimoire,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Maior Carga possível, com todos os cristais e melhorias.
const LIMIT: u32 = super::constructs::MAX_CHARGE + 11;

const SAVE: &str = "save/loadout.ron";

/// Os projetos de cada etapa ficam separados para não antecipar desbloqueios ao rejogar.
#[derive(Resource, Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Loadout {
    pub starter: [ConstructGrid; 3],
    pub advanced: [ConstructGrid; 3],
    pub book: Grimoire,
    /// Projetos inacabados. Em campo vale a última versão pronta.
    #[serde(default)]
    pub drafts: [Option<ConstructGrid>; 3],
}

impl Default for Loadout {
    fn default() -> Self {
        let starter: [ConstructGrid; 3] =
            ron::from_str(include_str!("../../assets/data/default_blueprints.ron"))
                .expect("Projetos padrão");
        let mut advanced = starter.clone();
        for g in &mut advanced {
            g.expand();
        }
        Self {
            starter,
            advanced,
            book: ron::from_str(include_str!("../../assets/data/default_grimoire.ron"))
                .expect("Grimório padrão"),
            drafts: default(),
        }
    }
}

impl Loadout {
    pub fn projects(&self, upgraded: bool) -> &[ConstructGrid; 3] {
        if upgraded {
            &self.advanced
        } else {
            &self.starter
        }
    }

    pub fn validate_project(
        grid: &ConstructGrid,
        expanded: bool,
        limit: u32,
    ) -> Result<(), &'static str> {
        if grid.size != if expanded { LARGE } else { SMALL } {
            return Err("Tamanho de projeto incorreto");
        }
        let cost = grid.validate(expanded)?;
        if cost.charge == 0 {
            return Err("Encaixe uma peça no núcleo");
        }
        if cost.charge > limit {
            return Err("Carga acima do limite. Remova uma peça.");
        }
        Ok(())
    }

    pub fn validate(&self) -> Result<(), &'static str> {
        for (expanded, grids) in [(false, &self.starter), (true, &self.advanced)] {
            for grid in grids {
                Self::validate_project(grid, expanded, LIMIT)?;
            }
        }
        // Após a ativação dos prismas não é possível abrir a oficina durante a luta.
        for kind in [BlockKind::CrystalPrism, BlockKind::MiniBallista] {
            if !self.starter.iter().any(|g| g.has(kind)) {
                return Err("Mantenha um projeto de prisma e outro de balista.");
            }
        }
        Ok(())
    }

    /// Guarda os projetos prontos. Os incompletos viram rascunho e, em campo,
    /// continua valendo a versão anterior. Devolve quantos ficaram para depois.
    pub fn commit(&mut self, upgraded: bool, grids: &[ConstructGrid; 3], limit: u32) -> usize {
        let mut pending = 0;
        for (i, grid) in grids.iter().enumerate() {
            let ready = Self::validate_project(grid, upgraded, limit).is_ok();
            if upgraded {
                if ready {
                    self.advanced[i] = grid.clone();
                    self.drafts[i] = None;
                } else {
                    self.drafts[i] = Some(grid.clone());
                    pending += 1;
                }
            } else if ready {
                let old = std::mem::replace(&mut self.starter[i], grid.clone());
                if self.validate().is_err() {
                    self.starter[i] = old;
                    pending += 1;
                }
            } else {
                pending += 1;
            }
        }
        pending
    }

    /// O que a Oficina abre para editar: o rascunho, se houver.
    pub fn editable(&self, upgraded: bool) -> [ConstructGrid; 3] {
        if !upgraded {
            return self.starter.clone();
        }
        std::array::from_fn(|i| {
            self.drafts[i]
                .clone()
                .unwrap_or_else(|| self.advanced[i].clone())
        })
    }

    #[cfg(any(test, not(target_arch = "wasm32")))]
    fn decode(data: &str) -> Option<Self> {
        let mut loadout: Self = ron::from_str(data).ok()?;
        loadout.validate().ok()?;
        for d in &mut loadout.drafts {
            // Um rascunho estranho não pode impedir o resto de carregar.
            if d.as_ref()
                .is_some_and(|g| g.size != LARGE || g.cells.len() != 27)
            {
                *d = None;
            }
        }
        Some(loadout)
    }

    pub fn load() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            return default();
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            if super::settings::sandboxed() {
                return default();
            }
            std::fs::read_to_string(SAVE)
                .ok()
                .and_then(|data| Self::decode(&data))
                .unwrap_or_default()
        }
    }

    /// Falso quando não há acesso ao disco.
    pub fn save(&self) -> bool {
        super::settings::write(SAVE, self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Saves do tutorial, de antes de rascunhos e da magia favorita.
    #[test]
    fn saves_from_the_tutorial_version_still_load() {
        let l = Loadout::default();
        let grids = |g: &[ConstructGrid; 3]| ron::to_string(g).unwrap();
        let old = format!(
            "(starter: {}, advanced: {}, book: (glyphs: (Some(Ricochet), Some(Enlarge), None)))",
            grids(&l.starter),
            grids(&l.advanced)
        );
        let loaded = Loadout::decode(&old).expect("formato antigo");
        assert_eq!(loaded.advanced, l.advanced);
        assert_eq!(
            loaded.book.glyphs[1],
            Some(crate::game::magic::Glyph::Enlarge)
        );
    }

    #[test]
    fn presets_and_corrupt_save() {
        let mut l = Loadout::default();
        l.validate().unwrap();
        l.book.glyphs[0] = Some(crate::game::magic::Glyph::Ricochet);
        l.drafts[1] = Some(ConstructGrid::empty(LARGE));
        assert_eq!(
            Loadout::decode(&ron::to_string(&l).unwrap()),
            Some(l.clone())
        );
        let mut grids = l.editable(true);
        assert_eq!(grids[1], ConstructGrid::empty(LARGE));
        let before = l.advanced.clone();
        assert_eq!(l.commit(true, &grids, LIMIT), 1);
        assert_eq!(l.advanced, before);
        grids[1] = before[1].clone();
        assert_eq!(l.commit(true, &grids, LIMIT), 0);
        assert_eq!(l.drafts, [const { None }; 3]);
        // A sala 2 exige prisma: tirá-lo dos projetos não pode travar o jogo.
        let mut small = l.starter.clone();
        small[1] = small[0].clone();
        assert_eq!(l.commit(false, &small, LIMIT), 1);
        assert!(l.starter[1].has(BlockKind::CrystalPrism));
        l.starter[0].cells.clear();
        assert_eq!(Loadout::decode(&ron::to_string(&l).unwrap()), None);
        assert!(Loadout::decode("???").is_none());
    }
}
