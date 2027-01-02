//! O vale visto dos dois mirantes: o céu, as serras, a mata que vai do cinza ao verde, a
//! cidade sem uma luz e o mar de nuvens que esconde o pé da montanha. A cidade é a própria
//! em que se anda depois, em maquete.
//!
//! Fica longe demais para o terreno do jogo, então é um cenário à parte. O relevo e a cor
//! de cada lugar vêm nas malhas, montadas fora do quadro, e `vista.wesl` pinta o detalhe
//! e a luz. Só existe enquanto há um mirante, e só aparece com a câmera virada. A conta
//! daqui é a do olho: `x` para a direita, `y` para cima e `-z` para a frente, com o olho
//! no zero.
//!
//! A praça da cidade usa o mesmo vale por trás da torre do relógio: o céu, a mata e as
//! serras aparecem quando a câmera ergue o olhar, e ninguém vê onde o mapa acaba.
//!
//! O menu principal usa o mesmo vale, noutra hora: a cidade de antes da catástrofe, com as
//! janelas acesas e os quatro cristais inteiros.
mod city;
mod clay;
mod valley;

use super::{
    Stage, camera,
    ground::{self, Maquette},
};
use crate::game::{
    camera::MainCamera,
    prologue::{city as citadel, rooms::Map, sculpt::MARGIN},
    rules::land::SCALE,
    visuals::{
        art::{Art, Painter, color, yaw},
        scene::Title,
        surfaces::{Gloss, noise},
    },
};
use bevy::{
    asset::embedded_asset,
    camera::{primitives::Aabb, visibility::NoFrustumCulling},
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
    /// Em `x`, qual [`Part`] é esta.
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
    /// O que ela pinta, que diz a ordem.
    part: Part,
}

impl Material for Air {
    fn vertex_shader() -> ShaderRef {
        Self::fragment_shader()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://a_saga_dos_cristais_elementais_2/game/prologue/view/vista.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        match self.part {
            Part::Land | Part::City => AlphaMode::Opaque,
            // Nuvem e clarão deixam ver o que está atrás. O céu é cheio, mas pintado depois
            // do chão ele só gasta onde aparece.
            Part::Sky | Part::Cloud | Part::Glow => AlphaMode::Blend,
        }
    }
    /// O olho fica no meio da nuvem, e ela seria pintada por último, por cima dos vidros
    /// da montanha.
    fn depth_bias(&self) -> f32 {
        match self.part {
            Part::Land | Part::City => 0.,
            Part::Sky => -20_000.,
            Part::Cloud | Part::Glow => -10_000.,
        }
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

/// O vale atrás da praça da cidade, e quantos Veios estavam soltos quando foi feito.
#[derive(Component)]
pub struct Horizon(usize);

/// Quanto o vale do menu se vira, para a cidade aparecer entre os dois heróis.
const ASIDE: f32 = -0.06;

/// Monta o vale do menu fora do quadro e o põe no lugar quando fica pronto. O véu escuro
/// do menu cobre a espera.
pub fn backdrop(
    mut p: Painter,
    title: Option<Single<Entity, With<Title>>>,
    camera: Single<&Transform, With<MainCamera>>,
    mut paints: ResMut<Assets<Air>>,
    glosses: Res<Assets<Gloss>>,
    standing: Query<(), With<Backdrop>>,
    mut making: Local<Option<Task<Vec<(Part, Mesh)>>>>,
) {
    let Some(title) = title.filter(|_| standing.is_empty()) else {
        *making = None;
        return;
    };
    let scene = Scene::title();
    let task = making.get_or_insert_with(|| {
        let (scene, city) = (scene.clone(), ground::maquette(&mut p, true));
        AsyncComputeTaskPool::get().spawn(async move { scene.sculpt(Some(&city)) })
    });
    let Some(sheet) = glosses.get(&p.art.opaque).map(|m| m.sheet.clone()) else {
        return;
    };
    let Some(parts) = check_ready(task) else {
        return;
    };
    *making = None;
    let place = Transform::from_translation(camera.translation).with_rotation(yaw(ASIDE));
    let root = p
        .commands
        .spawn((Backdrop, ChildOf(*title), place, Visibility::default()))
        .id();
    lay(
        &mut p.commands,
        &mut p.meshes,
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
        let bounds = mesh
            .attribute(Mesh::ATTRIBUTE_POSITION)
            .and_then(|p| p.as_float3())
            .and_then(|p| Aabb::enclosing(p.iter().map(|p| Vec3::from(*p))));
        let mut piece = commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(paints.add(Air {
                hour: scene.hour(part, place.translation, place.rotation),
                sheet: sheet.clone(),
                part,
            })),
            NotShadowCaster,
            NotShadowReceiver,
        ));
        // O céu e as nuvens estão em volta do olho, e sempre aparecem.
        match bounds.filter(|_| part == Part::Land) {
            Some(bounds) => piece.insert(bounds),
            None => piece.insert(NoFrustumCulling),
        };
    }
}

/// As malhas a caminho, e de que mirante são.
type Making = Option<(bool, Parts)>;
type Parts = Task<Vec<(Part, Mesh)>>;

/// Monta o vale quando o roteiro marca um mirante, e o mostra com a câmera virada. O
/// roteiro marca bem antes de a câmera virar, e as malhas ficam prontas nesse meio tempo.
pub fn unroll(
    mut p: Painter,
    stage: Res<Stage>,
    mut paints: ResMut<Assets<Air>>,
    glosses: Res<Assets<Gloss>>,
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
            p.commands.entity(e).despawn();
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
        let (scene, city) = (scene.clone(), ground::maquette(&mut p, false));
        let task = AsyncComputeTaskPool::get().spawn(async move { scene.sculpt(Some(&city)) });
        *making = Some((last, task));
    }
    let Some(sheet) = glosses.get(&p.art.opaque).map(|m| m.sheet.clone()) else {
        return;
    };
    let Some(parts) = making.as_mut().and_then(|m| check_ready(&mut m.1)) else {
        return;
    };
    *making = None;
    let turn = yaw(camera::turn(1.));
    let place = Transform::from_translation(eye.translation).with_rotation(turn);
    let root = p
        .commands
        .spawn((Valley(last), ChildOf(stage.root), place, Visibility::Hidden))
        .id();
    lay(
        &mut p.commands,
        &mut p.meshes,
        &mut paints,
        root,
        &scene,
        place,
        sheet,
        parts,
    );
}

/// Em quantas fatias o vale da praça se parte.
const SLICES: usize = 9;

/// Para onde o vale da praça olha. Fica entre o giro de sempre e o da câmera erguida, para
/// não faltar chão de nenhum lado no meio da volta.
const PLAZA: f32 = 0.2;

/// Monta o vale da praça assim que a dupla chega à cidade, e só o mostra com o olhar
/// erguido: no quadro de sempre a câmera não alcança o horizonte.
pub fn horizon(
    mut commands: Commands,
    stage: Res<Stage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Air>>,
    (art, glosses): (Res<Art>, Res<Assets<Gloss>>),
    mut old: Query<(Entity, &Horizon, &mut Visibility)>,
    mut making: Local<Option<(usize, Parts)>>,
) {
    let now = {
        let g = stage.game();
        let freed = g.kit.freed.iter().filter(|f| **f).count();
        (g.map() == Map::City).then_some(freed)
    };
    let mut standing = false;
    for (e, horizon, mut seen) in &mut old {
        if now != Some(horizon.0) {
            commands.entity(e).despawn();
            continue;
        }
        standing = true;
        seen.set_if_neq(if stage.gaze > 0.004 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let Some(freed) = now.filter(|_| !standing) else {
        *making = None;
        return;
    };
    let scene = Scene::plaza(freed as f32 / 4.);
    if making.as_ref().is_none_or(|m| m.0 != freed) {
        let scene = scene.clone();
        let task = AsyncComputeTaskPool::get().spawn(async move { scene.sculpt(None) });
        *making = Some((freed, task));
    }
    let Some(sheet) = glosses.get(&art.opaque).map(|m| m.sheet.clone()) else {
        return;
    };
    let Some(parts) = making.as_mut().and_then(|m| check_ready(&mut m.1)) else {
        return;
    };
    *making = None;
    let place =
        Transform::from_translation(camera::belvedere(citadel::square())).with_rotation(yaw(PLAZA));
    let root = commands
        .spawn((
            Horizon(freed),
            ChildOf(stage.root),
            place,
            Visibility::Hidden,
        ))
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
    /// Visto de dentro da cidade: ela e as nuvens embaixo do olho não entram.
    inside: bool,
    /// Quanto o vale abre para os lados, por bloco para a frente.
    open: f32,
    /// Altura das encostas dos lados e quanto verde há longe da cidade, de 0 a 1.
    flank: f32,
    green: f32,
    /// Quanto o verde já chegou perto da cidade.
    spring: f32,
    /// Quanto os blocos e as árvores crescem em relação aos do mirante.
    grain: f32,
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
                inside: false,
                open: valley::OPEN,
                flank: 1.,
                green: 1.,
                spring: 0.,
                grain: 1.,
                drop: 185.,
                city: Vec2::new(140., 1090.),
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
                inside: false,
                open: valley::OPEN,
                flank: 1.,
                green: 1.,
                spring: 0.,
                grain: 1.,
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
            // Mais longe que no passo, para os quatro cristais caberem entre os dois heróis.
            city: Vec2::new(144., 1130.),
            low: ink(0xffa877) * 1.12,
            middle: ink(0xa864a4) * 0.9,
            high: ink(0x232a66) * 0.85,
            blush: ink(0xff8250) * 1.35,
            sun: ink(0xffb98c) * 1.05,
            shade: ink(0x6f74c8) * 0.62,
            from: Vec3::new(0.72, 0.42, 0.42).normalize(),
            // O mato cinza em volta da cidade é coisa da catástrofe.
            spring: 0.7,
            ..Self::new(false, ink(0x6d5a9c) * 0.75, -13.)
        }
    }

    /// O vale visto da praça do relógio. `life` vai de 0, com os quatro Veios presos e o céu
    /// fechado, a 1, com todos soltos.
    fn plaza(life: f32) -> Self {
        let of = |gray: u32, blue: u32| ink(gray).lerp(ink(blue), life);
        let sun = Quat::from_rotation_y(ground::SUN - PLAZA) * Vec3::new(-6., 10., -4.);
        Self {
            inside: true,
            open: 0.95,
            flank: 0.42,
            green: 0.5 + 0.5 * life,
            spring: 0.7 * life,
            grain: 1.6,
            drop: 58.,
            city: Vec2::new(18., 92.),
            blight: 560.,
            reach: (128., 1300.),
            low: of(0xd9d0c6, 0xf8e3c4) * 1.05,
            middle: of(0xa4abb9, 0xa9c9ec) * 1.02,
            high: of(0x727c92, 0x5f95d2),
            blush: of(0xe4c3a0, 0xffc98a) * (1. + 0.3 * life),
            sun: of(0xe6dccb, 0xffe9c8) * (1.05 + 0.5 * life),
            shade: of(0x8a93ad, 0x86a4e4) * 0.66,
            from: sun.normalize(),
            ..Self::new(false, of(0xa2a7b4, 0xa9c4e6), -52.)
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
            part: Vec4::new(part as u8 as f32, 0., 0., 0.),
        }
    }

    /// As malhas do vale. A cidade só entra nas vistas de fora dela, e vem em maquete.
    fn sculpt(&self, city: Option<&Maquette>) -> Vec<(Part, Mesh)> {
        let made = |part: Part, build: &dyn Fn(&mut Clay)| {
            let mut clay = Clay::default();
            build(&mut clay);
            (part, clay.mesh())
        };
        let mut all = vec![
            made(Part::Sky, &|c| self.dome(c)),
            made(Part::Cloud, &|c| self.clouds(c)),
        ];
        if self.inside {
            // Da praça só se vê um pedaço do vale de cada vez. Cada fatia é uma malha, e a que
            // está fora do quadro não gasta nada.
            let mut slices: [Clay; SLICES] = default();
            self.ground(&mut slices);
            all.extend(slices.map(|c| (Part::Land, c.mesh())));
        } else {
            all.push(made(Part::Land, &|c| self.ground(std::slice::from_mut(c))));
        }
        if let Some(city) = city {
            all.push(made(Part::City, &|c| self.citadel(c, city)));
        }
        if self.alive {
            all.push(made(Part::Glow, &|c| self.shine(c)));
        }
        all
    }
}
