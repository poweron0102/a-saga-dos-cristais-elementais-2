//! Os kits dos cantos de baixo: o rosto com a vida e a Carga ou a mana, e uma casa por
//! máquina ou magia. No controle a casa escolhida fica à frente, com o botão que a usa.
use super::{super::pics, *};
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

struct Slot {
    /// Qual das quatro ela é.
    at: usize,
    root: Entity,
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
        g.world.mana / 100.
    };
    part.clamp(0., 1.)
}

fn build(
    ui: &mut Ui,
    studio: &Studio,
    root: Entity,
    who: usize,
    g: &Game,
    looks: [Option<Look>; 4],
) -> Kit {
    let left = who == RUDEUS;
    let count = looks.iter().flatten().count();
    let size = Vec2::new(134. + count as f32 * 65., 134.);
    let x = if left { 18. } else { 1262. - size.x };
    let e = ui
        .cmd
        .spawn((
            ChildOf(root),
            rect(x, 704. - size.y, size.x, size.y),
            // Só aparece quando já dá para pôr no lugar certo.
            Visibility::Hidden,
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
    let resource = bow(ui, res_grow, 4.5);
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
    let shown = looks.iter().enumerate();
    let slots = shown
        .filter_map(|(i, l)| Some(slot(ui, studio, shelf, who, i, (*l)?)))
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
        slots,
        pick: None,
        turn,
        turns: vec![],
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

fn slot(ui: &mut Ui, studio: &Studio, shelf: Entity, who: usize, i: usize, look: Look) -> Slot {
    let left = who == RUDEUS;
    let (w, h) = if left { (60., 60.) } else { (57., 62.) };
    let e = ui
        .cmd
        .spawn((
            ChildOf(shelf),
            Node {
                width: px(w),
                height: px(h),
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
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
            border_radius: BorderRadius::all(px(13)),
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
    let (photo, second) = if left {
        ui.panel(e, rect(6., 6., 48., 48.), 0x2b4164, 1.);
        let photo = studio.pic(ui, e, rect(3., 3., 54., 54.), Pic::Shot(Shot::Plan(i)));
        (photo, None)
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
            rect(w / 2. - 20., -46., 40., 40.),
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
    for who in [RUDEUS, MINE] {
        let look = looks(g, who);
        if hud.kits[who].as_ref().is_some_and(|k| k.looks == look) {
            continue;
        }
        let mut fresh = build(ui, studio, hud.root, who, g, look);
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
    for (who, k) in hud.kits.iter_mut().flatten().enumerate() {
        let left = who == RUDEUS;
        let seat = now.reader(who);
        let see = now.see[seat.who];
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
                cap(ui, k.turn, *key, 20.);
            }
            // Um botão só vai sempre para a frente.
            if turns.len() == 1 {
                let node = Node {
                    width: px(9),
                    height: px(11),
                    ..default()
                };
                studio.pic(ui, k.turn, node, Pic::File("seta"));
            }
            k.turns = turns;
        }
        // Com as quatro casas ele fica onde o custo aparece, e a lista já o mostra.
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
            b.place(s.root, lift, scale, 0.);
            b.tint(s.photo, tone);
            if let Some(e) = s.second {
                b.tint(e, tone);
            }
            b.tint(s.frame, frame);
            b.show(s.price, see);
            b.show(s.mark, mine);
            // ---------- tecla ----------
            let deed = if left {
                Deed::Summon(i)
            } else if seat.casts() {
                Deed::Cast(i)
            } else {
                Deed::Ask(i)
            };
            let keys = usable(g, deed, seat);
            if s.keys != keys {
                ui.cmd.entity(s.cap).despawn_related::<Children>();
                for key in &keys {
                    cap(ui, s.cap, *key, 20.);
                }
                s.keys = keys;
            }
            let own = if left { g.teach_summon } else { teach };
            b.show(s.cap, (see || own || mine) && !taken(g, &s.keys, seat));
            b.place(s.cap, Vec2::ZERO, 1. / k.big, 0.);
        }
    }
}
