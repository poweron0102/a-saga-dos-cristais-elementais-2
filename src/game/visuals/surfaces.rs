//! Material único do jogo e a tira de texturas em camadas.
//!
//! Tudo que é opaco compartilha um só material: a camada da textura, a tinta, a
//! emissão e a luz assada viajam nos vértices. Isso reduz a cena a poucas
//! chamadas de desenho e a poucas variantes de pipeline.
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
        TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
    shader::ShaderRef,
};

pub const LAYER_SHIFT: u32 = 26;
pub const SLATE: u32 = 1 << LAYER_SHIFT;
pub const BRICK: u32 = 2 << LAYER_SHIFT;
pub const PLANK: u32 = 3 << LAYER_SHIFT;
pub const COBBLE: u32 = 4 << LAYER_SHIFT;
pub const GRASS: u32 = 5 << LAYER_SHIFT;
pub const LEAF: u32 = 6 << LAYER_SHIFT;
pub const PLASTER: u32 = 7 << LAYER_SHIFT;
pub const ROOF: u32 = 8 << LAYER_SHIFT;
pub const MAGMA: u32 = 9 << LAYER_SHIFT;
pub const WATER: u32 = 10 << LAYER_SHIFT;
pub const ICE: u32 = 11 << LAYER_SHIFT;
pub const BASALT: u32 = 12 << LAYER_SHIFT;
pub const PLATE: u32 = 13 << LAYER_SHIFT;
pub const ROCK: u32 = 14 << LAYER_SHIFT;
pub const MARBLE: u32 = 15 << LAYER_SHIFT;
pub const MOSAIC: u32 = 16 << LAYER_SHIFT;
/// Os estandartes, dois por camada. Quem os costura é `tools/estandartes.py`, e quem os
/// pendura é `Painter::cloth`.
pub const CLOTH: u32 = 17 << LAYER_SHIFT;

/// Quantas unidades do mundo cada repetição da textura cobre.
pub const SPAN: [f32; 20] = [
    1., 3.2, 2.6, 2., 2.8, 4., 1.9, 3., 2.2, 5., 6., 3.4, 3., 2., 3.6, 4., 2.6, 1., 1., 1.,
];

pub fn noise(x: i32, y: i32) -> u32 {
    let n = (x as u32).wrapping_mul(0x45d9f3b) ^ (y as u32).wrapping_mul(0x9e3779b9);
    let n = (n ^ (n >> 16)).wrapping_mul(0x7feb352d);
    n ^ (n >> 15)
}

/// Luz geral do lugar.
#[derive(Debug, Clone, Copy, ShaderType, PartialEq)]
pub struct Mood {
    pub sky: Vec4,
    pub earth: Vec4,
    pub sun: Vec4,
    pub abyss: Vec4,
    /// Altura do chão, abaixo da qual começa a névoa do abismo.
    pub level: f32,
}

impl Mood {
    /// A caminho de outra luz: 0 é esta, 1 é a outra.
    pub fn toward(self, to: Self, k: f32) -> Self {
        Self {
            sky: self.sky.lerp(to.sky, k),
            earth: self.earth.lerp(to.earth, k),
            sun: self.sun.lerp(to.sun, k),
            abyss: self.abyss.lerp(to.abyss, k),
            level: self.level + (to.level - self.level) * k,
        }
    }
    /// Já dá para ver a diferença?
    pub fn differs(self, to: Self) -> bool {
        let far = |a: Vec4, b: Vec4| (a - b).abs().max_element() > 0.002;
        far(self.sky, to.sky)
            || far(self.earth, to.earth)
            || far(self.sun, to.sun)
            || far(self.abyss, to.abyss)
            || (self.level - to.level).abs() > 0.02
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(GlossKey)]
pub struct Gloss {
    #[uniform(0)]
    pub mood: Mood,
    #[texture(1, dimension = "2d_array")]
    #[sampler(2)]
    pub sheet: Handle<Image>,
    pub glass: bool,
    pub dither: bool,
    /// Descarta o pixel transparente: plantas e folhas em faces soltas.
    pub cutout: bool,
    pub shadows: bool,
    pub lights: bool,
}

#[repr(C)]
#[derive(Eq, PartialEq, Hash, Copy, Clone)]
pub struct GlossKey {
    glass: bool,
    dither: bool,
    cutout: bool,
    shadows: bool,
    lights: bool,
}

impl From<&Gloss> for GlossKey {
    fn from(m: &Gloss) -> Self {
        Self {
            glass: m.glass,
            dither: m.dither,
            cutout: m.cutout,
            shadows: m.shadows,
            lights: m.lights,
        }
    }
}

impl Material for Gloss {
    fn vertex_shader() -> ShaderRef {
        "embedded://a_saga_dos_cristais_elementais_2/game/visuals/gloss.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.glass {
            AlphaMode::Premultiplied
        } else {
            AlphaMode::Opaque
        }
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
        let k = key.bind_group_data;
        if let Some(fragment) = &mut descriptor.fragment {
            for (on, name) in [
                (k.glass, "GLASS"),
                (k.dither, "DITHER"),
                (k.cutout, "CUTOUT"),
                (k.shadows && !k.glass, "SUN_SHADOW"),
                (k.lights && !k.glass, "LIVE_LIGHTS"),
            ] {
                if on {
                    fragment.shader_defs.push(name.into());
                }
            }
        }
        if k.cutout {
            descriptor.primitive.cull_mode = None;
        }
        Ok(())
    }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "gloss.wesl");
    app.add_plugins(MaterialPlugin::<Gloss>::default());
}

const SIDE: usize = 256;

/// Tira pintada do jogo.
pub fn sheet(images: &mut Assets<Image>) -> Handle<Image> {
    let bytes = include_bytes!("../../../assets/textures/superficies.png");
    stack(images, &decode(bytes), SIDE)
}

/// Blocos 16 × 16 do protótipo de relevo. Cada pixel vira um quadrado de 8 × 8,
/// e assim o filtro linear só amacia a beirada dele.
#[cfg(feature = "lab")]
pub fn blocks(images: &mut Assets<Image>) -> Handle<Image> {
    const TILE: usize = 16;
    const GROW: usize = 8;
    let small = decode(include_bytes!("../../../assets/textures/blocos.png"));
    let rows = small.len() / (TILE * 4);
    let mut data = Vec::with_capacity(small.len() * GROW * GROW);
    for y in 0..rows * GROW {
        let row = &small[y / GROW * TILE * 4..][..TILE * 4];
        for pixel in row.as_chunks::<4>().0 {
            for _ in 0..GROW {
                data.extend_from_slice(pixel);
            }
        }
    }
    stack(images, &data, TILE * GROW)
}

fn decode(bytes: &[u8]) -> Vec<u8> {
    Image::from_buffer(
        bytes,
        bevy::image::ImageType::Extension("png"),
        default(),
        true,
        ImageSampler::Default,
        RenderAssetUsages::MAIN_WORLD,
    )
    .expect("tira de texturas")
    .convert(TextureFormat::Rgba8UnormSrgb)
    .expect("textura em RGBA")
    .data
    .expect("pixels da tira")
}

/// Empilha camadas quadradas e gera os mipmaps na CPU. O Bevy não gera mipmaps
/// de PNG, e sem eles o chão cintila e desperdiça cache de textura.
fn stack(images: &mut Assets<Image>, pixels: &[u8], full: usize) -> Handle<Image> {
    let layers = (pixels.len() / (full * full * 4)) as u32;
    let mut data = Vec::with_capacity(pixels.len() * 4 / 3 + 64);
    for layer in pixels.chunks_exact(full * full * 4) {
        let mut level = layer.to_vec();
        let mut side = full;
        data.extend_from_slice(&level);
        while side > 1 {
            let half = side / 2;
            let mut next = Vec::with_capacity(half * half * 4);
            for y in 0..half {
                for x in 0..half {
                    for c in 0..4 {
                        let at = |dx, dy| {
                            f32::from(level[((y * 2 + dy) * side + x * 2 + dx) * 4 + c]).powi(2)
                        };
                        let sum = at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1);
                        next.push((sum * 0.25).sqrt().round() as u8);
                    }
                }
            }
            data.extend_from_slice(&next);
            level = next;
            side = half;
        }
    }
    let mut image = Image::new_uninit(
        Extent3d {
            width: full as u32,
            height: full as u32,
            depth_or_array_layers: layers,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = full.ilog2() + 1;
    image.data = Some(data);
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        lod_max_clamp: 8.,
        ..default()
    });
    images.add(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Camada que falta na tira sairia com a pintura da última.
    #[test]
    fn toda_camada_tem_pintura() {
        let strip = decode(include_bytes!("../../../assets/textures/superficies.png"));
        assert_eq!(strip.len(), SPAN.len() * SIDE * SIDE * 4);
    }
}
