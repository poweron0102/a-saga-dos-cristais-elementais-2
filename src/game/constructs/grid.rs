use bevy::prelude::*;
use serde::{Deserialize, Serialize};

pub const SMALL: UVec3 = UVec3::new(1, 2, 1);
pub const LARGE: UVec3 = UVec3::splat(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BlockKind {
    Core,
    MiniBallista,
    CrystalPrism,
    IronBlock,
    HealingVaporizer,
    Mortar,
    FieldShield,
    ArcaneSteel,
    Coil,
}

pub struct BlockSpec {
    pub name: &'static str,
    pub charge: u32,
    pub scrap: u32,
    pub hp: f32,
}

impl BlockKind {
    /// Peças disponíveis desde o prólogo.
    pub const BASE: [Self; 5] = [
        Self::Core,
        Self::MiniBallista,
        Self::CrystalPrism,
        Self::IronBlock,
        Self::HealingVaporizer,
    ];

    /// O que a peça faz, em uma frase.
    pub fn role(self) -> &'static str {
        match self {
            Self::Core => "Coração do projeto. Se cair, tudo cai.",
            Self::MiniBallista => "Atira sozinha no inimigo mais perto.",
            Self::CrystalPrism => "Reparte a magia de Mine em dois feixes.",
            Self::IronBlock => "Blindagem barata para proteger o núcleo.",
            Self::HealingVaporizer => "Cura quem está perto a cada 3 s.",
            Self::Mortar => "Lança bombas em área. Não acerta de perto.",
            Self::FieldShield => "Segura projéteis inimigos ao redor.",
            Self::ArcaneSteel => "Blindagem pesada, aguenta chefes.",
            Self::Coil => "Empurra inimigos para longe em pulsos.",
        }
    }

    pub fn spec(self) -> BlockSpec {
        let (name, charge, scrap, hp) = match self {
            Self::Core => ("Núcleo", 0, 1, 80.),
            Self::MiniBallista => ("Mini-balista", 5, 4, 55.),
            Self::CrystalPrism => ("Prisma", 3, 2, 45.),
            Self::IronBlock => ("Ferro", 1, 1, 140.),
            Self::HealingVaporizer => ("Vaporizador", 4, 3, 60.),
            Self::Mortar => ("Morteiro", 6, 6, 60.),
            Self::FieldShield => ("Escudo de Campo", 5, 5, 70.),
            Self::ArcaneSteel => ("Aço Arcano", 2, 3, 320.),
            Self::Coil => ("Bobina", 4, 4, 60.),
        };
        BlockSpec {
            name,
            charge,
            scrap,
            hp,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockCell {
    pub kind: BlockKind,
    pub yaw_steps: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConstructGrid {
    pub size: UVec3,
    pub cells: Vec<Option<BlockCell>>,
}

#[derive(Default, Debug, PartialEq)]
pub struct Summary {
    pub charge: u32,
    pub scrap: u32,
    pub hp: f32,
}

impl ConstructGrid {
    pub fn empty(size: UVec3) -> Self {
        Self {
            size,
            cells: vec![None; size.element_product() as usize],
        }
    }

    pub fn index(&self, p: UVec3) -> usize {
        (p.x + self.size.x * (p.z + self.size.z * p.y)) as usize
    }

    pub fn set(&mut self, p: UVec3, cell: Option<BlockCell>) {
        let i = self.index(p);
        self.cells[i] = cell;
    }

    pub fn blocks(&self) -> impl Iterator<Item = (UVec3, BlockCell)> + '_ {
        self.cells.iter().enumerate().filter_map(|(i, cell)| {
            let i = i as u32;
            let row = i / self.size.x;
            Some((
                UVec3::new(i % self.size.x, row / self.size.z, row % self.size.z),
                (*cell)?,
            ))
        })
    }

    pub fn has(&self, kind: BlockKind) -> bool {
        self.blocks().any(|(_, b)| b.kind == kind)
    }

    pub fn armored(&self) -> bool {
        use BlockKind::*;
        (self.has(IronBlock) || self.has(ArcaneSteel))
            && (self.has(CrystalPrism) || self.has(MiniBallista) || self.has(Mortar))
    }

    pub fn name(&self) -> &'static str {
        use BlockKind::*;
        if self.has(Mortar) {
            "Morteiro"
        } else if self.has(MiniBallista) {
            "Balista"
        } else if self.has(CrystalPrism) {
            "Prisma"
        } else if self.has(HealingVaporizer) {
            "Cura"
        } else if self.has(FieldShield) {
            "Redoma"
        } else if self.has(Coil) {
            "Bobina"
        } else {
            "Barreira"
        }
    }

    pub fn expand(&mut self) {
        if self.size == SMALL {
            let mut large = Self::empty(LARGE);
            for (p, cell) in self.blocks() {
                large.set(p + UVec3::new(1, 0, 1), Some(cell));
            }
            *self = large;
        }
    }

    pub fn summary(&self) -> Summary {
        let mut s = Summary::default();
        for (_, b) in self.blocks() {
            let spec = b.kind.spec();
            s.charge += spec.charge;
            s.scrap += spec.scrap;
            s.hp += spec.hp;
        }
        s
    }

    /// Também usado em campo depois de perder peças da estrutura.
    pub fn connected(&self, from: UVec3) -> Vec<UVec3> {
        let mut visited = vec![from];
        let mut i = 0;
        while i < visited.len() {
            let p = visited[i].as_ivec3();
            i += 1;
            for d in [
                IVec3::X,
                IVec3::Y,
                IVec3::Z,
                IVec3::NEG_X,
                IVec3::NEG_Y,
                IVec3::NEG_Z,
            ] {
                let q = (p + d).as_uvec3();
                if q.cmplt(self.size).all()
                    && self.cells[self.index(q)].is_some()
                    && !visited.contains(&q)
                {
                    visited.push(q);
                }
            }
        }
        visited
    }

    /// Primeiro problema do projeto, com o bloco culpado quando há um.
    pub fn fault(&self, expanded: bool, limit: u32) -> Option<(Option<UVec3>, String)> {
        let base = UVec3::new(self.size.x / 2, 0, self.size.z / 2);
        let cores: Vec<UVec3> = self
            .blocks()
            .filter(|(_, b)| b.kind == BlockKind::Core)
            .map(|(p, _)| p)
            .collect();
        let Some(&core) = cores.iter().find(|p| p.y == 0) else {
            let at = cores.first().copied().unwrap_or(base);
            return Some((
                Some(at),
                "O projeto precisa de um núcleo na camada de baixo.".into(),
            ));
        };
        if let Some(extra) = cores.iter().find(|p| **p != core) {
            return Some((
                Some(*extra),
                "Só cabe um núcleo por projeto. Tire este.".into(),
            ));
        }
        let linked = self.connected(core);
        if let Some((loose, _)) = self.blocks().find(|(p, _)| !linked.contains(p)) {
            return Some((
                Some(loose),
                "Esta peça está solta. Encoste-a em outra.".into(),
            ));
        }
        let charge = self.summary().charge;
        if charge == 0 {
            return Some((Some(core), "Encaixe uma peça no núcleo.".into()));
        }
        if charge > limit {
            return Some((
                None,
                format!("Passou {} da Carga. Tire uma peça.", charge - limit),
            ));
        }
        self.validate(expanded).err().map(|e| (None, e.into()))
    }

    pub fn validate(&self, expanded: bool) -> Result<Summary, &'static str> {
        use BlockKind::*;
        if !(self.size == SMALL || (expanded && self.size == LARGE))
            || self.cells.len() != self.size.element_product() as usize
        {
            return Err("Dimensões inválidas");
        }
        let mut cores = self.blocks().filter(|(_, b)| b.kind == Core);
        let Some((base, _)) = cores.next() else {
            return Err("Falta o núcleo na base");
        };
        if cores.next().is_some() || base.y != 0 {
            return Err("Use um único núcleo na base");
        }
        if self.blocks().any(|(_, b)| {
            b.yaw_steps > 3 || (!expanded && !matches!(b.kind, Core | MiniBallista | CrystalPrism))
        }) {
            return Err("Peça ou rotação indisponível");
        }
        if self.size == SMALL && self.cells[1].is_none() {
            return Err("Encaixe uma peça no topo");
        }
        if self.connected(base).len() != self.blocks().count() {
            return Err("Conecte as peças por faces");
        }
        Ok(self.summary())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn piece(kind: BlockKind) -> Option<BlockCell> {
        Some(BlockCell { kind, yaw_steps: 0 })
    }

    #[test]
    fn dense_grid_and_connected_faces() {
        use BlockKind::*;
        let mut g = ConstructGrid::empty(LARGE);
        assert_eq!(g.index(UVec3::new(2, 1, 2)), 17);
        assert!(g.validate(true).is_err());
        g.set(UVec3::Y, piece(Core));
        assert!(g.validate(true).is_err());
        g.set(UVec3::ZERO, piece(Core));
        assert!(g.validate(true).is_err());
        g.set(UVec3::Y, None);
        g.set(UVec3::ONE, piece(MiniBallista));
        assert!(g.validate(true).is_err());
        g.set(UVec3::X, piece(IronBlock));
        g.set(UVec3::new(1, 1, 0), piece(CrystalPrism));
        assert_eq!(
            g.validate(true).unwrap(),
            Summary {
                charge: 9,
                scrap: 8,
                hp: 320.
            }
        );
        assert!(g.validate(false).is_err());
        assert_eq!(g, ron::from_str(&ron::to_string(&g).unwrap()).unwrap());
        assert!(g.fault(true, 16).is_none());
        assert!(g.fault(true, 8).unwrap().1.contains("Passou 1"));
        g.set(UVec3::new(0, 2, 2), piece(IronBlock));
        assert_eq!(g.fault(true, 16).unwrap().0, Some(UVec3::new(0, 2, 2)));
        g.set(UVec3::new(0, 2, 2), piece(Core));
        assert_eq!(g.fault(true, 16).unwrap().0, Some(UVec3::new(0, 2, 2)));
        g.cells.pop();
        assert!(g.validate(true).is_err());
    }
}
