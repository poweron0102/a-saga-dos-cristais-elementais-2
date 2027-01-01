//! A tela de controles: o desenho do aparelho com o que cada botão faz. Apertar um botão
//! de verdade acende o do desenho e a linha dele. É também onde se escolhe de que marca
//! são os botões que o jogo mostra.
//!
//! O que cada botão faz sai da mesma tabela das dicas do jogo ([`keys`]).
mod drawing;
mod table;

use super::*;
use crate::game::{
    lang::t,
    prologue::view::{
        glyphs::{Key, Rich, cap, rich},
        hands::Hands,
        menus::{Act, tips},
        widgets::{Brush, sheet},
    },
    settings::Buttons,
};
use drawing::{Body, Device, Line};
use table::{Command, commands, views};

/// De que parte do jogo são os comandos: o prólogo, sozinho ou a dois, ou a vila.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Book {
    Prologue { coop: bool },
    Village,
}

/// Pedido para abrir. Usado pelo menu, pelas opções e pelas duas pausas.
#[derive(Resource, Default)]
pub struct Open(pub Option<Book>);

/// O aparelho que a tela mostra.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tab {
    Pad(Buttons),
    Keys,
}

const TABS: [Tab; 5] = [
    Tab::Pad(Buttons::Auto),
    Tab::Pad(Buttons::Xbox),
    Tab::Pad(Buttons::PlayStation),
    Tab::Pad(Buttons::Nintendo),
    Tab::Keys,
];

/// Segundos segurando o botão de voltar para sair. Um toque só mostra o botão.
const HOLD: f32 = 0.6;
/// Quanto a linha de um botão fica acesa depois de ele soltar.
const FADE: f32 = 0.5;

#[derive(Resource)]
struct Board {
    book: Book,
    depth: usize,
    tab: usize,
    view: usize,
    /// A marca que vale se a pessoa sair na aba do teclado: a de quando a tela abriu, ou a
    /// última em que ela clicou.
    start: Buttons,
    /// A tela inteira, e a caixa de dentro dela.
    top: Entity,
    root: Entity,
    /// O que se refaz ao trocar de aparelho ou de herói.
    inside: Option<Entity>,
    gear: Gear,
    device: Option<Device>,
    rows: Vec<Row>,
    /// A frase de baixo: o último botão, por alguns segundos.
    said: Entity,
    left: f32,
    /// Há quanto tempo se segura para voltar, e a barra que mostra isso.
    held: f32,
    fill: Entity,
    /// A dica de como sair, que muda com o aparelho e com a marca.
    leave: Entity,
    /// Não havia controle ligado no quadro passado.
    alone: bool,
    /// O clique pediu uma aba, um herói ou para sair.
    clicked: Option<Click>,
    /// O botão que abriu a tela já foi solto. Até lá ele não acende nem fecha nada.
    calm: bool,
    /// Há quanto tempo a tela abriu. Alavanca torta nunca fica solta.
    age: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Click {
    Tab(usize),
    View(usize),
    Back,
}

/// Uma linha da tela: os botões dela, o nome do que fazem e quanto está acesa.
struct Row {
    command: Command,
    glow: Entity,
    text: Entity,
    lines: Vec<Line>,
    k: f32,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Open>().add_systems(
        Update,
        (
            open.run_if(|o: Res<Open>| o.0.is_some()),
            work.run_if(resource_exists::<Board>),
        )
            .chain(),
    );
}

fn open(
    mut ui: Ui,
    mut ask: ResMut<Open>,
    mut focus: ResMut<Focus>,
    settings: Res<Settings>,
    hands: Res<Hands>,
    pads: Query<(), With<Gamepad>>,
) {
    let Some(book) = ask.0.take() else { return };
    let depth = focus.depth() + 1;
    let (top, root) = sheet(&mut ui, 22);
    ui.veil(root, 1.);
    ui.dusk(root, 0.8);
    ui.heading(root, (60., 30.), t!("guia.selo"), t!("guia.titulo"));
    // ---------- a frase do último botão ----------
    let plate = ui.slab(root, rect(350., 604., 580., 56.), "placa");
    let node = Node {
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        column_gap: px(8),
        ..default()
    };
    let said = ui.cmd.spawn((ChildOf(plate), node, Pickable::IGNORE)).id();
    // ---------- voltar ----------
    let back = ui.slab(root, rect(1080., 662., 150., 44.), "placa");
    ui.cmd.entity(back).remove::<Pickable>().observe(
        |mut e: On<PointerClick>, board: Option<ResMut<Board>>| {
            e.propagate(false);
            if let Some(mut b) = board {
                b.clicked = Some(Click::Back);
            }
        },
    );
    let fill = ui.panel(back, rect(5., 38., 0., 3.), GOLD, 1.);
    ui.cmd.entity(fill).insert(Pickable::IGNORE);
    let node = Node {
        width: percent(100),
        height: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let gear = hands.menu();
    let line = Rich::new(leaving(gear), gear, 16., CREAM);
    let leave = rich(&mut ui, back, node, line);
    // As letras ficam para testar: no teclado só as setas andam por aqui.
    let list = [
        (Act::Aside, t!("guia.aparelho")),
        (Act::Along, t!("guia.quem")),
    ];
    tips(&mut ui, root, rect(60., 672., 600., 26.), &list);
    // Com teclado e nenhum controle, abre no teclado. Quem joga no toque só pode ligar um
    // controle.
    let pad = gear != Gear::Keys || !pads.is_empty();
    let tab = TABS.iter().position(|t| match t {
        Tab::Pad(b) => pad && *b == settings.buttons,
        Tab::Keys => !pad,
    });
    focus.open(depth, 1, 0);
    // Todo botão serve para testar: os comandos comuns de menu ficam quietos.
    focus.raw = true;
    ui.cmd.insert_resource(Board {
        book,
        depth,
        tab: tab.unwrap_or(0),
        view: 0,
        start: settings.buttons,
        top,
        root,
        inside: None,
        gear: Gear::Keys,
        device: None,
        rows: vec![],
        said,
        left: 0.,
        held: 0.,
        fill,
        leave,
        alone: pads.is_empty(),
        clicked: None,
        calm: false,
        age: 0.,
    });
}

/// Como sair. No toque a própria placa é o botão, e não há tecla para mostrar.
fn leaving(gear: Gear) -> &'static str {
    if gear.touch() {
        t!("rodape.voltar")
    } else {
        t!("guia.voltar")
    }
}

/// O que o jogador fez neste quadro, somando todos os controles.
#[derive(Default)]
struct Hold {
    turn: i32,
    view: i32,
    back: bool,
    leave: bool,
}

#[allow(clippy::too_many_arguments)]
fn work(
    mut ui: Ui,
    mut brush: Brush,
    mut board: ResMut<Board>,
    mut focus: ResMut<Focus>,
    settings: Res<Settings>,
    mut taps: ResMut<Tap>,
    mut speaker: crate::game::sound::Speaker,
    hands: Res<Hands>,
    keys: Res<ButtonInput<KeyCode>>,
    clicks: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    time: Res<Time<Real>>,
    mut signs: Query<&mut Rich>,
) {
    let b = &mut *board;
    let dt = time.delta_secs().min(0.05);
    // ---------- comandos ----------
    let mut hold = Hold::default();
    let tap = |list: &[KeyCode]| keys.any_just_pressed(list.iter().copied());
    use KeyCode as K;
    hold.turn = i32::from(tap(&[K::ArrowRight])) - i32::from(tap(&[K::ArrowLeft]));
    hold.view = i32::from(tap(&[K::ArrowDown])) - i32::from(tap(&[K::ArrowUp]));
    hold.leave = tap(&[K::Escape]) || std::mem::take(&mut *taps).back;
    for pad in &pads {
        use GamepadButton as G;
        let on = |g| i32::from(pad.just_pressed(g));
        hold.turn += on(G::DPadRight) - on(G::DPadLeft);
        hold.view += on(G::DPadDown) - on(G::DPadUp);
        hold.back |= pad.pressed(hands.brand(pad).back());
    }
    b.held = if hold.back && b.calm { b.held + dt } else { 0. };
    brush.node(b.fill, |n| n.width = px(140. * (b.held / HOLD).min(1.)));
    let views = views(b.book);
    match b.clicked.take() {
        Some(Click::Tab(i)) => {
            hold.turn = i as i32 - b.tab as i32;
            if let Tab::Pad(buttons) = TABS[i] {
                b.start = buttons;
            }
        }
        Some(Click::View(i)) => hold.view = i as i32 - b.view as i32,
        Some(Click::Back) => hold.leave = true,
        None => {}
    }
    if hold.leave || b.held >= HOLD {
        speaker.play_at("foco", 0.3, 0.8);
        settings.save();
        focus.close(b.depth);
        ui.cmd.entity(b.top).despawn();
        ui.cmd.remove_resource::<Board>();
        return;
    }
    let mut stale = b.inside.is_none();
    let mut auto = settings.buttons == Buttons::Auto;
    if hold.turn != 0 {
        b.tab = (b.tab as i32 + hold.turn).rem_euclid(TABS.len() as i32) as usize;
        // Passar por uma marca a caminho do teclado não é escolher essa marca.
        let buttons = match TABS[b.tab] {
            Tab::Pad(buttons) => buttons,
            Tab::Keys => b.start,
        };
        auto = buttons == Buttons::Auto;
        // O som desta tela já lê as opções: a troca fica para o fim do quadro.
        ui.cmd
            .queue(move |w: &mut World| w.resource_mut::<Settings>().buttons = buttons);
        stale = true;
    }
    if hold.view != 0 {
        b.view = (b.view as i32 + hold.view).rem_euclid(views.len() as i32) as usize;
        stale = true;
    }
    // No automático, o desenho segue o controle que se ligar.
    let gear = match TABS[b.tab] {
        Tab::Keys => Gear::Keys,
        Tab::Pad(buttons) => buttons.chosen().unwrap_or(match hands.pad() {
            // Ainda é o da escolha anterior: o certo chega no quadro seguinte.
            _ if !auto => b.gear,
            gear => gear,
        }),
    };
    if gear != b.gear && gear.pad() {
        stale = true;
    }
    if stale {
        if b.inside.is_some() {
            speaker.play("foco", 0.24);
        }
        b.gear = gear;
        paint(&mut ui, b, &hands);
    }
    if let Ok(mut sign) = signs.get_mut(b.leave) {
        let now = hands.menu();
        Rich::say(&mut sign, leaving(now), now);
    }
    // ---------- o desenho ----------
    let Some(device) = &mut b.device else { return };
    device.follow(&mut brush, &pads, &keys, &clicks, dt);
    let mut told = None;
    b.age += dt;
    b.calm |= device.idle() || b.age > 0.8;
    for row in &mut b.rows {
        let on = b.calm && row.command.keys.iter().any(|k| device.pressed(*k));
        if on && row.k < 1. {
            told = Some(row.command.clone());
        }
        row.k = if on { 1. } else { (row.k - dt / FADE).max(0.) };
        brush.tint(row.glow, Color::WHITE.with_alpha(row.k * 0.95));
        brush.ink(row.text, color(CREAM).mix(&color(0xffffff), row.k));
        for line in &row.lines {
            line.light(&mut brush, row.k);
        }
    }
    // ---------- a frase ----------
    if b.alone != pads.is_empty() {
        // Ligou ou caiu um controle: a frase parada é outra.
        (b.alone, b.left) = (pads.is_empty(), 0.);
    }
    b.left = (b.left - dt).max(0.);
    if let Some(c) = told {
        b.left = 3.;
        ui.cmd.entity(b.said).despawn_related::<Children>();
        for key in &c.keys {
            cap(&mut ui, b.said, *key, 30.);
        }
        let e = ui.label(b.said, 0., 0., c.text, 17., CREAM);
        ui.cmd.entity(e).insert((
            Node {
                max_width: px(460),
                ..default()
            },
            TextLayout::default(),
            Pickable::IGNORE,
        ));
    } else if b.left == 0. || stale && b.left < 3. {
        b.left = f32::INFINITY;
        ui.cmd.entity(b.said).despawn_related::<Children>();
        let idle = t!(match () {
            () if gear == Gear::Keys => "guia.teste_teclado",
            () if pads.is_empty() => "guia.sem_controle",
            () => "guia.teste",
        });
        let e = ui.label(b.said, 0., 0., idle, 15.5, MUTED);
        ui.cmd.entity(e).insert((Node::default(), Pickable::IGNORE));
    }
}

/// Faz do nó um botão de mouse desta tela.
fn clickable(ui: &mut Ui, e: Entity, click: Click) {
    ui.cmd.entity(e).remove::<Pickable>().observe(
        move |mut e: On<PointerClick>, board: Option<ResMut<Board>>| {
            e.propagate(false);
            if let Some(mut b) = board {
                b.clicked = Some(click);
            }
        },
    );
}

/// As abas, o desenho e as linhas.
fn paint(ui: &mut Ui, b: &mut Board, hands: &Hands) {
    if let Some(old) = b.inside.take() {
        ui.cmd.entity(old).despawn();
    }
    let node = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let inside = ui.cmd.spawn((ChildOf(b.root), node, Pickable::IGNORE)).id();
    b.inside = Some(inside);
    // ---------- aparelhos ----------
    let wide = 150.;
    for (i, tab) in TABS.into_iter().enumerate() {
        let x = 1230. - (TABS.len() - i) as f32 * wide;
        let on = i == b.tab;
        let name = if on { "placa_viva" } else { "placa" };
        let e = ui.slab(inside, rect(x, 34., wide - 8., 48.), name);
        clickable(ui, e, Click::Tab(i));
        let text = match tab {
            Tab::Keys => t!("guia.teclado"),
            Tab::Pad(buttons) => buttons.name(),
        };
        let c = if on { CREAM } else { MUTED };
        let auto = tab == Tab::Pad(Buttons::Auto) && on;
        let e2 = ui.center(e, if auto { 7. } else { 14. }, text, 16., c);
        ui.cmd.entity(e2).insert(Pickable::IGNORE);
        if auto {
            let brand = brand(hands.pad());
            ui.center(e, 26., brand, 12.5, GOLD);
        }
    }
    // ---------- heróis ----------
    let views = views(b.book);
    for (i, view) in views.iter().enumerate() {
        let on = i == b.view;
        let x = 640. + (i as f32 - views.len() as f32 / 2.) * 170.;
        let name = if on { "placa_viva" } else { "placa" };
        let e = ui.slab(inside, rect(x + 4., 98., 162., 44.), name);
        clickable(ui, e, Click::View(i));
        let mut x = 12.;
        for face in view.faces {
            let mut node = rect(x, 7., 30., 30.);
            node.border_radius = BorderRadius::MAX;
            let image = ImageNode::new(ui.assets.load(format!("ui/hud/{face}.png")));
            ui.cmd.spawn((ChildOf(e), node, image, Pickable::IGNORE));
            x += 20.;
        }
        let c = if on { view.ink } else { MUTED };
        let text = ui.label(e, x + 18., 12., t!(view.name), 16., c);
        ui.cmd.entity(text).insert(Pickable::IGNORE);
    }
    // ---------- desenho e linhas ----------
    let all = commands(b.book, b.view, b.gear);
    let device = Device::build(ui, inside, b.gear, &all);
    b.rows = rows(ui, inside, &all, &device);
    b.device = Some(device);
    b.left = b.left.min(2.9);
}

/// O nome da marca, que é o mesmo em toda língua.
fn brand(gear: Gear) -> &'static str {
    match gear {
        Gear::Sony => Buttons::PlayStation.name(),
        Gear::Nintendo => Buttons::Nintendo.name(),
        _ => Buttons::Xbox.name(),
    }
}

/// Largura de uma coluna de linhas, e onde ela encosta no desenho.
const WIDE: f32 = 306.;
const EDGE: f32 = 26.;
const HIGH: f32 = 164.;
const LOW: f32 = 592.;

/// Reparte as linhas pelos dois lados do desenho, na altura dos botões, para um traço não
/// cruzar o outro. As dos botões do meio ficam por cima dele.
fn rows(ui: &mut Ui, root: Entity, all: &[Command], device: &Device) -> Vec<Row> {
    let mut sides: [Vec<(Command, Vec<Vec2>)>; 3] = default();
    for (i, c) in all.iter().enumerate() {
        let spots: Vec<Vec2> = c.keys.iter().filter_map(|k| device.spot(*k)).collect();
        let side = match spots.first() {
            _ if !device.pad => usize::from(i >= all.len().div_ceil(2)),
            Some(_) if device.central(c.keys[0]) => 2,
            Some(at) => usize::from(at.x > Body::MIDDLE.x),
            None => 0,
        };
        sides[side].push((c.clone(), spots));
    }
    let mut out = vec![];
    for (side, mut list) in sides.into_iter().enumerate() {
        if device.pad {
            // Os do meio vão da esquerda para a direita, e os dos lados de cima para baixo.
            let key = |s: &[Vec2]| match (s.first(), side) {
                (None, _) => 0.,
                (Some(p), 2) => p.x,
                (Some(p), _) => p.y * 10. - p.x * side as f32,
            };
            list.sort_by(|a, b| key(&a.1).total_cmp(&key(&b.1)));
        }
        let n = list.len().max(1) as f32;
        let pitch = ((LOW - HIGH) / n).min(58.);
        let from = (HIGH + LOW - pitch * n) / 2.;
        for (i, (command, spots)) in list.into_iter().enumerate() {
            let (node, way) = match side {
                0 => (
                    rect(EDGE, from + i as f32 * pitch, WIDE, pitch - 6.),
                    JustifyContent::End,
                ),
                1 => (
                    rect(
                        1280. - EDGE - WIDE,
                        from + i as f32 * pitch,
                        WIDE,
                        pitch - 6.,
                    ),
                    JustifyContent::Start,
                ),
                _ => (
                    rect(
                        Body::MIDDLE.x + (i as f32 - n / 2.) * 190. + 4.,
                        154.,
                        182.,
                        34.,
                    ),
                    JustifyContent::Center,
                ),
            };
            out.push(row(ui, root, command, node, way, side, &spots, device));
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn row(
    ui: &mut Ui,
    root: Entity,
    command: Command,
    node: Node,
    way: JustifyContent,
    side: usize,
    spots: &[Vec2],
    device: &Device,
) -> Row {
    let place = |v: Val| if let Val::Px(x) = v { x } else { 0. };
    let (x, y) = (place(node.left), place(node.top));
    let (w, h) = (place(node.width), place(node.height));
    // O traço sai da ponta da linha que olha para o desenho.
    let end = match side {
        0 => Vec2::new(x + w + 4., y + h / 2.),
        1 => Vec2::new(x - 4., y + h / 2.),
        _ => Vec2::new(x + w / 2., y + h),
    };
    let lines = if device.pad {
        // Param na beirada do botão, para não riscar a letra dele.
        let rim = |k: &Key, s: Vec2| s + (end - s).normalize_or_zero() * device.rim(*k);
        let all = command.keys.iter().zip(spots);
        all.map(|(k, s)| Line::new(ui, root, end, rim(k, *s)))
            .collect()
    } else {
        vec![]
    };
    let e = ui
        .cmd
        .spawn((
            ChildOf(root),
            Node {
                align_items: AlignItems::Center,
                justify_content: way,
                column_gap: px(9),
                padding: UiRect::horizontal(px(8)),
                ..node
            },
            Pickable::IGNORE,
        ))
        .id();
    let all = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let glow = ui.art(e, all, "faixa");
    ui.cmd.entity(glow).insert(ImageNode {
        color: Color::NONE,
        flip_x: side == 0,
        ..ImageNode::new(ui.assets.load("ui/menu/faixa.png"))
    });
    let size = if side == 2 { 24. } else { 26. };
    let hold = |ui: &mut Ui| {
        let line = crate::game::prologue::view::widgets::row(ui, e, 3.);
        for key in &command.keys {
            cap(
                ui,
                line,
                *key,
                if matches!(key, Key::Cap(_)) {
                    23.
                } else {
                    size
                },
            );
        }
    };
    let label = |ui: &mut Ui| {
        let text = ui.label(e, 0., 0., command.text.clone(), 14.5, CREAM);
        let justify = if side == 0 {
            Justify::Right
        } else {
            Justify::Left
        };
        ui.cmd.entity(text).insert((
            Node {
                flex_shrink: 1.,
                ..default()
            },
            TextLayout::default().with_justify(justify),
            Pickable::IGNORE,
        ));
        text
    };
    let text = if side == 0 {
        let text = label(ui);
        hold(ui);
        text
    } else {
        hold(ui);
        label(ui)
    };
    Row {
        command,
        glow,
        text,
        lines,
        k: 0.,
    }
}

/// Só para as regras da tabela não se perderem dos botões do desenho.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::prologue::view::glyphs::Knob;

    const GEARS: [Gear; 4] = [Gear::Keys, Gear::Xbox, Gear::Sony, Gear::Nintendo];

    fn books() -> [Book; 3] {
        [
            Book::Prologue { coop: false },
            Book::Prologue { coop: true },
            Book::Village,
        ]
    }

    #[test]
    fn every_command_points_to_something_in_the_drawing() {
        for book in books() {
            for view in 0..views(book).len() {
                for gear in GEARS {
                    let all = commands(book, view, gear);
                    assert!(all.len() > 5, "{book:?} {view} {gear:?}");
                    for c in &all {
                        assert!(!c.text.is_empty() && !c.keys.is_empty());
                        for k in &c.keys {
                            let known = match k {
                                Key::Pad(b, _) => drawing::spot(gear, *b).is_some(),
                                k => drawing::typed(*k).is_some(),
                            };
                            assert!(known, "{book:?} {gear:?}: {k:?}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn no_button_shows_up_in_two_lines() {
        for book in books() {
            for view in 0..views(book).len() {
                for gear in GEARS {
                    let mut seen: Vec<Key> = vec![];
                    for c in commands(book, view, gear) {
                        for k in c.keys {
                            assert!(!seen.contains(&k), "{book:?} {view} {gear:?}: {k:?}");
                            seen.push(k);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_tap_and_a_hold_of_the_same_button_share_the_line() {
        let all = commands(Book::Prologue { coop: false }, 0, Gear::Xbox);
        let has = |t: &str| all.iter().any(|c| c.text == t);
        assert!(has("Subir na máquina. Segurar: recolher a máquina"));
        assert!(has("Curar. Segurar: curar a Mine"));
        // No teclado são duas teclas.
        let all = commands(Book::Prologue { coop: false }, 0, Gear::Keys);
        assert!(all.iter().any(|c| c.text == "Subir na máquina"));
    }

    /// A tela aberta com um teclado, nesta marca.
    fn screen(buttons: Buttons) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_asset::<Font>()
            .init_resource::<Focus>()
            .init_resource::<Tap>()
            .init_resource::<Hands>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(Settings {
                buttons,
                ..default()
            });
        plugin(&mut app);
        app.world_mut().resource_mut::<Focus>().open(1, 3, 1);
        let book = Book::Prologue { coop: false };
        app.world_mut().resource_mut::<Open>().0 = Some(book);
        app.update();
        app
    }
    fn press(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset(key);
        app.update();
    }

    #[test]
    fn leaving_takes_everything_away() {
        let mut app = screen(Buttons::Auto);
        let count = |app: &mut App| {
            let mut all = app.world_mut().query::<&Node>();
            all.iter(app.world()).count()
        };
        assert!(count(&mut app) > 20 && app.world().resource::<Focus>().raw);
        press(&mut app, KeyCode::Escape);
        // Um nó esquecido por cima dos menus engoliria o mouse e o toque.
        assert_eq!(count(&mut app), 0);
        let focus = app.world().resource::<Focus>();
        assert!(focus.active(1) && !focus.raw && focus.at(1) == 1);
    }

    #[test]
    fn letters_are_for_testing_and_the_way_to_the_keyboard_chooses_nothing() {
        let mut app = screen(Buttons::PlayStation);
        let tab = |app: &App| TABS[app.world().resource::<Board>().tab];
        let saved = |app: &App| app.world().resource::<Settings>().buttons;
        assert_eq!(tab(&app), Tab::Keys);
        press(&mut app, KeyCode::KeyA);
        assert_eq!((tab(&app), saved(&app)), (Tab::Keys, Buttons::PlayStation));
        press(&mut app, KeyCode::ArrowLeft);
        assert_eq!(saved(&app), Buttons::Nintendo);
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!((tab(&app), saved(&app)), (Tab::Keys, Buttons::PlayStation));
        // Parar numa marca é escolher.
        press(&mut app, KeyCode::ArrowRight);
        assert_eq!(saved(&app), Buttons::Auto);
    }

    #[test]
    fn the_lines_of_each_side_fit() {
        for book in books() {
            for view in 0..views(book).len() {
                for gear in &GEARS[1..] {
                    let mut sides = [0; 2];
                    for c in commands(book, view, *gear) {
                        let Key::Pad(b, _) = c.keys[0] else { continue };
                        if !matches!(b, Knob::Select | Knob::Start) {
                            let at = drawing::spot(*gear, b).unwrap();
                            sides[usize::from(at.x > Body::MIDDLE.x)] += 1;
                        }
                    }
                    let most = ((LOW - HIGH) / 42.) as i32;
                    assert!(sides.iter().all(|n| *n <= most), "{book:?} {sides:?}");
                }
            }
        }
    }
}
