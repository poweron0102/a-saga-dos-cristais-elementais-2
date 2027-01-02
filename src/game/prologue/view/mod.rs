//! O prólogo na tela. As regras andam em passos de 1/60 de segundo; aqui a imagem
//! caminha entre dois passos, e tudo o que se vê sai de [`Stage`].
mod actors;
mod aim;
mod boss;
mod camera;
mod canvas;
mod cues;
mod desk;
mod folk;
mod fx;
pub mod glyphs;
mod ground;
pub mod hands;
mod hud;
mod indoors;
mod input;
pub mod menus;
mod pics;
mod portal;
mod relics;
mod rings;
pub mod seats;
mod staging;
pub mod touch;
mod town;
pub mod vista;
mod wand;
pub mod widgets;
mod yard;

use super::{
    bench, city,
    game::{Game, Session, Shared},
    kit::Kit,
};
use crate::game::{
    GameState,
    camera::MainCamera,
    rules::{TICK, gap, land::SCALE},
    sound::Score,
    visuals::{
        art::{self, Art, Painter, yaw},
        dungeon, liquids, mine, outline, scenery,
        surfaces::{Gloss, Mood},
    },
    voice::Booth,
};
use avian3d::prelude::{Physics, PhysicsTime};
use bevy::{
    camera::visibility::RenderLayers,
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder},
    platform::collections::HashMap,
    prelude::*,
};
use canvas::Canvas;
use fx::Swarm;
use hands::Hands;
#[cfg(feature = "lab")]
use std::f32::consts::PI;
use std::sync::{Mutex, MutexGuard};

pub struct PrologueView;
impl Plugin for PrologueView {
    fn build(&self, app: &mut App) {
        app.add_plugins((outline::plugin, mine::skins))
            .init_resource::<Opening>()
            .init_resource::<cues::Air>()
            .init_resource::<wand::Wand>()
            .add_systems(Startup, straight_in)
            .add_systems(
                OnEnter(GameState::Prologue),
                (begin, pics::build, desk::build, hud::build).chain(),
            )
            .add_systems(
                OnExit(GameState::Prologue),
                (end, hud::close, desk::close, pics::close),
            )
            .add_systems(
                Update,
                (
                    (desk::listen, desk::work, desk::run, desk::draw, desk::paint).chain(),
                    input::read,
                    advance,
                    scenery_room,
                    (
                        actors::heroes,
                        actors::foes,
                        actors::machines,
                        actors::things,
                        folk::prepare,
                        folk::gather,
                        folk::act,
                        folk::errands,
                        yard::lids,
                        staging::dress,
                        actors::veil,
                        actors::trace,
                    )
                        .chain(),
                    boss::stand,
                    camera::follow,
                    actors::recede,
                    climate,
                    (vista::unroll, vista::horizon),
                    scenery_plots,
                    pics::shoot,
                    hud::refresh,
                    (
                        scenery::turn,
                        actors::sails,
                        actors::tumble,
                        (portal::part, portal::slide),
                        dungeon::flicker,
                        liquids::animate,
                        music,
                        speak,
                    ),
                )
                    .chain()
                    .run_if(resource_exists::<Stage>),
            )
            .add_systems(
                Update,
                (vista::backdrop, dungeon::flicker).run_if(in_state(GameState::MainMenu)),
            )
            .add_systems(
                PostUpdate,
                boss::reach
                    .after(bevy::app::AnimationSystems)
                    .before(TransformSystems::Propagate)
                    .run_if(resource_exists::<Stage>),
            )
            // Os efeitos saem da ponta do cajado, que só tem o lugar deste quadro
            // depois da animação.
            .add_systems(
                PostUpdate,
                (wand::track, cues::hear, cues::linger, cues::paint)
                    .chain()
                    .after(bevy::app::AnimationSystems)
                    .before(TransformSystems::Propagate)
                    .before(bevy::asset::AssetEventSystems)
                    .run_if(resource_exists::<Stage>),
            );
        hands::plugin(app);
        glyphs::plugin(app);
        touch::plugin(app);
        desk::plugin(app);
        menus::plugin(app);
        actors::plugin(app);
        folk::plugin(app);
        yard::plugin(app);
        boss::plugin(app);
        vista::plugin(app);
    }
}

/// Com o que a partida começa. Quem abre o prólogo escolhe antes.
#[derive(Resource, Default)]
pub struct Opening {
    pub kit: Option<Kit>,
    pub coop: bool,
    /// O robô de teste joga no lugar de quem joga.
    #[cfg(feature = "lab")]
    pub robot: bool,
}

/// `CRISTAIS_BENCH=5` abre o jogo no mapa gigante, com o prólogo repetido cinco vezes.
/// `CRISTAIS_CIDADE=1` o abre na cidade, sem mexer no save.
fn straight_in(mut opening: ResMut<Opening>, mut next: ResMut<NextState<GameState>>) {
    if let Some(n) = std::env::var("CRISTAIS_BENCH")
        .ok()
        .and_then(|n| n.parse().ok())
    {
        bench::set_times(n);
        opening.kit = Some(bench::kit(default()));
        next.set(GameState::Prologue);
    } else if std::env::var_os("CRISTAIS_CIDADE").is_some() {
        opening.kit = Some(Kit {
            trial: true,
            ..Kit::arriving(city::TOWN, default())
        });
        next.set(GameState::Prologue);
    }
}

/// Um corpo que a imagem acompanha entre dois passos.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Body {
    Hero(usize),
    Foe(u32),
    Machine(u32),
    Cast(u32),
    /// Alguém da cidade, pelo lugar na lista.
    Folk(usize),
    Boss,
}

/// Lugar em passos, com a altura, e para onde olha.
#[derive(Clone, Copy, Debug)]
pub struct Pose {
    pub at: Vec3,
    pub angle: f32,
}

#[derive(Resource)]
pub struct Stage {
    session: Mutex<Session>,
    shared: Shared,
    clock: f32,
    alpha: f32,
    past: HashMap<Body, Pose>,
    /// Raiz de tudo o que some ao sair do prólogo.
    pub root: Entity,
    /// O cenário, com o mapa a que ele pertence.
    room: Option<(u32, Entity)>,
    terra: Option<ground::Terra>,
    /// Menu, pausa ou Oficina abertos: o mundo espera.
    pub halted: bool,
    /// Quem está segurando o botão que mostra comandos e números.
    pub see: [bool; 2],
    /// A magia que alguém está mirando com o dedo.
    pub lead: Option<input::Lead>,
    /// Giro da câmera, que decide para onde é "cima" no direcional.
    pub turn: f32,
    /// Quanto a câmera já virou para trás, de 0 a 1, e o ponto que ela olha.
    pub swing: f32,
    pub eye: Vec3,
    /// A câmera é a de uma cena, perto dos dois.
    pub close: bool,
    /// A sombra está ajustada para essa câmera.
    near: bool,
    /// Quanto a câmera ergueu o olhar para a torre do relógio, e até onde a sombra vai.
    pub gaze: f32,
    far: f32,
    /// A luz de onde a câmera está.
    pub mood: Mood,
    #[cfg(feature = "lab")]
    robot: Option<super::bot::Bot>,
    /// Câmera de perto, para filmar: altura do quadro e se olha a Caldeira.
    #[cfg(feature = "lab")]
    zoomed: Option<(f32, bool)>,
    /// A dupla desliza pelo passeio do mapa gigante: blocos por segundo e quanto já
    /// andou.
    #[cfg(feature = "lab")]
    glide: Option<(f32, f32)>,
    /// O Rudeus bate sem parar.
    #[cfg(feature = "lab")]
    pub pound: bool,
    #[cfg(feature = "lab")]
    pub meter: Meter,
}

/// Quanto custam as regras e a pintura do cenário, para o benchmark.
#[cfg(feature = "lab")]
#[derive(Default)]
pub struct Meter {
    /// Cada passo das regras, em milissegundos.
    pub ticks: Vec<f32>,
    /// Cada vez que o cenário foi pintado: o quê e quanto levou.
    pub paints: Vec<(&'static str, f32)>,
}

impl Stage {
    #[cfg(feature = "lab")]
    pub fn print_bench_stats(&self) {
        let g = self.game();
        let land = &g.world.land;
        let awake = g.world.foes.iter().filter(|f| f.fights()).count();
        println!(
            "  mapa {}x{} = {} casas, {} inimigos ({awake} acordados), {} máquinas",
            land.w,
            land.h,
            land.cells.len(),
            g.world.foes.len(),
            g.world.machines.len()
        );
        let line = |name: &str, all: &[f32]| {
            let mut all = all.to_vec();
            all.sort_by(f32::total_cmp);
            let n = all.len();
            if n == 0 {
                return;
            }
            let mean = all.iter().sum::<f32>() / n as f32;
            println!(
                "  {name}: {n}x  média {mean:.3} ms  p50 {:.3}  p95 {:.3}  p99 {:.3}  pior {:.3}",
                all[n / 2],
                all[n * 95 / 100],
                all[n * 99 / 100],
                all[n - 1]
            );
        };
        line("regras por passo", &self.meter.ticks);
        let mut names: Vec<&str> = self.meter.paints.iter().map(|p| p.0).collect();
        names.sort_unstable();
        names.dedup();
        for name in names {
            let all: Vec<f32> = self
                .meter
                .paints
                .iter()
                .filter(|p| p.0 == name)
                .map(|p| p.1)
                .collect();
            line(name, &all);
        }
    }

    /// Com a câmera virada num mirante, só aparece o que está em cima dele: o terreno em
    /// volta não está pintado, e um boneco ali ficaria solto no ar. Em blocos da tela.
    pub fn hides(&self, g: &Game, at: Vec2) -> bool {
        self.swing > ALOFT
            && g.vista
                .is_some_and(|v| at.distance((v.posts[0] + v.posts[1]) / 2. * SCALE) > 9.)
    }

    pub fn game(&self) -> MutexGuard<'_, Game> {
        self.shared.lock().unwrap()
    }

    /// Ordens do laboratório para filmar de perto.
    #[cfg(feature = "lab")]
    pub fn film(&mut self, order: &str) {
        let words: Vec<&str> = order.split_whitespace().collect();
        let feat = |n: &str| {
            let n: usize = n.parse().ok()?;
            crate::game::rules::Feat::ALL
                .get(n.wrapping_sub(1))
                .copied()
        };
        match words.as_slice() {
            // Os dois param e ninguém se machuca.
            ["solo"] => {
                self.robot = None;
                let mut g = self.game();
                g.world.immortal = true;
                g.coop = true;
                g.hush();
                g.orders = default();
            }
            // assume <rudeus|mine>: sem conversa nem cena, e com este herói na mão.
            ["assume", who] => {
                let mut g = self.game();
                g.hush();
                (g.scene, g.world.immortal) = (false, true);
                g.who = usize::from(*who == "mine");
            }
            // fim: a tela do fim do prólogo.
            ["fim"] => self.game().draw(super::game::Turn::End, 0.3),
            // fala <nome>: corta a conversa que estiver no ar e começa esta.
            ["fala", id] => {
                let mut g = self.game();
                g.kit.said.remove(*id);
                g.shout(id);
            }
            // veios <números>: solta estes Veios (1 Fogo, 2 Água, 3 Terra, 4 Ar) e refaz a
            // cidade. Sem número, prende os quatro.
            ["veios", which @ ..] => {
                let mut g = self.game();
                for (k, freed) in g.kit.freed.iter_mut().enumerate() {
                    *freed = which.iter().any(|w| w.parse() == Ok(k + 1));
                }
                g.rebuild();
            }
            // missoes <tico> <varga> <odete>: refaz a cidade com cada missão neste ponto, de 0,
            // que ninguém pediu ainda, a 3, feita.
            ["missoes", steps @ ..] => {
                use super::kit::Step::*;
                let at = |k: usize| match steps.get(k) {
                    Some(&"1") => Going,
                    Some(&"2") => Back,
                    Some(&"3") => Done,
                    _ => New,
                };
                let mut g = self.game();
                let e = &mut g.kit.errands;
                (e.settled, e.closed) = (true, false);
                (e.spark, e.coat, e.soup) = (at(0), at(1), at(2));
                e.served = [e.soup > Going; 3];
                if e.spark == Done {
                    let sketch = super::kit::Good::Sketch(super::kit::Sketch::JetBull);
                    g.kit.gain(sketch, 1);
                }
                g.rebuild();
            }
            // desafios <n...>: cumpre estes, de 1 a 17, sem festa. cumpre <n>: cumpre um com
            // a faixa na tela. treino <1..5>: o sargento abre os alçapões.
            ["desafios", which @ ..] => {
                let mut g = self.game();
                for f in which.iter().filter_map(|n| feat(n)) {
                    g.boast(f);
                }
                g.yard.boasts.clear();
            }
            ["cumpre", n] => {
                if let Some(f) = feat(n) {
                    self.game().boast(f);
                }
            }
            ["treino", n] => {
                let n = n.parse().unwrap_or(1usize).clamp(1, 5) - 1;
                self.game().yard.order = Some(super::city::yard::Order::Start(n));
            }
            // mirante <1|2>: a dupla aparece no do passo ou no do fim, e a câmera vira.
            // Sem número, ela volta.
            ["mirante", n @ ..] => {
                let mut g = self.game();
                let Some(n) = n.first() else {
                    return g.look_away();
                };
                let vista = super::script::vista(&g, *n == "2");
                for (i, at) in vista.posts.into_iter().enumerate() {
                    let y = g.world.land.floor(at, 99.);
                    g.world.heroes[i].place(at, y);
                }
                g.vista = Some(vista);
                g.overlook();
            }
            // projetos: mais três máquinas na mochila. A segunda tem os dois bancos, e a
            // terceira junta caixotes, placa e Relicário, para ver as emendas.
            ["projetos"] => {
                use crate::game::rules::parts::*;
                let joints = Plan::build(&[
                    (CORE, FRONT, Part::Block, None),
                    ([0, 0, -1], RIGHT, Part::Block, None),
                    ([0, 0, -1], FRONT, Part::Plate, None),
                    ([1, 0, -1], UP, Part::Saw, None),
                    (CORE, RIGHT, Part::Wheel, None),
                    (CORE, BACK, Part::Reliquary, None),
                    ([0, 0, 1], BACK, Part::Saw, None),
                    (CORE, UP, Part::Block, None),
                ]);
                let mut g = self.game();
                (g.kit.plans[1], g.kit.plans[2]) = (cart(), duo_cart());
                g.kit.plans[3] = joints;
            }
            // dica <nome>: põe no ar uma dica da primeira vez, ou a de `chamar`.
            ["dica", name] => {
                use super::game::Hint::*;
                let mut g = self.game();
                g.teach_summon = *name == "chamar";
                let all = [Walk, Melee, Ask, Cast, Bench, Book, Guard, Drive, Flee];
                let hint = all
                    .iter()
                    .find(|h| format!("{h:?}").to_lowercase() == *name);
                if let Some(h) = hint {
                    g.hint(*h);
                }
            }
            ["perto", who, tall] => {
                self.zoomed = tall.parse().ok().map(|h| (h, *who == "caldeira"));
            }
            ["longe"] => self.zoomed = None,
            ["passeio", pace] => self.glide = pace.parse().ok().map(|p| (p, 0.)),
            ["dupla", x, z] => {
                let (Ok(x), Ok(z)) = (x.parse::<f32>(), z.parse::<f32>()) else {
                    return;
                };
                let mut g = self.game();
                for i in 0..2 {
                    let at = Vec2::new(x + i as f32 * 1.1, z);
                    let y = g.world.ground(at, 0.).y;
                    g.world.heroes[i].place(at, y);
                }
            }
            // pista <z>: na fuga, o carro salta para esta fileira da pista.
            ["pista", z] => {
                let Ok(z) = z.parse::<f32>() else { return };
                let mut g = self.game();
                if let Some(id) = g.world.heroes[0].ride {
                    g.world
                        .ready_car(id, super::rooms::spot(super::rooms::CHASE, 10., z), 0.);
                }
            }
            // ir <área 1..8> <x> <z>: a dupla aparece ali, em blocos da área.
            ["ir", n, x, z] => {
                let n: Vec<f32> = [n, x, z].iter().filter_map(|w| w.parse().ok()).collect();
                let &[n, x, z] = n.as_slice() else { return };
                let mut g = self.game();
                g.world.immortal = true;
                for i in 0..2 {
                    let at = super::rooms::spot(n as usize - 1, x + i as f32 * 1.6, z);
                    let y = g.world.land.floor(at, 99.);
                    g.world.heroes[i].place(at, y);
                }
            }
            // mine <área> <x> <z>: só a Mine aparece ali, longe do Rudeus.
            ["mine", n, x, z] => {
                let n: Vec<f32> = [n, x, z].iter().filter_map(|w| w.parse().ok()).collect();
                let &[n, x, z] = n.as_slice() else { return };
                let mut g = self.game();
                let at = super::rooms::spot(n as usize - 1, x, z);
                let y = g.world.land.floor(at, 99.);
                g.world.heroes[1].place(at, y);
            }
            // luta <n>: n autômatos duros de quebrar em volta da frente do Rudeus.
            ["luta", n] => {
                let n: usize = n.parse().unwrap_or(1);
                let mut g = self.game();
                g.world.immortal = true;
                g.world.foes.clear();
                let me = g.world.heroes[0].at;
                let front = Vec2::from_angle(PI / 2. - crate::game::camera::ANGLE + 1.4);
                g.world.heroes[0].dir = front;
                for k in 0..n {
                    let side = (k as f32 - (n - 1) as f32 / 2.) * 0.75;
                    let at = me + Vec2::from_angle(side).rotate(front) * 1.2;
                    let id = g.world.spawn(crate::game::rules::Kind::Automaton, at);
                    let f = g.world.foe_mut(id).unwrap();
                    (f.born, f.hp, f.max) = (0., 900., 900.);
                }
            }
            // martela: o Rudeus bate sem parar, até outro `martela`.
            ["martela"] => self.pound = !self.pound,
            // contra: todos armam o golpe, e ele esquiva na hora.
            ["contra"] => {
                let mut g = self.game();
                for f in &mut g.world.foes {
                    (f.windup, f.stunned) = (0.12, 0.);
                }
                g.world.dodge(0);
            }
            // ergue <área> <x> <z>: a terra fofa dali sobe, ou a pedra em pé dali tomba.
            ["ergue", n, x, z] => {
                let n: Vec<f32> = [n, x, z].iter().filter_map(|w| w.parse().ok()).collect();
                let &[n, x, z] = n.as_slice() else { return };
                let mut g = self.game();
                let at = super::rooms::spot(n as usize - 1, x, z);
                if let Some(i) = g.world.land.find(at) {
                    g.world.heave(i);
                    g.world.topple(i);
                }
            }
            // A dupla vai para o lado da câmera, e ela vira a barriga para a tela.
            // Com um número, a dupla fica a essa distância e ela vem andando.
            ["frente", far @ ..] => {
                let far = far.first().and_then(|n| n.parse().ok()).unwrap_or(4.4);
                let mut g = self.game();
                let Some(at) = g.world.boiler.as_ref().map(|b| b.at) else {
                    return;
                };
                let down = Vec2::from_angle(PI / 2. - crate::game::camera::ANGLE);
                for i in 0..2 {
                    let side = Vec2::new(down.y, -down.x) * (i as f32 * 2.4 - 1.2);
                    let at = at + down * far + side;
                    let y = g.world.ground(at, 0.).y;
                    g.world.heroes[i].place(at, y);
                }
            }
            [act] => {
                let mut g = self.game();
                if let Some(mut b) = g.world.boiler.take() {
                    b.force(&mut g.world, act);
                    g.world.boiler = Some(b);
                }
            }
            _ => {}
        }
    }

    /// O robô está no comando?
    fn driven(&self) -> bool {
        #[cfg(feature = "lab")]
        let on = self.robot.is_some();
        #[cfg(not(feature = "lab"))]
        let on = false;
        on
    }

    /// Alguém pediu para ver os números?
    pub fn sees(&self) -> bool {
        self.see.contains(&true)
    }

    /// Onde o corpo aparece neste quadro, em blocos, entre o passo passado e este.
    pub fn seen(&self, who: Body, now: Pose) -> (Vec3, f32) {
        let old = self.past.get(&who).copied().unwrap_or(now);
        // Salto grande é troca de lugar, e não movimento.
        let old = if old.at.distance_squared(now.at) > 4. {
            now
        } else {
            old
        };
        let at = old.at.lerp(now.at, self.alpha);
        let angle = old.angle + gap(now.angle, old.angle) * self.alpha;
        (at * SCALE, angle)
    }
}

/// Uma linha com o estado da partida, para o `diz` do laboratório.
#[cfg(feature = "lab")]
pub fn report(world: &bevy::ecs::world::World) -> String {
    let hands = world.resource::<Hands>();
    let Some(stage) = world.get_resource::<Stage>() else {
        return format!("fora do prólogo; {hands:?}");
    };
    let g = stage.game();
    let w = &g.world;
    let heroes: Vec<String> = [0, 1]
        .map(|i| {
            let h = &w.heroes[i];
            format!(
                "[em {:.1} olha {:.2} hp {:.0} carro {:?} mira {:.1?} em {:?} marca {:.1?}]",
                h.at, h.dir, h.hp, h.ride, g.orders.aim[i], g.orders.on[i], g.orders.spot[i],
            )
        })
        .into();
    format!(
        "who {} dupla {} cena {} fala {} ve {:?} escolha {:?} fantasma {:.1?} pedido {:?} máquinas {} magias {} parado {} dicas {:?} aviso {:?}\n  rudeus {}\n  mine {}\n  {hands:?}\n  {}",
        g.who,
        g.coop,
        g.scene,
        !g.quiet(),
        stage.see,
        g.pick,
        g.ghost.map(|x| (x.slot, x.at, x.angle)),
        g.mind.request.map(|r| (r.slot, r.on)),
        w.machines.len(),
        w.spells,
        stage.halted,
        [g.hint_of(0), g.hint_of(1)],
        g.notice,
        heroes[0],
        heroes[1],
        world.resource::<desk::Desk>().report(&g),
    )
}

fn poses(g: &Game) -> HashMap<Body, Pose> {
    let w = &g.world;
    let mut all = HashMap::default();
    let mut add = |who, at, angle| {
        all.insert(who, Pose { at, angle });
    };
    for h in &w.heroes {
        add(
            Body::Hero(h.who),
            h.pos(),
            crate::game::rules::angle_of(h.dir),
        );
    }
    for f in w.around_us() {
        add(Body::Foe(f.id), f.pos(), f.angle);
    }
    for m in &w.machines {
        add(Body::Machine(m.id), m.pos(), m.angle);
    }
    for c in &w.casts {
        add(Body::Cast(c.id), c.pos(), 0.);
    }
    for (k, p) in g.folk.iter().enumerate().filter(|f| f.1.room == g.room) {
        add(Body::Folk(k), p.pos(), crate::game::rules::angle_of(p.dir));
    }
    if let Some(b) = &w.boiler {
        add(Body::Boss, b.pos(), b.angle);
    }
    all
}

fn begin(
    mut commands: Commands,
    mut opening: ResMut<Opening>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Gloss>>,
    mut art: ResMut<Art>,
    mut physics: ResMut<Time<Physics>>,
    mut hands: ResMut<Hands>,
    pads: Query<(Entity, &Gamepad)>,
) {
    // Sem a tela de quem é quem, a dois o teclado é do Rudeus.
    let pair = opening
        .coop
        .then(|| hands.pair.unwrap_or_else(|| hands.guess(&pads)));
    hands.seat(pair, &pads);
    // As regras daqui têm o próprio chão. Os colisores do jogo antigo descansam.
    physics.pause();
    // Fotos e bancada têm luz de dia, seja qual for a sala.
    let bright = Mood {
        sky: art::DAY.sky * 1.5,
        earth: art::DAY.earth * 1.5,
        sun: (art::DAY.sun.truncate() * 1.25).extend(0.),
        ..art::DAY
    };
    let day = materials.get(&art.opaque).cloned();
    art.still = day.map(|m| materials.add(Gloss { mood: bright, ..m }));
    let kit = opening
        .kit
        .take()
        .or_else(Kit::load)
        .unwrap_or_else(|| Kit::arriving(0, default()));
    #[cfg(feature = "lab")]
    let began = std::time::Instant::now();
    let session = Session::new(kit, opening.coop);
    #[cfg(feature = "lab")]
    let meter = Meter {
        paints: vec![("montar o mapa", began.elapsed().as_secs_f32() * 1000.)],
        ..default()
    };
    let root = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();
    let canvas = Canvas::new(&mut commands, &mut meshes, &art, root);
    commands.insert_resource(canvas);
    commands.insert_resource(Swarm::default());
    commands.insert_resource(Stage {
        shared: session.game.clone(),
        session: Mutex::new(session),
        clock: 0.,
        alpha: 0.,
        past: default(),
        root,
        room: None,
        terra: None,
        halted: false,
        see: [false; 2],
        lead: None,
        turn: crate::game::camera::ANGLE,
        close: false,
        near: false,
        gaze: 0.,
        far: 0.,
        swing: 0.,
        eye: Vec3::ZERO,
        mood: art::DAY,
        #[cfg(feature = "lab")]
        robot: opening.robot.then(default),
        #[cfg(feature = "lab")]
        zoomed: None,
        #[cfg(feature = "lab")]
        glide: None,
        #[cfg(feature = "lab")]
        pound: false,
        #[cfg(feature = "lab")]
        meter,
    });
}

/// A voz da fala no ar. Com o jogo parado ela espera.
fn speak(time: Res<Time<Real>>, stage: Res<Stage>, mut booth: Booth) {
    let mut g = stage.game();
    g.voiced = booth.on();
    let line = g
        .recording()
        .and(g.line.as_ref())
        .map(|l| (l.serial, l.name()));
    let Some((id, name)) = line else {
        booth.hush();
        return;
    };
    booth.say(id, &name);
    booth.hold(stage.halted);
    let next = g.upcoming();
    booth.prepare(next.iter().map(String::as_str));
    if !stage.halted && booth.started() {
        g.hear(time.delta_secs());
    }
}

fn music(stage: Res<Stage>, mut score: ResMut<Score>) {
    score.set_if_neq(Score(Some(stage.game().music)));
}

/// Devolve a tela como o resto do jogo espera.
fn end(
    mut commands: Commands,
    mut booth: Booth,
    stage: Option<Res<Stage>>,
    mut art: ResMut<Art>,
    mut materials: ResMut<Assets<Gloss>>,
    settings: Res<crate::game::settings::Settings>,
    camera: Single<Entity, With<MainCamera>>,
    mut lamps: ResMut<art::Lamps>,
    mut physics: ResMut<Time<Physics>>,
    mut sun: Single<(&mut Transform, &mut CascadeShadowConfig), With<DirectionalLight>>,
    mut hands: ResMut<Hands>,
) {
    booth.hush();
    // Fora daqui ninguém tem aparelho marcado.
    hands.pair = None;
    physics.unpause();
    if let Some(stage) = stage {
        if !stage.game().ended {
            stage.game().save();
        }
        commands.entity(stage.root).despawn();
    }
    commands.remove_resource::<Stage>();
    commands.remove_resource::<Canvas>();
    commands.remove_resource::<Swarm>();
    commands.insert_resource(Score::default());
    // A Oficina manda a câmera olhar para uma camada vazia.
    commands.entity(*camera).insert(RenderLayers::layer(0));
    lamps.clear();
    art.eye = crate::game::camera::ANGLE;
    art.still = None;
    art.tune(&mut materials, Some(art::DAY), &settings);
    *sun.0 = Transform::from_xyz(-6., 10., -4.).looking_at(Vec3::ZERO, Vec3::Y);
    *sun.1 = CascadeShadowConfigBuilder {
        num_cascades: 1,
        maximum_distance: 46.,
        ..default()
    }
    .build();
}

/// Anda as regras o quanto o relógio pede.
fn advance(time: Res<Time>, mut stage: ResMut<Stage>) {
    let stage = &mut *stage;
    if stage.halted {
        return;
    }
    let dt = time.delta_secs();
    let pace = {
        let mut g = stage.shared.lock().unwrap();
        // O fantasma da máquina segue o mouse mesmo em câmera lenta.
        g.handle_ghost();
        if g.freeze > 0. {
            g.freeze -= dt;
            0.08
        } else if g.ghost.is_some() {
            0.16
        } else {
            1.
        }
    };
    stage.clock = (stage.clock + dt * pace).min(TICK * 5.);
    while stage.clock >= TICK {
        stage.clock -= TICK;
        #[cfg(feature = "lab")]
        if let Some(robot) = &mut stage.robot {
            robot.play(&mut stage.shared.lock().unwrap());
        }
        #[cfg(feature = "lab")]
        if let Some((pace, gone)) = &mut stage.glide {
            *gone += *pace * TICK / SCALE;
            let mut g = stage.shared.lock().unwrap();
            let stops = g.spots(g.room, 'W').to_vec();
            let mut left = *gone;
            let mut at = *stops.last().unwrap();
            for leg in stops.windows(2) {
                let long = leg[0].distance(leg[1]);
                if left <= long {
                    at = leg[0].move_towards(leg[1], left);
                    break;
                }
                left -= long;
            }
            for (i, side) in [-0.7, 0.7].into_iter().enumerate() {
                let p = at + Vec2::Y * side;
                let y = g.world.land.floor(p, 99.);
                g.world.heroes[i].place(p, y);
            }
        }
        #[cfg(feature = "lab")]
        let began = std::time::Instant::now();
        stage.past = poses(&stage.shared.lock().unwrap());
        stage.session.get_mut().unwrap().tick();
        #[cfg(feature = "lab")]
        stage
            .meter
            .ticks
            .push(began.elapsed().as_secs_f32() * 1000.);
    }
    stage.alpha = stage.clock / TICK;
}

/// Mapa refeito: larga o cenário velho e anota o que o novo precisa saber.
fn scenery_room(mut p: Painter, mut stage: ResMut<Stage>, mut swarm: ResMut<Swarm>) {
    let stage = &mut *stage;
    let g = stage.shared.lock().unwrap();
    if stage.room.is_some_and(|r| r.0 == g.serial) {
        return;
    }
    if let Some((_, old)) = stage.room {
        p.commands.entity(old).despawn();
    }
    p.lamps.clear();
    swarm.clear();
    let room = p
        .commands
        .spawn((
            ChildOf(stage.root),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    #[cfg(feature = "lab")]
    let began = std::time::Instant::now();
    stage.terra = Some(ground::Terra::new(&mut p, room, &g));
    #[cfg(feature = "lab")]
    stage
        .meter
        .paints
        .push(("sala", began.elapsed().as_secs_f32() * 1000.));
    stage.room = Some((g.serial, room));
    // Obriga a luz a se acertar neste quadro.
    stage.mood.level = f32::INFINITY;
}

/// A luz segue a câmera: no caminho entre duas áreas ela muda aos poucos, e na fuga o
/// sol gira junto com o olhar.
fn climate(
    p: Painter,
    mut stage: ResMut<Stage>,
    mut materials: ResMut<Assets<Gloss>>,
    mut skins: ResMut<Assets<mine::Skin>>,
    mut clear: ResMut<ClearColor>,
    mut sun: Single<(&mut Transform, &mut CascadeShadowConfig), With<DirectionalLight>>,
) {
    let z = stage.eye.z - super::sculpt::MARGIN as f32;
    let (mood, haze) = {
        let g = stage.game();
        (ground::climate(&g, z, stage.swing), ground::haze(&g, z))
    };
    let mut art = p.art;
    art.eye = stage.turn;
    let close = stage.close;
    let far = camera::shadows(stage.swing, stage.gaze);
    let same = close == stage.near && far == stage.far;
    if !mood.differs(stage.mood) && same {
        return;
    }
    (stage.mood, stage.near, stage.far) = (mood, close, far);
    art.tune(&mut materials, Some(mood), &p.settings);
    let a = mood.abyss.truncate() * haze;
    clear.0 = Color::linear_rgb(a.x, a.y, a.z);
    *sun.0 = Transform::from_translation(yaw(mood.sun.w) * Vec3::new(-6., 10., -4.))
        .looking_at(Vec3::ZERO, Vec3::Y);
    *sun.1 = CascadeShadowConfigBuilder {
        num_cascades: 1,
        // De perto a sombra só precisa cobrir o que a cena mostra, e fica mais nítida.
        minimum_distance: if close { 0.2 } else { 12. },
        maximum_distance: if close { 40. } else { far },
        ..default()
    }
    .build();
    // Os personagens com ossos têm material próprio, com a mesma luz.
    for (_, skin) in skins.iter_mut() {
        skin.mood = mood;
    }
}

/// De que ponto do giro em diante o mirante esconde o resto do mapa. No meio da volta a
/// câmera anda mais depressa, e a troca passa sem se notar.
const ALOFT: f32 = 0.5;

/// Pinta o cenário onde a câmera está, e o que mudou nele durante a luta.
fn scenery_plots(
    mut p: Painter,
    mut stage: ResMut<Stage>,
    camera: Single<(&Transform, &Projection), With<MainCamera>>,
) {
    let stage = &mut *stage;
    let g = stage.shared.lock().unwrap();
    let Some(terra) = &mut stage.terra else {
        return;
    };
    let (place, lens) = *camera;
    let view = lens.compute_frustum(&GlobalTransform::from(*place));
    let sight = g.vista.map(|v| ground::Sight {
        at: (v.posts[0] + v.posts[1]) / 2. * SCALE,
        // Só o próprio mirante: o resto do mapa fica embaixo dele e tiraria a vista.
        reach: 15.,
        tight: stage.swing > ALOFT,
    });
    #[cfg(feature = "lab")]
    let began = std::time::Instant::now();
    terra.follow(&mut p, &g.world.land, &view, place.translation, sight);
    #[cfg(feature = "lab")]
    stage
        .meter
        .paints
        .push(("cenário por quadro", began.elapsed().as_secs_f32() * 1000.));
}
