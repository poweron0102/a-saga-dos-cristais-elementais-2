//! Personagens com ossos, vindos da Tripo: o material com a luz do jogo, a tabela
//! de movimentos e o rosto. Todos usam os mesmos nomes de clipe da Mine.
#[cfg(feature = "lab")]
pub mod demo;
pub mod face;

use super::surfaces::Mood;
use crate::game::settings::Settings;
use bevy::{
    asset::embedded_asset,
    ecs::system::SystemParam,
    gltf::GltfMeshName,
    mesh::{MeshTag, MeshVertexBufferLayoutRef, morph::MorphWeights},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use face::Face;

/// O modelo tem uma unidade de altura. O ator do mapa já vem com escala 0,86.
pub const SIZE: f32 = 2.36;
/// Um movimento do arquivo. `pace` é quanto ela anda por segundo no clipe, na
/// altura do modelo, e `hit` é o instante em que a magia sai.
pub struct Clip {
    pub name: &'static str,
    #[cfg_attr(not(feature = "lab"), allow(dead_code))]
    label: &'static str,
    pub length: f32,
    pub looped: bool,
    pub pace: f32,
    pub hit: f32,
}

include!("mine/clips.rs");

/// Movimentos conhecidos, para quem mostra outros personagens com os mesmos nomes.
pub fn known(name: &str) -> Option<&'static Clip> {
    CLIPS.iter().find(|c| c.name == name)
}

/// Todos os movimentos, na ordem da tabela.
pub fn clips() -> &'static [Clip] {
    &CLIPS
}
pub fn clip(name: &str) -> usize {
    CLIPS
        .iter()
        .position(|c| c.name == name)
        .unwrap_or_else(|| panic!("clipe {name} não existe"))
}

/// O rosto que combina com um movimento, quando ele pede algum.
pub fn mien(name: &str) -> Option<&'static str> {
    Some(match name {
        "dano" | "abatida" => "dor",
        "curar" => "serena",
        "comemorar" => "alegre",
        "susto" | "cair" | "escorregar" => "medo",
        "rir" => "riso",
        "triste" | "abatida_fica" => "triste",
        "tedio" => "tedio",
        "empurrada" => "esforco",
        _ if known(name).is_some_and(|c| c.hit > 0.) => "esforco",
        _ => return None,
    })
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(SkinKey)]
pub struct Skin {
    #[uniform(0)]
    pub mood: Mood,
    #[texture(1)]
    #[sampler(2)]
    paint: Handle<Image>,
    #[texture(3)]
    finish: Option<Handle<Image>>,
    #[texture(4)]
    glow: Handle<Image>,
    /// Cor das lâmpadas por perto e, em w, a luz que vem da câmera.
    #[uniform(5)]
    pub lit: Vec4,
    /// Uma linha de [`CHEEKS`], ou zero para quem não cora. Divide o número com a luz porque
    /// o navegador só garante 12 blocos destes por desenho, e este material já usa os 12.
    #[uniform(5)]
    cheeks: Vec4,
    /// Cor lisa e, em w, o metal. Multiplicam a textura quando ela existe.
    #[uniform(6)]
    base: Vec4,
    /// Luz própria e, em w, a aspereza.
    #[uniform(7)]
    pub ember: Vec4,
    pub shadows: bool,
    double: bool,
}

#[repr(C)]
#[derive(Eq, PartialEq, Hash, Copy, Clone)]
pub struct SkinKey {
    shadows: bool,
    double: bool,
}

impl From<&Skin> for SkinKey {
    fn from(m: &Skin) -> Self {
        Self {
            shadows: m.shadows,
            double: m.double,
        }
    }
}

impl Skin {
    /// O material dos figurantes: a cor, o metal e a aspereza vêm de cada ponto da malha.
    pub fn woven(paint: Handle<Image>, mood: Mood, shadows: bool) -> Self {
        Self {
            mood,
            paint,
            finish: None,
            glow: Handle::default(),
            lit: Vec4::new(0., 0., 0., 0.08),
            cheeks: Vec4::ZERO,
            base: Vec4::new(1., 1., 1., -1.),
            ember: Vec4::new(0., 0., 0., 1.),
            shadows,
            double: true,
        }
    }
}

impl Material for Skin {
    fn fragment_shader() -> ShaderRef {
        "embedded://a_saga_dos_cristais_elementais_2/game/visuals/skin.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.shadows
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("SUN_SHADOW".into());
        }
        if key.bind_group_data.double {
            descriptor.primitive.cull_mode = None;
        }
        Ok(())
    }
}

/// Só o material dos personagens com ossos.
pub fn skins(app: &mut App) {
    embedded_asset!(app, "skin.wesl");
    app.init_resource::<Closet>()
        .add_plugins(MaterialPlugin::<Skin>::default());
}

/// Prepara a cena de um personagem com ossos: troca o material pelo do jogo e
/// acha quem toca os movimentos e quem mexe o rosto.
#[derive(SystemParam)]
pub struct Wardrobe<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub children: Query<'w, 's, &'static Children>,
    players: Query<'w, 's, Entity, With<AnimationPlayer>>,
    faces: Query<'w, 's, (Entity, &'static MorphWeights)>,
    skins: Query<
        'w,
        's,
        (
            &'static MeshMaterial3d<StandardMaterial>,
            Has<bevy::mesh::skinning::SkinnedMesh>,
            Option<&'static GltfMeshName>,
        ),
    >,
    meshes: Res<'w, Assets<Mesh>>,
    standard: Res<'w, Assets<StandardMaterial>>,
    settings: Res<'w, Settings>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<Skin>>,
    closet: ResMut<'w, Closet>,
}

/// Onde ficam as bochechas na textura, pela malha do rosto: o meio do rosto em u e v, quanto
/// cada bochecha se afasta dele em v e o raio dela. Vale para o rosto deitado na textura, com
/// a testa para o lado do u menor. Quem não está aqui não cora.
const CHEEKS: [(&str, Vec4); 1] = [("MineRosto", Vec4::new(0.795, 0.2375, 0.07, 0.04))];

/// Pinturas já convertidas. Trinta ratos dividem o mesmo material.
#[derive(Resource, Default)]
pub struct Closet(HashMap<AssetId<StandardMaterial>, Handle<Skin>>);

/// Malha com ossos que segue o estado visual de um boneco.
#[derive(Component)]
pub struct Worn(pub Entity);

impl Wardrobe<'_, '_> {
    /// `lit` é a luz própria do personagem: cor das lâmpadas e, em w, a da câmera.
    /// `rig` é quem guarda o estado visual, quando ele muda durante o jogo.
    pub fn dress(
        &mut self,
        scene: Entity,
        rig: Option<Entity>,
        mood: Mood,
        lit: Vec4,
    ) -> (Option<Entity>, Option<Entity>) {
        let white = self.images.add(Image::new_fill(
            bevy::render::render_resource::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            bevy::render::render_resource::TextureDimension::D2,
            &[255; 4],
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        ));
        // Só a pintura do rosto cora: a do cajado tem outra coisa no mesmo lugar.
        let blushing = self.children.iter_descendants(scene).find_map(|e| {
            let (paint, _, mesh) = self.skins.get(e).ok()?;
            let spot = CHEEKS.iter().find(|c| mesh.is_some_and(|m| m.0 == c.0))?;
            Some((paint.0.id(), spot.1))
        });
        let (mut player, mut face) = (None, None);
        for e in self.children.iter_descendants(scene) {
            if let Ok(p) = self.players.get(e) {
                player = Some(p);
            }
            if let Ok((f, weights)) = self.faces.get(e) {
                let names = weights
                    .first_mesh()
                    .and_then(|m| self.meshes.get(m))
                    .and_then(|m| m.morph_target_names())
                    .unwrap_or_default();
                face = Some(f);
                self.commands.entity(f).insert(Face::new(names));
            }
            if let Ok((old, bones, _)) = self.skins.get(e)
                && let Some(m) = self.standard.get(&old.0)
            {
                let new = self.closet.0.entry(old.0.id()).or_insert_with(|| {
                    let [r, g, b, _] = m.base_color.to_linear().to_f32_array();
                    let e = m.emissive;
                    let lights = m.emissive_texture.is_some() || e.red + e.green + e.blue > 0.;
                    let ember = if lights {
                        Vec3::new(e.red, e.green, e.blue)
                    } else {
                        Vec3::ZERO
                    };
                    self.materials.add(Skin {
                        base: Vec4::new(r, g, b, m.metallic),
                        ember: ember.extend(m.perceptual_roughness),
                        mood,
                        paint: m.base_color_texture.clone().unwrap_or_default(),
                        finish: m.metallic_roughness_texture.clone().or(Some(white.clone())),
                        glow: m.emissive_texture.clone().unwrap_or(white.clone()),
                        lit,
                        cheeks: blushing
                            .filter(|b| b.0 == old.0.id())
                            .map_or(Vec4::ZERO, |b| b.1),
                        shadows: self.settings.shadows > 0,
                        double: true,
                    })
                });
                self.commands
                    .entity(e)
                    .remove::<MeshMaterial3d<StandardMaterial>>()
                    .insert((MeshMaterial3d(new.clone()), MeshTag::default()));
                if bones {
                    // As mãos e o cabelo saem da caixa da pose de repouso.
                    self.commands
                        .entity(e)
                        .insert(bevy::camera::visibility::NoFrustumCulling);
                }
                if let Some(rig) = rig {
                    self.commands.entity(e).insert(Worn(rig));
                }
            }
        }
        (player, face)
    }
}
