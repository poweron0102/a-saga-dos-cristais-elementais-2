//! A HUD: só fica na tela o que muda a próxima decisão. Um kit por herói nos cantos
//! de baixo, que entra na luta e sai sozinho. O resto aparece onde acontece.
use super::{
    Body, Pose, Stage,
    cues::Air,
    pics::{self, Pic, Shot, Studio},
    widgets::*,
};
use crate::game::{
    camera::MainCamera,
    prologue::{
        game::{Game, Hint, Voice},
        kit::Good,
    },
    rules::{
        MINE, Phase, RUDEUS,
        boiler::Act,
        land::SCALE,
        parts::Part,
        spell::{Circle, Rune},
    },
    ui::{CREAM, Device, GOLD, INK, Icon, PINK, Ui, rect},
    visuals::art::color,
};
use bevy::{asset::LoadedFolder, prelude::*, ui::BackgroundGradient};
use std::f32::consts::{PI, TAU};

/// Segundos que os kits ficam depois da última luta ou uso.
const STAY: f32 = 6.;
const TITLE: f32 = 2.75;
/// O anel de vida abre embaixo.
const SPREAD: f32 = 0.75;
const RING_START: f32 = PI * 1.25;
const RAIL: u32 = 0x26374f;
const CHARGE_INK: u32 = 0xf7c576;
const MANA_INK: u32 = 0x5fb8ff;

/// O que obriga a montar os kits de novo.
#[derive(Clone, PartialEq)]
struct Sign {
    who: usize,
    coop: bool,
    pad: bool,
    ride: bool,
    bench: bool,
    plans: [bool; 4],
    circles: [Circle; 4],
}

struct Slot {
    root: Entity,
    photo: Entity,
    second: Option<Entity>,
    frame: Entity,
    pie: Entity,
    secs: Entity,
    bar: Entity,
    fill: Entity,
    glow: Entity,
    doses: Vec<Entity>,
    cap: Entity,
    price: Entity,
    pulse: f32,
    shake: f32,
    waited: bool,
}

struct Kit {
    root: Entity,
    size: Vec2,
    face: Entity,
    ring: Entity,
    resource: Entity,
    portrait: Entity,
    wait: Entity,
    seals: Entity,
    life: Entity,
    stock: Entity,
    shelf: Entity,
    slots: Vec<Slot>,
    /// Zero dentro da tela, um fora dela.
    out: f32,
    seen: f32,
    lost: f32,
    shake: f32,
    dry: f32,
    big: f32,
}

struct Talk {
    root: Entity,
    face: Entity,
    said: Entity,
    rest: Entity,
    serial: u32,
    left: f32,
    top: bool,
}

struct Pointer {
    root: Entity,
    disc: Entity,
    arrow: Entity,
    head: Entity,
    pic: Entity,
    gem: Entity,
}

struct Prompt {
    root: Entity,
    key: Option<(Key, Pic)>,
    inside: Entity,
}

#[derive(Resource)]
pub struct Hud {
    /// Os desenhos ficam carregados, senão o primeiro uso de cada um pisca vazio.
    _pictures: Handle<LoadedFolder>,
    /// O nó de fora, que se apaga, e o de dentro.
    top: Entity,
    root: Entity,
    kits: Option<(Sign, [Kit; 2])>,
    bars: [Entity; 2],
    bars_in: f32,
    curtain: Entity,
    edge: Entity,
    title: [Entity; 5],
    title_at: (u32, f32),
    talk: Option<Talk>,
    hint: Option<(Hint, Entity, f32)>,
    hint_sign: Option<(Hint, usize, bool)>,
    teach: Option<(Entity, [Entity; 3])>,
    found: Vec<(Good, Entity, Entity, Entity)>,
    parts: Entity,
    /// Os quatro quartos da vida da Caldeira: moldura, vida e o rastro do que saiu.
    limbs: Vec<(Entity, Entity, Entity)>,
    /// O retrato dela em camadas, na mesma ordem dos quartos. O corpo é o último.
    layers: Vec<Entity>,
    drained: [f32; 4],
    all: Entity,
    all_sign: Option<String>,
    pointers: Vec<Pointer>,
    prompts: Vec<Prompt>,
    numbers: Vec<Entity>,
    signal: Entity,
    signal_left: f32,
    told: Option<String>,
    aim: Entity,
    aim_sign: Option<(usize, u32, Vec<usize>)>,
    last: f32,
    last_charge: u32,
    clock: f32,
    mark: Option<(Vec2, f32)>,
}

impl Hud {
    /// Alguém usou o kit: ele volta à tela.
    fn wake(&mut self) {
        self.last = self.clock;
    }
}

pub fn build(mut ui: Ui, studio: Res<Studio>) {
    let (top, root) = sheet(&mut ui, 4);
    let pictures = ui.assets.load_folder("ui/hud");
    let edge = studio.pic(
        &mut ui,
        root,
        rect(-1280., -720., 3840., 2160.),
        Pic::File("vinheta"),
    );
    // A borda vermelha acompanha a janela, e não a tela de 16:9.
    ui.cmd.entity(edge).insert((
        ChildOf(top),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            ..default()
        },
        Visibility::Hidden,
    ));
    let mut numbers = vec![];
    for _ in 0..14 {
        let e = ui.label(root, 0., 0., "", 21., CREAM);
        ui.cmd.entity(e).insert((shadow(), Visibility::Hidden));
        numbers.push(e);
    }
    let pointers = (0..8).map(|_| pointer(&mut ui, &studio, root)).collect();
    let prompts = (0..3)
        .map(|_| {
            let e = loose(&mut ui, root, 0., 0.);
            let inside = row(&mut ui, e, 6.);
            Prompt {
                root: e,
                key: None,
                inside,
            }
        })
        .collect();
    let signal = loose(&mut ui, root, 0., 0.);
    let aim = loose(&mut ui, root, 0., 0.);
    let bars = [-760., 720.].map(|y| ui.panel(root, rect(-1280., y, 3840., 760.), 0x05080f, 1.));
    let title = title(&mut ui, &studio, root);
    let parts = ui
        .cmd
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                top: px(8),
                width: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(6),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let all = ui.panel(root, rect(20., 16., 367., 0.), 0x0b1424, 0.86);
    ui.cmd.entity(all).insert((
        Visibility::Hidden,
        Node {
            position_type: PositionType::Absolute,
            left: px(20),
            top: px(16),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            padding: UiRect::axes(px(17), px(12)),
            border_radius: BorderRadius::px(14., 5., 14., 5.),
            ..default()
        },
    ));
    let curtain = ui.panel(root, rect(-1280., -720., 3840., 2160.), 0x05080f, 1.);
    ui.cmd.entity(curtain).insert(GlobalZIndex(30));
    ui.cmd.insert_resource(Hud {
        _pictures: pictures,
        top,
        root,
        kits: None,
        bars,
        bars_in: 0.,
        curtain,
        edge,
        title,
        title_at: (0, 99.),
        talk: None,
        hint: None,
        hint_sign: None,
        teach: None,
        found: vec![],
        parts,
        limbs: vec![],
        layers: vec![],
        drained: [1.; 4],
        all,
        all_sign: None,
        pointers,
        prompts,
        numbers,
        signal,
        signal_left: 0.,
        told: None,
        aim,
        aim_sign: None,
        last: -99.,
        last_charge: 0,
        clock: 0.,
        mark: None,
    });
}

pub fn close(mut commands: Commands, hud: Option<Res<Hud>>) {
    if let Some(hud) = hud {
        commands.entity(hud.top).despawn();
    }
    commands.remove_resource::<Hud>();
}

fn title(ui: &mut Ui, studio: &Studio, root: Entity) -> [Entity; 5] {
    let shade = studio.pic(ui, root, rect(180., 4., 920., 270.), Pic::File("sombra"));
    let hold = ui
        .cmd
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                left: px(140),
                width: px(1000),
                top: px(74),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let over = word(ui, hold, "", 15., GOLD, false);
    let name = word(ui, hold, "", 46., CREAM, true);
    let line = studio.pic(
        ui,
        hold,
        Node {
            width: px(340),
            height: px(62),
            ..default()
        },
        Pic::File("orn_titulo"),
    );
    [shade, hold, over, name, line]
}

fn pointer(ui: &mut Ui, studio: &Studio, root: Entity) -> Pointer {
    let e = loose(ui, root, 0., 0.);
    let arrow = ui
        .cmd
        .spawn((ChildOf(e), rect(-40., -40., 80., 80.), Pickable::IGNORE))
        .id();
    let head = studio.pic(ui, arrow, rect(64., 32., 13., 16.), Pic::File("seta"));
    let mut node = rect(-21., -21., 42., 42.);
    node.border = UiRect::all(px(3));
    node.border_radius = BorderRadius::MAX;
    let disc = ui.panel(e, node, 0x0b1424, 1.);
    ui.cmd.entity(disc).insert(BorderColor::all(color(GOLD)));
    let mut node = rect(-18., -18., 36., 36.);
    node.border_radius = BorderRadius::MAX;
    let pic = studio.pic(ui, e, node, Pic::File("r_mine"));
    let gem = studio.pic(ui, e, rect(-13., -20., 26., 40.), Pic::File("marca"));
    Pointer {
        root: e,
        disc,
        arrow,
        head,
        pic,
        gem,
    }
}

/// Selo com o número dentro: coração, engrenagem ou cristal.
fn seal(ui: &mut Ui, studio: &Studio, parent: Entity, name: &'static str, size: f32) -> Entity {
    let e = studio.pic(
        ui,
        parent,
        Node {
            width: px(size),
            height: px(size),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pic::File(name),
    );
    word(ui, e, "", size * 0.36, CREAM, false)
}

fn kit(ui: &mut Ui, studio: &Studio, root: Entity, who: usize, g: &Game, sign: &Sign) -> Kit {
    let left = who == RUDEUS;
    let shown: Vec<usize> = (0..4)
        .filter(|&i| {
            if left {
                sign.bench && sign.plans[i]
            } else {
                g.spells[i].valid()
            }
        })
        .collect();
    let size = Vec2::new(134. + shown.len() as f32 * 65., 134.);
    let x = if left { 18. } else { 1262. - size.x };
    let e = ui
        .cmd
        .spawn((
            ChildOf(root),
            rect(x, 704. - size.y, size.x, size.y),
            Pickable::IGNORE,
        ))
        .id();
    // ---------- rosto ----------
    let fx = if left { 15. } else { size.x - 119. };
    let face = ui
        .cmd
        .spawn((ChildOf(e), rect(fx, 26., 104., 104.), Pickable::IGNORE))
        .id();
    let bow = |ui: &mut Ui, grow: f32, wide: f32| {
        let mut node = rect(-grow, -grow, 104. + grow * 2., 104. + grow * 2.);
        node.border = UiRect::all(px(wide));
        node.border_radius = BorderRadius::MAX;
        ui.cmd
            .spawn((
                ChildOf(face),
                node,
                BorderGradient::default(),
                Pickable::IGNORE,
            ))
            .id()
    };
    let (bed_grow, ring_grow, res_grow) = if left {
        (14.5, 12., 2.5)
    } else {
        (11.5, 9., -0.5)
    };
    let bed = bow(ui, bed_grow, 20.5);
    const CAP: f32 = 0.008;
    ui.cmd.entity(bed).insert(BorderGradient::from(pie(
        RING_START - CAP * TAU,
        &[(SPREAD + CAP * 2., color(INK)), (1., Color::NONE)],
    )));
    let ring = bow(ui, ring_grow, 7.5);
    let h = &g.world.heroes[who];
    let life_now = (h.hp / h.max).clamp(0., 1.);
    ui.cmd.entity(ring).insert(BorderGradient::from(pie(
        RING_START,
        &[
            (life_now * SPREAD, health_ink(life_now)),
            (SPREAD, color(RAIL)),
            (1., Color::NONE),
        ],
    )));
    let resource = bow(ui, res_grow, 4.5);
    let charge_now: u32 = g
        .world
        .machines
        .iter()
        .filter(|m| m.phase != Phase::Dormant)
        .map(|m| m.charge)
        .sum();
    let stock_now = if left {
        charge_now as f32 / g.world.limits.field.max(1) as f32
    } else {
        g.world.mana / 100.
    }
    .clamp(0., 1.);
    let stock_ink = color(if left { CHARGE_INK } else { MANA_INK });
    ui.cmd.entity(resource).insert(BorderGradient::from(pie(
        RING_START,
        &[
            (stock_now * SPREAD, stock_ink),
            (SPREAD, color(RAIL)),
            (1., Color::NONE),
        ],
    )));
    ui.panel(face, circle(104., 0.13), 0x16233a, 1.);
    let name = if left { "r_rudeus" } else { "r_mine" };
    let inset = if left { 0.17 } else { 0.155 };
    let portrait = studio.pic(ui, face, circle(104., inset), Pic::File(name));
    let frame = if left { "m_rudeus" } else { "m_mine" };
    let frame_rect = if left {
        rect(3., 3., 98., 98.)
    } else {
        rect(0., 0., 104., 104.)
    };
    studio.pic(ui, face, frame_rect, Pic::File(frame));
    let hold = ui
        .cmd
        .spawn((
            ChildOf(face),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..rect(0., 0., 104., 104.)
            },
            Pickable::IGNORE,
        ))
        .id();
    let wait = word(ui, hold, "", 28., CREAM, false);
    let seals = ui
        .cmd
        .spawn((
            ChildOf(face),
            Node {
                justify_content: JustifyContent::Center,
                column_gap: px(3),
                ..rect(-20., -64., 144., 46.)
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let life = seal(ui, studio, seals, "s_vida", 46.);
    let stock = seal(
        ui,
        studio,
        seals,
        if left { "s_carga" } else { "s_mana" },
        46.,
    );
    // ---------- casas ----------
    let shelf = ui
        .cmd
        .spawn((
            ChildOf(e),
            Node {
                column_gap: px(5),
                justify_content: if left {
                    JustifyContent::Start
                } else {
                    JustifyContent::End
                },
                align_items: AlignItems::End,
                ..rect(if left { 137. } else { 0. }, 65., size.x - 137., 64.)
            },
            Pickable::IGNORE,
        ))
        .id();
    let slots = shown
        .iter()
        .map(|&i| slot(ui, studio, shelf, who, i, g, sign));
    Kit {
        root: e,
        size,
        face,
        ring,
        resource,
        portrait,
        wait,
        seals,
        life,
        stock,
        shelf,
        slots: slots.collect(),
        out: 1.,
        seen: g.world.heroes[who].hp,
        lost: 0.,
        shake: 0.,
        dry: 0.,
        big: 1.,
    }
}

fn circle(size: f32, inset: f32) -> Node {
    let (a, b) = (size * inset, size * (1. - inset * 2.));
    Node {
        border_radius: BorderRadius::MAX,
        ..rect(a, a, b, b)
    }
}

/// Onde cada casa fica na fila original, de 0 a 3.
#[derive(Component)]
pub struct Index(usize);

fn slot(
    ui: &mut Ui,
    studio: &Studio,
    shelf: Entity,
    who: usize,
    i: usize,
    g: &Game,
    sign: &Sign,
) -> Slot {
    let left = who == RUDEUS;
    let (w, h) = if left { (60., 60.) } else { (57., 62.) };
    let e = ui
        .cmd
        .spawn((
            ChildOf(shelf),
            Index(i),
            Node {
                width: px(w),
                height: px(h),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let glow = studio.pic(
        ui,
        e,
        rect(-16., -16., w + 32., h + 32.),
        Pic::File("sombra"),
    );
    ui.cmd.entity(glow).insert(Visibility::Hidden);
    let (photo, second) = if left {
        ui.panel(e, rect(6., 6., 48., 48.), 0x2b4164, 1.);
        let photo = studio.pic(ui, e, rect(3., 3., 54., 54.), Pic::Shot(Shot::Plan(i)));
        (photo, None)
    } else {
        let spell = &g.spells[i];
        let tone = spell.first().map_or(0xe9b8ff, |n| n.effect.color());
        let bed = studio.pic(ui, e, rect(5., 4., 47., 54.), Pic::File("hex"));
        let mix = color(tone).mix(&color(0x14213a), 0.62);
        ui.cmd.entity(bed).insert(ImageNode {
            color: mix,
            ..studio.image(&ui.assets, Pic::File("hex"))
        });
        let first = spell.first();
        let form = first.map_or(Pic::File("s_mana"), |n| pics::rune(Rune::Form(n.form)));
        let photo = studio.pic(ui, e, rect(11., 14., 35., 35.), form);
        let second = first.map(|n| {
            let node = rect(32., 9., 20., 20.);
            studio.pic(ui, e, node, pics::effect(n.effect))
        });
        (photo, second)
    };
    let mut node = if left {
        rect(6., 6., 48., 48.)
    } else {
        rect(5., 6., 47., 50.)
    };
    if !left {
        node.border_radius = BorderRadius::all(px(20));
    }
    node.align_items = AlignItems::Center;
    node.justify_content = JustifyContent::Center;
    let pie = ui
        .cmd
        .spawn((
            ChildOf(e),
            node,
            BackgroundGradient::default(),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let secs = word(ui, pie, "", 22., CREAM, false);
    let frame = studio.pic(
        ui,
        e,
        rect(0., 0., w, h),
        Pic::File(if left { "m_maquina" } else { "m_magia" }),
    );
    let bar = ui.panel(e, rect(9., -8., 42., 5.), INK, 1.);
    ui.cmd.entity(bar).insert(Visibility::Hidden);
    let fill = ui.panel(
        bar,
        Node {
            width: percent(100),
            height: percent(100),
            ..default()
        },
        0x7af0c0,
        1.,
    );
    let drops = ui
        .cmd
        .spawn((
            ChildOf(e),
            Node {
                justify_content: JustifyContent::Center,
                column_gap: px(2),
                ..rect(0., h - 18., w, 7.)
            },
            Pickable::IGNORE,
        ))
        .id();
    let doses = if left {
        (0..5)
            .map(|_| {
                let node = Node {
                    width: px(8),
                    height: px(8),
                    ..default()
                };
                let e = studio.pic(ui, drops, node, Pic::File("losango"));
                ui.cmd.entity(e).insert(Visibility::Hidden);
                e
            })
            .collect()
    } else {
        vec![]
    };
    let cap_at = ui
        .cmd
        .spawn((
            ChildOf(e),
            Node {
                justify_content: JustifyContent::Center,
                ..rect(-10., h - 13., w + 20., 24.)
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let deed = if left {
        Deed::Summon(i)
    } else if sign.coop || sign.who == MINE || sign.ride {
        Deed::Cast(i)
    } else {
        Deed::Ask(i)
    };
    for k in keys(deed, sign.who, sign.pad) {
        cap(ui, studio, cap_at, k, 20.);
    }
    let price_at = ui
        .cmd
        .spawn((
            ChildOf(e),
            rect(w / 2. - 20., -46., 40., 40.),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let price = seal(
        ui,
        studio,
        price_at,
        if left { "s_carga" } else { "s_mana" },
        40.,
    );
    let cost = if left {
        g.kit.plans[i].charge()
    } else {
        g.spells[i].mana
    };
    ui.cmd.entity(price).insert(Text::new(cost.to_string()));
    Slot {
        root: e,
        photo,
        second,
        frame,
        pie,
        secs,
        bar,
        fill,
        glow,
        doses,
        cap: cap_at,
        price: price_at,
        pulse: 0.,
        shake: 0.,
        waited: false,
    }
}

type Eye<'w, 's> = Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>;

#[allow(clippy::too_many_arguments)]
pub fn refresh(
    time: Res<Time>,
    stage: Res<Stage>,
    studio: Res<Studio>,
    air: Res<Air>,
    device: Res<Device>,
    camera: Eye,
    mut hud: ResMut<Hud>,
    mut ui: Ui,
    mut b: Brush,
    slots: Query<&Index>,
) {
    let g = stage.game();
    let g = &*g;
    let dt = time.delta_secs().min(0.1);
    let hud = &mut *hud;
    hud.clock += dt;
    let sight = Sight {
        camera: camera.0,
        eye: camera.1,
    };
    let see = stage.see && !g.scene;
    let live = !stage.halted;
    b.show(hud.root, live);
    kits(hud, &mut ui, &mut b, &studio, g, device.0, see, dt, &slots);
    screens(hud, &mut b, g, dt, see);
    talk(hud, &mut ui, &mut b, &studio, g, dt);
    hints(hud, &mut ui, &mut b, &studio, g, device.0, see);
    found(hud, &mut ui, &mut b, &studio, g);
    limbs(hud, &mut ui, &mut b, &studio, g, dt);
    list(hud, &mut ui, &mut b, &studio, g, device.0, see);
    around(hud, &mut ui, &mut b, &studio, &stage, g, &sight, device.0);
    signal(hud, &mut ui, &mut b, &studio, &stage, g, &sight, dt);
    aiming(hud, &mut ui, &mut b, &studio, g, &sight, device.0);
    for (k, e) in hud.numbers.iter().enumerate() {
        // Só a pancada forte vira número.
        let hit = air.numbers.iter().filter(|n| n.1 >= 25.).nth(k);
        b.show(*e, hit.is_some());
        let Some((at, value, age, strong)) = hit else {
            continue;
        };
        let p = sight.at(*at);
        let pop = 1. + (1. - (age / 0.14).min(1.)) * 0.7;
        b.text(*e, &format!("{}", value.round()));
        b.place(*e, p - Vec2::new(13., 13.), pop, 0.);
        let c = color(if *strong { 0xffd25a } else { CREAM });
        b.ink(*e, c.with_alpha(((0.8 - age) * 4.).clamp(0., 1.)));
    }
}

#[allow(clippy::too_many_arguments)]
fn kits(
    hud: &mut Hud,
    ui: &mut Ui,
    b: &mut Brush,
    studio: &Studio,
    g: &Game,
    pad: bool,
    see: bool,
    dt: f32,
    index: &Query<&Index>,
) {
    let w = &g.world;
    let sign = Sign {
        who: g.who,
        coop: g.coop,
        pad,
        ride: g.rider_casts() || w.fleeing,
        bench: g.kit.bench,
        plans: std::array::from_fn(|i| g.kit.plans[i].ready()),
        circles: g.kit.circles.clone(),
    };
    if hud.kits.as_ref().is_none_or(|k| k.0 != sign) {
        let old = hud.kits.take().map(|(_, kits)| {
            kits.map(|k| {
                ui.cmd.entity(k.root).despawn();
                (k.out, k.big, k.seen, k.lost, k.dry)
            })
        });
        let mut fresh = [RUDEUS, MINE].map(|who| kit(ui, studio, hud.root, who, g, &sign));
        if let Some(old) = old {
            for (k, o) in fresh.iter_mut().zip(old) {
                (k.out, k.big, k.seen, k.lost, k.dry) = o;
            }
        }
        hud.kits = Some((sign, fresh));
        return;
    }
    // ---------- quando ficam na tela ----------
    let charge: u32 = w
        .machines
        .iter()
        .filter(|m| m.phase != Phase::Dormant)
        .map(|m| m.charge)
        .sum();
    let boss = w.boiler.as_ref().is_some_and(|b| !b.over);
    let panic = w.machines.iter().any(|m| m.panic > 0.);
    if w.fighting() || boss && !g.scene || w.fleeing {
        hud.last = hud.clock;
    }
    if g.cast_wait > 0.2 || panic || !g.scene && (g.ghost.is_some() || charge != hud.last_charge) {
        hud.last = hud.clock;
    }
    hud.last_charge = charge;
    let teach = matches!(g.hint, Some((Hint::Ask | Hint::Cast | Hint::Flee, _)));
    let on = see || g.ghost.is_some() || g.teach_summon || teach || hud.clock - hud.last < STAY;
    let clock = hud.clock;
    let Some((_, kits)) = &mut hud.kits else {
        return;
    };
    for (who, k) in kits.iter_mut().enumerate() {
        let left = who == RUDEUS;
        let h = &w.heroes[who];
        let bad = h.down > 0. || h.hp < 60. && !w.fleeing;
        let want = (on || bad) && !g.scene;
        // Entrar é rápido e sair é lento.
        let pace = if want { dt / 0.16 } else { -dt / 0.55 };
        k.out = (k.out - pace).clamp(0., 1.);
        let big = if g.coop || who == g.who { 1. } else { 0.76 };
        k.big += (big - k.big) * (1. - (-14. * dt).exp());
        let side = if left { -0.5 } else { 0.5 };
        let ease = k.out * k.out;
        let at = Vec2::new(
            side * (1. - k.big) * k.size.x,
            0.5 * (1. - k.big) * k.size.y + ease * 190.,
        );
        b.place(k.root, at, k.big, 0.);
        b.show(k.root, k.out < 0.99);
        b.show(k.shelf, on);
        // ---------- rosto ----------
        if h.hp < k.seen - 0.5 {
            k.shake = 0.28;
        }
        k.lost = if h.hp > k.lost {
            h.hp
        } else {
            k.lost - (k.lost - h.hp) * (1. - (-4. * dt).exp())
        };
        k.seen = h.hp;
        k.shake = (k.shake - dt).max(0.);
        k.dry = (k.dry - dt).max(0.);
        let life = (h.hp / h.max).clamp(0., 1.);
        let lost = (k.lost / h.max).clamp(life, 1.);
        let low = h.down <= 0. && life < 0.35;
        let beat = if low {
            let t = (clock / 1.65).fract();
            0.1 * (1. - (t / 0.22).min(1.)) + 0.06 * (1. - ((t - 0.3).abs() / 0.1).min(1.))
        } else {
            0.
        };
        let jerk = (clock * 70.).sin() * 5. * (k.shake / 0.28).min(1.);
        b.place(k.face, Vec2::new(jerk, 0.), 1. + beat, 0.);
        b.ring(
            k.ring,
            RING_START,
            &[
                (life * SPREAD, health_ink(life)),
                (lost * SPREAD, color(CREAM)),
                (SPREAD, color(RAIL)),
                (1., Color::NONE),
            ],
        );
        let stock = if left {
            charge as f32 / w.limits.field.max(1) as f32
        } else {
            w.mana / 100.
        }
        .clamp(0., 1.);
        let stock_ink = color(if k.dry > 0. {
            CREAM
        } else if left {
            CHARGE_INK
        } else {
            MANA_INK
        });
        b.ring(
            k.resource,
            RING_START,
            &[
                (stock * SPREAD, stock_ink),
                (SPREAD, color(RAIL)),
                (1., Color::NONE),
            ],
        );
        let down = h.down > 0.;
        b.tint(
            k.portrait,
            if down {
                Color::srgb(0.32, 0.34, 0.42)
            } else {
                Color::WHITE
            },
        );
        let secs = if down {
            format!("{}", h.down.ceil())
        } else {
            String::new()
        };
        b.text(k.wait, &secs);
        b.show(k.seals, see);
        if see {
            b.text(k.life, &format!("{}", h.hp.ceil()));
            let n = if left { charge } else { w.mana as u32 };
            b.text(k.stock, &n.to_string());
        }
        for s in &mut k.slots {
            let Ok(i) = index.get(s.root).map(|i| i.0) else {
                continue;
            };
            s.pulse = (s.pulse - dt).max(0.);
            s.shake = (s.shake - dt).max(0.);
            let jerk = (clock * 70.).sin() * 5. * (s.shake / 0.28).min(1.);
            let mut lift = Vec2::new(jerk, 0.);
            let mut scale = 1. + (s.pulse / 0.5) * 0.18;
            let mut tone = Color::WHITE;
            let mut frame = Color::WHITE;
            let mut wait = 0.;
            let mut whole = 1.;
            if left {
                let m = w
                    .machines
                    .iter()
                    .find(|m| m.slot == Some(i) && m.phase != Phase::Dormant);
                if m.is_none() {
                    (wait, whole) = (g.waits[i], g.wait_max[i]);
                }
                b.show(s.bar, m.is_some());
                b.show(s.glow, m.is_some());
                if let Some(m) = m {
                    let f = m.health();
                    b.wide(s.fill, f);
                    b.fill(s.fill, metal_ink(f));
                    let flash = m.panic > 0. && (clock * 14.).sin() > 0.;
                    let ink = if flash { 0xff4a2a } else { 0x3fd79a };
                    b.tint(s.glow, color(ink).with_alpha(0.55));
                    if flash {
                        frame = Color::srgb(1.8, 0.7, 0.5);
                    }
                }
                let dose = m.and_then(|m| {
                    m.blocks.iter().find_map(|x| {
                        let c = x.charge.as_ref().filter(|_| x.part == Part::Reliquary)?;
                        let effect = c.spell.first()?.effect;
                        Some((color(effect.color()), (c.left - 0.05).ceil() as usize))
                    })
                });
                for (n, e) in s.doses.iter().enumerate() {
                    b.show(*e, dose.is_some_and(|d| n < d.1));
                    if let Some(d) = dose {
                        b.tint(*e, d.0);
                    }
                }
                if let Some(gh) = &g.ghost {
                    if gh.slot == i {
                        lift.y -= 12.;
                        scale *= 1.12;
                    } else {
                        tone = Color::WHITE.with_alpha(0.45);
                        frame = tone;
                    }
                }
            } else {
                if g.cast_max > 0.5 {
                    (wait, whole) = (g.cast_wait, g.cast_max);
                }
                if g.last_cast == Some(i) && g.cast_wait > 0.3 && s.pulse <= 0. && wait == 0. {
                    s.pulse = 0.25;
                }
                if w.mana < g.spells[i].mana as f32 {
                    tone = Color::srgb(0.4, 0.42, 0.5);
                    frame = tone;
                }
            }
            let waiting = wait > 0.05;
            if s.waited && !waiting {
                s.pulse = 0.5;
            }
            s.waited = waiting;
            b.show(s.pie, waiting);
            if waiting {
                let part = (wait / whole.max(0.1)).clamp(0., 1.);
                let ink = color(INK).with_alpha(0.86);
                b.pie(s.pie, &[(part, ink), (1., Color::NONE)]);
                tone = Color::srgb(0.55, 0.57, 0.62);
            }
            let secs = if waiting && wait > 0.4 && left {
                format!("{}", wait.ceil())
            } else {
                String::new()
            };
            b.text(s.secs, &secs);
            b.place(s.root, lift, scale, 0.);
            b.tint(s.photo, tone);
            if let Some(e) = s.second {
                b.tint(e, tone);
            }
            b.tint(s.frame, frame);
            let own = if left { g.teach_summon } else { teach };
            b.show(s.cap, see || own);
            b.show(s.price, see);
        }
    }
}

/// Faixas de cena, cortina, título e a borda vermelha.
fn screens(hud: &mut Hud, b: &mut Brush, g: &Game, dt: f32, see: bool) {
    let goal = f32::from(g.scene);
    hud.bars_in += (goal - hud.bars_in) * (1. - (-9. * dt).exp());
    let h = 74. * hud.bars_in;
    b.place(hud.bars[0], Vec2::new(0., h), 1., 0.);
    b.place(hud.bars[1], Vec2::new(0., -h), 1., 0.);
    for e in hud.bars {
        b.show(e, hud.bars_in > 0.01);
    }
    let dark = g.curtain.map_or(0., |c| c.alpha());
    b.show(hud.curtain, dark > 0.002);
    b.fill(hud.curtain, color(0x05080f).with_alpha(dark));

    // ---------- título ----------
    if hud.title_at.0 != g.titles && dark < 0.4 {
        hud.title_at = (g.titles, 0.);
    }
    hud.title_at.1 += dt;
    let t = hud.title_at.1;
    let total = 0.3 + TITLE;
    let mut alpha = (t / 0.3).min(1.).min((total + 0.5 - t) / 0.5).max(0.);
    if see {
        alpha = 0.;
    }
    let [shade, hold, over, name, line] = hud.title;
    let on = alpha > 0.002 && g.title.is_some();
    b.show(shade, on);
    b.show(hold, on);
    if let Some((above, what, bad)) = g.title.as_ref().filter(|_| on) {
        b.text(over, above);
        b.text(name, what);
        let c = color(if *bad { 0xff8a7a } else { CREAM });
        b.ink(name, c.with_alpha(alpha));
        b.ink(over, color(GOLD).with_alpha(alpha));
        b.tint(shade, color(INK).with_alpha(alpha * 0.82));
        b.tint(line, Color::WHITE.with_alpha(alpha));
        b.place(name, Vec2::ZERO, 0.96 + 0.09 * (t / 5.).min(1.), 0.);
        let open = 1. - (1. - (t / 0.55).min(1.)).powi(3);
        b.node(line, |n| n.width = px(340. * open.max(0.02)));
    }

    // ---------- pouca vida ----------
    let h = &g.world.heroes[g.who];
    let low = !g.coop && h.down <= 0. && h.hp / h.max < 0.35 && !g.scene;
    b.show(hud.edge, low);
    if low {
        let t = (hud.clock / 1.65).fract();
        let beat = 0.42 + 0.34 * (1. - (t / 0.3).min(1.));
        b.tint(hud.edge, color(0xc4231c).with_alpha(beat));
    }
}

fn talk(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, studio: &Studio, g: &Game, dt: f32) {
    let top = g.world.fleeing;
    if let Some(l) = &g.line
        && hud
            .talk
            .as_ref()
            .is_none_or(|t| t.serial != l.serial || t.top != top)
    {
        if let Some(old) = hud.talk.take() {
            ui.cmd.entity(old.root).despawn();
        }
        let (name, face, tone) = match l.who {
            Voice::Rudeus => ("Rudeus", "r_rudeus", GOLD),
            Voice::Mine => ("Mine", "r_mine", PINK),
        };
        let left = l.who == Voice::Rudeus;
        let mut node = Node {
            align_items: AlignItems::Center,
            column_gap: px(13),
            min_height: px(86),
            border: UiRect::all(px(2)),
            padding: UiRect::axes(px(15), px(10)),
            flex_direction: if left {
                FlexDirection::Row
            } else {
                FlexDirection::RowReverse
            },
            border_radius: if left {
                BorderRadius::px(22., 7., 22., 7.)
            } else {
                BorderRadius::px(7., 22., 7., 22.)
            },
            ..rect(414., 0., 452., 0.)
        };
        node.height = auto();
        // Na fuga o alto do meio é dela, e o lado esquerdo é só lava.
        if top {
            node.left = px(18);
            node.width = px(346);
        }
        node.top = if top { px(18) } else { auto() };
        node.bottom = if top { auto() } else { px(22) };
        let root = ui.panel(hud.root, node, 0x0b1424, 0.94);
        ui.cmd
            .entity(root)
            .insert((BorderColor::all(color(tone)), Pickable::IGNORE));
        let mut node = Node {
            width: px(67),
            height: px(67),
            flex_shrink: 0.,
            border: UiRect::all(px(2.5)),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        node.overflow = Overflow::clip();
        let face = studio.pic(ui, root, node, Pic::File(face));
        ui.cmd.entity(face).insert(BorderColor::all(color(tone)));
        let side = ui
            .cmd
            .spawn((
                ChildOf(root),
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    flex_basis: px(0),
                    ..default()
                },
            ))
            .id();
        word(ui, side, name, 14., tone, false);
        let text = ui.label(side, 0., 0., "", 17., CREAM);
        let font = ui.font(15.).with_font_size(17.);
        // O texto inteiro já ocupa o lugar, para a caixa não crescer com as letras.
        ui.cmd.entity(text).insert((
            Node::default(),
            TextLayout::default(),
            font.clone(),
            bevy::text::LineHeight::RelativeToFont(1.3),
        ));
        let said = ui
            .cmd
            .spawn((
                ChildOf(text),
                TextSpan::default(),
                font.clone(),
                TextColor(color(CREAM)),
            ))
            .id();
        let rest = ui
            .cmd
            .spawn((
                ChildOf(text),
                TextSpan::new(l.text),
                font,
                TextColor(Color::NONE),
            ))
            .id();
        hud.talk = Some(Talk {
            root,
            face,
            said,
            rest,
            serial: l.serial,
            left: 0.,
            top,
        });
    }
    let bars = hud.bars_in;
    let Some(t) = &mut hud.talk else { return };
    match &g.line {
        Some(l) if l.serial == t.serial => {
            let n = l
                .text
                .char_indices()
                .nth(l.shown as usize)
                .map_or(l.text.len(), |c| c.0);
            b.span(t.said, &l.text[..n]);
            b.span(t.rest, &l.text[n..]);
            t.left = (t.left + dt / 0.2).min(1.);
        }
        _ => t.left -= dt / 0.2,
    }
    if t.left <= 0. && g.line.is_none() {
        let old = hud.talk.take().unwrap();
        ui.cmd.entity(old.root).despawn();
        return;
    }
    let k = t.left.clamp(0., 1.);
    let away = (1. - k) * (1. - k) * if t.top { -130. } else { 130. };
    let lift = if t.top { 0. } else { -70. * bars };
    b.place(t.root, Vec2::new(0., away + lift), 1., 0.);
    let pop = ((k * PI).sin() * 0.12).max(0.);
    b.place(t.face, Vec2::ZERO, 1. + pop, -pop * 0.4);
}

fn hints(
    hud: &mut Hud,
    ui: &mut Ui,
    b: &mut Brush,
    studio: &Studio,
    g: &Game,
    pad: bool,
    see: bool,
) {
    let who = g.who;
    // Ninguém abre a Oficina no meio do soco.
    let boss = g.world.boiler.as_ref().is_some_and(|b| !b.over);
    let busy = g.scene || boss || g.world.fighting();
    let calm = |h: &Hint| !busy || !matches!(h, Hint::Bench | Hint::Book);
    let want = g.hint.map(|h| h.0).filter(calm).map(|h| (h, who, pad));
    if hud.hint_sign != want {
        if let Some((_, e, _)) = hud.hint.take() {
            ui.cmd.entity(e).despawn();
        }
        hud.hint_sign = want;
        if let Some((hint, who, pad)) = want {
            let e = strip(ui, hud.root);
            let icon = |i| Pic::Icon(i);
            let list: &[(Option<Pic>, Deed)] = match hint {
                Hint::Walk if g.coop => &[(None, Deed::Walk)],
                Hint::Walk => &[
                    (None, Deed::Walk),
                    (Some(Pic::File("i_trocar")), Deed::Swap),
                ],
                Hint::Melee => &[
                    (Some(icon(Icon::Hammer)), Deed::Hammer),
                    (Some(icon(Icon::Shield)), Deed::Guard),
                    (Some(Pic::File("i_esquiva")), Deed::Dodge),
                ],
                Hint::Ask => &[(Some(icon(Icon::Aim)), Deed::Ask(0))],
                Hint::Cast => &[(Some(icon(Icon::Aim)), Deed::Cast(0))],
                Hint::Bench => &[(Some(Pic::File("i_oficina")), Deed::Bench)],
                Hint::Book => &[(Some(icon(Icon::Book)), Deed::Bench)],
                Hint::Guard => &[(Some(icon(Icon::Shield)), Deed::Guard)],
                Hint::Drive => &[(None, Deed::Walk), (Some(Pic::File("i_sair")), Deed::Mount)],
                Hint::Flee => &[(None, Deed::Sway), (Some(icon(Icon::Aim)), Deed::Cast(0))],
            };
            for (pic, deed) in list {
                act(ui, studio, e, *pic, keys(*deed, who, pad));
            }
            hud.hint = Some((hint, e, hud.clock));
        }
    }
    if let Some((_, e, born)) = hud.hint {
        let k = ((hud.clock - born) / 0.3).clamp(0., 1.);
        let up = if g.scene || hud.bars_in > 0.5 {
            -90.
        } else {
            0.
        };
        b.place(e, Vec2::new(0., (1. - k) * 14. + up), 0.85 + 0.15 * k, 0.);
        b.show(e, !see && !g.teach_summon);
    }
    // ---------- segurar, mirar e soltar ----------
    let teach = g.teach_summon && g.ghost.is_none() && !g.scene;
    if teach && hud.teach.is_none() {
        let e = strip(ui, hud.root);
        let slot = (0..4).find(|&i| g.kit.plans[i].ready()).unwrap_or(0);
        let key = keys(Deed::Summon(slot), RUDEUS, pad)[0];
        let cap = cap(ui, studio, e, key, 34.);
        let hold = ui
            .cmd
            .spawn((
                ChildOf(e),
                Node {
                    width: px(64),
                    height: px(64),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let aim = studio.pic(ui, hold, rect(10., 10., 44., 44.), Pic::Icon(Icon::Aim));
        let car = studio.pic(
            ui,
            hold,
            rect(0., 0., 64., 64.),
            Pic::Shot(Shot::Plan(slot)),
        );
        hud.teach = Some((e, [cap, aim, car]));
    } else if !teach && let Some((e, _)) = hud.teach.take() {
        ui.cmd.entity(e).despawn();
    }
    if let Some((e, [cap, aim, car])) = hud.teach {
        let t = (hud.clock / 2.4).fract();
        let held = (0.14..0.56).contains(&t);
        b.place(cap, Vec2::new(0., if held { 3. } else { 0. }), 1., 0.);
        b.fill(cap, color(if held { 0xa8ffcf } else { CREAM }));
        b.show(aim, held);
        b.show(car, (0.56..0.98).contains(&t));
        let pop = ((t - 0.56) / 0.08).clamp(0., 1.);
        b.place(car, Vec2::ZERO, 0.6 + 0.4 * pop, 0.);
        b.show(e, !see);
    }
}

/// Fileira de dicas, no meio e embaixo, acima da conversa.
fn strip(ui: &mut Ui, root: Entity) -> Entity {
    ui.cmd
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(124),
                width: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(24),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// Um comando: o ícone do que faz e a tecla. O WASD vai em cruz.
fn act(ui: &mut Ui, studio: &Studio, parent: Entity, pic: Option<Pic>, keys: Vec<Key>) {
    let e = row(ui, parent, 7.);
    if let Some(pic) = pic {
        let node = Node {
            width: px(44),
            height: px(44),
            ..default()
        };
        studio.pic(ui, e, node, pic);
    }
    if keys.len() == 4 {
        let grid = ui
            .cmd
            .spawn((
                ChildOf(e),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(3),
                    ..default()
                },
            ))
            .id();
        cap(ui, studio, grid, keys[0], 26.);
        let low = row(ui, grid, 4.);
        for k in &keys[1..] {
            cap(ui, studio, low, *k, 26.);
        }
        return;
    }
    for k in keys {
        cap(ui, studio, e, k, 30.);
    }
}

fn found(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, studio: &Studio, g: &Game) {
    let same =
        hud.found.len() == g.found.len() && hud.found.iter().zip(&g.found).all(|(a, f)| a.0 == f.0);
    if !same {
        if let Some(first) = hud.found.first() {
            ui.cmd.entity(first.3).despawn();
        }
        hud.found.clear();
        if g.found.is_empty() {
            return;
        }
        let holder = ui
            .cmd
            .spawn((
                ChildOf(hud.root),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(92),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    column_gap: px(26),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (good, n, _) in &g.found {
            let e = ui
                .cmd
                .spawn((
                    ChildOf(holder),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            let halo = studio.pic(
                ui,
                e,
                Node {
                    width: px(108),
                    height: px(96),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pic::File("sombra"),
            );
            ui.cmd.entity(halo).insert(ImageNode {
                color: color(0xffe7a8).with_alpha(0.62),
                ..studio.image(&ui.assets, Pic::File("sombra"))
            });
            let node = Node {
                width: px(82),
                height: px(82),
                ..default()
            };
            studio.pic(ui, halo, node, pics::good(*good));
            let line = row(ui, e, 7.);
            word(ui, line, good.name(), 20., CREAM, true);
            if *n > 1 {
                word(ui, line, &format!("×{n}"), 20., GOLD, true);
            }
            hud.found.push((*good, e, halo, holder));
        }
    }
    let low = hud.title_at.1 < TITLE + 0.8 && g.title.is_some();
    for ((_, e, _, holder), (_, _, left)) in hud.found.iter().zip(&g.found) {
        let t = 3.6 - left;
        let grow = 1. - (1. - (t / 0.4).clamp(0., 1.)).powi(3);
        let pop = grow + (grow * PI).sin() * 0.16;
        let gone = 1. - (left / 0.4).clamp(0., 1.);
        let at = Vec2::new(0., (1. - grow) * 30. - gone * 30.);
        b.place(*e, at, (0.3 + 0.7 * pop) * (1. - gone * 0.9), 0.);
        b.place(*holder, Vec2::new(0., if low { 122. } else { 0. }), 1., 0.);
    }
}

/// A vida da Caldeira: o retrato dela, que perde as peças junto com o corpo, e uma
/// barra em quatro quartos. A placa, os dois braços e a Fornalha.
fn limbs(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, studio: &Studio, g: &Game, dt: f32) {
    const PORTRAIT: f32 = 136.;
    let w = &g.world;
    let boss = w.boiler.as_ref().filter(|b| !b.over && !g.scene);
    // O nome dela vem antes. A barra espera o título sair.
    let titled = g.title.is_some() && hud.title_at.1 < TITLE + 0.6;
    b.show(hud.parts, boss.is_some() && !titled);
    let Some(boss) = boss else {
        hud.drained = [1.; 4];
        return;
    };
    if hud.limbs.is_empty() {
        let frame = Node {
            width: px(PORTRAIT),
            height: px(PORTRAIT),
            // O desenho tem folga em cima e embaixo, e só no retrato.
            margin: UiRect::vertical(px(-22)),
            ..default()
        };
        let portrait = ui.panel(hud.parts, frame, 0, 0.);
        let mut layer = |name| {
            let node = rect(0., 0., PORTRAIT, PORTRAIT);
            studio.pic(ui, portrait, node, Pic::File(name))
        };
        let body = layer("caldeira_corpo");
        hud.layers = ["caldeira_placa", "caldeira_braco_d", "caldeira_braco_e"]
            .map(&mut layer)
            .to_vec();
        hud.layers.push(body);
        for k in 0..4 {
            let radius = match k {
                0 => BorderRadius::px(10., 3., 3., 10.),
                3 => BorderRadius::px(3., 10., 10., 3.),
                _ => BorderRadius::all(px(3)),
            };
            let node = Node {
                width: px(112),
                height: px(18),
                border: UiRect::all(px(2)),
                border_radius: radius,
                overflow: Overflow::clip(),
                ..default()
            };
            let cell = ui.panel(hud.parts, node, INK, 0.9);
            let mut stripe = |c| {
                let node = Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                };
                ui.panel(cell, node, c, 1.)
            };
            let trail = stripe(0xffe9c8);
            let fill = stripe(0xff6a3a);
            hud.limbs.push((cell, fill, trail));
        }
    }
    let part = |id: u32| w.foe(id).filter(|f| !f.dead).map_or(0., |f| f.hp / f.max);
    let hands = boss.hands.each_ref().map(|h| {
        let v = if h.alive { part(h.part) } else { 0. };
        let mine = usize::from(h.side > 0.) == boss.arm;
        let tone = match boss.act {
            Act::Held if mine => 2,
            Act::Stuck if mine => 1,
            _ => 0,
        };
        (v, tone)
    });
    let live = f32::from(boss.act != Act::Panic);
    let bare = u8::from(boss.exposed(w) && boss.chase.is_none());
    // Visto de frente, o braço direito dela fica à esquerda da tela.
    let all = [
        (
            part(boss.plate),
            u8::from(boss.open || boss.chase.is_some()),
        ),
        hands[1],
        hands[0],
        (part(boss.furnace), bare),
    ]
    .map(|(v, tone)| (v * live, tone));
    let beat = 0.5 + 0.5 * (hud.clock * 7.).sin();
    for (k, (v, tone)) in all.into_iter().enumerate() {
        let (cell, fill, trail) = hud.limbs[k];
        // O rastro claro mostra o tamanho da pancada antes de sumir.
        let old = &mut hud.drained[k];
        *old = if v > *old {
            v
        } else {
            *old - (*old - v) * (1. - (-3.5 * dt).exp())
        };
        b.wide(fill, v);
        b.wide(trail, *old);
        let gone = v <= 0.;
        let edge = match tone {
            _ if gone => 0x3a2c33,
            1 => 0xffd25a,
            2 => 0x9ff6ff,
            _ => 0x6a4a44,
        };
        b.border(cell, color(edge));
        // Na silhueta, a parte aberta pulsa e a que caiu some.
        let tint = match tone {
            _ if gone && k < 3 => Color::NONE,
            0 => Color::WHITE,
            _ => {
                let glow = color(edge).to_linear() * (0.4 + beat * 0.9);
                Color::from(LinearRgba::WHITE.mix(&glow, 0.55).with_alpha(1.))
            }
        };
        b.tint(hud.layers[k], tint);
    }
}

/// Segurar Q: a lista de comandos.
fn list(
    hud: &mut Hud,
    ui: &mut Ui,
    b: &mut Brush,
    studio: &Studio,
    g: &Game,
    pad: bool,
    see: bool,
) {
    b.show(hud.all, see);
    if !see {
        return;
    }
    let w = &g.world;
    let (who, chase) = (g.who, w.fleeing);
    let ride = w.heroes[who].ride.is_some();
    let both = g.rider_casts();
    let sign = format!(
        "{who}{ride}{both}{chase}{pad}{}{}{}",
        g.kit.bench, g.kit.book, g.coop
    );
    if hud.all_sign.as_ref() == Some(&sign) {
        return;
    }
    hud.all_sign = Some(sign);
    ui.cmd.entity(hud.all).despawn_related::<Children>();
    let mine = who == MINE;
    let name = if mine { "Mine" } else { "Rudeus" };
    word(ui, hud.all, name, 19., CREAM, true);
    let known = (0..4).filter(|&i| g.spells[i].valid()).collect::<Vec<_>>();
    let ask = known.iter().map(|&i| Deed::Ask(i)).collect::<Vec<_>>();
    let cast = known.iter().map(|&i| Deed::Cast(i)).collect::<Vec<_>>();
    let cars = (0..4)
        .filter(|&i| g.kit.plans[i].ready())
        .map(Deed::Summon)
        .collect::<Vec<_>>();
    let mut rows: Vec<(Vec<Deed>, &str)> = vec![];
    if chase {
        rows.push((vec![Deed::Sway], "Desviar"));
        rows.push((cast, "Mine lança"));
    } else {
        rows.push((
            vec![Deed::Walk],
            if ride && !mine { "Dirigir" } else { "Andar" },
        ));
        match (mine, ride) {
            (true, _) => rows.push((cast, "Magias")),
            (false, true) if both => rows.push((cast, "Mine lança")),
            (false, true) => rows.push((ask, "Mine lança na mira")),
            (false, false) => {
                rows.push((vec![Deed::Hammer], "Martelo"));
                rows.push((vec![Deed::Guard], "Escudo"));
                rows.push((vec![Deed::Dodge], "Esquiva. Na hora do golpe, contra-ataca"));
                rows.push((ask, "Mine lança na mira"));
            }
        }
        if mine {
            rows.push((vec![Deed::Dodge], "Esquiva"));
        }
        rows.push((vec![Deed::Heal], "Curar. Segurar cura o outro"));
        if g.kit.bench {
            if !ride {
                rows.push((cars, "Segurar e soltar: chamar máquina"));
            }
            let what = match (ride, mine) {
                (true, _) => "Descer",
                (_, true) => "Subir de carona",
                _ => "Subir na máquina",
            };
            rows.push((vec![Deed::Mount], what));
            rows.push((vec![Deed::Recall], "Recolher máquina"));
        }
        if !g.coop {
            rows.push((vec![Deed::Swap], "Trocar de herói"));
        }
        if g.kit.bench || g.kit.book {
            let what = match (g.kit.bench, g.kit.book) {
                (true, true) => "Oficina e Grimório",
                (true, false) => "Oficina",
                _ => "Grimório",
            };
            rows.push((vec![Deed::Bench], what));
        }
    }
    rows.push((vec![Deed::Skip], "Passar a fala"));
    for (deeds, what) in rows.into_iter().filter(|r| !r.0.is_empty()) {
        let line = row(ui, hud.all, 12.);
        let left = row(ui, line, 4.);
        ui.cmd.entity(left).insert(Node {
            width: px(100),
            column_gap: px(4),
            flex_shrink: 0.,
            ..default()
        });
        for d in deeds {
            for k in keys(d, who, pad) {
                cap(ui, studio, left, k, 20.);
            }
        }
        word(ui, line, what, 14., CREAM, false);
    }
}

/// Setas na borda, a marca do caminho e a tecla em cima da máquina.
#[allow(clippy::too_many_arguments)]
fn around(
    hud: &mut Hud,
    ui: &mut Ui,
    b: &mut Brush,
    studio: &Studio,
    stage: &Stage,
    g: &Game,
    sight: &Sight,
    pad: bool,
) {
    let w = &g.world;
    // Lugar, desenho, cor e se a marca aparece também dentro da tela.
    let mut all: Vec<(Vec2, Option<Pic>, u32, bool)> = vec![];
    let mut caps: Vec<(Vec2, Key, Pic)> = vec![];
    if !g.scene && !w.fleeing {
        let me = &w.heroes[g.who];
        let other = 1 - g.who;
        let h = &w.heroes[other];
        if h.sinking <= 0. && !g.coop {
            let now = Pose {
                at: h.pos(),
                angle: 0.,
            };
            let at = stage.seen(Body::Hero(other), now).0 + Vec3::Y;
            let weak = h.down > 0. || h.hp < 35.;
            let (file, tone) = if other == RUDEUS {
                ("r_rudeus", GOLD)
            } else {
                ("r_mine", PINK)
            };
            let tone = if weak { 0xff5a45 } else { tone };
            all.push((sight.at(at), Some(Pic::File(file)), tone, false));
        }
        let alive: Vec<_> = w.foes.iter().filter(|f| f.fights() && !f.asleep).collect();
        if alive.len() <= 3 && w.arrivals.is_empty() && w.boiler.is_none() {
            for f in alive {
                all.push((sight.at(f.chest() * SCALE), None, 0xff6a4a, false));
            }
        }
        if let Some((p, y)) = g.mark.filter(|_| w.living() == 0) {
            let at = Vec3::new(p.x, w.ground(p, 0.).y + y, p.y) * SCALE + Vec3::Y * 0.9;
            // Um respiro antes de apontar o caminho.
            let since = match hud.mark {
                Some((q, t)) if q == p => t,
                _ => hud.clock,
            };
            hud.mark = Some((p, since));
            if hud.clock - since > 1.2 {
                all.push((sight.at(at), None, 0xffcf7f, true));
            }
        } else {
            hud.mark = None;
        }
        if let Some(boss) = w.boiler.as_ref().filter(|b| b.act == Act::Held && !b.over) {
            let p = boss.hands[boss.arm].at;
            let at = Vec3::new(p.x * SCALE, boss.ground * SCALE + 2.6, p.y * SCALE);
            all.push((sight.at(at), None, 0x9ff6ff, true));
        }
        for m in w.machines.iter().filter(|m| m.panic > 0.) {
            let at = sight.at(m.pos() * SCALE + Vec3::Y * 3.);
            let pic = m.slot.map(|s| Pic::Shot(Shot::Plan(s)));
            all.push((at, pic, 0xff4a2a, false));
            if me.ride == Some(m.id) {
                let key = keys(Deed::Mount, g.who, pad)[0];
                caps.push((at, key, Pic::File("i_sair")));
            }
        }
        if me.ride.is_none() && me.able() && g.ghost.is_none() && g.kit.bench {
            let near = g.car_near(g.who, 1.8).and_then(|id| w.machine(id));
            if let Some(m) = near.filter(|m| {
                m.panic <= 0. && m.seat(g.who).is_some() && m.at.distance(me.at) - m.radius <= 1.8
            }) {
                let at = sight.at(m.pos() * SCALE + Vec3::Y * 2.7);
                let key = keys(Deed::Mount, g.who, pad)[0];
                caps.push((at, key, Pic::File("i_volante")));
            }
        }
    }
    for (k, q) in hud.pointers.iter().enumerate() {
        let Some((at, pic, tone, always)) = all.get(k).copied() else {
            b.show(q.root, false);
            continue;
        };
        let inside = over(at, 12., 12., 1256., 696.);
        if inside && !always || at.x < -9000. {
            b.show(q.root, false);
            continue;
        }
        b.show(q.root, true);
        b.show(q.arrow, !inside);
        b.show(q.disc, !inside);
        b.show(q.pic, !inside && pic.is_some());
        b.show(q.gem, inside || pic.is_none());
        b.tint(q.gem, color(tone));
        if inside {
            let bob = (hud.clock * 3.5).sin() * 5.;
            b.place(q.root, at + Vec2::new(0., bob - 18.), 1., 0.);
            continue;
        }
        let to = at - Vec2::new(640., 340.);
        let a = to.y.atan2(to.x);
        let side = 586. / a.cos().abs().max(1e-3);
        let tall = if to.y < 0. { 280. } else { 238. } / a.sin().abs().max(1e-3);
        let edge = Vec2::new(640., 340.) + Vec2::from_angle(a) * side.min(tall);
        b.place(q.root, edge, 1., 0.);
        b.place(q.arrow, Vec2::ZERO, 1., a);
        b.tint(q.head, color(tone));
        b.border(q.disc, color(tone));
        if let Some(pic) = pic {
            b.image(q.pic, studio.image(&ui.assets, pic));
        }
    }
    for (k, q) in hud.prompts.iter_mut().enumerate() {
        let Some((at, key, pic)) = caps.get(k).copied() else {
            b.show(q.root, false);
            continue;
        };
        if q.key != Some((key, pic)) {
            q.key = Some((key, pic));
            ui.cmd.entity(q.inside).despawn_related::<Children>();
            cap(ui, studio, q.inside, key, 28.);
            let node = Node {
                width: px(34),
                height: px(34),
                ..default()
            };
            studio.pic(ui, q.inside, node, pic);
        }
        b.show(q.root, true);
        let bob = (hud.clock * 3.5).sin() * 2.;
        b.place(q.root, at + Vec2::new(-34., bob - 14.), 1., 0.);
    }
}

/// O que não deu para fazer vira um gesto no lugar certo: a casa treme, o cristal
/// vazio salta da Mine, o timão aparece riscado.
#[allow(clippy::too_many_arguments)]
fn signal(
    hud: &mut Hud,
    ui: &mut Ui,
    b: &mut Brush,
    studio: &Studio,
    stage: &Stage,
    g: &Game,
    sight: &Sight,
    dt: f32,
) {
    let now = g.notice.as_ref().map(|n| n.0.clone());
    let fresh = g.notice.as_ref().is_some_and(|n| n.1 > 2.17);
    if (now != hud.told || fresh && hud.signal_left < 1.) && now.is_some() {
        let text = now.clone().unwrap();
        hud.wake();
        ui.cmd.entity(hud.signal).despawn_related::<Children>();
        hud.signal_left = 1.5;
        let plan = |name: &str| (0..4).find(|&i| g.kit.plans[i].name() == name);
        let mut shaken = None;
        let line = row(ui, hud.signal, 5.);
        let icon = |ui: &mut Ui, pic: Pic, crossed: bool| {
            let node = Node {
                width: px(40),
                height: px(40),
                ..default()
            };
            let e = studio.pic(ui, line, node, pic);
            if crossed {
                studio.pic(ui, e, rect(12., 12., 28., 28.), Pic::File("i_cancela"));
            }
        };
        if let Some((name, _)) = text.split_once(" volta") {
            shaken = plan(name);
        } else if text.contains("sem mana") {
            let e = seal(ui, studio, line, "s_mana", 46.);
            let n = Text::new((g.world.mana as u32).to_string());
            ui.cmd.entity(e).insert(n);
            if let Some((_, k)) = &mut hud.kits {
                k[MINE].shake = 0.28;
                k[MINE].dry = 0.42;
            }
        } else if let Some(name) = text
            .strip_prefix("Você perdeu ")
            .or_else(|| text.strip_prefix("O buraco levou "))
            .and_then(|t| t.split_once(". Refazer"))
            .map(|t| t.0)
        {
            shaken = plan(name);
        } else if text.contains("banco") || text.contains("por perto") {
            icon(ui, Pic::File("i_volante"), true);
        } else {
            icon(ui, Pic::File("i_oficina"), true);
            word(ui, line, &text, 15., CREAM, false);
        }
        if let Some(i) = shaken
            && let Some((sign, k)) = &mut hud.kits
        {
            let at = (0..i).filter(|&j| sign.plans[j]).count();
            if let Some(s) = k[RUDEUS].slots.get_mut(at) {
                s.shake = 0.5;
            }
        }
    }
    hud.told = now;
    hud.signal_left = (hud.signal_left - dt).max(0.);
    b.show(hud.signal, hud.signal_left > 0. && !g.scene);
    let who = if g.notice.as_ref().is_some_and(|n| n.0.contains("mana")) {
        MINE
    } else {
        g.who
    };
    let h = &g.world.heroes[who];
    let pose = Pose {
        at: h.pos(),
        angle: 0.,
    };
    let at = sight.at(stage.seen(Body::Hero(who), pose).0 + Vec3::Y * 2.5);
    let t = 1.5 - hud.signal_left;
    let jerk = (t * 60.).sin() * 5. * (1. - (t / 0.3).min(1.));
    let x = at.x.clamp(90., 1190.) - 22.;
    b.place(hud.signal, Vec2::new(x + jerk, at.y.max(30.) - 40.), 1., 0.);
}

/// A única hora em que a Carga importa: segurando o número de uma máquina.
fn aiming(
    hud: &mut Hud,
    ui: &mut Ui,
    b: &mut Brush,
    studio: &Studio,
    g: &Game,
    sight: &Sight,
    pad: bool,
) {
    b.show(hud.aim, g.ghost.is_some());
    let Some(gh) = &g.ghost else {
        hud.aim_sign = None;
        return;
    };
    let limit = g.world.limits.field;
    let cost = g.kit.plans[gh.slot].charge();
    // As mais velhas voltam para a mochila até caber.
    let mut left: Vec<_> = g
        .world
        .machines
        .iter()
        .filter(|m| m.phase != Phase::Dormant && m.slot != Some(gh.slot))
        .collect();
    let mut back = vec![];
    while !left.is_empty() && left.iter().map(|m| m.charge).sum::<u32>() + cost > limit {
        back.push(left.remove(0).slot.unwrap_or(0));
    }
    let used: u32 = left.iter().map(|m| m.charge).sum();
    let sign = (gh.slot, used, back.clone());
    if hud.aim_sign.as_ref() != Some(&sign) {
        hud.aim_sign = Some(sign);
        ui.cmd.entity(hud.aim).despawn_related::<Children>();
        let stack = ui
            .cmd
            .spawn((
                ChildOf(hud.aim),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(4),
                    ..default()
                },
            ))
            .id();
        let line = row(ui, stack, 8.);
        let e = seal(ui, studio, line, "s_carga", 42.);
        ui.cmd.entity(e).insert(Text::new(cost.to_string()));
        let bar = row(ui, line, 2.);
        for k in 0..limit.div_ceil(2) {
            let here = k * 2;
            let c = if here < used {
                0x8b9cb4
            } else if here < used + cost {
                0xffd25a
            } else {
                0x1a2a44
            };
            let node = Node {
                width: px(6),
                height: px(14),
                border: UiRect::all(px(1)),
                ..default()
            };
            let e = ui.panel(bar, node, c, 1.);
            ui.cmd.entity(e).insert(BorderColor::all(color(INK)));
        }
        let line = row(ui, stack, 4.);
        for slot in back {
            let node = Node {
                width: px(44),
                height: px(44),
                ..default()
            };
            studio.pic(ui, line, node.clone(), Pic::Shot(Shot::Plan(slot)));
            studio.pic(ui, line, node, Pic::File("i_mochila"));
        }
        let line = row(ui, stack, 6.);
        for (pic, deed) in [("i_gira", Deed::Spin), ("i_cancela", Deed::Cancel)] {
            let node = Node {
                width: px(26),
                height: px(26),
                ..default()
            };
            studio.pic(ui, line, node, Pic::File(pic));
            for k in keys(deed, g.who, pad) {
                cap(ui, studio, line, k, 22.);
            }
        }
    }
    let at = sight.at(Vec3::new(gh.at.x, gh.y, gh.at.y) * SCALE);
    let x = at.x.clamp(140., 1140.) - 80.;
    b.place(hud.aim, Vec2::new(x, (at.y + 62.).min(500.)), 1., 0.);
}
