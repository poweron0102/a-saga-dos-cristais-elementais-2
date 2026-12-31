//! O desenho dos botões. Cada controle tem os seus: o botão redondo e colorido do Xbox,
//! os símbolos do PlayStation, as letras trocadas do Nintendo. Só o teclado é tecla.
//!
//! A folha é `ui/controles/botoes.png`, feita por `tools/controles.py`: casas de 96 × 64,
//! uma fileira por controle e a última do mouse.
use super::{
    hands::Gear,
    touch::Spot,
    widgets::{row, word},
};
use crate::game::{
    ui::{CREAM, INK, NAVY, Ui},
    visuals::art::color,
};
use bevy::prelude::*;

pub const SHEET: &str = "ui/controles/botoes.png";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Cap(&'static str),
    /// Os botões do mouse, e o mouse que anda.
    Left,
    Right,
    Point,
    /// Um botão de controle, com o desenho que ele tem naquele aparelho.
    Pad(Knob, Gear),
    /// Um botão que está na própria tela.
    Spot(Spot),
}

/// Os botões do controle pelo lugar: `A` é o de baixo, seja qual for a letra dele.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Knob {
    A,
    B,
    X,
    Y,
    Lb,
    Rb,
    Lt,
    Rt,
    /// O direcional: inteiro, um lado só, ou dois.
    Cross,
    Up,
    Down,
    West,
    East,
    Side,
    Tall,
    Select,
    Start,
    LeftStick,
    RightStick,
    /// A alavanca apertada.
    LeftPress,
    RightPress,
    /// Confirmar e voltar nos menus. No Nintendo os dois são trocados.
    Ok,
    Back,
}

impl Knob {
    /// Qual é o botão de verdade neste aparelho.
    pub fn on(self, gear: Gear) -> Self {
        match (self, gear == Gear::Nintendo) {
            (Self::Ok, false) | (Self::Back, true) => Self::A,
            (Self::Ok, true) | (Self::Back, false) => Self::B,
            _ => self,
        }
    }
    /// A coluna na folha, e que parte da casa o desenho ocupa: onde começa e a largura.
    fn cell(self) -> (f32, f32, f32) {
        let k = match self {
            Self::A | Self::Ok => 0,
            Self::B | Self::Back => 1,
            Self::X => 2,
            Self::Y => 3,
            Self::Lb => 4,
            Self::Rb => 5,
            Self::Lt => 6,
            Self::Rt => 7,
            Self::Cross => 8,
            Self::Up => 9,
            Self::Down => 10,
            Self::West => 11,
            Self::East => 12,
            Self::Side => 13,
            Self::Tall => 14,
            Self::Select => 15,
            Self::Start => 16,
            Self::LeftStick => 17,
            Self::RightStick => 18,
            Self::LeftPress => 19,
            Self::RightPress => 20,
        };
        let (from, wide) = match self {
            Self::Lb | Self::Rb => (6., 84.),
            Self::Lt | Self::Rt => (13., 70.),
            Self::Select | Self::Start => (20., 56.),
            _ => (16., 64.),
        };
        (k as f32, from, wide)
    }
    /// O botão como o Bevy o conhece, para os que são um só.
    pub fn button(self) -> Option<GamepadButton> {
        use GamepadButton as B;
        Some(match self {
            Self::A => B::South,
            Self::B => B::East,
            Self::X => B::West,
            Self::Y => B::North,
            Self::Lb => B::LeftTrigger,
            Self::Rb => B::RightTrigger,
            Self::Lt => B::LeftTrigger2,
            Self::Rt => B::RightTrigger2,
            Self::Up => B::DPadUp,
            Self::Down => B::DPadDown,
            Self::West => B::DPadLeft,
            Self::East => B::DPadRight,
            Self::Select => B::Select,
            Self::Start => B::Start,
            Self::LeftPress => B::LeftThumb,
            Self::RightPress => B::RightThumb,
            _ => return None,
        })
    }
}

/// O botão como tecla de uma dica.
pub fn knob(b: Knob, gear: Gear) -> Vec<Key> {
    vec![Key::Pad(b.on(gear), gear)]
}

/// O pedaço da folha de um botão.
pub fn cut(b: Knob, gear: Gear) -> Rect {
    let row = match gear {
        Gear::Sony => 1.,
        Gear::Nintendo => 2.,
        _ => 0.,
    };
    let (k, from, wide) = b.cell();
    Rect::new(
        k * 96. + from,
        row * 64.,
        k * 96. + from + wide,
        (row + 1.) * 64.,
    )
}

/// O pedaço da folha desta tecla. O teclado e o toque não estão nela.
fn picture(key: Key) -> Option<Rect> {
    let mouse =
        |k: f32, from: f32, wide: f32| Rect::new(k * 96. + from, 192., k * 96. + from + wide, 256.);
    match key {
        Key::Pad(b, gear) => Some(cut(b, gear)),
        Key::Left => Some(mouse(0., 25., 46.)),
        Key::Right => Some(mouse(1., 25., 46.)),
        Key::Point => Some(mouse(3., 13., 70.)),
        Key::Cap(_) | Key::Spot(_) => None,
    }
}

/// A folha fica carregada, senão o primeiro botão de cada tela pisca vazio.
#[derive(Resource)]
struct Kept(#[allow(dead_code)] Handle<Image>);

pub fn plugin(app: &mut App) {
    app.add_systems(
        Startup,
        |mut commands: Commands, assets: Res<AssetServer>| {
            commands.insert_resource(Kept(assets.load(SHEET)));
        },
    )
    .add_systems(PostUpdate, write.before(bevy::ui::UiSystems::Prepare));
}

/// Uma ponta de dedo no lugar da tecla: toque aqui.
fn dab(ui: &mut Ui, base: Entity, top: Entity, size: f32) -> Entity {
    ui.cmd.entity(base).insert((
        Node {
            width: px(size),
            height: px(size),
            flex_shrink: 0.,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(color(INK).with_alpha(0.5)),
        BorderColor::all(color(CREAM)),
    ));
    ui.cmd.entity(top).insert(Node {
        width: px(size * 0.42),
        height: px(size * 0.42),
        border_radius: BorderRadius::MAX,
        ..default()
    });
    top
}

impl Key {
    /// Um botão de controle tem mais desenho que uma letra, e por cima do jogo precisa de
    /// um pouco mais de altura para se ler.
    pub fn tall(self, size: f32) -> f32 {
        if matches!(self, Self::Pad(..)) {
            size * 1.2
        } else {
            size
        }
    }
}

/// Uma tecla, com a altura dada. A do teclado é creme com a quina de baixo dourada. Os
/// botões de controle e de mouse são desenhos. Devolve a parte que afunda.
pub fn cap(ui: &mut Ui, parent: Entity, key: Key, size: f32) -> Entity {
    if let Some(rect) = picture(key) {
        let tall = size * 1.26;
        let node = Node {
            width: px(tall * rect.width() / rect.height()),
            height: px(tall),
            flex_shrink: 0.,
            ..default()
        };
        let image = ImageNode {
            rect: Some(rect),
            ..ImageNode::new(ui.assets.load(SHEET))
        };
        return ui
            .cmd
            .spawn((ChildOf(parent), node, image, Pickable::IGNORE))
            .id();
    }
    let base = ui
        .cmd
        .spawn((
            ChildOf(parent),
            Node {
                height: px(size + 3.),
                min_width: px(size),
                flex_shrink: 0.,
                padding: UiRect::bottom(px(3)),
                border: UiRect::all(px(1.5)),
                border_radius: BorderRadius::all(px(size * 0.26)),
                ..default()
            },
            BackgroundColor(color(0xb98d4c)),
            BorderColor::all(color(NAVY)),
            Pickable::IGNORE,
        ))
        .id();
    let top = ui
        .cmd
        .spawn((
            ChildOf(base),
            Node {
                flex_grow: 1.,
                min_width: px(size - 3.),
                height: percent(100),
                padding: UiRect::horizontal(px(size * 0.24)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(size * 0.2)),
                ..default()
            },
            BackgroundColor(color(CREAM)),
            Pickable::IGNORE,
        ))
        .id();
    let Key::Cap(text) = key else {
        return dab(ui, base, top, size);
    };
    let e = ui.label(top, 0., 0., text, size * 0.55, NAVY);
    let font = ui.font(16.).with_font_size(size * 0.55);
    ui.cmd
        .entity(e)
        .insert((Node::default(), font, Pickable::IGNORE));
    top
}

// ---------- frases com botões no meio ----------
/// Uma linha de texto com botões: `{E|RB} Conversar`. Entre chaves vem a tecla e, depois
/// da barra, o botão de controle. Com vírgula são vários.
#[derive(Component, Clone, Debug, Default, PartialEq)]
pub struct Rich {
    pub text: String,
    pub gear: Gear,
    pub size: f32,
    pub ink: u32,
}

/// Uma parte da frase.
#[derive(Debug, PartialEq)]
enum Bit<'a> {
    Text(&'a str),
    Keys(Vec<Key>),
}

/// As teclas que as frases podem citar.
const CAPS: [&str; 24] = [
    "WASD", "Setas", "Espaço", "Tab", "Esc", "Enter", "Del", "1", "2", "3", "4", "Q", "W", "E",
    "R", "T", "S", "A", "D", "F", "G", "H", "J", "K",
];
const MORE: [&str; 9] = ["L", "Z", "X", "C", "V", "B", "M", "P", "U"];

fn typed(name: &str) -> Option<Key> {
    match name {
        "esq" => return Some(Key::Left),
        "dir" => return Some(Key::Right),
        "mouse" => return Some(Key::Point),
        _ => {}
    }
    let all = CAPS.iter().chain(&MORE);
    all.copied().find(|c| *c == name).map(Key::Cap)
}

fn named(name: &str, gear: Gear) -> Option<Key> {
    let b = match name {
        "A" => Knob::A,
        "B" => Knob::B,
        "X" => Knob::X,
        "Y" => Knob::Y,
        "LB" => Knob::Lb,
        "RB" => Knob::Rb,
        "LT" => Knob::Lt,
        "RT" => Knob::Rt,
        "L" => Knob::LeftStick,
        "R" => Knob::RightStick,
        "L3" => Knob::LeftPress,
        "R3" => Knob::RightPress,
        "cima" => Knob::Up,
        "baixo" => Knob::Down,
        "esquerda" => Knob::West,
        "direita" => Knob::East,
        "lados" => Knob::Side,
        "cruz" => Knob::Cross,
        "select" => Knob::Select,
        "start" => Knob::Start,
        "ok" => Knob::Ok,
        "voltar" => Knob::Back,
        _ => return None,
    };
    Some(Key::Pad(b.on(gear), gear))
}

/// Só as teclas de uma dessas frases.
pub fn cited(text: &str, gear: Gear) -> Vec<Key> {
    let all = parse(text, gear).into_iter();
    all.flat_map(|b| match b {
        Bit::Keys(keys) => keys,
        Bit::Text(_) => vec![],
    })
    .collect()
}

fn parse(text: &str, gear: Gear) -> Vec<Bit<'_>> {
    let mut out = vec![];
    for (i, part) in text.split(['{', '}']).enumerate() {
        if i % 2 == 0 {
            if !part.trim().is_empty() {
                out.push(Bit::Text(part.trim()));
            }
            continue;
        }
        let (keys, pad) = part.split_once('|').unwrap_or((part, part));
        let find = |n: &str| {
            if gear.pad() { named(n, gear) } else { typed(n) }
        };
        let side = if gear.pad() { pad } else { keys };
        let list: Vec<Key> = side.split(',').filter_map(|n| find(n.trim())).collect();
        debug_assert!(!list.is_empty() || side.is_empty(), "teclas em {text}");
        out.push(Bit::Keys(list));
    }
    out
}

/// Escreve de novo as frases que mudaram.
fn write(mut ui: Ui, lines: Query<(Entity, &Rich), Changed<Rich>>) {
    for (e, line) in &lines {
        ui.cmd.entity(e).despawn_related::<Children>();
        for bit in parse(&line.text, line.gear) {
            match bit {
                Bit::Text(text) => {
                    let glued = text.starts_with(['.', ',', ';', ':', ')']);
                    let e = word(&mut ui, e, text, line.size, line.ink, false);
                    if glued {
                        ui.cmd.entity(e).insert(Node {
                            margin: UiRect::left(px(line.size * -0.4)),
                            ..default()
                        });
                    }
                }
                Bit::Keys(keys) => {
                    let hold = row(&mut ui, e, 3.);
                    for key in keys {
                        cap(&mut ui, hold, key, line.size * 1.3);
                    }
                }
            }
        }
    }
}

impl Rich {
    pub fn new(text: &str, gear: Gear, size: f32, ink: u32) -> Self {
        Self {
            text: text.into(),
            gear,
            size,
            ink,
        }
    }
    /// Muda a frase, se ela for outra.
    pub fn say(this: &mut Mut<Self>, text: &str, gear: Gear) {
        if this.text != text || this.gear != gear {
            this.text = text.into();
            this.gear = gear;
        }
    }
}

/// Uma dessas frases num lugar da tela. Para mudá-la depois, [`Rich::say`].
pub fn rich(ui: &mut Ui, parent: Entity, node: Node, line: Rich) -> Entity {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(line.size * 0.45),
        ..node
    };
    ui.cmd
        .spawn((ChildOf(parent), node, line, Pickable::IGNORE))
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PADS: [Gear; 3] = [Gear::Xbox, Gear::Sony, Gear::Nintendo];

    #[test]
    fn each_pad_has_its_own_drawing_of_every_button() {
        use Knob::*;
        let all = [
            A, B, X, Y, Lb, Rb, Lt, Rt, Cross, Up, Down, West, East, Side, Tall, Select, Start,
            LeftStick, RightStick, LeftPress, RightPress,
        ];
        let mut seen: Vec<Rect> = vec![];
        for gear in PADS {
            for b in all {
                let r = cut(b, gear);
                assert!(!seen.contains(&r), "{b:?} em {gear:?}");
                assert!(r.max.x <= 2016. && r.max.y <= 192.);
                seen.push(r);
            }
        }
    }

    #[test]
    fn nintendo_confirms_with_the_button_on_the_right() {
        for gear in PADS {
            let [ok, back] = [Knob::Ok, Knob::Back].map(|b| b.on(gear));
            assert_ne!(ok, back);
            assert_eq!(ok == Knob::B, gear == Gear::Nintendo);
            assert_eq!(ok.button(), Some(gear.ok()));
            assert_eq!(back.button(), Some(gear.back()));
        }
    }

    #[test]
    fn a_line_shows_the_button_of_the_device_in_use() {
        let line = "Abra a Oficina com {Tab|select}.";
        assert_eq!(
            parse(line, Gear::Keys),
            [
                Bit::Text("Abra a Oficina com"),
                Bit::Keys(vec![Key::Cap("Tab")]),
                Bit::Text("."),
            ]
        );
        for gear in PADS {
            let all = parse(line, gear);
            assert_eq!(all[1], Bit::Keys(vec![Key::Pad(Knob::Select, gear)]));
        }
        let both = parse("{J,esq|RT} Martelo", Gear::Keys);
        assert_eq!(both[0], Bit::Keys(vec![Key::Cap("J"), Key::Left]));
    }
}
