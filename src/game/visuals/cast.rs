//! Vitrine dos bonecos: escolhe um personagem, um movimento e uma expressão, e
//! mostra sobre o mapa de relevo. Não entra no jogo normal.
//!
//! `cargo elenco`, ou `CRISTAIS_ELENCO=1 cargo run --features lab`
mod panel;
mod roster;

use super::{
    Look,
    art::{Painter, yaw},
    buckler::{self, Buckler},
    mine::{
        self, Wardrobe,
        face::{self, Face, Mask},
    },
    motion::{self, Feat, Motion},
    relief::{FOV, Land, START, Scout, mood},
};
use crate::game::camera::{self, MainCamera};
use bevy::{
    asset::io::AssetSourceBuilder, camera::primitives::Aabb, gltf::Gltf, mesh::morph::MorphWeights,
    prelude::*, world_serialization::WorldInstanceReady,
};
use roster::{Act, Body, DRAFTS, Entry, FACES, Figure, Move, RAISED};
use std::{path::PathBuf, sync::LazyLock};

static ASKED: LazyLock<bool> = LazyLock::new(|| {
    std::env::var("CRISTAIS_ELENCO").is_ok() || std::env::args().any(|a| a == "elenco")
});

pub fn requested() -> bool {
    *ASKED
}

/// Pasta do projeto. Fora do `cargo`, vale a pasta de onde se chamou.
fn root() -> PathBuf {
    std::env::var("CARGO_MANIFEST_DIR").map_or_else(|_| ".".into(), PathBuf::from)
}

/// Deixa o Bevy ler os modelos em avaliação. Vem antes dos plugins padrão.
pub fn sources(app: &mut App) {
    app.register_asset_source(
        "prototipos",
        AssetSourceBuilder::platform_default(DRAFTS, None),
    );
}

/// Pausa entre as repetições de um movimento que não é um laço.
const REST: f32 = 0.45;
/// Tempo que um movimento se mistura com o anterior.
const FADE: f32 = 0.14;

/// O que está escolhido na vitrine.
#[derive(Resource)]
pub struct Cast {
    list: Vec<Entry>,
    files: Vec<Option<Handle<Gltf>>>,
    who: usize,
    acts: Vec<Act>,
    act: usize,
    /// Segundos dentro do movimento.
    clock: f32,
    paused: bool,
    speed: f32,
    again: bool,
    /// Expressão fixa. Sem ela, o rosto acompanha o movimento.
    mood: Option<usize>,
    line: Option<usize>,
    /// Conta os pedidos de fala, para a mesma poder tocar de novo.
    said: u32,
    /// O boneco atual tem rosto.
    face: bool,
    /// O boneco escolhido já está no mapa.
    ready: bool,
    /// Muda quando a lista de movimentos muda.
    revision: u32,
    tilt: f32,
    zoom: f32,
}

impl Cast {
    fn entry(&self) -> &Entry {
        &self.list[self.who]
    }

    fn choose(&mut self, who: usize) {
        if who != self.who {
            (self.who, self.zoom, self.ready) = (who, 1., false);
            self.line = None;
        }
    }

    fn play(&mut self, act: usize) {
        if act < self.acts.len() {
            (self.act, self.clock, self.paused) = (act, 0., false);
            self.line = None;
        }
    }

    fn say(&mut self, n: usize) {
        let Some(&(_, _, gesture)) = roster::lines(&self.entry().key).get(n) else {
            return;
        };
        if let Some(i) = self.find(gesture) {
            self.play(i);
        }
        (self.line, self.mood, self.paused) = (Some(n), None, false);
        self.said += 1;
    }

    fn find(&self, clip: &str) -> Option<usize> {
        self.acts
            .iter()
            .position(|a| matches!(&a.what, Move::Clip(name) if name == clip))
    }

    /// Troca a lista de movimentos e fica no mesmo, se o novo boneco o tiver.
    fn learn(&mut self, acts: Vec<Act>) {
        let old = self.acts.get(self.act).map(|a| a.what.clone());
        let same = acts.iter().position(|a| Some(&a.what) == old.as_ref());
        self.act = same.unwrap_or(0);
        if same.is_none() {
            self.clock = 0.;
        }
        self.acts = acts;
        self.revision += 1;
    }

    /// Ordens dos roteiros: `boneco nome`, `movimento nome`, `rosto nome`,
    /// `fala n` e `tempo segundos`, que também pausa.
    pub fn order(&mut self, words: &str) {
        let (name, arg) = words.split_once(' ').unwrap_or((words, ""));
        let done = match name {
            "boneco" => self
                .list
                .iter()
                .position(|e| e.key == arg)
                .map(|i| self.choose(i)),
            "movimento" => self
                .find(arg)
                .or_else(|| self.acts.iter().position(|a| a.label == arg))
                .map(|i| self.play(i)),
            "rosto" => {
                self.mood = FACES.iter().position(|f| f.0 == arg);
                Some(())
            }
            "fala" => arg.parse().ok().map(|n| self.say(n)),
            "tempo" => arg.parse().ok().map(|t| {
                (self.clock, self.paused) = (t, true);
            }),
            _ => None,
        };
        if done.is_none() {
            error!("ordem desconhecida: {words}");
        }
    }
}

/// O boneco que está no mapa. O nó de fora anda e gira, o de dentro se mexe.
#[derive(Component)]
struct Performer {
    who: usize,
    rig: Rig,
    /// Altura e largura do boneco, para a câmera.
    size: Vec2,
    last: Vec3,
    pace: f32,
    stride: f32,
    said: u32,
    /// Ossos à espera do martelo e do escudo.
    grips: [Option<Entity>; 2],
}

enum Rig {
    Waiting,
    Bones {
        player: Entity,
        face: Option<Entity>,
        /// Mesma ordem de `Cast::acts`.
        nodes: Vec<AnimationNodeIndex>,
    },
    Pieces {
        inner: Entity,
        figure: Figure,
    },
}

pub fn plugin(app: &mut App) {
    let list = roster::roster(&root());
    app.insert_resource(Cast {
        files: vec![None; list.len()],
        list,
        who: 0,
        acts: vec![],
        act: 0,
        clock: 0.,
        paused: false,
        speed: 1.,
        again: true,
        mood: None,
        line: None,
        said: 0,
        face: false,
        ready: false,
        revision: 0,
        tilt: 0.24,
        zoom: 1.,
    })
    .add_plugins((mine::skins, buckler::plugin, panel::plugin))
    .add_systems(Startup, load)
    .add_systems(
        Update,
        (stand, arm, keys, perform.before(motion::animate), express).chain(),
    )
    .add_systems(
        PostUpdate,
        (measure, film).chain().before(TransformSystems::Propagate),
    );
}

fn load(mut cast: ResMut<Cast>, server: Res<AssetServer>) {
    let cast = &mut *cast;
    for (entry, file) in cast.list.iter().zip(&mut cast.files) {
        if let Body::Model(path) = &entry.body {
            *file = Some(server.load(path.clone()));
        }
    }
}

/// O lugar mais aberto perto do começo do mapa: chão plano em volta, para os
/// chefes caberem, e nada alto entre ele e a câmera.
fn clearing(land: &Land) -> Vec2 {
    let toward = camera::relative(Vec2::NEG_Y);
    let room = |at: Vec2| {
        let floor = land.top(at);
        let level = |r: f32| {
            (0..16).all(|i| {
                let p = at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 16.) * r;
                land.top(p) == floor
            })
        };
        let open = (1..14).all(|i| land.top(at + toward * i as f32) <= floor + 0.5);
        let radius = (1..12)
            .map(|i| i as f32 * 0.5)
            .take_while(|&r| level(r))
            .last();
        if open { radius.unwrap_or(0.) } else { 0. }
    };
    let spots =
        (-28..=28).flat_map(|x| (-28..=28).map(move |z| Vec2::new(x as f32, z as f32) * 0.5));
    // Empate fica com o mais perto do começo.
    spots
        .map(|d| (room(START + d) - d.length() * 0.02, START + d))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(START, |best| best.1)
}

/// Troca o boneco do mapa.
fn stand(
    mut p: Painter,
    mut cast: ResMut<Cast>,
    land: Option<Res<Land>>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    server: Res<AssetServer>,
    old: Query<(Entity, &Performer, &Transform)>,
    mut broken: Local<Option<usize>>,
    mut home: Local<Option<Vec2>>,
) {
    let Some(land) = land else {
        return;
    };
    let was = old.iter().next();
    if was.is_some_and(|(_, w, _)| w.who == cast.who) {
        return;
    }
    let who = cast.who;
    // O arquivo ainda está abrindo: o anterior fica até lá.
    let model = match &cast.files[who] {
        Some(file) => match gltfs.get(file) {
            Some(gltf) => Some(gltf),
            None => {
                if server.load_state(file).is_failed() && *broken != Some(who) {
                    *broken = Some(who);
                    error!("não consegui abrir o modelo de {}", cast.entry().name);
                }
                return;
            }
        },
        None => None,
    };
    // Quem saiu andando volta ao lugar aberto. Quem só girou fica como estava.
    let home = *home.get_or_insert_with(|| clearing(&land));
    let place = match was {
        Some((_, _, at)) if at.translation.xz().distance(home) < 0.1 => *at,
        _ => Transform::from_xyz(home.x, land.top(home), home.y)
            .with_rotation(yaw(camera::ANGLE + 0.35)),
    };
    if let Some((e, ..)) = was {
        p.commands.entity(e).despawn();
    }
    let outer = p
        .commands
        .spawn((
            Scout::at(place.translation.y),
            Motion::default(),
            Look::default(),
            place,
            Visibility::default(),
        ))
        .id();
    let mut rig = Rig::Waiting;
    match (&cast.entry().body.clone(), model) {
        (Body::Model(_), Some(gltf)) => {
            let found = gltf
                .named_animations
                .iter()
                .filter_map(|(name, clip)| Some((name.to_string(), clips.get(clip)?.duration())))
                .collect();
            let mut acts = roster::clips(found);
            if cast.entry().key == "rudeus" {
                acts.extend(roster::raised(&acts));
            }
            cast.learn(acts);
            if let Some(scene) = gltf.default_scene.clone() {
                p.commands
                    .spawn((
                        WorldAssetRoot(scene),
                        Transform::from_scale(Vec3::splat(mine::SIZE * 0.86)),
                        ChildOf(outer),
                    ))
                    .observe(ready);
            }
        }
        (Body::Pieces(figure), _) => {
            cast.learn(roster::feats(*figure));
            let inner = p.actor(outer, Vec3::ZERO, Quat::IDENTITY);
            figure.paint(&mut p, inner);
            let lit = p.lamps.sample(place.translation + Vec3::Y * 0.9);
            p.commands
                .entity(inner.entity)
                .insert((Motion::default(), Look { lit, ..default() }));
            p.flush();
            (cast.face, cast.ready) = (false, true);
            rig = Rig::Pieces {
                inner: inner.entity,
                figure: *figure,
            };
        }
        _ => {}
    }
    p.commands.entity(outer).insert(Performer {
        who,
        rig,
        size: Vec2::new(1.2, 2.03),
        last: place.translation,
        pace: 0.,
        stride: 0.,
        said: cast.said,
        grips: [None; 2],
    });
}

/// A cena do modelo abriu: liga os movimentos, o rosto e o material do jogo.
fn ready(
    scene: On<WorldInstanceReady>,
    mut wardrobe: Wardrobe,
    mut cast: ResMut<Cast>,
    gltfs: Res<Assets<Gltf>>,
    parents: Query<&ChildOf>,
    mut performers: Query<&mut Performer>,
    bones: Query<&Name>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let Ok(outer) = parents.get(scene.entity).map(|p| p.0) else {
        return;
    };
    let Ok(mut performer) = performers.get_mut(outer) else {
        return;
    };
    let Some(gltf) = cast.files[performer.who]
        .as_ref()
        .and_then(|f| gltfs.get(f))
    else {
        return;
    };
    // Luz da câmera no rosto, como na conversa do protótipo da Mine.
    let lit = Vec4::new(0., 0., 0., 0.4);
    let (player, face) = wardrobe.dress(scene.entity, Some(outer), mood(), lit);
    let Some(player) = player else {
        error!("{} veio sem movimentos", cast.entry().name);
        return;
    };
    if cast.list[performer.who].key == "rudeus" {
        for e in wardrobe.children.iter_descendants(scene.entity) {
            match bones.get(e).map(Name::as_str) {
                Ok("pega_D") => performer.grips[0] = Some(e),
                Ok("antebraco_E") => performer.grips[1] = Some(e),
                _ => {}
            }
        }
    }
    let wanted = cast.acts.iter().filter_map(|a| match &a.what {
        Move::Clip(name) => gltf.named_animations.get(name.as_str()).cloned(),
        Move::Feat(_) => None,
    });
    let (graph, nodes) = AnimationGraph::from_clips(wanted);
    wardrobe
        .commands
        .entity(player)
        .insert(AnimationGraphHandle(graphs.add(graph)));
    (cast.face, cast.ready) = (face.is_some(), true);
    performer.rig = Rig::Bones {
        player,
        face,
        nodes,
    };
}

/// Entrega o martelo e o escudo ao Rudeus, e ergue o escudo quando o movimento pede.
fn arm(
    mut p: Painter,
    cast: Res<Cast>,
    mut performers: Query<(Entity, &mut Performer)>,
    mut shields: Query<&mut Buckler>,
) {
    for (e, mut who) in &mut performers {
        if who.grips.iter().any(Option::is_some) && buckler::equip(&mut p, e, &mut who.grips) {
            p.flush();
        }
    }
    let up = cast.acts.get(cast.act).is_some_and(|a| a.label == RAISED);
    for mut shield in &mut shields {
        shield.raised = up;
    }
}

fn keys(keys: Res<ButtonInput<KeyCode>>, mut cast: ResMut<Cast>, mut time: ResMut<Time<Virtual>>) {
    let step = |a, b| i32::from(keys.just_pressed(a)) - i32::from(keys.just_pressed(b));
    let turn = |now: usize, by: i32, n: usize| (now as i32 + by).rem_euclid(n as i32) as usize;
    let by = step(KeyCode::ArrowDown, KeyCode::ArrowUp);
    if by != 0 && !cast.acts.is_empty() {
        let next = turn(cast.act, by, cast.acts.len());
        cast.play(next);
    }
    let by = step(KeyCode::ArrowRight, KeyCode::ArrowLeft);
    if by != 0 {
        let next = turn(cast.who, by, cast.list.len());
        cast.choose(next);
    }
    if keys.just_pressed(KeyCode::Space) {
        cast.paused ^= true;
    }
    // Quadro a quadro, a trinta por segundo.
    let by = step(KeyCode::Period, KeyCode::Comma);
    if by != 0
        && let Some(length) = cast.acts.get(cast.act).map(|a| a.length)
    {
        cast.paused = true;
        cast.clock = (cast.clock.min(length) + by as f32 / 30.).rem_euclid(length);
    }
    let walking = [KeyCode::KeyW, KeyCode::KeyA, KeyCode::KeyS, KeyCode::KeyD];
    if keys.any_just_pressed(walking) {
        cast.paused = false;
        cast.line = None;
    }
    // O relógio do jogo inteiro obedece: a chama do mapa também para.
    if time.is_paused() != cast.paused {
        if cast.paused {
            time.pause();
        } else {
            time.unpause();
        }
    }
    if time.relative_speed() != cast.speed {
        time.set_relative_speed(cast.speed);
    }
}

fn perform(
    time: Res<Time>,
    real: Res<Time<Real>>,
    mut cast: ResMut<Cast>,
    mut performer: Query<(&mut Performer, &Transform)>,
    mut players: Query<&mut AnimationPlayer>,
    mut pieces: Query<(&mut Motion, &mut Transform), Without<Performer>>,
) {
    let Ok((mut who, at)) = performer.single_mut() else {
        return;
    };
    let dt = time.delta_secs();
    if dt > 0. {
        let speed = (at.translation - who.last).xz().length() / dt;
        who.pace += (speed.min(12.) - who.pace) * (1. - (-18. * dt).exp());
    }
    who.last = at.translation;
    let walking = who.pace > 0.6;
    let Some(act) = cast.acts.get(cast.act) else {
        return;
    };
    let (length, looped) = (act.length, act.looped);
    if !walking {
        let end = if looped { length } else { length + REST };
        let next = cast.clock + dt;
        if looped || cast.again {
            cast.clock = next % end;
        } else {
            cast.clock = next.min(length);
        }
    }
    let gait = walking.then(|| {
        cast.find("correr").or_else(|| {
            cast.acts
                .iter()
                .position(|a| a.what == Move::Feat(Feat::Walk))
        })
    });
    let now = gait.flatten().unwrap_or(cast.act);
    if walking {
        let speed = match &cast.acts[now].what {
            Move::Clip(name) => {
                let stride = mine::known(name).map_or(1., |c| c.pace) * mine::SIZE * 0.86;
                (who.pace / stride.max(0.1)).clamp(0.55, 1.6)
            }
            Move::Feat(_) => who.pace / 3.,
        };
        who.stride += dt * speed;
    } else {
        who.stride = 0.;
    }
    let act = &cast.acts[now];
    let t = if walking { who.stride } else { cast.clock };
    let t = if act.looped {
        t % act.length
    } else {
        t.min(act.length - 0.002)
    };
    match &who.rig {
        Rig::Waiting => {}
        Rig::Bones { player, nodes, .. } => {
            let Ok(mut player) = players.get_mut(*player) else {
                return;
            };
            // A mistura segue o relógio de verdade: com a pausa, o quadro
            // escolhido na linha do tempo ainda aparece.
            let first = player.playing_animations().next().is_none();
            let rate = if first { 1. } else { real.delta_secs() / FADE };
            for (i, &node) in nodes.iter().enumerate() {
                let on = i == now;
                if on && !player.is_playing_animation(node) {
                    player.play(node).set_speed(0.).set_weight(0.).repeat();
                }
                let Some(active) = player.animation_mut(node) else {
                    continue;
                };
                let goal = f32::from(on);
                let w = active.weight() + (goal - active.weight()).clamp(-rate, rate);
                active.set_weight(w);
                if on {
                    active.seek_to(t);
                } else if w <= 0. {
                    player.stop(node);
                }
            }
        }
        Rig::Pieces { inner, figure } => {
            if let (Move::Feat(feat), Ok((mut motion, mut place))) =
                (&act.what, pieces.get_mut(*inner))
            {
                *place = motion.perform(*feat, t, figure.build());
            }
        }
    }
}

/// Rosto: a expressão escolhida, a da fala ou a do movimento, nesta ordem.
fn express(
    time: Res<Time>,
    real: Res<Time<Real>>,
    cast: Res<Cast>,
    mut performer: Query<(&mut Performer, &mut Look)>,
    mut faces: Query<(&mut MorphWeights, &mut Face)>,
) {
    let Ok((mut who, mut look)) = performer.single_mut() else {
        return;
    };
    let Rig::Bones { face: Some(at), .. } = who.rig else {
        return;
    };
    let Ok((mut weights, mut face)) = faces.get_mut(at) else {
        return;
    };
    let line = cast
        .line
        .and_then(|n| roster::lines(&cast.entry().key).get(n));
    let mood = cast.mood.unwrap_or_else(|| {
        let name = match (line, cast.acts.get(cast.act).map(|a| &a.what)) {
            (Some(line), _) => Some(line.1),
            (_, Some(Move::Clip(clip))) => mine::mien(clip),
            _ => None,
        };
        name.map_or(0, face::mood)
    });
    face.mask = Mask::Mood(mood);
    match line {
        Some(line) if who.said != cast.said => {
            face.speak(line.0);
            who.said = cast.said;
        }
        None => face.hush(),
        _ => {}
    }
    // Com a pausa, a boca da fala para, mas dá para trocar de expressão.
    let dt = if cast.paused && line.is_none() {
        real.delta_secs()
    } else {
        time.delta_secs()
    };
    face.step(dt, weights.weights_mut());
    look.blush = face.blush();
}

/// Mede o boneco de peças pelas malhas, uma vez, para a câmera caber nele.
fn measure(
    mut performer: Query<&mut Performer>,
    places: Query<&GlobalTransform>,
    children: Query<&Children>,
    boxes: Query<(&Aabb, &GlobalTransform)>,
    mut done: Local<Option<usize>>,
) {
    let Ok(mut who) = performer.single_mut() else {
        return;
    };
    let Rig::Pieces { inner, figure } = who.rig else {
        *done = None;
        return;
    };
    if *done == Some(who.who) {
        return;
    }
    // No espaço do próprio boneco: caído ou encolhido, ele mede o mesmo.
    let Ok(at) = places.get(inner) else {
        return;
    };
    if at.scale().min_element() < 0.05 {
        return;
    }
    let back = at.affine().inverse();
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for e in children.iter_descendants(inner) {
        // Quem acabou de nascer ainda não tem lugar no mundo.
        let Ok((aabb, place)) = boxes.get(e) else {
            continue;
        };
        if *place == GlobalTransform::IDENTITY {
            return;
        }
        let to = back * place.affine();
        for i in 0..8 {
            let side = |bit: i32| if i & bit == 0 { -1. } else { 1. };
            let corner = Vec3::from(aabb.center)
                + Vec3::from(aabb.half_extents) * Vec3::new(side(1), side(2), side(4));
            let p = to.transform_point3(corner);
            (lo, hi) = (lo.min(p), hi.max(p));
        }
    }
    if lo.x < hi.x {
        let wide = (hi.x - lo.x).max(hi.z - lo.z);
        let build = figure.build();
        who.size = Vec2::new(wide * build.size, (hi.y * build.size + build.fly).max(0.6));
        *done = Some(who.who);
    }
}

/// Câmera de perto, com o boneco no vão entre os painéis. Andando, ela sobe para
/// o ângulo do jogo, senão as paredes tapam o caminho.
fn film(
    time: Res<Time<Real>>,
    cast: Res<Cast>,
    hidden: Res<panel::Hidden>,
    performer: Query<(&Performer, &Transform), Without<MainCamera>>,
    mut camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
    mut state: Local<Option<(Vec3, Vec2, f32)>>,
) {
    let Ok((who, at)) = performer.single() else {
        return;
    };
    let dt = time.delta_secs();
    let ease = |rate: f32| 1. - (-rate * dt).exp();
    let (feet, size, walk) = state.get_or_insert((at.translation, who.size, 0.));
    *feet = feet.lerp(at.translation, ease(14.));
    *size = size.lerp(who.size, ease(8.));
    *walk += (f32::from(who.pace > 0.6) - *walk) * ease(if who.pace > 0.6 { 5. } else { 2.2 });
    let k = *walk;
    // A largura conta menos: a tela é mais larga do que alta.
    let near = (size.y * 1.55).max(size.x * 1.15) * cast.zoom;
    let height = near.lerp(near.max(9.), k);
    let tilt = cast.tilt.lerp(camera::TILT.max(cast.tilt), k);
    // De perto, o foco sobe da cintura para o rosto.
    let part = 0.5 + 0.33 * ((1. - cast.zoom) / 0.6).clamp(0., 1.);
    let middle = *feet + Vec3::Y * size.y * part;
    let flat = camera::position(Vec2::ZERO).back().with_y(0.).normalize();
    let back = flat * tilt.cos() + Vec3::Y * tilt.sin();
    let distance = height * 0.5 / (FOV * 0.5).tan();
    let mut place =
        Transform::from_translation(middle + back * distance).looking_to(-back, Vec3::Y);
    if !hidden.0 {
        // Os painéis tiram mais do lado direito e um pouco de baixo.
        let (right, up) = (place.right(), place.up());
        place.translation += (*right * (panel::RIGHT - panel::LEFT) / 1440. - *up * 0.05) * height;
    }
    *camera.0 = place;
    *camera.1 = Projection::Perspective(PerspectiveProjection {
        fov: FOV,
        near: 0.3,
        ..default()
    });
}
