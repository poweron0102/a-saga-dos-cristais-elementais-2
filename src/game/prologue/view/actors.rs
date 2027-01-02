//! Quem anda pela sala: a dupla, os inimigos, as máquinas e o que se acha no chão.
use super::{
    Body, Pose, Stage,
    canvas::Ink,
    fx::{Swarm, glow_of},
};
use crate::game::{
    prologue::{
        game::{Game, Voice},
        kit::Good,
    },
    rules::{
        BLOCK, Cue, Foe, Hero, Kind, MINE, Machine, Phase, RUDEUS, Who, angle_of, facing, gap,
        hammer::{BLOWS, SLAM},
        land::{SCALE, TUMBLE},
        parts::{FRONT, Key, Part, Piece, Plan, SIDES},
        spell::{Form, Rune},
        turn,
    },
    visuals::{
        Look,
        art::{Shape::*, *},
        buckler::{self, Buckler},
        clasp::{self, Clasp},
        foes,
        machines::{self, Links, Whirl},
        mine::{self, Wardrobe, face, face::Face},
        motion::{Build, Feat, Motion},
        outline::{Outline, Veil},
        scenery,
        surfaces::Gloss,
    },
};
use bevy::{
    animation::AnimationTargetId,
    camera::visibility::NoFrustumCulling,
    gltf::Gltf,
    light::NotShadowCaster,
    mesh::{
        MeshTag,
        morph::{MeshMorphWeights, MorphWeights},
        skinning::SkinnedMesh,
    },
    platform::collections::HashMap,
    prelude::*,
    world_serialization::WorldInstanceReady,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Altura dos heróis em blocos.
pub const TALL: f32 = mine::SIZE * 0.86;
/// O rato do arquivo, no tamanho do inimigo das regras.
const RAT: f32 = 0.69;
/// Até que distância da dupla um inimigo tem boneco, em passos.
const CAST: f32 = 40.;
/// Daqui para dentro ele já pode estar na tela.
const ON_STAGE: f32 = 32.;
/// Lado de uma peça de máquina, em blocos.
pub const SIDE: f32 = BLOCK * SCALE;

/// Modelos com ossos ou partes, abertos já no menu.
#[derive(Resource)]
pub struct Models {
    heroes: [Handle<Gltf>; 2],
    rat: Handle<Gltf>,
    pub boiler: Handle<Gltf>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Troupe>()
        .add_systems(
            Startup,
            |mut commands: Commands, server: Res<AssetServer>| {
                commands.insert_resource(Models {
                    heroes: ["rudeus", "mine"].map(|n| server.load(format!("modelos/{n}.glb"))),
                    rat: server.load("modelos/rato_de_corda.glb"),
                    boiler: server.load("modelos/caldeira.glb"),
                });
            },
        )
        .add_systems(
            OnExit(crate::game::GameState::Prologue),
            |mut t: ResMut<Troupe>| {
                *t = default();
            },
        )
        .add_systems(
            PostUpdate,
            look_away
                .after(bevy::app::AnimationSystems)
                .before(TransformSystems::Propagate)
                .run_if(resource_exists::<Stage>),
        );
}

/// Some com quem ficou embaixo do mirante enquanto a câmera mostra o vale.
pub fn recede(
    stage: Res<Stage>,
    troupe: Res<Troupe>,
    mut all: Query<(&Transform, &mut Visibility)>,
    mut away: Local<bool>,
) {
    let turned = stage.swing > 0. && stage.game().vista.is_some();
    // Na volta, mais uma passada mostra todo mundo de novo.
    if !turned && !*away {
        return;
    }
    *away = turned;
    let g = stage.game();
    let cars = troupe.machines.values().map(|m| m.0);
    for e in troupe
        .foes
        .values()
        .chain(troupe.items.values())
        .copied()
        .chain(cars)
    {
        if let Ok((tr, mut seen)) = all.get_mut(e) {
            seen.set_if_neq(if stage.hides(&g, tr.translation.xz()) {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
}

/// Quem já tem boneco na tela.
#[derive(Resource, Default)]
pub struct Troupe {
    heroes: [Option<Entity>; 2],
    foes: HashMap<u32, Entity>,
    machines: HashMap<u32, (Entity, u32)>,
    items: HashMap<u32, Entity>,
    room: u32,
}

impl Troupe {
    pub fn hero(&self, i: usize) -> Option<Entity> {
        self.heroes[i]
    }
    pub fn foe(&self, id: u32) -> Option<Entity> {
        self.foes.get(&id).copied()
    }
    pub fn machine(&self, id: u32) -> Option<Entity> {
        self.machines.get(&id).map(|m| m.0)
    }
}

// ---------- mistura de movimentos ----------
/// Uma metade do corpo, ou o corpo inteiro, passando de um clipe a outro.
#[derive(Default)]
pub struct Reel {
    pub nodes: Vec<AnimationNodeIndex>,
    now: Option<usize>,
    fade: f32,
}

#[derive(Clone, Copy)]
pub struct Take {
    pub clip: usize,
    pub looped: bool,
    pub speed: f32,
    /// Segundos da mistura com o clipe anterior.
    pub fade: f32,
    /// Recomeça deste instante, mesmo que o clipe já esteja no ar.
    pub from: Option<f32>,
    /// Segue um relógio de fora, em vez de andar sozinho.
    pub at: Option<f32>,
}

impl Take {
    pub fn new(clip: usize, looped: bool) -> Self {
        Self {
            clip,
            looped,
            speed: 1.,
            fade: 0.18,
            from: None,
            at: None,
        }
    }
}

impl Reel {
    pub fn new(nodes: Vec<AnimationNodeIndex>) -> Self {
        Self { nodes, ..default() }
    }
    pub fn run(&mut self, player: &mut AnimationPlayer, take: Take, dt: f32) {
        let first = self.now.is_none();
        if self.now != Some(take.clip) || take.from.is_some() {
            self.now = Some(take.clip);
            self.fade = take.fade.max(0.01);
            let node = self.nodes[take.clip];
            // Um laço que ainda está sumindo continua de onde estava.
            if !take.looped || !player.is_playing_animation(node) {
                let active = player.start(node);
                active.set_weight(f32::from(first));
                if take.looped {
                    active.repeat();
                }
                if let Some(t) = take.from {
                    active.seek_to(t);
                }
            }
        }
        for (i, &node) in self.nodes.iter().enumerate() {
            let Some(active) = player.animation_mut(node) else {
                continue;
            };
            let on = i == take.clip;
            let rate = dt / self.fade;
            let w = active.weight() + (f32::from(on) - active.weight()).clamp(-rate, rate);
            active.set_weight(w);
            if on {
                active.set_speed(if take.at.is_some() { 0. } else { take.speed });
                if let Some(t) = take.at {
                    active.seek_to(t);
                }
            } else if w <= 0. {
                player.stop(node);
            }
        }
    }
}

/// Junta os clipes de um arquivo num grafo. `below` diz quais ossos ficam na
/// primeira metade; o resto fica na segunda.
pub fn reels(graph: &mut AnimationGraph, gltf: &Gltf, names: &[&str], split: bool) -> [Reel; 2] {
    let root = graph.root;
    let masks: [u64; 2] = if split { [2, 1] } else { [0, 0] };
    masks.map(|mask| {
        let nodes = names
            .iter()
            .map(|n| {
                // Cada um só tem os golpes que usa.
                let found = gltf.named_animations.get(*n);
                let clip = found.unwrap_or_else(|| &gltf.named_animations["guarda"]);
                let clip = clip.clone();
                graph.add_clip_with_mask(clip, mask, 1., root)
            })
            .collect();
        Reel { nodes, ..default() }
    })
}

// ---------- heróis ----------
#[derive(Clone, Copy)]
struct Gesture {
    clip: usize,
    t: f32,
    speed: f32,
    fresh: bool,
    whole: bool,
    /// Tempo que se mistura com o que vinha antes.
    fade: f32,
}

/// Osso que gira por cima do movimento.
struct Swivel {
    bone: Entity,
    /// O giro do osso antes e depois do nosso, no quadro passado.
    last: Option<(Quat, Quat)>,
}

#[derive(Component)]
pub struct Lead {
    pub who: usize,
    player: Option<Entity>,
    face: Option<Entity>,
    /// O pescoço e a cabeça.
    neck: [Option<Swivel>; 2],
    /// Quanto o corpo está virado para o rosto corado aparecer. As regras não sabem disso.
    show: f32,
    reels: [Reel; 2],
    gesture: Option<Gesture>,
    /// O osso do cajado da Mine.
    pub wand: Option<Entity>,
    /// Velocidade na tela, em blocos por segundo.
    pace: Vec2,
    last: Vec3,
    fall: f32,
    was: [f32; 5],
    down: bool,
    line: u32,
    /// O último gesto pedido por uma cena.
    motion: u32,
    /// Ossos à espera do martelo e do escudo.
    grips: [Option<Entity>; 2],
    /// Onde a mão e a cabeça do martelo estavam, para o rastro do golpe.
    trail: Option<[Vec3; 2]>,
}

/// Quanto o gesto de lançar leva até o fim do bote, em segundos, e a pressa dele.
pub const LAUNCH: f32 = 0.09;
const THRUST: f32 = 1.1;

/// Os três golpes do martelo.
const STRIKES: [&str; 3] = ["golpe_1", "golpe_2", "golpe_3"];
/// Trecho de cada golpe em que o martelo deixa rastro, em volta do acerto.
const SWISH: [(f32, f32); 3] = [(-0.08, 0.08), (-0.11, 0.1), (-0.09, 0.02)];

/// Rastro da cabeça do martelo entre dois quadros, em arco em volta da mão.
fn swish(swarm: &mut Swarm, a: [Vec3; 2], b: [Vec3; 2], wide: f32, ink: Ink) {
    let (from, to) = (a[1] - a[0], b[1] - b[0]);
    let arc = Quat::from_rotation_arc(from.normalize_or(Vec3::Y), to.normalize_or(Vec3::Y));
    let steps = (a[1].distance(b[1]) / 0.14).ceil().clamp(1., 12.);
    let point = |k: f32| {
        let k = k / steps;
        a[0].lerp(b[0], k) + Quat::IDENTITY.slerp(arc, k) * from
    };
    for k in 0..steps as usize {
        let k = k as f32;
        // O começo do quadro é mais velho, e some antes.
        let life = 0.1 + 0.05 * k / steps;
        swarm.streak([point(k), point(k + 1.)], wide, life, ink, [0.6; 2]);
    }
}

fn low(name: &str) -> bool {
    ["raiz", "quadril", "coxa", "canela", "pe_", "saia", "cinto"]
        .iter()
        .any(|b| name.starts_with(b))
}

fn raise(
    p: &mut Painter,
    stage: &Stage,
    i: usize,
    scene: Handle<bevy::world_serialization::WorldAsset>,
) -> Entity {
    let outer = p
        .commands
        .spawn((
            ChildOf(stage.root),
            Transform::default(),
            Visibility::default(),
            Look::default(),
            Veiled::default(),
            Lead {
                who: i,
                player: None,
                face: None,
                neck: default(),
                show: 0.,
                reels: default(),
                gesture: None,
                wand: None,
                pace: Vec2::ZERO,
                last: Vec3::ZERO,
                fall: 0.,
                was: [0.; 5],
                down: false,
                motion: 0,
                line: 0,
                grips: [None; 2],
                trail: None,
            },
        ))
        .id();
    p.commands
        .spawn((
            WorldAssetRoot(scene),
            Transform::from_scale(Vec3::splat(TALL)),
            ChildOf(outer),
        ))
        .observe(dress_hero);
    outer
}

fn dress_hero(
    scene: On<WorldInstanceReady>,
    mut wardrobe: Wardrobe,
    models: Res<Models>,
    stage: Option<Res<Stage>>,
    gltfs: Res<Assets<Gltf>>,
    parents: Query<&ChildOf>,
    bones: Query<(&Name, Option<&AnimationTargetId>)>,
    mut leads: Query<&mut Lead>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let (Some(stage), Ok(outer)) = (stage, parents.get(scene.entity).map(|c| c.0)) else {
        return;
    };
    let Ok(mut lead) = leads.get_mut(outer) else {
        return;
    };
    let Some(gltf) = gltfs.get(&models.heroes[lead.who]) else {
        return;
    };
    let mood = stage.mood;
    let lit = Vec4::new(0., 0., 0., 0.08);
    let (player, face) = wardrobe.dress(scene.entity, Some(outer), mood, lit);
    let mut graph = AnimationGraph::new();
    let mut arms = [None; 6];
    for e in wardrobe.children.iter_descendants(scene.entity) {
        let Ok((name, target)) = bones.get(e) else {
            continue;
        };
        if let Some(target) = target {
            graph.add_target_to_mask_group(*target, u32::from(!low(name)));
        }
        if let Some(i) = clasp::BONES.iter().position(|n| *n == name.as_str()) {
            arms[i] = Some(e);
        }
        if let Some(i) = ["pescoco", "cabeca"]
            .iter()
            .position(|n| *n == name.as_str())
        {
            lead.neck[i] = Some(Swivel {
                bone: e,
                last: None,
            });
        }
        if lead.who == MINE && name.as_str() == "Cajado" {
            lead.wand.get_or_insert(e);
        }
        if lead.who == RUDEUS {
            match name.as_str() {
                "pega_D" => lead.grips[0] = Some(e),
                "antebraco_E" => lead.grips[1] = Some(e),
                _ => {}
            }
        }
    }
    let names: Vec<&str> = mine::clips().iter().map(|c| c.name).collect();
    lead.reels = reels(&mut graph, gltf, &names, true);
    lead.player = player;
    lead.face = face;
    if lead.who == RUDEUS
        && let [Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)] = arms
    {
        let clasp = Clasp::new(outer, [a, b, c, d, e, f]);
        wardrobe.commands.entity(outer).insert(clasp);
    }
    if let Some(player) = player {
        wardrobe
            .commands
            .entity(player)
            .insert(AnimationGraphHandle(graphs.add(graph)));
    }
}

/// Movimento das pernas pela direção em que anda, em relação à frente dele.
fn gait(pace: Vec2, dir: Vec2) -> &'static str {
    let along = pace.dot(dir);
    let side = dir.perp_dot(pace);
    if along.abs() >= side.abs() * 0.9 {
        if along >= 0. { "correr" } else { "correr_tras" }
    } else if side > 0. {
        "correr_D"
    } else {
        "correr_E"
    }
}

/// Quem cora fica no máximo este tanto de lado para a câmera, em radianos.
const SHOWN: f32 = 0.2;

/// Quanto o corpo vira para o rosto aparecer. `off` é o ângulo dele até a câmera, e `now`,
/// quanto já virou.
fn show(off: f32, now: f32) -> f32 {
    // Quase de costas, os dois lados servem: continua pelo que já começou.
    let off = if off.abs() > 2.6 && off * now < 0. {
        off + TAU * now.signum()
    } else {
        off
    };
    off - off.clamp(-SHOWN, SHOWN)
}

/// Para que lado o rosto foge: 1 é a esquerda do boneco. `across` diz de que lado dele está
/// quem ouve, `camera`, o ângulo dele até a câmera, e `now`, quanto a cabeça já virou.
fn aside(across: f32, camera: f32, now: f32) -> f32 {
    let away = if across.abs() > 0.35 {
        -across
    } else if now.abs() > 0.02 {
        // No meio do gesto não troca de lado por pouco.
        now
    } else {
        // Com quem ouve bem na frente ou atrás, escolhe o lado em que o rosto aparece.
        camera
    };
    away.signum()
}

/// Radianos que o pescoço e a cabeça giram, somando uns 32 graus, e quanto o queixo baixa.
const AWAY: [(f32, f32); 2] = [(0.2, 0.03), (0.36, 0.06)];

/// Vira o rosto por cima do movimento.
fn look_away(
    mut leads: Query<&mut Lead>,
    faces: Query<&Face>,
    mut parts: ParamSet<(TransformHelper, Query<&mut Transform>)>,
) {
    for mut lead in &mut leads {
        let Some(turned) = lead.face.and_then(|f| faces.get(f).ok()).map(Face::turned) else {
            continue;
        };
        for (joint, (spin, nod)) in lead.neck.iter_mut().zip(AWAY) {
            let Some(joint) = joint else {
                continue;
            };
            let Ok(now) = parts.p1().get(joint.bone).map(|t| t.rotation) else {
                continue;
            };
            // O movimento reescreve o osso a cada quadro. Se desta vez não reescreveu, o que
            // está nele ainda é o nosso giro, que não pode somar com o deste quadro.
            let pose = joint.last.filter(|l| l.1 == now).map_or(now, |l| l.0);
            let mut goal = pose;
            if turned.abs() > 0.001
                && let Ok(world) = parts.p0().compute_global_transform(joint.bone)
            {
                let above = world.rotation() * now.inverse();
                goal = swivel(above, pose, turned * spin, turned.abs() * nod);
            }
            joint.last = (goal != pose).then_some((pose, goal));
            if goal != now
                && let Ok(mut t) = parts.p1().get_mut(joint.bone)
            {
                t.rotation = goal;
            }
        }
    }
}

/// Soma à pose do osso um giro em volta da vertical do mundo, e não do eixo dele, e um tanto
/// de queixo para baixo. `above` é o giro, no mundo, de quem segura o osso.
fn swivel(above: Quat, pose: Quat, spin: f32, nod: f32) -> Quat {
    (above.inverse() * yaw(spin) * above * pose * pitch(nod)).normalize()
}

impl Lead {
    fn act(&mut self, name: &str, from: f32, speed: f32, whole: bool) {
        self.gesture = Some(Gesture {
            clip: mine::clip(name),
            t: from,
            speed,
            fresh: true,
            whole,
            fade: 0.07,
        });
    }

    /// Escolhe os gestos pelo que mudou desde o último quadro.
    fn react(&mut self, g: &Game, h: &Hero) {
        let was = self.was;
        self.was = [h.pain, h.swing, h.dash, h.heal_wait, h.parry];
        let down = h.down > 0.;
        if down != self.down {
            self.down = down;
            self.act(if down { "abatida" } else { "levantar" }, 0., 1.1, true);
        }
        if down {
            return;
        }
        if h.parry > was[4] {
            self.act("contra", 0.04, 1.2, true);
        } else if h.dash > was[2] {
            self.act("esquiva", 0.02, 1.5, true);
        } else if h.pain > was[0] {
            self.act("dano", 0., 1., false);
        } else if h.swing > was[1] {
            // O martelo chega embaixo junto com o golpe das regras.
            const PACE: f32 = 1.3;
            let name = STRIKES[h.blow];
            let hit = mine::clips()[mine::clip(name)].hit;
            let from = (hit - BLOWS[h.blow].lands * PACE).max(0.);
            self.act(name, from, PACE, h.blow == SLAM);
        } else if h.heal_wait > was[3] {
            self.act("curar", 0.2, 1.2, false);
        }
        if self.who == MINE {
            for cue in &g.cues {
                if let Cue::Conjure(..) = cue {
                    let form = g
                        .last_cast
                        .and_then(|i| g.spells[i].first())
                        .map_or(Form::Dart, |n| n.form);
                    let name = match form {
                        _ if h.ride.is_some() => "carona_lancar",
                        Form::Breath => "sopro",
                        Form::Wave => "onda",
                        _ => "dardo",
                    };
                    // As regras soltam a magia na hora: o gesto entra já no fim do bote.
                    let hit = mine::clips()[mine::clip(name)].hit;
                    self.act(name, (hit - LAUNCH * THRUST).max(0.), THRUST, false);
                }
            }
        }
    }

    /// O martelo está no meio de um golpe?
    fn swishing(&self, h: &Hero) -> bool {
        let clip = mine::clip(STRIKES[h.blow]);
        let (from, to) = SWISH[h.blow];
        self.gesture.is_some_and(|x| {
            let t = x.t - mine::clips()[clip].hit;
            x.clip == clip && (from..to).contains(&t)
        })
    }

    /// Fala no ar: gesto de quem fala, se ele não está ocupado.
    fn talk(&mut self, g: &Game, busy: bool) -> Option<&'static str> {
        let who = if self.who == RUDEUS {
            Voice::Rudeus
        } else {
            Voice::Mine
        };
        let line = g.line.as_ref().filter(|l| l.who == who)?;
        if line.serial != self.line {
            self.line = line.serial;
            let clip = &mine::clips()[mine::clip(line.act)];
            if !busy && !clip.looped {
                self.act(line.act, 0., 1., true);
            }
        }
        mine::clips()[mine::clip(line.act)]
            .looped
            .then_some(line.act)
    }
}

pub fn heroes(
    time: Res<Time>,
    stage: Res<Stage>,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    mut troupe: ResMut<Troupe>,
    mut p: Painter,
    mut leads: Query<(&mut Lead, &mut Transform, &mut Look, Option<&mut Clasp>)>,
    mut players: Query<&mut AnimationPlayer>,
    mut faces: Query<(&mut MorphWeights, &mut Face)>,
    mut shields: Query<&mut Buckler>,
    bones: Query<&GlobalTransform>,
    mut swarm: ResMut<Swarm>,
) {
    let g = stage.game();
    let dt = time.delta_secs().max(1e-4);
    for i in [RUDEUS, MINE] {
        let Some(e) = troupe.heroes[i] else {
            if let Some(scene) = gltfs
                .get(&models.heroes[i])
                .and_then(|f| f.default_scene.clone())
            {
                troupe.heroes[i] = Some(raise(&mut p, &stage, i, scene));
            }
            continue;
        };
        let Ok((mut lead, mut place, mut look, clasp)) = leads.get_mut(e) else {
            continue;
        };
        if let Some(mut clasp) = clasp {
            clasp.hold = g.grasp.at.map(|at| (at, g.grasp.half));
        }
        buckler::equip(&mut p, e, &mut lead.grips);
        let h = &g.world.heroes[i];
        for mut shield in &mut shields {
            if shield.rig == e {
                shield.raised = h.guard && h.swing <= 0. && h.parry <= 0.;
                shield.slung = g.grasp.slung;
                let shaft = shield.shaft(&bones);
                let near = lead.trail.zip(shaft).filter(|_| lead.swishing(h));
                if let Some((a, b)) = near.filter(|(a, b)| a[0].distance(b[0]) < 1.6) {
                    let ink = match h.infused {
                        Some(e) => Ink::lit(glow_of(e), 1.6),
                        None if h.blow == SLAM => Ink::lit(0xffd890, 1.5),
                        None => Ink::lit(0xe4f6ff, 1.2),
                    };
                    let wide = [0.14, 0.2, 0.28][h.blow];
                    swish(&mut swarm, a, b, wide, ink);
                }
                lead.trail = shaft;
            }
        }
        let now = Pose {
            at: h.pos(),
            angle: angle_of(h.dir),
        };
        let (mut at, angle) = stage.seen(Body::Hero(i), now);
        let riding = h.ride.and_then(|id| g.world.machine(id));
        if let Some(m) = riding {
            // Sentado: acompanha a máquina entre os passos, e não o herói.
            let car = Pose {
                at: m.pos(),
                angle: m.angle,
            };
            let (car_at, car_angle) = stage.seen(Body::Machine(m.id), car);
            if let Some(b) = m.seat(i) {
                let local = turn(b.local, car_angle) * SCALE;
                let y = (b.key[1] as f32 + 0.5) * SIDE + lift(m);
                at = car_at + v(local.x, y + SEAT, local.y);
            }
        }
        let moved = (at - lead.last).xz() / dt;
        let moved = if moved.length() > 40. {
            Vec2::ZERO
        } else {
            moved
        };
        // No banco da taverna a pose é a mesma do carro, com o corpo erguido pelo assento.
        at.y += g.sat.unwrap_or(0.);
        lead.last = at;
        let blend = 1. - (-18. * dt).exp();
        lead.pace = lead.pace.lerp(moved, blend);
        lead.react(&g, h);
        let ask = g.motions[i];
        if ask.serial != lead.motion {
            lead.motion = ask.serial;
            lead.act(ask.clip, ask.from, ask.speed, true);
            if let Some(x) = lead.gesture.as_mut().filter(|_| ask.from > 0.) {
                x.fade = 0.2;
            }
        }
        let kneels = i == RUDEUS && g.grasp.knee;
        let dir = facing(angle);
        place.translation = at;
        // Quem afunda na água ou no buraco some para baixo.
        let gone = h.sinking > 0.35;
        place.scale = Vec3::splat(if gone { 0.001 } else { 1. });

        let speed = lead.pace.length();
        let running = speed > 0.7 && riding.is_none() && !h.airborne;
        lead.fall = if h.airborne && h.y > 0.2 {
            lead.fall + dt
        } else {
            0.
        };
        let busy = running || riding.is_some() || g.world.fighting();
        let speech = lead.talk(&g, busy);
        let base = if h.down > 0. {
            "abatida_fica"
        } else if h.sinking > 0. || lead.fall > 0.06 {
            "cair"
        } else if riding.is_some() || g.sat.is_some() {
            "carona"
        } else if h.afloat > 0. {
            "flutuar"
        } else if running {
            gait(lead.pace, dir)
        } else if kneels {
            "reviver"
        } else if h.guard {
            "guarda"
        } else if let Some(act) = speech.filter(|_| !g.world.fighting()) {
            act
        } else if g.world.fighting() {
            "guarda"
        } else {
            "parada"
        };
        let base = mine::clip(base);
        if let Some(gesture) = &mut lead.gesture {
            gesture.t += dt * gesture.speed;
            if gesture.t > mine::clips()[gesture.clip].length - 0.1 {
                lead.gesture = None;
            }
        }
        let gesture = lead.gesture;
        // Quase sempre os dois param de costas para a câmera, e ninguém veria o corado: quem
        // cora se vira para ela. Só a imagem, e só enquanto está parado dizendo a fala.
        let line = g.line.as_ref().filter(|l| l.serial == lead.line);
        let shy = line.is_some_and(|l| {
            let own = gesture.is_none_or(|x| x.clip == mine::clip(l.act));
            own && face::shy(face::mood(l.mood)).0 > 0.
        });
        let front = angle + PI;
        let shown = if shy && !busy && !h.airborne && h.down <= 0. {
            show(gap(stage.turn, front), lead.show)
        } else {
            0.
        };
        // Para um golpe ou para andar ele volta na hora.
        let rush = busy || gesture.is_some_and(|x| mine::clips()[x.clip].hit > 0.);
        let rate = if rush { 24. } else { 8. };
        lead.show += (shown - lead.show) * (1. - (-rate * dt).exp());
        place.rotation = yaw(front + lead.show);
        let above = gesture.map_or(base, |x| x.clip);
        // Correndo ou sentado, só o tronco faz o gesto.
        let fixed = (running || riding.is_some()) && !gesture.is_some_and(|x| x.whole);
        let below = if fixed { base } else { above };
        if let Some(mut player) = lead.player.and_then(|p| players.get_mut(p).ok()) {
            for (half, want) in [below, above].into_iter().enumerate() {
                let clip = &mine::clips()[want];
                let mut take = Take::new(want, clip.looped);
                take.fade = match running {
                    true => 0.12,
                    false if kneels => 0.3,
                    false => 0.18,
                };
                if clip.pace > 0. {
                    take.speed = (speed / (clip.pace * TALL)).clamp(0.6, 1.7);
                }
                if let Some(x) = gesture.filter(|x| x.clip == want) {
                    take.speed = x.speed;
                    if x.fresh {
                        (take.from, take.fade) = (Some(x.t), x.fade);
                    }
                }
                lead.reels[half].run(&mut player, take, dt);
            }
        }
        if let Some(x) = &mut lead.gesture {
            x.fresh = false;
        }
        // Rosto e boca.
        let mut blush = 0.;
        if let Some((mut weights, mut face)) = lead.face.and_then(|f| faces.get_mut(f).ok()) {
            let mood = match (line, gesture) {
                _ if h.down > 0. => "dor",
                (Some(l), _) => l.mood,
                (_, Some(x)) => mine::mien(mine::clips()[x.clip].name).unwrap_or("neutra"),
                _ if h.sinking > 0. => "medo",
                _ if g.world.fighting() => "confiante",
                // Na cena, quem só ouve também vê a Caldeira.
                _ if g.lens.is_some() && g.world.boiler.is_some() => "medo",
                _ => "neutra",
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
            // De que lado está o outro, no espaço do boneco.
            let other = Pose {
                at: g.world.heroes[1 - i].pos(),
                angle: 0.,
            };
            let to = yaw(-front - shown) * (stage.seen(Body::Hero(1 - i), other).0 - at);
            let across = to.x / to.xz().length().max(0.01);
            face.side = aside(across, gap(stage.turn, front + shown), face.turned());
            face.step(dt, weights.weights_mut());
            blush = face.blush();
        }
        let flash = (h.pain / 0.45).powi(2) * 0.55;
        let near = super::folk::dim(&g);
        let next = Look {
            lit: p.lamps.sample(at + Vec3::Y * 0.9) * near,
            flash: if p.settings.flashes { flash } else { 0. },
            blush,
            ..default()
        };
        if *look != next {
            *look = next;
        }
    }
    p.flush();
}

/// Quanto o corpo sentado sobe em relação ao meio do banco.
const SEAT: f32 = -0.42;

// ---------- inimigos ----------
#[derive(Component)]
pub struct Extra {
    inner: Entity,
    feat: Option<Feat>,
    t: f32,
    walk: f32,
}
#[derive(Component)]
pub struct Critter {
    player: Option<Entity>,
    reel: Reel,
    act: f32,
}

const RAT_CLIPS: [&str; 4] = ["parada", "correr", "Mordida", "dano"];

fn dress_rat(
    scene: On<WorldInstanceReady>,
    mut wardrobe: Wardrobe,
    models: Res<Models>,
    stage: Option<Res<Stage>>,
    gltfs: Res<Assets<Gltf>>,
    parents: Query<&ChildOf>,
    mut critters: Query<&mut Critter>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut shared: Local<Option<(Handle<AnimationGraph>, Vec<AnimationNodeIndex>)>>,
) {
    let (Some(stage), Ok(outer)) = (stage, parents.get(scene.entity).map(|c| c.0)) else {
        return;
    };
    let (Ok(mut rat), Some(gltf)) = (critters.get_mut(outer), gltfs.get(&models.rat)) else {
        return;
    };
    let mood = stage.mood;
    let (player, _) = wardrobe.dress(scene.entity, Some(outer), mood, Vec4::ZERO);
    let (graph, nodes) = shared
        .get_or_insert_with(|| {
            let mut graph = AnimationGraph::new();
            let [reel, _] = reels(&mut graph, gltf, &RAT_CLIPS, false);
            (graphs.add(graph), reel.nodes)
        })
        .clone();
    rat.reel.nodes = nodes;
    rat.player = player;
    if let Some(player) = player {
        wardrobe
            .commands
            .entity(player)
            .insert(AnimationGraphHandle(graph));
    }
}

/// O boneco de antes que combina com cada inimigo.
fn figure(kind: Kind) -> Option<crate::game::enemies::Kind> {
    match kind {
        Kind::Automaton => Some(crate::game::enemies::Kind::Automaton),
        Kind::Thrower => Some(crate::game::enemies::Kind::Shooter),
        _ => None,
    }
}

fn tint_of(f: &Foe, now: f32) -> (u32, f32) {
    if f.frozen > 0. {
        (1, 0.85)
    } else if f.burn > 0. || f.melted > 0. {
        (2, 0.35 + (now * 13.).sin() * 0.12)
    } else if f.blind > 0. {
        (3, 0.5)
    } else if f.rooted > 0. {
        (4, 0.4)
    } else if f.kind == Kind::Barrel && f.fuse {
        (2, 0.5 + (now * 22.).sin() * 0.4)
    } else {
        (0, 0.)
    }
}

pub fn foes(
    time: Res<Time>,
    stage: Res<Stage>,
    models: Res<Models>,
    gltfs: Res<Assets<Gltf>>,
    mut troupe: ResMut<Troupe>,
    mut p: Painter,
    mut all: Query<
        (
            &mut Transform,
            &mut Look,
            Option<&mut Extra>,
            Option<&mut Critter>,
        ),
        Without<Motion>,
    >,
    mut inner: Query<(&mut Transform, &mut Motion, &mut Look)>,
    mut players: Query<&mut AnimationPlayer>,
) {
    let g = stage.game();
    let city = g.map() == crate::game::prologue::rooms::Map::City;
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    if troupe.room != g.serial {
        // Sala nova: ninguém da outra fica.
        troupe.room = g.serial;
        let old: Vec<Entity> = troupe.foes.drain().map(|f| f.1).collect();
        let items: Vec<Entity> = troupe.items.drain().map(|f| f.1).collect();
        let cars: Vec<Entity> = troupe.machines.drain().map(|f| f.1.0).collect();
        for e in old.into_iter().chain(items).chain(cars) {
            p.commands.entity(e).despawn();
        }
    }
    let w = &g.world;
    // Boneco só para quem está perto. Ele sai de cena um pouco depois de ficar longe,
    // para não ir e voltar na beirada.
    let us = w.heroes.each_ref().map(|h| h.at);
    let far = |f: &Foe| us.iter().map(|p| p.distance(f.at)).fold(1e4, f32::min);
    troupe.foes.retain(|id, e| {
        let keep = w.foe(*id).is_some_and(|f| !f.dead && far(f) < CAST + 6.);
        if !keep {
            p.commands.entity(*e).despawn();
        }
        keep
    });
    // Vestir muita gente de uma vez engasga. Quem ainda não aparece espera a vez.
    let mut turns = 2;
    for f in w.foes.iter().filter(|f| !f.dead && f.kind != Kind::Part) {
        let Some(&e) = troupe.foes.get(&f.id) else {
            let far = far(f);
            if far > CAST || far > ON_STAGE && turns == 0 {
                continue;
            }
            if far > ON_STAGE {
                turns -= 1;
            }
            if f.kind == Kind::Rat && gltfs.get(&models.rat).is_none() {
                continue;
            }
            let outer = p.actor(stage.root, Vec3::ZERO, Quat::IDENTITY);
            match f.kind {
                Kind::Rat => {
                    let scene = gltfs.get(&models.rat).unwrap().default_scene.clone();
                    p.commands.entity(outer.entity).insert(Critter {
                        player: None,
                        reel: default(),
                        act: 0.,
                    });
                    p.commands
                        .spawn((
                            WorldAssetRoot(scene.unwrap()),
                            Transform::from_scale(Vec3::splat(RAT)).with_rotation(yaw(PI)),
                            ChildOf(outer.entity),
                        ))
                        .observe(dress_rat);
                }
                Kind::Barrel => {
                    let size = f.tall * SCALE;
                    let inside = p.nest(
                        outer,
                        Vec3::Y * size / 2.,
                        Quat::IDENTITY,
                        Vec3::splat(size),
                    );
                    machines::barrel(&mut p, inside);
                }
                kind => {
                    let body = p.node(outer, Vec3::ZERO, yaw(PI));
                    p.commands.entity(body.entity).insert(Motion::default());
                    p.commands.entity(outer.entity).insert(Extra {
                        inner: body.entity,
                        feat: None,
                        t: 0.,
                        walk: 0.,
                    });
                    // As articulações procuram o movimento em quem guarda o `Motion`.
                    let body = At::from(body.entity);
                    foes::paint(&mut p, body, figure(kind).unwrap(), None, false);
                    p.commands.entity(body.entity).insert(Look::default());
                }
            }
            p.commands.entity(outer.entity).insert(Veiled::default());
            troupe.foes.insert(f.id, outer.entity);
            continue;
        };
        let Ok((mut place, mut look, extra, critter)) = all.get_mut(e) else {
            continue;
        };
        let (at, angle) = stage.seen(
            Body::Foe(f.id),
            Pose {
                at: f.pos(),
                angle: f.angle,
            },
        );
        let grow = 1. - (f.born / 0.55).clamp(0., 1.);
        place.translation = at;
        place.rotation = yaw(angle);
        place.scale = Vec3::splat(grow.max(0.01));
        // Na cidade ninguém aparece do nada: sobe pelo alçapão.
        if city && f.born > 0. && f.kind != Kind::Barrel {
            place.scale = Vec3::ONE;
            place.translation.y -= (1. - grow) * (f.tall * SCALE + 0.4);
        }
        if f.tumble != 0. {
            // Cambalhota em volta do meio do corpo.
            let middle = Vec3::Y * f.tall * SCALE * 0.45;
            let spin = pitch(f.tumble);
            let lifted = middle - place.rotation * spin * middle;
            place.translation += lifted;
            place.rotation *= spin;
        }
        let (kind, force) = tint_of(f, now);
        let next = Look {
            lit: p.lamps.sample(at + Vec3::Y * 0.9),
            flash: if p.settings.flashes {
                (f.shake / 0.15).clamp(0., 1.) * 0.7
            } else {
                0.
            },
            kind,
            force,
            ..default()
        };
        if *look != next {
            *look = next.clone();
        }
        let speed = f.pace * SCALE;
        if let Some(mut x) = extra {
            let still = f.frozen > 0.;
            let build = Build::of(figure(f.kind).unwrap());
            let feat = if f.asleep || f.stunned > 0. || f.afloat > 0. {
                Feat::Stun
            } else if f.floored > 0. {
                Feat::Down
            } else if f.swing > 0. {
                Feat::Swing
            } else if f.windup > 0. {
                Feat::Warn
            } else if speed > 0.35 {
                Feat::Walk
            } else {
                Feat::Idle
            };
            if x.feat != Some(feat) {
                (x.feat, x.t) = (Some(feat), 0.);
            }
            if !still {
                x.t += dt;
                x.walk += dt * speed / 3.;
            }
            let t = if feat == Feat::Walk { x.walk } else { x.t };
            if let Ok((mut body, mut motion, mut skin)) = inner.get_mut(x.inner) {
                let mut pose = motion.perform(feat, t, build);
                pose.rotation = yaw(PI) * pose.rotation;
                *body = pose;
                skin.set_if_neq(next);
            }
        }
        if let Some(mut rat) = critter {
            rat.act = (rat.act - dt).max(0.);
            let still = f.frozen > 0. || f.asleep;
            let clip = if f.windup > 0. || f.swing > 0. {
                2
            } else if f.shake > 0. || f.floored > 0. {
                3
            } else {
                usize::from(speed > 0.4)
            };
            let rat = &mut *rat;
            if let Some(mut player) = rat.player.and_then(|e| players.get_mut(e).ok()) {
                let mut take = Take::new(clip, clip < 2);
                take.fade = 0.1;
                take.speed = match clip {
                    _ if still => 0.,
                    1 => (speed / 4.2).clamp(0.5, 2.),
                    2 => 1.4,
                    _ => 1.,
                };
                rat.reel.run(&mut player, take, dt);
            }
        }
    }
    p.flush();
}

// ---------- atrás de parede ----------
/// Cópias da silhueta de quem pode ficar escondido.
#[derive(Component, Default)]
pub struct Veiled {
    copies: Vec<Entity>,
}

type Skins<'w, 's> = Query<
    'w,
    's,
    (
        &'static Mesh3d,
        &'static ChildOf,
        &'static Transform,
        Option<&'static SkinnedMesh>,
        Option<&'static MeshMorphWeights>,
        Option<&'static MeshMaterial3d<Gloss>>,
    ),
    (
        Without<MeshMaterial3d<Veil>>,
        Without<MeshMaterial3d<Outline>>,
    ),
>;

/// Contorno do alvo na mira: vermelho para bater, dourado para ajudar.
pub fn trace(
    mut commands: Commands,
    stage: Res<Stage>,
    art: Res<Art>,
    troupe: Res<Troupe>,
    mut inks: ResMut<Assets<Outline>>,
    mut ink: Local<Option<[Handle<Outline>; 2]>>,
    mut shown: Local<(Option<Entity>, Vec<Entity>)>,
    children: Query<&Children>,
    skins: Skins,
) {
    let g = stage.game();
    let who = if g.coop { MINE } else { g.who };
    let on = g.orders.on[who].filter(|_| !g.scene && !stage.halted);
    let target = match on {
        Some(Who::Foe(id)) => troupe.foe(id),
        Some(Who::Machine(id) | Who::Piece(id, _)) => troupe.machine(id),
        Some(Who::Hero(i)) => troupe.heroes[i],
        _ => None,
    };
    if shown.0 == target {
        return;
    }
    for e in shown.1.drain(..) {
        commands.entity(e).try_despawn();
    }
    let inks = ink.get_or_insert_with(|| {
        [0xff4326, 0xffcf6a].map(|c| {
            let line = color(c).to_linear().to_f32_array_no_alpha();
            inks.add(Outline {
                ink: Vec3::from_array(line).extend(0.0034),
            })
        })
    });
    let ink = &inks[usize::from(!matches!(on, Some(Who::Foe(_))))];
    let mut found = false;
    for child in target.iter().flat_map(|e| children.iter_descendants(*e)) {
        let Ok((mesh, parent, place, bones, weights, coat)) = skins.get(child) else {
            continue;
        };
        if coat.is_some_and(|c| c.0 == art.glass) {
            continue;
        }
        found = true;
        // Boneco com ossos tem malha mais pesada: quatro lados bastam.
        let sides: &[u32] = if bones.is_some() {
            &[1, 3, 5, 7]
        } else {
            &[0, 1, 2, 3, 4, 5, 6, 7]
        };
        for side in sides {
            let mut copy = commands.spawn((
                ChildOf(parent.0),
                mesh.clone(),
                MeshMaterial3d(ink.clone()),
                MeshTag::new(*side),
                *place,
                NotShadowCaster,
            ));
            if let Some(bones) = bones {
                copy.insert((bones.clone(), NoFrustumCulling));
            }
            if let Some(weights) = weights {
                copy.insert(weights.clone());
            }
            shown.1.push(copy.id());
        }
    }
    // Boneco recém-criado ainda não tem malha: tenta de novo no próximo quadro.
    shown.0 = target.filter(|_| found);
}

/// Pás de moinho: o ângulo e a pressa delas.
#[derive(Component, Default)]
pub struct Sails {
    turn: f32,
    pace: f32,
}

/// Travadas, só tremem no vento. Depois do tranco disparam e sossegam num giro calmo.
pub fn sails(time: Res<Time>, stage: Res<Stage>, mut all: Query<(&mut Transform, &mut Sails)>) {
    let (spun, now) = {
        let g = stage.game();
        (g.world.land.spun, g.world.time)
    };
    let dt = time.delta_secs();
    for (mut place, mut s) in &mut all {
        let goal = match spun {
            Some(t) if now - t < 1.4 => 7.,
            Some(_) => 1.1,
            None => 0.,
        };
        s.pace += (goal - s.pace) * (1. - (-dt * 2.2).exp());
        s.turn -= s.pace * dt;
        let shiver = if spun.is_none() {
            (time.elapsed_secs() * 5.3).sin() * 0.012
        } else {
            0.
        };
        place.rotation = roll(s.turn + shiver);
    }
}

/// Pedra alta em pé, pelo número dela no terreno.
#[derive(Component)]
pub struct Slab(pub usize);

/// Em pé, ela pende para o vão. Sem o pé, tomba cada vez mais depressa e assenta com um
/// tranco.
pub fn tumble(stage: Res<Stage>, mut all: Query<(&mut Transform, &Slab)>) {
    const LEAN: f32 = 0.16;
    let g = stage.game();
    let land = &g.world.land;
    for (mut place, slab) in &mut all {
        let Some(lean) = land.leans.get(slab.0) else {
            continue;
        };
        let angle = lean.since.map_or(LEAN, |since| {
            let k = (land.time - since) / TUMBLE;
            if k < 1. {
                let creep = (k * 60.).sin() * 0.008 * (1. - k * 2.).max(0.);
                LEAN + (FRAC_PI_2 - LEAN) * k.powi(3) + creep
            } else {
                let after = (k - 1.) * TUMBLE;
                FRAC_PI_2 - (after * 22.).sin().abs() * 0.035 * (-after * 7.).exp()
            }
        });
        place.rotation = roll(-angle);
    }
}

/// Quem está atrás de morro ou parede aparece como silhueta: azul e rosa a dupla,
/// vermelho os inimigos.
pub fn veil(
    mut commands: Commands,
    stage: Res<Stage>,
    canvas: Res<super::canvas::Canvas>,
    art: Res<Art>,
    troupe: Res<Troupe>,
    mut veils: ResMut<Assets<Veil>>,
    mut inks: Local<Option<[Handle<Veil>; 3]>>,
    mut all: Query<(&Transform, &mut Veiled)>,
    children: Query<&Children>,
    skins: Skins,
    mut shown: Query<&mut Visibility>,
) {
    let g = stage.game();
    let inks = inks.get_or_insert_with(|| {
        [0x54e6ff, 0xff98c5, 0xff5a3a].map(|c| veils.add(Veil::new(c, 0.3)))
    });
    let (w, h) = (g.world.land.w, g.world.land.h);
    // Numa cena a câmera já foi posta onde dá para ver.
    let blocked = |from: Vec3| {
        !stage.close
            && (1..34).any(|i| {
                let p = from + canvas.toward * (0.55 + i as f32 * 0.35);
                let (i, j) = (p.x.floor() as i32, p.z.floor() as i32);
                i >= 0 && j >= 0 && i < w && j < h && g.scape[(j * w + i) as usize].top > p.y
            })
    };
    let heroes = troupe
        .heroes
        .iter()
        .enumerate()
        .filter_map(|(i, e)| Some(((*e)?, i)));
    // Quem dorme atrás da parede continua sendo surpresa.
    let awake = |id: &u32| g.world.foe(*id).is_some_and(|f| !f.asleep && f.born <= 0.);
    let foes = troupe
        .foes
        .iter()
        .filter(|(id, _)| awake(id))
        .map(|(_, e)| (*e, 2));
    for (e, ink) in heroes.chain(foes) {
        let Ok((at, mut veiled)) = all.get_mut(e) else {
            continue;
        };
        let hidden = blocked(at.translation + Vec3::Y * 1.1);
        if hidden && veiled.copies.is_empty() {
            for child in children.iter_descendants(e) {
                let Ok((mesh, parent, place, bones, weights, coat)) = skins.get(child) else {
                    continue;
                };
                if coat.is_some_and(|c| c.0 == art.glass) {
                    continue;
                }
                let mut copy = commands.spawn((
                    ChildOf(parent.0),
                    mesh.clone(),
                    MeshMaterial3d(inks[ink].clone()),
                    *place,
                    Visibility::default(),
                    NotShadowCaster,
                ));
                if let Some(bones) = bones {
                    copy.insert((bones.clone(), NoFrustumCulling));
                }
                if let Some(weights) = weights {
                    copy.insert(weights.clone());
                }
                veiled.copies.push(copy.id());
            }
        }
        for copy in &veiled.copies {
            if let Ok(mut vis) = shown.get_mut(*copy) {
                vis.set_if_neq(if hidden {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
    }
}

// ---------- máquinas ----------
#[derive(Component, Default)]
pub struct Rolling(f32);

/// Vira a frente da peça para o lado `face`.
pub fn aim_of(face: u8) -> Quat {
    let s = SIDES[face as usize];
    match face {
        4 => pitch(FRAC_PI_2),
        5 => pitch(-FRAC_PI_2),
        _ => yaw(angle_of(Vec2::new(s[0] as f32, s[2] as f32))),
    }
}

/// Peças que giram e as que nunca viram com a face.
pub fn seat_of(part: Part, face: u8) -> Quat {
    match part {
        // O lado da roda é para onde ela rola. O eixo fica atravessado a ele.
        Part::Wheel if face == FRONT => Quat::IDENTITY,
        Part::Wheel => yaw(FRAC_PI_2),
        _ if part.seat() && face >= 4 => Quat::IDENTITY,
        _ => aim_of(face),
    }
}

/// Desenha a peça de um projeto na casa dela, com o que a prende nas vizinhas. `g` é a
/// casa, sem o giro da peça.
pub fn fit(p: &mut Painter, g: At, key: Key, piece: Piece, plan: &Plan) {
    let seat = seat_of(piece.part, piece.dir);
    let to = piece
        .on
        .map(|on| Vec3::from_array(std::array::from_fn(|i| f32::from(on[i] - key[i]))));
    if let (Part::Wheel, Some(to)) = (piece.part, to) {
        let cell = p.group(g, Vec3::NEG_Y * machines::DROP, seat);
        return machines::wheel(p, cell, seat.inverse() * to, piece.rolls());
    }
    if let Some(to) = to {
        machines::mount(p, g, piece.part, to, seat * Vec3::Z);
    }
    let cell = p.group(g, Vec3::ZERO, seat);
    machines::part(p, cell, piece.part, &Links::of(plan, key));
}

/// Quanto a máquina com rodas sobe, para elas pisarem no chão.
fn lift(m: &Machine) -> f32 {
    if m.holds(Part::Wheel) {
        machines::DROP * SIDE
    } else {
        0.
    }
}

fn assemble(p: &mut Painter, m: &Machine, root: At) {
    for b in &m.blocks {
        let at = v(
            b.local.x * SCALE,
            (b.key[1] as f32 + 0.5) * SIDE + lift(m),
            b.local.y * SCALE,
        );
        // Peça quase caindo pende para fora.
        let sag = match b.wear {
            2 => roll(0.16) * pitch(-0.1),
            1 => roll(-0.05),
            _ => Quat::IDENTITY,
        };
        let cell = p.nest(root, at, sag, Vec3::splat(SIDE));
        let piece = m.plan.get(b.key).unwrap_or(Piece {
            part: b.part,
            dir: b.face,
            on: None,
        });
        fit(p, cell, b.key, piece, &m.plan);
        let g = p.group(cell, Vec3::ZERO, seat_of(b.part, b.face));
        if b.wear > 0 {
            // Amassado: remendos escuros nas quinas.
            for k in 0..b.wear * 2 {
                let s = f32::from(k % 2) * 2. - 1.;
                let y = 0.22 - f32::from(k / 2) * 0.4;
                p.part(
                    g,
                    Box,
                    0x1c1a26,
                    v(s * 0.44, y, s * 0.3),
                    v(0.14, 0.22, 0.3),
                    roll(0.5),
                );
            }
        }
    }
}

pub fn machines(
    time: Res<Time>,
    stage: Res<Stage>,
    mut troupe: ResMut<Troupe>,
    mut p: Painter,
    mut all: Query<(&mut Transform, &mut Look, &mut Rolling), Without<Whirl>>,
    mut whirls: Query<(&mut Transform, &Whirl, &ChildOf)>,
) {
    let g = stage.game();
    let now = time.elapsed_secs();
    let dt = time.delta_secs();
    let w = &g.world;
    troupe.machines.retain(|id, (e, version)| {
        let keep = w.machine(*id).is_some_and(|m| m.version == *version);
        if !keep {
            p.commands.entity(*e).despawn();
        }
        keep
    });
    for m in &w.machines {
        let (at, angle) = stage.seen(
            Body::Machine(m.id),
            Pose {
                at: m.pos(),
                angle: m.angle,
            },
        );
        let place = Transform::from_translation(at).with_rotation(yaw(angle));
        let Some(&(e, _)) = troupe.machines.get(&m.id) else {
            let root = p.actor(stage.root, Vec3::ZERO, Quat::IDENTITY);
            assemble(&mut p, m, root);
            p.commands
                .entity(root.entity)
                .insert((Rolling::default(), place));
            troupe.machines.insert(m.id, (root.entity, m.version));
            continue;
        };
        let Ok((mut tr, mut look, mut roll)) = all.get_mut(e) else {
            continue;
        };
        let front = facing(m.angle);
        roll.0 = m.vel.dot(front) * SCALE / (machines::TIRE * SIDE);
        *tr = place;
        let hurt = m.blocks.iter().map(|b| b.shake).fold(0., f32::max);
        if hurt > 0. {
            let k = hurt.min(0.2) * 0.35;
            tr.translation += v((now * 71.).sin(), 0., (now * 63.).cos()) * k;
        }
        if m.phase == Phase::Building {
            // As peças se juntam no ar, girando.
            let k = (m.t / 0.45).clamp(0.05, 1.);
            tr.scale = Vec3::splat(k);
            tr.rotation *= yaw((1. - k) * 3.);
        }
        let (kind, force) = if m.phase == Phase::Dormant {
            (3, 0.7)
        } else if m.panic > 0. {
            (2, 0.5 + (now * 20.).sin() * 0.4)
        } else {
            (0, 0.)
        };
        let next = Look {
            lit: p.lamps.sample(at + Vec3::Y * 0.9),
            flash: if p.settings.flashes {
                (hurt / 0.2).min(1.) * 0.4
            } else {
                0.
            },
            kind,
            force,
            ..default()
        };
        if *look != next {
            *look = next;
        }
    }
    for (mut tr, whirl, parent) in &mut whirls {
        let speed = if whirl.rolls {
            all.get(parent.0).map_or(0., |m| m.2.0)
        } else {
            1.
        };
        if speed != 0. {
            tr.rotation *= Quat::from_axis_angle(whirl.axis, whirl.speed * speed * dt);
        }
    }
    p.flush();
}

// ---------- itens ----------
/// Coisa solta que gira no ar, com a altura de repouso.
#[derive(Component)]
pub struct Bob(f32);

pub fn rune(p: &mut Painter, g: At, r: Rune) {
    match r {
        Rune::Gem(gem) => {
            p.gem(g, gem.effect().color(), Vec3::ZERO, 0.5);
        }
        r => {
            // Formas, gatilhos e glifos: uma placa de pedra com o brilho da magia.
            let c = if matches!(r, Rune::Form(_)) {
                0xff98c5
            } else {
                0xffd36a
            };
            p.piece(g, Column, 0x4a3a6a, Vec3::ZERO, v(0.62, 0.14, 0.62));
            p.piece(g, Column, GOLD, v(0., 0.02, 0.), v(0.68, 0.08, 0.68));
            p.piece(g, Column, c | GLOW, v(0., 0.09, 0.), v(0.34, 0.05, 0.34));
            p.halo(g, c, Vec3::ZERO, 1.6);
        }
    }
}

pub fn things(
    time: Res<Time>,
    stage: Res<Stage>,
    mut troupe: ResMut<Troupe>,
    mut p: Painter,
    mut floats: Query<(&mut Transform, &Bob)>,
) {
    let g = stage.game();
    let w = &g.world;
    let us = w.heroes.each_ref().map(|h| h.at);
    let near = |p: Vec2, r: f32| us.iter().any(|h| h.distance(p) < r);
    troupe.items.retain(|id, e| {
        let lies = w.items.iter().find(|i| i.id == *id);
        let keep = lies.is_some_and(|i| near(i.at, CAST + 6.));
        if !keep {
            p.commands.entity(*e).despawn();
        }
        keep
    });
    for item in &w.items {
        if troupe.items.contains_key(&item.id) || !near(item.at, CAST) {
            continue;
        }
        let at = Vec3::new(item.at.x, item.y, item.at.y) * SCALE;
        let root = if item.chest {
            let root = p.actor(stage.root, at, yaw(PI));
            scenery::chest(&mut p, root, Vec3::ZERO);
            root
        } else {
            let root = p.actor(stage.root, at + Vec3::Y * 0.7, Quat::IDENTITY);
            let good = g
                .loot
                .iter()
                .find(|l| l.item == item.id)
                .and_then(|l| l.goods.first());
            match good {
                Some((Good::Part(part), _)) => {
                    let inside = p.nest(root, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.55));
                    machines::part(&mut p, inside, *part, &Links::default());
                    p.halo(root, 0xffd36a, Vec3::ZERO, 1.7);
                }
                Some((Good::Rune(r), _)) => rune(&mut p, root, *r),
                // Desenho e melhoria não ficam soltos no chão: quem os dá é a cena ou o quadro.
                Some((Good::Sketch(_) | Good::Perk(_), _)) | None => {}
            }
            p.commands.entity(root.entity).insert(Bob(at.y + 0.75));
            root
        };
        let lit = p.lamps.sample(at + Vec3::Y);
        p.commands
            .entity(root.entity)
            .insert(Look { lit, ..default() });
        troupe.items.insert(item.id, root.entity);
    }
    let t = time.elapsed_secs();
    for (mut tr, bob) in &mut floats {
        tr.translation.y = bob.0 + (t * 2.1 + tr.translation.x).sin() * 0.12;
        tr.rotation = yaw(t * 1.1);
    }
    p.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn o_rosto_foge_para_longe_de_quem_ouve() {
        assert_eq!(aside(0.9, 1., 0.), -1., "o outro está à esquerda");
        assert_eq!(aside(-0.9, -1., 0.), 1., "e à direita");
        // De frente um para o outro, foge para o lado da câmera, e não muda no meio.
        assert_eq!(aside(0.1, -0.5, 0.), -1.);
        assert_eq!(aside(-0.1, 0.5, -0.6), -1.);
    }

    #[test]
    fn quem_cora_de_costas_se_vira_para_a_camera() {
        assert_eq!(show(-0.1, 0.), 0., "já dá para ver");
        for off in [-3., -1.2, 0.8, 2.9] {
            assert!((off - show(off, 0.)).abs() < SHOWN + 0.001, "{off}");
        }
        // De costas o ângulo pula de um lado para o outro, e o giro não.
        assert!((show(-3.1, 1.) - show(3.1, 1.)).abs() < 0.2);
        assert!((show(3.1, -1.) - show(-3.1, -1.)).abs() < 0.2);
    }

    #[test]
    fn a_cabeca_gira_em_volta_da_vertical_mesmo_com_o_corpo_torto() {
        let above = yaw(0.8) * pitch(0.4) * roll(-0.3);
        let pose = pitch(-0.2) * yaw(0.1);
        let before = above * pose * Vec3::Z;
        let after = above * swivel(above, pose, 0.5, 0.) * Vec3::Z;
        assert!((after.y - before.y).abs() < 1e-4, "não sobe nem desce");
        assert!(after.distance(yaw(0.5) * before) < 1e-4);
        // E o queixo baixa.
        let nod = swivel(Quat::IDENTITY, Quat::IDENTITY, 0., 0.1) * Vec3::Z;
        assert!(nod.y < 0.);
    }
}
