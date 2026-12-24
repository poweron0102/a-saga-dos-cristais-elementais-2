//! Protótipo da Mine com o modelo do Tripo: ossos, rosto, fala e acessórios.
//! Roda sobre o mapa de relevo e não entra no jogo normal.
//!
//! `CRISTAIS_MINE=1 cargo run --features lab`
pub(super) mod face;

use super::{
    relief::{Scout, View},
    surfaces::Mood,
};
use crate::game::{camera::MainCamera, settings::Settings};
use bevy::{
    animation::AnimationTargetId,
    asset::embedded_asset,
    ecs::system::SystemParam,
    gltf::Gltf,
    mesh::{MeshVertexBufferLayoutRef, morph::MorphWeights},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
    world_serialization::WorldInstanceReady,
};
use face::{Face, Mask};

pub fn requested() -> bool {
    std::env::var("CRISTAIS_MINE").is_ok()
}

/// O modelo tem uma unidade de altura. O ator do mapa já vem com escala 0,86.
pub(super) const SIZE: f32 = 2.36;
const LEGS: u32 = 0;
const REST: u32 = 1;

/// Um movimento do arquivo. `pace` é quanto ela anda por segundo no clipe, na
/// altura do modelo, e `hit` é o instante em que a magia sai.
pub(super) struct Clip {
    pub(super) name: &'static str,
    label: &'static str,
    length: f32,
    pub(super) looped: bool,
    pub(super) pace: f32,
    hit: f32,
}

include!("mine/clips.rs");

/// Movimentos conhecidos, para quem mostra outros personagens com os mesmos nomes.
pub(super) fn known(name: &str) -> Option<&'static Clip> {
    CLIPS.iter().find(|c| c.name == name)
}

/// O rosto que combina com um movimento, quando ele pede algum.
pub(super) fn mien(name: &str) -> Option<&'static str> {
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

fn clip(name: &str) -> usize {
    CLIPS
        .iter()
        .position(|c| c.name == name)
        .unwrap_or_else(|| panic!("clipe {name} não existe"))
}

/// Falas do prólogo aprovado, com o rosto e o gesto de cada uma.
pub(super) const LINES: [(&str, &str, &str); 12] = [
    (
        "Ótimo. Assim você acha as armadilhas primeiro.",
        "ironica",
        "conversa",
    ),
    (
        "Raiz seca. Eu não acenderia nem uma vela perto disso.",
        "pensativa",
        "pensar",
    ),
    (
        "Isso se chama Dardo de Fogo. E eu só estou esperando você pedir.",
        "confiante",
        "conversa",
    ),
    ("Você mirou no espeto?", "tedio", "tedio"),
    ("Rudeus. Ela está olhando pra mim.", "medo", "susto"),
    ("Estão comendo as rodas dela!", "brava", "apontar"),
    (
        "Do céu. Claro. Por que não do céu?",
        "ironica",
        "dar_de_ombros",
    ),
    ("Funcionou!", "alegre", "comemorar"),
    (
        "Você colocou um lugar pra mim, não colocou?",
        "brava",
        "conversa_brava",
    ),
    ("Prendi! O braço, Rudeus, o braço!", "grito", "apontar"),
    ("Tinha uma coisa acesa dentro dela.", "triste", "triste"),
    ("Não conta pra ninguém.", "piscadela", "conversa"),
];

const CASTS: [(KeyCode, &str); 7] = [
    (KeyCode::Digit1, "dardo"),
    (KeyCode::Digit2, "sopro"),
    (KeyCode::Digit3, "onda"),
    (KeyCode::Digit4, "muro"),
    (KeyCode::Digit5, "selo"),
    (KeyCode::Digit6, "orbita"),
    (KeyCode::Digit7, "elo"),
];

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
#[bind_group_data(SkinKey)]
pub(super) struct Skin {
    #[uniform(0)]
    mood: Mood,
    #[texture(1)]
    #[sampler(2)]
    paint: Handle<Image>,
    #[texture(3)]
    finish: Option<Handle<Image>>,
    #[texture(4)]
    glow: Handle<Image>,
    #[uniform(5)]
    lit: Vec4,
    shadows: bool,
    double: bool,
}

#[repr(C)]
#[derive(Eq, PartialEq, Hash, Copy, Clone)]
pub(super) struct SkinKey {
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

#[derive(Resource)]
struct Files(Handle<Gltf>);

/// Um movimento tocando numa metade do corpo.
#[derive(Clone, Copy, PartialEq)]
struct Track {
    clip: usize,
    /// Tempo que os dois movimentos se misturam ao trocar.
    fade: f32,
}

#[derive(Component)]
struct Actress {
    player: Entity,
    face: Entity,
    /// Nó do grafo por clipe: só pernas, e só o resto.
    nodes: [Vec<AnimationNodeIndex>; 2],
    now: [Track; 2],
    last: Vec3,
    pace: f32,
    fall: f32,
}

/// O que ela está fazendo além de andar.
#[derive(Resource, Default)]
pub struct Stage {
    /// Gesto que toca uma vez, com o tempo desde o começo.
    gesture: Option<(usize, f32)>,
    /// Postura que fica até ser trocada.
    pose: Option<usize>,
    mood: usize,
    line: Option<usize>,
    said: usize,
    close: bool,
    zoom: f32,
    /// Andar pedido por roteiro, sem teclado.
    pub walk: Vec2,
    browse: usize,
    /// Ordens com hora marcada, em segundos a partir do pedido.
    plan: Vec<(f32, String)>,
}

impl Stage {
    /// `clipe nome`, `cara nome`, `fala n`, `perto`, `longe`, `anda x z`, `nada`
    /// e `plano 0.5 fala 1 | 3 longe`, que marca ordens no tempo.
    pub fn order(&mut self, words: &str) {
        let (name, arg) = words.split_once(' ').unwrap_or((words, ""));
        match name {
            "clipe" => self.act(clip(arg)),
            "cara" => self.mood = face::mood(arg),
            "fala" => self.say(arg.parse().unwrap_or(0)),
            "perto" => self.close = true,
            "longe" => self.close = false,
            "anda" => {
                let n: Vec<f32> = arg.split(' ').filter_map(|w| w.parse().ok()).collect();
                self.walk = Vec2::new(n[0], n[1]);
                (self.pose, self.line, self.close, self.mood) = (None, None, false, 0);
            }
            "plano" => {
                self.plan = arg
                    .split('|')
                    .filter_map(|step| {
                        let (at, order) = step.trim().split_once(' ')?;
                        Some((at.parse().ok()?, order.to_owned()))
                    })
                    .collect();
            }
            _ => {
                *self = Self {
                    zoom: self.zoom,
                    plan: std::mem::take(&mut self.plan),
                    ..default()
                }
            }
        }
    }

    fn follow_plan(&mut self, dt: f32) {
        for step in &mut self.plan {
            step.0 -= dt;
        }
        let (due, later) = std::mem::take(&mut self.plan)
            .into_iter()
            .partition(|s| s.0 <= 0.);
        self.plan = later;
        let due: Vec<(f32, String)> = due;
        for (_, order) in due {
            self.order(&order);
        }
    }

    fn act(&mut self, i: usize) {
        if CLIPS[i].looped {
            (self.pose, self.gesture) = (Some(i), None);
        } else {
            self.gesture = Some((i, 0.));
        }
    }

    fn say(&mut self, n: usize) {
        let n = n % LINES.len();
        let (_, mood, gesture) = LINES[n];
        (self.line, self.said, self.close) = (Some(n), n + 1, true);
        self.mood = face::mood(mood);
        self.pose = None;
        self.act(clip(gesture));
    }

    fn free(&self) -> bool {
        !self.close && self.pose.is_none()
    }
}

#[derive(Component)]
struct Balloon;
#[derive(Component)]
struct Speech;
#[derive(Component)]
struct Caption;

/// Só o material dos personagens com ossos.
pub(super) fn skins(app: &mut App) {
    embedded_asset!(app, "skin.wesl");
    app.add_plugins(MaterialPlugin::<Skin>::default());
}

pub fn plugin(app: &mut App) {
    app.add_plugins(skins)
        .init_resource::<Stage>()
        .add_systems(Startup, (load, interface))
        .add_systems(Update, (dress, keys, direct, express, words).chain())
        .add_systems(PostUpdate, approach.before(TransformSystems::Propagate));
}

fn load(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Files(server.load("modelos/mine.glb")));
}

/// Põe o modelo no ator que o mapa criou.
fn dress(
    mut commands: Commands,
    files: Res<Files>,
    gltfs: Res<Assets<Gltf>>,
    bare: Query<Entity, (With<Scout>, Without<Children>)>,
) {
    let (Some(gltf), Ok(actor)) = (gltfs.get(&files.0), bare.single()) else {
        return;
    };
    let Some(scene) = gltf.default_scene.clone() else {
        return;
    };
    commands
        .spawn((
            WorldAssetRoot(scene),
            Transform::from_scale(Vec3::splat(SIZE)),
            ChildOf(actor),
        ))
        .observe(ready);
}

/// Prepara a cena de um personagem com ossos: troca o material pelo do jogo e
/// acha quem toca os movimentos e quem mexe o rosto.
#[derive(SystemParam)]
pub(super) struct Wardrobe<'w, 's> {
    pub(super) commands: Commands<'w, 's>,
    children: Query<'w, 's, &'static Children>,
    players: Query<'w, 's, Entity, With<AnimationPlayer>>,
    faces: Query<'w, 's, (Entity, &'static MorphWeights)>,
    skins: Query<'w, 's, &'static MeshMaterial3d<StandardMaterial>>,
    meshes: Res<'w, Assets<Mesh>>,
    standard: Res<'w, Assets<StandardMaterial>>,
    settings: Res<'w, Settings>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<Skin>>,
}

impl Wardrobe<'_, '_> {
    /// `lit` é a luz própria do personagem: cor das lâmpadas e, em w, a da câmera.
    pub(super) fn dress(&mut self, scene: Entity, lit: Vec4) -> (Option<Entity>, Option<Entity>) {
        let dark = self.images.add(Image::new_fill(
            bevy::render::render_resource::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
            bevy::render::render_resource::TextureDimension::D2,
            &[0, 0, 0, 255],
            bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
            bevy::asset::RenderAssetUsages::RENDER_WORLD,
        ));
        let mut converted = HashMap::new();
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
            if let Ok(old) = self.skins.get(e)
                && let Some(m) = self.standard.get(&old.0)
            {
                let new = converted.entry(old.0.id()).or_insert_with(|| {
                    self.materials.add(Skin {
                        mood: super::relief::mood(),
                        paint: m.base_color_texture.clone().unwrap_or_default(),
                        finish: m.metallic_roughness_texture.clone(),
                        glow: m.emissive_texture.clone().unwrap_or(dark.clone()),
                        lit,
                        shadows: self.settings.shadows > 0,
                        double: true,
                    })
                });
                self.commands
                    .entity(e)
                    .remove::<MeshMaterial3d<StandardMaterial>>()
                    // As mãos e o cabelo saem da caixa da pose de repouso.
                    .insert((
                        MeshMaterial3d(new.clone()),
                        bevy::camera::visibility::NoFrustumCulling,
                    ));
            }
        }
        (player, face)
    }
}

fn ready(
    scene: On<WorldInstanceReady>,
    mut wardrobe: Wardrobe,
    files: Res<Files>,
    gltfs: Res<Assets<Gltf>>,
    parents: Query<&ChildOf>,
    bones: Query<(&Name, &AnimationTargetId)>,
    places: Query<&GlobalTransform>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let Some(gltf) = gltfs.get(&files.0) else {
        return;
    };
    let mut graph = AnimationGraph::new();
    let (player, face) = wardrobe.dress(scene.entity, Vec4::ZERO);
    for e in wardrobe.children.iter_descendants(scene.entity) {
        if let Ok((name, target)) = bones.get(e) {
            let below = ["raiz", "quadril", "coxa", "canela", "pe_", "saia", "cinto"];
            let low = below.iter().any(|b| name.starts_with(b));
            graph.add_target_to_mask_group(*target, if low { LEGS } else { REST });
        }
    }
    let commands = &mut wardrobe.commands;
    let (Some(player), Some(face)) = (player, face) else {
        error!("mine.glb veio sem animação ou sem rosto");
        return;
    };
    let root = graph.root;
    let nodes = [1 << REST, 1 << LEGS].map(|mask| {
        CLIPS
            .iter()
            .map(|c| {
                let handle = gltf.named_animations[c.name].clone();
                graph.add_clip_with_mask(handle, mask, 1., root)
            })
            .collect::<Vec<_>>()
    });
    commands
        .entity(player)
        .insert(AnimationGraphHandle(graphs.add(graph)));
    let Ok(actor) = parents.get(scene.entity) else {
        return;
    };
    // Nenhum clipe ainda: o primeiro quadro de `direct` escolhe.
    let idle = Track {
        clip: usize::MAX,
        fade: 0.01,
    };
    commands.entity(actor.0).insert(Actress {
        player,
        face,
        nodes,
        now: [idle; 2],
        last: places.get(actor.0).map_or(Vec3::ZERO, |p| p.translation()),
        pace: 0.,
        fall: 0.,
    });
}

fn keys(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mut stage: ResMut<Stage>) {
    if !stage.plan.is_empty() {
        stage.follow_plan(time.delta_secs());
    }
    for (key, name) in CASTS {
        if keys.just_pressed(key) {
            stage.act(clip(name));
        }
    }
    for (key, name) in [
        (KeyCode::Space, "esquiva"),
        (KeyCode::KeyH, "curar"),
        (KeyCode::KeyE, "usar"),
        (KeyCode::KeyK, "dano"),
    ] {
        if keys.just_pressed(key) {
            stage.act(clip(name));
        }
    }
    if keys.just_pressed(KeyCode::KeyT) {
        let n = stage.said;
        stage.say(n);
    }
    if keys.just_pressed(KeyCode::KeyC) {
        stage.close ^= true;
        if !stage.close {
            (stage.line, stage.pose) = (None, None);
        }
    }
    let step = |a, b| i32::from(keys.just_pressed(a)) - i32::from(keys.just_pressed(b));
    let turn = |now: usize, by: i32, n: usize| (now as i32 + by).rem_euclid(n as i32) as usize;
    let by = step(KeyCode::ArrowRight, KeyCode::ArrowLeft);
    if by != 0 {
        stage.browse = turn(stage.browse, by, CLIPS.len());
        let i = stage.browse;
        stage.line = None;
        stage.act(i);
    }
    let by = step(KeyCode::ArrowUp, KeyCode::ArrowDown);
    if by != 0 {
        stage.mood = turn(stage.mood, by, face::MOODS.len());
        stage.line = None;
    }
    // Andar tira de qualquer postura.
    let walking = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
    if keys.any_just_pressed(walking) {
        (stage.pose, stage.line, stage.close, stage.mood) = (None, None, false, 0);
    }
}

/// Escolhe o movimento de cada metade do corpo e mistura as trocas.
fn direct(
    time: Res<Time>,
    mut stage: ResMut<Stage>,
    mut actress: Query<(&mut Actress, &mut Transform, &Scout)>,
    mut players: Query<&mut AnimationPlayer>,
    camera: Single<&GlobalTransform, With<MainCamera>>,
) {
    let Ok((mut a, mut place, scout)) = actress.single_mut() else {
        return;
    };
    let dt = time.delta_secs().max(1e-4);
    let moved = place.translation - a.last;
    a.last = place.translation;
    let speed = (moved.xz().length() / dt).min(12.);
    a.pace += (speed - a.pace) * (1. - (-18. * dt).exp());
    let drop = place.translation.y - scout.y;
    let was = a.fall;
    a.fall = if drop > 0.45 { a.fall + dt } else { 0. };

    if stage.close {
        // Na conversa ela se vira para a câmera, um pouco de lado.
        let to = camera.translation() - place.translation;
        let goal = Quat::from_rotation_y(to.x.atan2(to.z) + 0.30);
        let k = 1. - (-9. * dt).exp();
        place.rotation = place.rotation.slerp(goal, k);
    }
    if was > 0.12 && a.fall == 0. && stage.free() {
        stage.act(clip("pousar"));
    }
    if let Some((i, t)) = &mut stage.gesture {
        *t += dt;
        // Solta um pouco antes do fim, para o próximo já entrar misturando.
        if *t > CLIPS[*i].length - 0.10 {
            stage.gesture = None;
        }
    }
    let running = a.pace > 0.6;
    let base = if a.fall > 0. {
        clip("cair")
    } else if let Some(pose) = stage.pose {
        pose
    } else if running {
        clip("correr")
    } else if stage.gesture.is_some_and(|(i, _)| CLIPS[i].hit > 0.) {
        clip("guarda")
    } else {
        clip("parada")
    };
    let fade = if running { 0.12 } else { 0.18 };
    let above = stage.gesture.map_or(base, |(i, _)| i);
    // Correndo, só o tronco faz o gesto. Parada, o corpo inteiro.
    let below = if running && a.fall == 0. { base } else { above };
    let Ok(mut player) = players.get_mut(a.player) else {
        return;
    };
    for (half, want) in [below, above].into_iter().enumerate() {
        let restart = stage
            .gesture
            .is_some_and(|(i, t)| i == want && t <= dt * 1.5);
        if a.now[half].clip != want || restart {
            a.now[half] = Track {
                clip: want,
                fade: if restart { 0.07 } else { fade },
            };
            let node = a.nodes[half][want];
            let looped = CLIPS[want].looped;
            // Um laço que ainda está sumindo continua de onde estava.
            if !looped || !player.is_playing_animation(node) {
                let active = player.start(node);
                active.set_weight(0.);
                if looped {
                    active.repeat();
                }
            }
            // As duas metades correm no mesmo passo.
            if looped {
                let twin = a.nodes[1 - half][want];
                if let Some(t) = player.animation(twin).map(|x| x.seek_time())
                    && let Some(active) = player.animation_mut(node)
                {
                    active.seek_to(t);
                }
            }
        }
        let current = a.now[half];
        for (i, &node) in a.nodes[half].iter().enumerate() {
            let Some(active) = player.animation_mut(node) else {
                continue;
            };
            let goal = f32::from(i == current.clip);
            let rate = dt / current.fade;
            let w = active.weight() + (goal - active.weight()).clamp(-rate, rate);
            active.set_weight(w);
            if CLIPS[i].pace > 0. {
                let stride = CLIPS[i].pace * SIZE * place.scale.x;
                active.set_speed((a.pace / stride).clamp(0.55, 1.6));
            }
            if w <= 0. && goal == 0. {
                player.stop(node);
            }
        }
    }
}

/// Rosto: humor, piscar, olhar e boca.
fn express(
    time: Res<Time>,
    stage: Res<Stage>,
    actress: Query<&Actress>,
    mut faces: Query<(&mut MorphWeights, &mut Face)>,
) {
    let Some((mut weights, mut face)) = actress
        .single()
        .ok()
        .and_then(|a| faces.get_mut(a.face).ok())
    else {
        return;
    };
    if stage.is_changed() {
        face.mask = match stage.gesture {
            _ if stage.line.is_some() => Mask::Mood(stage.mood),
            Some((i, _)) => match mien(CLIPS[i].name) {
                Some(name) => Mask::Mood(face::mood(name)),
                None => return face.step(time.delta_secs(), weights.weights_mut()),
            },
            None => Mask::Mood(
                stage
                    .pose
                    .and_then(|i| mien(CLIPS[i].name))
                    .map_or(stage.mood, face::mood),
            ),
        };
    }
    if face.line != stage.line {
        face.line = stage.line;
        match stage.line {
            Some(n) => face.speak(LINES[n].0),
            None => face.hush(),
        }
    }
    face.step(time.delta_secs(), weights.weights_mut());
}

fn interface(mut commands: Commands, fonts: Res<AssetServer>) {
    let font = |size| TextFont {
        font: fonts.load("fonts/SpaceGrotesk-Medium.ttf").into(),
        font_size: FontSize::Px(size),
        ..default()
    };
    commands
        .spawn((
            Balloon,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: percent(18),
                right: percent(18),
                bottom: px(38),
                padding: UiRect::axes(px(26), px(16)),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                border_radius: BorderRadius::all(px(14)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.07, 0.05, 0.13, 0.88)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new("Mine"),
                font(17.),
                TextColor(Color::srgb_u8(0xff, 0x98, 0xc5)),
            ));
            p.spawn((Speech, Text::new(""), font(23.), TextColor(Color::WHITE)));
        });
    commands.spawn((
        Caption,
        Text::new(""),
        font(15.),
        TextColor(Color::srgba(1., 1., 1., 0.85)),
        Node {
            position_type: PositionType::Absolute,
            left: px(18),
            top: px(14),
            ..default()
        },
    ));
}

fn words(
    stage: Res<Stage>,
    faces: Query<&Face>,
    mut balloon: Single<&mut Visibility, With<Balloon>>,
    mut speech: Single<&mut Text, (With<Speech>, Without<Caption>)>,
    mut caption: Single<&mut Text, With<Caption>>,
) {
    balloon.set_if_neq(match stage.line {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    });
    if let (Some(n), Ok(face)) = (stage.line, faces.single()) {
        let shown: String = LINES[n].0.chars().take(face.letters()).collect();
        if speech.0 != shown {
            speech.0 = shown;
        }
    }
    let doing = stage.gesture.map(|(i, _)| i).or(stage.pose);
    let text = format!(
        "WASD anda    1 a 7 magias    Espaço esquiva    H cura    E usa    K dano\n\
         T próxima fala    C perto / longe    ←→ todos os movimentos    ↑↓ expressões\n\
         {}  |  rosto: {}",
        doing.map_or("livre", |i| CLIPS[i].label),
        face::MOODS[stage.mood].0,
    );
    if caption.0 != text {
        caption.0 = text;
    }
}

/// Aproxima a câmera para a conversa, por cima do enquadramento do mapa.
fn approach(
    time: Res<Time>,
    mut stage: ResMut<Stage>,
    view: Res<View>,
    actress: Query<&Transform, (With<Actress>, Without<MainCamera>)>,
    mut camera: Single<(&mut Transform, &Projection), With<MainCamera>>,
    mut materials: ResMut<Assets<Skin>>,
) {
    let goal = f32::from(stage.close);
    if stage.zoom != goal {
        let step = time.delta_secs() * 2.2;
        stage.zoom += (goal - stage.zoom).clamp(-step, step);
    }
    let (Ok(at), Projection::Perspective(lens)) = (actress.single(), camera.1) else {
        return;
    };
    let k = stage.zoom * stage.zoom * (3. - 2. * stage.zoom);
    let fill = Vec4::new(0., 0., 0., 0.62 * k);
    let stale: Vec<_> = materials
        .iter()
        .filter(|(_, m)| m.lit != fill)
        .map(|(id, _)| id)
        .collect();
    for id in stale {
        if let Some(mut m) = materials.get_mut(id) {
            m.lit = fill;
        }
    }
    if k <= 0. {
        return;
    }
    let far = *camera.0;
    let height = 1.85;
    let head = at.translation + Vec3::Y * 1.46;
    let tilt = 0.14f32;
    let flat = far.back().with_y(0.).normalize_or(Vec3::Z);
    let back = flat * tilt.cos() + Vec3::Y * tilt.sin();
    let distance = height * 0.5 / (lens.fov * 0.5).tan();
    let near = Transform::from_translation(head + back * distance)
        .looking_at(head - Vec3::Y * 0.10, Vec3::Y);
    // Caminha pela distância em escala, senão a chegada parece um tranco.
    let far_distance = view.height * 0.5 / (lens.fov * 0.5).tan();
    let d = far_distance * (distance / far_distance).powf(k);
    let turn = far.rotation.slerp(near.rotation, k);
    let focus = (far.translation - far.back() * far_distance).lerp(head - Vec3::Y * 0.10, k);
    *camera.0 = Transform::from_translation(focus + turn * Vec3::Z * d).with_rotation(turn);
}
