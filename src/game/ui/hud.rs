//! HUD de exploração e combate. Tudo é escrito só quando muda.
use super::*;
use crate::game::{
    camera::MainCamera,
    campaign::{
        Progress, REACTOR, Sector, VILLAGE, counter,
        stages::{Goal, stage},
        terrain::{Phase, Totem},
        village::{Contact, Doorway, Nearby, NpcId},
    },
    constructs::{CargaPool, ConstructBlock, Workshop, grid::BlockKind},
    enemies::{BossKind, Enemy, Kind, Pattern},
    heroes::{Hero, companion_ai::TOTEM_SIGHT, survival::Vitality},
    intent::{pad_for, pads},
    settings::Settings,
};

#[derive(Component)]
pub(super) enum Label {
    Name(HeroId),
    Health(HeroId),
    Stats(HeroId),
    Loadout(HeroId),
    /// As teclas das runas, enquanto a fila de Mine está vazia.
    Runes,
    Stage,
    Title,
    Boss,
    Task,
    Notice,
    Assist,
    Key(usize),
    Action(usize),
    Guide(usize),
    Fps,
}

#[derive(Component)]
pub(super) enum Bar {
    Hp(HeroId),
    Mana,
    Boss,
    Ready(usize),
    Window,
}

#[derive(Component)]
pub(super) struct Hud;
#[derive(Component)]
pub(super) struct Portrait(HeroId);
#[derive(Component)]
pub(super) struct ActionIcon(usize);
/// Runas da fila de Mine: escolhidas ou vazias.
#[derive(Component)]
pub(super) struct RuneSlot(usize);
/// Resposta pedida pelo chefe, flutuando sobre ele.
#[derive(Component)]
pub(super) struct Answer;
#[derive(Component)]
pub(super) struct AnswerIcon(usize);
#[derive(Component)]
pub(super) struct BossPanel;
/// Fundo de um texto que some quando ele está vazio.
#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Backing {
    Notice,
    Task,
}

const WIDTH: f32 = 236.;
/// Partes do pedido que não são ícones de runa.
const PLUS: usize = 9;
const TIMER: usize = 8;
const ASSIST: usize = 7;

impl Ui<'_, '_> {
    fn meter(&mut self, parent: Entity, node: Node, fill: u32, tag: Bar) {
        let bar = self.bar(parent, node, fill);
        self.cmd.entity(bar).insert(tag);
    }

    fn caption(&mut self, parent: Entity, y: f32, size: f32, c: u32, tag: Label) {
        let label = self.center(parent, y, "", size, c);
        self.cmd.entity(label).insert((tag, TextShadow::default()));
    }

    /// Uma frase com botões. O texto e o aparelho chegam depois, em [`refresh`].
    fn phrase(&mut self, parent: Entity, node: Node, size: f32, c: u32, tag: Label) {
        let line = rich(self, parent, node, Rich::new("", Gear::Keys, size, c));
        self.cmd.entity(line).insert(tag);
    }
}

/// O pai inteiro, com o conteúdo no meio.
fn middle() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    }
}

pub(super) fn spawn(mut ui: Ui) {
    let root = ui.frame(DespawnOnExit(GameState::Playing), 1);
    ui.cmd.entity(root).insert((Hud, Pickable::IGNORE));
    for (x, id, c, face) in [
        (20., HeroId::Rudeus, GOLD, 0),
        (922., HeroId::Mine, PINK, 1),
    ] {
        let panel = ui.plate(root, rect(x, 18., 338., 88.), INK, LINE);
        ui.cmd.entity(panel).insert(Portrait(id));
        ui.portrait(panel, 6., 6., 74., face);
        for (x, y, size, col, tag) in [
            (90., 6., 18., c, Label::Name(id)),
            (231., 9., 15., CREAM, Label::Health(id)),
            (90., 48., 15., MUTED, Label::Stats(id)),
        ] {
            let e = ui.label(panel, x, y, "", size, col);
            ui.cmd.entity(e).insert(tag);
        }
        ui.meter(panel, rect(90., 34., WIDTH, 9.), RED, Bar::Hp(id));
        if id == HeroId::Mine {
            ui.meter(panel, rect(90., 71., WIDTH, 5.), 0x67c9ff, Bar::Mana);
        }
        let row = ui.shade(root, rect(x - 18., 107., 374., 30.), 0.88);
        if id == HeroId::Mine {
            // As duas runas da fila aparecem como símbolos, não só como texto.
            for i in 0..2 {
                let e = ui.icon(row, 66. + i as f32 * 27., 3., 24., Icon::Fire);
                ui.cmd.entity(e).insert((RuneSlot(i), Visibility::Hidden));
            }
            ui.phrase(row, middle(), 15., c, Label::Runes);
        }
        ui.caption(row, 5., 15., c, Label::Loadout(id));
    }
    let room = ui.shade(root, rect(376., 14., 528., 70.), 0.92);
    ui.caption(room, 5., 15., GOLD, Label::Stage);
    ui.caption(room, 27., 24., CREAM, Label::Title);
    let boss = ui.panel(root, rect(400., 88., 480., 40.), INK, 0.);
    ui.cmd.entity(boss).insert((BossPanel, Visibility::Hidden));
    ui.caption(boss, 0., 17., CREAM, Label::Boss);
    ui.meter(boss, rect(0., 26., 480., 9.), RED, Bar::Boss);
    ui.panel(boss, rect(239., 24., 2., 13.), CREAM, 0.7);
    let notice = ui.shade(root, rect(290., 545., 700., 34.), 0.94);
    ui.cmd.entity(notice).insert(Backing::Notice);
    ui.phrase(notice, middle(), 18., MINT, Label::Notice);
    let objective = ui.shade(root, rect(60., 585., 1160., 39.), 0.94);
    ui.cmd.entity(objective).insert(Backing::Task);
    ui.phrase(objective, middle(), 18., CREAM, Label::Task);
    for i in 0..6 {
        let x = 201. + i as f32 * 147.;
        let cell = ui.plate(root, rect(x, 637., 140., 63.), INK, LINE);
        let icon = ui.icon(cell, 9., 12., 36., Icon::Hammer);
        ui.cmd.entity(icon).insert(ActionIcon(i));
        ui.phrase(cell, rect(51., 3., 86., 25.), 15., GOLD, Label::Key(i));
        let action = ui.label(cell, 51., 29., "", 16., CREAM);
        ui.cmd.entity(action).insert(Label::Action(i));
        ui.meter(cell, rect(12., 54., 114., 3.), MINT, Bar::Ready(i));
    }
    for (i, x, icon) in [(0, 20., Icon::Aim), (1, 1095., Icon::Pause)] {
        let cell = ui.plate(root, rect(x, 637., 165., 63.), INK, LINE);
        ui.icon(cell, 10., 16., 28., icon);
        for row in 0..2 {
            let node = rect(47., 6. + row as f32 * 25., 116., 24.);
            ui.phrase(cell, node, 14., MUTED, Label::Guide(i * 2 + row));
        }
    }
    let fps = ui.label(root, 1180., 142., "", 15., MINT);
    ui.cmd.entity(fps).insert(Label::Fps);
    // Fica fora da moldura de 1280 × 720: a posição vem da câmera.
    let answer = ui
        .cmd
        .spawn((
            Answer,
            DespawnOnExit(GameState::Playing),
            GlobalZIndex(2),
            Visibility::Hidden,
            rect(0., 0., 148., 78.),
            Pickable::IGNORE,
        ))
        .id();
    let plate = ui.plate(answer, rect(0., 0., 148., 78.), INK, CREAM);
    for i in 0..2 {
        let e = ui.icon(plate, 14. + i as f32 * 66., 6., 52., Icon::Water);
        ui.cmd.entity(e).insert(AnswerIcon(i));
    }
    let plus = ui.label(plate, 67., 18., "+", 22., CREAM);
    ui.cmd.entity(plus).insert(AnswerIcon(PLUS));
    // A barra só vale para janelas de chefe. O auxílio, para quem está com Rudeus.
    let bar = ui.panel(plate, rect(12., 64., 122., 6.), INK, 0.);
    ui.cmd.entity(bar).insert(AnswerIcon(TIMER));
    ui.meter(bar, rect(0., 0., 122., 6.), GOLD, Bar::Window);
    let assist = ui.panel(answer, rect(-29., 80., 206., 26.), INK, 0.9);
    ui.cmd.entity(assist).insert(AnswerIcon(ASSIST));
    ui.phrase(assist, middle(), 14., PINK, Label::Assist);
}

/// As teclas, o nome, o desenho e a recarga.
struct Action(&'static str, &'static str, Icon, f32);

fn actions(h: &Hero, v: &Vitality, run: &Run, coop: bool, talk: bool) -> [Action; 6] {
    let mine = h.id == HeroId::Mine;
    let first = if mine {
        Action("{J,esq|RT}", "Projétil", Icon::Bolt, h.attack)
    } else {
        Action("{J,esq|RT}", "Martelo", Icon::Hammer, h.attack)
    };
    let second = if mine {
        Action("{K,dir|LT}", "Área", Icon::Area, h.attack)
    } else {
        Action("{K,dir|LT}", "Escudo", Icon::Shield, 0.)
    };
    let third = if talk {
        Action("{E|RB}", "Conversar", Icon::Talk, 0.)
    } else if mine {
        Action("{E|RB}", "Infusão", Icon::Infuse, h.attack)
    } else if run.room == 1 {
        Action("{C|R3}", "Reanimar", Icon::Potion, 0.)
    } else {
        Action("{E|RB}", "Implantar", Icon::Gear, 0.)
    };
    let [dash, heal] = if mine {
        ["{Espaço|LB}", "{Q|cima}"]
    } else {
        ["{Espaço|A}", "{Q|LB}"]
    };
    [
        first,
        second,
        third,
        Action(dash, "Esquiva", Icon::Dash, h.dash_cd),
        Action(heal, "Cura", Icon::Potion, v.heal_cd),
        if coop {
            Action("P2 {|RB}", "Infusão", Icon::Infuse, 0.)
        } else {
            Action("{F|L3}", "Trocar", Icon::Swap, 0.)
        },
    ]
}

/// Runas a mostrar sobre o chefe, e quanto da janela resta.
fn request(e: &Enemy, windows: Option<f32>) -> Option<([Option<Icon>; 2], f32)> {
    use crate::game::magic::Rune;
    let Kind::Boss(kind) = e.kind else {
        return None;
    };
    let pair = |[a, b]: [Rune; 2]| [Some(Icon::rune(a)), Some(Icon::rune(b))];
    if matches!(e.pattern, Pattern::Open | Pattern::Overheat) {
        return Some((pair(kind.answer()), windows.unwrap_or(1.)));
    }
    if e.plates > 0 {
        return Some((pair(kind.answer()), f32::from(e.plates) / 3.));
    }
    e.ward.map(|r| {
        (
            [Some(Icon::rune(counter(r))), None],
            1. - f32::from(e.ward_hits) / 6.,
        )
    })
}

#[derive(SystemParam)]
pub(super) struct World3d<'w, 's> {
    enemies: Query<'w, 's, (&'static Enemy, &'static GlobalTransform)>,
    camera: Option<Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>>,
    heroes: Query<'w, 's, (&'static Hero, &'static Vitality)>,
    blocks: Query<'w, 's, &'static ConstructBlock>,
    totems: Query<'w, 's, (&'static Totem, &'static Phase, &'static GlobalTransform)>,
    leaders: Query<'w, 's, (&'static Hero, &'static GlobalTransform)>,
    pads: Query<'w, 's, Entity, With<Gamepad>>,
    brands: Query<'w, 's, &'static Gamepad>,
    state: Res<'w, State<PlayState>>,
    run: Res<'w, Run>,
    mode: Res<'w, ControlMode>,
    shop: Res<'w, Workshop>,
    pool: Res<'w, CargaPool>,
    gear: Res<'w, Loadout>,
    progress: Res<'w, Progress>,
    nearby: Res<'w, Nearby>,
    hands: Res<'w, Hands>,
    settings: Res<'w, Settings>,
    scale: Res<'w, UiScale>,
    time: Res<'w, Time<Real>>,
}

/// Os botões de quem joga com este herói. A dois, cada um vê os do próprio aparelho.
fn gear(w: &World3d, id: HeroId) -> Gear {
    if *w.mode != ControlMode::LocalCoop {
        return w.hands.menu();
    }
    // Com um controle só, ele é da Mine, e Rudeus fica no teclado.
    let pad = pad_for(*w.mode, id, &pads(&w.pads));
    match pad.and_then(|e| w.brands.get(e).ok()) {
        Some(pad) => w.hands.brand(pad),
        None if id == HeroId::Mine => w.hands.pad(),
        None => Gear::Keys,
    }
}

/// Memória entre quadros: média de tempo e duração da janela do chefe.
#[derive(Default)]
pub(super) struct Meter {
    frame: f32,
    refresh: f32,
    shown: u32,
    window: f32,
    /// Há quanto tempo a luta contra o chefe começou.
    fight: f32,
    /// Há quanto tempo o holograma está parado.
    idle: f32,
    slot: usize,
}

type Icons<'w, 's, 'a, 'b> = ParamSet<
    'w,
    's,
    (
        Query<'a, 'b, (&'static ActionIcon, &'static mut ImageNode)>,
        Query<
            'a,
            'b,
            (
                &'static RuneSlot,
                &'static mut ImageNode,
                &'static mut Visibility,
            ),
        >,
        Query<
            'a,
            'b,
            (
                &'static AnswerIcon,
                Option<&'static mut ImageNode>,
                &'static mut Visibility,
            ),
        >,
        Single<'a, 'b, (&'static mut Node, &'static mut Visibility), (With<Answer>, Without<Bar>)>,
        Single<'a, 'b, &'static mut Visibility, With<BossPanel>>,
        Query<'a, 'b, (&'static Backing, &'static mut Visibility)>,
    ),
>;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn refresh(
    w: World3d,
    assets: Res<AssetServer>,
    mut meter: Local<Meter>,
    mut hud: Single<&mut Node, (With<Hud>, Without<Bar>, Without<Answer>)>,
    mut labels: Query<(&Label, Option<&mut Text>, Option<&mut Rich>)>,
    mut bars: Query<(&Bar, &mut Node, &mut BackgroundColor), (Without<Hud>, Without<Answer>)>,
    mut portraits: Query<(&Portrait, &mut BorderColor)>,
    mut icons: Icons,
) {
    let show = |vis: &mut Mut<Visibility>, on: bool| {
        vis.set_if_neq(if on {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    };
    let live = matches!(w.state.get(), PlayState::Exploring | PlayState::InCombat);
    let display = if live { Display::Flex } else { Display::None };
    if hud.display != display {
        hud.display = display;
    }
    if !live {
        show(&mut icons.p3().1, false);
        return;
    }
    let find = |id| w.heroes.iter().find(|(h, _)| h.id == id);
    let (Some(rudeus), Some(mine)) = (find(HeroId::Rudeus), find(HeroId::Mine)) else {
        return;
    };
    let get = |id| if id == HeroId::Mine { mine } else { rudeus };
    let (run, mode) = (&*w.run, *w.mode);
    let active = match mode {
        ControlMode::Solo(id) => get(id),
        ControlMode::LocalCoop => rudeus,
    };
    let coop = mode == ControlMode::LocalCoop;
    let gears = [HeroId::Rudeus, HeroId::Mine].map(|id| gear(&w, id));
    let skills = actions(active.0, active.1, run, coop, w.nearby.0.is_some());
    let boss = w.enemies.iter().find(|(e, _)| e.boss);
    let real = w.time.delta_secs();
    meter.frame += (real - meter.frame) * 0.06;
    meter.refresh -= real;
    if meter.refresh <= 0. {
        meter.refresh = 0.35;
        meter.shown = (1. / meter.frame.max(0.0005)).round() as u32;
    }
    for (tag, mut border) in &mut portraits {
        let vital = get(tag.0).1;
        border.set_if_neq(BorderColor::all(color(if vital.hp < vital.max * 0.25 {
            RED
        } else if mode.human(tag.0) {
            tag.0.color()
        } else {
            LINE
        })));
    }
    for (index, mut image) in &mut icons.p0() {
        let action = &skills[index.0];
        let next = action.2.image(&assets);
        let tint = Color::WHITE.with_alpha(if action.3 > 0. { 0.5 } else { 1. });
        if image.rect != next.rect || image.image != next.image {
            image.rect = next.rect;
            image.image = next.image;
        }
        if image.color != tint {
            image.color = tint;
        }
    }
    let queue = mine.0.runes;
    for (slot, mut image, mut vis) in &mut icons.p1() {
        show(&mut vis, queue.0[slot.0].is_some());
        if let Some(r) = queue.0[slot.0] {
            let next = Icon::rune(r).image(&assets);
            if image.rect != next.rect {
                image.rect = next.rect;
            }
        }
    }
    // Duração cheia da janela atual, medida quando ela abre.
    if let Some((e, _)) =
        boss.filter(|(e, _)| matches!(e.pattern, Pattern::Open | Pattern::Overheat))
    {
        meter.window = meter.window.max(e.timer);
    } else {
        meter.window = 0.;
    }
    let ask = boss.and_then(|(e, at)| {
        let left = (meter.window > 0.).then(|| e.timer / meter.window);
        let tall = match e.kind {
            Kind::Boss(BossKind::Bragao) => 5.4,
            Kind::Boss(BossKind::Mare) => 7.6,
            Kind::Boss(BossKind::Zefira) => 6.6,
            Kind::Boss(BossKind::Aurelia) => 5.6,
            _ => 4.2,
        };
        request(e, left).map(|(icons, left)| (icons, Some(left), at.translation() + Vec3::Y * tall))
    });
    // Fora dos chefes, o pedido é o do totem apagado mais próximo.
    let ask = ask.or_else(|| {
        let here = w
            .leaders
            .iter()
            .find(|(h, _)| mode.human(h.id))?
            .1
            .translation();
        w.totems
            .iter()
            .filter(|(t, phase, _)| !t.lit && phase.0 == run.step && !run.engaged)
            .map(|(t, _, at)| (t.effect.runes(), at.translation()))
            .filter(|(_, at)| at.distance(here) < TOTEM_SIGHT)
            .min_by(|a, b| a.1.distance(here).total_cmp(&b.1.distance(here)))
            .map(|(runes, at)| (runes.map(|r| r.map(Icon::rune)), None, at + Vec3::Y * 3.))
    });
    let assist = ask.is_some() && mode == ControlMode::Solo(HeroId::Rudeus);
    if boss.is_some() && run.engaged {
        meter.fight += real;
    } else {
        meter.fight = 0.;
    }
    let attacking = active.0.attack > 0.;
    if !w.shop.preview || w.shop.slot != meter.slot {
        meter.slot = w.shop.slot;
        meter.idle = 0.;
    }
    meter.idle += real + if attacking { 9. } else { 0. };
    show(&mut icons.p4(), boss.is_some());
    let mut window = 0.;
    if let Some((wanted, left, at)) = ask {
        window = left.unwrap_or(0.);
        for (slot, image, mut vis) in &mut icons.p2() {
            let icon = wanted.get(slot.0.min(1)).copied().flatten();
            show(
                &mut vis,
                match slot.0 {
                    TIMER => left.is_some(),
                    ASSIST => assist,
                    _ => icon.is_some(),
                },
            );
            if let (Some(mut image), Some(icon)) = (image, icon) {
                let next = icon.image(&assets);
                if image.rect != next.rect {
                    image.rect = next.rect;
                }
            }
        }
        let spot = w
            .camera
            .as_ref()
            .and_then(|c| c.0.world_to_viewport(c.1, at).ok());
        if let Some(p) = spot {
            let zoom = w.settings.resolution() as f32 / 100.;
            let p = p / zoom / w.scale.0;
            let mut answer = icons.p3();
            show(&mut answer.1, true);
            // Sem espaço acima da cabeça, o pedido vai para o lado do chefe.
            let aside = if p.y - 78. < 138. { 160. } else { 0. };
            // Fora de vista, ele encosta na borda e vira um ponteiro.
            let edge = w
                .camera
                .as_ref()
                .and_then(|c| c.0.logical_viewport_size())
                .map_or(Vec2::new(1280., 720.), |s| s / zoom / w.scale.0);
            let (x, y) = (
                px((p.x - 74. - aside)
                    .clamp(30., (edge.x - 178.).max(30.))
                    .round()),
                px((p.y - 78.).clamp(138., (edge.y - 250.).max(138.)).round()),
            );
            if answer.0.left != x || answer.0.top != y {
                answer.0.left = x;
                answer.0.top = y;
            }
        }
    } else {
        show(&mut icons.p3().1, false);
    }
    for (bar, mut node, mut bg) in &mut bars {
        let fraction = match *bar {
            Bar::Hp(id) => {
                let v = get(id).1;
                v.hp / v.max
            }
            Bar::Mana => mine.0.mana / mine.0.pool.0,
            Bar::Boss => boss.map_or(0., |(e, _)| e.hp / e.max),
            Bar::Window => window,
            Bar::Ready(i) => {
                let cooldown = skills[i].3;
                bg.set_if_neq(BackgroundColor(color(if cooldown > 0. {
                    GOLD
                } else {
                    MINT
                })));
                1. - cooldown
                    / match i {
                        3 => 1.25,
                        4 => 14.,
                        _ => 0.72,
                    }
            }
        };
        // Meio ponto de precisão basta e evita refazer o layout todo quadro.
        let width = percent((200. * fraction.clamp(0., 1.)).round() * 0.5);
        if node.width != width {
            node.width = width;
        }
    }
    let (mut noted, mut tasked) = (false, false);
    for (tag, text, rich) in &mut labels {
        let mut value = line(tag, &w, get, boss.map(|b| b.0), &skills, meter.shown);
        match tag {
            Label::Notice => {
                let guide = run.note_time <= 0. && w.nearby.0.is_none();
                if guide && meter.idle > 4. {
                    value.clear();
                }
                noted = !value.is_empty();
            }
            Label::Task => {
                // Na luta contra o chefe, os ícones sobre ele já dizem o que fazer.
                if meter.fight > 10. && !w.heroes.iter().any(|(_, v)| v.downed.is_some()) {
                    value.clear();
                }
                tasked = !value.is_empty();
            }
            _ => {}
        }
        if let Some(mut text) = text {
            write(&mut text, value);
        } else if let Some(mut rich) = rich {
            // A dois, o que é da Mine mostra os botões dela.
            let hers = match tag {
                Label::Runes | Label::Key(5) => true,
                // Com o Rudeus caído, quem reanima é ela.
                Label::Task => rudeus.1.downed.is_some() || value.contains("Mine"),
                _ => false,
            };
            Rich::say(&mut rich, &value, gears[usize::from(hers)]);
        }
    }
    for (back, mut vis) in &mut icons.p5() {
        show(
            &mut vis,
            if *back == Backing::Notice {
                noted
            } else {
                tasked
            },
        );
    }
}

fn line<'a>(
    tag: &Label,
    w: &World3d,
    get: impl Fn(HeroId) -> (&'a Hero, &'a Vitality),
    boss: Option<&Enemy>,
    skills: &[Action; 6],
    fps: u32,
) -> String {
    let (run, mode, shop) = (&*w.run, *w.mode, &*w.shop);
    let coop = mode == ControlMode::LocalCoop;
    let mine = get(HeroId::Mine);
    let down = w.heroes.iter().any(|(_, v)| v.downed.is_some());
    match *tag {
        Label::Name(id) => {
            let name = if id == HeroId::Rudeus {
                "Rudeus"
            } else {
                "Mine"
            };
            let who = if coop {
                if id == HeroId::Rudeus { "P1" } else { "P2" }
            } else if mode.human(id) {
                "Você"
            } else {
                "IA"
            };
            format!("{name}  ·  {who}")
        }
        Label::Health(id) => {
            let v = get(id).1;
            if let Some(t) = v.downed {
                format!("Caído   {:.0} s", t.ceil())
            } else {
                format!("{:.0} / {:.0} PV", v.hp.ceil(), v.max)
            }
        }
        Label::Stats(id) if get(id).1.downed.is_some() => {
            format!("Reanimação   {:.0}%", 100. * get(id).1.revive / 1.2)
        }
        Label::Stats(HeroId::Rudeus) => format!(
            "Sucata   {}      Carga   {} / {}",
            shop.scrap, w.pool.used, w.pool.max
        ),
        Label::Stats(HeroId::Mine) => format!(
            "Mana   {:.0}      {}",
            mine.0.mana,
            mine.0.runes.effect(w.gear.book.favorite).name()
        ),
        Label::Loadout(id) if get(id).1.heal_cd > 0. && !mode.human(id) => {
            format!("Cura em {:.0} s", get(id).1.heal_cd.ceil())
        }
        Label::Loadout(HeroId::Rudeus) if run.room < 2 => "Oficina na sala 2".into(),
        Label::Loadout(HeroId::Rudeus) => {
            let grid = &w.gear.projects(run.upgraded)[shop.slot];
            format!(
                "{}   ·   {}{}   ·   {} sucata",
                shop.slot + 1,
                grid.name(),
                if grid.armored() { " blindada" } else { "" },
                grid.summary().scrap
            )
        }
        Label::Loadout(HeroId::Mine) => {
            let queue = mine.0.runes;
            match queue.0 {
                [Some(_), Some(_)] => {
                    let e = queue.effect(w.gear.book.favorite);
                    format!("            {}: {}", e.name(), e.verb())
                }
                [Some(a), _] => format!("      {}   +   outra runa?", a.name()),
                _ => String::new(),
            }
        }
        // Só quando `Loadout` não diz nada: os ícones da fila ficam no mesmo lugar.
        Label::Runes
            if mine.0.runes.0[0].is_some()
                || (mine.1.heal_cd > 0. && !mode.human(HeroId::Mine)) =>
        {
            String::new()
        }
        Label::Runes => "{1|A} Fogo  ·  {2|B} Água  ·  {3|X} Terra  ·  {4|Y} Ar".into(),
        Label::Stage => {
            let mood = if run.engaged {
                "COMBATE"
            } else {
                "EXPLORAÇÃO"
            };
            match run.room {
                VILLAGE => format!("VILA     ·     {} FRAGMENTOS", w.progress.fragments),
                1..=4 => format!("PRÓLOGO     ·     SALA {} DE 4     ·     {mood}", run.room),
                REACTOR.. => format!("REATOR     ·     {mood}"),
                room => format!(
                    "{}     ·     FASE {} DE 4     ·     {mood}",
                    Sector::of(room).map_or("", Sector::name).to_uppercase(),
                    room % 10 + 1
                ),
            }
        }
        Label::Title => run.title().into(),
        Label::Boss => boss.map_or(String::new(), |b| b.label().into()),
        Label::Task if down => "Aproxime-se do aliado e segure {C|R3} para reanimar.".into(),
        // As dicas das fases citam as teclas entre parênteses. As runas são de Mine.
        Label::Task => [
            ("(1)", "{1|A}"),
            ("(2)", "{2|B}"),
            ("(3)", "{3|X}"),
            ("(4)", "{4|Y}"),
            ("(J)", "{J|RT}"),
            ("(K)", "{K|LT}"),
            ("(E)", "{E|RB}"),
        ]
        .into_iter()
        .fold(task(w), |s, (key, buttons)| s.replace(key, buttons)),
        Label::Notice if run.note_time > 0. => run.note.clone(),
        Label::Notice if w.nearby.0.is_some() => match w.nearby.0 {
            Some(Contact::Npc(n)) => format!("{{E|RB}} Conversar com {}", n.name()),
            Some(Contact::Door(Doorway::Sector(s))) => format!("{{E|RB}} Entrar: {}", s.name()),
            _ => "{E|RB} Portão do Reator".into(),
        },
        Label::Notice if shop.preview && mode.human(HeroId::Rudeus) => {
            "{1,2,3|lados,cima} Projeto  ·  {R|baixo} Girar  ·  {E|RB} Implantar  ·  {H|B} Desmontar"
                .into()
        }
        Label::Notice => String::new(),
        Label::Assist => "{F|L3} Mine  ·  {Z|R3,RT} pedir".into(),
        Label::Key(i) => skills[i].0.into(),
        Label::Action(i) if skills[i].3 > 0. && i >= 3 => {
            format!("{}  {:.0}s", skills[i].1, skills[i].3.ceil())
        }
        Label::Action(i) => skills[i].1.into(),
        Label::Guide(0) => "{WASD|L} Mover".into(),
        Label::Guide(1) => "{Setas|R} Mirar".into(),
        Label::Guide(2) => "{Esc|start} Pausa".into(),
        Label::Guide(_) if run.engaged => "Em combate".into(),
        Label::Guide(_) => "{Tab|select} Oficina".into(),
        Label::Fps if w.settings.show_fps => format!("{fps} fps"),
        Label::Fps => String::new(),
    }
}

fn task(w: &World3d) -> String {
    let run = &*w.run;
    if run.room == VILLAGE {
        let met = |n: NpcId| w.progress.saw(&format!("{}-0", n.name()));
        return if !met(NpcId::Brasa) {
            "Siga a raposa Faísca até Mestra Brasa, na forja."
        } else if w.progress.cleared.len() <= 4 && !met(NpcId::Varga) {
            "Siga a raposa até a Capitã Varga. Ela cuida dos portais."
        } else if w.progress.count() == 4 {
            "O portão do Reator abriu, ao norte da praça."
        } else {
            "Escolha um portal ao norte. Os moradores têm conselhos e melhorias."
        }
        .into();
    }
    let hint = run.objective(
        &w.gear,
        w.blocks.iter().any(|b| b.kind == BlockKind::CrystalPrism),
        w.blocks.iter().any(|b| b.kind == BlockKind::MiniBallista),
        *w.mode,
    );
    let Some(stage) = stage(run.room).filter(|_| !run.cleared) else {
        return hint;
    };
    let foes = w.enemies.iter().filter(|(e, _)| !e.boss).count();
    match stage.steps[run.step].goal {
        Goal::Boss(_) => hint,
        Goal::Waves(_) if run.wave == 0 => {
            "Avancem quando estiverem prontos   ·   {Tab|select} Oficina".into()
        }
        Goal::Waves(waves) if waves.len() > 1 => format!(
            "{hint}   ·   onda {} de {}, {foes} inimigos",
            run.wave.clamp(1, waves.len()),
            waves.len()
        ),
        Goal::Waves(_) => format!("{hint}   ·   {foes} inimigos"),
        Goal::Plates(_, hold) if run.hold > 0. && hold > 0.7 => {
            format!("Segure!   {:.0}%", 100. * (run.hold / hold).min(1.))
        }
        _ => format!("{} / {}   ·   {hint}", run.step + 1, stage.steps.len()),
    }
}
