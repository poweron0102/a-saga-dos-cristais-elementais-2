//! Interface: menus, HUD, cenas, vila, Oficina e Grimório. Projetada em
//! 1280 × 720 e escalada para a janela.
mod config;
mod hud;
pub mod menu;
pub mod options;
mod panels;
mod story;
use super::{
    GameState, PlayState, heroes::HeroId, intent::ControlMode, persistence::Loadout, tutorial::Run,
    visuals::art::color,
};
use bevy::{ecs::system::SystemParam, input::InputSystems, prelude::*, ui::ColorStop};

pub const CREAM: u32 = 0xfff2d8;
pub const GOLD: u32 = 0xf7c576;
pub const MINT: u32 = 0x78eddb;
pub const MUTED: u32 = 0xb9c9dc;
pub const NAVY: u32 = 0x101a2b;
pub const INK: u32 = 0x070f1e;
pub const PINK: u32 = 0xff98c5;
pub const LINE: u32 = 0x344358;
pub const RED: u32 = 0xff786e;
pub const SELECTED: u32 = 0x35303a;

pub struct InterfacePlugin;
impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Focus>()
            .init_resource::<Nav>()
            .init_resource::<Device>()
            .insert_resource(Loadout::load())
            .add_systems(PreUpdate, navigate.after(InputSystems))
            .add_systems(Update, (scale, highlight, clicks))
            .add_systems(OnEnter(GameState::Playing), hud::spawn)
            .add_systems(Update, hud::refresh.run_if(in_state(GameState::Playing)))
            .add_plugins((
                config::ConfigPlugin,
                menu::plugin,
                options::plugin,
                panels::plugin,
                story::plugin,
            ));
    }
}

pub(super) fn scale(mut scale: ResMut<UiScale>, window: Single<&Window>) {
    let size = (window.width() / 1280.)
        .min(window.height() / 720.)
        .max(0.25);
    if scale.0 != size {
        scale.0 = size;
    }
}

/// Comandos de menu deste quadro, já unificados entre teclado e controles.
#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub struct Nav {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    pub ok: bool,
    pub back: bool,
}

/// Verdadeiro quando o último comando veio de um controle.
#[derive(Resource, Default, PartialEq)]
pub struct Device(pub bool);

/// Item em foco em cada tela aberta. Só a de cima recebe comandos.
#[derive(Resource, Default)]
pub struct Focus {
    levels: Vec<(usize, usize)>,
    pub click: bool,
}

impl Focus {
    /// Abre uma tela na profundidade dada, com `count` itens.
    pub fn open(&mut self, depth: usize, count: usize, at: usize) {
        self.levels.truncate(depth - 1);
        while self.levels.len() < depth - 1 {
            self.levels.push((0, 1));
        }
        self.levels.push((at.min(count.max(1) - 1), count.max(1)));
        self.click = false;
    }
    pub fn close(&mut self, depth: usize) {
        self.levels.truncate(depth - 1);
        self.click = false;
    }
    pub fn at(&self, depth: usize) -> usize {
        self.levels.get(depth - 1).map_or(0, |l| l.0)
    }
    pub fn active(&self, depth: usize) -> bool {
        self.levels.len() == depth
    }
}

/// Linha selecionável: profundidade da tela e índice.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct Item(pub usize, pub usize);

fn navigate(
    keys: Res<ButtonInput<KeyCode>>,
    clicks: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    mut nav: ResMut<Nav>,
    mut focus: ResMut<Focus>,
    mut device: ResMut<Device>,
) {
    use GamepadButton as B;
    use KeyCode as K;
    let pad = |b| pads.iter().any(|p| p.just_pressed(b));
    let next = Nav {
        up: keys.any_just_pressed([K::KeyW, K::ArrowUp]) || pad(B::DPadUp),
        down: keys.any_just_pressed([K::KeyS, K::ArrowDown]) || pad(B::DPadDown),
        left: keys.any_just_pressed([K::KeyA, K::ArrowLeft]) || pad(B::DPadLeft),
        right: keys.any_just_pressed([K::KeyD, K::ArrowRight]) || pad(B::DPadRight),
        ok: keys.any_just_pressed([K::Enter, K::Space, K::KeyE]) || pad(B::South),
        back: keys.just_pressed(K::Escape) || pad(B::East),
    };
    nav.set_if_neq(next);
    if pads.iter().any(|p| p.get_just_pressed().next().is_some()) {
        device.set_if_neq(Device(true));
    } else if keys.get_just_pressed().next().is_some() || clicks.get_just_pressed().next().is_some()
    {
        device.set_if_neq(Device(false));
    }
    if next.up != next.down
        && let Some((at, count)) = focus.levels.last_mut()
    {
        *at = (*at + if next.down { 1 } else { *count - 1 }) % *count;
    }
}

type Row<'a> = (&'a Item, &'a mut BackgroundColor, &'a mut BorderColor);

fn highlight(focus: Res<Focus>, mut rows: Query<Row>, fresh: Query<(), Added<Item>>) {
    if !focus.is_changed() && fresh.is_empty() {
        return;
    }
    for (item, mut bg, mut border) in &mut rows {
        let on = focus.levels.get(item.0 - 1).is_some_and(|l| l.0 == item.1);
        bg.set_if_neq(BackgroundColor(
            color(if on { SELECTED } else { NAVY }).with_alpha(0.96),
        ));
        border.set_if_neq(BorderColor::all(color(if on { GOLD } else { LINE })));
    }
}

/// Som discreto ao mudar o foco e ao confirmar.
fn clicks(
    nav: Res<Nav>,
    focus: Res<Focus>,
    mut speaker: super::sound::Speaker,
    mut last: Local<Option<(usize, usize)>>,
) {
    let now = focus.levels.last().map(|l| (focus.levels.len(), l.0));
    if let (Some(a), Some(b)) = (*last, now)
        && a.0 == b.0
        && a.1 != b.1
    {
        speaker.play("foco", 0.22);
    }
    if now.is_some() && nav.is_changed() && nav.ok {
        speaker.play("confirmar", 0.26);
    }
    *last = now;
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        width: px(w),
        height: px(h),
        ..default()
    }
}

#[derive(SystemParam)]
pub struct Ui<'w, 's> {
    pub cmd: Commands<'w, 's>,
    pub assets: Res<'w, AssetServer>,
}

impl Ui<'_, '_> {
    pub fn frame(&mut self, scope: impl Bundle, z: i32) -> Entity {
        let root = self
            .cmd
            .spawn((
                scope,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                GlobalZIndex(z),
            ))
            .id();
        self.cmd
            .spawn((
                ChildOf(root),
                Node {
                    width: px(1280),
                    height: px(720),
                    flex_shrink: 0.,
                    ..default()
                },
            ))
            .id()
    }

    /// Escurece a janela inteira, também fora da área de 16:9.
    pub fn veil(&mut self, parent: Entity, alpha: f32) {
        self.panel(parent, rect(-1280., -720., 3840., 2160.), INK, alpha);
    }

    pub fn panel(&mut self, parent: Entity, node: Node, c: u32, alpha: f32) -> Entity {
        self.cmd
            .spawn((
                ChildOf(parent),
                node,
                BackgroundColor(color(c).with_alpha(alpha)),
            ))
            .id()
    }

    pub fn font(&self, size: f32) -> TextFont {
        let font = if size >= 30. {
            "fonts/Gelasio-Bold.ttf"
        } else if size >= 16. {
            "fonts/SpaceGrotesk-Bold.ttf"
        } else {
            "fonts/SpaceGrotesk-Medium.ttf"
        };
        TextFont {
            font: self.assets.load(font).into(),
            font_size: FontSize::Px(size),
            ..default()
        }
    }

    pub fn label(
        &mut self,
        parent: Entity,
        x: f32,
        y: f32,
        text: impl Into<String>,
        size: f32,
        c: u32,
    ) -> Entity {
        let font = self.font(size);
        self.cmd
            .spawn((
                ChildOf(parent),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(y),
                    left: px(x),
                    ..default()
                },
                Text::new(text),
                font,
                TextLayout::no_wrap(),
                TextColor(color(c)),
            ))
            .id()
    }

    /// Texto que quebra linha dentro da largura dada.
    pub fn block(
        &mut self,
        parent: Entity,
        (x, y, w): (f32, f32, f32),
        text: impl Into<String>,
        size: f32,
        c: u32,
    ) -> Entity {
        let e = self.label(parent, x, y, text, size, c);
        self.cmd.entity(e).insert((
            Node {
                position_type: PositionType::Absolute,
                top: px(y),
                left: px(x),
                width: px(w),
                ..default()
            },
            TextLayout::default(),
        ));
        e
    }

    pub fn center(
        &mut self,
        parent: Entity,
        y: f32,
        text: impl Into<String>,
        size: f32,
        c: u32,
    ) -> Entity {
        let row = self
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
            ))
            .id();
        let e = self.label(row, 0., 0., text, size, c);
        self.cmd.entity(e).insert((
            Node::default(),
            TextLayout::no_wrap().with_justify(Justify::Center),
        ));
        e
    }

    pub fn diamond(&mut self, parent: Entity, x: f32, y: f32, size: f32, c: u32) -> Entity {
        let e = self.panel(parent, rect(x, y, size, size), c, 1.);
        self.cmd
            .entity(e)
            .insert(UiTransform::from_rotation(Rot2::degrees(45.)));
        e
    }

    /// Botão que participa do foco. O clique vale como confirmar.
    pub fn item(&mut self, parent: Entity, node: Node, depth: usize, index: usize) -> Entity {
        let e = self.plate(parent, node, NAVY, LINE);
        self.cmd
            .entity(e)
            .insert(Item(depth, index))
            .observe(move |_: On<PointerOver>, mut f: ResMut<Focus>| {
                if let Some(l) = f.levels.get_mut(depth - 1).filter(|l| l.0 != index) {
                    l.0 = index;
                }
            })
            .observe(move |_: On<PointerClick>, mut f: ResMut<Focus>| {
                if f.active(depth) {
                    f.levels[depth - 1].0 = index;
                    f.click = true;
                }
            });
        e
    }

    /// Dicas de teclas no rodapé, conforme o último aparelho usado.
    pub fn hints(&mut self, parent: Entity, x: f32, y: f32, list: &[(&str, &str)]) {
        let mut x = x;
        for (key, action) in list {
            let w = 18. + key.chars().count() as f32 * 9.;
            self.key(parent, x, y, w, key);
            self.label(parent, x + w + 9., y + 1., *action, 16., MUTED);
            x += w + 9. + action.chars().count() as f32 * 9.2 + 30.;
        }
    }
}

// Cada célula do atlas corresponde a um desenho de 128 px em assets/ui/icons.svg.
// A partir de `Mortar`, os desenhos vêm de assets/ui/simbolos.png.
#[derive(Clone, Copy, PartialEq, Debug)]
#[allow(dead_code)]
pub enum Icon {
    Rudeus,
    Mine,
    Potion = 3,
    Hammer,
    Shield,
    Dash,
    Swap,
    Bolt,
    Area,
    Infuse,
    Gear,
    Book,
    Check = 14,
    Aim,
    Core,
    Ballista,
    Prism,
    Iron,
    Vapor,
    Lock = 22,
    Pause,
    Fire,
    Water,
    Earth,
    Air,
    Bounce,
    Enlarge,
    Quest,
    Undo,
    Mortar = 100,
    Dome,
    Arcane,
    Coil,
    Split,
    Echo,
    Pierce,
    Swift,
    Fragment,
    Heart,
    Mana,
    Charge,
    Damage,
    Memory,
    Talk,
    Crown,
}

impl Icon {
    pub fn image(self, assets: &AssetServer) -> ImageNode {
        let (cell, columns, path) = match self as usize {
            i @ 100.. => (i - 100, 4, "ui/simbolos.png"),
            i => (i, 8, "ui/icons.png"),
        };
        let start = Vec2::new((cell % columns) as f32, (cell / columns) as f32) * 128.;
        ImageNode {
            rect: Some(Rect::from_corners(start, start + Vec2::splat(128.))),
            ..ImageNode::new(assets.load(path))
        }
    }

    fn rune(r: super::magic::Rune) -> Self {
        use super::magic::Rune::*;
        match r {
            Fire => Self::Fire,
            Water => Self::Water,
            Earth => Self::Earth,
            Air => Self::Air,
        }
    }

    fn block(kind: super::constructs::grid::BlockKind) -> Self {
        use super::constructs::grid::BlockKind::*;
        match kind {
            Core => Self::Core,
            MiniBallista => Self::Ballista,
            CrystalPrism => Self::Prism,
            IronBlock => Self::Iron,
            HealingVaporizer => Self::Vapor,
            Mortar => Self::Mortar,
            FieldShield => Self::Dome,
            ArcaneSteel => Self::Arcane,
            Coil => Self::Coil,
        }
    }

    fn glyph(g: Option<super::magic::Glyph>) -> Self {
        use super::magic::Glyph::*;
        match g {
            None => Self::Book,
            Some(Ricochet) => Self::Bounce,
            Some(Enlarge) => Self::Enlarge,
            Some(Split) => Self::Split,
            Some(Echo) => Self::Echo,
            Some(Pierce) => Self::Pierce,
            Some(Swift) => Self::Swift,
        }
    }
}

impl Ui<'_, '_> {
    pub fn icon(&mut self, parent: Entity, x: f32, y: f32, size: f32, icon: Icon) -> Entity {
        let image = icon.image(&self.assets);
        self.cmd
            .spawn((
                ChildOf(parent),
                rect(x, y, size, size),
                image,
                Pickable::IGNORE,
            ))
            .id()
    }

    /// Retrato da folha 4 × 4 de personagens.
    pub fn portrait(&mut self, parent: Entity, x: f32, y: f32, size: f32, index: usize) -> Entity {
        let e = self
            .cmd
            .spawn((
                ChildOf(parent),
                rect(x, y, size, size),
                ImageNode {
                    rect: Some(portrait_rect(index)),
                    ..ImageNode::new(self.assets.load("ui/retratos.png"))
                },
                Pickable::IGNORE,
            ))
            .id();
        self.cmd.entity(e).insert(BorderColor::all(color(LINE)));
        e
    }

    pub fn plate(&mut self, parent: Entity, mut node: Node, fill: u32, edge: u32) -> Entity {
        node.border = UiRect::all(px(1));
        node.border_radius = BorderRadius::px(12., 4., 12., 4.);
        let panel = self.panel(parent, node, fill, 0.96);
        self.cmd.entity(panel).insert(BorderColor::all(color(edge)));
        panel
    }

    pub fn shade(&mut self, parent: Entity, node: Node, alpha: f32) -> Entity {
        // Textura de 64 × 1 em vez de degradê: metade do custo do passe de interface.
        self.cmd
            .spawn((
                ChildOf(parent),
                node,
                ImageNode {
                    color: color(INK).with_alpha(alpha),
                    image: self.assets.load("ui/faixa.png"),
                    image_mode: NodeImageMode::Stretch,
                    ..default()
                },
            ))
            .id()
    }

    pub fn key(&mut self, parent: Entity, x: f32, y: f32, w: f32, key: &str) -> Entity {
        let cap = self.plate(parent, rect(x, y, w, 24.), 0x283950, 0x4e6178);
        self.center(cap, 2., key, 14., CREAM)
    }

    /// Barra com moldura. Devolve a entidade que encolhe.
    pub fn bar(&mut self, parent: Entity, node: Node, fill: u32) -> Entity {
        let frame = self.panel(parent, node, 0x344059, 1.);
        self.panel(
            frame,
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
            fill,
            1.,
        )
    }
}

fn portrait_rect(index: usize) -> Rect {
    let start = Vec2::new((index % 4) as f32, (index / 4) as f32) * 224.;
    Rect::from_corners(start, start + Vec2::splat(224.))
}

/// Troca o texto só quando muda, para não refazer o layout à toa.
pub fn write(text: &mut Mut<Text>, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}

pub fn clock(seconds: u32) -> String {
    if seconds >= 3600 {
        format!("{} h {:02} min", seconds / 3600, seconds / 60 % 60)
    } else {
        format!("{} min", seconds / 60)
    }
}
