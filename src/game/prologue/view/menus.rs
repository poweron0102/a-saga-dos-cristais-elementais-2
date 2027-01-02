//! O que abre e fecha o prólogo: a escolha de dificuldade, os três quadros de
//! abertura, a pausa e a tela do fim. Também as dicas de teclas de todos os menus.
use super::{
    Opening, Stage,
    desk::Desk,
    hands::{Gear, Grip, Hands},
    hud::NAMES,
    seats::{self, Table, Then},
    touch::{Fingers, Spot},
    widgets::{Brush, Deed, Key, Knob, Seat, cap, keys, knob, row, sheet, wide, word},
};
use crate::game::{
    GameState,
    campaign::Progress,
    lang::{Spoken, t},
    prologue::{
        city,
        game::{Game, Turn},
        kit::{Kit, LATER, Level, SECRETS, Step},
        rooms::Map,
    },
    rules::{Feat, MINE, RUDEUS},
    ui::{
        CREAM, Cover, Focus, GOLD, INK, LINE, MINT, MUTED, NAVY, Nav, RED, Tap, Ui, guide, options,
        rect, stopwatch,
    },
    visuals::art::color,
    voice::{self, Booth},
};
use bevy::{picking::events::PointerClick, prelude::*, ui::UiSystems};

/// Pedido do menu principal para começar do zero, sozinho ou a dois.
#[derive(Resource, Default)]
pub struct Launch(pub Option<bool>);

/// Os quadros da abertura: a imagem e o que se lê embaixo dela, na tabela de textos.
const SCENES: [(&str, &str); 4] = [
    ("ui/cena-cidade.png", "abertura.1"),
    ("ui/cena-brilho.png", "abertura.2"),
    ("ui/cena-catastrofe.png", "abertura.3"),
    ("ui/cena-portao.png", "abertura.4"),
];
/// Quanto cada quadro fica, para quem lê devagar. Quem já leu segue antes.
fn reading(text: &str) -> f32 {
    3. + text.chars().count() as f32 * 0.062
}

/// O narrador espera a imagem aparecer.
const VOICE_AT: f32 = 0.6;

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
pub struct Pause {
    /// O mundo volta no quadro seguinte, para o botão que fechou não virar golpe.
    thaw: bool,
    root: Option<Entity>,
    level: Option<Entity>,
    end: Option<Entity>,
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
    /// Andar numa grade, para os quatro lados.
    Roam,
    Turn,
    Ok,
    Back,
    /// Mudar de aba.
    Page,
    /// Para os lados e para cima e baixo só com as setas, que as letras fazem outra coisa.
    Aside,
    Along,
    /// Ver os botões e os números durante o jogo.
    See,
}

impl Act {
    pub fn keys(self, gear: Gear) -> Vec<Key> {
        let typed = |list: &[&'static str]| list.iter().copied().map(Key::Cap).collect();
        let pad = |b| knob(b, gear);
        match self {
            // No toque se escolhe tocando, e o que sobra vira botão.
            _ if gear.touch() => vec![],
            Self::See => keys(Deed::See, &Seat { gear, ..default() }),
            Self::Choose | Self::Along if gear.pad() => pad(Knob::Tall),
            Self::Roam if gear.pad() => pad(Knob::LeftStick),
            Self::Turn | Self::Aside if gear.pad() => pad(Knob::Side),
            Self::Ok if gear.pad() => pad(Knob::Ok),
            Self::Back if gear.pad() => pad(Knob::Back),
            Self::Page if gear.pad() => [Knob::Lb, Knob::Rb].map(pad).concat(),
            Self::Choose => typed(&["W", "S"]),
            Self::Roam => typed(&["W", "A", "S", "D"]),
            Self::Turn => typed(&["A", "D"]),
            Self::Aside => typed(&["←", "→"]),
            Self::Along => typed(&["↑", "↓"]),
            Self::Ok => typed(&["Enter"]),
            Self::Back => typed(&["Esc"]),
            Self::Page => typed(&["Tab"]),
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
        // Fica no lugar do menu, com o vale e a dupla ainda à vista.
        let (top, root) = sheet(&mut ui, 9);
        ui.page(root);
        ui.heading(root, (80., 84.), t!("prologo.nome"), t!("nivel.titulo"));
        for (i, level) in Level::ALL.into_iter().enumerate() {
            let y = 196. + i as f32 * 112.;
            let row = ui.card(root, rect(76., y, 500., 98.), DEPTH, i);
            ui.label(row, 28., 14., level.name(), 25., CREAM);
            ui.block(row, (28., 47., 448.), level.about(), 15.5, MUTED);
            // Uma gema para o leve, três para o difícil.
            for k in 0..=i {
                let node = rect(454. - k as f32 * 21., 20., 17., 23.);
                let gem = ui.art(row, node, "gema");
                let image = ImageNode {
                    color: color([MINT, GOLD, RED][i]),
                    ..ImageNode::new(ui.assets.load("ui/menu/gema.png"))
                };
                ui.cmd.entity(gem).insert(image);
            }
        }
        ui.label(root, 90., 548., t!("nivel.nota"), 15.5, MUTED);
        let list = [
            (Act::Choose, t!("rodape.selecionar")),
            (Act::Ok, t!("rodape.confirmar")),
            (Act::Back, t!("rodape.voltar")),
        ];
        tips(&mut ui, root, rect(90., 664., 600., 26.), &list);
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
    Kit::shelve();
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
    let text = ui.block(line, (0., 0., 900.), t!(SCENES[i].1), 30., CREAM);
    let font = ui.font(40.).with_font_size(25.);
    ui.cmd.entity(text).insert((
        font,
        Node {
            width: px(1040),
            max_width: percent(94),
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
    let list = [
        (Act::Ok, t!("abertura.seguir")),
        (Act::Back, t!("abertura.pular")),
    ];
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
    mut booth: Booth,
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
    let name = |i: usize| format!("abertura-{}", i + 1);
    let voice = voice::take(&name(*i)).filter(|_| booth.on());
    if fresh {
        booth.prepare(
            [name(*i), name(*i + 1)]
                .iter()
                .map(String::as_str)
                .take(SCENES.len() - *i),
        );
    } else if voice.is_some() && *t > VOICE_AT {
        booth.say(*i as u32, &name(*i));
    }
    let read = *t > voice.map_or(reading(t!(SCENES[*i].1)), |v| VOICE_AT + v.seconds() + 1.1);
    if fresh || !(nav.ok || nav.back || click || read) {
        return;
    }
    let (n, old) = (*i + 1, *top);
    booth.hush();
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
    Controls,
    Options,
    Restart,
    Quit,
}

/// As linhas da pausa, com o nome na tabela de textos.
const PAUSE: [(Pick, &str); 7] = [
    (Pick::Go, "pausa.continuar"),
    (Pick::Seats, "quem.titulo"),
    (Pick::Level, "pausa.dificuldade"),
    (Pick::Controls, "menu.controles"),
    (Pick::Options, "opcoes.titulo"),
    (Pick::Restart, "pausa.recomecar"),
    (Pick::Quit, "pausa.menu"),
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
pub fn pause(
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
    (mut options, mut guide): (ResMut<options::Open>, ResMut<guide::Open>),
    mut table: ResMut<Table>,
    hands: Res<Hands>,
    spoken: Res<Spoken>,
    mut next: ResMut<NextState<GameState>>,
) {
    if std::mem::take(&mut state.thaw) {
        stage.halted = false;
    }
    if spoken.is_changed()
        && let Some(old) = state.root
    {
        // A língua mudou nas opções, que ficam por cima: escreve tudo de novo.
        ui.cmd.entity(old).despawn();
        board(&mut ui, &stage.game(), hands.menu().touch(), &mut state);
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
        let open = desk.open.is_some() || g.yard.open.is_some();
        let busy = open || ghost || g.ended || g.curtain.is_some();
        if !ask || busy {
            return;
        }
        g.ghost = None;
        board(&mut ui, &g, hands.menu().touch(), &mut state);
        focus.open(1, picks(g.coop).len(), 0);
        drop(g);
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
        Pick::Controls => {
            let coop = stage.game().coop;
            guide.0 = Some(guide::Book::Prologue { coop });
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

/// Escreve a pausa inteira. O jogo parado continua à vista, à direita.
fn board(ui: &mut Ui, g: &Game, touch: bool, state: &mut Pause) {
    let (top, root) = sheet(ui, 14);
    ui.veil(root, 0.42);
    ui.page(root);
    let name = crate::game::prologue::rooms::name(g.room);
    ui.heading(root, (80., 60.), name, t!("pausa.titulo"));
    let list = picks(g.coop);
    let pitch = if g.coop { 48. } else { 53. };
    for (i, (pick, name)) in list.iter().enumerate() {
        let node = rect(72., 158. + i as f32 * pitch, 500., pitch - 5.);
        let row = ui.ribbon(root, node, 1, i);
        let y = pitch / 2. - 16.;
        ui.label(row, 46., y, t!(name), 21., CREAM);
        if *pick == Pick::Level {
            let text = format!("‹  {}  ›", g.kit.level.name());
            state.level = Some(ui.label(row, 262., y + 3., text, 17., GOLD));
        }
    }
    let plate = ui.slab(root, rect(80., 516., 470., 82.), "placa");
    // Na cidade não há baú de segredo: o que conta são as missões.
    let last = if g.map() == Map::City {
        (t!("fim.missoes"), missions(&g.kit))
    } else {
        let (n, total) = (g.kit.secrets.len(), SECRETS.len());
        (
            t!("fim.segredos"),
            t!("fim.segredos_de", n = n, total = total),
        )
    };
    let facts = [
        (t!("fim.tempo"), stopwatch(g.kit.seconds as u32)),
        (t!("fim.quedas"), g.kit.falls.to_string()),
        last,
    ];
    for (i, (name, value)) in facts.into_iter().enumerate() {
        let x = [30., 212., 324.][i];
        ui.label(plate, x, 17., name, 14.5, MUTED);
        ui.label(plate, x, 38., value, 20., GOLD);
    }
    help(ui, root, 614., g.coop, touch);
    let list = [
        (Act::Choose, t!("rodape.selecionar")),
        (Act::Ok, t!("rodape.confirmar")),
        (Act::Back, t!("pausa.voltar")),
    ];
    tips(ui, root, rect(90., 664., 600., 26.), &list);
    state.alarm = Some(alert(ui, root));
    state.root = Some(top);
}

/// Como ver os botões e os números durante o jogo. A dois, cada um com a própria tecla.
fn help(ui: &mut Ui, root: Entity, y: f32, coop: bool, touch: bool) {
    if touch {
        ui.label(root, 90., y, t!("pausa.retrato"), 16., MUTED);
        return;
    }
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(if coop { 14. } else { 8. }),
        ..rect(90., y, 600., 26.)
    };
    let line = ui.cmd.spawn((ChildOf(root), node)).id();
    if coop {
        word(ui, line, t!("pausa.segurem"), 16., MUTED, false);
        for who in [RUDEUS, MINE] {
            let list = [(Act::See, t!(NAMES[who]))];
            tips_of(ui, line, default(), Some(who), &list);
        }
    } else {
        word(ui, line, t!("pausa.segure"), 16., MUTED, false);
        let list = [(Act::See, t!("pausa.segure_fim"))];
        tips(ui, line, default(), &list);
    }
}

/// O quadro que avisa do controle desligado. Nasce escondido.
fn alert(ui: &mut Ui, root: Entity) -> [Entity; 3] {
    let plate = ui.plate(root, rect(300., 16., 680., 62.), 0x2a1722, RED);
    ui.cmd.entity(plate).insert(Visibility::Hidden);
    seats::gadget(ui, plate, rect(12., 6., 72., 48.), Gear::Xbox);
    let head = ui.label(plate, 98., 9., "", 17., CREAM);
    let body = ui.label(plate, 98., 33., "", 15., MUTED);
    [plate, head, body]
}

fn alarm(state: Res<Pause>, hands: Res<Hands>, mut brush: Brush) {
    let Some([plate, head, body]) = state.alarm else {
        return;
    };
    let lost = match hands.lost {
        Some(RUDEUS) => Some("pausa.caiu.rudeus"),
        Some(_) => Some("pausa.caiu.mine"),
        None => state.fallen.map(|_| "pausa.caiu"),
    };
    brush.show(plate, lost.is_some());
    let Some(lost) = lost else { return };
    brush.text(head, t!(lost));
    brush.text(
        body,
        t!(if hands.lost.is_some() {
            "pausa.religue_dupla"
        } else {
            "pausa.religue"
        }),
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
    mut next: ResMut<NextState<GameState>>,
) {
    if let Some(top) = state.end {
        let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
        if !press || !focus.active(1) {
            return;
        }
        let onward = focus.at(1) == 0;
        focus.close(1);
        ui.cmd.entity(top).despawn();
        state.end = None;
        if onward {
            let mut g = stage.game();
            if g.chapter {
                g.linger();
            } else {
                g.descend();
            }
            state.thaw = true;
        } else {
            next.set(GameState::MainMenu);
        }
        return;
    }
    if stage.game().chapter {
        stage.halted = true;
        state.end = Some(onward(&mut ui, &mut focus, &stage.game()));
        return;
    }
    if !stage.game().ended {
        return;
    }
    stage.halted = true;
    let mut g = stage.game();
    // O mundo para com a cortina fechada. Quem escurece o mirante agora é o véu daqui.
    g.curtain = None;
    let kit = &g.kit;
    // Quem parar aqui já continua da cidade.
    let town = Kit {
        room: city::TOWN,
        ..kit.clone()
    };
    town.save();
    let (top, root) = sheet(&mut ui, 40);
    // Atrás continuam os dois, no mirante, com a cidade ao longe.
    let veil = color(INK).with_alpha(0.5);
    ui.cmd.entity(top).insert(BackgroundColor(veil));
    ui.dusk(root, 0.7);
    ui.banner(root, 62., t!("fim.selo"), t!("fim.titulo"), GOLD);
    let panel = ui.slab(root, rect(380., 196., 520., 232.), "placa");
    let seen = LATER.iter().filter(|l| kit.seen.contains(l.0));
    let mut later = seen.map(|l| t!(l.1)).collect::<Vec<_>>().join(", ");
    if later.is_empty() {
        later = t!("fim.nada_visto").into();
    }
    let (n, total) = (kit.secrets.len(), SECRETS.len());
    let facts = [
        (t!("fim.tempo"), stopwatch(kit.seconds as u32)),
        (t!("fim.quedas"), kit.falls.to_string()),
        (
            t!("fim.segredos"),
            t!("fim.segredos_de", n = n, total = total),
        ),
        (t!("pausa.dificuldade"), kit.level.name().into()),
        (t!("fim.outro_dia"), later),
    ];
    for (i, (name, value)) in facts.into_iter().enumerate() {
        let y = 26. + i as f32 * 37.;
        ui.label(panel, 34., y, name, 16., MUTED);
        ui.block(panel, (232., y, 262.), value, 16., CREAM);
    }
    drop(g);
    let ways = ["fim.vila", "pausa.menu"];
    focus.open(1, ways.len(), 0);
    for (i, name) in ways.iter().enumerate() {
        let node = rect(440., 452. + i as f32 * 72., 400., 62.);
        let row = ui.card(root, node, 1, i);
        ui.center(row, 19., t!(name), 20., CREAM);
    }
    let list = [
        (Act::Choose, t!("rodape.selecionar")),
        (Act::Ok, t!("rodape.confirmar")),
    ];
    tips(&mut ui, root, middle(632.), &list);
    state.end = Some(top);
}

/// A tela de "continua": as missões de antes do primeiro Veio acabaram, e a história para
/// aqui. Quem quiser fica na cidade.
fn onward(ui: &mut Ui, focus: &mut Focus, g: &Game) -> Entity {
    let (top, root) = sheet(ui, 40);
    let veil = color(INK).with_alpha(0.96);
    ui.cmd.entity(top).insert(BackgroundColor(veil));
    ui.dusk(root, 0.9);
    ui.banner(root, 92., t!("continua.selo"), t!("continua.titulo"), GOLD);
    ui.center(root, 222., t!("continua.texto"), 21., CREAM);
    ui.center(root, 254., t!("continua.patio"), 17., MUTED);
    let panel = ui.slab(root, rect(430., 290., 420., 160.), "placa");
    let facts = [
        (t!("fim.tempo"), stopwatch(g.kit.seconds as u32)),
        (t!("fim.missoes"), missions(&g.kit)),
        (
            t!("patio.desafios"),
            t!(
                "fim.segredos_de",
                n = g.kit.feats.len(),
                total = Feat::ALL.len()
            ),
        ),
    ];
    for (i, (name, value)) in facts.into_iter().enumerate() {
        let y = 28. + i as f32 * 36.;
        ui.label(panel, 40., y, name, 17., MUTED);
        ui.label(panel, 236., y, value, 17., CREAM);
    }
    let ways = ["continua.ficar", "pausa.menu"];
    focus.open(1, ways.len(), 0);
    for (i, name) in ways.iter().enumerate() {
        let node = rect(440., 474. + i as f32 * 72., 400., 62.);
        let row = ui.card(root, node, 1, i);
        ui.center(row, 19., t!(name), 20., CREAM);
    }
    let list = [
        (Act::Choose, t!("rodape.selecionar")),
        (Act::Ok, t!("rodape.confirmar")),
    ];
    tips(ui, root, middle(632.), &list);
    top
}
/// Quantas das três missões de antes do primeiro Veio já foram feitas.
fn missions(kit: &Kit) -> String {
    let e = &kit.errands;
    let all = [e.spark, e.coat, e.soup];
    let n = all.iter().filter(|s| **s == Step::Done).count();
    t!("fim.segredos_de", n = n, total = all.len())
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
        assert_eq!(picks(true).len(), PAUSE.len());
        assert!(picks(false).iter().all(|p| p.0 != Pick::Seats));
    }

    #[test]
    fn every_menu_command_has_a_key_on_every_device() {
        for gear in [Gear::Keys, Gear::Xbox, Gear::Sony, Gear::Nintendo] {
            for act in [
                Act::Choose,
                Act::Roam,
                Act::Turn,
                Act::Ok,
                Act::Back,
                Act::Page,
                Act::Aside,
                Act::Along,
                Act::See,
            ] {
                assert!(!act.keys(gear).is_empty(), "{act:?} em {gear:?}");
            }
        }
        // No toque não há tecla: voltar é um botão, e o resto é tocar no item.
        assert!(Act::Back.keys(Gear::Touch).is_empty());
        assert_eq!(
            Act::Ok.keys(Gear::Sony),
            vec![Key::Pad(Knob::A, Gear::Sony)]
        );
        // O A do Nintendo fica à direita.
        let ok = Act::Ok.keys(Gear::Nintendo);
        assert_eq!(ok, vec![Key::Pad(Knob::B, Gear::Nintendo)]);
    }
}
