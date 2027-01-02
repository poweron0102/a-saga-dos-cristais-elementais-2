//! Monta um figurante com as peças do guarda-roupa: o rosto, o cabelo, a roupa e o que ele
//! carrega viram duas malhas, uma com as formas do rosto e a outra com o resto. A cor de cada
//! região vai nos pontos da malha, e por isso todos dividem um material só.
use super::{Score, Tune};
use crate::game::visuals::mine::{Skin, Worn};
use bevy::{
    animation::{AnimatedBy, AnimationTargetId},
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    gltf::{Gltf, GltfMesh, GltfNode, GltfSkin},
    mesh::{
        Indices, MeshTag, PrimitiveTopology, VertexAttributeValues as Values,
        morph::{MeshMorphWeights, MorphAttributes, MorphWeights},
        skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    },
    platform::collections::HashMap,
    prelude::*,
};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

/// A tabela feita por `tools/figurantes.py`.
#[derive(Deserialize)]
struct Book {
    /// Quantos graus os braços abrem em cada movimento, em quem é largo: [E, D].
    clipes: BTreeMap<String, (f32, f32)>,
    pessoas: Vec<Sheet>,
}
#[derive(Deserialize)]
pub struct Sheet {
    #[cfg(test)]
    nome: String,
    pecas: Vec<String>,
    cores: BTreeMap<String, u32>,
    por_peca: BTreeMap<String, BTreeMap<String, u32>>,
    largo: f32,
    pub altura: f32,
    pub cabeca: f32,
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    BOOK.get_or_init(|| {
        ron::from_str(include_str!("../../../../../assets/data/figurantes.ron"))
            .expect("a tabela dos figurantes se lê")
    })
}
pub fn sheet(n: u8) -> &'static Sheet {
    &book().pessoas[n as usize]
}
impl Sheet {
    /// Quanto os braços abrem neste movimento, em radianos: [E, D].
    pub fn spread(&self, clip: &str) -> [f32; 2] {
        let (left, right) = book().clipes.get(clip).copied().unwrap_or_default();
        // A bolsa fica do lado esquerdo, e afasta só aquele braço.
        let bag = self.pecas.iter().any(|p| p == "extra__bolsa");
        let bag = if bag { 1.5 } else { 0. };
        [left * (self.largo + bag), right * self.largo].map(f32::to_radians)
    }
}

/// As formas do rosto, na ordem em que entram na malha.
const SHAPES: [&str; 10] = [
    "piscar_E",
    "piscar_D",
    "olhos_riso",
    "olhos_susto",
    "sobr_alta",
    "sobr_triste",
    "boca_sorriso",
    "boca_riso",
    "boca_triste",
    "fala_A",
];
/// O metal e a aspereza de cada região.
fn finish(region: &str) -> (f32, f32) {
    match region {
        "cabelo" => (0.7, 0.99),
        "metal" => (1., 0.38),
        "couro" => (0., 0.72),
        "fixo" => (0., 0.35),
        "pele" => (0., 0.48),
        _ => (0., 0.88),
    }
}

struct Bone {
    name: Name,
    up: Option<usize>,
    place: Transform,
    target: AnimationTargetId,
}

/// O que todo figurante divide.
pub struct Loom {
    /// Os ossos, sempre o de cima antes.
    bones: Vec<Bone>,
    /// De cada junta da pele, qual osso é.
    joints: Vec<usize>,
    binds: Handle<SkinnedMeshInverseBindposes>,
    root: AnimationTargetId,
    pub score: Score,
    skin: Handle<Skin>,
    made: HashMap<(u8, bool), [Handle<Mesh>; 2]>,
}

/// Um figurante em pé na cena.
pub struct Woven {
    pub player: Entity,
    pub face: Entity,
    /// O braço esquerdo e o direito.
    pub arms: [Option<Entity>; 2],
}

/// As tabelas do Bevy em que as peças estão.
pub struct Cloth<'a> {
    pub gltf: &'a Gltf,
    pub nodes: &'a Assets<GltfNode>,
    pub skins: &'a Assets<GltfSkin>,
    pub pieces: &'a Assets<GltfMesh>,
}

impl Loom {
    pub fn new(cloth: &Cloth, score: Score, skin: Handle<Skin>) -> Option<Self> {
        let own = cloth.skins.get(cloth.gltf.skins.first()?)?;
        let sheets: Option<Vec<&GltfNode>> =
            own.joints.iter().map(|j| cloth.nodes.get(j)).collect();
        let sheets = sheets?;
        let up = |k: usize| {
            let me = &own.joints[k];
            sheets.iter().position(|s| s.children.contains(me))
        };
        let top = cloth
            .gltf
            .nodes
            .iter()
            .filter_map(|n| cloth.nodes.get(n))
            .find(|n| n.is_animation_root)?;
        let path = |k: usize| {
            let (mut all, mut at) = (vec![Name::new(sheets[k].name.clone())], k);
            while let Some(above) = up(at) {
                all.push(Name::new(sheets[above].name.clone()));
                at = above;
            }
            all.push(Name::new(top.name.clone()));
            all.reverse();
            all
        };
        // O caminho mais curto é o do osso de cima.
        let mut order: Vec<usize> = (0..sheets.len()).collect();
        order.sort_by_key(|k| path(*k).len());
        let place = |k: usize| order.iter().position(|o| *o == k).unwrap();
        let bones = order.iter().map(|&k| Bone {
            name: Name::new(sheets[k].name.clone()),
            up: up(k).map(place),
            place: sheets[k].transform,
            target: AnimationTargetId::from_names(path(k).iter()),
        });
        Some(Self {
            bones: bones.collect(),
            joints: (0..sheets.len()).map(place).collect(),
            binds: own.inverse_bind_matrices.clone(),
            root: AnimationTargetId::from_name(&Name::new(top.name.clone())),
            score,
            skin,
            made: default(),
        })
    }

    /// Põe o figurante embaixo de `outer`. `soup` é a tigela de quem come.
    pub fn weave(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        cloth: &Cloth,
        outer: Entity,
        n: u8,
        soup: bool,
        size: f32,
    ) -> Woven {
        let sheet = sheet(n);
        let [body, face] = self
            .made
            .entry((n, soup))
            .or_insert_with(|| {
                let (mut body, mut face) = (Pile::default(), Pile::default());
                let bowl = soup.then(|| "extra__sopa".to_owned());
                for piece in sheet.pecas.iter().chain(&bowl) {
                    let head = piece.starts_with("rosto") || piece.starts_with("barba");
                    let pile = if head { &mut face } else { &mut body };
                    pile.take(sheet, piece, cloth, meshes);
                }
                [body.mesh(false), face.mesh(true)].map(|m| meshes.add(m))
            })
            .clone();
        let root = commands
            .spawn((
                ChildOf(outer),
                Transform::from_scale(Vec3::splat(size)),
                Visibility::default(),
                AnimationPlayer::default(),
                AnimationGraphHandle(self.score.graph.clone()),
                self.root,
            ))
            .id();
        commands.entity(root).insert(AnimatedBy(root));
        let mut bones: Vec<Entity> = vec![];
        for b in &self.bones {
            let mut place = b.place;
            if b.name.as_str() == "cabeca" {
                place.scale *= sheet.cabeca;
            }
            let above = b.up.map_or(root, |k| bones[k]);
            let e = commands.spawn((
                ChildOf(above),
                b.name.clone(),
                place,
                Visibility::default(),
                b.target,
                AnimatedBy(root),
            ));
            bones.push(e.id());
        }
        let skin = SkinnedMesh {
            inverse_bindposes: self.binds.clone(),
            joints: self.joints.iter().map(|k| bones[*k]).collect(),
        };
        let cover = || {
            (
                Transform::default(),
                skin.clone(),
                MeshMaterial3d(self.skin.clone()),
                MeshTag::default(),
                NoFrustumCulling,
                Worn(outer),
                ChildOf(root),
            )
        };
        commands.spawn((Mesh3d(body), cover()));
        let weights = MorphWeights::new(vec![0.; SHAPES.len()], Some(face.clone()));
        let names: Vec<String> = SHAPES.map(String::from).to_vec();
        let face = commands.spawn((Mesh3d(face), cover())).id();
        commands.entity(face).insert((
            weights.expect("dez formas cabem"),
            MeshMorphWeights::Reference(face),
            crate::game::visuals::mine::face::Face::new(&names),
        ));
        let arm = |name: &str| {
            let k = self.bones.iter().position(|b| b.name.as_str() == name)?;
            Some(bones[k])
        };
        Woven {
            player: root,
            face,
            arms: ["braco_E", "braco_D"].map(arm),
        }
    }
}

/// As peças já lidas, uma atrás da outra.
#[derive(Default)]
struct Pile {
    pos: Vec<[f32; 3]>,
    nor: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    tint: Vec<[f32; 4]>,
    bones: Vec<[u16; 4]>,
    pull: Vec<[f32; 4]>,
    idx: Vec<u32>,
    /// Uma lista por forma do rosto.
    shapes: [Vec<MorphAttributes>; SHAPES.len()],
}

impl Pile {
    fn take(&mut self, sheet: &Sheet, piece: &str, cloth: &Cloth, meshes: &Assets<Mesh>) {
        let Some(all) = cloth.gltf.named_meshes.get(piece) else {
            error!("o guarda-roupa não tem a peça {piece}");
            return;
        };
        let Some(all) = cloth.pieces.get(all) else {
            return;
        };
        for part in &all.primitives {
            let Some(mesh) = meshes.get(&part.mesh) else {
                continue;
            };
            let named = &cloth.gltf.named_materials;
            let region = named
                .iter()
                .find(|(_, m)| part.material.as_ref() == Some(*m))
                .map_or("fixo", |(n, _)| n);
            let own = sheet.por_peca.get(piece).and_then(|m| m.get(region));
            let ink = own.or(sheet.cores.get(region)).copied();
            let ink = ink.unwrap_or(0xffffff);
            let [_, r, g, b] = ink.to_be_bytes();
            let c = Color::srgb_u8(r, g, b).to_linear();
            let (metal, rough) = finish(region);
            // O metal e a aspereza vão juntos no quarto número. Ver `skin.wesl`.
            let coat = (metal * 100.).round() + rough * 0.5;
            let (
                Some(Values::Float32x3(pos)),
                Some(Values::Float32x3(nor)),
                Some(Values::Float32x2(uv)),
                Some(Values::Uint16x4(bones)),
                Some(Values::Float32x4(pull)),
            ) = (
                mesh.attribute(Mesh::ATTRIBUTE_POSITION),
                mesh.attribute(Mesh::ATTRIBUTE_NORMAL),
                mesh.attribute(Mesh::ATTRIBUTE_UV_0),
                mesh.attribute(Mesh::ATTRIBUTE_JOINT_INDEX),
                mesh.attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT),
            )
            else {
                error!("a peça {piece} veio sem pontos, ossos ou pintura");
                continue;
            };
            let first = self.pos.len() as u32;
            let n = pos.len();
            let names = mesh.morph_target_names().unwrap_or_default();
            let moves = mesh.morph_targets();
            let shape = |name: &str| {
                let k = names.iter().position(|x| x == name)?;
                moves?.get(k * n..(k + 1) * n)
            };
            // Quem é largo já sai da malha assim.
            let wide = shape("largo").map(|m| (m, sheet.largo));
            for i in 0..n {
                let (mut p, mut q) = (Vec3::from(pos[i]), Vec3::from(nor[i]));
                if let Some((m, k)) = wide {
                    p += m[i].position * k;
                    q = (q + m[i].normal * k).normalize_or(q);
                }
                self.pos.push(p.into());
                self.nor.push(q.into());
                self.tint.push([c.red, c.green, c.blue, coat]);
            }
            self.uv.extend(uv);
            self.bones.extend(bones);
            self.pull.extend(pull);
            for (k, list) in self.shapes.iter_mut().enumerate() {
                match shape(SHAPES[k]) {
                    Some(m) => list.extend_from_slice(m),
                    None => list.extend(std::iter::repeat_n(MorphAttributes::default(), n)),
                }
            }
            match mesh.indices() {
                Some(Indices::U16(all)) => {
                    self.idx.extend(all.iter().map(|i| first + u32::from(*i)));
                }
                Some(Indices::U32(all)) => self.idx.extend(all.iter().map(|i| first + i)),
                None => self.idx.extend(first..first + n as u32),
            }
        }
    }

    fn mesh(self, face: bool) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.tint)
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_INDEX, Values::Uint16x4(self.bones))
        .with_inserted_attribute(Mesh::ATTRIBUTE_JOINT_WEIGHT, self.pull)
        .with_inserted_indices(Indices::U32(self.idx));
        if face {
            mesh.set_morph_targets(self.shapes.concat());
            mesh.set_morph_target_names(SHAPES.map(String::from).to_vec());
        }
        mesh
    }
}

/// Os movimentos dos figurantes, com o que a tabela sabe deles.
pub fn tune(name: &str, length: f32) -> Tune {
    Tune {
        name: name.into(),
        length,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::prologue::folk::EXTRAS;

    #[test]
    fn a_tabela_tem_todos_os_figurantes_na_ordem() {
        let names: Vec<&str> = book().pessoas.iter().map(|p| p.nome.as_str()).collect();
        assert_eq!(names, EXTRAS);
        for p in &book().pessoas {
            assert!(
                p.pecas.iter().any(|x| x.starts_with("rosto__")),
                "{}",
                p.nome
            );
            assert!(p.altura > 0.6 && p.altura < 1.1 && p.cabeca >= 1.);
        }
    }

    #[test]
    fn a_bolsa_afasta_so_o_braco_dela() {
        let with = book()
            .pessoas
            .iter()
            .find(|p| p.nome == "viajante")
            .unwrap();
        let [left, right] = with.spread("parada");
        assert!(left > right + 0.3, "{left} {right}");
        assert_eq!(with.spread("frio"), [0.; 2]);
    }
}
