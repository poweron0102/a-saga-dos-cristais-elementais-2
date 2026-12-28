//! Peças pequenas da interface do prólogo: teclas, textos com sombra e o pincel que
//! muda o que já está na tela sem refazer nada à toa.
use super::{
    hands::{Gear, Hands},
    touch::Spot,
};
use crate::game::{
    lang::t,
    prologue::game::Game,
    rules::{MINE, RUDEUS},
    ui::{CREAM, INK, NAVY, Screen, Ui, rect},
    visuals::art::color,
};
use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    ui::{AngularColorStop, BackgroundGradient, BorderGradient, ConicGradient, UiPosition},
};
use std::f32::consts::TAU;

/// Muda propriedades de nós já criados. Só marca como mudado o que mudou mesmo.
#[derive(SystemParam)]
pub struct Brush<'w, 's> {
    nodes: Query<'w, 's, &'static mut Node>,
    turns: Query<'w, 's, &'static mut UiTransform>,
    views: Query<'w, 's, &'static mut Visibility, With<Node>>,
    texts: Query<'w, 's, &'static mut Text>,
    spans: Query<'w, 's, &'static mut TextSpan>,
    inks: Query<'w, 's, &'static mut TextColor>,
    pics: Query<'w, 's, &'static mut ImageNode>,
    fills: Query<'w, 's, &'static mut BackgroundColor>,
    borders: Query<'w, 's, &'static mut BorderColor>,
    rings: Query<'w, 's, &'static mut BorderGradient>,
    pies: Query<'w, 's, &'static mut BackgroundGradient>,
}

impl Brush<'_, '_> {
    pub fn show(&mut self, e: Entity, on: bool) {
        if let Ok(mut v) = self.views.get_mut(e) {
            v.set_if_neq(if on {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
    pub fn node(&mut self, e: Entity, f: impl FnOnce(&mut Node)) {
        if let Ok(mut n) = self.nodes.get_mut(e) {
            let mut next = n.clone();
            f(&mut next);
            n.set_if_neq(next);
        }
    }
    pub fn place(&mut self, e: Entity, by: Vec2, scale: f32, angle: f32) {
        if let Ok(mut t) = self.turns.get_mut(e) {
            t.set_if_neq(UiTransform {
                translation: Val2::px(by.x, by.y),
                scale: Vec2::splat(scale),
                rotation: Rot2::radians(angle),
            });
        }
    }
    pub fn text(&mut self, e: Entity, value: &str) {
        if let Ok(mut t) = self.texts.get_mut(e)
            && t.0 != value
        {
            t.0 = value.into();
        }
    }
    pub fn span(&mut self, e: Entity, value: &str) {
        if let Ok(mut t) = self.spans.get_mut(e)
            && t.0 != value
        {
            t.0 = value.into();
        }
    }
    pub fn ink(&mut self, e: Entity, c: Color) {
        if let Ok(mut t) = self.inks.get_mut(e) {
            t.set_if_neq(TextColor(c));
        }
    }
    pub fn tint(&mut self, e: Entity, c: Color) {
        if let Ok(mut i) = self.pics.get_mut(e)
            && i.color != c
        {
            i.color = c;
        }
    }
    pub fn image(&mut self, e: Entity, next: ImageNode) {
        if let Ok(mut i) = self.pics.get_mut(e)
            && (i.image != next.image || i.rect != next.rect)
        {
            *i = next;
        }
    }
    pub fn fill(&mut self, e: Entity, c: Color) {
        if let Ok(mut b) = self.fills.get_mut(e) {
            b.set_if_neq(BackgroundColor(c));
        }
    }
    pub fn border(&mut self, e: Entity, c: Color) {
        if let Ok(mut b) = self.borders.get_mut(e) {
            b.set_if_neq(BorderColor::all(c));
        }
    }
    pub fn wide(&mut self, e: Entity, part: f32) {
        let want = percent(part.clamp(0., 1.) * 100.);
        if let Ok(mut n) = self.nodes.get_mut(e)
            && n.width != want
        {
            n.width = want;
        }
    }
    pub fn ring(&mut self, e: Entity, start: f32, stops: &[(f32, Color)]) {
        if let Ok(mut b) = self.rings.get_mut(e) {
            let next = BorderGradient::from(pie(start, stops));
            b.set_if_neq(next);
        }
    }
    pub fn pie(&mut self, e: Entity, stops: &[(f32, Color)]) {
        if let Ok(mut b) = self.pies.get_mut(e) {
            b.set_if_neq(BackgroundGradient::from(pie(0., stops)));
        }
    }
}

/// Fatias de cor lisa. Cada uma vai até a fração dada da volta.
pub fn pie(start: f32, stops: &[(f32, Color)]) -> ConicGradient {
    let mut from = 0.;
    let mut all = vec![];
    for (to, c) in stops {
        let to = (to * TAU).max(from);
        all.push(AngularColorStop::new(*c, from));
        all.push(AngularColorStop::new(*c, to));
        from = to;
    }
    ConicGradient::new(UiPosition::CENTER, all).with_start(start)
}

// ---------- teclas ----------
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    Cap(&'static str),
    /// Os botões do mouse.
    Left,
    Right,
    /// Um desenho no lugar do nome, para os botões do PlayStation.
    Sign(&'static str),
    /// Um botão que está na própria tela.
    Spot(Spot),
}

/// O que cada tecla faz, para as dicas falarem a língua do aparelho em uso.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    Walk,
    Sway,
    Aim,
    Hammer,
    Guard,
    Dodge,
    /// Pedir esta magia à Mine.
    Ask(usize),
    Cast(usize),
    /// Segurar e soltar: chamar esta máquina.
    Summon(usize),
    /// Escolher o que se pede ao parceiro: a magia dela ou a máquina dele.
    Pick,
    /// O Rudeus passa para a máquina seguinte.
    Next,
    Mount,
    Recall,
    Swap,
    Heal,
    HealAlly,
    Bench,
    Skip,
    Spin,
    Cancel,
    /// Ver os comandos.
    See,
    Pause,
}

impl Deed {
    /// Precisa segurar o botão, e não só tocar?
    pub fn holds(self, gear: Gear) -> bool {
        match self {
            Self::HealAlly | Self::See | Self::Summon(_) => true,
            Self::Recall => gear.pad(),
            _ => false,
        }
    }
}

/// De quem são os comandos e com o que se joga. Muda o nome e o lugar de cada tecla.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seat {
    pub who: usize,
    pub gear: Gear,
    pub coop: bool,
    /// Está numa máquina.
    pub rides: bool,
    /// Um jogador só, com os dois no mesmo carro ou na fuga: ele dirige e lança.
    pub crew: bool,
    /// A máquina e a magia escolhidas no direcional.
    pub pick: [usize; 2],
}

impl Seat {
    pub fn of(g: &Game, hands: &Hands, who: usize) -> Self {
        let solo = !g.coop;
        Self {
            who,
            gear: hands.gear(who),
            coop: g.coop,
            rides: g.world.heroes[who].ride.is_some(),
            crew: solo && (g.rider_casts() || g.world.fleeing),
            pick: g.pick,
        }
    }
    /// Lança magia com os próprios botões?
    pub fn casts(&self) -> bool {
        self.who == MINE || self.crew
    }
    /// Pede magia à Mine?
    pub fn asks(&self) -> bool {
        self.who == RUDEUS && !self.coop && !self.crew
    }
    /// Chama máquina?
    pub fn builds(&self) -> bool {
        !self.rides && (self.who == RUDEUS || !self.coop)
    }
}

const NUMBERS: [&str; 4] = ["1", "2", "3", "4"];
const LETTERS: [&str; 4] = ["Z", "X", "C", "V"];

/// As teclas de uma ação, para quem está neste lugar. Vazio quando a ação não existe
/// ali. É o par de `input::keyboard` e `input::gamepad`: mudou lá, muda aqui.
pub fn keys(deed: Deed, s: &Seat) -> Vec<Key> {
    let rudeus = s.who == RUDEUS;
    let solo = !s.coop;
    let on = match deed {
        Deed::Hammer | Deed::Guard => rudeus && !s.rides,
        Deed::Dodge => !s.rides,
        Deed::Ask(_) => s.asks(),
        Deed::Cast(_) => s.casts(),
        Deed::Summon(_) => s.builds(),
        Deed::Pick => s.gear.pad() && solo && !s.rides,
        Deed::Next => s.gear.pad() && rudeus && !s.rides,
        Deed::Recall => rudeus || solo && !s.gear.pad(),
        Deed::Swap => solo,
        Deed::Sway => rudeus || solo,
        _ => true,
    };
    if !on {
        return vec![];
    }
    match s.gear {
        Gear::Keys => typed(deed, s),
        Gear::Touch => tapped(deed, s),
        gear => padded(deed, s, gear == Gear::Sony),
    }
}

/// Os botões da tela. É também o que decide quais aparecem.
fn tapped(deed: Deed, s: &Seat) -> Vec<Key> {
    // A primeira magia de quem lança é o botão grande.
    let spell = |i| if i == 0 { Spot::Main } else { Spot::Spell(i) };
    let spot = match deed {
        Deed::Walk | Deed::Sway => Spot::Stick,
        Deed::Hammer => Spot::Main,
        Deed::Guard => Spot::Shield,
        Deed::Dodge => Spot::Dodge,
        Deed::Cast(i) => spell(i),
        // No volante não há martelo, e o botão grande sobra para o pedido.
        Deed::Ask(i) if s.rides => spell(i),
        Deed::Ask(i) => Spot::Spell(i),
        Deed::Summon(i) => Spot::Machine(i),
        Deed::Mount if s.rides => Spot::Dodge,
        Deed::Mount => Spot::Board,
        Deed::Swap => Spot::Mate,
        Deed::Heal | Deed::HealAlly => Spot::Heal,
        Deed::Bench => Spot::Book,
        Deed::Skip => Spot::Talk,
        Deed::Spin => Spot::Spin,
        Deed::Cancel => Spot::Cancel,
        Deed::See => Spot::Face,
        Deed::Pause => Spot::Pause,
        // Mira-se arrastando o botão, e a máquina se recolhe tocando na casa dela.
        Deed::Aim | Deed::Pick | Deed::Next | Deed::Recall => return vec![],
    };
    vec![Key::Spot(spot)]
}

fn typed(deed: Deed, s: &Seat) -> Vec<Key> {
    use Key::*;
    let all = |list: &[&'static str]| list.iter().copied().map(Cap).collect::<Vec<_>>();
    let rudeus = s.who == RUDEUS;
    let casts = |i: usize| match i {
        0 => vec![Left],
        1 => vec![Right],
        2 if rudeus || s.rides => all(&["C"]),
        2 => all(&["E"]),
        _ => all(&["R"]),
    };
    match deed {
        Deed::Walk => all(&["W", "A", "S", "D"]),
        Deed::Sway => all(&["A", "D"]),
        Deed::Aim | Deed::Pick | Deed::Next => vec![],
        Deed::Hammer => vec![Left],
        Deed::Guard | Deed::Cancel => vec![Right],
        Deed::Dodge => all(&[t!("tecla.espaco")]),
        Deed::Ask(i) if s.rides => casts(i),
        Deed::Ask(i) => all(&[LETTERS[i]]),
        Deed::Cast(i) => casts(i),
        Deed::Summon(i) => all(&[NUMBERS[i]]),
        Deed::Mount if rudeus || s.rides => all(&["E"]),
        Deed::Mount => all(&["C"]),
        Deed::Recall => all(&["G"]),
        Deed::Swap => all(&["F"]),
        Deed::Heal | Deed::HealAlly => all(&["H"]),
        Deed::Bench => all(&["Tab"]),
        Deed::Skip => all(&["Enter"]),
        Deed::Spin => all(&["R"]),
        Deed::See => all(&["Q"]),
        Deed::Pause => all(&["Esc"]),
    }
}

/// Os botões do controle, com o nome que têm em cada um.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Knob {
    A,
    B,
    X,
    Y,
    Lb,
    Rb,
    Lt,
    Rt,
    Up,
    Down,
    Side,
    Select,
    Start,
    LeftStick,
    RightStick,
}

pub fn knob(b: Knob, sony: bool) -> Vec<Key> {
    use Knob::*;
    let name = |xbox, other| vec![Key::Cap(if sony { other } else { xbox })];
    let face = |xbox, file| {
        vec![if sony {
            Key::Sign(file)
        } else {
            Key::Cap(xbox)
        }]
    };
    match b {
        A => face("A", "ps_xis"),
        B => face("B", "ps_bola"),
        X => face("X", "ps_quadrado"),
        Y => face("Y", "ps_triangulo"),
        Lb => name("LB", "L1"),
        Rb => name("RB", "R1"),
        Lt => name("LT", "L2"),
        Rt => name("RT", "R2"),
        Up => name("↑", "↑"),
        Down => name("↓", "↓"),
        Side => vec![Key::Cap("←"), Key::Cap("→")],
        Select => name("Select", "Create"),
        Start => name("Start", "Options"),
        LeftStick => name("LS", "L"),
        RightStick => name("RS", "R"),
    }
}

fn padded(deed: Deed, s: &Seat, sony: bool) -> Vec<Key> {
    use Knob::*;
    let spells = [Rt, Lt, Rb, Lb];
    let b = match deed {
        Deed::Walk | Deed::Sway => LeftStick,
        Deed::Aim => RightStick,
        Deed::Hammer => Rt,
        Deed::Guard => Lt,
        Deed::Dodge => A,
        Deed::Cast(i) => spells[i],
        Deed::Ask(i) if s.rides => spells[i],
        // Só o escolhido tem botão.
        Deed::Ask(i) if i == s.pick[MINE] => Down,
        Deed::Summon(i) if i == s.pick[RUDEUS] => {
            if s.who == RUDEUS {
                Rb
            } else {
                Down
            }
        }
        Deed::Ask(_) | Deed::Summon(_) => return vec![],
        Deed::Pick => Side,
        Deed::Next => Lb,
        Deed::Mount | Deed::Recall | Deed::Spin => X,
        Deed::Swap => Y,
        Deed::Heal | Deed::HealAlly | Deed::Cancel => B,
        Deed::Bench => Select,
        Deed::Skip => Down,
        Deed::See => Up,
        Deed::Pause => Start,
    };
    knob(b, sony)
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

/// Tecla creme com a quina de baixo dourada. Devolve o topo, que afunda.
pub fn cap(ui: &mut Ui, parent: Entity, key: Key, size: f32) -> Entity {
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
        ))
        .id();
    let file = match key {
        Key::Cap(text) => {
            let e = ui.label(top, 0., 0., text, size * 0.55, NAVY);
            let font = ui.font(16.).with_font_size(size * 0.55);
            ui.cmd.entity(e).insert((Node::default(), font));
            return top;
        }
        Key::Left => "mouse_e",
        Key::Right => "mouse_d",
        Key::Sign(file) => file,
        Key::Spot(_) => return dab(ui, base, top, size),
    };
    let node = Node {
        width: px(size
            * if matches!(key, Key::Sign(_)) {
                0.62
            } else {
                0.58
            }),
        height: px(size
            * if matches!(key, Key::Sign(_)) {
                0.62
            } else {
                0.76
            }),
        ..default()
    };
    let image = ImageNode::new(ui.assets.load(format!("ui/hud/{file}.png")));
    ui.cmd.spawn((ChildOf(top), node, image, Pickable::IGNORE));
    top
}

/// Fileira que se ajeita ao conteúdo, para ícones e teclas lado a lado.
pub fn row(ui: &mut Ui, parent: Entity, gap: f32) -> Entity {
    ui.cmd
        .spawn((
            ChildOf(parent),
            Node {
                align_items: AlignItems::Center,
                column_gap: px(gap),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// Texto que participa da fileira, com sombra para ler em cima do mapa.
pub fn word(ui: &mut Ui, parent: Entity, text: &str, size: f32, c: u32, serif: bool) -> Entity {
    let e = ui.label(parent, 0., 0., text, size, c);
    let mut font = ui.font(if serif { 40. } else { size });
    font.font_size = FontSize::Px(size);
    ui.cmd
        .entity(e)
        .insert((Node::default(), font, shadow(), Pickable::IGNORE));
    e
}

/// Texto no meio da largura do pai, que o mouse atravessa.
pub fn caption(ui: &mut Ui, parent: Entity, y: f32, text: &str, size: f32, c: u32) -> Entity {
    let hold = ui
        .cmd
        .spawn((
            ChildOf(parent),
            Node {
                position_type: PositionType::Absolute,
                top: px(y),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let e = ui.label(hold, 0., 0., text, size, c);
    ui.cmd.entity(e).insert((Node::default(), Pickable::IGNORE));
    e
}

pub fn shadow() -> TextShadow {
    TextShadow {
        offset: Vec2::new(0., 1.6),
        color: color(INK).with_alpha(0.95),
    }
}

/// Tela de 1280 × 720 no meio da janela. Devolve o nó de fora, que é o que se apaga,
/// e o de dentro, onde as coisas entram.
pub fn sheet(ui: &mut Ui, z: i32) -> (Entity, Entity) {
    layer(ui, z, px(1280), px(720))
}

/// O mesmo com a janela inteira por dentro, para o que se prende às bordas.
pub fn wide(ui: &mut Ui, z: i32) -> (Entity, Entity) {
    layer(ui, z, percent(100), percent(100))
}

fn layer(ui: &mut Ui, z: i32, width: Val, height: Val) -> (Entity, Entity) {
    let top = ui
        .cmd
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            GlobalZIndex(z),
            Pickable::IGNORE,
        ))
        .id();
    let inside = ui
        .cmd
        .spawn((
            ChildOf(top),
            Node {
                width,
                height,
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    (top, inside)
}

/// Lugar no meio da largura, seja ela qual for.
pub fn centered(y: f32, w: f32, h: f32) -> Node {
    Node {
        left: percent(50),
        margin: UiRect::left(px(-w / 2.)),
        ..rect(0., y, w, h)
    }
}

/// Do mapa para a tela, em unidades da interface.
pub struct Sight<'a> {
    pub camera: &'a Camera,
    pub eye: &'a GlobalTransform,
}

impl Sight<'_> {
    pub fn at(&self, p: Vec3) -> Vec2 {
        let size = self.camera.logical_viewport_size();
        let zoom = Screen::zoom(size.unwrap_or(Screen::BOX));
        self.camera
            .world_to_viewport(self.eye, p)
            .map_or(Vec2::splat(-9999.), |q| q / zoom)
    }
}

pub fn over(at: Vec2, x: f32, y: f32, w: f32, h: f32) -> bool {
    at.x >= x && at.y >= y && at.x < x + w && at.y < y + h
}

/// Nó solto no canto, para o que se move por [`Brush::place`].
pub fn loose(ui: &mut Ui, parent: Entity, w: f32, h: f32) -> Entity {
    ui.cmd
        .spawn((
            ChildOf(parent),
            rect(0., 0., w, h),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id()
}

/// Verde inteiro, amarelo na metade, vermelho no fim.
pub fn health_ink(k: f32) -> Color {
    color(if k > 0.6 {
        0x7ddc6a
    } else if k > 0.35 {
        0xffc64a
    } else {
        0xff5a45
    })
}
pub fn metal_ink(k: f32) -> Color {
    color(if k > 0.6 {
        0x7af0c0
    } else if k > 0.3 {
        0xffc64a
    } else {
        0xff5a45
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tudo o que existe, para conferir a tabela inteira.
    fn deeds() -> Vec<Deed> {
        use Deed::*;
        let four = (0..4).flat_map(|i| [Ask(i), Cast(i), Summon(i)]);
        [
            Walk, Aim, Hammer, Guard, Dodge, Pick, Next, Mount, Swap, Heal, Bench, See, Pause,
        ]
        .into_iter()
        .chain(four)
        .collect()
    }

    fn seats(gear: Gear) -> Vec<Seat> {
        let mut all = vec![];
        for who in [RUDEUS, MINE] {
            for (coop, rides, crew) in [
                (false, false, false),
                (false, true, false),
                (false, true, true),
                (true, false, false),
                (true, true, false),
            ] {
                all.push(Seat {
                    who,
                    gear,
                    coop,
                    rides,
                    crew,
                    pick: [1, 2],
                });
            }
        }
        all
    }

    #[test]
    fn no_button_does_two_things_at_once() {
        for gear in [Gear::Keys, Gear::Xbox, Gear::Sony, Gear::Touch] {
            for s in seats(gear) {
                let mut used: Vec<(Vec<Key>, Deed)> = vec![];
                for d in deeds() {
                    let k = keys(d, &s);
                    if k.is_empty() {
                        continue;
                    }
                    let same = used.iter().find(|u| u.0 == k);
                    assert!(
                        same.is_none(),
                        "{s:?}: {d:?} e {:?} em {k:?}",
                        same.unwrap().1
                    );
                    used.push((k, d));
                }
            }
        }
    }

    #[test]
    fn each_one_only_sees_the_own_commands() {
        let at = |who, coop, rides, crew| Seat {
            who,
            gear: Gear::Xbox,
            coop,
            rides,
            crew,
            pick: [1, 2],
        };
        let none = |d, s: &Seat| assert_eq!(keys(d, s), vec![], "{d:?} {s:?}");
        // A dois ninguém pede nada, nem troca de herói.
        for who in [RUDEUS, MINE] {
            let s = at(who, true, false, false);
            for d in [Deed::Ask(2), Deed::Pick, Deed::Swap] {
                none(d, &s);
            }
        }
        none(Deed::Summon(1), &at(MINE, true, false, false));
        none(Deed::Hammer, &at(MINE, false, false, false));
        none(Deed::Cast(0), &at(RUDEUS, false, false, false));
        none(Deed::Cast(0), &at(RUDEUS, true, true, false));
        // Sozinho no controle, só o escolhido tem botão.
        let him = at(RUDEUS, false, false, false);
        assert_eq!(keys(Deed::Ask(2), &him), vec![Key::Cap("↓")]);
        none(Deed::Ask(0), &him);
        assert_eq!(keys(Deed::Summon(1), &him), vec![Key::Cap("RB")]);
        let her = at(MINE, false, false, false);
        assert_eq!(keys(Deed::Summon(1), &her), vec![Key::Cap("↓")]);
        // No carro, os dois têm os mesmos botões.
        for i in 0..4 {
            let k = [RUDEUS, MINE].map(|w| keys(Deed::Cast(i), &at(w, false, true, true)));
            assert_eq!(k[0], k[1]);
        }
        let typed = |who| Seat {
            gear: Gear::Keys,
            ..at(who, false, true, true)
        };
        for d in [Deed::Cast(2), Deed::Mount, Deed::Walk] {
            assert_eq!(keys(d, &typed(RUDEUS)), keys(d, &typed(MINE)));
        }
    }
}
