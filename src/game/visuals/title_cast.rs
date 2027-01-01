//! Rudeus e Mine no menu principal com os modelos 3D novos: acompanham o mouse
//! com os olhos, cabeça e corpo, reagem às opções do menu e espantam o cursor
//! quando clicados.
use super::{
    art::{AQUA, GLOW, GOLD, PINK, Painter, Shape::*, yaw},
    buckler,
    mine::{
        self, Skin, Wardrobe,
        face::{self, Face, Mask},
    },
    scene::Title,
    title,
};
use crate::game::{
    GameState,
    camera::MainCamera,
    heroes::HeroId,
    sound::Speaker,
    ui::{
        Focus,
        menu::{Choice as MenuChoice, MenuCue},
    },
};
use bevy::{
    gltf::Gltf,
    mesh::morph::MorphWeights,
    picking::pointer::{PointerAction, PointerButton, PointerInput},
    prelude::*,
    world_serialization::WorldInstanceReady,
};
use std::f32::consts::TAU;

/// Modelos dos heróis pré-carregados para o menu principal.
#[derive(Resource)]
struct TitleModels {
    rudeus: Handle<Gltf>,
    mine: Handle<Gltf>,
}

/// Estado do ponteiro no espaço da cena do menu.
#[derive(Resource, Default)]
pub struct PointerTrack {
    /// Posição em coordenadas lógicas da janela ou do alvo do laboratório.
    cursor: Option<Vec2>,
    /// Ponto do mouse projetado num plano logo à frente dos bonecos.
    world: Option<Vec3>,
    ray: Option<Ray3d>,
    just_clicked: bool,
    /// Pontos da janela em cada unidade da interface.
    zoom: f32,
}

impl PointerTrack {
    /// Para que lado do meio da tela o mouse está, de -1 a 1. Sem mouse, no meio.
    pub fn lean(&self, screen: Vec2) -> Vec2 {
        let zoom = self.zoom.max(0.01);
        let at = self.cursor.map_or(Vec2::splat(0.5), |c| c / zoom / screen);
        ((at - 0.5) * 2.).clamp(Vec2::NEG_ONE, Vec2::ONE)
    }
}

/// Acompanha mudanças nas opções do menu para disparar gestos pontuais.
#[derive(Resource, Default)]
pub struct TitleDirector {
    initialized: bool,
    last_choice: MenuChoice,
    last_coop: bool,
    last_sure: bool,
    last_pulse: u32,
}

#[derive(Clone, Copy)]
struct HeroAct {
    clip: usize,
    mood: usize,
    duration: f32,
    elapsed: f32,
    speed: f32,
    swatting: bool,
    look_partner: bool,
    lunge: Vec3,
    burst_at: Option<f32>,
    burst_target: Vec3,
}

#[derive(Default)]
struct HeadBones {
    chest: Option<Entity>,
    neck: Option<Entity>,
    head: Option<Entity>,
}

/// Cada herói vivo na plataforma do menu principal.
#[derive(Component)]
pub struct TitleHero {
    pub id: HeroId,
    home: Vec3,
    base_yaw: f32,
    cur_yaw: f32,
    cur_offset: Vec3,
    spawned: bool,
    player: Option<Entity>,
    face: Option<Entity>,
    nodes: Vec<AnimationNodeIndex>,
    current_clip: Option<usize>,
    clip_fade: f32,
    bones: HeadBones,
    grips: [Option<Entity>; 2],
    aim_yaw: f32,
    aim_pitch: f32,
    aim_weight: f32,
    hovered: bool,
    annoyance: u8,
    calm_timer: f32,
    glare_timer: f32,
    act: Option<HeroAct>,
}

impl TitleHero {
    pub fn new(id: HeroId, home: Vec3, base_yaw: f32) -> Self {
        Self {
            id,
            home,
            base_yaw,
            cur_yaw: base_yaw,
            cur_offset: Vec3::ZERO,
            spawned: false,
            player: None,
            face: None,
            nodes: vec![],
            current_clip: None,
            clip_fade: 0.18,
            bones: HeadBones::default(),
            grips: [None; 2],
            aim_yaw: 0.,
            aim_pitch: 0.,
            aim_weight: 0.,
            hovered: false,
            annoyance: 0,
            calm_timer: 0.,
            glare_timer: 0.,
            act: None,
        }
    }

    /// Já vestido e com os movimentos prontos.
    pub fn ready(&self) -> bool {
        self.player.is_some()
    }

    fn is_swatting(&self) -> bool {
        self.act.is_some_and(|a| a.swatting)
    }

    fn trigger(&mut self, clip_name: &str, mood_name: &str, duration: f32, speed: f32) {
        self.act = Some(HeroAct {
            clip: mine::clip(clip_name),
            mood: face::mood(mood_name),
            duration,
            elapsed: 0.,
            speed,
            swatting: false,
            look_partner: false,
            lunge: Vec3::ZERO,
            burst_at: None,
            burst_target: Vec3::ZERO,
        });
    }

    fn trigger_partner(&mut self, clip_name: &str, mood_name: &str, duration: f32) {
        self.act = Some(HeroAct {
            clip: mine::clip(clip_name),
            mood: face::mood(mood_name),
            duration,
            elapsed: 0.,
            speed: 1.05,
            swatting: false,
            look_partner: true,
            lunge: Vec3::ZERO,
            burst_at: None,
            burst_target: Vec3::ZERO,
        });
    }
}

/// Fagulha ou onda curta disparada quando o boneco espanta o mouse.
#[derive(Component)]
struct SwatSpark {
    vel: Vec3,
    life: f32,
    max_life: f32,
    start_scale: f32,
    expand: bool,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<PointerTrack>()
        .init_resource::<TitleDirector>()
        .add_systems(Startup, load_models)
        .add_systems(OnEnter(GameState::MainMenu), reset_menu_cast)
        .add_systems(
            Update,
            (
                attach_models,
                track_pointer,
                direct_heroes,
                animate_heroes,
                animate_sparks,
            )
                .chain()
                .run_if(in_state(GameState::MainMenu)),
        )
        .add_systems(
            PostUpdate,
            apply_head_aim
                .after(bevy::app::AnimationSystems)
                .before(TransformSystems::Propagate)
                .run_if(in_state(GameState::MainMenu)),
        );
}

fn load_models(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(TitleModels {
        rudeus: server.load("modelos/rudeus.glb"),
        mine: server.load("modelos/mine.glb"),
    });
}

fn reset_menu_cast(
    mut track: ResMut<PointerTrack>,
    mut director: ResMut<TitleDirector>,
    settings: Res<crate::game::settings::Settings>,
    mut skins: ResMut<Assets<Skin>>,
) {
    *track = PointerTrack::default();
    *director = TitleDirector::default();
    // Ao voltar do prólogo escuro, devolve a luz do menu para os materiais com ossos.
    for (_, skin) in skins.iter_mut() {
        skin.mood = title::light();
        skin.shadows = settings.shadows > 0;
    }
}

/// Assim que cada GLB termina de carregar, instancia a cena sob o respectivo `TitleHero`.
fn attach_models(
    mut p: Painter,
    models: Res<TitleModels>,
    gltfs: Res<Assets<Gltf>>,
    mut heroes: Query<(Entity, &mut TitleHero)>,
) {
    let mut painted = false;
    for (entity, mut hero) in &mut heroes {
        if !hero.spawned {
            let handle = match hero.id {
                HeroId::Rudeus => &models.rudeus,
                HeroId::Mine => &models.mine,
            };
            if let Some(scene) = gltfs.get(handle).and_then(|g| g.default_scene.clone()) {
                hero.spawned = true;
                p.commands
                    .spawn((
                        WorldAssetRoot(scene),
                        Transform::from_scale(Vec3::splat(mine::SIZE)),
                        ChildOf(entity),
                    ))
                    .observe(dress_hero);
            }
        }
        painted |= buckler::equip(&mut p, entity, &mut hero.grips);
    }
    if painted {
        p.flush();
    }
}

fn dress_hero(
    scene: On<WorldInstanceReady>,
    mut wardrobe: Wardrobe,
    models: Res<TitleModels>,
    gltfs: Res<Assets<Gltf>>,
    parents: Query<&ChildOf>,
    bones: Query<&Name>,
    mut heroes: Query<&mut TitleHero>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let Ok(outer) = parents.get(scene.entity).map(|c| c.0) else {
        return;
    };
    let Ok(mut hero) = heroes.get_mut(outer) else {
        return;
    };
    let handle = match hero.id {
        HeroId::Rudeus => &models.rudeus,
        HeroId::Mine => &models.mine,
    };
    let Some(gltf) = gltfs.get(handle) else {
        return;
    };
    let lit = Vec4::new(0., 0., 0., 0.08);
    let (player, face) = wardrobe.dress(scene.entity, Some(outer), title::light(), lit);
    for e in wardrobe.children.iter_descendants(scene.entity) {
        let Ok(name) = bones.get(e) else {
            continue;
        };
        match name.as_str() {
            "peito" => hero.bones.chest = Some(e),
            "pescoco" => hero.bones.neck = Some(e),
            "cabeca" => hero.bones.head = Some(e),
            "pega_D" if hero.id == HeroId::Rudeus => hero.grips[0] = Some(e),
            "antebraco_E" if hero.id == HeroId::Rudeus => hero.grips[1] = Some(e),
            _ => {}
        }
    }
    let clips = mine::clips()
        .iter()
        .filter_map(|c| gltf.named_animations.get(c.name).cloned());
    let (graph, nodes) = AnimationGraph::from_clips(clips);
    if let Some(player) = player {
        wardrobe
            .commands
            .entity(player)
            .insert(AnimationGraphHandle(graphs.add(graph)));
    }
    hero.player = player;
    hero.face = face;
    hero.nodes = nodes;
}

/// Atualiza a posição do mouse na cena 3D (funciona tanto na janela quanto no laboratório).
fn track_pointer(
    window: Option<Single<&Window>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut pointers: MessageReader<PointerInput>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    scale: Res<UiScale>,
    mut track: ResMut<PointerTrack>,
) {
    track.zoom = scale.0;
    let mut clicked = mouse.just_pressed(MouseButton::Left);
    let mut from_pointer = None;
    for ev in pointers.read() {
        from_pointer = Some(ev.location.position);
        if matches!(ev.action, PointerAction::Press(PointerButton::Primary)) {
            clicked = true;
        }
    }
    let win_size = window.as_ref().map(|w| w.size());
    let vp_size = camera.0.logical_viewport_size();
    let vp_cursor = if let Some(pos) = window.as_ref().and_then(|w| w.cursor_position()) {
        track.cursor = Some(pos);
        scale_to_viewport(pos, win_size, vp_size)
    } else if let Some(pos) = from_pointer {
        track.cursor = Some(pos);
        Some(pos)
    } else {
        track
            .cursor
            .and_then(|pos| scale_to_viewport(pos, win_size, vp_size))
    };

    track.just_clicked = clicked;
    track.ray = vp_cursor.and_then(|c| camera.0.viewport_to_world(camera.1, c).ok());
    track.world = track.ray.and_then(|ray| {
        let dz = ray.direction.z;
        if dz.abs() < 1e-4 {
            return None;
        }
        let t = (0.85 - ray.origin.z) / dz;
        (t > 0.).then(|| ray.get_point(t))
    });
}

fn scale_to_viewport(pos: Vec2, win: Option<Vec2>, vp: Option<Vec2>) -> Option<Vec2> {
    match (win, vp) {
        (Some(w), Some(v)) if w.x > 0. && w.y > 0. => Some(pos * (v / w)),
        _ => Some(pos),
    }
}

/// Testa se o raio do mouse acerta a cápsula aproximada de um herói no menu.
fn hit_hero(ray: Ray3d, base: Vec3) -> Option<(f32, Vec3)> {
    let foot = base + Vec3::Y * 0.25;
    let top = base + Vec3::Y * 2.25;
    let axis = top - foot;
    let axis_len_sq = axis.length_squared();
    let d = *ray.direction;
    let w0 = ray.origin - foot;
    let a = 1.0_f32;
    let b = d.dot(axis);
    let c = axis_len_sq;
    let dd = d.dot(w0);
    let e = axis.dot(w0);
    let denom = a * c - b * b;
    let mut t_seg = if denom < 1e-5 {
        (e / c).clamp(0., 1.)
    } else {
        ((a * e - b * dd) / denom).clamp(0., 1.)
    };
    let on_seg = foot + axis * t_seg;
    let t_ray = ((on_seg - ray.origin).dot(d)).max(0.);
    let on_ray = ray.origin + d * t_ray;
    // Reajusta o ponto do segmento ao ponto mais próximo no raio.
    t_seg = ((on_ray - foot).dot(axis) / axis_len_sq).clamp(0., 1.);
    let closest_seg = foot + axis * t_seg;
    let dist = on_ray.distance(closest_seg);
    (dist <= 0.56).then_some((t_ray, on_ray))
}

/// Decide as reações dos heróis ao menu, ao hover e aos cliques diretos neles.
#[allow(clippy::too_many_arguments)]
fn direct_heroes(
    time: Res<Time>,
    cue: Res<MenuCue>,
    focus: Res<Focus>,
    track: Res<PointerTrack>,
    mut director: ResMut<TitleDirector>,
    mut speaker: Speaker,
    mut p: Painter,
    title_root: Query<Entity, With<Title>>,
    mut heroes: Query<(&mut TitleHero, &Transform)>,
) {
    let dt = time.delta_secs().min(0.08);
    let menu_open = focus.active(1);

    // 1. Atualiza temporizadores, hover e identifica clique em um dos bonecos.
    let mut hit: Option<(HeroId, f32, Vec3)> = None;
    for (mut hero, tr) in &mut heroes {
        if hero.calm_timer > 0. {
            hero.calm_timer = (hero.calm_timer - dt).max(0.);
            if hero.calm_timer == 0. {
                hero.annoyance = 0;
            }
        }
        if hero.glare_timer > 0. {
            hero.glare_timer = (hero.glare_timer - dt).max(0.);
        }
        let over = if menu_open {
            track.ray.and_then(|ray| hit_hero(ray, tr.translation))
        } else {
            None
        };
        hero.hovered = over.is_some();
        if track.just_clicked
            && let Some((depth, point)) = over
            && hit.is_none_or(|(_, best, _)| depth < best)
        {
            hit = Some((hero.id, depth, point));
        }
    }

    // 2. Clique direto num boneco: ele tenta espantar o mouse e o parceiro reage!
    let root = title_root.iter().next();
    if let Some((clicked_id, _, hit_point)) = hit {
        let mut clicked_level = 1u8;
        for (mut hero, tr) in &mut heroes {
            if hero.id != clicked_id {
                continue;
            }
            hero.annoyance = (hero.annoyance + 1).min(4);
            clicked_level = hero.annoyance;
            hero.calm_timer = 5.2;
            hero.glare_timer = 2.0;

            let to_mouse = (hit_point - (tr.translation + Vec3::Y * 1.15)).with_y(0.);
            let dir = to_mouse.normalize_or(Vec3::Z);
            let (clip_name, mood_name, speed, lunge_amt, burst_delay, sfx) = match hero.annoyance {
                1 => ("sopro", "brava", 1.25, 0.14, 0.20, "vento"),
                2 => ("dardo", "grito", 1.25, 0.20, 0.14, "esquiva"),
                3 => ("orbita", "grito", 1.25, 0.15, 0.22, "vento"),
                _ => {
                    if hero.id == HeroId::Rudeus {
                        ("onda", "esforco", 1.25, 0.18, 0.24, "vento")
                    } else {
                        ("sopro", "grito", 1.35, 0.18, 0.18, "vento")
                    }
                }
            };
            let clip_idx = mine::clip(clip_name);
            let clip_len = mine::clips()[clip_idx].length / speed;
            hero.act = Some(HeroAct {
                clip: clip_idx,
                mood: face::mood(mood_name),
                duration: clip_len,
                elapsed: 0.,
                speed,
                swatting: true,
                look_partner: false,
                lunge: dir * lunge_amt,
                burst_at: Some(burst_delay),
                burst_target: hit_point,
            });
            speaker.play(sfx, 0.26);
            if hero.annoyance >= 3 {
                speaker.play("aviso", 0.16);
            }
            if let Some(root) = root {
                spawn_swat_sparks(&mut p, root, tr.translation, hit_point, hero.id, 6);
            }
        }
        // O outro personagem observa e ri, se assusta ou dá de ombros.
        for (mut hero, _) in &mut heroes {
            if hero.id == clicked_id || hero.is_swatting() {
                continue;
            }
            match clicked_level {
                1 | 3 => hero.trigger_partner("rir", "riso", 1.35),
                2 => hero.trigger_partner("susto", "espanto", 0.95),
                _ => hero.trigger_partner("dar_de_ombros", "ironica", 1.2),
            }
        }
    }

    // 3. Dispara o estouro de fagulhas no auge do golpe de espantar o mouse.
    for (mut hero, tr) in &mut heroes {
        if let Some(act) = &mut hero.act
            && let Some(at) = act.burst_at
            && act.elapsed >= at
        {
            act.burst_at = None;
            if let Some(root) = root {
                let target = track.world.unwrap_or(act.burst_target);
                spawn_swat_sparks(&mut p, root, tr.translation, target, hero.id, 10);
            }
        }
    }

    // 4. Reações às opções do menu (troca de botão ou clique no botão).
    if !director.initialized {
        director.initialized = true;
        director.last_choice = cue.choice;
        director.last_coop = cue.coop;
        director.last_sure = cue.sure;
        director.last_pulse = cue.pulse;
        return;
    }

    let choice_changed = cue.choice != director.last_choice;
    let coop_changed = cue.coop != director.last_coop;
    let sure_changed = cue.sure != director.last_sure;
    let pulsed = cue.pulse != director.last_pulse;
    let left_quit = choice_changed && director.last_choice == MenuChoice::Quit;

    if choice_changed || coop_changed || sure_changed || pulsed {
        for (mut hero, _) in &mut heroes {
            if hero.is_swatting() {
                continue;
            }
            if cue.choice == MenuChoice::Quit {
                // Botão de sair: interrompe qualquer gesto alegre e fica triste na hora.
                hero.act = None;
                hero.glare_timer = 0.;
                continue;
            }
            if sure_changed && cue.sure {
                // Pediu confirmação para apagar o progresso: susto!
                hero.trigger("susto", "espanto", 0.9, 1.05);
                continue;
            }
            if coop_changed {
                if cue.coop && cue.no_pad {
                    hero.trigger("dar_de_ombros", "pensativa", 1.1, 1.);
                } else if cue.coop {
                    let mood = if hero.id == HeroId::Rudeus {
                        "sorrisao"
                    } else {
                        "alegre"
                    };
                    hero.trigger("comemorar", mood, 1.2, 1.05);
                } else if hero.id == HeroId::Rudeus {
                    hero.trigger("apontar", "confiante", 1.0, 1.);
                } else {
                    hero.trigger("dar_de_ombros", "ironica", 1.05, 1.);
                }
                continue;
            }
            if pulsed && cue.coop && cue.no_pad {
                hero.trigger("dar_de_ombros", "pensativa", 1.1, 1.);
                continue;
            }
            if left_quit && matches!(cue.choice, MenuChoice::Continue | MenuChoice::New) {
                // Alívio ao sair do botão "Sair"!
                if hero.id == HeroId::Rudeus {
                    hero.trigger("comemorar", "sorrisao", 1.15, 1.05);
                } else {
                    hero.trigger("acenar", "alegre", 1.1, 1.05);
                }
                continue;
            }
            if choice_changed {
                match cue.choice {
                    MenuChoice::Continue => {
                        if hero.id == HeroId::Mine {
                            hero.trigger("acenar", "alegre", 0.95, 1.);
                        } else {
                            hero.act = None;
                        }
                    }
                    MenuChoice::New if !cue.sure => {
                        if hero.id == HeroId::Rudeus {
                            hero.trigger("comemorar", "sorrisao", 1.1, 1.05);
                        } else {
                            hero.trigger("apontar", "alegre", 0.95, 1.);
                        }
                    }
                    MenuChoice::Controls => {
                        if hero.id == HeroId::Rudeus {
                            hero.trigger("apontar", "confiante", 1., 1.);
                        } else {
                            hero.trigger("abrir_livro", "alegre", 0.6, 1.);
                        }
                    }
                    MenuChoice::Options if hero.id == HeroId::Mine => {
                        hero.trigger("abrir_livro", "pensativa", 0.6, 1.);
                    }
                    _ => {
                        hero.act = None;
                    }
                }
            }
        }
        director.last_choice = cue.choice;
        director.last_coop = cue.coop;
        director.last_sure = cue.sure;
        director.last_pulse = cue.pulse;
    }
}

/// Escolhe o clipe de base e a expressão de cada herói conforme o botão em foco.
fn base_pose(hero: &TitleHero, cue: &MenuCue) -> (&'static str, &'static str) {
    if hero.glare_timer > 0. && (hero.hovered || hero.glare_timer > 0.65) {
        let clip = if hero.annoyance >= 3 {
            "tedio"
        } else {
            "conversa_brava"
        };
        return (clip, "brava");
    }
    let (clip, mut mood) = match cue.choice {
        MenuChoice::Quit => ("triste", "triste"),
        MenuChoice::New if cue.sure => match hero.id {
            HeroId::Rudeus => ("pensar", "medo"),
            HeroId::Mine => ("triste", "medo"),
        },
        // Ele ensina, ela confere no manual.
        MenuChoice::Controls => match hero.id {
            HeroId::Rudeus => ("conversa", "confiante"),
            HeroId::Mine => ("ler_livro", "alegre"),
        },
        MenuChoice::Options => match hero.id {
            HeroId::Rudeus => ("pensar", "pensativa"),
            HeroId::Mine => ("ler_livro", "pensativa"),
        },
        MenuChoice::Mode => {
            if cue.coop && cue.no_pad {
                ("pensar", "pensativa")
            } else if cue.coop {
                match hero.id {
                    HeroId::Rudeus => ("conversa", "sorrisao"),
                    HeroId::Mine => ("conversa", "alegre"),
                }
            } else {
                match hero.id {
                    HeroId::Rudeus => ("conversa", "confiante"),
                    HeroId::Mine => ("tedio", "ironica"),
                }
            }
        }
        MenuChoice::New => match hero.id {
            HeroId::Rudeus => ("parada", "confiante"),
            HeroId::Mine => ("parada", "alegre"),
        },
        MenuChoice::Continue => match hero.id {
            HeroId::Rudeus => ("parada", "confiante"),
            HeroId::Mine => ("parada", "alegre"),
        },
    };
    // Passar o mouse sobre o personagem desperta uma reação sutil no rosto.
    if hero.hovered && cue.choice != MenuChoice::Quit && !cue.sure {
        mood = if hero.annoyance > 0 {
            "ironica"
        } else {
            "sorrisao"
        };
    }
    (clip, mood)
}

/// Toca as animações, expressões faciais, olhar e giro suave do corpo.
fn animate_heroes(
    time: Res<Time>,
    cue: Res<MenuCue>,
    track: Res<PointerTrack>,
    mut heroes: Query<(&mut TitleHero, &mut Transform)>,
    mut players: Query<&mut AnimationPlayer>,
    mut faces: Query<(&mut MorphWeights, &mut Face)>,
) {
    let dt = time.delta_secs().min(0.08);

    for (mut hero, mut tr) in &mut heroes {
        // Avança ação temporária.
        if let Some(act) = &mut hero.act {
            act.elapsed += dt;
            if act.elapsed >= act.duration {
                hero.act = None;
            }
        }

        let (base_clip_name, base_mood_name) = base_pose(&hero, &cue);
        let (want_clip, want_mood, speed, fade, lunge, swatting, look_partner) =
            if let Some(act) = hero.act {
                let k = (act.elapsed / act.duration.max(0.01)).clamp(0., 1.);
                let push = if act.swatting {
                    (k * std::f32::consts::PI).sin()
                } else {
                    0.
                };
                (
                    act.clip,
                    act.mood,
                    act.speed,
                    if act.swatting { 0.08_f32 } else { 0.14_f32 },
                    act.lunge * push,
                    act.swatting,
                    act.look_partner,
                )
            } else {
                (
                    mine::clip(base_clip_name),
                    face::mood(base_mood_name),
                    1.,
                    0.22,
                    Vec3::ZERO,
                    false,
                    false,
                )
            };

        // Transição suave entre clipes.
        if let Some(mut player) = hero.player.and_then(|p| players.get_mut(p).ok())
            && want_clip < hero.nodes.len()
        {
            let first = hero.current_clip.is_none();
            if hero.current_clip != Some(want_clip) {
                hero.current_clip = Some(want_clip);
                hero.clip_fade = fade.max(0.02);
                let node = hero.nodes[want_clip];
                let looped = mine::clips()[want_clip].looped && !swatting;
                if !looped || !player.is_playing_animation(node) {
                    let active = player.start(node);
                    active.set_weight(f32::from(first));
                    if looped {
                        active.repeat();
                    }
                }
            }
            for (i, &node) in hero.nodes.iter().enumerate() {
                let Some(active) = player.animation_mut(node) else {
                    continue;
                };
                let on = i == want_clip;
                let rate = dt / hero.clip_fade;
                let w = active.weight() + (f32::from(on) - active.weight()).clamp(-rate, rate);
                active.set_weight(w);
                if on {
                    active.set_speed(speed);
                } else if w <= 0. {
                    player.stop(node);
                }
            }
        }

        // Calcula alvo do olhar: o parceiro, o mouse ou para a frente.
        let partner_home = title::HOMES
            .iter()
            .find(|h| h.0 != hero.id)
            .map_or(hero.home, |h| h.1);
        let eye_pos = hero.home + hero.cur_offset + Vec3::Y * 1.85;
        let target = if look_partner {
            Some(partner_home + Vec3::Y * 1.85)
        } else {
            track.world
        };

        let sad = cue.choice == MenuChoice::Quit && !swatting && hero.act.is_none();
        let (goal_body_yaw, goal_head_yaw, goal_head_pitch, goal_weight, goal_gaze) =
            if let Some(target) = target {
                let world_dir = target - eye_pos;
                let rel_base = yaw(-hero.base_yaw) * world_dir;
                let raw_yaw_base = rel_base.x.atan2(rel_base.z.max(0.35));

                let body_limit = if swatting || hero.glare_timer > 0. || look_partner {
                    0.58
                } else if sad {
                    0.08
                } else {
                    0.20
                };
                let body_factor = if swatting || look_partner {
                    0.75
                } else if hero.glare_timer > 0. {
                    0.55
                } else {
                    0.28
                };
                let body_yaw =
                    hero.base_yaw + (raw_yaw_base * body_factor).clamp(-body_limit, body_limit);

                let rel_cur = yaw(-hero.cur_yaw) * world_dir;
                let head_yaw = rel_cur.x.atan2(rel_cur.z.max(0.35)).clamp(-0.60, 0.60);
                let mut head_pitch = rel_cur
                    .y
                    .atan2(rel_cur.xz().length().max(0.25))
                    .clamp(-0.30, 0.34);
                let weight = if sad {
                    head_pitch = (head_pitch * 0.35 - 0.18).clamp(-0.35, 0.05);
                    0.35
                } else if want_clip == mine::clip("orbita") || want_clip == mine::clip("esquiva") {
                    0.25
                } else {
                    1.0
                };
                let mut gaze = Vec2::new(
                    (head_yaw / 0.58).clamp(-1., 1.),
                    (head_pitch / 0.42).clamp(-0.9, 0.9),
                );
                if sad {
                    gaze.y = (gaze.y - 0.35).clamp(-1., 0.2);
                }
                (body_yaw, head_yaw, head_pitch, weight, Some(gaze))
            } else {
                (hero.base_yaw, 0., if sad { -0.2 } else { 0. }, 0., None)
            };

        let turn_rate = if swatting { 16. } else { 8. };
        let alpha_body = 1. - (-turn_rate * dt).exp();
        hero.cur_yaw += (goal_body_yaw - hero.cur_yaw) * alpha_body;
        hero.cur_offset = hero.cur_offset.lerp(lunge, 1. - (-16. * dt).exp());

        let alpha_aim = 1. - (-12. * dt).exp();
        hero.aim_yaw += (goal_head_yaw - hero.aim_yaw) * alpha_aim;
        hero.aim_pitch += (goal_head_pitch - hero.aim_pitch) * alpha_aim;
        hero.aim_weight += (goal_weight - hero.aim_weight) * alpha_aim;

        tr.translation = hero.home + hero.cur_offset;
        tr.rotation = yaw(hero.cur_yaw);

        // Atualiza rosto (humor + olhar para o cursor + piscar natural).
        if let Some((mut weights, mut face)) = hero.face.and_then(|f| faces.get_mut(f).ok()) {
            face.mask = Mask::Mood(want_mood);
            face.gaze = goal_gaze;
            face.step(dt, weights.weights_mut());
        }
    }
}

/// Aplica a rotação suave de peito, pescoço e cabeça por cima da animação.
fn apply_head_aim(heroes: Query<&TitleHero>, mut transforms: Query<&mut Transform>) {
    for hero in &heroes {
        let w = hero.aim_weight;
        if w <= 0.001 {
            continue;
        }
        if let Some(chest) = hero.bones.chest
            && let Ok(mut tr) = transforms.get_mut(chest)
        {
            tr.rotation *= Quat::from_rotation_y(hero.aim_yaw * 0.14 * w);
        }
        if let Some(neck) = hero.bones.neck
            && let Ok(mut tr) = transforms.get_mut(neck)
        {
            tr.rotation *= Quat::from_rotation_y(hero.aim_yaw * 0.30 * w)
                * Quat::from_rotation_x(-hero.aim_pitch * 0.35 * w);
        }
        if let Some(head) = hero.bones.head
            && let Ok(mut tr) = transforms.get_mut(head)
        {
            tr.rotation *= Quat::from_rotation_y(hero.aim_yaw * 0.56 * w)
                * Quat::from_rotation_x(-hero.aim_pitch * 0.65 * w);
        }
    }
}

/// Solta pequenas fagulhas na direção do cursor para dar impacto visual ao espantar o mouse.
fn spawn_swat_sparks(
    p: &mut Painter,
    root: Entity,
    hero_pos: Vec3,
    target: Vec3,
    id: HeroId,
    count: usize,
) {
    let origin = hero_pos + Vec3::new(0., 1.25, 0.32);
    let main_dir = (target - origin).normalize_or(Vec3::Z);
    let (primary, accent) = match id {
        HeroId::Rudeus => (GOLD, AQUA),
        HeroId::Mine => (PINK, AQUA),
    };
    // Clarão curto no ponto do tapa.
    let flash_at = origin.lerp(target, 0.52);
    let flash = p.solo(
        root,
        Orb,
        primary | GLOW,
        flash_at,
        Vec3::splat(0.14),
        Quat::IDENTITY,
    );
    p.commands.entity(flash).insert(SwatSpark {
        vel: main_dir * 1.6,
        life: 0.34,
        max_life: 0.34,
        start_scale: 0.14,
        expand: true,
    });
    for i in 0..count {
        let a = i as f32 * TAU / count as f32 + 0.37;
        let spread = Vec3::new(a.cos() * 0.95, a.sin() * 0.95 + 0.25, 0.45);
        let vel = main_dir * (2.2 + (i % 3) as f32 * 0.65) + spread * 1.25;
        let c = if i % 2 == 0 { primary } else { accent };
        let size = 0.06 + (i % 3) as f32 * 0.018;
        let life = 0.48 + (i % 4) as f32 * 0.06;
        let e = p.solo(
            root,
            Orb,
            c | GLOW,
            origin + spread * 0.12,
            Vec3::splat(size),
            Quat::IDENTITY,
        );
        p.commands.entity(e).insert(SwatSpark {
            vel,
            life,
            max_life: life,
            start_scale: size,
            expand: false,
        });
    }
}

fn animate_sparks(
    mut commands: Commands,
    time: Res<Time>,
    mut sparks: Query<(Entity, &mut SwatSpark, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.08);
    let drag = (-5.5 * dt).exp();
    for (e, mut s, mut tr) in &mut sparks {
        s.life -= dt;
        if s.life <= 0. {
            commands.entity(e).despawn();
            continue;
        }
        tr.translation += s.vel * dt;
        s.vel *= drag;
        let k = (s.life / s.max_life).clamp(0., 1.);
        let scale = if s.expand {
            s.start_scale * (1. + (1. - k) * 1.6) * k
        } else {
            s.start_scale * k
        };
        tr.scale = Vec3::splat(scale.max(0.001));
    }
}
