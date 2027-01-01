//! Quem é quem: a dois, cada um escolhe com o próprio aparelho o herói que vai jogar.
//! Vem antes de começar, e a pausa abre a mesma tela para trocar.
use super::{
    Opening,
    hands::{Gear, Grip, Hands},
    hud::NAMES,
    menus::{Act, Launch, tip, tips},
    widgets::{Brush, Key, Knob, sheet, word},
};
use crate::game::{
    GameState,
    lang::t,
    prologue::kit::Kit,
    rules::{MINE, RUDEUS},
    sound::Speaker,
    ui::{CREAM, Focus, GOLD, INK, LINE, MINT, MUTED, PINK, RED, Repeat, Tap, Ui, cross, rect},
    visuals::art::color,
};
use bevy::{
    picking::{
        events::{PointerClick, PointerOut, PointerOver},
        pointer::PointerId,
    },
    platform::collections::HashMap,
    prelude::*,
};

const DEPTH: usize = 2;
const INKS: [u32; 2] = [GOLD, PINK];
/// O que cada um faz, em duas linhas curtas, na tabela de textos.
const CRAFT: [&str; 2] = ["quem.rudeus", "quem.mine"];
/// Tamanho de um aparelho, e onde fica o lugar dele em cada herói.
const CARD: Vec2 = Vec2::new(320., 80.);
const PLACES: [Vec2; 2] = [Vec2::new(82., 482.), Vec2::new(878., 482.)];
/// O meio da coluna de quem ainda não escolheu, e a altura dela.
const HOME: Vec2 = Vec2::new(640., 386.);
const TALL: f32 = 420.;
/// Quanto dura o sinal de recusa, em segundos.
const SHAKE: f32 = 0.4;

/// O que vem depois que os dois confirmam.
#[derive(Clone, Debug, PartialEq)]
pub enum Then {
    /// Jogo novo: falta a dificuldade.
    Levels,
    /// O prólogo que ficou pela metade.
    Enter(Box<Kit>),
    /// De volta à pausa, com os aparelhos trocados.
    Pause,
}

impl Then {
    fn word(&self) -> &'static str {
        t!(match self {
            Self::Levels => "quem.seguir",
            Self::Enter(_) => "quem.comecar",
            Self::Pause => "quem.pronto",
        })
    }
}

#[derive(Resource, Default)]
pub struct Table {
    /// Pedido para abrir a tela.
    pub ask: Option<Then>,
    /// A última dupla, com que a tela já abre.
    pub past: Option<[Grip; 2]>,
    open: Option<Board>,
    /// O mouse ou o dedo escolheu este herói, ou está em cima dele.
    click: Option<(usize, Grip)>,
    over: Option<usize>,
}

// ---------- as regras ----------
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sit {
    Sat,
    /// Já estava ali.
    Same,
    /// O herói é de outro aparelho.
    Taken(Grip),
}

/// Quem está com cada herói.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Seats([Option<Grip>; 2]);

impl Seats {
    /// Repete a última dupla. Se alguém dela sumiu e sobra um só para pôr no lugar, ele
    /// entra. Sem dupla e com um controle só, o teclado é do Rudeus.
    fn new(past: Option<[Grip; 2]>, there: &[Grip]) -> Self {
        let mut s = past.map_or(Self::default(), |p| Self(p.map(Some)));
        s.keep(there);
        if s == Self::default() {
            s = match there {
                [keys, pad] => Self([Some(*keys), Some(*pad)]),
                _ => Self::default(),
            };
        }
        let mut free = there.iter().filter(|g| s.at(**g).is_none());
        if let (Some(g), None) = (free.next(), free.next())
            && let Some(i) = (0..2).find(|&i| s.0[i].is_none() && s.0[1 - i].is_some())
        {
            s.0[i] = Some(*g);
        }
        s
    }
    fn at(&self, grip: Grip) -> Option<usize> {
        self.0.iter().position(|g| *g == Some(grip))
    }
    fn sit(&mut self, grip: Grip, who: usize) -> Sit {
        match self.0[who] {
            Some(g) if g == grip => Sit::Same,
            Some(g) => Sit::Taken(g),
            None => {
                self.leave(grip);
                self.0[who] = Some(grip);
                Sit::Sat
            }
        }
    }
    /// Devolve `false` para quem já estava de pé.
    fn leave(&mut self, grip: Grip) -> bool {
        let Some(i) = self.at(grip) else { return false };
        self.0[i] = None;
        true
    }
    /// Quem foi desligado perde o lugar.
    fn keep(&mut self, there: &[Grip]) {
        for g in &mut self.0 {
            *g = g.filter(|g| there.contains(g));
        }
    }
    fn ready(&self) -> Option<[Grip; 2]> {
        Some([self.0[RUDEUS]?, self.0[MINE]?])
    }
    fn missing(&self) -> Option<usize> {
        (0..2).find(|&i| self.0[i].is_none())
    }
}

// ---------- a tela ----------
/// Um aparelho na tela, que anda até o herói que escolheu.
struct Card {
    grip: Grip,
    gear: Gear,
    root: Entity,
    /// A moldura vazia que marca o lugar de quem não escolheu.
    home: Entity,
    tips: Entity,
    /// Onde está agora e, no terceiro número, o tamanho.
    at: Vec3,
    shake: f32,
    /// Com quem está e se já dá para confirmar, como a carta mostra agora.
    shown: Option<(Option<usize>, bool)>,
}

struct Board {
    then: Then,
    seats: Seats,
    /// Os controles, na ordem dos números. Quem sai e volta guarda o seu.
    known: Vec<Entity>,
    sticks: HashMap<Entity, Repeat>,
    top: Entity,
    root: Entity,
    cards: Vec<Card>,
    /// A moldura acesa de cada herói e o lugar vazio na placa dele.
    heroes: [[Entity; 2]; 2],
    /// Tempo do sinal vermelho em cada herói.
    flash: [f32; 2],
    line: Entity,
    go: Entity,
    /// Uma recusa explicada, por alguns segundos.
    nag: (String, f32),
}

impl Board {
    fn name(&self, grip: Grip) -> String {
        match grip {
            Grip::Keys => t!("quem.teclado").into(),
            Grip::Touch => t!("quem.toque").into(),
            Grip::Pad(e) => {
                let i = self.known.iter().position(|k| *k == e).unwrap_or(0);
                t!("quem.controle", n = i + 1)
            }
        }
    }
    fn refuse(&mut self, grip: Grip, why: String, speaker: &mut Speaker) {
        if let Some(c) = self.cards.iter_mut().find(|c| c.grip == grip) {
            c.shake = SHAKE;
        }
        self.nag = (why, 2.4);
        speaker.play_at("metal", 0.2, 0.8);
    }
    /// A frase embaixo do título e a cor dela.
    fn say(&self) -> (String, u32) {
        if self.nag.1 > 0. {
            return (self.nag.0.clone(), RED);
        }
        if self.cards.len() < 2 {
            return (t!("quem.ligue").into(), RED);
        }
        match self.seats.missing() {
            None => (t!("quem.tudo_pronto").into(), GOLD),
            Some(_) if self.seats == Seats::default() => (t!("quem.cada_um").into(), MINT),
            Some(i) => (lacks(i), MINT),
        }
    }
}

fn lacks(who: usize) -> String {
    t!(["quem.falta.rudeus", "quem.falta.mine"][who]).into()
}

/// Onde fica quem ainda não escolheu, e o tamanho da carta: com muitos aparelhos elas
/// encolhem para caber.
fn home(i: usize, count: usize) -> Vec3 {
    let pitch = (TALL / count as f32).min(CARD.y + 16.);
    let y = (i as f32 - (count as f32 - 1.) / 2.) * pitch;
    let at = HOME + Vec2::Y * y - CARD / 2.;
    at.extend(((pitch - 4.) / CARD.y).min(1.))
}

/// O que um aparelho pediu neste quadro.
#[derive(Clone, Copy, Debug, Default)]
struct Wish {
    side: i32,
    ok: bool,
    back: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Table>().add_systems(
        Update,
        work.run_if(|t: Res<Table>| t.ask.is_some() || t.open.is_some()),
    );
}

#[allow(clippy::too_many_arguments)]
pub fn work(
    mut ui: Ui,
    mut brush: Brush,
    mut speaker: Speaker,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    time: Res<Time>,
    mut focus: ResMut<Focus>,
    mut taps: ResMut<Tap>,
    mut table: ResMut<Table>,
    mut hands: ResMut<Hands>,
    mut launch: ResMut<Launch>,
    mut opening: ResMut<Opening>,
    mut next: ResMut<NextState<GameState>>,
) {
    let table = &mut *table;
    let mut there: Vec<Entity> = pads.iter().map(|p| p.0).collect();
    there.sort();
    if let Some(then) = table.ask.take() {
        let past = hands.pair.or(table.past);
        let all = hands.devices(there.iter().copied());
        let mut board = build(&mut ui, then, Seats::new(past, &all), there);
        for (e, pad) in &pads {
            // Quem já segurava o direcional não escolhe sem querer.
            let mut stick = Repeat::default();
            stick.hush(way(&stick, pad));
            board.sticks.insert(e, stick);
        }
        deal(&mut ui, &mut board, &all, &pads, &hands);
        table.open = Some(board);
        (table.click, table.over) = (None, None);
        *taps = Tap::default();
        focus.open(DEPTH, 1, 0);
        // Cada aparelho move a própria carta: os comandos comuns de menu não servem.
        focus.raw = true;
        return;
    }
    let Some(board) = &mut table.open else { return };
    let dt = time.delta_secs().min(0.05);

    // ---------- quem chegou e quem saiu ----------
    for e in there {
        if !board.known.contains(&e) {
            board.known.push(e);
        }
    }
    let on = board.known.iter().copied().filter(|e| pads.contains(*e));
    let all = hands.devices(on);
    if board.cards.iter().map(|c| c.grip).ne(all.iter().copied()) {
        board.seats.keep(&all);
        deal(&mut ui, board, &all, &pads, &hands);
    }

    // ---------- o que cada um pediu ----------
    let clicked = table.click.take();
    let pushed = std::mem::take(&mut focus.bypass_change_detection().click);
    let taps = std::mem::take(&mut *taps);
    // O botão aceso e o de voltar são de quem mexeu por último: mouse ou dedo.
    let pointer = match hands.last {
        Grip::Touch => Grip::Touch,
        _ if !hands.typing => Grip::Touch,
        _ => Grip::Keys,
    };
    for grip in all {
        let wish = match grip {
            Grip::Keys => typed(&keys),
            Grip::Touch => Wish::default(),
            Grip::Pad(e) => match pads.get(e) {
                Ok((_, pad)) => padded(pad, hands.brand(pad), board.sticks.entry(e).or_default()),
                Err(_) => continue,
            },
        };
        let wish = Wish {
            back: wish.back || grip == pointer && taps.back,
            ..wish
        };
        let mouse = grip == pointer;
        let want = match wish.side {
            0 => clicked.filter(|c| c.1 == grip).map(|c| c.0),
            side => Some(if side < 0 { RUDEUS } else { MINE }),
        };
        if let Some(who) = want {
            match board.seats.sit(grip, who) {
                Sit::Sat => {
                    board.nag.1 = 0.;
                    speaker.play("foco", 0.3);
                }
                Sit::Same => {}
                Sit::Taken(by) => {
                    let name: String = match by {
                        Grip::Keys => t!("quem.ocupado.teclado").into(),
                        Grip::Touch => t!("quem.ocupado.toque").into(),
                        by => board.name(by),
                    };
                    let taken = ["quem.ocupado.rudeus", "quem.ocupado.mine"][who];
                    let why = t!(taken, aparelho = name);
                    board.flash[who] = SHAKE;
                    board.refuse(grip, why, &mut speaker);
                }
            }
        }
        let ok = wish.ok || mouse && pushed;
        // O botão aceso vale para qualquer mouse, mesmo que ninguém jogue com ele.
        let go = mouse && pushed && board.seats.ready().is_some();
        if wish.back && board.seats.leave(grip) {
            speaker.play_at("foco", 0.3, 0.8);
        } else if wish.back {
            speaker.play_at("foco", 0.3, 0.8);
            ui.cmd.entity(board.top).despawn();
            let at_menu = board.then != Then::Pause;
            table.open = None;
            focus.close(DEPTH);
            if at_menu {
                hands.seat(None, &pads);
            }
            return;
        } else if ok && !go && board.seats.at(grip).is_none() {
            board.refuse(grip, t!("quem.escolha").into(), &mut speaker);
        } else if ok && let Some(i) = board.seats.missing() {
            board.flash[i] = SHAKE;
            board.refuse(grip, lacks(i), &mut speaker);
        } else if ok && let Some(pair) = board.seats.ready() {
            speaker.play("confirmar", 0.26);
            ui.cmd.entity(board.top).despawn();
            let then = table.open.take().map(|b| b.then);
            focus.close(DEPTH);
            table.past = Some(pair);
            hands.seat(Some(pair), &pads);
            match then {
                Some(Then::Levels) => launch.0 = Some(true),
                Some(Then::Enter(kit)) => {
                    focus.close(1);
                    (opening.kit, opening.coop) = (Some(*kit), true);
                    next.set(GameState::Prologue);
                }
                Some(Then::Pause) | None => {}
            }
            return;
        }
    }
    draw(&mut ui, &mut brush, board, table.over, dt);
}

/// De que aparelho veio um clique.
fn source(id: PointerId) -> Grip {
    if id.is_touch() {
        Grip::Touch
    } else {
        Grip::Keys
    }
}

fn typed(keys: &ButtonInput<KeyCode>) -> Wish {
    use KeyCode::*;
    let tap = |list: &[KeyCode]| keys.any_just_pressed(list.iter().copied());
    Wish {
        side: i32::from(tap(&[KeyD, ArrowRight])) - i32::from(tap(&[KeyA, ArrowLeft])),
        ok: tap(&[Enter, Space]),
        back: tap(&[Escape]),
    }
}

/// Para onde o controle aponta: o direcional ou, sem ele, a alavanca.
fn way(stick: &Repeat, pad: &Gamepad) -> IVec2 {
    match cross(pad) {
        IVec2::ZERO => stick.tilt(pad.left_stick()),
        way => way,
    }
}

fn padded(pad: &Gamepad, gear: Gear, stick: &mut Repeat) -> Wish {
    let now = way(stick, pad);
    Wish {
        // Sem o relógio, segurar não repete: cada toque é uma escolha.
        side: stick.step(now, 0.).x,
        ok: pad.just_pressed(gear.ok()),
        back: pad.just_pressed(gear.back()),
    }
}

// ---------- desenho ----------
fn build(ui: &mut Ui, then: Then, seats: Seats, known: Vec<Entity>) -> Board {
    let (top, root) = sheet(ui, 16);
    ui.veil(root, 0.93);
    ui.dusk(root, 0.8);
    ui.banner(root, 26., t!("prologo.nome"), t!("quem.titulo"), CREAM);
    let line = ui.center(root, 134., "", 19., MINT);
    let heroes = [RUDEUS, MINE].map(|i| hero(ui, root, i));
    let go = ui.card(root, rect(470., 594., 340., 60.), DEPTH, 0);
    ui.center(go, 18., then.word(), 20., CREAM);
    let node = Node {
        justify_content: JustifyContent::Center,
        ..rect(0., 674., 1280., 26.)
    };
    let list = [(Act::Back, t!("quem.largar_ou_voltar"))];
    tips(ui, root, node, &list);
    Board {
        then,
        seats,
        known,
        sticks: default(),
        top,
        root,
        cards: vec![],
        heroes,
        flash: [0.; 2],
        line,
        go,
        nag: default(),
    }
}

/// A chapa de um herói: o retrato, o que ele faz e o lugar de quem vai jogar com ele.
fn hero(ui: &mut Ui, root: Entity, who: usize) -> [Entity; 2] {
    let place = PLACES[who];
    let node = rect(place.x - 14., 176., CARD.x + 28., 400.);
    let plate = ui.slab(root, node, "placa");
    let all = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let lit = ui.slab(plate, all, "placa_viva");
    ui.cmd
        .entity(plate)
        .remove::<Pickable>()
        .observe(move |e: On<PointerClick>, mut t: ResMut<Table>| {
            t.click = Some((who, source(e.pointer.id)));
        })
        .observe(move |_: On<PointerOver>, mut t: ResMut<Table>| t.over = Some(who))
        .observe(move |_: On<PointerOut>, mut t: ResMut<Table>| {
            if t.over == Some(who) {
                t.over = None;
            }
        });
    let (face, ring, tight) = [
        ("ui/hud/r_rudeus.png", "ui/hud/m_rudeus.png", 4.),
        ("ui/hud/r_mine.png", "ui/hud/m_mine.png", 0.),
    ][who];
    let round = |inset: f32| Node {
        border_radius: BorderRadius::MAX,
        ..rect(
            98. + inset,
            16. + inset,
            152. - inset * 2.,
            152. - inset * 2.,
        )
    };
    ui.panel(plate, round(19.), 0x16233a, 1.);
    for (file, node) in [(face, round(25.)), (ring, round(tight))] {
        let image = ImageNode::new(ui.assets.load(file));
        ui.cmd
            .spawn((ChildOf(plate), node, image, Pickable::IGNORE));
    }
    ui.center(plate, 172., t!(NAMES[who]), 34., INKS[who]);
    ui.center(plate, 224., t!(CRAFT[who]), 15.5, MUTED);
    let slot = ui.plate(plate, rect(13., 305., CARD.x, CARD.y), INK, LINE);
    ui.center(slot, 28., t!("quem.ninguem"), 16., 0x6b7a90);
    [lit, slot]
}

/// Põe na tela as cartas que faltam e tira as de quem foi desligado.
fn deal(
    ui: &mut Ui,
    board: &mut Board,
    all: &[Grip],
    pads: &Query<(Entity, &Gamepad)>,
    hands: &Hands,
) {
    let mut old = std::mem::take(&mut board.cards);
    for (i, &grip) in all.iter().enumerate() {
        let kept = old.iter().position(|c| c.grip == grip);
        let card = kept.map(|k| old.swap_remove(k));
        let home = home(i, all.len());
        let gear = match grip {
            Grip::Keys => Gear::Keys,
            Grip::Touch => Gear::Touch,
            Grip::Pad(e) => pads.get(e).map_or(hands.pad(), |p| hands.brand(p.1)),
        };
        // A moldura muda de altura quando muda a conta. A carta, não: ela vai andando.
        if let Some(c) = &card {
            ui.cmd.entity(c.home).despawn();
        }
        let shell = ui.plate(board.root, rect(home.x, home.y, CARD.x, CARD.y), INK, LINE);
        ui.cmd
            .entity(shell)
            .insert((ZIndex(1), UiTransform::from_scale(Vec2::splat(home.z))));
        ui.center(shell, 28., board.name(grip), 16., 0x6b7a90);
        board.cards.push(match card {
            Some(c) => Card {
                home: shell,
                shown: None,
                ..c
            },
            None => {
                let seat = board.seats.at(grip);
                let at = seat.map_or(home, |i| PLACES[i].extend(1.));
                let node = rect(0., 0., CARD.x, CARD.y);
                let root = ui.plate(board.root, node, 0x1d2b42, MINT);
                ui.cmd.entity(root).insert((
                    ZIndex(2),
                    BackgroundColor(color(0x1d2b42)),
                    UiTransform {
                        translation: Val2::px(at.x, at.y),
                        scale: Vec2::splat(at.z),
                        ..default()
                    },
                ));
                // A carta tapa o lugar do herói: clicar nela é clicar nele.
                ui.cmd
                    .entity(root)
                    .observe(move |e: On<PointerClick>, mut t: ResMut<Table>| {
                        let who = t.open.as_ref().and_then(|b| b.seats.at(grip));
                        t.click = who.map(|w| (w, source(e.pointer.id)));
                    });
                gadget(ui, root, rect(8., 13., 81., 54.), gear);
                ui.label(root, 100., 12., board.name(grip), 18., CREAM);
                let tips = ui
                    .cmd
                    .spawn((
                        ChildOf(root),
                        Node {
                            align_items: AlignItems::Center,
                            column_gap: px(16),
                            ..rect(100., 42., 216., 28.)
                        },
                    ))
                    .id();
                Card {
                    grip,
                    gear,
                    root,
                    home: shell,
                    tips,
                    at,
                    shake: 0.,
                    shown: None,
                }
            }
        });
    }
    for c in old {
        ui.cmd.entity(c.root).despawn();
        ui.cmd.entity(c.home).despawn();
    }
}

fn draw(ui: &mut Ui, brush: &mut Brush, board: &mut Board, over: Option<usize>, dt: f32) {
    board.nag.1 -= dt;
    let (text, ink) = board.say();
    brush.text(board.line, &text);
    brush.ink(board.line, color(ink));
    let ready = board.seats.ready().is_some();
    brush.show(board.go, ready);
    for (i, [lit, slot]) in board.heroes.into_iter().enumerate() {
        board.flash[i] = (board.flash[i] - dt).max(0.);
        let taken = board.seats.0[i].is_some();
        // A moldura acesa já é dourada: a cor do herói só a tinge.
        let (edge, k) = match () {
            () if board.flash[i] > 0. => (RED, 1.),
            () if taken || over == Some(i) => (INKS[i], 1.),
            () => (LINE, 0.),
        };
        brush.tint(lit, color(edge).mix(&Color::WHITE, 0.35).with_alpha(k));
        brush.border(slot, color(edge));
    }
    let go = board.then.word();
    let count = board.cards.len();
    for (i, c) in board.cards.iter_mut().enumerate() {
        let seat = board.seats.at(c.grip);
        let goal = seat.map_or(home(i, count), |s| PLACES[s].extend(1.));
        c.at = c.at.lerp(goal, 1. - (-16. * dt).exp());
        c.shake = (c.shake - dt).max(0.);
        let by = (c.shake * 55.).sin() * 9. * c.shake / SHAKE;
        let at = c.at.truncate() + Vec2::X * by;
        brush.place(c.root, at.round(), c.at.z, 0.);
        brush.border(
            c.root,
            color(match seat {
                _ if c.shake > 0. => RED,
                Some(s) => INKS[s],
                None => MINT,
            }),
        );
        if c.shown == Some((seat, ready)) {
            continue;
        }
        c.shown = Some((seat, ready));
        ui.cmd.entity(c.tips).despawn_related::<Children>();
        if c.gear.touch() {
            let text = match seat {
                None => t!("quem.toque_no_heroi").into(),
                Some(_) if ready => t!("quem.toque_no_botao", botao = go),
                Some(_) => t!("quem.falta_o_outro").into(),
            };
            let e = word(ui, c.tips, &text, 15., MUTED, false);
            ui.cmd.entity(e).insert(Pickable::IGNORE);
            continue;
        }
        if seat.is_none() {
            let [a, b] = sides(c.gear);
            tip(ui, c.tips, vec![a], t!(NAMES[RUDEUS]));
            tip(ui, c.tips, vec![b], t!(NAMES[MINE]));
            continue;
        }
        if ready {
            tip(ui, c.tips, Act::Ok.keys(c.gear), go);
        }
        tip(ui, c.tips, Act::Back.keys(c.gear), t!("quem.largar"));
    }
}

/// As teclas que levam para cada lado.
fn sides(gear: Gear) -> [Key; 2] {
    match gear {
        Gear::Keys => [Key::Cap("A"), Key::Cap("D")],
        _ => [Knob::West, Knob::East].map(|k| Key::Pad(k, gear)),
    }
}

/// O aparelho em miniatura: o controle da marca certa, um teclado ou um celular. O lugar
/// tem a proporção de 3 para 2 do desenho.
pub fn gadget(ui: &mut Ui, parent: Entity, node: Node, gear: Gear) -> Entity {
    let i = match gear {
        Gear::Xbox => 0.,
        Gear::Sony => 1.,
        Gear::Nintendo => 2.,
        Gear::Keys => 3.,
        Gear::Touch => 4.,
    };
    let cell = Vec2::new(192., 128.);
    let from = Vec2::new(cell.x * i, 0.);
    let image = ImageNode {
        rect: Some(Rect::from_corners(from, from + cell)),
        ..ImageNode::new(ui.assets.load("ui/controles/aparelhos.png"))
    };
    ui.cmd
        .spawn((ChildOf(parent), node, image, Pickable::IGNORE))
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grips<const N: usize>() -> [Grip; N] {
        let mut w = World::new();
        std::array::from_fn(|_| Grip::Pad(w.spawn_empty().id()))
    }

    #[test]
    fn each_device_moves_only_itself() {
        let [a] = grips();
        let mut s = Seats::default();
        assert_eq!(s.sit(Grip::Keys, RUDEUS), Sit::Sat);
        assert_eq!(s.sit(Grip::Keys, RUDEUS), Sit::Same);
        assert_eq!(s.ready(), None);
        assert_eq!(s.missing(), Some(MINE));
        // Lugar de outro não se toma.
        assert_eq!(s.sit(a, RUDEUS), Sit::Taken(Grip::Keys));
        assert_eq!(s.at(a), None);
        assert_eq!(s.sit(a, MINE), Sit::Sat);
        assert_eq!(s.ready(), Some([Grip::Keys, a]));
    }

    #[test]
    fn changing_sides_frees_the_old_seat() {
        let [a] = grips();
        let mut s = Seats::default();
        s.sit(a, MINE);
        assert_eq!(s.sit(a, RUDEUS), Sit::Sat);
        assert_eq!(s, Seats([Some(a), None]));
        // Largar vale uma vez. Depois, voltar sai da tela.
        assert!(s.leave(a));
        assert!(!s.leave(a));
        assert_eq!(s, Seats::default());
    }

    #[test]
    fn a_pad_that_leaves_loses_the_seat() {
        let [a, b] = grips();
        let mut s = Seats([Some(a), Some(b)]);
        s.keep(&[Grip::Keys, b]);
        assert_eq!(s, Seats([None, Some(b)]));
        assert_eq!(s.ready(), None);
    }

    #[test]
    fn the_screen_opens_with_the_obvious_choice() {
        let [a, b, c] = grips();
        let keys = Grip::Keys;
        assert_eq!(Seats::new(None, &[keys]), Seats::default());
        assert_eq!(Seats::new(None, &[keys, a]).ready(), Some([keys, a]));
        assert_eq!(Seats::new(None, &[keys, a, b]), Seats::default());
        // A última dupla volta, também com o teclado sobrando.
        let past = Some([b, a]);
        assert_eq!(Seats::new(past, &[keys, a, b]).ready(), past);
        // Um controle no lugar do que sumiu, sem trocar o outro de lado.
        let past = Some([a, keys]);
        assert_eq!(Seats::new(past, &[keys, c]).ready(), Some([c, keys]));
        assert_eq!(Seats::new(past, &[keys, b, c]), Seats([None, Some(keys)]));
        // Dupla que sumiu inteira, ou lugar que nunca foi de ninguém.
        assert_eq!(
            Seats::new(Some([a, b]), &[keys, c]).ready(),
            Some([keys, c])
        );
        let past = Some([keys, Grip::VACANT]);
        assert_eq!(Seats::new(past, &[keys]), Seats([Some(keys), None]));
    }

    #[test]
    fn holding_a_direction_chooses_only_once() {
        let mut pad = Gamepad::default();
        let mut stick = Repeat::default();
        pad.digital_mut().press(GamepadButton::DPadLeft);
        assert_eq!(padded(&pad, Gear::Xbox, &mut stick).side, -1);
        for _ in 0..200 {
            assert_eq!(padded(&pad, Gear::Xbox, &mut stick).side, 0);
        }
        pad.digital_mut().release(GamepadButton::DPadLeft);
        assert_eq!(padded(&pad, Gear::Xbox, &mut stick).side, 0);
        pad.analog_mut().set(GamepadAxis::LeftStickX, 0.9);
        assert_eq!(padded(&pad, Gear::Xbox, &mut stick).side, 1);
        // Quem já vinha andando quando a tela abriu não escolhe.
        let mut stick = Repeat::default();
        stick.hush(way(&stick, &pad));
        assert_eq!(padded(&pad, Gear::Xbox, &mut stick).side, 0);
    }

    #[test]
    fn every_card_fits_the_column() {
        for count in 1..=9 {
            for i in 1..count {
                let (a, b) = (home(i - 1, count), home(i, count));
                assert!(b.y - a.y >= CARD.y * a.z, "{count} aparelhos");
            }
            assert!(home(0, count).y > 150.);
        }
    }
}
