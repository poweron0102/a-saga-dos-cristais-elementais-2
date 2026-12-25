//! Peças pequenas da interface do prólogo: teclas, textos com sombra e o pincel que
//! muda o que já está na tela sem refazer nada à toa.
use super::pics::{Pic, Studio};
use crate::game::{
    rules::{MINE, RUDEUS},
    ui::{CREAM, INK, NAVY, Ui, rect},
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
    Left,
    Right,
}

/// O que cada tecla faz, para as dicas falarem a língua do aparelho em uso.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Deed {
    Walk,
    Sway,
    Hammer,
    Guard,
    Dodge,
    Ask(usize),
    Cast(usize),
    Summon(usize),
    Mount,
    Recall,
    Swap,
    Heal,
    Bench,
    Skip,
    Spin,
    Cancel,
}

const NUMBERS: [&str; 4] = ["1", "2", "3", "4"];
const LETTERS: [&str; 4] = ["Z", "X", "C", "V"];
const ARROWS: [&str; 4] = ["←", "↑", "→", "↓"];

pub fn keys(deed: Deed, who: usize, pad: bool) -> Vec<Key> {
    use Key::*;
    let all = |list: &[&'static str]| list.iter().copied().map(Cap).collect::<Vec<_>>();
    if pad {
        return match deed {
            Deed::Walk | Deed::Sway => all(&["L"]),
            Deed::Hammer => all(&["RT"]),
            Deed::Guard | Deed::Cancel => all(&["LT"]),
            Deed::Dodge => all(&["A"]),
            Deed::Ask(i) => all(&["RB", ARROWS[i]]),
            Deed::Cast(i) => all(&[["RT", "LT", "B", "Y"][i]]),
            Deed::Summon(i) => all(&[ARROWS[i]]),
            Deed::Mount => all(&["R3"]),
            Deed::Recall => all(&["B"]),
            Deed::Swap => all(&["LB"]),
            Deed::Heal => all(&["L3"]),
            Deed::Bench => all(&["Select"]),
            Deed::Skip => all(&["X"]),
            Deed::Spin => all(&["RB"]),
        };
    }
    match deed {
        Deed::Walk => all(&["W", "A", "S", "D"]),
        Deed::Sway => all(&["A", "D"]),
        Deed::Hammer => vec![Left],
        Deed::Guard | Deed::Cancel => vec![Right],
        Deed::Dodge => all(&["Espaço"]),
        Deed::Ask(i) => all(&[LETTERS[i]]),
        Deed::Cast(i) => match i {
            0 => vec![Left],
            1 => vec![Right],
            2 if who == RUDEUS => all(&["C"]),
            2 => all(&["E"]),
            _ => all(&["R"]),
        },
        Deed::Summon(i) => all(&[NUMBERS[i]]),
        Deed::Mount if who == MINE => all(&["C"]),
        Deed::Mount => all(&["E"]),
        Deed::Recall => all(&["G"]),
        Deed::Swap => all(&["F"]),
        Deed::Heal => all(&["H"]),
        Deed::Bench => all(&["Tab"]),
        Deed::Skip => all(&["Enter"]),
        Deed::Spin => all(&["R"]),
    }
}

/// Tecla creme com a quina de baixo dourada. Devolve o topo, que afunda.
pub fn cap(ui: &mut Ui, studio: &Studio, parent: Entity, key: Key, size: f32) -> Entity {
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
    };
    let node = Node {
        width: px(size * 0.58),
        height: px(size * 0.76),
        ..default()
    };
    studio.pic(ui, top, node, Pic::File(file));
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
                width: px(1280),
                height: px(720),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    (top, inside)
}

/// Do mapa para a tela de 1280 × 720.
pub struct Sight<'a> {
    pub camera: &'a Camera,
    pub eye: &'a GlobalTransform,
}

impl Sight<'_> {
    pub fn at(&self, p: Vec3) -> Vec2 {
        let size = self
            .camera
            .logical_viewport_size()
            .unwrap_or(Vec2::new(1280., 720.));
        let k = (size.x / 1280.).min(size.y / 720.).max(0.01);
        self.camera
            .world_to_viewport(self.eye, p)
            .map_or(Vec2::splat(-9999.), |q| {
                (q - size / 2.) / k + Vec2::new(640., 360.)
            })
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
