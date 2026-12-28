//! O que abre e fecha o prólogo: a escolha de dificuldade, os três quadros de
//! abertura, a pausa e a tela do fim. Também as dicas de teclas de todos os menus.
use super::{
    Opening, Stage,
    desk::Desk,
    hands::{Gear, Grip, Hands},
    seats::{self, Table, Then},
    touch::{Fingers, Spot},
    widgets::{Brush, Deed, Key, Knob, Seat, cap, keys, knob, row, sheet, wide, word},
};
use crate::game::{
    GameState,
    campaign::Progress,
    prologue::{
        game::Turn,
        kit::{Kit, Level, SECRETS},
    },
    rules::{MINE, RUDEUS},
    ui::{
        CREAM, Cover, Focus, GOLD, INK, LINE, MINT, MUTED, NAVY, Nav, RED, Tap, Ui, options, rect,
    },
    visuals::art::color,
};
use bevy::{picking::events::PointerClick, prelude::*, ui::UiSystems};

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
    /// O fim apareceu para quem só tem o dedo, que ainda não joga na vila.
    bare: bool,
    /// O quadro do controle desligado: a placa, o que houve e o que fazer.
    alarm: Option<[Entity; 3]>,
    /// Um controle caiu e a pausa ainda não abriu por isso.
    owed: bool,
    /// Sozinho, o controle que caiu, e o que se usava até o quadro passado.
    fallen: Option<Entity>,
    last: Grip,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Launch>()
        .init_resource::<Intro>()
        .init_resource::<Pause>()
        .add_systems(
            Update,
            (levels, scenes)
                .chain()
                .after(seats::work)
                .run_if(in_state(GameState::MainMenu)),
        )
        .add_systems(
            Update,
            (watch, pause, end)
                .chain()
                .before(super::desk::listen)
                // Quem é quem lê os botões depois: o que a fecha não mexe na pausa.
                .before(seats::work)
                .run_if(resource_exists::<Stage>),
        )
        .add_systems(Update, alarm.after(pause).run_if(resource_exists::<Stage>))
        // Depois do Update, para não mexer numa fileira que alguém acabou de apagar.
        .add_systems(PostUpdate, retip.before(UiSystems::Prepare))
        .add_systems(OnExit(GameState::Prologue), shut.before(super::end));
    seats::plugin(app);
}

// ---------- dicas de teclas ----------
/// Um comando de menu. Cada aparelho chama de um jeito.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Choose,
    Turn,
    Ok,
    Back,
    /// Ver os comandos durante o jogo.
    See,
}

impl Act {
    pub fn keys(self, gear: Gear) -> Vec<Key> {
        let typed = |list: &[&'static str]| list.iter().copied().map(Key::Cap).collect();
        let pad = |b| knob(b, gear == Gear::Sony);
        match self {
            // No toque se escolhe tocando, e o que sobra vira botão.
            _ if gear.touch() => vec![],
            Self::See => keys(Deed::See, &Seat { gear, ..default() }),
            Self::Choose if gear.pad() => [pad(Knob::Up), pad(Knob::Down)].concat(),
            Self::Turn if gear.pad() => pad(Knob::Side),
            Self::Ok if gear.pad() => pad(Knob::A),
            Self::Back if gear.pad() => pad(Knob::B),
            Self::Choose => typed(&["W", "S"]),
            Self::Turn => typed(&["A", "D"]),
            Self::Ok => typed(&["Enter"]),
            Self::Back => typed(&["Esc"]),
        }
    }
}

/// Fileira de dicas que acompanha o aparelho em uso, ou o de um dos heróis.
#[derive(Component)]
pub struct Tips {
    list: Vec<(Act, &'static str)>,
    who: Option<usize>,
    shown: Option<Gear>,
}

pub fn tips(ui: &mut Ui, parent: Entity, node: Node, list: &[(Act, &'static str)]) -> Entity {
    tips_of(ui, parent, node, None, list)
}

fn tips_of(
    ui: &mut Ui,
    parent: Entity,
    node: Node,
    who: Option<usize>,
    list: &[(Act, &'static str)],
) -> Entity {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(28),
        flex_shrink: 0.,
        ..node
    };
    let tips = Tips {
        list: list.to_vec(),
        who,
        shown: None,
    };
    ui.cmd
        .spawn((ChildOf(parent), node, tips, Pickable::IGNORE))
        .id()
}

/// No toque, a dica de voltar é o próprio botão. As de escolher não fazem falta: basta
/// tocar no item.
fn press(ui: &mut Ui, parent: Entity, act: Act, text: &str) {
    let node = Node {
        height: px(48),
        padding: UiRect::horizontal(px(22)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let e = ui.plate(parent, node, NAVY, LINE);
    ui.cmd
        .entity(e)
        .observe(move |mut e: On<PointerClick>, mut tap: ResMut<Tap>| {
            e.propagate(false);
            match act {
                Act::Back => tap.back = true,
                _ => tap.ok = true,
            }
        });
    let text = word(ui, e, text, 18., CREAM, false);
    ui.cmd.entity(text).insert(Pickable::IGNORE);
}

/// Uma dica: as teclas e o que elas fazem.
pub fn tip(ui: &mut Ui, parent: Entity, caps: Vec<Key>, text: &str) {
    let e = row(ui, parent, 8.);
    let hold = row(ui, e, 3.);
    for key in caps {
        cap(ui, hold, key, 22.);
    }
    word(ui, e, text, 16., MUTED, false);
}

fn retip(mut ui: Ui, hands: Res<Hands>, mut rows: Query<(Entity, &mut Tips)>) {
    for (e, mut tips) in &mut rows {
        let gear = tips.who.map_or(hands.menu(), |i| hands.gear(i));
        if tips.shown == Some(gear) {
            continue;
        }
        tips.shown = Some(gear);
        ui.cmd.entity(e).despawn_related::<Children>();
        for (act, text) in &tips.list {
            match act {
                Act::Back if gear.touch() => press(&mut ui, e, *act, text),
                _ if gear.touch() => {}
                _ => tip(&mut ui, e, act.keys(gear), text),
            }
        }
    }
}

/// Lugar de uma fileira de dicas no meio da tela.
fn middle(y: f32) -> Node {
    Node {
        justify_content: JustifyContent::Center,
        ..rect(0., y, 1280., 26.)
    }
}

// ---------- antes de começar ----------
fn levels(
    mut ui: Ui,
    nav: Res<Nav>,
    mut focus: ResMut<Focus>,
    mut launch: ResMut<Launch>,
    mut intro: ResMut<Intro>,
    mut progress: ResMut<Progress>,
    mut table: ResMut<Table>,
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
        let list = [
            (Act::Choose, "Selecionar"),
            (Act::Ok, "Confirmar"),
            (Act::Back, "Voltar"),
        ];
        tips(&mut ui, root, middle(628.), &list);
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
        // A dois, o passo anterior é quem é quem.
        if intro.coop {
            table.ask = Some(Then::Levels);
        }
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
    let (top, root) = wide(ui, 10);
    let all = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        overflow: Overflow::clip(),
        ..default()
    };
    let stage = ui.panel(root, all, 0x05080f, 1.);
    // O dedo em qualquer lugar segue. O mouse já é lido em `scenes`.
    ui.cmd
        .entity(stage)
        .observe(|e: On<PointerClick>, mut tap: ResMut<Tap>| {
            tap.ok |= e.pointer.id.is_touch();
        });
    let picture = ui
        .cmd
        .spawn((
            ChildOf(stage),
            Cover,
            rect(0., 0., 1280., 720.),
            ImageNode::new(ui.assets.load(SCENES[i].0)),
            Pickable::IGNORE,
        ))
        .id();
    let low = |bottom: f32, height: Val| Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        bottom: px(bottom),
        height,
        justify_content: JustifyContent::Center,
        ..default()
    };
    let shade = ui.shade(root, low(0., px(250)), 0.);
    ui.cmd.entity(shade).insert((
        ImageNode::default(),
        BackgroundGradient::from(LinearGradient::to_bottom(vec![
            ColorStop::new(color(0x05080f).with_alpha(0.), percent(0)),
            ColorStop::new(color(0x05080f).with_alpha(0.94), percent(55)),
            ColorStop::new(color(0x05080f).with_alpha(0.98), percent(100)),
        ])),
        Pickable::IGNORE,
    ));
    let line = ui
        .cmd
        .spawn((ChildOf(root), low(0., px(132)), Pickable::IGNORE))
        .id();
    let text = ui.block(line, (0., 0., 900.), SCENES[i].1, 30., CREAM);
    let font = ui.font(40.).with_font_size(25.);
    ui.cmd.entity(text).insert((
        font,
        Node {
            width: px(900),
            ..default()
        },
        TextLayout::default().with_justify(Justify::Center),
        TextColor(Color::NONE),
        Pickable::IGNORE,
    ));
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(22),
        right: px(48),
        ..default()
    };
    let list = [(Act::Ok, "Seguir"), (Act::Back, "Pular tudo")];
    tips(ui, root, node, &list);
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
#[derive(Clone, Copy, PartialEq)]
enum Pick {
    Go,
    Seats,
    Level,
    Options,
    Restart,
    Quit,
}

const PAUSE: [(Pick, &str); 6] = [
    (Pick::Go, "Continuar"),
    (Pick::Seats, "Quem é quem"),
    (Pick::Level, "Dificuldade"),
    (Pick::Options, "Opções"),
    (Pick::Restart, "Recomeçar a sala"),
    (Pick::Quit, "Menu principal"),
];

/// Sozinho não há aparelhos para dividir.
fn picks(coop: bool) -> Vec<(Pick, &'static str)> {
    let fits = |p: &(Pick, &str)| coop || p.0 != Pick::Seats;
    PAUSE.into_iter().filter(fits).collect()
}

/// Controle que cai pede a pausa. Se ela não pode abrir na hora, o pedido espera, a
/// não ser que ele volte antes.
fn watch(hands: Res<Hands>, pads: Query<(), With<Gamepad>>, mut state: ResMut<Pause>) {
    let before = std::mem::replace(&mut state.last, hands.last);
    if hands.pair.is_none()
        && hands.fell
        && let Grip::Pad(e) = before
    {
        state.fallen = Some(e);
    }
    // Religou, ou pegou outro.
    if state.fallen.is_some_and(|e| pads.contains(e)) || matches!(hands.last, Grip::Pad(_)) {
        state.fallen = None;
    }
    // Com a pausa já aberta o aviso aparece nela, e não fica nada a dever.
    state.owed |= hands.fell && state.root.is_none();
    state.owed &= hands.lost.is_some() || state.fallen.is_some();
}

#[allow(clippy::too_many_arguments)]
fn pause(
    mut ui: Ui,
    nav: Res<Nav>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    fingers: Res<Fingers>,
    mut focus: ResMut<Focus>,
    mut state: ResMut<Pause>,
    mut stage: ResMut<Stage>,
    desk: Res<Desk>,
    mut texts: Query<&mut Text>,
    mut options: ResMut<options::Open>,
    mut table: ResMut<Table>,
    hands: Res<Hands>,
    mut next: ResMut<NextState<GameState>>,
) {
    if std::mem::take(&mut state.thaw) {
        stage.halted = false;
    }
    let start = pads.iter().any(|p| p.just_pressed(GamepadButton::Start));
    let Some(root) = state.root else {
        let ask =
            keys.just_pressed(KeyCode::Escape) || start || fingers.tap(Spot::Pause) || state.owed;
        let mut g = stage.game();
        // Esc primeiro larga o fantasma da máquina ou fecha a Oficina. Start e controle
        // que cai largam o fantasma e pausam.
        let held = g.ghost.is_some() && hands.grip(g.lead()) == Grip::Keys;
        let ghost = held && !state.owed && !start;
        let busy = desk.open.is_some() || ghost || g.ended || g.curtain.is_some();
        if !ask || busy {
            return;
        }
        g.ghost = None;
        let (top, root) = sheet(&mut ui, 14);
        ui.veil(root, 0.84);
        ui.label(root, 440., 92., "Jogo pausado", 42., CREAM);
        let name = crate::game::prologue::rooms::name(g.room);
        ui.label(root, 442., 146., name, 17., MINT);
        let list = picks(g.coop);
        let pitch = if g.coop { 56. } else { 62. };
        for (i, (pick, name)) in list.iter().enumerate() {
            let node = rect(440., 194. + i as f32 * pitch, 400., pitch - 10.);
            let row = ui.item(root, node, 1, i);
            let y = pitch / 2. - 18.;
            ui.diamond(row, 22., y + 7., 10., GOLD);
            ui.label(row, 52., y, *name, 19., CREAM);
            if *pick == Pick::Level {
                let text = format!("‹  {}  ›", g.kit.level.name());
                state.level = Some(ui.label(row, 252., y + 2., text, 16., GOLD));
            }
        }
        let count = list.len();
        let y = 214. + count as f32 * pitch;
        let t = g.kit.seconds as u32;
        let facts = format!(
            "{} min {:02} s        Quedas  {}        Segredos  {} de {}",
            t / 60,
            t % 60,
            g.kit.falls,
            g.kit.secrets.len(),
            SECRETS.len()
        );
        ui.label(root, 442., y, facts, 15.5, MUTED);
        help(&mut ui, root, y + 30., g.coop, hands.menu().touch());
        let list = [
            (Act::Choose, "Selecionar"),
            (Act::Ok, "Confirmar"),
            (Act::Back, "Voltar ao jogo"),
        ];
        tips(&mut ui, root, rect(442., 650., 600., 26.), &list);
        focus.open(1, count, 0);
        drop(g);
        state.alarm = Some(alert(&mut ui, root));
        state.root = Some(top);
        state.owed = false;
        stage.halted = true;
        return;
    };
    if !focus.active(1) {
        return;
    }
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    let list = picks(stage.game().coop);
    let at = list[focus.at(1).min(list.len() - 1)].0;
    let side = if nav.again {
        0
    } else {
        i32::from(nav.right) - i32::from(nav.left)
    };
    if at == Pick::Level && (press || side != 0) {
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
        Pick::Go
    } else if press {
        at
    } else {
        return;
    };
    match choice {
        Pick::Options => {
            options.0 = true;
            return;
        }
        Pick::Seats => {
            table.ask = Some(Then::Pause);
            return;
        }
        Pick::Restart => stage.game().draw(Turn::Restart, 0.35),
        Pick::Quit => next.set(GameState::MainMenu),
        Pick::Go | Pick::Level => {}
    }
    focus.close(1);
    ui.cmd.entity(root).despawn();
    (state.root, state.alarm, state.fallen) = (None, None, None);
    state.thaw = true;
}

/// Como ver os comandos durante o jogo. A dois, cada um com a própria tecla.
fn help(ui: &mut Ui, root: Entity, y: f32, coop: bool, touch: bool) {
    if touch {
        let text = "Toque no seu retrato para ver os nomes e os números.";
        ui.label(root, 442., y, text, 16., MUTED);
        return;
    }
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(if coop { 14. } else { 8. }),
        ..rect(442., y, 600., 26.)
    };
    let line = ui.cmd.spawn((ChildOf(root), node)).id();
    if coop {
        word(ui, line, "Para ver os comandos, segure", 16., MUTED, false);
        for (who, name) in [(RUDEUS, "Rudeus"), (MINE, "Mine")] {
            tips_of(ui, line, default(), Some(who), &[(Act::See, name)]);
        }
    } else {
        word(ui, line, "Segure", 16., MUTED, false);
        let list = [(Act::See, "durante o jogo para ver os comandos.")];
        tips(ui, line, default(), &list);
    }
}

/// O quadro que avisa do controle desligado. Nasce escondido.
fn alert(ui: &mut Ui, root: Entity) -> [Entity; 3] {
    let plate = ui.plate(root, rect(300., 16., 680., 62.), 0x2a1722, RED);
    ui.cmd.entity(plate).insert(Visibility::Hidden);
    let icon = seats::gadget(ui, plate, Gear::Xbox, RED);
    ui.cmd.entity(icon).insert(rect(16., 8., 44., 44.));
    let head = ui.label(plate, 76., 9., "", 17., CREAM);
    let body = ui.label(plate, 76., 33., "", 15., MUTED);
    [plate, head, body]
}

fn alarm(state: Res<Pause>, hands: Res<Hands>, mut brush: Brush) {
    let Some([plate, head, body]) = state.alarm else {
        return;
    };
    let lost = match hands.lost {
        Some(RUDEUS) => Some("O controle do Rudeus desligou."),
        Some(_) => Some("O controle da Mine desligou."),
        None => state.fallen.map(|_| "O controle desligou."),
    };
    brush.show(plate, lost.is_some());
    let Some(lost) = lost else { return };
    brush.text(head, lost);
    brush.text(
        body,
        if hands.lost.is_some() {
            "Ligue de novo, aperte um botão em outro controle ou abra Quem é quem."
        } else {
            "Ligue de novo ou siga com outro aparelho."
        },
    );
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
    (hands, pads): (Res<Hands>, Query<Entity, With<Gamepad>>),
    mut next: ResMut<NextState<GameState>>,
) {
    if let Some(top) = state.end {
        let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
        if !press || !focus.active(1) {
            return;
        }
        let village = focus.at(1) == 0 && !state.bare;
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
    ui.cmd.entity(top).insert(BackgroundColor(color(INK)));
    let picture = ui.assets.load("ui/cena-dupla.png");
    ui.cmd.spawn((
        ChildOf(top),
        Cover,
        ZIndex(-1),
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
    state.bare = hands.bare(pads.iter());
    let ways: &[&str] = if state.bare {
        ui.center(
            root,
            556.,
            "A vila ainda precisa de um controle. O progresso está guardado.",
            17.,
            MUTED,
        );
        &["Menu principal"]
    } else {
        &["Subir para a vila", "Menu principal"]
    };
    focus.open(1, ways.len(), 0);
    for (i, name) in ways.iter().enumerate() {
        let node = rect(450., 474. + i as f32 * 64., 380., 54.);
        let row = ui.item(root, node, 1, i);
        ui.center(row, 14., *name, 19., CREAM);
    }
    let list = [(Act::Choose, "Selecionar"), (Act::Ok, "Confirmar")];
    tips(&mut ui, root, middle(632.), &list);
    state.end = Some(top);
}

fn shut(
    mut commands: Commands,
    mut state: ResMut<Pause>,
    mut focus: ResMut<Focus>,
    mut table: ResMut<Table>,
    hands: Res<Hands>,
) {
    for e in [state.root, state.end].into_iter().flatten() {
        commands.entity(e).despawn();
    }
    *state = default();
    focus.close(1);
    // A próxima partida já abre com a dupla que terminou esta.
    table.past = hands.pair.or(table.past);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn a_fallen_pad_asks_for_the_pause_until_it_is_solved() {
        let mut w = World::new();
        w.init_resource::<Hands>();
        w.init_resource::<Pause>();
        let pad = w.spawn(Gamepad::default()).id();
        w.resource_mut::<Hands>().last = Grip::Pad(pad);
        w.run_system_once(watch).unwrap();
        assert!(!w.resource::<Pause>().owed);
        // Caiu durante uma cortina: o pedido espera.
        w.entity_mut(pad).remove::<Gamepad>();
        let mut hands = w.resource_mut::<Hands>();
        (hands.last, hands.fell) = (Grip::Keys, true);
        w.run_system_once(watch).unwrap();
        w.resource_mut::<Hands>().fell = false;
        w.run_system_once(watch).unwrap();
        assert!(w.resource::<Pause>().owed);
        assert_eq!(w.resource::<Pause>().fallen, Some(pad));
        // Voltou antes de ela abrir: não precisa mais.
        w.entity_mut(pad).insert(Gamepad::default());
        w.run_system_once(watch).unwrap();
        assert!(!w.resource::<Pause>().owed);
        assert_eq!(w.resource::<Pause>().fallen, None);
    }

    #[test]
    fn together_the_pause_waits_while_someone_is_off() {
        let mut w = World::new();
        w.init_resource::<Hands>();
        w.init_resource::<Pause>();
        let mut hands = w.resource_mut::<Hands>();
        hands.pair = Some([Grip::Keys, Grip::VACANT]);
        (hands.fell, hands.lost) = (true, Some(MINE));
        w.run_system_once(watch).unwrap();
        w.resource_mut::<Hands>().fell = false;
        w.run_system_once(watch).unwrap();
        assert!(w.resource::<Pause>().owed);
        w.resource_mut::<Hands>().lost = None;
        w.run_system_once(watch).unwrap();
        assert!(!w.resource::<Pause>().owed);
    }

    #[test]
    fn who_is_who_only_shows_up_together() {
        assert_eq!(picks(true).len(), 6);
        assert!(picks(false).iter().all(|p| p.0 != Pick::Seats));
    }

    #[test]
    fn every_menu_command_has_a_key_on_every_device() {
        for gear in [Gear::Keys, Gear::Xbox, Gear::Sony] {
            for act in [Act::Choose, Act::Turn, Act::Ok, Act::Back, Act::See] {
                assert!(!act.keys(gear).is_empty(), "{act:?} em {gear:?}");
            }
        }
        // No toque não há tecla: voltar é um botão, e o resto é tocar no item.
        assert!(Act::Back.keys(Gear::Touch).is_empty());
        assert_eq!(Act::Ok.keys(Gear::Sony), vec![Key::Sign("ps_xis")]);
    }
}
