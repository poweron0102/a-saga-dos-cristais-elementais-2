//! O vale visto dos dois mirantes: o céu, as serras, a mata que vai do cinza ao verde, a
//! cidade sem uma luz e o mar de nuvens que esconde o pé da montanha.
//!
//! Fica longe demais para o terreno do jogo, então é um cenário à parte. O relevo e a cor
//! de cada lugar vêm nas malhas, montadas fora do quadro, e `vista.wesl` pinta o detalhe
//! e a luz. Só existe enquanto há um mirante, e só aparece com a câmera virada. A conta
//! daqui é a do olho: `x` para a direita, `y` para cima e `-z` para a frente, com o olho
//! no zero.
//!
//! O menu principal usa o mesmo vale, noutra hora: a cidade de antes da catástrofe, com as
//! janelas acesas e os quatro cristais inteiros.
mod city;
mod clay;
mod valley;

use super::{Stage, camera, ground};
use crate::game::{
    camera::MainCamera,
    prologue::sculpt::MARGIN,
    rules::land::SCALE,
    visuals::{
        art::{Art, color, yaw},
        scene::Title,
        surfaces::{Gloss, noise},
    },
};
use bevy::{
    asset::embedded_asset,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
    tasks::{AsyncComputeTaskPool, Task, futures::check_ready},
};
use clay::Clay;

/// O que `vista.wesl` pinta em cada malha. O número é o que ele espera.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part {
    Land = 0,
    City = 1,
    Sky = 2,
    Cloud = 3,
    /// O clarão em volta de um cristal vivo e a luz que sobe dele.
    Glow = 4,
}

/// A hora e o lugar, como `vista.wesl` os lê.
#[derive(ShaderType, Debug, Clone)]
struct Hour {
    /// O olho, e em `w` a altura do mar de nuvens a partir dele.
    eye: Vec4,
    /// A direita e a frente do quadro, no mundo.
    right: Vec4,
    ahead: Vec4,
    /// De onde vem a luz, no mundo.
    from: Vec4,
    sun: Vec4,
    shade: Vec4,
    low: Vec4,
    middle: Vec4,
    high: Vec4,
    blush: Vec4,
    abyss: Vec4,
    /// Quanto o vale está abaixo do olho, até onde ele vai, quanto é maior que o do
    /// passo, e 1 se é noite.
    shape: Vec4,
    /// Em `x`, qual [`Part`] é esta. Em `y`, 1 se a cidade está viva.
    part: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Air {
    #[uniform(0)]
    hour: Hour,
    /// A tira pintada do jogo.
    #[texture(1, dimension = "2d_array")]
    #[sampler(2)]
    sheet: Handle<Image>,
    /// Nuvem ou clarão, que deixa ver o que está atrás.
    cloud: bool,
}

impl Material for Air {
    fn vertex_shader() -> ShaderRef {
        Self::fragment_shader()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://a_saga_dos_cristais_elementais_2/game/prologue/view/vista.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.cloud {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }
    /// O olho fica no meio da nuvem, e ela seria pintada por último, por cima dos vidros
    /// da montanha.
    fn depth_bias(&self) -> f32 {
        if self.cloud { -10_000. } else { 0. }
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
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "vista.wesl");
    app.add_plugins(MaterialPlugin::<Air>::default());
}

/// O vale que está no mundo, e se é o do fim.
#[derive(Component)]
pub struct Valley(bool);

/// O vale atrás do menu principal.
#[derive(Component)]
pub struct Backdrop;

/// Quanto o vale do menu se vira, para a cidade aparecer entre os dois heróis.
const ASIDE: f32 = -0.06;

/// Monta o vale do menu fora do quadro e o põe no lugar quando fica pronto. O véu escuro
/// do menu cobre a espera.
pub fn backdrop(
    mut commands: Commands,
    title: Option<Single<Entity, With<Title>>>,
    camera: Single<&Transform, With<MainCamera>>,
    (mut meshes, mut paints): (ResMut<Assets<Mesh>>, ResMut<Assets<Air>>),
    (art, glosses): (Res<Art>, Res<Assets<Gloss>>),
    standing: Query<(), With<Backdrop>>,
    mut making: Local<Option<Task<Vec<(Part, Mesh)>>>>,
) {
    let Some(title) = title.filter(|_| standing.is_empty()) else {
        *making = None;
        return;
    };
    let scene = Scene::title();
    let task = making.get_or_insert_with(|| {
        let scene = scene.clone();
        AsyncComputeTaskPool::get().spawn(async move { scene.sculpt() })
    });
    let Some(sheet) = glosses.get(&art.opaque).map(|m| m.sheet.clone()) else {
        return;
    };
    let Some(parts) = check_ready(task) else {
        return;
    };
    *making = None;
    let place = Transform::from_translation(camera.translation).with_rotation(yaw(ASIDE));
    let root = commands
        .spawn((Backdrop, ChildOf(*title), place, Visibility::default()))
        .id();
    lay(
        &mut commands,
        &mut meshes,
        &mut paints,
        root,
        &scene,
        place,
        sheet,
        parts,
    );
}

/// Põe as malhas prontas embaixo de `root`, vistas de `place`.
#[allow(clippy::too_many_arguments)]
fn lay(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    paints: &mut Assets<Air>,
    root: Entity,
    scene: &Scene,
    place: Transform,
    sheet: Handle<Image>,
    parts: Vec<(Part, Mesh)>,
) {
    for (part, mesh) in parts {
        commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paints.add(Air {
                hour: scene.hour(part, place.translation, place.rotation),
                sheet: sheet.clone(),
                cloud: matches!(part, Part::Cloud | Part::Glow),
            })),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

/// As malhas a caminho, e de que mirante são.
type Making = Option<(bool, Task<Vec<(Part, Mesh)>>)>;

/// Monta o vale quando o roteiro marca um mirante, e o mostra com a câmera virada. O
/// roteiro marca bem antes de a câmera virar, e as malhas ficam prontas nesse meio tempo.
pub fn unroll(
    mut commands: Commands,
    stage: Res<Stage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Air>>,
    (art, glosses): (Res<Art>, Res<Assets<Gloss>>),
    mut old: Query<(Entity, &Valley, &mut Visibility)>,
    mut making: Local<Making>,
) {
    let now = {
        let g = stage.game();
        g.vista.map(|v| {
            // A névoa de lá, e não a de onde a dupla está agora.
            let z = v.posts[0].y * SCALE - MARGIN as f32;
            (v.last, camera::lookout(&g, &v), ground::climate(&g, z, 0.))
        })
    };
    let mut standing = false;
    for (e, valley, mut seen) in &mut old {
        if now.is_none_or(|n| n.0 != valley.0) {
            commands.entity(e).despawn();
            continue;
        }
        standing = true;
        seen.set_if_neq(if stage.swing > 0. {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let Some((last, eye, mood)) = now.filter(|_| !standing) else {
        // Largar a tarefa a cancela.
        *making = None;
        return;
    };
    // A névoa do terreno já é cheia sete blocos abaixo do chão.
    let mist = mood.level - 6.8 - eye.translation.y;
    let scene = Scene::new(last, mood.abyss.truncate(), mist);
    if making.as_ref().is_none_or(|m| m.0 != last) {
        let scene = scene.clone();
        let task = AsyncComputeTaskPool::get().spawn(async move { scene.sculpt() });
        *making = Some((last, task));
    }
    let Some(sheet) = glosses.get(&art.opaque).map(|m| m.sheet.clone()) else {
        return;
    };
    let Some(parts) = making.as_mut().and_then(|m| check_ready(&mut m.1)) else {
        return;
    };
    *making = None;
    let turn = yaw(camera::turn(1.));
    let place = Transform::from_translation(eye.translation).with_rotation(turn);
    let root = commands
        .spawn((Valley(last), ChildOf(stage.root), place, Visibility::Hidden))
        .id();
    lay(
        &mut commands,
        &mut meshes,
        &mut paints,
        root,
        &scene,
        place,
        sheet,
        parts,
    );
}

fn ink(c: u32) -> Vec3 {
    color(c).to_linear().to_vec3()
}
fn smooth(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
/// Sorteio de 0 a 1 que é sempre o mesmo para a mesma casa.
fn dice(x: i32, y: i32) -> f32 {
    (noise(x, y) % 4096) as f32 / 4095.
}

/// Uma vista: distâncias em blocos a partir do olho, e as cores da hora.
#[derive(Clone)]
struct Scene {
    night: bool,
    /// A cidade de antes: janelas acesas, cristais inteiros e com luz.
    alive: bool,
    /// Quanto o vale está abaixo do olho.
    drop: f32,
    /// A cidade: para a direita e para a frente.
    city: Vec2,
    /// Até onde a cidade secou o mato.
    blight: f32,
    /// Onde o chão do vale começa, e onde as serras tomam conta.
    reach: (f32, f32),
    /// O céu: no horizonte, logo acima e no alto. E o clarão de um lado.
    low: Vec3,
    middle: Vec3,
    high: Vec3,
    blush: Vec3,
    /// A luz da hora, no claro e na sombra, e de onde ela vem.
    sun: Vec3,
    shade: Vec3,
    from: Vec3,
    /// A cor da névoa do terreno, e a altura dela.
    abyss: Vec3,
    mist: f32,
}

impl Scene {
    fn new(last: bool, abyss: Vec3, mist: f32) -> Self {
        if last {
            Self {
                night: true,
                alive: false,
                drop: 185.,
                city: Vec2::new(98., 1090.),
                blight: 900.,
                reach: (300., 2300.),
                low: ink(0x9a6f98) * 0.9,
                middle: ink(0x4c4c88) * 0.8,
                high: ink(0x141b3c) * 0.8,
                blush: ink(0xd0705c) * 0.85,
                sun: ink(0xa6bbf6) * 0.95,
                shade: ink(0x5a60ac) * 0.52,
                from: Vec3::new(-0.62, 0.5, 0.3).normalize(),
                abyss,
                mist,
            }
        } else {
            Self {
                night: false,
                alive: false,
                drop: 92.,
                city: Vec2::new(92., 780.),
                blight: 560.,
                reach: (150., 1400.),
                low: ink(0xf8d9b0) * 1.2,
                middle: ink(0xa9c4e6) * 1.15,
                high: ink(0x5f95d2) * 1.1,
                blush: ink(0xffb469) * 1.5,
                sun: ink(0xffe0b8) * 1.75,
                shade: ink(0x86a4e4) * 0.62,
                from: Vec3::new(0.78, 0.48, 0.3).normalize(),
                abyss,
                mist,
            }
        }
    }

    /// O fim da tarde do menu: o relevo do passo, com o céu já escuro no alto.
    fn title() -> Self {
        Self {
            night: true,
            alive: true,
            low: ink(0xffa877) * 1.12,
            middle: ink(0xa864a4) * 0.9,
            high: ink(0x232a66) * 0.85,
            blush: ink(0xff8250) * 1.35,
            sun: ink(0xffb98c) * 1.05,
            shade: ink(0x6f74c8) * 0.62,
            from: Vec3::new(0.72, 0.42, 0.42).normalize(),
            // Tudo cinza até a cidade é coisa da catástrofe.
            blight: 560.,
            ..Self::new(false, ink(0x6d5a9c) * 0.75, -9.)
        }
    }

    /// Quanto este vale é maior que o do passo.
    fn big(&self) -> f32 {
        self.drop / 92.
    }

    fn hour(&self, part: Part, eye: Vec3, turn: Quat) -> Hour {
        let c = |c: Vec3| c.extend(1.);
        Hour {
            eye: eye.extend(self.mist),
            right: (turn * Vec3::X).extend(0.),
            ahead: (turn * Vec3::NEG_Z).extend(0.),
            from: (turn * self.from).extend(0.),
            sun: c(self.sun),
            shade: c(self.shade),
            low: c(self.low),
            middle: c(self.middle),
            high: c(self.high),
            blush: c(self.blush),
            abyss: c(self.abyss),
            shape: Vec4::new(
                self.drop,
                self.reach.1,
                self.big(),
                f32::from(u8::from(self.night)),
            ),
            part: Vec4::new(part as u8 as f32, f32::from(u8::from(self.alive)), 0., 0.),
        }
    }

    fn sculpt(&self) -> Vec<(Part, Mesh)> {
        let made = |part: Part, build: &dyn Fn(&mut Clay)| {
            let mut clay = Clay::default();
            build(&mut clay);
            (part, clay.mesh())
        };
        let mut all = vec![
            made(Part::Land, &|c| self.ground(c)),
            made(Part::City, &|c| self.citadel(c)),
            made(Part::Sky, &|c| self.dome(c)),
            made(Part::Cloud, &|c| self.clouds(c)),
        ];
        if self.alive {
            all.push(made(Part::Glow, &|c| self.shine(c)));
        }
        all
    }
}
