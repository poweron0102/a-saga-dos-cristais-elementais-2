//! Câmera compartilhada, escala de resolução e efeitos de tela.
use super::{
    GameState, PlayState,
    bosses::{BossCue, Mind},
    enemies::{Enemy, Fallen, Kind},
    ground,
    hazards::Strike,
    heroes::{Hero, survival::Vitality},
    settings::Settings,
};
use bevy::{
    anti_alias::fxaa::Fxaa,
    camera::{Hdr, RenderTarget, ScalingMode},
    core_pipeline::tonemapping::Tonemapping,
    light::{ShadowFilteringMethod, cluster::ClusterConfig},
    post_process::bloom::Bloom,
    prelude::*,
    render::render_resource::TextureFormat,
};

#[derive(Component)]
pub struct MainCamera;

pub const ANGLE: f32 = 0.64;
/// Inclinação para baixo, vinda da razão entre altura e recuo da câmera.
pub const TILT: f32 = 0.726_642_3;

pub fn relative(axis: Vec2) -> Vec2 {
    Vec2::from_angle(-ANGLE).rotate(Vec2::new(axis.x, -axis.y))
}

pub fn ortho(height: f32) -> Projection {
    Projection::Orthographic(OrthographicProjection {
        scaling_mode: ScalingMode::FixedVertical {
            viewport_height: height,
        },
        ..OrthographicProjection::default_3d()
    })
}

/// Tremor de impacto. Decai sozinho.
#[derive(Resource, Default)]
pub struct Shake(pub f32);

/// Enquadramento pedido por uma cena. Sem ele, a câmera segue a dupla.
#[derive(Resource, Default)]
pub struct Framing(pub Option<(Vec2, f32)>);

pub struct CameraPlugin;
impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Shake>()
            .init_resource::<Framing>()
            .add_systems(
                OnEnter(GameState::MainMenu),
                (setup.run_if(run_once), title).chain(),
            )
            .add_systems(OnEnter(GameState::Playing), reset)
            .add_systems(
                Update,
                (drama, follow).chain().run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                OnExit(GameState::Playing),
                |mut time: ResMut<Time<Virtual>>| {
                    time.set_relative_speed(1.);
                },
            )
            .add_systems(PostUpdate, quality)
            // A Oficina cobre a tela toda. Desenhar o mundo atrás dela é desperdício.
            .add_systems(OnEnter(PlayState::ConfigMenu), curtain::<7>)
            .add_systems(OnExit(PlayState::ConfigMenu), curtain::<0>);
    }
}

pub(super) fn setup(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        MainCamera,
        IsDefaultUiCamera,
        ortho(6.),
        Tonemapping::TonyMcMapface,
        ShadowFilteringMethod::Hardware2x2,
        ClusterConfig::Single,
        Msaa::Off,
    ));
}

/// Peso dos golpes na câmera, e a câmera lenta que apresenta a primeira
/// janela de cada chefe.
#[allow(clippy::too_many_arguments)]
fn drama(
    real: Res<Time<Real>>,
    mut clock: ResMut<Time<Virtual>>,
    mut shake: ResMut<Shake>,
    mut cues: MessageReader<BossCue>,
    minds: Query<&Mind>,
    strikes: Query<(&Strike, &Transform)>,
    fallen: Query<&Fallen, Added<Fallen>>,
    heroes: Query<(&Transform, &Vitality), With<Hero>>,
    mut slow: Local<f32>,
) {
    for cue in cues.read() {
        match cue {
            BossCue::Window if minds.iter().any(|m| m.windows <= 1) => *slow = 1.,
            BossCue::Phase => shake.0 = shake.0.max(0.8),
            _ => {}
        }
    }
    *slow = (*slow - real.delta_secs()).max(0.);
    let speed = if *slow > 0. { 0.4 } else { 1. };
    if clock.relative_speed() != speed {
        clock.set_relative_speed(speed);
    }
    if fallen.iter().any(|f| matches!(f.kind, Kind::Boss(_))) {
        shake.0 = 1.;
    }
    for (t, v) in &heroes {
        if v.grace > 0.36 && v.grace <= 0.38 {
            shake.0 = shake.0.max(0.4);
        }
        let at = t.translation.xz();
        for (s, origin) in &strikes {
            let near = origin.translation.xz().distance(at) < 9.;
            if near && !s.ally && s.left <= 0. && s.left > -0.02 && s.damage > 20. {
                shake.0 = shake.0.max(0.45);
            }
        }
    }
}

/// Troca o que a câmera principal enxerga. A camada 7 está sempre vazia. A
/// câmera segue ligada porque é ela que desenha a interface.
fn curtain<const LAYER: usize>(mut commands: Commands, camera: Single<Entity, With<MainCamera>>) {
    commands
        .entity(*camera)
        .insert(bevy::camera::visibility::RenderLayers::layer(LAYER));
}

/// O raio que sai do cursor. O mouse conta em pontos da janela, e abaixo de 100% o 3D é
/// desenhado numa imagem menor que ela: sem passar de uma medida para a outra, a mira
/// cai longe do cursor.
pub fn cursor_ray(window: &Window, camera: &Camera, eye: &GlobalTransform) -> Option<Ray3d> {
    let image = camera.logical_viewport_size()?;
    let at = window.cursor_position()? / window.size().max(Vec2::ONE) * image;
    camera.viewport_to_world(eye, at).ok()
}

#[derive(Component)]
pub(super) struct Compositor;

/// Aplica as opções gráficas à câmera. Abaixo de 100%, o 3D vai para uma
/// textura menor e uma câmera 2D a estica por baixo da interface nativa.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn quality(
    mut commands: Commands,
    settings: Res<Settings>,
    window: Option<Single<&Window>>,
    camera: Option<Single<(Entity, &RenderTarget), With<MainCamera>>>,
    compositor: Query<Entity, With<Compositor>>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<Option<(Settings, UVec2)>>,
    mut sun: Query<&mut DirectionalLight>,
    mut shadow_map: ResMut<bevy::light::DirectionalLightShadowMap>,
    art: Option<Res<super::visuals::art::Art>>,
    mut materials: ResMut<Assets<super::visuals::surfaces::Gloss>>,
) {
    let (Some(window), Some(camera), Some(art)) = (window, camera, art) else {
        return;
    };
    let size = window.physical_size();
    let current = (settings.clone(), size);
    if last.as_ref() == Some(&current) || size.min_element() < 16 {
        return;
    }
    let (entity, target) = *camera;
    let offscreen = matches!(target, RenderTarget::Image(_)) && compositor.is_empty();
    let mut e = commands.entity(entity);
    e.insert(match settings.msaa {
        4.. => Msaa::Sample4,
        2..=3 => Msaa::Sample2,
        _ => Msaa::Off,
    });
    if settings.bloom {
        e.insert((
            Hdr,
            Bloom {
                intensity: 0.09,
                max_mip_dimension: 256,
                ..Bloom::OLD_SCHOOL
            },
        ));
    } else {
        // `Bloom` exige `Hdr`. Tirar os dois devolve metade da banda.
        e.remove::<(Bloom, Hdr)>();
    }
    if settings.fxaa && settings.msaa < 2 {
        e.insert(Fxaa::default());
    } else {
        e.remove::<Fxaa>();
    }
    // O laboratório já desenha em textura própria e mede sempre em escala cheia.
    if !offscreen {
        if settings.resolution() < 100 {
            let scaled = (size.as_vec2() * settings.resolution() as f32 / 100.)
                .round()
                .as_uvec2()
                .max(UVec2::splat(16));
            let mut image =
                Image::new_target_texture(scaled.x, scaled.y, TextureFormat::Bgra8UnormSrgb, None);
            image.sampler = bevy::image::ImageSampler::linear();
            let image = images.add(image);
            e.insert(RenderTarget::Image(image.clone().into()))
                .remove::<IsDefaultUiCamera>();
            for old in &compositor {
                commands.entity(old).despawn();
            }
            let view = commands
                .spawn((
                    Compositor,
                    Camera2d,
                    Camera {
                        order: 1,
                        ..default()
                    },
                    Msaa::Off,
                    Tonemapping::None,
                    IsDefaultUiCamera,
                ))
                .id();
            commands.spawn((
                Compositor,
                UiTargetCamera(view),
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                GlobalZIndex(-100),
                ImageNode::new(image).with_mode(NodeImageMode::Stretch),
                Pickable::IGNORE,
            ));
        } else if !compositor.is_empty() {
            for old in &compositor {
                commands.entity(old).despawn();
            }
            e = commands.entity(entity);
            e.insert((
                RenderTarget::Window(bevy::window::WindowRef::Primary),
                IsDefaultUiCamera,
            ));
        }
    }
    if settings.shadows > 0 && shadow_map.size != settings.shadows as usize {
        shadow_map.size = settings.shadows as usize;
    }
    for mut sun in &mut sun {
        sun.shadow_maps_enabled = settings.shadows > 0;
    }
    art.tune(&mut materials, None, &settings);
    *last = Some(current);
}

fn title(mut camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>) {
    let target = Vec3::new(-1.56, 1.44, 0.);
    *camera.0 =
        Transform::from_translation(target + Vec3::new(0., 3.2, 10.)).looking_at(target, Vec3::Y);
    *camera.1 = ortho(5.25);
}

pub fn position(at: Vec2) -> Transform {
    let target = ground(at, 0.6);
    Transform::from_translation(target + ground(relative(Vec2::NEG_Y) * 18., 16.))
        .looking_at(target, Vec3::Y)
}

fn reset(
    mut camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
    mut framing: ResMut<Framing>,
) {
    framing.0 = None;
    *camera.0 = position(Vec2::new(0., 8.4));
    *camera.1 = ortho(13.);
}

type FollowCamera = (With<MainCamera>, Without<Hero>);

/// Centro e altura que mantêm todos os pontos no quadro, com folga para a
/// interface em cima e embaixo.
fn enclose(points: &[Vec2], pad: Vec2, aspect: f32) -> (Vec2, f32) {
    let turn = Vec2::from_angle(ANGLE);
    let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
    for p in points {
        let q = turn.rotate(*p);
        lo = lo.min(q);
        hi = hi.max(q);
    }
    let size = hi - lo + pad;
    let center = Vec2::from_angle(-ANGLE).rotate((lo + hi) * 0.5);
    (center, (size.y * 0.74).max(size.x / aspect.max(0.5)))
}

#[allow(clippy::too_many_arguments)]
fn follow(
    time: Res<Time>,
    heroes: Query<&Transform, With<Hero>>,
    bosses: Query<(&Transform, &Enemy), Without<MainCamera>>,
    window: Single<&Window>,
    framing: Res<Framing>,
    settings: Res<Settings>,
    mut shake: ResMut<Shake>,
    mut camera: Single<(&mut Transform, &mut Projection), FollowCamera>,
    mut anchor: Local<Option<Vec3>>,
) {
    let mut it = heroes.iter();
    let (Some(a), Some(b)) = (it.next(), it.next()) else {
        *anchor = None;
        return;
    };
    let dt = time.delta_secs();
    let aspect = window.width() / window.height().max(1.);
    let (center, height, speed) = if let Some((at, height)) = framing.0 {
        (at, height, 3.2)
    } else if let Some((boss, _)) = bosses.iter().find(|(_, e)| e.boss) {
        let points = [a, b, boss].map(|t| t.translation.xz());
        let (center, height) = enclose(&points, Vec2::new(8., 9.5), aspect);
        // O chefe costuma estar ao norte, sob a barra de vida: abre espaço.
        let north = relative(Vec2::Y) * 1.7;
        (center + north, height.clamp(14.5, 23.), 3.)
    } else {
        let center = (a.translation.xz() + b.translation.xz()) * 0.5;
        let separation = Vec2::from_angle(ANGLE)
            .rotate(a.translation.xz() - b.translation.xz())
            .abs();
        let height = (11.9 + separation.length() * 0.13)
            .max(separation.y * 1.15 + 4.5)
            .max((separation.x + 5.) / aspect.max(0.5));
        (center - Vec2::Y * 0.7, height, 6.)
    };
    let alpha = 1. - (-speed * dt).exp();
    let goal = position(center).translation;
    let from = anchor.unwrap_or(camera.0.translation);
    // Troca de sala: corta em vez de atravessar o mapa.
    let next = if from.distance(goal) > 40. {
        goal
    } else {
        from.lerp(goal, alpha)
    };
    *anchor = Some(next);
    shake.0 = (shake.0 - dt * 2.4).max(0.);
    let t = time.elapsed_secs();
    let amount = if settings.shake {
        shake.0 * shake.0 * 0.5
    } else {
        0.
    };
    let jitter = Vec3::new((t * 61.).sin(), (t * 47.).cos(), (t * 53.).sin()) * amount;
    camera.0.translation = next + jitter;
    if let Projection::Orthographic(projection) = &mut *camera.1
        && let ScalingMode::FixedVertical { viewport_height } = &mut projection.scaling_mode
    {
        let step = (height - *viewport_height) * alpha;
        if step.abs() > 0.0005 {
            *viewport_height += step;
        }
    }
}
