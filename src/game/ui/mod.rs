//! Interface: menus, HUD, cenas, vila, Oficina e Grimório. Projetada em
//! 1280 × 720 e escalada para a janela. O que sobra dela é de quem se prende às bordas
//! ([`Screen`]).
mod config;
pub mod guide;
mod hud;
mod kit;
pub mod menu;
pub mod options;
mod panels;
mod story;
use super::{
    GameState, PlayState,
    heroes::HeroId,
    intent::ControlMode,
    lang::t,
    persistence::Loadout,
    prologue::view::{
        glyphs::{Rich, rich},
        hands::{Gear, Hands},
    },
    settings::Settings,
    tutorial::Run,
    visuals::art::color,
};
use bevy::{
    ecs::system::SystemParam, input::InputSystems, platform::collections::HashMap, prelude::*,
    ui::ColorStop,
};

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
            .init_resource::<Tap>()
            .init_resource::<Screen>()
            .insert_resource(Loadout::load())
            .add_systems(PreUpdate, (scale, navigate.after(InputSystems)))
            .add_systems(Update, (cover, highlight, clicks))
            .add_systems(OnEnter(GameState::Playing), hud::spawn)
            .add_systems(Update, hud::refresh.run_if(in_state(GameState::Playing)))
            .add_plugins((
                config::ConfigPlugin,
                guide::plugin,
                kit::plugin,
                menu::plugin,
                options::plugin,
                panels::plugin,
                story::plugin,
            ));
    }
}

/// A janela medida em unidades da interface. A caixa de 1280 × 720 em que tudo é
/// desenhado sempre cabe, e uma tela mais larga ou mais alta tem espaço de sobra.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Screen(pub Vec2);

impl Default for Screen {
    fn default() -> Self {
        Self(Self::BOX)
    }
}

impl Screen {
    pub const BOX: Vec2 = Vec2::new(1280., 720.);
    /// Abaixo deste zoom a tela é de celular: letra miúda não se lê, nem com controle.
    pub const SMALL: f32 = 0.72;

    /// Quantos pontos da janela tem uma unidade.
    pub fn zoom(window: Vec2) -> f32 {
        let k = window / Self::BOX;
        k.x.min(k.y).max(0.25)
    }
    /// Nunca menor que a caixa: minimizada, a janela mede zero.
    pub fn of(window: Vec2) -> Self {
        Self((window / Self::zoom(window)).max(Self::BOX))
    }
}

pub(super) fn scale(
    mut scale: ResMut<UiScale>,
    mut screen: ResMut<Screen>,
    window: Single<&Window>,
) {
    let size = Vec2::new(window.width(), window.height());
    let zoom = Screen::zoom(size);
    if scale.0 != zoom {
        scale.0 = zoom;
    }
    screen.set_if_neq(Screen::of(size));
}

/// Imagem de 16:9 que cobre a janela inteira, seja qual for a proporção dela.
#[derive(Component)]
pub struct Cover;

fn cover(
    screen: Res<Screen>,
    fresh: Query<(), Added<Cover>>,
    mut all: Query<&mut Node, With<Cover>>,
) {
    if !screen.is_changed() && fresh.is_empty() {
        return;
    }
    let Vec2 { x: w, y: h } = screen.0;
    let size = Vec2::new(w.max(h * 16. / 9.), h.max(w * 9. / 16.));
    for mut node in &mut all {
        let at = (screen.0 - size) / 2.;
        node.set_if_neq(rect(at.x, at.y, size.x, size.y));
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
    /// A direção veio de quem está segurando, e não de um toque novo.
    pub again: bool,
}

/// Confirmar e voltar tocados em botões da própria tela. Quem lê limpa.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct Tap {
    pub ok: bool,
    pub back: bool,
}

/// Item em foco em cada tela aberta. Só a de cima recebe comandos.
#[derive(Resource, Default)]
pub struct Focus {
    levels: Vec<(usize, usize)>,
    /// Quantos itens por fileira na tela de cima. Com zero ou um é uma lista.
    across: usize,
    pub click: bool,
    /// A tela de cima lê cada aparelho por conta própria, e o [`Nav`] fica quieto.
    pub raw: bool,
}

impl Focus {
    /// Abre uma tela na profundidade dada, com `count` itens.
    pub fn open(&mut self, depth: usize, count: usize, at: usize) {
        self.levels.truncate(depth - 1);
        while self.levels.len() < depth - 1 {
            self.levels.push((0, 1));
        }
        self.levels.push((at.min(count.max(1) - 1), count.max(1)));
        (self.click, self.raw, self.across) = (false, false, 1);
    }
    /// O mesmo, com os itens em fileiras de `across`: os lados também andam.
    pub fn grid(&mut self, depth: usize, count: usize, at: usize, across: usize) {
        self.open(depth, count, at);
        self.across = across;
    }
    pub fn close(&mut self, depth: usize) {
        self.levels.truncate(depth - 1);
        (self.click, self.raw, self.across) = (false, false, 1);
    }
    pub fn at(&self, depth: usize) -> usize {
        self.levels.get(depth - 1).map_or(0, |l| l.0)
    }
    /// Quantas telas estão abertas, uma por cima da outra.
    pub fn depth(&self) -> usize {
        self.levels.len()
    }
    pub fn active(&self, depth: usize) -> bool {
        self.levels.len() == depth
    }
}

/// Linha selecionável: profundidade da tela e índice.
#[derive(Component, Clone, Copy, PartialEq)]
pub struct Item(pub usize, pub usize);

/// Direção de menu no controle: o primeiro passo na hora, e outros enquanto se segura.
#[derive(Clone, Copy, Debug, Default)]
pub struct Repeat {
    dir: IVec2,
    wait: f32,
}

impl Repeat {
    /// Para baixo é positivo, como na tela.
    pub fn step(&mut self, now: IVec2, dt: f32) -> IVec2 {
        if now != self.dir {
            *self = Self {
                dir: now,
                wait: 0.34,
            };
            return now;
        }
        self.wait -= dt;
        if self.wait > 0. {
            return IVec2::ZERO;
        }
        self.wait = 0.1;
        now
    }
    /// O que já está apertado não conta: a tela acabou de abrir.
    pub fn hush(&mut self, now: IVec2) {
        *self = Self {
            dir: now,
            wait: f32::INFINITY,
        };
    }
    /// A alavanca vira direcional: um eixo por vez, com folga para não tremer.
    pub fn tilt(&self, stick: Vec2) -> IVec2 {
        let need = if self.dir == IVec2::ZERO { 0.6 } else { 0.4 };
        if stick.length() < need {
            IVec2::ZERO
        } else if stick.x.abs() > stick.y.abs() {
            IVec2::X * stick.x.signum() as i32
        } else {
            IVec2::Y * -stick.y.signum() as i32
        }
    }
}

/// O direcional do controle, com para baixo positivo.
pub fn cross(pad: &Gamepad) -> IVec2 {
    use GamepadButton as B;
    let on = |b| i32::from(pad.pressed(b));
    IVec2::new(
        on(B::DPadRight) - on(B::DPadLeft),
        on(B::DPadDown) - on(B::DPadUp),
    )
}

#[allow(clippy::too_many_arguments)]
fn navigate(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    settings: Option<Res<Settings>>,
    state: Option<Res<State<GameState>>>,
    time: Res<Time<Real>>,
    mut held: Local<(HashMap<Entity, Repeat>, usize)>,
    mut nav: ResMut<Nav>,
    mut focus: ResMut<Focus>,
    mut taps: ResMut<Tap>,
) {
    use GamepadButton as B;
    use KeyCode as K;
    let pad = |b| pads.iter().any(|p| p.1.just_pressed(b));
    // Confirmar e voltar ficam onde a marca do controle manda.
    let buttons = settings.map_or(default(), |s| s.buttons);
    let own = |b: fn(Gear) -> B| {
        let mut all = pads.iter();
        all.any(|p| p.1.just_pressed(b(buttons.of(p.1))))
    };
    // Na vila só vale o toque no direcional. No resto, a alavanca também anda e segurar
    // repete.
    let village = state.is_some_and(|s| *s.get() == GameState::Playing);
    let (repeats, depth) = &mut *held;
    let (way, again) = if village {
        let on = |b| i32::from(pad(b));
        let way = IVec2::new(
            on(B::DPadRight) - on(B::DPadLeft),
            on(B::DPadDown) - on(B::DPadUp),
        );
        (way, false)
    } else {
        let fresh = focus.levels.len() != *depth || focus.levels.is_empty();
        *depth = focus.levels.len();
        let mut step = (IVec2::ZERO, false);
        // Cada controle repete por conta própria: a alavanca que um segura não tapa nem
        // empurra o direcional do outro.
        for (e, pad) in &pads {
            let repeat = repeats.entry(e).or_default();
            let now = match cross(pad) {
                IVec2::ZERO => repeat.tilt(pad.left_stick()),
                way => way,
            };
            // Quem andava quando a tela abriu não sai passando pelos itens.
            if fresh {
                repeat.hush(now);
            }
            let again = now == repeat.dir;
            let way = repeat.step(now, time.delta_secs());
            if step.0 == IVec2::ZERO {
                step = (way, again);
            }
        }
        step
    };
    // A tela que lê os aparelhos por conta própria lê também estes.
    let tap = if focus.raw {
        Tap::default()
    } else {
        std::mem::take(taps.bypass_change_detection())
    };
    let next = Nav {
        up: keys.any_just_pressed([K::KeyW, K::ArrowUp]) || way.y < 0,
        down: keys.any_just_pressed([K::KeyS, K::ArrowDown]) || way.y > 0,
        left: keys.any_just_pressed([K::KeyA, K::ArrowLeft]) || way.x < 0,
        right: keys.any_just_pressed([K::KeyD, K::ArrowRight]) || way.x > 0,
        ok: keys.any_just_pressed([K::Enter, K::Space, K::KeyE]) || own(Gear::ok) || tap.ok,
        back: keys.just_pressed(K::Escape) || own(Gear::back) || tap.back,
        again: again && way != IVec2::ZERO,
    };
    let next = if focus.raw { Nav::default() } else { next };
    nav.set_if_neq(next);
    let across = focus.across;
    if across > 1 {
        let by = IVec2::new(
            i32::from(next.right) - i32::from(next.left),
            i32::from(next.down) - i32::from(next.up),
        );
        if by != IVec2::ZERO
            && let Some((at, count)) = focus.levels.last_mut()
        {
            *at = wander(*at, *count, across, by);
        }
    } else if next.up != next.down
        && let Some((at, count)) = focus.levels.last_mut()
    {
        *at = (*at + if next.down { 1 } else { *count - 1 }) % *count;
    }
}

/// Anda num quadro de fileiras. Quem passa da ponta volta pelo outro lado, e na última
/// fileira, se ela for curta, para no fim dela.
fn wander(at: usize, count: usize, across: usize, by: IVec2) -> usize {
    let rows = count.div_ceil(across) as i32;
    let (x, y) = ((at % across) as i32, (at / across) as i32);
    let y = (y + by.y).rem_euclid(rows);
    let wide = if y + 1 == rows {
        count - (rows as usize - 1) * across
    } else {
        across
    } as i32;
    let x = if by.x == 0 {
        x.min(wide - 1)
    } else {
        (x + by.x).rem_euclid(wide)
    };
    (y * across as i32 + x) as usize
}

type Row<'a> = (&'a Item, &'a mut BackgroundColor, &'a mut BorderColor);

/// Os itens de caixa. Os de faixa acendem em [`kit`].
fn highlight(
    focus: Res<Focus>,
    mut rows: Query<Row, Without<kit::Glow>>,
    fresh: Query<(), Added<Item>>,
) {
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
        self.focusable(e, depth, index);
        e
    }

    /// Faz de um nó um item: o mouse por cima dá o foco, e o clique confirma.
    fn focusable(&mut self, e: Entity, depth: usize, index: usize) {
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
    }

    /// Dicas no rodapé, uma por frase com botões: `{Enter|ok} Confirmar`. As teclas são
    /// as do aparelho dado.
    pub fn hints(&mut self, parent: Entity, x: f32, y: f32, gear: Gear, list: &[&str]) {
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y),
            height: px(26),
            align_items: AlignItems::Center,
            column_gap: px(28),
            ..default()
        };
        let line = self.cmd.spawn((ChildOf(parent), node)).id();
        for text in list {
            rich(
                self,
                line,
                Node::default(),
                Rich::new(text, gear, 16., MUTED),
            );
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
    let m = seconds / 60;
    if m >= 60 {
        t!("tempo.horas", h = m / 60, m = format!("{:02}", m % 60))
    } else {
        t!("tempo.minutos", m = m)
    }
}

/// O mesmo com os segundos, para o que dura pouco.
pub fn stopwatch(seconds: u32) -> String {
    let s = format!("{:02}", seconds % 60);
    t!("tempo.segundos", m = seconds / 60, s = s)
}

/// `Fim do prólogo` vira `F I M   D O   P R Ó L O G O`, para as linhas de cima dos títulos.
pub fn spaced(text: &str) -> String {
    let all: Vec<String> = text.to_uppercase().chars().map(String::from).collect();
    all.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn world() -> World {
        let mut w = World::new();
        w.init_resource::<Nav>();
        w.init_resource::<Focus>();
        w.init_resource::<Tap>();
        w.init_resource::<Time<Real>>();
        w.init_resource::<ButtonInput<KeyCode>>();
        w.init_resource::<ButtonInput<MouseButton>>();
        w.resource_mut::<Focus>().open(1, 3, 0);
        w
    }
    fn step(w: &mut World, secs: f32) -> Nav {
        w.resource_mut::<Time<Real>>()
            .update_with_duration(Duration::from_secs_f32(secs));
        w.run_system_cached(navigate).unwrap();
        *w.resource::<Nav>()
    }

    #[test]
    fn holding_repeats_and_tells_it_from_a_tap() {
        let mut w = world();
        let pad = w.spawn(Gamepad::default()).id();
        step(&mut w, 0.);
        let mut hand = w.get_mut::<Gamepad>(pad).unwrap();
        hand.digital_mut().press(GamepadButton::DPadRight);
        let nav = step(&mut w, 0.01);
        assert!(nav.right && !nav.again);
        assert!(!step(&mut w, 0.1).right);
        let nav = step(&mut w, 0.4);
        assert!(nav.right && nav.again);
    }

    #[test]
    fn a_screen_that_reads_each_device_silences_the_menus() {
        let mut w = world();
        w.resource_mut::<Focus>().raw = true;
        w.resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        assert!(step(&mut w, 0.01) == Nav::default());
        // Fechou a tela, voltam os comandos comuns.
        w.resource_mut::<Focus>().open(1, 3, 0);
        assert!(step(&mut w, 0.01).ok);
    }

    #[test]
    fn each_brand_confirms_with_its_own_button() {
        use crate::game::settings::Buttons;
        for (buttons, ok) in [
            (Buttons::Xbox, GamepadButton::South),
            (Buttons::Nintendo, GamepadButton::East),
        ] {
            let mut w = world();
            w.insert_resource(Settings {
                buttons,
                ..default()
            });
            let pad = w.spawn(Gamepad::default()).id();
            step(&mut w, 0.);
            w.get_mut::<Gamepad>(pad).unwrap().digital_mut().press(ok);
            let nav = step(&mut w, 0.01);
            assert!(nav.ok && !nav.back, "{buttons:?}");
        }
    }

    #[test]
    fn a_stick_held_by_one_does_not_disturb_the_other() {
        // Quem anda pode ser o primeiro ou o segundo controle.
        for walker in [0, 1] {
            let mut w = world();
            let pads = [0, 1].map(|_| w.spawn(Gamepad::default()).id());
            let mut stick = w.get_mut::<Gamepad>(pads[walker]).unwrap();
            stick.analog_mut().set(GamepadAxis::LeftStickY, 1.);
            step(&mut w, 0.);
            for want in [1, 2] {
                let mut hand = w.get_mut::<Gamepad>(pads[1 - walker]).unwrap();
                hand.digital_mut().press(GamepadButton::DPadDown);
                step(&mut w, 0.01);
                let mut hand = w.get_mut::<Gamepad>(pads[1 - walker]).unwrap();
                hand.digital_mut().release(GamepadButton::DPadDown);
                for _ in 0..8 {
                    step(&mut w, 0.1);
                }
                assert_eq!(w.resource::<Focus>().at(1), want, "{walker}");
            }
        }
    }
}
