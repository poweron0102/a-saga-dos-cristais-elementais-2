//! Protótipo de mapa com relevo, no estilo de Minecraft Dungeons. Não entra no
//! jogo normal e não tem regra nenhuma de combate: é cenário, câmera e um herói
//! que anda para sentir os degraus.
//!
//! `CRISTAIS_MAPA=1 cargo run --features lab`
mod blocks;
mod land;
mod paint;
mod tiles;

use super::{
    Look, apply_looks,
    art::{self, Shape::*, *},
    cast, foes, liquids, mine, models,
    motion::{self, Motion},
    surfaces,
};
use crate::game::{
    camera::{self, MainCamera},
    heroes::HeroId,
    settings::Settings,
};
use bevy::{
    asset::embedded_asset,
    camera::ScalingMode,
    input::mouse::AccumulatedMouseScroll,
    light::{CascadeShadowConfigBuilder, NotShadowCaster},
    mesh::MeshTag,
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};
pub(super) use land::Land;
use paint::Turning;

pub fn requested() -> bool {
    std::env::var("CRISTAIS_MAPA").is_ok()
}

/// Campo de visão estreito: quase isométrico, mas a altura passa a ter
/// paralaxe e as paredes convergem.
pub(super) const FOV: f32 = 0.48;
/// Giro do sol em relação ao do jogo de hoje.
const SUN: f32 = 1.65;
pub(super) const START: Vec2 = Vec2::new(24.5, 38.5);

/// O que está ligado na demonstração. O laboratório muda por texto.
#[derive(Resource, Clone, PartialEq)]
pub struct View {
    /// O mesmo mapa com as regras de hoje.
    pub flat: bool,
    /// Projeção ortográfica, como hoje.
    pub ortho: bool,
    /// Sol por trás, como hoje.
    pub old_sun: bool,
    /// Textura pintada, como hoje, no lugar dos blocos 16 × 16.
    pub painted: bool,
    /// Altura do enquadramento em unidades.
    pub height: f32,
    /// Centro fixo. Sem ele, a câmera segue o Rudeus.
    pub look: Option<Vec2>,
    pub target: Option<usize>,
    pub hero: Vec2,
}

impl Default for View {
    fn default() -> Self {
        Self {
            flat: false,
            ortho: false,
            old_sun: false,
            // A Mine é mostrada com a textura que vale para o jogo.
            painted: mine::requested() || cast::requested(),
            height: 15.5,
            look: None,
            target: None,
            hero: START,
        }
    }
}

impl View {
    /// `olhar x z altura`, `heroi x z`, `mira n`, `plano`, `relevo`, `antiga`,
    /// `nova`, `sol`, `solnovo`, `pintada`, `blocos`.
    pub fn order(&mut self, words: &str) {
        let mut it = words.split_whitespace();
        let name = it.next().unwrap_or("");
        let n: Vec<f32> = it.filter_map(|w| w.parse().ok()).collect();
        match (name, n.as_slice()) {
            ("olhar", [x, z, h]) => (self.look, self.height) = (Some(Vec2::new(*x, *z)), *h),
            ("olhar", _) => {
                *self = Self {
                    look: None,
                    height: 15.5,
                    ..self.clone()
                }
            }
            ("heroi", [x, z]) => self.hero = Vec2::new(*x, *z),
            ("mira", [i]) => self.target = Some(*i as usize),
            ("mira", _) => self.target = None,
            ("plano", _) => self.flat = true,
            ("relevo", _) => self.flat = false,
            ("antiga", _) => self.ortho = true,
            ("nova", _) => self.ortho = false,
            ("sol", _) => self.old_sun = true,
            ("solnovo", _) => self.old_sun = false,
            ("pintada", _) => self.painted = true,
            ("blocos", _) => self.painted = false,
            _ => error!("ordem desconhecida: {words}"),
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
struct Outline {
    #[uniform(0)]
    ink: Vec4,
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

#[derive(Component)]
struct World;
#[derive(Component, Default)]
pub(super) struct Scout {
    pub(super) y: f32,
    stride: f32,
    phase: f32,
}
impl Scout {
    pub(super) fn at(y: f32) -> Self {
        Self { y, ..default() }
    }
}
#[derive(Component)]
struct Foe(usize);
#[derive(Component)]
struct Trace;
#[derive(Component)]
struct Dart;

pub struct ReliefPlugin;
impl Plugin for ReliefPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "outline.wesl");
        app.add_plugins((surfaces::plugin, MaterialPlugin::<Outline>::default()))
            .insert_resource(Settings::load())
            .init_resource::<Lamps>()
            .init_resource::<View>()
            .add_systems(Startup, (camera::setup, art::setup, legend))
            .add_systems(
                Update,
                (
                    keys,
                    raise.run_if(resource_exists_and_changed::<View>),
                    walk,
                    pick.run_if(|| !cast::requested()),
                    trace,
                    dart,
                    frame,
                    (turn, super::dungeon::flicker, blocks::drift_by),
                    liquids::animate,
                    motion::animate,
                )
                    .chain(),
            )
            .add_systems(PostUpdate, (camera::quality, apply_looks));
        if mine::requested() {
            app.add_plugins(mine::plugin);
        } else if cast::requested() {
            app.add_plugins(cast::plugin);
        }
    }
}

/// Luz do mapa novo, para o material dos personagens com ossos.
pub(super) fn mood() -> surfaces::Mood {
    paint::mood(SUN)
}

fn legend(mut commands: Commands, fonts: Res<AssetServer>) {
    if mine::requested() || cast::requested() {
        return;
    }
    commands.spawn((
        Text::new(
            "WASD anda    roda do mouse aproxima    mouse sobre um inimigo mostra o contorno\n\
             1 relevo / plano    2 câmera nova / antiga    3 luz nova / antiga    4 textura nova / antiga",
        ),
        TextFont {
            font: fonts.load("fonts/SpaceGrotesk-Medium.ttf").into(),
            font_size: FontSize::Px(15.),
            ..default()
        },
        TextColor(Color::srgba(1., 1., 1., 0.85)),
        Node {
            position_type: PositionType::Absolute,
            left: px(18),
            bottom: px(14),
            ..default()
        },
    ));
}

fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    wheel: Res<AccumulatedMouseScroll>,
    mut view: ResMut<View>,
) {
    let mut next = view.clone();
    // Com a Mine, os números lançam magia.
    let toggles = !mine::requested() && !cast::requested();
    next.flat ^= toggles && keys.just_pressed(KeyCode::Digit1);
    next.ortho ^= toggles && keys.just_pressed(KeyCode::Digit2);
    next.old_sun ^= toggles && keys.just_pressed(KeyCode::Digit3);
    next.painted ^= toggles && keys.just_pressed(KeyCode::Digit4);
    next.height =
        (next.height - wheel.delta.y.signum() * f32::from(wheel.delta.y != 0.)).clamp(8., 44.);
    view.set_if_neq(next);
}

/// Refaz o mundo quando muda o relevo, a luz ou a posição pedida.
fn raise(
    mut p: Painter,
    view: Res<View>,
    old: Query<Entity, With<World>>,
    mut materials: ResMut<Assets<surfaces::Gloss>>,
    mut clear: ResMut<ClearColor>,
    mut sun: Single<
        (&mut Transform, &mut bevy::light::CascadeShadowConfig),
        With<DirectionalLight>,
    >,
    mut images: ResMut<Assets<Image>>,
    mut sheets: Local<Option<[Handle<Image>; 2]>>,
    mut built: Local<Option<(bool, bool, bool, Vec2)>>,
) {
    let key = (view.flat, view.old_sun, view.painted, view.hero);
    if *built == Some(key) {
        return;
    }
    *built = Some(key);
    for e in &old {
        p.commands.entity(e).despawn();
    }
    let [painted, blocks] = sheets.get_or_insert_with(|| {
        let painted = materials.get(&p.art.opaque).map(|m| m.sheet.clone());
        [painted.unwrap_or_default(), surfaces::blocks(&mut images)]
    });
    p.art.swap(
        &mut materials,
        if view.painted { painted } else { blocks },
        !view.painted,
    );
    let turn = if view.old_sun { 0. } else { SUN };
    let mood = paint::mood(turn);
    let settings = p.settings.clone();
    p.art.tune(&mut materials, Some(mood), &settings);
    let a = mood.abyss;
    clear.0 = Color::linear_rgb(a.x * 0.5, a.y * 0.5, a.z * 0.5);
    *sun.0 =
        Transform::from_translation(yaw(turn) * v(-6., 10., -4.)).looking_at(Vec3::ZERO, Vec3::Y);
    *sun.1 = CascadeShadowConfigBuilder {
        num_cascades: 1,
        minimum_distance: 12.,
        maximum_distance: 58.,
        ..default()
    }
    .build();

    let land = Land::sculpt(view.flat);
    p.lamps.clear();
    let shape = land.clone();
    p.shade(move |at, n| shade(&shape, at, n));
    let root = p
        .commands
        .spawn((World, Transform::default(), Visibility::default()))
        .id();
    paint::world(&mut p, root, &land, view.flat, view.old_sun);

    // A dupla e os inimigos parados dão a escala.
    let actor = |p: &mut Painter, at: Vec2, y: f32, face: Vec2, scale: f32| {
        let m = p.actor(root, v(at.x, y, at.y), yaw(face.x.atan2(face.y)));
        let lit = p.lamps.sample(v(at.x, y + 0.9, at.y));
        p.commands.entity(m.entity).insert((
            Motion::default(),
            Look { lit, ..default() },
            Transform::from_xyz(at.x, y, at.y)
                .with_rotation(yaw(face.x.atan2(face.y)))
                .with_scale(Vec3::splat(scale)),
        ));
        m
    };
    // Na vitrine, quem põe o boneco no mapa é ela.
    if !cast::requested() {
        let y = land.top(view.hero);
        let m = actor(&mut p, view.hero, y, Vec2::new(0.35, -1.), 0.86);
        // No protótipo da Mine quem anda é ela, com o modelo novo.
        let mine = mine::requested();
        if !mine {
            models::hero(&mut p, m, HeroId::Rudeus);
        }
        p.commands.entity(m.entity).insert(Scout::at(y));
        let side = view.hero
            + if mine {
                Vec2::new(-2.3, 1.7)
            } else {
                Vec2::new(1.7, 0.7)
            };
        let m = actor(&mut p, side, land.top(side), Vec2::new(0.4, -1.), 0.86);
        models::hero(&mut p, m, if mine { HeroId::Rudeus } else { HeroId::Mine });
    }
    for (i, (at, kind, rune)) in paint::POSTS.into_iter().enumerate() {
        let face = (view.hero - at).normalize_or(Vec2::Y);
        let m = actor(&mut p, at, land.top(at), face, 1.);
        foes::paint(&mut p, m, kind, rune, false);
        p.commands.entity(m.entity).insert(Foe(i));
    }
    for (shape, c, d) in [
        (Orb, ORANGE | GLOW, 0.3),
        (Halo, ORANGE | GLOW | GLASS, 1.5),
    ] {
        let e = p.solo(root, shape, c, Vec3::ZERO, Vec3::splat(d), billboard());
        p.commands.entity(e).insert((Dart, Visibility::Hidden));
    }
    p.flush();
    p.commands.insert_resource(land);
}

/// Oclusão pelas alturas vizinhas, no lugar das paredes por tipo de célula. O
/// que é mais alto também fica um pouco mais claro, e assim o nível se lê.
fn shade(land: &Land, at: Vec3, n: Vec3) -> f32 {
    let level = (0.95 + at.y * 0.014).clamp(0.8, 1.06);
    if n.y > 0.6 {
        let mut near = 0f32;
        for i in 0..8 {
            let d = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * 0.34;
            near += (land.top(at.xz() + d) - at.y).clamp(0., 1.);
        }
        let roof = if land.roofed(at) { 0.86 } else { 1. };
        level * roof * (1. - near * 0.085)
    } else {
        let foot = land.top(at.xz() + n.xz() * 0.4);
        let up = ((at.y - foot) / 1.4).clamp(0., 1.);
        level * (0.62 + 0.38 * up)
    }
}

fn walk(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    land: Option<Res<Land>>,
    stage: Option<Res<mine::Stage>>,
    mut scout: Query<(&mut Transform, &mut Scout, &mut Motion)>,
) {
    let (Some(land), Ok((mut tr, mut s, mut pose))) = (land, scout.single_mut()) else {
        return;
    };
    let dt = time.delta_secs().min(0.05);
    let held = |a, b| f32::from(keys.pressed(a)) - f32::from(keys.pressed(b));
    let axis = Vec2::new(
        held(KeyCode::KeyD, KeyCode::KeyA),
        held(KeyCode::KeyW, KeyCode::KeyS),
    );
    let axis = axis + stage.map_or(Vec2::ZERO, |s| s.walk);
    let go = camera::relative(axis.normalize_or_zero()) * 5.4 * dt;
    let mut at = tr.translation.xz();
    for step in [Vec2::X * go.x, Vec2::Y * go.y] {
        let next = at + step;
        let corners = [
            Vec2::ONE,
            Vec2::NEG_ONE,
            Vec2::new(1., -1.),
            Vec2::new(-1., 1.),
        ];
        let floors: Option<Vec<f32>> = corners
            .into_iter()
            .map(|c| land.stand(next + c * 0.26, s.y))
            .collect();
        if step != Vec2::ZERO && floors.is_some() {
            at = next;
        }
    }
    if let Some(y) = land.stand(at, s.y) {
        s.y = y;
    }
    let moving = go != Vec2::ZERO;
    if moving {
        let face = yaw(go.x.atan2(go.y));
        tr.rotation = tr.rotation.slerp(face, 1. - (-16. * dt).exp());
    }
    s.stride += (f32::from(moving) - s.stride) * (1. - (-14. * dt).exp());
    s.phase += dt * 5.4 * 3.32 / 0.86;
    pose.stroll(s.phase.sin() * s.stride);
    // O corpo alcança o degrau numa subida curta, e cai mais rápido do que sobe.
    let gap = s.y - tr.translation.y;
    let rate = if gap > 0. { 9. } else { 13. };
    let y = tr.translation.y + gap.clamp(-rate * dt, rate * dt);
    tr.translation = v(at.x, y, at.y);
}

fn frame(
    time: Res<Time>,
    view: Res<View>,
    land: Option<Res<Land>>,
    scout: Query<&Transform, With<Scout>>,
    mut camera: Single<(&mut Transform, &mut Projection), (With<MainCamera>, Without<Scout>)>,
    mut last: Local<Option<Vec3>>,
) {
    let (Ok(hero), Some(land)) = (scout.single(), land) else {
        return;
    };
    let goal = match view.look {
        Some(p) => v(p.x, land.top(p).max(0.), p.y),
        None => hero.translation - v(0., 0., 0.7),
    };
    let alpha = 1. - (-6. * time.delta_secs()).exp();
    let at = match *last {
        Some(old) if old.distance(goal) < 12. && view.look.is_none() => old.lerp(goal, alpha),
        _ => goal,
    };
    *last = Some(at);
    let mut place = camera::position(at.xz());
    let back = place.back();
    let mut distance = 24.;
    *camera.1 = if view.ortho {
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: view.height,
            },
            ..OrthographicProjection::default_3d()
        })
    } else {
        distance = view.height * 0.5 / (FOV * 0.5).tan();
        Projection::Perspective(PerspectiveProjection {
            fov: FOV,
            near: 1.,
            ..default()
        })
    };
    place.translation = at + Vec3::Y * 0.6 + back * distance;
    *camera.0 = place;
}

/// O raio do cursor passa perto de quem? É a mira em três dimensões: vale a
/// distância até o corpo, e não o ponto do chão embaixo do cursor.
fn pick(
    window: Query<&Window>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    foes: Query<(&GlobalTransform, &Foe)>,
    mut view: ResMut<View>,
    mut last: Local<Option<Vec2>>,
) {
    let Some(cursor) = window.single().ok().and_then(Window::cursor_position) else {
        return;
    };
    if last.replace(cursor) == Some(cursor) {
        return;
    }
    let Ok(ray) = camera.0.viewport_to_world(camera.1, cursor) else {
        return;
    };
    let found = foes
        .iter()
        .map(|(at, f)| {
            let to = at.translation() + Vec3::Y * 0.9 - ray.origin;
            let along = to.dot(*ray.direction);
            ((to - *ray.direction * along).length(), f.0)
        })
        .filter(|(d, _)| *d < 1.1)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, i)| i);
    if view.target != found {
        view.target = found;
    }
}

/// Cópias da silhueta do alvo, uma para cada lado.
fn trace(
    mut commands: Commands,
    view: Res<View>,
    old: Query<Entity, With<Trace>>,
    foes: Query<(Entity, &Foe)>,
    children: Query<&Children>,
    skins: Query<(&Mesh3d, &MeshMaterial3d<surfaces::Gloss>), Without<Trace>>,
    art: Res<Art>,
    mut inks: ResMut<Assets<Outline>>,
    mut ink: Local<Option<Handle<Outline>>>,
    mut shown: Local<Option<Entity>>,
) {
    let target = view
        .target
        .and_then(|i| foes.iter().find(|(_, f)| f.0 == i))
        .map(|(e, _)| e);
    if *shown == target {
        return;
    }
    *shown = target;
    for e in &old {
        commands.entity(e).despawn();
    }
    let Some(target) = target else {
        return;
    };
    let ink = ink.get_or_insert_with(|| {
        let line = color(0xff4326).to_linear().to_f32_array_no_alpha();
        inks.add(Outline {
            ink: Vec3::from_array(line).extend(0.0032),
        })
    });
    for e in children.iter_descendants(target) {
        let Ok((mesh, skin)) = skins.get(e) else {
            continue;
        };
        if skin.0 == art.glass {
            continue;
        }
        for side in 0..8 {
            commands.spawn((
                Trace,
                ChildOf(e),
                mesh.clone(),
                MeshMaterial3d(ink.clone()),
                MeshTag::new(side),
                NotShadowCaster,
                Transform::default(),
            ));
        }
    }
}

/// Um disparo repetido até o alvo, só para ver o tiro subir e descer.
fn dart(
    time: Res<Time>,
    view: Res<View>,
    scout: Query<&Transform, With<Scout>>,
    foes: Query<(&GlobalTransform, &Foe)>,
    mut darts: Query<(&mut Transform, &mut Visibility), (With<Dart>, Without<Scout>)>,
) {
    let goal = view
        .target
        .and_then(|i| foes.iter().find(|(_, f)| f.0 == i))
        .map(|(at, _)| at.translation() + Vec3::Y);
    let Ok(from) = scout.single() else {
        return;
    };
    let from = from.translation + v(0., 1.1, 0.);
    for (mut tr, mut seen) in &mut darts {
        seen.set_if_neq(match goal {
            Some(_) => Visibility::Inherited,
            None => Visibility::Hidden,
        });
        if let Some(goal) = goal {
            let pace = 13. / from.distance(goal).max(1.);
            tr.translation = from.lerp(goal, (time.elapsed_secs() * pace).fract());
        }
    }
}

fn turn(time: Res<Time>, mut wheels: Query<(&mut Transform, &Turning)>) {
    for (mut tr, wheel) in &mut wheels {
        tr.rotation = wheel.0 * roll(time.elapsed_secs() * wheel.1);
    }
}
