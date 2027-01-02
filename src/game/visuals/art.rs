//! O "Painter" compõe modelos com primitivos, mas não cria uma entidade por
//! peça: acumula a geometria e a funde numa malha por articulação ou por bloco
//! do mapa. Só o que precisa se mover sozinho vira entidade (`solo`, `pivot`).
mod automaton;

use super::surfaces::{self, Gloss, Mood};
use crate::game::settings::Settings;
use bevy::{
    asset::RenderAssetUsages,
    camera::{
        primitives::Aabb,
        visibility::{NoFrustumCulling, RenderLayers},
    },
    ecs::system::SystemParam,
    light::NotShadowCaster,
    math::Affine3A,
    mesh::{Indices, MeshTag, PrimitiveTopology, VertexAttributeValues},
    prelude::*,
};
use std::{
    collections::HashMap,
    f32::consts::{FRAC_PI_2, PI, TAU},
    sync::Arc,
};

pub const IRON: u32 = 0x2c3d57;
pub const DARK: u32 = 0x141f33;
pub const GOLD: u32 = 0xe9a34a;
pub const BRASS: u32 = 0xa9623c;
pub const STEEL: u32 = 0x8ba6b5;
pub const AQUA: u32 = 0x3cf9eb;
pub const ORANGE: u32 = 0xff6334;
pub const PINK: u32 = 0xff5599;
pub const GLOW: u32 = 1 << 24;
pub const GLASS: u32 = 1 << 25;

pub fn color(rgb: u32) -> Color {
    Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[allow(dead_code)]
pub enum Shape {
    Box,
    Column,
    Orb,
    Point,
    Hoop,
    Disc,
    Skirt,
    ConeArea,
    StrikeArea,
    /// Esfera lisa, para corpos orgânicos.
    Ball,
    /// Cilindro liso de 16 lados com bordas chanfradas.
    Tube,
    /// Cápsula lisa: altura total 1, raio 0,25.
    Pill,
    /// Cunha: caixa cuja face de cima encolhe para uma aresta em Z.
    Wedge,
    /// Disco com brilho que some na borda, voltado para +Z.
    Halo,
    /// Anel largo: vazio até 54% do raio.
    Band,
}
use Shape::*;

const SHAPES: usize = 15;

#[derive(Default, Clone)]
struct Geometry {
    pos: Vec<Vec3>,
    nor: Vec<Vec3>,
    /// Opacidade por vértice, usada só pelo halo.
    fade: Vec<f32>,
    idx: Vec<u32>,
}

impl Geometry {
    fn from_mesh(mesh: Mesh) -> Self {
        let read = |id| match mesh.attribute(id) {
            Some(VertexAttributeValues::Float32x3(v)) => {
                v.iter().map(|p| Vec3::from(*p)).collect::<Vec<_>>()
            }
            _ => vec![],
        };
        let pos = read(Mesh::ATTRIBUTE_POSITION);
        Self {
            nor: read(Mesh::ATTRIBUTE_NORMAL),
            fade: vec![1.; pos.len()],
            idx: match mesh.indices() {
                Some(i) => i.iter().map(|i| i as u32).collect(),
                None => (0..pos.len() as u32).collect(),
            },
            pos,
        }
    }

    fn quad(&mut self, p: [Vec3; 4], n: Vec3) {
        let base = self.pos.len() as u32;
        self.pos.extend(p);
        self.nor.extend([n; 4]);
        self.fade.extend([1.; 4]);
        self.idx.extend([0, 1, 2, 0, 2, 3].map(|i: u32| base + i));
    }

    fn tri(&mut self, p: [Vec3; 3]) {
        let base = self.pos.len() as u32;
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        self.pos.extend(p);
        self.nor.extend([n; 3]);
        self.fade.extend([1.; 3]);
        self.idx.extend([base, base + 1, base + 2]);
    }

    /// Caixa já na escala final, com chanfro absoluto e faces subdivididas para
    /// receber luz assada com suavidade.
    fn block(size: Vec3, bevel: f32, step: f32) -> Self {
        let mut g = Self::default();
        let h = size.abs() * 0.5;
        let b = bevel.min(h.min_element() * 0.45);
        let i = h - Vec3::splat(b);
        for (n, u, w) in [
            (Vec3::Y, Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z),
            (Vec3::X, Vec3::NEG_Z, Vec3::Y),
            (Vec3::NEG_X, Vec3::Z, Vec3::Y),
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
        ] {
            let (hu, hw) = ((u.abs() * i).max_element(), (w.abs() * i).max_element());
            let depth = (n.abs() * h).max_element();
            let cuts = |half: f32| ((half * 2. / step).ceil() as u32).clamp(1, 6);
            let (nu, nw) = (cuts(hu), cuts(hw));
            for a in 0..nu {
                for c in 0..nw {
                    let at = |x: u32, y: u32| {
                        n * depth
                            + u * (hu * (2. * x as f32 / nu as f32 - 1.))
                            + w * (hw * (2. * y as f32 / nw as f32 - 1.))
                    };
                    g.quad([at(a, c), at(a + 1, c), at(a + 1, c + 1), at(a, c + 1)], n);
                }
            }
        }
        if b > 0.001 {
            // Doze arestas e oito cantos.
            let axes = [Vec3::X, Vec3::Y, Vec3::Z];
            for k in 0..3 {
                let (along, p, q) = (axes[k], axes[(k + 1) % 3], axes[(k + 2) % 3]);
                for sp in [-1., 1.] {
                    for sq in [-1., 1.] {
                        let (p, q) = (p * sp, q * sq);
                        let edge = |s: f32, outer: Vec3, inner: Vec3| {
                            along * s * i + outer * h * outer.abs() + inner * i * inner.abs()
                        };
                        let pts = [
                            edge(-1., p, q),
                            edge(1., p, q),
                            edge(1., q, p),
                            edge(-1., q, p),
                        ];
                        let n = (p + q).normalize();
                        let flip = (pts[1] - pts[0]).cross(pts[2] - pts[0]).dot(n) < 0.;
                        g.quad(
                            if flip {
                                [pts[3], pts[2], pts[1], pts[0]]
                            } else {
                                pts
                            },
                            n,
                        );
                    }
                }
            }
            for sx in [-1., 1.] {
                for sy in [-1., 1.] {
                    for sz in [-1., 1.] {
                        let s = Vec3::new(sx, sy, sz);
                        let mut pts = [
                            Vec3::new(h.x, i.y, i.z) * s,
                            Vec3::new(i.x, h.y, i.z) * s,
                            Vec3::new(i.x, i.y, h.z) * s,
                        ];
                        if (pts[1] - pts[0]).cross(pts[2] - pts[0]).dot(s) < 0. {
                            pts.swap(0, 1);
                        }
                        g.tri(pts);
                    }
                }
            }
        }
        g
    }
}

fn geometry() -> [Geometry; SHAPES] {
    let flat =
        |m: Mesh| Geometry::from_mesh(m.with_duplicated_vertices().with_computed_flat_normals());
    let smooth = Geometry::from_mesh;
    let mut wedge = Geometry::default();
    let c = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * 0.5;
    for t in [
        [c(-1., -1., 1.), c(1., -1., 1.), c(0., 1., 1.)],
        [c(1., -1., -1.), c(-1., -1., -1.), c(0., 1., -1.)],
        [c(1., -1., 1.), c(1., -1., -1.), c(0., 1., -1.)],
        [c(1., -1., 1.), c(0., 1., -1.), c(0., 1., 1.)],
        [c(-1., -1., -1.), c(-1., -1., 1.), c(0., 1., 1.)],
        [c(-1., -1., -1.), c(0., 1., 1.), c(0., 1., -1.)],
        [c(-1., -1., -1.), c(1., -1., -1.), c(1., -1., 1.)],
        [c(-1., -1., -1.), c(1., -1., 1.), c(-1., -1., 1.)],
    ] {
        wedge.tri(t);
    }
    let mut halo = Geometry::default();
    halo.pos.push(Vec3::ZERO);
    halo.fade.push(1.);
    for (ring, (r, f)) in [(0.2, 0.42), (0.5, 0.002)].into_iter().enumerate() {
        for i in 0..14u32 {
            let a = i as f32 * TAU / 14.;
            halo.pos.push(Vec3::new(a.cos(), a.sin(), 0.) * r);
            halo.fade.push(f);
            let (here, next) = (i + 1, (i + 1) % 14 + 1);
            if ring == 0 {
                halo.idx.extend([0, here, next]);
            } else {
                halo.idx
                    .extend([here, here + 14, next + 14, here, next + 14, next]);
            }
        }
    }
    halo.nor = vec![Vec3::Z; halo.pos.len()];
    [
        Geometry::block(Vec3::ONE, 0., 2.),
        flat(Cylinder::new(0.5, 1.).mesh().resolution(10).build()),
        flat(Sphere::new(0.5).mesh().ico(1).unwrap()),
        flat(Cone::new(0.5, 1.).mesh().resolution(5).build()),
        smooth(Annulus::new(0.475, 0.5).mesh().resolution(40).build()),
        smooth(Circle::new(0.5).mesh().resolution(28).build()),
        flat(
            ConicalFrustum {
                radius_top: 0.32,
                radius_bottom: 0.5,
                height: 1.,
            }
            .mesh()
            .resolution(10)
            .build(),
        ),
        smooth(CircularSector::new(1., 0.75_f32.acos()).into()),
        smooth(CircularSegment::new(1., (-0.4_f32 / 2.15).acos()).into()),
        smooth(Sphere::new(0.5).mesh().uv(14, 9)),
        smooth(Cylinder::new(0.5, 1.).mesh().resolution(16).build()),
        smooth(
            Capsule3d::new(0.25, 0.5)
                .mesh()
                .longitudes(12)
                .latitudes(8)
                .build(),
        ),
        wedge,
        halo,
        smooth(Annulus::new(0.2727, 0.5).mesh().resolution(40).build()),
    ]
}

/// Ponto onde peças são coladas: uma entidade e um deslocamento local já
/// acumulado, para que grupos sem animação não custem entidades.
#[derive(Clone, Copy)]
pub struct At {
    pub entity: Entity,
    rig: Entity,
    local: Affine3A,
    world: Affine3A,
    fixed: bool,
    /// O pedaço do mapa que se está pintando. O que passa da beirada fica nele.
    plot: Option<IVec2>,
}

impl From<Entity> for At {
    fn from(entity: Entity) -> Self {
        Self {
            entity,
            rig: entity,
            local: Affine3A::IDENTITY,
            world: Affine3A::IDENTITY,
            fixed: false,
            plot: None,
        }
    }
}

impl At {
    /// Em que malha cai o que está em `p`, já no mundo.
    fn cell(&self, p: Vec3) -> IVec2 {
        match self.plot {
            _ if !self.fixed => IVec2::ZERO,
            Some(plot) => plot,
            None => plot_of(p.xz()),
        }
    }
    /// Objeto preso num osso, com o estado visual de quem o segura.
    pub fn held(bone: Entity, rig: Entity) -> Self {
        Self {
            rig,
            ..Self::from(bone)
        }
    }
}

#[derive(Default)]
struct Builder {
    pos: Vec<[f32; 3]>,
    nor: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    kind: Vec<[f32; 2]>,
    lamp: Vec<[f32; 4]>,
    tint: Vec<[f32; 4]>,
    idx: Vec<u32>,
    /// Posição e normal no mundo, guardadas só no cenário fixo.
    spot: Vec<(Vec3, Vec3)>,
    rig: Option<Entity>,
    fixed: bool,
    preview: bool,
}

#[derive(Clone, Copy)]
struct Lamp {
    at: Vec3,
    color: Vec3,
    range: f32,
    flicker: f32,
}

/// Oclusão do cenário: recebe posição e normal, devolve um fator de 0 a 1.
pub type Shade = Arc<dyn Fn(Vec3, Vec3) -> f32 + Send + Sync>;

/// Lado de um pedaço do mapa. Cada um vira uma malha por material, e a câmera
/// descarta os que não vê.
pub const PLOT: f32 = 12.;

pub fn plot_of(p: Vec2) -> IVec2 {
    (p / PLOT).floor().as_ivec2()
}

/// Qual dos materiais a malha usa.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Coat {
    Solid,
    Glass,
    #[cfg(feature = "lab")]
    Cutout,
}

#[derive(Default)]
struct Batch {
    parts: HashMap<(Entity, Coat, IVec2), Builder>,
    lamps: Vec<Lamp>,
    shade: Option<Shade>,
}

/// Uma maquete: o que se pintou com [`Painter::model`], em triângulos soltos.
#[derive(Default)]
pub struct Model {
    pub pos: Vec<Vec3>,
    pub normal: Vec<Vec3>,
    pub uv: Vec<Vec2>,
    /// A camada da tira pintada de cada ponto.
    pub layer: Vec<f32>,
    /// A cor, e em `w` a luz própria.
    pub tint: Vec<Vec4>,
    pub idx: Vec<u32>,
}

/// Lâmpadas assadas da sala. Personagens consultam para receber a mesma luz. Cada
/// pedaço do mapa guarda as que chegam nele, e o tamanho da sala não pesa na conta.
#[derive(Resource, Default)]
pub struct Lamps(HashMap<IVec2, Vec<Lamp>>);

impl Lamps {
    fn at(&self, plot: IVec2) -> &[Lamp] {
        self.0.get(&plot).map_or(&[], Vec::as_slice)
    }
    fn add(&mut self, lamp: Lamp) {
        let (low, high) = (
            plot_of(lamp.at.xz() - lamp.range),
            plot_of(lamp.at.xz() + lamp.range),
        );
        for x in low.x..=high.x {
            for y in low.y..=high.y {
                self.0.entry(IVec2::new(x, y)).or_default().push(lamp);
            }
        }
    }
    pub fn sample(&self, at: Vec3) -> Vec3 {
        self.at(plot_of(at.xz()))
            .iter()
            .map(|l| l.reach(at) * l.color * 0.7)
            .sum()
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

impl Lamp {
    fn reach(&self, at: Vec3) -> f32 {
        let d2 = at.distance_squared(self.at);
        let edge = (1. - d2 / (self.range * self.range)).max(0.);
        edge * edge / (1. + d2 * 0.55)
    }
}

#[derive(Resource)]
pub struct Art {
    automaton: automaton::Cache,
    shapes: [Geometry; SHAPES],
    solos: HashMap<(Shape, u32), Handle<Mesh>>,
    pub opaque: Handle<Gloss>,
    pub faded: Handle<Gloss>,
    pub glass: Handle<Gloss>,
    pub cutout: Handle<Gloss>,
    /// Material das fotos da interface, que não segue a luz da sala.
    pub still: Option<Handle<Gloss>>,
    /// Liga a tira de blocos: toda textura passa a cobrir uma unidade.
    pub pixel: bool,
    /// Giro da câmera para quem se pinta agora: os brilhos olham para ela.
    pub eye: f32,
}

pub const DAY: Mood = Mood {
    sky: Vec4::new(0.36, 0.43, 0.6, 1.),
    earth: Vec4::new(0.16, 0.16, 0.24, 0.),
    sun: Vec4::new(0.86, 0.95, 1.12, 0.),
    abyss: Vec4::new(0.012, 0.024, 0.06, 0.34),
    level: 0.,
};

impl Art {
    /// Troca a tira de texturas. As malhas já feitas precisam ser refeitas.
    #[cfg(feature = "lab")]
    pub fn swap(&mut self, materials: &mut Assets<Gloss>, sheet: &Handle<Image>, pixel: bool) {
        for handle in [&self.opaque, &self.faded, &self.glass, &self.cutout] {
            if let Some(mut m) = materials.get_mut(handle) {
                m.sheet = sheet.clone();
            }
        }
        self.pixel = pixel;
        self.solos.clear();
    }

    /// Reaplica luz da sala e opções gráficas nos materiais.
    pub fn tune(&self, materials: &mut Assets<Gloss>, mood: Option<Mood>, settings: &Settings) {
        for handle in [&self.opaque, &self.faded, &self.glass, &self.cutout] {
            let Some(m) = materials.get(handle) else {
                continue;
            };
            let next = (
                mood.unwrap_or(m.mood),
                settings.shadows > 0,
                settings.lights > 0,
            );
            if (m.mood, m.shadows, m.lights) != next
                && let Some(mut m) = materials.get_mut(handle)
            {
                (m.mood, m.shadows, m.lights) = next;
            }
        }
    }
}

pub fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<Gloss>>,
    settings: Res<Settings>,
) {
    let base = Gloss {
        mood: DAY,
        sheet: surfaces::sheet(&mut images),
        glass: false,
        dither: false,
        cutout: false,
        shadows: settings.shadows > 0,
        lights: settings.lights > 0,
    };
    commands.insert_resource(Art {
        automaton: default(),
        shapes: geometry(),
        solos: default(),
        faded: materials.add(Gloss {
            dither: true,
            ..base.clone()
        }),
        glass: materials.add(Gloss {
            glass: true,
            ..base.clone()
        }),
        cutout: materials.add(Gloss {
            cutout: true,
            ..base.clone()
        }),
        still: None,
        pixel: false,
        eye: crate::game::camera::ANGLE,
        opaque: materials.add(base),
    });
    commands.spawn((
        DirectionalLight {
            illuminance: 2350.,
            shadow_normal_bias: 1.1,
            shadow_maps_enabled: settings.shadows > 0,
            ..default()
        },
        bevy::light::CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 46.,
            ..default()
        }
        .build(),
        Transform::from_xyz(-6., 10., -4.).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::layer(0).with(1),
    ));
}

#[derive(SystemParam)]
pub struct Painter<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub preview: Local<'s, bool>,
    /// Só anota as lâmpadas, sem pintar nem criar nada.
    scouting: Local<'s, bool>,
    /// A menor grossura que ainda se vê na maquete que se pinta agora. Zero é o mundo de
    /// verdade.
    least: Local<'s, f32>,
    /// Quanto cada ponto cede ao vento: gradiente em xyz e valor na origem em w,
    /// no espaço da entidade. Zero deixa a peça rígida. O segundo valor marca
    /// pano, que ondula em vez de vergar.
    breeze: Local<'s, (Vec4, f32)>,
    batch: Local<'s, Batch>,
    pub art: ResMut<'w, Art>,
    pub lamps: ResMut<'w, Lamps>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    pub settings: Res<'w, Settings>,
}

pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}
pub fn yaw(a: f32) -> Quat {
    Quat::from_rotation_y(a)
}
pub fn roll(a: f32) -> Quat {
    Quat::from_rotation_z(a)
}
pub fn pitch(a: f32) -> Quat {
    Quat::from_rotation_x(a)
}
/// Rotação que volta um plano local XY para a câmera do jogo.
pub fn billboard() -> Quat {
    yaw(crate::game::camera::ANGLE) * pitch(-crate::game::camera::TILT)
}

/// Articulações reconhecidas pela animação procedural.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum Joint {
    /// Perna. O valor é o lado, -1 esquerda e 1 direita.
    Leg(f32),
    /// Perna traseira de quadrúpede, em contrafase com a dianteira.
    Hind(f32),
    Arm(f32),
    Head,
    Cloak,
    Hammer,
    Staff,
    Shield,
    Jaw,
    /// Segmento de cauda ou serpente: índice a partir do corpo.
    Tail(f32),
    /// Pescoço segmentado: índice a partir do corpo.
    Neck(f32),
    Wing(f32),
    /// Ponta da asa, presa à asa.
    WingTip(f32),
    /// Orelhas, penas, crinas: balanço leve.
    Tuft(f32),
    /// Gira devagar em torno de Y.
    Spin(f32),
    /// Flutua para cima e para baixo.
    Float(f32),
    /// Peça que se abre nos avisos e no atordoamento (caldeira, peito, coroa).
    Vent,
    /// Coroa que se abre para os lados, sem crescer demais.
    Crown,
    Body,
}

#[derive(Component)]
pub struct Limb {
    pub joint: Joint,
    pub rig: Entity,
    pub home: Vec3,
}

/// Malha fundida que acompanha o estado visual de `rig`.
#[derive(Component)]
pub struct Skin(pub Entity);

/// Camada da tira de blocos e a tinta por cima. `cut` respeita os furos.
#[cfg(feature = "lab")]
#[derive(Clone, Copy)]
pub struct Tile {
    pub layer: u32,
    pub tint: u32,
    pub cut: bool,
}

/// Retângulo solto. `uv` vai do canto de cima à esquerda ao de baixo à direita.
#[cfg(feature = "lab")]
pub struct Pane {
    /// Canto de baixo à esquerda.
    pub corner: Vec3,
    pub right: Vec3,
    pub up: Vec3,
    pub normal: Vec3,
    pub uv: [Vec2; 2],
    /// Quartos de volta da textura.
    pub turn: u32,
    /// Em quantas partes cada lado se divide, para a luz assada variar.
    pub cuts: u32,
}

impl Painter<'_, '_> {
    /// Cenário imóvel: recebe luz assada e é dividido em blocos do mapa.
    pub fn stage(&self, root: Entity) -> At {
        At {
            fixed: true,
            ..At::from(root)
        }
    }

    /// Um pedaço só do cenário, pintado sozinho. As lâmpadas da sala já têm de
    /// estar anotadas, com [`Self::scout`].
    pub fn plot(&mut self, root: Entity, plot: IVec2, shade: Option<&Shade>) -> At {
        self.batch.lamps = self.lamps.at(plot).to_vec();
        self.batch.shade = shade.cloned();
        At {
            fixed: true,
            plot: Some(plot),
            ..At::from(root)
        }
    }

    /// Passa por `paint` só para saber onde ficam as lâmpadas.
    pub fn scout(&mut self, paint: impl FnOnce(&mut Self, At)) {
        let stub = self.commands.spawn_empty().id();
        *self.scouting = true;
        let root = self.stage(stub);
        paint(self, root);
        *self.scouting = false;
        self.commands.entity(stub).despawn();
    }

    /// Pinta uma maquete, para ser vista de muito longe, e devolve a massa dela sem criar nada
    /// no mundo. As peças de [`Self::part`] com menos de `least` de grossura não se veriam, e
    /// ficam de fora, como o vidro, os brilhos e as peças de [`Self::solo`].
    pub fn model(&mut self, least: f32, paint: impl FnOnce(&mut Self, At)) -> Model {
        // Há quem ponha alguma coisa na própria entidade em que pinta.
        let stub = self.commands.spawn_empty().id();
        let waiting = std::mem::take(&mut *self.batch);
        *self.least = least;
        paint(self, At::from(stub));
        *self.least = 0.;
        self.commands.entity(stub).despawn();
        let mut made = std::mem::replace(&mut *self.batch, waiting);
        let whole = (stub, Coat::Solid, IVec2::ZERO);
        let b = made.parts.remove(&whole).unwrap_or_default();
        Model {
            pos: b.pos.into_iter().map(Vec3::from).collect(),
            normal: b.nor.into_iter().map(Vec3::from).collect(),
            uv: b.uv.into_iter().map(Vec2::from).collect(),
            layer: b.kind.into_iter().map(|k| k[0]).collect(),
            tint: b.tint.into_iter().map(Vec4::from).collect(),
            idx: b.idx,
        }
    }

    pub fn group(&mut self, parent: impl Into<At>, p: Vec3, rot: Quat) -> At {
        self.nest(parent, p, rot, Vec3::ONE)
    }

    pub fn nest(&mut self, parent: impl Into<At>, p: Vec3, rot: Quat, scale: Vec3) -> At {
        let at = parent.into();
        let step = Affine3A::from_scale_rotation_translation(scale, rot, p);
        At {
            local: at.local * step,
            world: at.world * step,
            ..at
        }
    }

    /// Cria uma entidade própria, para algo que se move, some ou é destruído.
    pub fn node(&mut self, parent: impl Into<At>, p: Vec3, rot: Quat) -> At {
        let at = parent.into();
        if *self.scouting || *self.least > 0. {
            return self.nest(at, p, rot, Vec3::ONE);
        }
        let step = Affine3A::from_rotation_translation(rot, p);
        let entity = self
            .commands
            .spawn((
                ChildOf(at.entity),
                Transform::from_matrix(Mat4::from(at.local * step)),
                Visibility::default(),
            ))
            .id();
        At {
            entity,
            rig: at.rig,
            local: Affine3A::IDENTITY,
            world: at.world * step,
            ..at
        }
    }

    /// Igual a `node`, mas com estado visual próprio (`Look`).
    pub fn actor(&mut self, parent: impl Into<At>, p: Vec3, rot: Quat) -> At {
        let mut at = self.node(parent, p, rot);
        at.rig = at.entity;
        self.commands
            .entity(at.entity)
            .insert(super::Look::default());
        at
    }

    /// A malha mantém coordenadas no espaço do personagem. O deslocamento
    /// inverso posiciona a articulação sem criar outra entidade.
    pub fn pivot(&mut self, parent: impl Into<At>, at: Vec3, joint: Joint) -> At {
        let parent: At = parent.into();
        let mut node = self.node(parent, at, Quat::IDENTITY);
        self.commands.entity(node.entity).insert(Limb {
            joint,
            rig: node.rig,
            home: parent.local.transform_point3(at),
        });
        let back = Affine3A::from_translation(-at);
        node.local *= back;
        node.world *= back;
        node
    }

    /// As peças seguintes cedem ao vento: nada em `from`, tudo em `to`.
    pub fn sway(&mut self, root: At, from: Vec3, to: Vec3, strength: f32) {
        let (a, b) = (
            root.local.transform_point3(from),
            root.local.transform_point3(to),
        );
        let slope = (b - a) / (b - a).length_squared().max(0.001) * strength;
        *self.breeze = (slope.extend(-slope.dot(a)), 0.);
    }

    /// Como `sway`, para bandeiras presas em `from`.
    pub fn flutter(&mut self, root: At, from: Vec3, to: Vec3) {
        self.sway(root, from, to, 1.);
        self.breeze.1 = 2.;
    }

    pub fn still(&mut self) {
        *self.breeze = default();
    }

    pub fn part(
        &mut self,
        parent: impl Into<At>,
        shape: Shape,
        c: u32,
        p: Vec3,
        s: Vec3,
        rot: Quat,
    ) {
        if *self.scouting {
            return;
        }
        let model = *self.least > 0.;
        if model {
            let s = s.abs();
            let thick = s.element_sum() - s.min_element() - s.max_element();
            if c & GLASS != 0 || thick < *self.least {
                return;
            }
        }
        let at: At = parent.into();
        let boxy = shape == Box;
        let step =
            Affine3A::from_scale_rotation_translation(if boxy { Vec3::ONE } else { s }, rot, p);
        let local = at.local * step;
        let world = at.world * step;
        let cell = at.cell(world.translation.into());
        let glass = c & GLASS != 0;
        let made;
        let g = if boxy {
            let small = s.abs().min_element();
            let bevel = if model || glass || c & GLOW != 0 || small < 0.09 {
                0.
            } else if at.fixed {
                if small > 0.18 { 0.035 } else { 0. }
            } else {
                (small * 0.16).min(0.05)
            };
            // O que verga fica sem subdivisão: os chanfros não têm os mesmos cortes
            // das faces, e o vento abriria frestas entre eles.
            let rigid = self.breeze.0 == Vec4::ZERO;
            made = Geometry::block(s, bevel, if at.fixed && rigid { 1.05 } else { 9. });
            &made
        } else {
            &self.art.shapes[shape as usize]
        };
        let builder = self
            .batch
            .parts
            .entry((
                at.entity,
                if glass { Coat::Glass } else { Coat::Solid },
                cell,
            ))
            .or_default();
        builder.rig = Some(at.rig);
        builder.fixed = at.fixed;
        builder.preview = *self.preview;
        let first = builder.pos.len();
        builder.append(g, local, world, c, at.fixed, self.art.pixel);
        let (slope, cloth) = *self.breeze;
        if slope != Vec4::ZERO && !glass {
            for i in first..builder.pos.len() {
                let give = slope.dot(Vec3::from(builder.pos[i]).extend(1.));
                builder.kind[i][1] = -give.clamp(0., 1.5) - cloth;
            }
        }
    }

    pub fn piece(&mut self, parent: impl Into<At>, shape: Shape, c: u32, p: Vec3, s: Vec3) {
        self.part(parent, shape, c, p, s, Quat::IDENTITY);
    }

    /// Peça de torno: o perfil é raio e altura, de baixo para cima. Com poucos lados ela tem
    /// quina. O primeiro lado olha para `+z`.
    pub fn lathe(
        &mut self,
        parent: impl Into<At>,
        c: u32,
        p: Vec3,
        rot: Quat,
        sides: usize,
        profile: &[(f32, f32)],
    ) {
        if *self.scouting {
            return;
        }
        let at: At = parent.into();
        let step = Affine3A::from_rotation_translation(rot, p);
        let world = at.world * step;
        let mut g = Geometry::default();
        for part in profile.windows(2) {
            let ((r0, y0), (r1, y1)) = (part[0], part[1]);
            let slope = Vec2::new(y1 - y0, r0 - r1).normalize_or(Vec2::X);
            // Pedaço alto se divide, para a luz assada variar de baixo para cima.
            let most = if *self.least > 0. { 1. } else { 6. };
            let cuts = ((y1 - y0).abs() / 2.4).ceil().clamp(1., most) as i32;
            for k in 0..sides {
                let turn = |k: f32| k / sides as f32 * TAU;
                let (a, b) = (turn(k as f32 - 0.5), turn(k as f32 + 0.5));
                let middle = turn(k as f32);
                let n = v(middle.sin() * slope.x, slope.y, middle.cos() * slope.x);
                let point = |r: f32, y: f32, a: f32| v(a.sin() * r, y, a.cos() * r);
                for cut in 0..cuts {
                    let at = |cut: i32| {
                        let k = cut as f32 / cuts as f32;
                        (r0 + (r1 - r0) * k, y0 + (y1 - y0) * k)
                    };
                    let ((ra, ya), (rb, yb)) = (at(cut), at(cut + 1));
                    g.quad(
                        [
                            point(ra, ya, a),
                            point(ra, ya, b),
                            point(rb, yb, b),
                            point(rb, yb, a),
                        ],
                        n,
                    );
                }
            }
        }
        let cell = at.cell(world.translation.into());
        let builder = self
            .batch
            .parts
            .entry((at.entity, Coat::Solid, cell))
            .or_default();
        builder.rig = Some(at.rig);
        builder.fixed = at.fixed;
        builder.preview = *self.preview;
        builder.append(&g, at.local * step, world, c, at.fixed, self.art.pixel);
    }

    /// Estandarte de número `art`, pendurado pelo meio do alto e virado para `+z`. É um pano
    /// só, com o brasão pintado nele: peça por cima de peça pisca quando o vento bate.
    pub fn cloth(&mut self, parent: impl Into<At>, art: u32, p: Vec3, size: Vec2) {
        const ACROSS: u32 = 4;
        const DOWN: u32 = 8;
        /// Quanto a ponta do meio desce além das beiradas: a mesma de `estandartes.py`.
        const TIP: f32 = 0.14;
        /// O vizinho de camada não pode vazar pela beirada.
        const INSET: f32 = 0.006;
        if *self.scouting {
            return;
        }
        let at: At = parent.into();
        let middle = at.world.transform_point3(p - Vec3::Y * size.y / 2.);
        let cell = at.cell(middle);
        let builder = self
            .batch
            .parts
            .entry((at.entity, Coat::Solid, cell))
            .or_default();
        builder.rig = Some(at.rig);
        builder.fixed = at.fixed;
        builder.preview = *self.preview;
        let first = builder.pos.len();
        let mut g = Geometry::default();
        let mut uv = vec![];
        for j in 0..=DOWN {
            for i in 0..=ACROSS {
                let x = i as f32 / ACROSS as f32;
                let y = j as f32 / DOWN as f32 * (1. - TIP * (2. * x - 1.).abs());
                g.pos.push(p + v((x - 0.5) * size.x, -y * size.y, 0.));
                let side = (x * (1. - 4. * INSET) + 2. * INSET + (art % 2) as f32) / 2.;
                uv.push([side, y.clamp(INSET, 1. - INSET)]);
            }
        }
        g.nor = vec![Vec3::Z; g.pos.len()];
        g.fade = vec![1.; g.pos.len()];
        for j in 0..DOWN {
            for i in 0..ACROSS {
                let a = i + j * (ACROSS + 1);
                let b = a + ACROSS + 1;
                g.idx.extend([b, b + 1, a + 1, b, a + 1, a]);
            }
        }
        let c = 0xffffff | (surfaces::CLOTH + ((art / 2) << surfaces::LAYER_SHIFT));
        builder.append(&g, at.local, at.world, c, at.fixed, self.art.pixel);
        builder.uv.truncate(first);
        builder.uv.extend(uv);
        let (slope, cloth) = *self.breeze;
        if slope != Vec4::ZERO {
            for i in first..builder.pos.len() {
                let give = slope.dot(Vec3::from(builder.pos[i]).extend(1.));
                builder.kind[i][1] = -give.clamp(0., 1.5) - cloth;
            }
        }
    }

    /// Uma camada inteira da tira de superfícies numa chapa virada para `+z`, com o meio em
    /// `p`. Serve para o que é pintado, como o quadro de desafios.
    pub fn sheet(&mut self, parent: impl Into<At>, layer: u32, p: Vec3, size: Vec2) {
        const INSET: f32 = 0.004;
        if *self.scouting {
            return;
        }
        let at: At = parent.into();
        let cell = at.cell(at.world.transform_point3(p));
        let builder = self
            .batch
            .parts
            .entry((at.entity, Coat::Solid, cell))
            .or_default();
        builder.rig = Some(at.rig);
        builder.fixed = at.fixed;
        builder.preview = *self.preview;
        let first = builder.pos.len();
        let corners = [(0., 0.), (1., 0.), (0., 1.), (1., 1.)];
        let g = Geometry {
            pos: corners
                .map(|(x, y)| p + v((x - 0.5) * size.x, (0.5 - y) * size.y, 0.))
                .to_vec(),
            nor: vec![Vec3::Z; 4],
            fade: vec![1.; 4],
            idx: vec![2, 3, 1, 2, 1, 0],
        };
        let c = 0xffffff | (layer << surfaces::LAYER_SHIFT);
        builder.append(&g, at.local, at.world, c, at.fixed, self.art.pixel);
        builder.uv.truncate(first);
        let keep = |k: f32| k.clamp(INSET, 1. - INSET);
        builder.uv.extend(corners.map(|(x, y)| [keep(x), keep(y)]));
    }

    /// Coluna de terreno de 2 × 2 com topo em `top`. Só desenha as laterais
    /// abertas (norte, leste, sul, oeste), porque as outras nunca aparecem.
    pub fn column(
        &mut self,
        parent: impl Into<At>,
        faces: (u32, u32),
        top: Vec3,
        depth: f32,
        open: [bool; 4],
    ) {
        let drop = open.map(|o| if o { depth } else { 0. });
        self.tower(parent, faces, top, 1., drop, 0.);
    }

    /// Coluna de meio lado `half`. `drop` é quanto cada lateral fica à mostra, e
    /// zero a deixa fechada. `lip` é a faixa do alto que usa a cor do topo, como
    /// a grama que escorre sobre a terra.
    pub fn tower(
        &mut self,
        parent: impl Into<At>,
        (face, side): (u32, u32),
        top: Vec3,
        half: f32,
        drop: [f32; 4],
        lip: f32,
    ) {
        let at: At = parent.into();
        let cell = at.cell(at.world.transform_point3(top));
        let bevel = 0.05;
        let mut lid = Geometry::default();
        let mut wall = Geometry::default();
        // Bordas abertas recuam para o chanfro pegar luz.
        let inset = drop.map(|d| if d > 0. { bevel } else { 0. });
        let (z0, x1, z1, x0) = (
            -half + inset[0],
            half - inset[1],
            half - inset[2],
            -half + inset[3],
        );
        let grid = |a: f32, b: f32, i: u32| a + (b - a) * i as f32 / 2.;
        for i in 0..2 {
            for k in 0..2 {
                let (xa, xb) = (grid(x0, x1, i), grid(x0, x1, i + 1));
                let (za, zb) = (grid(z0, z1, k), grid(z0, z1, k + 1));
                lid.quad(
                    [v(xa, 0., zb), v(xb, 0., zb), v(xb, 0., za), v(xa, 0., za)],
                    Vec3::Y,
                );
            }
        }
        for (d, depth) in drop.into_iter().enumerate() {
            if depth <= 0. {
                continue;
            }
            let turn = yaw([PI, FRAC_PI_2, 0., -FRAC_PI_2][d]);
            // Vizinhos na ordem da face girada: esquerda e direita.
            let (l, r) = (inset[(d + 3) % 4], inset[(d + 1) % 4]);
            let corner = |x: f32, y: f32, z: f32| turn * v(x, y, z);
            lid.quad(
                [
                    corner(-half, -bevel, half),
                    corner(half, -bevel, half),
                    corner(half - r, 0., half - bevel),
                    corner(-half + l, 0., half - bevel),
                ],
                turn * v(0., 0.7, 0.7),
            );
            let strip = |g: &mut Geometry, from: f32, to: f32| {
                let steps = ((to - from) / 1.1).ceil().max(1.) as u32;
                for i in 0..2 {
                    for k in 0..steps {
                        let (xa, xb) = (grid(-half, half, i), grid(-half, half, i + 1));
                        let y = |k: u32| -from - (to - from) * k as f32 / steps as f32;
                        g.quad(
                            [
                                corner(xa, y(k + 1), half),
                                corner(xb, y(k + 1), half),
                                corner(xb, y(k), half),
                                corner(xa, y(k), half),
                            ],
                            turn * Vec3::Z,
                        );
                    }
                }
            };
            let seam = if lip > 0. {
                (bevel + lip).min(depth * 0.5)
            } else {
                bevel
            };
            if lip > 0. {
                strip(&mut lid, bevel, seam);
            }
            strip(&mut wall, seam, depth);
        }
        let shift = Affine3A::from_translation(top);
        let (local, world) = (at.local * shift, at.world * shift);
        let b = self
            .batch
            .parts
            .entry((at.entity, Coat::Solid, cell))
            .or_default();
        b.rig = Some(at.rig);
        b.fixed = at.fixed;
        let pixel = self.art.pixel;
        b.append(&lid, local, world, face, at.fixed, pixel);
        b.append(&wall, local, world, side, at.fixed, pixel);
    }

    /// Folha curva de água que corre, em fileiras da nascente ao pé. Cada ponto leva a
    /// própria espuma, de 0 a 1. A textura desce pelo comprimento da folha, e não pela
    /// altura, para a curva do alto não a esticar.
    pub fn stream(&mut self, parent: impl Into<At>, c: u32, rows: &[Vec<(Vec3, f32)>]) {
        if *self.scouting {
            return;
        }
        let at: At = parent.into();
        let wide = rows[0].len();
        let spot = |j: usize, i: usize| at.world.transform_point3(rows[j][i].0);
        let cell = at.cell(spot(rows.len() / 2, wide / 2));
        let b = self
            .batch
            .parts
            .entry((at.entity, Coat::Solid, cell))
            .or_default();
        b.rig = Some(at.rig);
        b.fixed = at.fixed;
        let [r, g, blue, _] = color(c).to_linear().to_f32_array();
        let base = b.pos.len() as u32;
        let mut run = 0.;
        for (j, row) in rows.iter().enumerate() {
            if j > 0 {
                run += rows[j - 1][wide / 2].0.distance(row[wide / 2].0);
            }
            for (i, (p, foam)) in row.iter().enumerate() {
                let across = rows[j][(i + 1).min(wide - 1)].0 - rows[j][i.saturating_sub(1)].0;
                let down = rows[(j + 1).min(rows.len() - 1)][i].0 - rows[j.saturating_sub(1)][i].0;
                let n = down.cross(across).normalize_or(Vec3::Y);
                b.pos.push(at.local.transform_point3(*p).to_array());
                b.nor.push(at.local.transform_vector3(n).to_array());
                if at.fixed {
                    b.spot.push((spot(j, i), at.world.transform_vector3(n)));
                }
                b.uv.push([p.x, run]);
                // Abaixo de -2 a camada da água é queda, e o resto é a espuma.
                b.kind.push([10., -2. - foam.clamp(0., 1.)]);
                b.lamp.push([0.; 4]);
                b.tint.push([r, g, blue, 0.55]);
            }
        }
        let wide = wide as u32;
        for j in 0..rows.len() as u32 - 1 {
            for i in 0..wide - 1 {
                let a = base + j * wide + i;
                b.idx
                    .extend([a, a + wide, a + wide + 1, a, a + wide + 1, a + 1]);
            }
        }
    }

    /// Face com recorte próprio da textura, para blocos e plantas. A tinta só
    /// escurece ou tinge, porque a camada já vem colorida.
    #[cfg(feature = "lab")]
    pub fn pane(&mut self, parent: impl Into<At>, tile: Tile, pane: &Pane) {
        let at: At = parent.into();
        let coat = if tile.cut { Coat::Cutout } else { Coat::Solid };
        let middle = pane.corner + (pane.right + pane.up) * 0.5;
        let cell = plot_of(at.world.transform_point3(middle).xz());
        let b = self.batch.parts.entry((at.entity, coat, cell)).or_default();
        b.rig = Some(at.rig);
        b.fixed = at.fixed;
        let [r, g, blue, _] = color(tile.tint).to_linear().to_f32_array();
        let (slope, cloth) = *self.breeze;
        let normal = at
            .local
            .transform_vector3(pane.normal)
            .normalize_or(Vec3::Y);
        let facing = at
            .world
            .transform_vector3(pane.normal)
            .normalize_or(Vec3::Y);
        let base = b.pos.len() as u32;
        let n = pane.cuts.max(1);
        for j in 0..=n {
            for i in 0..=n {
                let (x, y) = (i as f32 / n as f32, j as f32 / n as f32);
                let p = pane.corner + pane.right * x + pane.up * y;
                let spot = at.local.transform_point3(p);
                b.pos.push(spot.to_array());
                b.nor.push(normal.to_array());
                if at.fixed {
                    b.spot.push((at.world.transform_point3(p), facing));
                }
                // O giro troca os eixos dentro do ladrilho, sem espelhar.
                let (u, w) = match pane.turn % 4 {
                    0 => (x, 1. - y),
                    1 => (y, x),
                    2 => (1. - x, y),
                    _ => (1. - y, 1. - x),
                };
                let uv = pane.uv[0] + (pane.uv[1] - pane.uv[0]) * Vec2::new(u, w);
                b.uv.push(uv.to_array());
                let give = if slope == Vec4::ZERO {
                    0.
                } else {
                    -slope.dot(spot.extend(1.)).clamp(0., 1.5) - cloth
                };
                b.kind.push([tile.layer as f32, give]);
                b.lamp.push([0.; 4]);
                b.tint.push([r, g, blue, 0.]);
            }
        }
        for j in 0..n {
            for i in 0..n {
                let a = base + i + j * (n + 1);
                let c = a + n + 1;
                b.idx.extend([a, a + 1, c + 1, a, c + 1, c]);
            }
        }
    }

    pub fn ring(&mut self, parent: impl Into<At>, c: u32, p: Vec3, d: f32) {
        self.part(parent, Hoop, c, p, v(d, d, 1.), pitch(-FRAC_PI_2));
    }

    /// Brilho falso, voltado para a câmera. Substitui o bloom nas opções baixas.
    pub fn halo(&mut self, parent: impl Into<At>, c: u32, p: Vec3, d: f32) {
        self.part(
            parent,
            Halo,
            (c & 0xffffff) | GLASS | GLOW,
            p,
            Vec3::splat(d),
            yaw(self.art.eye) * pitch(-crate::game::camera::TILT),
        );
    }

    /// Peça com entidade própria e malha unitária compartilhada, para efeitos
    /// que mudam de escala ou posição todo quadro.
    pub fn solo(
        &mut self,
        parent: impl Into<At>,
        shape: Shape,
        c: u32,
        p: Vec3,
        s: Vec3,
        rot: Quat,
    ) -> Entity {
        let at: At = parent.into();
        if *self.scouting || *self.least > 0. {
            return at.entity;
        }
        let mesh = match self.art.solos.get(&(shape, c)) {
            Some(mesh) => mesh.clone(),
            None => {
                let mut b = Builder::default();
                b.append(
                    &self.art.shapes[shape as usize],
                    Affine3A::IDENTITY,
                    Affine3A::IDENTITY,
                    c,
                    false,
                    self.art.pixel,
                );
                let mesh = self.meshes.add(b.mesh().0);
                self.art.solos.insert((shape, c), mesh.clone());
                mesh
            }
        };
        let material = if c & GLASS != 0 {
            &self.art.glass
        } else {
            &self.art.opaque
        };
        let step = at.local * Affine3A::from_scale_rotation_translation(s, rot, p);
        self.commands
            .spawn((
                ChildOf(at.entity),
                RenderLayers::layer(usize::from(*self.preview)),
                Mesh3d(mesh),
                MeshMaterial3d(material.clone()),
                Transform::from_matrix(Mat4::from(step)),
                Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5)),
                NotShadowCaster,
                MeshTag::default(),
            ))
            .id()
    }

    /// Luz de cenário. Vai para os vértices, não para a GPU.
    pub fn lamp(&mut self, parent: impl Into<At>, at: Vec3, c: u32, lumens: f32, flicker: f32) {
        let parent = parent.into();
        if parent.plot.is_some() || *self.least > 0. {
            // O pedaço já sabe as lâmpadas que tem, e maquete não ilumina o mundo.
            return;
        }
        let lamp = Lamp {
            at: parent.world.transform_point3(at),
            color: Vec3::from_array(color(c).to_linear().to_f32_array_no_alpha())
                * (lumens * 2.0e-5),
            range: 7.5,
            flicker,
        };
        if !*self.scouting {
            self.batch.lamps.push(lamp);
        }
        self.lamps.add(lamp);
    }

    pub fn shade(&mut self, f: impl Fn(Vec3, Vec3) -> f32 + Send + Sync + 'static) {
        self.batch.shade = Some(Arc::new(f));
    }

    /// Fecha as malhas acumuladas. Todo sistema que pinta chama no fim.
    pub fn flush(&mut self) {
        let batch = std::mem::take(&mut *self.batch);
        for ((parent, coat, _), mut b) in batch.parts {
            if b.idx.is_empty() {
                continue;
            }
            if b.fixed {
                b.bake(&batch.lamps, batch.shade.as_ref());
                b.sort();
            }
            let (fixed, preview, rig) = (b.fixed, b.preview, b.rig);
            let (mesh, aabb) = b.mesh();
            let glass = coat == Coat::Glass;
            let material = match coat {
                Coat::Solid if preview => self.art.still.as_ref().unwrap_or(&self.art.opaque),
                Coat::Solid => &self.art.opaque,
                Coat::Glass => &self.art.glass,
                #[cfg(feature = "lab")]
                Coat::Cutout => &self.art.cutout,
            };
            let mut e = self.commands.spawn((
                ChildOf(parent),
                RenderLayers::layer(usize::from(preview)),
                Mesh3d(self.meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                aabb,
                Transform::default(),
                MeshTag::default(),
            ));
            // A sombra não conhece os furos e sairia quadrada.
            if coat != Coat::Solid {
                e.insert(NotShadowCaster);
            }
            if preview {
                e.insert(NoFrustumCulling);
            }
            if let Some(rig) = rig
                && (coat == Coat::Solid || glass && !(fixed && rig == parent))
            {
                e.insert(Skin(rig));
            }
        }
    }

    pub fn gem(&mut self, parent: impl Into<At>, c: u32, p: Vec3, s: f32) -> At {
        let root = self.group(parent, p, Quat::IDENTITY);
        for sign in [-1., 1.] {
            self.part(
                root,
                Point,
                c | GLOW,
                v(0., sign * s * 0.39, 0.),
                v(s, s * 0.78, s),
                if sign < 0. {
                    pitch(PI) * yaw(PI)
                } else {
                    Quat::IDENTITY
                },
            );
        }
        self.piece(
            root,
            Column,
            GOLD,
            Vec3::ZERO,
            v(s * 1.02, s * 0.11, s * 1.02),
        );
        self.halo(root, c, Vec3::ZERO, s * 3.4);
        root
    }
}

impl Builder {
    fn append(
        &mut self,
        g: &Geometry,
        local: Affine3A,
        world: Affine3A,
        c: u32,
        fixed: bool,
        pixel: bool,
    ) {
        let base = self.pos.len() as u32;
        let normals = world.matrix3.inverse().transpose();
        let local_normals = local.matrix3.inverse().transpose();
        let mirrored = local.matrix3.determinant() < 0.;
        let layer = ((c >> surfaces::LAYER_SHIFT) & 31) as usize;
        let span = if pixel { 1. } else { surfaces::SPAN[layer] };
        let luminous = c & GLOW != 0;
        let [r, gr, b, _] = color(c).to_linear().to_f32_array();
        let emission = match (luminous, layer) {
            (false, _) => 0.,
            (true, 0) => 1.7,
            (true, 9) => 2.6,
            (true, 10) => 0.35,
            _ => 1.6,
        };
        let liquid = matches!(layer, 9 | 10);
        let glass = c & GLASS != 0;
        for (i, p) in g.pos.iter().enumerate() {
            let at = local.transform_point3(*p);
            let nor =
                Vec3::from(local_normals * bevy::math::Vec3A::from(g.nor[i])).normalize_or(Vec3::Y);
            self.pos.push(at.to_array());
            self.nor.push(nor.to_array());
            // Projeção plana pelo eixo dominante, em escala do mundo.
            let (q, n) = if fixed {
                (
                    world.transform_point3(*p),
                    Vec3::from(normals * bevy::math::Vec3A::from(g.nor[i])),
                )
            } else {
                (at, nor)
            };
            if fixed {
                self.spot.push((q, n.normalize_or(Vec3::Y)));
            }
            let a = n.abs();
            let uv = if a.y >= a.x && a.y >= a.z {
                Vec2::new(q.x, q.z)
            } else if a.x > a.z {
                Vec2::new(q.z, -q.y)
            } else {
                Vec2::new(q.x, -q.y)
            };
            self.uv.push((uv / span).to_array());
            self.kind.push([
                layer as f32,
                if glass {
                    (0.4 * g.fade[i]).max(0.002)
                } else if liquid {
                    -1.
                } else {
                    0.
                },
            ]);
            self.lamp.push([0.; 4]);
            self.tint.push([r, gr, b, emission]);
        }
        for t in g.idx.as_chunks::<3>().0 {
            let t = if mirrored {
                [t[0], t[2], t[1]]
            } else {
                [t[0], t[1], t[2]]
            };
            self.idx.extend(t.map(|i| base + i));
        }
    }

    fn bake(&mut self, lamps: &[Lamp], shade: Option<&Shade>) {
        for i in 0..self.pos.len() {
            if self.tint[i][3] > 1. {
                continue;
            }
            let (at, n) = self.spot[i];
            if let Some(shade) = shade {
                let k = shade(at, n);
                for c in &mut self.tint[i][..3] {
                    *c *= k;
                }
            }
            let mut sum = Vec3::ZERO;
            let mut flick = 0.;
            for l in lamps {
                let reach = l.reach(at);
                if reach <= 0. {
                    continue;
                }
                let dir = (l.at - at).normalize_or(Vec3::Y);
                let lit = l.color * reach * (0.22 + 0.78 * n.dot(dir).max(0.));
                flick += lit.element_sum() * l.flicker;
                sum += lit;
            }
            let total = sum.element_sum();
            self.lamp[i] = [
                sum.x,
                sum.y,
                sum.z,
                if total > 0.001 { flick / total } else { 0. },
            ];
        }
    }

    /// Com a câmera em ângulo fixo, desenhar da frente para o fundo faz o teste
    /// de profundidade descartar cedo o que está encoberto.
    fn sort(&mut self) {
        let eye = billboard() * Vec3::Z;
        let mut tris: Vec<([u32; 3], f32)> = self
            .idx
            .as_chunks::<3>()
            .0
            .iter()
            .map(|t| {
                let depth: f32 = t.iter().map(|&i| self.spot[i as usize].0.dot(eye)).sum();
                ([t[0], t[1], t[2]], depth)
            })
            .collect();
        tris.sort_unstable_by(|a, b| b.1.total_cmp(&a.1));
        self.idx = tris.into_iter().flat_map(|t| t.0).collect();
    }

    fn mesh(self) -> (Mesh, Aabb) {
        let aabb = Aabb::enclosing(self.pos.iter().map(|p| Vec3::from(*p))).unwrap_or_default();
        let mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.kind)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.lamp)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.tint)
        .with_inserted_indices(Indices::U32(self.idx));
        (mesh, aabb)
    }
}
