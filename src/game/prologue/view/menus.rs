//! O que abre e fecha o prólogo: a escolha de dificuldade, os três quadros de
//! abertura, a pausa e a tela do fim.
use super::{Opening, Stage, desk::Desk, widgets::sheet};
use crate::game::{
    GameState,
    campaign::Progress,
    prologue::{
        game::Turn,
        kit::{Kit, Level, SECRETS},
    },
    ui::{CREAM, Focus, GOLD, INK, LINE, MINT, MUTED, NAVY, Nav, Ui, options, rect},
    visuals::art::color,
};
use bevy::prelude::*;

/// Pedido do menu principal para começar do zero, sozinho ou a dois.
#[derive(Resource, Default)]
pub struct Launch(pub Option<bool>);

const LEVELS: [&str; 3] = [
    "Para passear pela história. Menos inimigos, e eles batem fraco.",
    "O jogo como foi pensado.",
    "Mais inimigos, golpes mais fortes e menos aviso.",
];

const SCENES: [(&str, &str); 3] = [
    (
        "ui/cena-cidade.png",
        "A Cidadela-Forja nasceu sobre quatro Veios de cristal: Fogo, Água, Terra e Ar.",
    ),
    (
        "ui/cena-colapso.png",
        "Numa única noite, os quatro se apagaram. Ninguém nas duas guildas soube dizer por quê.",
    ),
    (
        "ui/cena-dupla.png",
        "A Ordem mandou seu melhor artífice. O Conclave, sua melhor tecelã. Nenhum dos dois pediu companhia.",
    ),
];

#[derive(Resource, Default)]
struct Intro {
    /// Tela de dificuldade aberta.
    levels: Option<Entity>,
    coop: bool,
    level: Level,
    /// Quadro da abertura, com o tempo dele.
    scene: Option<(usize, f32, Entity, Entity, Entity)>,
}

#[derive(Resource, Default)]
struct Pause {
    /// O mundo volta no quadro seguinte, para o botão que fechou não virar golpe.
    thaw: bool,
    root: Option<Entity>,
    level: Option<Entity>,
    end: Option<Entity>,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Launch>()
        .init_resource::<Intro>()
        .init_resource::<Pause>()
        .add_systems(
            Update,
            (levels, scenes)
                .chain()
                .run_if(in_state(GameState::MainMenu)),
        )
        .add_systems(
            Update,
            (pause, end)
                .chain()
                .before(super::desk::listen)
                .run_if(resource_exists::<Stage>),
        )
        .add_systems(OnExit(GameState::Prologue), shut);
}

// ---------- antes de começar ----------
fn levels(
    mut ui: Ui,
    nav: Res<Nav>,
    mut focus: ResMut<Focus>,
    mut launch: ResMut<Launch>,
    mut intro: ResMut<Intro>,
    mut progress: ResMut<Progress>,
) {
    const DEPTH: usize = 2;
    if let Some(coop) = launch.0.take() {
        let (top, root) = sheet(&mut ui, 9);
        ui.veil(root, 0.965);
        ui.center(root, 150., "P R Ó L O G O", 17., MINT);
        ui.center(root, 184., "Como vocês querem jogar?", 44., CREAM);
        for (i, level) in Level::ALL.into_iter().enumerate() {
            let y = 282. + i as f32 * 88.;
            let row = ui.item(root, rect(360., y, 560., 74.), DEPTH, i);
            ui.diamond(row, 24., 30., 11., GOLD);
            ui.label(row, 58., 12., level.name(), 21., CREAM);
            ui.label(row, 58., 41., LEVELS[i], 14.5, MUTED);
        }
        ui.center(
            root,
            566.,
            "Dá para mudar durante o jogo, na pausa.",
            15.5,
            MUTED,
        );
        focus.open(DEPTH, 3, 1);
        intro.levels = Some(top);
        intro.coop = coop;
        return;
    }
    let Some(top) = intro.levels else { return };
    if !focus.active(DEPTH) {
        return;
    }
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    if !press && !nav.back {
        return;
    }
    let at = focus.at(DEPTH);
    ui.cmd.entity(top).despawn();
    intro.levels = None;
    focus.close(DEPTH);
    if nav.back {
        return;
    }
    // Só agora o jogo antigo sai de cena. Uma cópia fica em `save/`.
    progress.shelve();
    *progress = default();
    progress.save();
    Kit::erase();
    intro.level = Level::ALL[at];
    focus.close(1);
    intro.scene = Some(open(&mut ui, 0));
}

fn open(ui: &mut Ui, i: usize) -> (usize, f32, Entity, Entity, Entity) {
    let (top, root) = sheet(ui, 10);
    ui.panel(root, rect(-1280., -720., 3840., 2160.), 0x05080f, 1.);
    let picture = ui
        .cmd
        .spawn((
            ChildOf(root),
            rect(0., 0., 1280., 720.),
            ImageNode::new(ui.assets.load(SCENES[i].0)),
        ))
        .id();
    let shade = ui.shade(root, rect(0., 470., 1280., 250.), 0.);
    ui.cmd.entity(shade).insert((
        ImageNode::default(),
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::new(color(0x05080f).with_alpha(0.), percent(0)),
            ColorStop::new(color(0x05080f).with_alpha(0.94), percent(55)),
            ColorStop::new(color(0x05080f).with_alpha(0.98), percent(100)),
        ])),
    ));
    let text = ui.block(root, (190., 588., 900.), SCENES[i].1, 30., CREAM);
    let font = ui.font(40.).with_font_size(25.);
    ui.cmd.entity(text).insert((
        font,
        TextLayout::default().with_justify(Justify::Center),
        TextColor(Color::NONE),
    ));
    ui.hints(root, 1120., 676., &[("Enter", "Seguir")]);
    (i, 0., top, picture, text)
}

fn scenes(
    mut ui: Ui,
    time: Res<Time>,
    nav: Res<Nav>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut intro: ResMut<Intro>,
    mut opening: ResMut<Opening>,
    mut next: ResMut<NextState<GameState>>,
    mut turns: Query<&mut UiTransform>,
    mut inks: Query<&mut TextColor>,
    mut pics: Query<&mut ImageNode>,
) {
    let (coop, level) = (intro.coop, intro.level);
    let Some((i, t, top, picture, text)) = &mut intro.scene else {
        return;
    };
    let fresh = *t == 0.;
    *t += time.delta_secs().min(0.05);
    let k = (*t / 0.6).min(1.);
    if let Ok(mut tr) = turns.get_mut(*picture) {
        tr.scale = Vec2::splat(1.02 + *t * 0.0072);
    }
    if let Ok(mut pic) = pics.get_mut(*picture) {
        pic.color = Color::WHITE.with_alpha(k);
    }
    if let Ok(mut ink) = inks.get_mut(*text) {
        ink.0 = color(CREAM).with_alpha(((*t - 0.4) / 0.5).clamp(0., 1.));
    }
    let click = mouse.just_pressed(MouseButton::Left);
    if fresh || !(nav.ok || nav.back || click || *t > 6.5) {
        return;
    }
    let (n, old) = (*i + 1, *top);
    ui.cmd.entity(old).despawn();
    if n < SCENES.len() && !nav.back {
        intro.scene = Some(open(&mut ui, n));
        return;
    }
    intro.scene = None;
    opening.kit = Some(Kit::arriving(0, level));
    opening.coop = coop;
    next.set(GameState::Prologue);
}

// ---------- pausa ----------
const PAUSE: [&str; 5] = [
    "Continuar",
    "Dificuldade",
    "Opções",
    "Recomeçar a sala",
    "Menu principal",
];

#[allow(clippy::too_many_arguments)]
fn pause(
    mut ui: Ui,
    nav: Res<Nav>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut focus: ResMut<Focus>,
    mut state: ResMut<Pause>,
    mut stage: ResMut<Stage>,
    desk: Res<Desk>,
    mut texts: Query<&mut Text>,
    mut options: ResMut<options::Open>,
    mut next: ResMut<NextState<GameState>>,
) {
    if std::mem::take(&mut state.thaw) {
        stage.halted = false;
    }
    let start = pads.iter().any(|p| p.just_pressed(GamepadButton::Start));
    let Some(root) = state.root else {
        let ask = keys.just_pressed(KeyCode::Escape) || start;
        let g = stage.game();
        // Esc primeiro larga o fantasma da máquina ou fecha a Oficina.
        let busy = desk.open.is_some() || g.ghost.is_some() || g.ended || g.curtain.is_some();
        if !ask || busy {
            return;
        }
        let (top, root) = sheet(&mut ui, 14);
        ui.veil(root, 0.84);
        ui.label(root, 440., 92., "Jogo pausado", 42., CREAM);
        let name = crate::game::prologue::rooms::room(g.room).name;
        ui.label(root, 442., 146., name, 17., MINT);
        for (i, name) in PAUSE.into_iter().enumerate() {
            let y = 194. + i as f32 * 62.;
            let row = ui.item(root, rect(440., y, 400., 52.), 1, i);
            ui.diamond(row, 22., 20., 10., GOLD);
            ui.label(row, 52., 13., name, 19., CREAM);
            if i == 1 {
                let text = format!("‹  {}  ›", g.kit.level.name());
                state.level = Some(ui.label(row, 252., 15., text, 16., GOLD));
            }
        }
        let t = g.kit.seconds as u32;
        let facts = format!(
            "{} min {:02} s        Quedas  {}        Segredos  {} de {}",
            t / 60,
            t % 60,
            g.kit.falls,
            g.kit.secrets.len(),
            SECRETS.len()
        );
        ui.label(root, 442., 524., facts, 15.5, MUTED);
        let help = "Segure Q durante o jogo para ver os comandos.";
        ui.label(root, 442., 552., help, 15.5, MUTED);
        drop(g);
        state.root = Some(top);
        focus.open(1, PAUSE.len(), 0);
        stage.halted = true;
        return;
    };
    if !focus.active(1) {
        return;
    }
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    let at = focus.at(1);
    let side = i32::from(nav.right) - i32::from(nav.left);
    if at == 1 && (press || side != 0) {
        let mut g = stage.game();
        let now = Level::ALL.iter().position(|l| *l == g.kit.level);
        let by = if side == 0 { 1 } else { side };
        let i = (now.unwrap_or(1) as i32 + by).rem_euclid(3) as usize;
        g.set_level(Level::ALL[i]);
        if let Some(mut text) = state.level.and_then(|e| texts.get_mut(e).ok()) {
            text.0 = format!("‹  {}  ›", Level::ALL[i].name());
        }
        return;
    }
    let choice = if nav.back || start {
        0
    } else if press {
        at
    } else {
        return;
    };
    match choice {
        2 => {
            options.0 = true;
            return;
        }
        3 => stage.game().draw(Turn::Restart, 0.35),
        4 => next.set(GameState::MainMenu),
        _ => {}
    }
    focus.close(1);
    ui.cmd.entity(root).despawn();
    state.root = None;
    state.thaw = true;
}

// ---------- fim ----------
#[allow(clippy::too_many_arguments)]
fn end(
    mut ui: Ui,
    nav: Res<Nav>,
    mut focus: ResMut<Focus>,
    mut state: ResMut<Pause>,
    mut stage: ResMut<Stage>,
    mut progress: ResMut<Progress>,
    mut next: ResMut<NextState<GameState>>,
) {
    if let Some(top) = state.end {
        let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
        if !press || !focus.active(1) {
            return;
        }
        let village = focus.at(1) == 0;
        focus.close(1);
        ui.cmd.entity(top).despawn();
        state.end = None;
        next.set(if village {
            GameState::Playing
        } else {
            GameState::MainMenu
        });
        return;
    }
    if !stage.game().ended {
        return;
    }
    stage.halted = true;
    let g = stage.game();
    let kit = &g.kit;
    // A sala 4 da campanha é o fim do prólogo: a vila abre a partir daqui.
    progress.complete(4);
    progress.seconds += kit.seconds as u32;
    progress.save();
    Kit::erase();
    let (top, root) = sheet(&mut ui, 40);
    ui.panel(root, rect(-1280., -720., 3840., 2160.), INK, 1.);
    let picture = ui.assets.load("ui/cena-dupla.png");
    ui.cmd.spawn((
        ChildOf(root),
        rect(0., 0., 1280., 720.),
        ImageNode {
            color: Color::WHITE.with_alpha(0.2),
            ..ImageNode::new(picture)
        },
    ));
    ui.center(root, 96., "F I M   D O   P R Ó L O G O", 17., MINT);
    ui.center(root, 130., "A caminho da vila", 54., GOLD);
    let panel = ui.plate(root, rect(400., 228., 480., 214.), NAVY, LINE);
    let t = kit.seconds as u32;
    let later = if kit.seen.is_empty() {
        "Há dois lugares que vocês não viram".into()
    } else {
        kit.seen.iter().cloned().collect::<Vec<_>>().join(", ")
    };
    let facts = [
        ("Tempo", format!("{} min {:02} s", t / 60, t % 60)),
        ("Quedas", kit.falls.to_string()),
        (
            "Segredos",
            format!("{} de {}", kit.secrets.len(), SECRETS.len()),
        ),
        ("Dificuldade", kit.level.name().into()),
        ("Para voltar um dia", later),
    ];
    for (i, (name, value)) in facts.into_iter().enumerate() {
        let y = 18. + i as f32 * 37.;
        ui.label(panel, 24., y, name, 16., MUTED);
        ui.block(panel, (212., y, 250.), value, 16., CREAM);
    }
    drop(g);
    focus.open(1, 2, 0);
    for (i, name) in ["Subir para a vila", "Menu principal"]
        .into_iter()
        .enumerate()
    {
        let node = rect(450., 474. + i as f32 * 64., 380., 54.);
        let row = ui.item(root, node, 1, i);
        ui.center(row, 14., name, 19., CREAM);
    }
    state.end = Some(top);
}

fn shut(mut commands: Commands, mut state: ResMut<Pause>, mut focus: ResMut<Focus>) {
    for e in [state.root.take(), state.end.take()].into_iter().flatten() {
        commands.entity(e).despawn();
    }
    focus.close(1);
}
