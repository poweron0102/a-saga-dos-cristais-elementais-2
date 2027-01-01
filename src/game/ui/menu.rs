//! Menu principal, pausa e telas de resultado.
use super::*;
use crate::game::{
    campaign::{Progress, VILLAGE, stages::stage},
    enemies::Enemy,
    lang::{Spoken, t},
    prologue::{
        kit::Kit,
        rooms,
        view::{
            Opening,
            hands::Hands,
            menus::{Act, Launch, tips},
            seats::{Table, Then},
            vista::Backdrop,
        },
    },
    visuals::title_cast::TitleHero,
};
use bevy::app::AppExit;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Lobby>()
        .init_resource::<MenuCue>()
        .add_systems(OnEnter(GameState::MainMenu), title)
        .add_systems(
            Update,
            (
                retitle.run_if(resource_changed::<Spoken>),
                choose,
                step_aside,
                lift,
            )
                .chain()
                .run_if(in_state(GameState::MainMenu)),
        )
        .add_systems(OnEnter(PlayState::Paused), pause)
        .add_systems(Update, resume.run_if(in_state(PlayState::Paused)))
        .add_systems(OnEnter(PlayState::Defeat), defeat)
        .add_systems(Update, retry.run_if(in_state(PlayState::Defeat)))
        .add_systems(OnEnter(PlayState::TutorialComplete), victory)
        .add_systems(Update, depart.run_if(in_state(PlayState::TutorialComplete)));
}

/// Escolhas do menu que sobrevivem à volta para ele.
#[derive(Resource, Default)]
struct Lobby {
    coop: bool,
    saved: bool,
    /// Segundo toque em "Novo jogo" confirma apagar o progresso.
    sure: bool,
    /// O prólogo que ficou pela metade.
    kit: Option<Kit>,
    shown: Option<(usize, bool, bool, bool)>,
}

/// Tudo o que o menu principal escreve.
#[derive(Component)]
struct Title;
#[derive(Component)]
struct Help;
#[derive(Component)]
struct ModeName;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Choice {
    #[default]
    Continue,
    New,
    Mode,
    Controls,
    Options,
    Quit,
}

/// Estado do menu principal lido pelos bonecos do fundo para reagir ao jogador.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq, Debug)]
pub struct MenuCue {
    pub choice: Choice,
    pub coop: bool,
    pub sure: bool,
    pub no_pad: bool,
    /// Muda a cada clique/toque no menu que mantém o jogador na tela.
    pub pulse: u32,
}

fn choices(saved: bool) -> Vec<Choice> {
    use Choice::*;
    // No navegador quem sai é a aba.
    let quit = !cfg!(target_arch = "wasm32");
    let all = [
        (Continue, saved),
        (New, true),
        (Mode, true),
        (Controls, true),
        (Options, true),
        (Quit, quit),
    ];
    all.into_iter().filter(|c| c.1).map(|c| c.0).collect()
}

fn title(
    mut ui: Ui,
    mut lobby: ResMut<Lobby>,
    mut focus: ResMut<Focus>,
    mut cue: ResMut<MenuCue>,
    progress: Res<Progress>,
) {
    lobby.kit = Kit::load().filter(|_| !progress.tutorial);
    lobby.saved = progress.tutorial || lobby.kit.is_some();
    lobby.sure = false;
    lobby.shown = None;
    let list = choices(lobby.saved);
    *cue = MenuCue {
        choice: list[0],
        coop: lobby.coop,
        sure: false,
        no_pad: false,
        pulse: 0,
    };
    focus.open(1, list.len(), 0);
    let dark = ui.frame(DespawnOnExit(GameState::MainMenu), 0);
    let dark = ui.panel(dark, rect(-1280., -720., 3840., 2160.), INK, 1.);
    ui.cmd
        .entity(dark)
        .insert((Curtain::default(), Pickable::IGNORE));
    paint(&mut ui, &lobby, &progress);
}

/// A língua mudou nas opções, que ficam por cima: escreve tudo de novo.
fn retitle(
    mut ui: Ui,
    mut lobby: ResMut<Lobby>,
    progress: Res<Progress>,
    spoken: Res<Spoken>,
    old: Query<Entity, With<Title>>,
) {
    if spoken.is_added() {
        return;
    }
    for e in &old {
        ui.cmd.entity(e).despawn();
    }
    lobby.shown = None;
    paint(&mut ui, &lobby, &progress);
}

/// O escuro que cobre o cenário enquanto ele carrega, e há quanto tempo.
#[derive(Component, Default)]
struct Curtain(f32);

/// Abre quando o vale e os dois heróis já estão no lugar. Se algo demorar, abre assim mesmo.
fn lift(
    mut commands: Commands,
    time: Res<Time<Real>>,
    valley: Query<(), With<Backdrop>>,
    heroes: Query<&TitleHero>,
    mut curtain: Query<(Entity, &mut Curtain, &mut BackgroundColor)>,
) {
    const PATIENCE: f32 = 5.;
    const OPENS: f32 = 0.7;
    let set = !valley.is_empty() && heroes.iter().all(TitleHero::ready);
    for (e, mut c, mut bg) in &mut curtain {
        c.0 += time.delta_secs().min(0.05);
        if set {
            c.0 = c.0.max(PATIENCE);
        }
        let k = (c.0 - PATIENCE) / OPENS;
        bg.0.set_alpha(1. - k.clamp(0., 1.));
        if k >= 1. {
            commands.entity(e).despawn();
        }
    }
}

/// Outra tela aberta toma o lugar do menu, com o cenário ainda atrás.
fn step_aside(focus: Res<Focus>, mut all: Query<&mut Visibility, With<Title>>) {
    let want = if focus.depth() > 1 {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut v in &mut all {
        v.set_if_neq(want);
    }
}

/// Onde começa a lista, e a distância entre os itens.
const TOP: f32 = 312.;
const PITCH: f32 = 47.;

fn paint(ui: &mut Ui, lobby: &Lobby, progress: &Progress) {
    let list = choices(lobby.saved);
    let root = ui.frame(DespawnOnExit(GameState::MainMenu), 1);
    let root = {
        // O que some quando outra tela abre fica num nó só.
        let node = Node {
            width: percent(100),
            height: percent(100),
            ..default()
        };
        let all = (ChildOf(root), node, Title, Visibility::Inherited);
        ui.cmd.spawn(all).id()
    };
    ui.page(root);
    ui.art(root, rect(76., 44., 96., 96.), "emblema");
    ui.label(root, 192., 58., spaced(t!("jogo.lugar")), 15., MINT);
    ui.carved(root, (190., 82.), t!("jogo.linha1"), 38., CREAM);
    ui.carved(root, (78., 126.), t!("jogo.linha2"), 86., CREAM);
    // O número vem depois da última palavra, do tamanho que ela tiver.
    let size = 62.;
    for (y, inks) in [(size * 0.055, [0x4a2b22; 2]), (0., [GOLD, CREAM])] {
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(78),
            top: px(213. + y),
            column_gap: px(15),
            ..default()
        };
        let line = ui.cmd.spawn((ChildOf(root), node)).id();
        for (text, c) in [t!("jogo.linha3"), "II"].into_iter().zip(inks) {
            let e = ui.label(line, 0., 0., text, size, c);
            ui.cmd.entity(e).insert(Node::default());
        }
    }
    let crystals = progress.count();
    for (i, choice) in list.iter().enumerate() {
        let y = TOP + i as f32 * PITCH;
        let row = ui.ribbon(root, rect(72., y, 500., 42.), 1, i);
        let (name, info) = match choice {
            Choice::Continue => (
                t!("menu.continuar"),
                if progress.tutorial {
                    let crystals = t!("menu.cristais", n = crystals);
                    format!("{crystals}   ·   {}", clock(progress.seconds))
                } else {
                    let kit = lobby.kit.as_ref();
                    let (room, secs) = kit.map_or((0, 0.), |k| (k.room, k.seconds));
                    format!("{}   ·   {}", rooms::name(room), clock(secs as u32))
                },
            ),
            Choice::New => (t!("menu.novo"), String::new()),
            Choice::Mode => (t!("menu.jogadores"), String::new()),
            Choice::Controls => (t!("menu.controles"), String::new()),
            Choice::Options => (t!("menu.opcoes"), String::new()),
            Choice::Quit => (t!("menu.sair"), String::new()),
        };
        ui.label(row, 46., 8., name, 22., CREAM);
        let info = ui.label(row, 204., 12., info, 16., MUTED);
        if *choice == Choice::Mode {
            ui.cmd.entity(info).insert(ModeName);
        }
    }
    let help = ui.block(root, (92., 612., 470.), "", 16., MINT);
    ui.cmd.entity(help).insert(Help);
    let list = [
        (Act::Choose, t!("rodape.selecionar")),
        (Act::Ok, t!("rodape.confirmar")),
    ];
    tips(ui, root, rect(90., 664., 440., 26.), &list);
}

#[allow(clippy::too_many_arguments)]
fn choose(
    nav: Res<Nav>,
    mut focus: ResMut<Focus>,
    mut lobby: ResMut<Lobby>,
    mut cue: ResMut<MenuCue>,
    pads: Query<Entity, With<Gamepad>>,
    hands: Res<Hands>,
    mut mode: ResMut<ControlMode>,
    progress: Res<Progress>,
    mut help: Single<&mut Text, (With<Help>, Without<ModeName>)>,
    mut name: Single<&mut Text, (With<ModeName>, Without<Help>)>,
    mut next: ResMut<NextState<GameState>>,
    mut exit: MessageWriter<AppExit>,
    (mut options, mut guide): (ResMut<options::Open>, ResMut<guide::Open>),
    mut launch: ResMut<Launch>,
    mut table: ResMut<Table>,
    mut opening: ResMut<Opening>,
) {
    let list = choices(lobby.saved);
    // A dois, cada um precisa do próprio aparelho.
    let alone = hands.devices(pads.iter()).len() < 2;
    // Da vila em diante o jogo ainda é o antigo, sem toque: ali o par pede um controle.
    let village = progress.tutorial;
    let bare = hands.bare(pads.iter()) || lobby.coop && pads.is_empty();
    let mut pulsed = false;
    if focus.active(1) {
        let choice = list[focus.at(1).min(list.len() - 1)];
        let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
        if nav.up || nav.down {
            lobby.sure = false;
        }
        let side = (nav.left || nav.right) && !nav.again;
        if choice == Choice::Mode && (press || side) {
            lobby.coop = !lobby.coop;
            pulsed = true;
        }
        let start = match choice {
            Choice::Continue => press && !(village && bare),
            Choice::New if press && lobby.saved && !lobby.sure => {
                lobby.sure = true;
                pulsed = true;
                false
            }
            Choice::New => press,
            _ => false,
        };
        if start && !(lobby.coop && alone) {
            *mode = if lobby.coop {
                ControlMode::LocalCoop
            } else {
                ControlMode::Solo(HeroId::Rudeus)
            };
            // A dois, o prólogo começa por quem é quem.
            if choice == Choice::New {
                // A dificuldade e a abertura vêm antes. O jogo antigo só é apagado lá.
                if lobby.coop {
                    table.ask = Some(Then::Levels);
                } else {
                    launch.0 = Some(false);
                }
            } else if progress.tutorial {
                focus.close(1);
                next.set(GameState::Playing);
            } else if lobby.coop {
                // Uma cópia: quem voltar daqui ainda pode continuar.
                table.ask = lobby.kit.clone().map(|k| Then::Enter(Box::new(k)));
            } else {
                focus.close(1);
                opening.kit = lobby.kit.take();
                opening.coop = false;
                next.set(GameState::Prologue);
            }
        } else if start {
            pulsed = true;
        }
        if choice == Choice::Options && press {
            options.0 = true;
            pulsed = true;
        }
        if choice == Choice::Controls && press {
            guide.0 = Some(guide::Book::Prologue { coop: lobby.coop });
            pulsed = true;
        }
        if choice == Choice::Quit && press {
            exit.write(AppExit::Success);
        }
    }
    let focused = list[focus.at(1).min(list.len() - 1)];
    let next_cue = MenuCue {
        choice: focused,
        coop: lobby.coop,
        sure: lobby.sure,
        no_pad: alone,
        pulse: cue.pulse + u32::from(pulsed),
    };
    if *cue != next_cue {
        *cue = next_cue;
    }
    let state = (
        focus.at(1),
        lobby.coop,
        lobby.sure,
        alone || village && bare,
    );
    if lobby.shown == Some(state) {
        return;
    }
    lobby.shown = Some(state);
    let mode = t!(if lobby.coop {
        "menu.dupla"
    } else {
        "menu.solo"
    });
    name.0 = format!("‹   {mode}   ›");
    help.0 = t!(match focused {
        _ if lobby.coop && alone => "menu.ajuda.sem_par",
        Choice::Continue if village && bare => "menu.ajuda.vila_sem_controle",
        Choice::Continue if progress.tutorial => "menu.ajuda.vila",
        Choice::Continue => "menu.ajuda.continuar",
        Choice::New if lobby.sure => "menu.ajuda.apagar",
        Choice::New => "menu.ajuda.novo",
        Choice::Mode if lobby.coop && hands.touching => "menu.ajuda.dupla_toque",
        Choice::Mode if lobby.coop => "menu.ajuda.dupla",
        Choice::Mode => "menu.ajuda.solo",
        Choice::Controls => "menu.ajuda.controles",
        Choice::Options => "menu.ajuda.opcoes",
        Choice::Quit => "menu.ajuda.sair",
    })
    .into();
}

// ---------- da vila em diante ----------
// O jogo antigo, que ainda vai ser refeito: os textos dele não estão na tabela.
const PAUSE: [&str; 6] = [
    "Continuar",
    "Controles",
    "Opções",
    "Recomeçar a fase",
    "Voltar para a vila",
    "Menu principal",
];

fn pause(mut ui: Ui, run: Res<Run>, mut focus: ResMut<Focus>, progress: Res<Progress>) {
    let root = ui.frame(DespawnOnExit(PlayState::Paused), 6);
    ui.veil(root, 0.45);
    ui.page(root);
    ui.heading(root, (80., 84.), run.title(), "Jogo pausado");
    focus.open(1, PAUSE.len(), 0);
    for (i, name) in PAUSE.into_iter().enumerate() {
        let row = ui.ribbon(root, rect(72., 190. + i as f32 * 50., 480., 44.), 1, i);
        let blocked = i == 4 && (!progress.tutorial || run.room == VILLAGE);
        ui.label(
            row,
            46.,
            9.,
            name,
            21.,
            if blocked { 0x6b7a90 } else { CREAM },
        );
    }
    let plate = ui.slab(root, rect(80., 520., 470., 88.), "placa");
    let facts = [
        ("Fragmentos", progress.fragments.to_string()),
        ("Cristais", format!("{} / 4", progress.count())),
        ("Memórias", format!("{} / 13", progress.memories.len())),
    ];
    for (i, (name, value)) in facts.into_iter().enumerate() {
        let x = 30. + i as f32 * 146.;
        ui.label(plate, x, 18., name, 14.5, MUTED);
        ui.label(plate, x, 40., value, 22., GOLD);
    }
    let list = [
        (Act::Choose, "Selecionar"),
        (Act::Ok, "Confirmar"),
        (Act::Back, "Voltar ao jogo"),
    ];
    tips(&mut ui, root, rect(90., 664., 600., 26.), &list);
}

#[allow(clippy::too_many_arguments)]
fn resume(
    nav: Res<Nav>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut focus: ResMut<Focus>,
    mut run: ResMut<Run>,
    progress: Res<Progress>,
    mut next: ResMut<NextState<PlayState>>,
    mut game: ResMut<NextState<GameState>>,
    mut options: ResMut<options::Open>,
    mut guide: ResMut<guide::Open>,
) {
    if !focus.active(1) {
        return;
    }
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    let start =
        keys.just_pressed(KeyCode::F1) || pads.iter().any(|p| p.just_pressed(GamepadButton::Start));
    let choice = if nav.back || start {
        0
    } else if press {
        focus.at(1)
    } else {
        return;
    };
    match choice {
        0 => next.set(run.playing_state()),
        1 => {
            guide.0 = Some(guide::Book::Village);
            return;
        }
        2 => {
            options.0 = true;
            return;
        }
        3 => {
            run.engaged = false;
            run.restart();
            next.set(PlayState::Exploring);
        }
        4 if progress.tutorial && run.room != VILLAGE => {
            run.engaged = false;
            run.pending = Some(VILLAGE);
            next.set(PlayState::Exploring);
        }
        5 => game.set(GameState::MainMenu),
        _ => return,
    }
    focus.close(1);
}

const FALL: [&str; 3] = [
    "Voltar ao último objetivo",
    "Recomeçar a fase",
    "Voltar para a vila",
];

fn defeat(
    mut ui: Ui,
    run: Res<Run>,
    mut focus: ResMut<Focus>,
    progress: Res<Progress>,
    hands: Res<Hands>,
    enemies: Query<&Enemy>,
) {
    let root = ui.frame(DespawnOnExit(PlayState::Defeat), 8);
    ui.veil(root, 0.72);
    ui.dusk(root, 0.8);
    ui.banner(root, 112., "Rudeus & Mine", "A dupla caiu", GOLD);
    let boss = enemies.iter().find(|e| e.boss);
    ui.center(
        root,
        244.,
        match (boss, stage(run.room)) {
            (Some(b), _) => format!(
                "{}   ·   {:.0}% de vida restante",
                b.kind_name(),
                100. * b.hp / b.max
            ),
            (_, Some(s)) => format!(
                "{}   ·   objetivo {} de {}",
                s.name,
                run.step + 1,
                s.steps.len()
            ),
            _ => run.title().into(),
        },
        18.,
        CREAM,
    );
    let tip = match run.room {
        10..=12 => "Água e Gelo apagam gêiseres por 8 segundos.",
        20..=22 => "Gelo sobre o canal dura 10 segundos. Fogo derrete na hora.",
        30..=32 => "O Golem só bloqueia pela frente. Dê a volta ou use Magma.",
        40..=42 => "Um bloco entre você e o vento segura a rajada.",
        13 | 23 | 33 | 43 | 51 => "Os ícones sobre o chefe mostram quais runas abrem a guarda.",
        _ => "Segure {C|R3} perto do aliado caído para reanimá-lo.",
    };
    let node = Node {
        justify_content: JustifyContent::Center,
        ..rect(0., 284., 1280., 30.)
    };
    rich(
        &mut ui,
        root,
        node,
        Rich::new(tip, hands.menu(), 17., MUTED),
    );
    let count = if progress.tutorial { 3 } else { 2 };
    focus.open(1, count, 0);
    for (i, name) in FALL.into_iter().enumerate().take(count) {
        let row = ui.card(root, rect(440., 346. + i as f32 * 68., 400., 58.), 1, i);
        ui.center(row, 17., name, 19., CREAM);
    }
    ui.center(
        root,
        600.,
        "Fragmentos e memórias ficam com vocês.",
        16.,
        MUTED,
    );
}

fn retry(
    nav: Res<Nav>,
    chosen: Res<crate::game::intent::Chosen>,
    mut mode: ResMut<ControlMode>,
    mut focus: ResMut<Focus>,
    mut run: ResMut<Run>,
    mut next: ResMut<NextState<PlayState>>,
) {
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    if !press {
        return;
    }
    match focus.at(1) {
        0 => run.pending = Some(run.room),
        1 => run.restart(),
        _ => run.pending = Some(VILLAGE),
    }
    // Volta com quem a pessoa escolheu, não com quem sobrou de pé.
    if let ControlMode::Solo(active) = &mut *mode {
        *active = chosen.0;
    }
    focus.close(1);
    next.set(PlayState::Exploring);
}

fn victory(mut ui: Ui, run: Res<Run>, mut focus: ResMut<Focus>) {
    let root = ui.frame(DespawnOnExit(PlayState::TutorialComplete), 8);
    ui.veil(root, 0.72);
    ui.dusk(root, 0.8);
    ui.banner(
        root,
        176.,
        "Antecâmara da Forja",
        "Forja estabilizada",
        GOLD,
    );
    let t = run.elapsed as u32;
    ui.center(
        root,
        322.,
        format!(
            "Autômato Caldeira derrotado em {} min {:02} s",
            t / 60,
            t % 60
        ),
        18.,
        CREAM,
    );
    ui.center(
        root,
        356.,
        "Lá em cima, a Cidadela espera por vocês. E por respostas.",
        17.,
        MUTED,
    );
    focus.open(1, 1, 0);
    let row = ui.card(root, rect(440., 430., 400., 62.), 1, 0);
    ui.center(row, 19., "Subir para a vila", 20., CREAM);
}

fn depart(
    nav: Res<Nav>,
    mut focus: ResMut<Focus>,
    mut run: ResMut<Run>,
    mut next: ResMut<NextState<PlayState>>,
) {
    if nav.ok || std::mem::take(&mut focus.bypass_change_detection().click) {
        run.pending = Some(VILLAGE);
        focus.close(1);
        next.set(PlayState::Exploring);
    }
}
