//! Quem mora na cidade, na tela: os oito moradores, com modelo próprio, e os figurantes,
//! montados com as peças de um guarda-roupa. Também o que o Rudeus carrega nas missões e as
//! patas que a Faísca deixou no chão.
use super::{
    Body, Pose, Stage,
    actors::{Reel, TALL, Take, Troupe},
    canvas::Ink,
    fx::{self, Swarm},
};
use crate::game::{
    prologue::{
        city,
        folk::{Person, Soul},
        game::{Cargo, Game},
        kit::Step,
        rooms::{self, Map},
    },
    rules::{RUDEUS, angle_of, land::SCALE},
    visuals::{
        Look,
        art::{Shape::*, *},
        mine::{self, Skin, Wardrobe, face, face::Face},
        surfaces::*,
    },
};
use bevy::{
    gltf::{Gltf, GltfMaterial, GltfMesh, GltfNode, GltfSkin},
    platform::collections::HashMap,
    prelude::*,
    world_serialization::WorldInstanceReady,
};
use std::{f32::consts::PI, sync::Arc};

mod loom;
use loom::{Cloth, Loom};

/// Até que distância da dupla alguém tem boneco, em passos.
const CAST: f32 = 25.;

/// Um movimento do arquivo.
pub struct Tune {
    name: String,
    length: f32,
}
/// Os movimentos de um modelo, já no grafo que todos com ele dividem.
#[derive(Clone)]
pub struct Score {
    graph: Handle<AnimationGraph>,
    nodes: Vec<AnimationNodeIndex>,
    tunes: Arc<Vec<Tune>>,
}

impl Score {
    fn new(
        gltf: &Gltf,
        clips: &Assets<AnimationClip>,
        graphs: &mut Assets<AnimationGraph>,
    ) -> Option<Self> {
        let mut named: Vec<_> = gltf.named_animations.iter().collect();
        named.sort_by(|a, b| a.0.cmp(b.0));
        let mut graph = AnimationGraph::new();
        let (root, mut nodes, mut tunes) = (graph.root, vec![], vec![]);
        for (name, clip) in named {
            tunes.push(loom::tune(name, clips.get(clip)?.duration()));
            nodes.push(graph.add_clip(clip.clone(), 1., root));
        }
        Some(Self {
            graph: graphs.add(graph),
            nodes,
            tunes: Arc::new(tunes),
        })
    }
    fn find(&self, name: &str) -> Option<usize> {
        self.tunes.iter().position(|t| t.name == name)
    }
}

/// Os modelos da cidade e quem já está de pé.
#[derive(Resource, Default)]
pub struct Village {
    residents: HashMap<Soul, Handle<Gltf>>,
    scores: HashMap<Soul, Score>,
    wardrobe: Handle<Gltf>,
    loom: Option<Loom>,
    shown: HashMap<usize, Entity>,
    /// O mapa, a sala e quantos moram nela: se mudar, todos saem de cena.
    place: (u32, usize, usize),
    cargo: Option<(Entity, Cargo)>,
    trail: Option<(Entity, usize)>,
    paper: Option<Entity>,
}

/// O boneco de alguém da cidade.
#[derive(Component)]
pub struct Folk {
    who: usize,
    soul: Soul,
    score: Option<Score>,
    reel: Reel,
    player: Option<Entity>,
    face: Option<Entity>,
    /// A mão da Varga, para a tocha.
    hand: Option<Entity>,
    torch: Option<Entity>,
    /// Movimento que se faz uma vez: qual, em que instante está, e se acabou de começar.
    gesture: Option<(usize, f32, bool)>,
    act: u32,
    line: u32,
    /// Ainda não deu o primeiro passo: cada um começa de um ponto diferente.
    fresh: bool,
    arms: [Option<Arm>; 2],
}
/// Um braço que abre por cima do movimento, para não entrar na roupa.
struct Arm {
    bone: Entity,
    open: f32,
    goal: f32,
    last: Option<(Quat, Quat)>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Village>()
        .add_systems(
            OnExit(crate::game::GameState::Prologue),
            |mut v: ResMut<Village>| *v = default(),
        )
        .add_systems(
            PostUpdate,
            spread
                .after(bevy::app::AnimationSystems)
                .before(TransformSystems::Propagate)
                .run_if(resource_exists::<Stage>),
        );
}

/// Começa a abrir os modelos já no fim do prólogo, para a cidade não nascer vazia.
pub fn prepare(stage: Res<Stage>, server: Res<AssetServer>, mut village: ResMut<Village>) {
    let near = {
        let g = stage.game();
        g.map() == Map::City || g.room == rooms::HEART
    };
    if !near || !village.residents.is_empty() {
        return;
    }
    for (soul, file) in Soul::RESIDENTS {
        let model = server.load(format!("modelos/{file}.glb"));
        village.residents.insert(soul, model);
    }
    village.wardrobe = server.load("modelos/figurantes.glb");
}

fn dress(
    scene: On<WorldInstanceReady>,
    mut wardrobe: Wardrobe,
    stage: Option<Res<Stage>>,
    mut village: ResMut<Village>,
    gltfs: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    parents: Query<&ChildOf>,
    names: Query<&Name>,
    mut all: Query<&mut Folk>,
) {
    let (Some(stage), Ok(outer)) = (stage, parents.get(scene.entity).map(|c| c.0)) else {
        return;
    };
    let Ok(mut folk) = all.get_mut(outer) else {
        return;
    };
    let village = &mut *village;
    let soul = folk.soul;
    if !village.scores.contains_key(&soul) {
        let gltf = village.residents.get(&soul).and_then(|m| gltfs.get(m));
        let Some(score) = gltf.and_then(|g| Score::new(g, &clips, &mut graphs)) else {
            return;
        };
        village.scores.insert(soul, score);
    }
    let score = village.scores[&soul].clone();
    let lit = Vec4::new(0., 0., 0., 0.08);
    let (player, face) = wardrobe.dress(scene.entity, Some(outer), stage.mood, lit);
    if let Some(player) = player {
        let graph = AnimationGraphHandle(score.graph.clone());
        wardrobe.commands.entity(player).insert(graph);
    }
    if soul == Soul::Varga {
        folk.hand = wardrobe
            .children
            .iter_descendants(scene.entity)
            .find(|e| names.get(*e).is_ok_and(|n| n.as_str() == "pega_D"));
    }
    folk.reel = Reel::new(score.nodes.clone());
    (folk.player, folk.face, folk.score) = (player, face, Some(score));
}

/// Alturas do corpo por segundo, andando e correndo, no clipe de cada um.
fn stride(soul: Soul) -> [f32; 2] {
    match soul {
        Soul::Varga => [0.437, 1.966],
        Soul::Odete => [0.243, 0.902],
        Soul::Brasa => [0.438, 1.82],
        Soul::Selenio => [0.199, 0.75],
        Soul::Tico => [0.541, 1.437],
        Soul::Nilo => [0.186, 0.717],
        Soul::Iris => [0.383, 1.411],
        Soul::Faisca => [0.215, 1.232],
        Soul::Extra(_) => [0.3764, 1.3438],
    }
}

/// De perto, numa cena ao lado do fogão da Odete, a luz dele estouraria os rostos.
pub fn dim(g: &Game) -> f32 {
    if g.lens.is_some() && g.room == city::TAVERN {
        0.45
    } else {
        1.
    }
}

/// O tamanho do boneco, em blocos.
fn height(soul: Soul) -> f32 {
    TALL * match soul {
        Soul::Extra(n) => loom::sheet(n).altura,
        _ => soul.size(),
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct Shelves<'w> {
    gltfs: Res<'w, Assets<Gltf>>,
    nodes: Res<'w, Assets<GltfNode>>,
    skins: Res<'w, Assets<GltfSkin>>,
    pieces: Res<'w, Assets<GltfMesh>>,
    clips: Res<'w, Assets<AnimationClip>>,
    paints: Res<'w, Assets<GltfMaterial>>,
    graphs: ResMut<'w, Assets<AnimationGraph>>,
    coats: ResMut<'w, Assets<Skin>>,
}

/// Põe de pé quem está por perto e tira quem ficou longe.
pub fn gather(
    stage: Res<Stage>,
    mut village: ResMut<Village>,
    mut shelves: Shelves,
    mut p: Painter,
) {
    let g = stage.game();
    let village = &mut *village;
    let place = (g.serial, g.room, g.folk.len());
    if village.place != place {
        village.place = place;
        for (_, e) in village.shown.drain() {
            p.commands.entity(e).despawn();
        }
    }
    if g.map() != Map::City {
        return;
    }
    if village.loom.is_none()
        && let Some(gltf) = shelves.gltfs.get(&village.wardrobe)
    {
        let paint = gltf.materials.first().and_then(|m| shelves.paints.get(m));
        let paint = paint.and_then(|m| m.base_color_texture.clone());
        let skin = Skin::woven(
            paint.unwrap_or_default(),
            stage.mood,
            p.settings.shadows > 0,
        );
        let skin = shelves.coats.add(skin);
        let score = Score::new(gltf, &shelves.clips, &mut shelves.graphs);
        let cloth = Cloth {
            gltf,
            nodes: &shelves.nodes,
            skins: &shelves.skins,
            pieces: &shelves.pieces,
        };
        village.loom = score.and_then(|s| Loom::new(&cloth, s, skin));
    }
    let us = g.world.heroes.each_ref().map(|h| h.at);
    let far = |p: &Person| us.iter().map(|u| u.distance(p.at)).fold(1e4, f32::min);
    village.shown.retain(|k, e| {
        let keep = g
            .folk
            .get(*k)
            .is_some_and(|p| p.room == g.room && far(p) < CAST + 4.);
        if !keep {
            p.commands.entity(*e).despawn();
        }
        keep
    });
    // Vestir muita gente de uma vez engasga. Os de mais perto vêm primeiro.
    let mut wait: Vec<(usize, &Person)> = g
        .folk
        .iter()
        .enumerate()
        .filter(|(k, p)| p.room == g.room && far(p) < CAST && !village.shown.contains_key(k))
        .collect();
    wait.sort_by(|a, b| far(a.1).total_cmp(&far(b.1)));
    for (k, who) in wait.into_iter().take(2) {
        let mut folk = Folk {
            who: k,
            soul: who.soul,
            score: None,
            reel: default(),
            player: None,
            face: None,
            hand: None,
            torch: None,
            gesture: None,
            act: who.act.0,
            line: 0,
            fresh: true,
            arms: default(),
        };
        let outer = p
            .commands
            .spawn((
                ChildOf(stage.root),
                Transform::from_translation(who.pos() * SCALE),
                Visibility::default(),
                Look::default(),
            ))
            .id();
        match who.soul {
            Soul::Extra(n) => {
                let (Some(loom), Some(gltf)) =
                    (&mut village.loom, shelves.gltfs.get(&village.wardrobe))
                else {
                    p.commands.entity(outer).despawn();
                    return;
                };
                let cloth = Cloth {
                    gltf,
                    nodes: &shelves.nodes,
                    skins: &shelves.skins,
                    pieces: &shelves.pieces,
                };
                let soup = who.pose == "sentada_comer";
                let size = height(who.soul);
                let (commands, meshes) = (&mut p.commands, &mut *p.meshes);
                let made = loom.weave(commands, meshes, &cloth, outer, n, soup, size);
                folk.arms = made.arms.map(|bone| {
                    bone.map(|bone| Arm {
                        bone,
                        open: 0.,
                        goal: 0.,
                        last: None,
                    })
                });
                folk.reel = Reel::new(loom.score.nodes.clone());
                folk.score = Some(loom.score.clone());
                (folk.player, folk.face) = (Some(made.player), Some(made.face));
            }
            soul => {
                let model = village.residents.get(&soul);
                let scene = model
                    .and_then(|m| shelves.gltfs.get(m))
                    .and_then(|f| f.default_scene.clone());
                let Some(scene) = scene else {
                    p.commands.entity(outer).despawn();
                    continue;
                };
                p.commands
                    .spawn((
                        WorldAssetRoot(scene),
                        Transform::from_scale(Vec3::splat(height(soul))),
                        ChildOf(outer),
                    ))
                    .observe(dress);
            }
        }
        p.commands.entity(outer).insert(folk);
        village.shown.insert(k, outer);
    }
}

impl Folk {
    /// O movimento que se repete agora.
    fn base(&self, g: &Game, p: &Person, speaks: bool) -> &'static str {
        if p.pace > 2. {
            return "correr";
        }
        if p.pace > 0. {
            return "andar";
        }
        let act = g.line.as_ref().filter(|_| speaks).map(|l| l.act);
        match act {
            Some(_) if p.seat.is_some() => "sentada_conversa",
            Some(act) if self.loops(act) => act,
            Some(_) => "conversa",
            // Quem ouve a dupla larga o que estava fazendo.
            None if g.chatting == Some(self.who) && !g.quiet() && p.seat.is_none() => "parada",
            None => p.pose,
        }
    }
    fn loops(&self, clip: &str) -> bool {
        let known = mine::known(clip).map(|c| c.looped);
        self.soul.own(clip).or(known).unwrap_or(false)
    }
}

pub fn act(
    time: Res<Time>,
    stage: Res<Stage>,
    mut p: Painter,
    mut all: Query<(Entity, &mut Folk, &mut Transform, &mut Look)>,
    mut players: Query<&mut AnimationPlayer>,
    mut faces: Query<(&mut MorphWeightsOf, &mut Face)>,
    mut seen: Query<&mut Visibility>,
    mut brands: Query<&mut Transform, Without<Folk>>,
    bones: Query<&GlobalTransform>,
) {
    let g = stage.game();
    let dt = time.delta_secs().max(1e-4);
    let speaker = g.line.as_ref().and_then(|l| g.speaker(l.who));
    for (outer, mut folk, mut place, mut look) in &mut all {
        let Some(who) = g.folk.get(folk.who).filter(|p| p.soul == folk.soul) else {
            continue;
        };
        let now = Pose {
            at: who.pos(),
            angle: angle_of(who.dir),
        };
        let (at, angle) = stage.seen(Body::Folk(folk.who), now);
        place.translation = at + Vec3::Y * who.seat.unwrap_or(0.);
        place.rotation = yaw(angle + PI);
        let next = Look {
            lit: p.lamps.sample(at + Vec3::Y * 0.9) * dim(&g),
            ..default()
        };
        look.set_if_neq(next);
        // A tocha com que ela recebe a dupla.
        if let Some(hand) = folk.hand {
            let size = Vec3::splat(1. / height(folk.soul));
            let torch = *folk.torch.get_or_insert_with(|| {
                let bone = At::held(hand, outer);
                let t = p.nest(bone, Vec3::ZERO, Quat::IDENTITY, size);
                let t = p.node(t, Vec3::ZERO, Quat::IDENTITY);
                brand(&mut p, t);
                t.entity
            });
            // A mão gira com o gesto, mas a chama continua para cima.
            if let (Ok(bone), Ok(mut t)) = (bones.get(hand), brands.get_mut(torch)) {
                let lean = place.rotation * pitch(0.25) * roll(0.18);
                t.rotation = bone.rotation().inverse() * lean;
            }
            if let Ok(mut vis) = seen.get_mut(torch) {
                let lit = g.scene && !g.kit.errands.settled;
                vis.set_if_neq(if lit {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
        let Some(score) = folk.score.clone() else {
            continue;
        };
        let speaks = speaker == Some(folk.who);
        let line = g.line.as_ref().filter(|_| speaks);
        if let Some(l) = line.filter(|l| l.serial != folk.line) {
            folk.line = l.serial;
            if !folk.loops(l.act) && who.seat.is_none() {
                folk.gesture = score.find(l.act).map(|c| (c, 0., true));
            }
        }
        if folk.act != who.act.0 {
            folk.act = who.act.0;
            folk.gesture = score.find(who.act.1).map(|c| (c, 0., true));
        }
        if let Some(x) = &mut folk.gesture {
            x.1 += dt;
            if x.1 > score.tunes[x.0].length - 0.12 || who.pace > 0. {
                folk.gesture = None;
            }
        }
        let base = folk.base(&g, who, speaks);
        let base = score.find(base).or(score.find("parada")).unwrap_or(0);
        let want = folk.gesture.map_or(base, |x| x.0);
        let mut take = Take::new(want, folk.gesture.is_none());
        take.fade = if who.pace > 0. { 0.15 } else { 0.28 };
        if who.pace > 0. {
            let pace = stride(folk.soul)[usize::from(who.pace > 2.)];
            take.speed = (who.pace * SCALE / (pace * height(folk.soul))).clamp(0.6, 2.4);
        }
        if let Some(x) = folk.gesture.as_mut().filter(|x| x.2) {
            x.2 = false;
            take.from = Some(0.);
        } else if folk.fresh {
            // Dois lado a lado não respiram juntos.
            let shift = (folk.who as f32 * 0.618).fract();
            take.from = Some(shift * score.tunes[want].length);
        }
        folk.fresh = false;
        let clip = score.tunes[want].name.as_str();
        if let Soul::Extra(n) = folk.soul {
            let goal = loom::sheet(n).spread(clip);
            for (arm, goal) in folk.arms.iter_mut().zip(goal) {
                if let Some(arm) = arm {
                    arm.goal = goal;
                    arm.open += (arm.goal - arm.open) * (1. - (-9. * dt).exp());
                }
            }
        }
        if let Some(mut player) = folk.player.and_then(|e| players.get_mut(e).ok()) {
            folk.reel.run(&mut player, take, dt);
        }
        if let Some((mut weights, mut face)) = folk.face.and_then(|f| faces.get_mut(f).ok()) {
            let mood = match (line, folk.gesture) {
                (Some(l), _) => l.mood,
                (_, Some(_)) => mine::mien(clip).unwrap_or(who.mood),
                _ => who.mood,
            };
            face.mask = face::Mask::Mood(face::mood(mood));
            let key = line.map(|l| l.serial as usize);
            if face.line != key {
                face.line = key;
                match (line, g.recording()) {
                    (Some(l), Some(take)) => face.speak_with(l.text(), take),
                    (Some(l), None) => face.speak(l.text()),
                    _ => face.hush(),
                }
            }
            if let Some(l) = line.filter(|_| g.recording().is_some()) {
                face.follow(l.heard);
            }
            face.step(dt, weights.weights_mut());
        }
    }
    p.flush();
}
type MorphWeightsOf = bevy::mesh::morph::MorphWeights;

/// Abre os braços de quem é largo ou leva bolsa, depois do movimento.
fn spread(mut all: Query<&mut Folk>, mut bones: Query<&mut Transform, Without<Folk>>) {
    for mut folk in &mut all {
        for (arm, side) in folk.arms.iter_mut().zip([1., -1.]) {
            let Some(arm) = arm else { continue };
            let Ok(mut t) = bones.get_mut(arm.bone) else {
                continue;
            };
            // Se o movimento não reescreveu o osso neste quadro, o nosso giro ainda está nele.
            let now = t.rotation;
            let pose = arm.last.filter(|l| l.1 == now).map_or(now, |l| l.0);
            let goal = Quat::from_rotation_z(arm.open * side) * pose;
            arm.last = Some((pose, goal));
            if goal != now {
                t.rotation = goal;
            }
        }
    }
}

/// Tocha de mão, com o cabo no zero.
fn brand(p: &mut Painter, g: At) {
    p.piece(g, Tube, 0x6a4a34 | PLANK, Vec3::Y * 0.3, v(0.09, 1.1, 0.09));
    p.piece(g, Tube, IRON, Vec3::Y * 0.86, v(0.2, 0.16, 0.2));
    p.piece(
        g,
        Point,
        0xffa838 | GLOW,
        Vec3::Y * 1.14,
        v(0.24, 0.46, 0.24),
    );
    p.halo(g, 0xff9a3c, Vec3::Y * 1.1, 2.);
}

// ---------- o que se carrega ----------
/// Uma panela tampada, com o fundo no zero.
fn pot(p: &mut Painter, g: At, at: Vec3) {
    let side = [(0.2, 0.), (0.28, 0.06), (0.28, 0.27), (0.3, 0.29)];
    p.lathe(g, 0xa9623c | PLATE, at, Quat::IDENTITY, 12, &side);
    p.piece(
        g,
        Tube,
        0x7c4630 | PLATE,
        at + Vec3::Y * 0.31,
        v(0.6, 0.05, 0.6),
    );
    p.piece(
        g,
        Tube,
        0xa9623c | PLATE,
        at + Vec3::Y * 0.35,
        v(0.4, 0.05, 0.4),
    );
    p.piece(g, Ball, BRASS, at + Vec3::Y * 0.4, v(0.11, 0.1, 0.11));
    for s in [-1., 1.] {
        p.piece(g, Box, BRASS, at + v(s * 0.33, 0.2, 0.), v(0.1, 0.05, 0.16));
    }
}
const POT: f32 = 0.36;
/// O casaco dobrado, com a gola de pele por cima.
fn coat(p: &mut Painter, g: At) {
    for (k, c) in [0x3f5878, 0x4a6688, 0x54729a].into_iter().enumerate() {
        let y = 0.05 + k as f32 * 0.075;
        let w = 0.66 - k as f32 * 0.03;
        p.piece(g, Box, c, v(0., y, 0.), v(w, 0.08, 0.44));
    }
    p.piece(g, Box, 0xe2d6bc, v(0., 0.26, -0.1), v(0.5, 0.09, 0.18));
    p.piece(g, Box, 0xe2d6bc, v(0., 0.25, 0.08), v(0.16, 0.07, 0.2));
    for x in [-0.2, 0.2] {
        p.piece(g, Box, BRASS, v(x, 0.235, 0.14), v(0.06, 0.04, 0.06));
    }
}
/// O desenho do Tobias: um papel velho com a máquina riscada.
fn sketch(p: &mut Painter, g: At) {
    p.piece(g, Box, 0xe6d6a8, Vec3::ZERO, v(1., 0.03, 0.72));
    let ink = |p: &mut Painter, x: f32, z: f32, w: f32, d: f32| {
        p.piece(g, Box, 0x3c5a86, v(x, 0.02, z), v(w, 0.02, d));
    };
    ink(p, 0., -0.05, 0.5, 0.04);
    ink(p, 0., 0.1, 0.5, 0.04);
    ink(p, -0.25, 0.02, 0.04, 0.19);
    ink(p, 0.25, 0.02, 0.04, 0.19);
    for x in [-0.16, 0.16] {
        p.piece(g, Tube, 0x3c5a86, v(x, 0.018, 0.17), v(0.17, 0.02, 0.17));
        p.piece(g, Tube, 0xe6d6a8, v(x, 0.022, 0.17), v(0.1, 0.02, 0.1));
    }
    for z in [-0.02, 0.06] {
        ink(p, 0.34, z, 0.14, 0.03);
        ink(p, -0.33, z, 0.1, 0.03);
    }
}

/// A carga nas mãos do Rudeus, as patas no chão e o desenho no porão.
pub fn errands(
    time: Res<Time>,
    stage: Res<Stage>,
    troupe: Res<Troupe>,
    mut village: ResMut<Village>,
    mut swarm: ResMut<Swarm>,
    mut p: Painter,
    mut places: Query<(&mut Transform, &mut Look), Without<Folk>>,
) {
    let g = stage.game();
    let village = &mut *village;
    let carried = if g.map() == Map::City && !g.scene {
        g.cargo()
    } else {
        Cargo::default()
    };
    if village.cargo.as_ref().map_or(Cargo::default(), |c| c.1) != carried {
        if let Some((old, _)) = village.cargo.take() {
            p.commands.entity(old).despawn();
        }
        if carried != Cargo::default() {
            let root = p.actor(stage.root, Vec3::ZERO, Quat::IDENTITY);
            let mut y = 0.;
            if carried.coat {
                coat(&mut p, root);
                y = 0.3;
            }
            for _ in 0..carried.pots {
                pot(&mut p, root, Vec3::Y * y);
                y += POT;
            }
            village.cargo = Some((root.entity, carried));
        }
    }
    let hero = troupe.hero(RUDEUS).and_then(|e| places.get(e).ok());
    let hero = hero.map(|(t, _)| *t);
    if let (Some((e, c)), Some(hero)) = (&village.cargo, hero)
        && let Ok((mut t, mut look)) = places.get_mut(*e)
    {
        let hands = g.grasp.at.unwrap_or(Vec3::new(0., 0.8, 0.46));
        let at = hero.transform_point(hands - Vec3::Y * 0.1);
        *t = Transform {
            translation: at,
            rotation: hero.rotation,
            scale: hero.scale,
        };
        look.set_if_neq(Look {
            lit: p.lamps.sample(at),
            ..default()
        });
        // Quente, solta fumaça. Quanto mais fria, menos.
        let rate = 9. * g.heat.min(0.8) * time.delta_secs();
        if c.pots > 0 {
            let y = if c.coat { 0.3 } else { 0. } + c.pots as f32 * POT;
            for _ in 0..swarm.count(rate) {
                let (a, b) = (swarm.rng.swing(), swarm.rng.swing());
                let from = at + v(a * 0.16, y + 0.06, b * 0.16);
                let up = v(a * 0.15, 0.9, b * 0.15);
                let puff =
                    fx::Bit::new(fx::Look::Puff, from, up, 0.16, 1., Ink::lit(0xfff4e4, 0.3));
                swarm.add(puff.grows(2.2).slows(0.6).clear(0.45));
            }
        }
    }
    // As patas dela, que somem quando a dupla desce.
    let prints = village.trail.as_ref().map_or(0, |t| t.1);
    if prints != g.trail.len() {
        if let Some((old, _)) = village.trail.take() {
            p.commands.entity(old).despawn();
        }
        if !g.trail.is_empty() {
            let root = p.actor(stage.root, Vec3::ZERO, Quat::IDENTITY);
            for (at, way) in &g.trail {
                let paw = p.group(root, *at * SCALE + Vec3::Y * 0.03, yaw(angle_of(*way)));
                paws(&mut p, paw);
            }
            village.trail = Some((root.entity, g.trail.len()));
        }
    }
    if !g.trail.is_empty() {
        for _ in 0..swarm.count(5. * time.delta_secs()) {
            let n = (swarm.rng.next() * g.trail.len() as f32) as usize;
            let Some((at, _)) = g.trail.get(n) else { break };
            let at = *at * SCALE + Vec3::Y * 0.1;
            let ink = Ink::lit(0x8ffaf0, 1.6);
            let spark = fx::Bit::new(fx::Look::Glow, at, Vec3::Y * 0.5, 0.1, 0.9, ink);
            swarm.add(spark.grows(0.2));
        }
    }
    let lies = g.room == city::CELLAR && g.kit.errands.spark != Step::Done;
    if lies != village.paper.is_some() {
        match village.paper.take() {
            Some(e) => p.commands.entity(e).despawn(),
            None => {
                let at = rooms::spot(city::CELLAR, 4.5, 1.7) * SCALE;
                let y = g.world.land.floor(rooms::spot(city::CELLAR, 4.5, 2.8), 99.) * SCALE;
                let at = Vec3::new(at.x, y + 1.08, at.y);
                let root = p.actor(stage.root, at, yaw(-0.18));
                sketch(&mut p, root);
                let lit = p.lamps.sample(at);
                p.commands
                    .entity(root.entity)
                    .insert(Look { lit, ..default() });
                village.paper = Some(root.entity);
            }
        }
    }
    p.flush();
}

/// Uma pata: a almofada e os dedos, com o brilho do cristal dela.
fn paws(p: &mut Painter, g: At) {
    let c = 0x6ff0e4 | GLOW;
    p.piece(g, Box, c, v(0., 0., 0.04), v(0.15, 0.02, 0.12));
    for (x, z) in [(-0.1, -0.07), (0., -0.12), (0.1, -0.07)] {
        p.piece(g, Box, c, v(x, 0., z), v(0.06, 0.02, 0.07));
    }
}

/// O boneco de alguém, para a tela achar a cabeça dele.
pub fn crown(p: &Person) -> Vec3 {
    let up = p.seat.map_or(height(p.soul), |s| s + height(p.soul) * 0.72);
    p.pos() * SCALE + Vec3::Y * up
}
