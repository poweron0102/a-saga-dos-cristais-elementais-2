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
        },
    },
};
use bevy::app::AppExit;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Lobby>()
        .init_resource::<MenuCue>()
        .add_systems(OnEnter(GameState::MainMenu), title)
        .add_systems(
            Update,
            (retitle.run_if(resource_changed::<Spoken>), choose)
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

/// A tela inteira do menu principal.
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

fn paint(ui: &mut Ui, lobby: &Lobby, progress: &Progress) {
    let list = choices(lobby.saved);
    let root = ui.frame((DespawnOnExit(GameState::MainMenu), Title), 1);
    ui.cmd.spawn((
        ChildOf(root),
        rect(-640., -360., 1465., 1440.),
        BackgroundGradient::from(LinearGradient::to_right(vec![
            ColorStop::new(color(INK), percent(0)),
            ColorStop::new(color(INK), percent(44)),
            ColorStop::new(color(INK).with_alpha(0.96), percent(67)),
            ColorStop::new(color(INK).with_alpha(0.82), percent(80)),
            ColorStop::new(Color::NONE, percent(100)),
        ])),
    ));
    ui.panel(root, rect(86., 71., 47., 2.), GOLD, 1.);
    ui.diamond(root, 141., 67., 10., GOLD);
    ui.label(root, 166., 60., spaced(t!("jogo.lugar")), 17., GOLD);
    ui.label(root, 87., 100., t!("jogo.linha1"), 34., CREAM);
    ui.label(root, 83., 132., t!("jogo.linha2"), 72., CREAM);
    // O número vem depois da última palavra, do tamanho que ela tiver.
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(83),
        top: px(204),
        column_gap: px(15),
        ..default()
    };
    let line = ui.cmd.spawn((ChildOf(root), node)).id();
    for (text, c) in [(t!("jogo.linha3"), GOLD), ("II", CREAM)] {
        let e = ui.label(line, 0., 0., text, 62., c);
        ui.cmd.entity(e).insert(Node::default());
    }
    let crystals = progress.count();
    for (i, choice) in list.iter().enumerate() {
        let y = 306. + i as f32 * 58.;
        let row = ui.item(root, rect(87., y, 436., 50.), 1, i);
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
            Choice::Options => (t!("menu.opcoes"), String::new()),
            Choice::Quit => (t!("menu.sair"), String::new()),
        };
        ui.diamond(row, 22., 19., 10., if i == 0 { GOLD } else { MINT });
        ui.label(row, 52., 11., name, 21., CREAM);
        let info = ui.label(row, 196., 15., info, 16., MUTED);
        if *choice == Choice::Mode {
            ui.cmd.entity(info).insert(ModeName);
        }
    }
    let help = ui.block(root, (89., 606., 520.), "", 16., MINT);
    ui.cmd.entity(help).insert(Help);
    let list = [
        (Act::Choose, t!("rodape.selecionar")),
        (Act::Ok, t!("rodape.confirmar")),
    ];
    tips(ui, root, rect(88., 658., 440., 26.), &list);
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
    mut options: ResMut<options::Open>,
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
        Choice::Options => "menu.ajuda.opcoes",
        Choice::Quit => "menu.ajuda.sair",
    })
    .into();
}

// ---------- da vila em diante ----------
// O jogo antigo, que ainda vai ser refeito: os textos dele não estão na tabela.
const PAUSE: [&str; 5] = [
    "Continuar",
    "Opções",
    "Recomeçar a fase",
    "Voltar para a vila",
    "Menu principal",
];

fn pause(
    mut ui: Ui,
    run: Res<Run>,
    mode: Res<ControlMode>,
    mut focus: ResMut<Focus>,
    progress: Res<Progress>,
) {
    let root = ui.frame(DespawnOnExit(PlayState::Paused), 6);
    ui.veil(root, 0.84);
    ui.label(root, 80., 52., "Jogo pausado", 40., CREAM);
    ui.label(root, 82., 104., run.title(), 18., MINT);
    focus.open(1, PAUSE.len(), 0);
    for (i, name) in PAUSE.into_iter().enumerate() {
        let row = ui.item(root, rect(80., 160. + i as f32 * 60., 330., 50.), 1, i);
        let blocked = i == 3 && (!progress.tutorial || run.room == VILLAGE);
        ui.diamond(row, 22., 19., 10., if blocked { LINE } else { GOLD });
        ui.label(
            row,
            52.,
            12.,
            name,
            19.,
            if blocked { 0x6b7a90 } else { CREAM },
        );
    }
    ui.label(
        root,
        80.,
        484.,
        format!("Fragmentos   {}", progress.fragments),
        17.,
        GOLD,
    );
    ui.label(
        root,
        80.,
        512.,
        format!(
            "Cristais   {} / 4      Memórias   {} / 13",
            progress.count(),
            progress.memories.len()
        ),
        17.,
        MUTED,
    );
    let panel = ui.plate(root, rect(450., 52., 750., 616.), NAVY, LINE);
    for (x, icon, name, c, lines) in [
        (
            28.,
            Icon::Rudeus,
            "Rudeus",
            GOLD,
            [
                ("J  Clique esq.  RT", "Martelo, reparo e coleta"),
                ("K  Clique dir.  LT", "Escudo e aparo"),
                ("1 2 3  Direcional", "Escolher projeto"),
                ("E  RB", "Implantar"),
                ("R  Direc. baixo", "Girar projeto"),
                ("H  B", "Desmontar na mira"),
                ("Espaço  A", "Esquivar"),
            ],
        ),
        (
            390.,
            Icon::Mine,
            "Mine",
            PINK,
            [
                ("J  Clique esq.  RT", "Projétil, 9 de mana"),
                ("K  Clique dir.  LT", "Área, 24 de mana"),
                ("1 2 3 4  A B X Y", "Fogo Água Terra Ar"),
                ("E  RB", "Infusão, 18 de mana"),
                ("Duas runas", "Viram uma reação"),
                ("Sem runa", "Lança a favorita"),
                ("Espaço  LB", "Esquivar"),
            ],
        ),
    ] {
        ui.icon(panel, x, 20., 46., icon);
        ui.label(panel, x + 58., 30., name, 22., c);
        for (i, (key, action)) in lines.iter().enumerate() {
            let y = 82. + i as f32 * 42.;
            ui.label(panel, x, y, *key, 15., c);
            ui.label(panel, x, y + 17., *action, 16., CREAM);
        }
    }
    ui.panel(panel, rect(369., 24., 1., 350.), LINE, 1.);
    ui.panel(panel, rect(28., 388., 694., 1.), LINE, 1.);
    let shared = [
        ("WASD   Alavanca esquerda", "Andar"),
        ("Setas ou mouse   Alavanca direita", "Mirar"),
        ("Q   LB ou direc. cima", "Curar-se. Segure para o aliado"),
        ("C   R3", "Reanimar e segurar interação"),
        ("Tab   Select", "Oficina e Grimório"),
    ];
    for (i, (key, action)) in shared.iter().enumerate() {
        let y = 402. + i as f32 * 26.;
        ui.label(panel, 28., y, *key, 16., MINT);
        ui.label(panel, 390., y, *action, 16., CREAM);
    }
    if *mode != ControlMode::LocalCoop {
        ui.label(panel, 28., 542., "F   L3   Trocar herói", 16., PINK);
        ui.label(
            panel,
            28.,
            570.,
            "Ordens:   Z  Atacar      X  Proteger      V  Infundir      B  Seguir",
            16.,
            PINK,
        );
    }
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
            options.0 = true;
            return;
        }
        2 => {
            run.engaged = false;
            run.restart();
            next.set(PlayState::Exploring);
        }
        3 if progress.tutorial && run.room != VILLAGE => {
            run.engaged = false;
            run.pending = Some(VILLAGE);
            next.set(PlayState::Exploring);
        }
        4 => game.set(GameState::MainMenu),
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
    enemies: Query<&Enemy>,
) {
    let root = ui.frame(DespawnOnExit(PlayState::Defeat), 8);
    ui.veil(root, 0.9);
    ui.center(root, 118., "R U D E U S   &   M I N E", 18., MINT);
    ui.center(root, 160., "A dupla caiu", 56., GOLD);
    let boss = enemies.iter().find(|e| e.boss);
    ui.center(
        root,
        250.,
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
        _ => "Segure C perto do aliado caído para reanimá-lo.",
    };
    ui.center(root, 290., tip, 17., MUTED);
    let count = if progress.tutorial { 3 } else { 2 };
    focus.open(1, count, 0);
    for (i, name) in FALL.into_iter().enumerate().take(count) {
        let row = ui.item(root, rect(450., 354. + i as f32 * 62., 380., 52.), 1, i);
        ui.center(row, 14., name, 18., CREAM);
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
    ui.veil(root, 0.92);
    ui.center(
        root,
        170.,
        "A N T E C Â M A R A   D A   F O R J A",
        18.,
        MINT,
    );
    ui.center(root, 224., "Forja estabilizada", 56., GOLD);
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
    let row = ui.item(root, rect(450., 430., 380., 56.), 1, 0);
    ui.center(row, 16., "Subir para a vila", 19., CREAM);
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
