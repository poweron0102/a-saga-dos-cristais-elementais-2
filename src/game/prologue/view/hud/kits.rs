//! Os kits: o rosto com a vida e a Carga ou a mana, e uma casa por máquina ou magia. Com
//! teclado ou controle ficam nos cantos de baixo, e a casa escolhida no controle vai à
//! frente, com o botão que a usa. No toque as mesmas casas são os botões.
use super::{
    super::{pics, touch::Spots},
    *,
};
use crate::game::rules::{
    parts::Part,
    spell::{Effect, Form, Rune},
};
use bevy::ui::BackgroundGradient;
use std::f32::consts::TAU;

/// Segundos que os kits ficam depois da última luta ou uso.
const STAY: f32 = 6.;
/// O anel de vida abre embaixo.
const SPREAD: f32 = 0.75;
const RING_START: f32 = PI * 1.25;
const RAIL: u32 = 0x26374f;
const CHARGE_INK: u32 = 0xf7c576;
const MANA_INK: u32 = 0x5fb8ff;

/// O que se desenha numa casa. Mudou, o kit é montado de novo.
#[derive(Clone, Copy, PartialEq)]
struct Look {
    cost: u32,
    rune: Option<(Form, Effect)>,
}

/// Como um kit se arruma na tela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Style {
    /// No canto de baixo do herói, com as casas em fileira.
    Corner,
    /// No alto, embaixo dos rostos: o de quem está no controle enquanto o outro toca.
    Above(f32),
    /// Espalhado pelos botões da tela de toque.
    Thumbs {
        places: Spots,
        /// O rosto grande é o de quem se controla.
        own: bool,
        /// A primeira magia fica no botão grande.
        main: bool,
    },
}

impl Style {
    /// O estilo dos dois kits agora.
    pub fn of(now: &Now) -> [Self; 2] {
        let g = now.g;
        std::array::from_fn(|i| {
            let mine = now.seats[i].gear.touch();
            if !now.seats.iter().any(|s| s.gear.touch()) {
                Self::Corner
            } else if g.coop && !mine {
                Self::Above(now.places.k)
            } else {
                let s = now.reader(i);
                Self::Thumbs {
                    places: now.places,
                    own: i == s.who,
                    main: s.casts() || s.rides,
                }
            }
        })
    }
    /// Quanto o rosto e as casas crescem em relação aos do canto.
    fn spot(&self, who: usize, i: usize) -> Option<(Vec2, f32)> {
        let Self::Thumbs { places, main, .. } = self else {
            return None;
        };
        let (spot, base) = match i {
            _ if who == RUDEUS => (Spot::Machine(i), 30.),
            0 if *main => (Spot::Main, 30.5),
            i => (Spot::Spell(i), 30.5),
        };
        let (at, r) = places.at(spot);
        Some((at, r / base))
    }
    pub fn thumbs(&self) -> bool {
        matches!(self, Self::Thumbs { .. })
    }
}

struct Slot {
    /// Qual das quatro ela é.
    at: usize,
    root: Entity,
    /// O fundo da casa e a cor dele, que no toque fica transparente na calma.
    bed: (Entity, Color),
    photo: Entity,
    second: Option<Entity>,
    frame: Entity,
    pie: Entity,
    secs: Entity,
    bar: Entity,
    fill: Entity,
    glow: Entity,
    /// O contorno da casa escolhida no controle.
    mark: Entity,
    doses: Vec<Entity>,
    cap: Entity,
    keys: Vec<Key>,
    price: Entity,
    pulse: f32,
    shake: f32,
    waited: bool,
}

pub struct Kit {
    looks: [Option<Look>; 4],
    pub style: Style,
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
    /// A casa escolhida e, ao lado das casas, o botão que passa para outra.
    pick: Option<usize>,
    turn: Entity,
    turns: Vec<Key>,
    /// Zero dentro da tela, um fora dela.
    out: f32,
    seen: f32,
    lost: f32,
    shake: f32,
    dry: f32,
    big: f32,
}

impl Kit {
    /// Faltou mana: o rosto treme e o anel pisca.
    pub fn run_dry(&mut self) {
        (self.shake, self.dry) = (0.28, 0.42);
    }
    /// Quanto o kit já descansou desde a última luta, de 0 a 1.
    pub fn out(&self) -> f32 {
        self.out
    }
    /// A casa ainda não pode ser usada.
    pub fn refuse(&mut self, at: usize) {
        if let Some(s) = self.slots.iter_mut().find(|s| s.at == at) {
            s.shake = 0.5;
        }
    }
}

/// O que há em cada casa.
fn looks(g: &Game, who: usize) -> [Option<Look>; 4] {
    std::array::from_fn(|i| {
        if !g.fits(who, i) || who == RUDEUS && !g.kit.bench {
            return None;
        }
        Some(if who == RUDEUS {
            Look {
                cost: g.kit.plans[i].charge(),
                rune: None,
            }
        } else {
            Look {
                cost: g.spells[i].mana,
                rune: g.spells[i].first().map(|n| (n.form, n.effect)),
            }
        })
    })
}

fn charge(g: &Game) -> u32 {
    let out = g.world.machines.iter();
    out.filter(|m| m.phase != Phase::Dormant)
        .map(|m| m.charge)
        .sum()
}

/// Quanto resta de Carga ou de mana, de 0 a 1.
fn stock(g: &Game, who: usize) -> f32 {
    let part = if who == RUDEUS {
        charge(g) as f32 / g.world.limits.field.max(1) as f32
    } else {
        g.world.mana / g.world.mana_max()
    };
    part.clamp(0., 1.)
}

#[allow(clippy::too_many_arguments)]
fn build(
    ui: &mut Ui,
    studio: &Studio,
    root: Entity,
    who: usize,
    g: &Game,
    looks: [Option<Look>; 4],
    style: Style,
) -> Kit {
    let him = who == RUDEUS;
    let left = him || style != Style::Corner;
    let count = looks.iter().flatten().count();
    let size = Vec2::new(134. + count as f32 * 65., 134.);
    let mut corner = Node {
        top: auto(),
        bottom: px(16),
        ..rect(18., 0., size.x, size.y)
    };
    match style {
        Style::Corner if !left => (corner.left, corner.right) = (auto(), px(18)),
        Style::Corner => {}
        Style::Above(k) => (corner.top, corner.bottom) = (px(168. * k), auto()),
        Style::Thumbs { .. } => corner = rect(0., 0., 0., 0.),
    }
    let e = ui
        .cmd
        .spawn((
            ChildOf(root),
            corner,
            // Só aparece quando já dá para pôr no lugar certo.
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let node = match style {
        Style::Thumbs { places, own, .. } => {
            let (at, r) = places.at(if own { Spot::Face } else { Spot::Mate });
            // O raio do botão já conta o anel de fora.
            let d = r * 2. * 104. / 128.;
            rect(at.x - d / 2., at.y - d / 2., d, d)
        }
        _ => rect(if left { 15. } else { size.x - 119. }, 26., 104., 104.),
    };
    let mut kit = visage(ui, studio, e, who, node, style != Style::Corner);
    // ---------- casas ----------
    let shelf = ui
        .cmd
        .spawn((
            ChildOf(e),
            match style {
                Style::Thumbs { .. } => rect(0., 0., 0., 0.),
                _ => Node {
                    column_gap: px(5),
                    justify_content: if left {
                        JustifyContent::Start
                    } else {
                        JustifyContent::End
                    },
                    align_items: AlignItems::End,
                    ..rect(if left { 137. } else { 0. }, 65., size.x - 137., 64.)
                },
            },
            Pickable::IGNORE,
        ))
        .id();
    let shown = looks.iter().enumerate();
    kit.slots = shown
        .filter_map(|(i, l)| Some(slot(ui, studio, shelf, who, i, (*l)?, style.spot(who, i))))
        .collect();
    // Do lado de fora da fila, virado para o meio da tela.
    let aside = px(size.x - 137. + 6.);
    // Com as quatro casas do Rudeus ali já começa a conversa: ele sobe.
    let full = left && count == 4;
    let turn = row(ui, shelf, 3.);
    ui.cmd.entity(turn).insert((
        Node {
            position_type: PositionType::Absolute,
            left: if left && !full { aside } else { auto() },
            right: match full {
                true => px(4),
                _ if left => auto(),
                _ => aside,
            },
            top: if full { px(-40) } else { px(0) },
            height: if full { px(24) } else { percent(100) },
            align_items: AlignItems::Center,
            column_gap: px(3),
            ..default()
        },
        Visibility::Hidden,
    ));
    Kit {
        looks,
        style,
        root: e,
        size,
        shelf,
        turn,
        seen: g.world.heroes[who].hp,
        ..kit
    }
}

/// O rosto com os anéis da vida e da Carga ou da mana. As medidas são as do canto, com
/// 104 de lado, e crescem com o lugar dado.
fn visage(ui: &mut Ui, studio: &Studio, parent: Entity, who: usize, node: Node, high: bool) -> Kit {
    let him = who == RUDEUS;
    let Val::Px(side) = node.width else {
        unreachable!("o rosto tem tamanho certo")
    };
    let z = side / 104.;
    let part = |x: f32, y: f32, w: f32, h: f32| rect(x * z, y * z, w * z, h * z);
    let round = |inset: f32| circle(side, inset);
    let face = ui.cmd.spawn((ChildOf(parent), node, Pickable::IGNORE)).id();
    let bow = |ui: &mut Ui, grow: f32, wide: f32| {
        let mut node = part(-grow, -grow, 104. + grow * 2., 104. + grow * 2.);
        node.border = UiRect::all(px(wide * z));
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
    let (bed_grow, ring_grow, res_grow) = if him {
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
    let resource = bow(ui, res_grow, 4.5);
    ui.panel(face, round(0.13), 0x16233a, 1.);
    let name = if him { "r_rudeus" } else { "r_mine" };
    let inset = if him { 0.17 } else { 0.155 };
    let portrait = studio.pic(ui, face, round(inset), Pic::File(name));
    let frame = if him { "m_rudeus" } else { "m_mine" };
    let frame_rect = if him {
        part(3., 3., 98., 98.)
    } else {
        part(0., 0., 104., 104.)
    };
    studio.pic(ui, face, frame_rect, Pic::File(frame));
    let hold = ui
        .cmd
        .spawn((
            ChildOf(face),
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..part(0., 0., 104., 104.)
            },
            Pickable::IGNORE,
        ))
        .id();
    let wait = word(ui, hold, "", 28. * z, CREAM, false);
    let seals = ui
        .cmd
        .spawn((
            ChildOf(face),
            Node {
                justify_content: JustifyContent::Center,
                column_gap: px(3),
                // No alto da tela não cabe nada em cima do rosto.
                ..rect(
                    (side - 144.) / 2.,
                    if high { side + 14. } else { -64. },
                    144.,
                    46.,
                )
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let life = seal(ui, studio, seals, "s_vida", 46.);
    let file = if him { "s_carga" } else { "s_mana" };
    let stock = seal(ui, studio, seals, file, 46.);
    Kit {
        looks: [None; 4],
        style: Style::Corner,
        root: parent,
        size: Vec2::ZERO,
        face,
        ring,
        resource,
        portrait,
        wait,
        seals,
        life,
        stock,
        shelf: parent,
        slots: vec![],
        pick: None,
        turn: parent,
        turns: vec![],
        out: 1.,
        seen: 0.,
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

/// Uma casa. Com `spot`, o meio dela e quanto cresce; sem ele, entra na fileira.
fn slot(
    ui: &mut Ui,
    studio: &Studio,
    shelf: Entity,
    who: usize,
    i: usize,
    look: Look,
    spot: Option<(Vec2, f32)>,
) -> Slot {
    let left = who == RUDEUS;
    let (w, h) = if left { (60., 60.) } else { (57., 62.) };
    let z = spot.map_or(1., |s| s.1);
    let rect = |x: f32, y: f32, w: f32, h: f32| rect(x * z, y * z, w * z, h * z);
    let node = match spot {
        Some((at, _)) => super::rect(at.x - w * z / 2., at.y - h * z / 2., w * z, h * z),
        None => Node {
            width: px(w),
            height: px(h),
            flex_shrink: 0.,
            ..default()
        },
    };
    let e = ui.cmd.spawn((ChildOf(shelf), node, Pickable::IGNORE)).id();
    let halo = |ui: &mut Ui, grow: f32| {
        let node = rect(-grow, -grow, w + grow * 2., h + grow * 2.);
        let e = studio.pic(ui, e, node, Pic::File("sombra"));
        ui.cmd.entity(e).insert(Visibility::Hidden);
        e
    };
    let glow = halo(ui, 16.);
    let mark = halo(ui, 30.);
    let tone = color(TONES[who]);
    ui.cmd.entity(mark).insert(ImageNode {
        color: tone,
        ..studio.image(&ui.assets, Pic::File("sombra"))
    });
    if left {
        let node = Node {
            border_radius: BorderRadius::all(px(13. * z)),
            ..rect(26., 26., w + 8., h + 8.)
        };
        ui.panel(mark, node, TONES[who], 1.);
    } else {
        let node = rect(26., 25., w + 8., h + 10.);
        let e = studio.pic(ui, mark, node, Pic::File("hex"));
        ui.cmd.entity(e).insert(ImageNode {
            color: tone,
            ..studio.image(&ui.assets, Pic::File("hex"))
        });
    }
    let (bed, photo, second) = if left {
        let bed = ui.panel(e, rect(6., 6., 48., 48.), 0x2b4164, 1.);
        let photo = studio.pic(ui, e, rect(3., 3., 54., 54.), Pic::Shot(Shot::Plan(i)));
        ((bed, color(0x2b4164)), photo, None)
    } else {
        let tone = look.rune.map_or(0xe9b8ff, |r| r.1.color());
        let bed = studio.pic(ui, e, rect(5., 4., 47., 54.), Pic::File("hex"));
        let mix = color(tone).mix(&color(0x14213a), 0.62);
        ui.cmd.entity(bed).insert(ImageNode {
            color: mix,
            ..studio.image(&ui.assets, Pic::File("hex"))
        });
        let form = look
            .rune
            .map_or(Pic::File("s_mana"), |r| pics::rune(Rune::Form(r.0)));
        let photo = studio.pic(ui, e, rect(11., 14., 35., 35.), form);
        let second = look.rune.map(|r| {
            let node = rect(32., 9., 20., 20.);
            studio.pic(ui, e, node, pics::effect(r.1))
        });
        ((bed, mix), photo, second)
    };
    let mut node = if left {
        rect(6., 6., 48., 48.)
    } else {
        rect(5., 6., 47., 50.)
    };
    if !left {
        node.border_radius = BorderRadius::all(px(20. * z));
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
    let secs = word(ui, pie, "", 22. * z, CREAM, false);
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
                    width: px(8. * z),
                    height: px(8. * z),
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
    let cap = ui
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
    let price = ui
        .cmd
        .spawn((
            ChildOf(e),
            // O preço não cresce com a casa.
            super::rect(w * z / 2. - 20., if z > 1. { -28. } else { -46. }, 40., 40.),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let name = if left { "s_carga" } else { "s_mana" };
    let cost = seal(ui, studio, price, name, 40.);
    ui.cmd.entity(cost).insert(Text::new(look.cost.to_string()));
    Slot {
        at: i,
        root: e,
        bed,
        photo,
        second,
        frame,
        pie,
        secs,
        bar,
        fill,
        glow,
        mark,
        doses,
        cap,
        keys: vec![],
        price,
        pulse: 0.,
        shake: 0.,
        waited: false,
    }
}

/// A casa que o controle de quem lê este kit escolheu, se a escolha serve para algo
/// agora. No teclado cada casa tem a própria tecla, e no carro também.
fn chosen(g: &Game, who: usize, s: &Seat) -> Option<usize> {
    let i = g.pick[who];
    let deed = if who == RUDEUS {
        Deed::Summon(i)
    } else {
        Deed::Ask(i)
    };
    let on = s.gear.pad() && !s.rides;
    (on && !usable(g, deed, s).is_empty()).then_some(i)
}

pub fn draw(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now) {
    let (g, studio, dt) = (now.g, now.studio, now.dt);
    let w = &g.world;
    let styles = Style::of(now);
    for who in [RUDEUS, MINE] {
        let (look, style) = (looks(g, who), styles[who]);
        let same = |k: &Kit| k.looks == look && k.style == style;
        if hud.kits[who].as_ref().is_some_and(same) {
            continue;
        }
        let mut fresh = build(ui, studio, hud.root, who, g, look, style);
        if let Some(k) = hud.kits[who].take() {
            ui.cmd.entity(k.root).despawn();
            (fresh.out, fresh.big, fresh.pick) = (k.out, k.big, k.pick);
            (fresh.seen, fresh.lost, fresh.dry) = (k.seen, k.lost, k.dry);
        }
        hud.kits[who] = Some(fresh);
    }
    // ---------- quando ficam na tela ----------
    let charge = charge(g);
    let boss = w.boiler.as_ref().is_some_and(|b| !b.over);
    let panic = w.machines.iter().any(|m| m.panic > 0.);
    let fight = w.fighting() || boss && !g.scene || w.fleeing;
    let used = !g.scene && (g.ghost.is_some() || charge != hud.last_charge);
    // Escolher outra máquina ou magia também chama os kits.
    if fight || used || g.cast_wait > 0.2 || panic || g.pick != hud.last_pick {
        hud.wake();
    }
    (hud.last_charge, hud.last_pick) = (charge, g.pick);
    let teach = [RUDEUS, MINE].into_iter().any(|i| match g.hint_of(i) {
        Some(Hint::Ask | Hint::Cast | Hint::Flee) => true,
        // Sozinho no carro, os botões do Rudeus passam a ser os das magias.
        Some(Hint::Drive) => now.reader(MINE).crew,
        _ => false,
    });
    let see = now.see.contains(&true);
    let on = see || g.ghost.is_some() || g.teach_summon || teach || hud.clock - hud.last < STAY;
    let clock = hud.clock;
    // Mirando com um dedo, os outros botões dão licença.
    let aimed = now.fingers.aiming().map(|a| a.0.spot);
    let aimed = aimed.or_else(|| {
        let mut cars = (0..4).map(Spot::Machine);
        cars.find(|s| g.ghost.is_some() && now.fingers.held(*s))
    });
    for (who, k) in hud.kits.iter_mut().flatten().enumerate() {
        let left = who == RUDEUS;
        let thumbs = k.style.thumbs();
        let seat = now.reader(who);
        let see = now.see[seat.who];
        let h = &w.heroes[who];
        let bad = h.down > 0. || h.hp < 60. && !w.fleeing;
        let want = (on || bad) && !g.scene;
        // Entrar é rápido e sair é lento.
        let pace = if want { dt / 0.16 } else { -dt / 0.55 };
        k.out = (k.out - pace).clamp(0., 1.);
        let big = match k.style {
            Style::Thumbs { .. } => 1.,
            Style::Above(z) => 0.8 * z,
            Style::Corner if g.coop || who == g.who => 1.,
            Style::Corner => 0.76,
        };
        k.big += (big - k.big) * (1. - (-14. * dt).exp());
        let ease = k.out * k.out;
        // Encolhe para o canto em que está preso.
        let (side, tall, away) = match k.style {
            Style::Above(_) => (-0.5, -0.5, -ease * 320.),
            _ if left => (-0.5, 0.5, ease * 190.),
            _ => (0.5, 0.5, ease * 190.),
        };
        let at = Vec2::new(
            side * (1. - k.big) * k.size.x,
            tall * (1. - k.big) * k.size.y + away,
        );
        // Os botões do toque não saem da tela: na calma, ficam pela metade.
        let calm = if thumbs { 1. - 0.5 * k.out } else { 1. };
        b.place(k.root, if thumbs { Vec2::ZERO } else { at }, k.big, 0.);
        b.show(k.root, if thumbs { !g.scene } else { k.out < 0.99 });
        b.show(k.shelf, on || thumbs);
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
        let ink = color(match who {
            _ if k.dry > 0. => CREAM,
            RUDEUS => CHARGE_INK,
            _ => MANA_INK,
        });
        b.ring(
            k.resource,
            RING_START,
            &[
                (stock(g, who) * SPREAD, ink),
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
        // ---------- escolha ----------
        let pick = chosen(g, who, seat);
        let turns = if pick.is_none() {
            vec![]
        } else {
            usable(g, change(who, seat), seat)
        };
        if k.turns != turns {
            ui.cmd.entity(k.turn).despawn_related::<Children>();
            for key in &turns {
                cap(ui, k.turn, *key, key.tall(20.));
            }
            // O do Rudeus vai sempre para a frente. O direcional já mostra os dois lados.
            if !turns.is_empty() && seat.who == RUDEUS && left {
                let node = Node {
                    width: px(9),
                    height: px(11),
                    ..default()
                };
                studio.pic(ui, k.turn, node, Pic::File("seta"));
            }
            k.turns = turns;
        }
        // Com as quatro casas ele fica onde o custo aparece.
        let hidden = left && see && k.slots.len() == 4;
        b.show(k.turn, !k.turns.is_empty() && on && !hidden);
        // As teclas não encolhem com o kit, senão não dá para ler.
        b.place(k.turn, Vec2::ZERO, 1. / k.big, 0.);
        let moved = std::mem::replace(&mut k.pick, pick) != pick;
        // ---------- casas ----------
        for s in &mut k.slots {
            let i = s.at;
            let mine = pick == Some(i);
            if mine && moved {
                s.pulse = 0.5;
            }
            s.pulse = (s.pulse - dt).max(0.);
            s.shake = (s.shake - dt).max(0.);
            let jerk = (clock * 70.).sin() * 5. * (s.shake / 0.28).min(1.);
            // ---------- botão do toque ----------
            let deed = if left {
                Deed::Summon(i)
            } else if seat.casts() {
                Deed::Cast(i)
            } else {
                Deed::Ask(i)
            };
            let keys = usable(g, deed, seat);
            let spot = match keys.first() {
                Some(Key::Spot(spot)) => Some(*spot),
                _ => None,
            };
            let mut alpha = 1.;
            let mut held = false;
            if thumbs {
                b.show(s.root, spot.is_some());
                held = spot.is_some_and(|x| now.fingers.held(x));
                let aside = aimed.is_some() && aimed != spot;
                alpha = if aside { 0.32 } else { calm };
            }
            let mut lift = Vec2::new(jerk, if mine { -5. } else { 0. });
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
                b.show(s.glow, m.is_some() && alpha > 0.4);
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
                if let Some(gh) = g.ghost.as_ref().filter(|_| !thumbs) {
                    if gh.slot == i {
                        lift.y = -12.;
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
            let own = if left { g.teach_summon } else { teach };
            if thumbs {
                (tone, frame) = (tone.with_alpha(alpha), frame.with_alpha(alpha));
                // O da máquina é um painel, e o da magia, o desenho do hexágono.
                let bed = s.bed.1.with_alpha(alpha * 0.94);
                if left {
                    b.fill(s.bed.0, bed);
                } else {
                    b.tint(s.bed.0, bed);
                }
                if held {
                    scale *= 0.94;
                }
                // Quem está aprendendo vê o botão pulsar.
                let beat = own && (clock * 5.).sin() > 0.;
                b.show(s.mark, held || beat);
            } else {
                b.show(s.mark, mine);
            }
            b.place(s.root, lift, scale, 0.);
            b.tint(s.photo, tone);
            if let Some(e) = s.second {
                b.tint(e, tone);
            }
            b.tint(s.frame, frame);
            b.show(s.price, see);
            // ---------- tecla ----------
            if thumbs {
                s.keys.clear();
                b.show(s.cap, false);
                continue;
            }
            if s.keys != keys {
                ui.cmd.entity(s.cap).despawn_related::<Children>();
                for key in &keys {
                    cap(ui, s.cap, *key, key.tall(20.));
                }
                s.keys = keys;
            }
            b.show(s.cap, (see || own || mine) && !taken(g, &s.keys, seat));
            b.place(s.cap, Vec2::ZERO, 1. / k.big, 0.);
        }
    }
}
