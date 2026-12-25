//! Contorno do alvo na mira: oito cópias da silhueta, uma para cada lado.
use bevy::{
    asset::embedded_asset,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Outline {
    /// Cor e, em w, a espessura em fração da altura da tela.
    #[uniform(0)]
    pub ink: Vec4,
}

impl Material for Outline {
    fn vertex_shader() -> ShaderRef {
        "embedded://a_saga_dos_cristais_elementais_2/game/visuals/outline.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Silhueta de quem está atrás de uma parede: só pinta onde há algo na frente.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Veil {
    #[uniform(0)]
    ink: Vec4,
}

impl Veil {
    pub fn new(c: u32, alpha: f32) -> Self {
        let [r, g, b] = super::art::color(c).to_linear().to_f32_array_no_alpha();
        Self {
            ink: Vec4::new(r, g, b, alpha),
        }
    }
}

impl Material for Veil {
    fn fragment_shader() -> ShaderRef {
        "embedded://a_saga_dos_cristais_elementais_2/game/visuals/veil.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = &mut descriptor.depth_stencil {
            // Um bloco de folga, para o corpo não contar como parede dele mesmo.
            depth.depth_compare = Some(CompareFunction::Less);
            depth.bias.constant = 330_000;
        }
        Ok(())
    }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "outline.wesl");
    embedded_asset!(app, "veil.wesl");
    app.add_plugins((
        MaterialPlugin::<Outline>::default(),
        MaterialPlugin::<Veil>::default(),
    ));
}
