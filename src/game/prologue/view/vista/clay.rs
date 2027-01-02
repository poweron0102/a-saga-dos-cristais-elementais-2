//! A massa de que o vale é feito: malha em construção e as peças simples.
use super::ink;
use crate::game::visuals::{art::Model, surfaces::LAYER_SHIFT};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Um canto: onde está, para onde olha, a cor e o lugar no desenho. O que o `w` da cor e o
/// lugar querem dizer depende da peça, e está em `vista.wesl`.
#[derive(Clone, Copy)]
pub struct Corner {
    pub at: Vec3,
    pub normal: Vec3,
    pub tint: Vec4,
    pub uv: Vec2,
}

/// Somado à camada no `w` da cor, diz que a face tem luz própria. É o que `vista.wesl` espera.
const LUMINOUS: f32 = 32.;

/// Cor de um bloco, com a camada da tira pintada no `w`.
fn painted(c: Vec3, layer: u32) -> Vec4 {
    c.extend((layer >> LAYER_SHIFT) as f32)
}

#[derive(Default)]
pub struct Clay {
    pos: Vec<Vec3>,
    normal: Vec<Vec3>,
    tint: Vec<Vec4>,
    uv: Vec<Vec2>,
    idx: Vec<u32>,
}

impl Clay {
    pub fn corner(&mut self, c: Corner) -> u32 {
        self.pos.push(c.at);
        self.normal.push(c.normal);
        self.tint.push(c.tint);
        self.uv.push(c.uv);
        self.pos.len() as u32 - 1
    }
    /// Quatro cantos já postos, em volta.
    pub fn patch(&mut self, [a, b, c, d]: [u32; 4]) {
        self.idx.extend([a, b, c, a, c, d]);
    }
    pub fn quad(&mut self, corners: [Corner; 4]) {
        let at = corners.map(|c| self.corner(c));
        self.patch(at);
    }
    /// Quantos cantos têm luz própria.
    #[cfg(test)]
    pub fn shining(&self) -> usize {
        self.tint.iter().filter(|t| t.w >= LUMINOUS).count()
    }
    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.tint)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32(self.idx))
    }

    // ---------- blocos ----------
    /// Topo de bloco, com o meio em `at`. `layer` é a camada da tira pintada, e `tile`, de
    /// quanto em quanto ela se repete.
    pub fn lid(&mut self, at: Vec3, half: Vec2, c: Vec3, layer: u32, tile: f32) {
        let corner = |x: f32, z: f32| {
            let at = at + Vec3::new(x * half.x, 0., z * half.y);
            Corner {
                at,
                normal: Vec3::Y,
                tint: painted(c, layer),
                uv: at.xz() / tile,
            }
        };
        self.quad([
            corner(-1., 1.),
            corner(1., 1.),
            corner(1., -1.),
            corner(-1., -1.),
        ]);
    }

    /// Lateral de bloco: `at` é o meio da beirada de cima, e `half`, dali até o canto
    /// direito de quem olha.
    pub fn wall(&mut self, at: Vec3, half: Vec3, drop: f32, c: Vec3, layer: u32, tile: f32) {
        let normal = half.cross(Vec3::Y).normalize_or_zero();
        let corner = |x: f32, y: f32, c: Vec3| {
            let at = at + half * x - Vec3::Y * y;
            Corner {
                at,
                normal,
                tint: painted(c, layer),
                uv: Vec2::new(at.dot(half.normalize_or_zero()), -at.y) / tile,
            }
        };
        // O pé é mais escuro: ali a luz mal chega.
        let foot = c * 0.72;
        self.quad([
            corner(-1., drop, foot),
            corner(1., drop, foot),
            corner(1., 0., c),
            corner(-1., 0., c),
        ]);
    }

    // ---------- construções ----------
    /// Pousa uma maquete no vale. O que tem luz própria só acende com `lit`: sem os Veios a
    /// cidade não tem nenhuma. `shade` escurece os cantos, na conta da própria maquete. Face
    /// que dá as costas ao olho não entra.
    pub fn stamp(
        &mut self,
        model: &Model,
        place: Transform,
        lit: bool,
        shade: impl Fn(Vec3, Vec3) -> f32,
    ) {
        let mut put = vec![u32::MAX; model.pos.len()];
        for t in model.idx.as_chunks::<3>().0 {
            let [a, b, c] = t.map(|i| place.transform_point(model.pos[i as usize]));
            if (b - a).cross(c - a).dot(a) >= 0. {
                continue;
            }
            for i in t.map(|i| i as usize) {
                if put[i] == u32::MAX {
                    let (at, normal) = (model.pos[i], model.normal[i]);
                    let tint = model.tint[i];
                    let tint = match (tint.w > 0., lit) {
                        (false, _) => (tint.truncate() * shade(at, normal)).extend(model.layer[i]),
                        (true, true) => tint.truncate().extend(model.layer[i] + LUMINOUS),
                        // Vidro sem nada atrás.
                        (true, false) => ink(0x2a3340).extend(0.),
                    };
                    put[i] = self.corner(Corner {
                        at: place.transform_point(at),
                        normal: place.rotation * normal,
                        tint,
                        uv: model.uv[i],
                    });
                }
                self.idx.push(put[i]);
            }
        }
    }
}
