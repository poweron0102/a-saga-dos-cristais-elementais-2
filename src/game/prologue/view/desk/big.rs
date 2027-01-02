//! A mesa na tela de mão: as abas e as casas do tamanho do dedo, a coluna da direita com
//! o que mais importa em letra grande e, embaixo dela, os botões para o polegar.
use super::{super::pics, *};
use crate::game::{
    prologue::view::pics::{Pic, Shot},
    rules::spell::Spell,
    ui::Icon,
};
use floor::{BAR, FEET};
use pics::Studio;

/// Botão que só serve com uma peça apontada.
pub struct Pick {
    disc: Entity,
    pic: Entity,
    name: Entity,
    tone: u32,
}

impl Pick {
    pub fn paint(&self, b: &mut Brush, on: bool) {
        let alpha = if on { 1. } else { 0.35 };
        b.border(self.disc, color(self.tone).with_alpha(alpha));
        b.tint(self.pic, Color::WHITE.with_alpha(alpha));
        b.ink(self.name, color(CREAM).with_alpha(alpha));
    }
}

pub fn around(ui: &mut Ui, studio: &Studio, frame: Entity, g: &Game, sign: &Sign) -> Around {
    let f = &sign.floor;
    let bar = ui.panel(frame, rect(0., 0., f.size.x, BAR), 0x0a1424, 1.);
    ui.cmd.entity(bar).insert(Pickable::IGNORE);
    let after = tabs(ui, studio, frame, g, sign);
    let after = slots(ui, studio, frame, g, sign, after + 16.);
    let done = f.size.x - f.edge - 132.;
    let e = button(ui, frame, rect(done, 15., 132., 74.), Do::Close, Some(MINT));
    center(ui, e, t!("mesa.pronto"), 24.);
    // ---------- nome ----------
    let name = if sign.tab == Tab::Shop {
        g.kit.plans[sign.slot].name()
    } else {
        book::name(&g.kit.circles[sign.slot])
    };
    let room = done - after - 20.;
    let node = rect(after + 10., 0., room, BAR);
    let hold = ui.cmd.spawn((ChildOf(frame), node, Pickable::IGNORE)).id();
    let size = (room / name.chars().count().max(1) as f32 / 0.56).clamp(17., 28.);
    let e = caption(ui, hold, BAR / 2. - size * 0.66, &name, size, CREAM);
    let font = ui.font(40.).with_font_size(size);
    ui.cmd.entity(e).insert(font);
    if sign.gear.pad() && homes(&g.kit, sign.tab) > 1 {
        let keys = [Knob::Lb, Knob::Rb].map(|k| press(sign.gear, "", k));
        caps(ui, hold, (room / 2. - 28., 8.), &keys.concat(), 20.);
    }
    // ---------- direita ----------
    let r = f.right;
    let node = rect(r.min.x, r.min.y, r.width(), r.height() - FEET);
    let card = ui.cmd.spawn((ChildOf(frame), node, Pickable::IGNORE)).id();
    Around {
        card,
        verbs: vec![],
        exit: Entity::PLACEHOLDER,
        wipe: Entity::PLACEHOLDER,
        picks: feet(ui, studio, frame, sign),
    }
}

/// Um texto no meio do botão.
fn center(ui: &mut Ui, parent: Entity, text: &str, size: f32) {
    ui.cmd.entity(parent).entry::<Node>().and_modify(|mut n| {
        n.align_items = AlignItems::Center;
        n.justify_content = JustifyContent::Center;
    });
    word(ui, parent, text, size, CREAM, false);
}

/// As abas que já existem. Devolve onde elas acabam.
fn tabs(ui: &mut Ui, studio: &Studio, frame: Entity, g: &Game, sign: &Sign) -> f32 {
    let mut x = sign.floor.edge;
    for (name, face, to, known, tone) in [
        (t!("mesa.oficina"), "r_rudeus", Tab::Shop, g.kit.bench, GOLD),
        (t!("mesa.grimorio"), "r_mine", Tab::Book, g.kit.book, PINK),
    ] {
        if !known {
            continue;
        }
        let on = to == sign.tab;
        let node = rect(x, 15., 184., 74.);
        let e = button(ui, frame, node, Do::Go(to), on.then_some(tone));
        let mut node = rect(12., 12., 48., 48.);
        node.border_radius = BorderRadius::MAX;
        studio.pic(ui, e, node, Pic::File(face));
        let y = if on || !sign.gear.pad() { 22. } else { 10. };
        let c = if on { CREAM } else { MUTED };
        let text = ui.label(e, 70., y, name, tab_size(106., 22.), c);
        ui.cmd.entity(text).insert(Pickable::IGNORE);
        if !on && sign.gear.pad() {
            caps(ui, e, (70., 40.), &press(sign.gear, "", Knob::Select), 20.);
        }
        x += 194.;
    }
    x
}

/// Os projetos ou as magias, com a moldura que eles têm no jogo.
fn slots(ui: &mut Ui, studio: &Studio, frame: Entity, g: &Game, sign: &Sign, x: f32) -> f32 {
    let shop = sign.tab == Tab::Shop;
    let n = homes(&g.kit, sign.tab);
    for (i, circle) in g.kit.circles.iter().enumerate().take(n) {
        let on = i == sign.slot;
        let node = rect(x + i as f32 * 94., 9., 86., 86.);
        let tone = on.then_some(if shop { GOLD } else { PINK });
        let e = button(ui, frame, node, Do::Slot(i), tone);
        let hold = Node {
            position_type: PositionType::Absolute,
            left: px(-1),
            top: px(-1),
            ..default()
        };
        let hold = ui.cmd.spawn((ChildOf(e), hold, Pickable::IGNORE)).id();
        if shop {
            shop::badge(ui, studio, hold, i, 1.6);
        } else {
            book::badge(ui, studio, hold, circle, 1.6);
        }
    }
    x + n as f32 * 94.
}

/// Os botões redondos no pé da coluna, com o nome embaixo.
fn feet(ui: &mut Ui, studio: &Studio, frame: Entity, sign: &Sign) -> Vec<Pick> {
    let r = sign.floor.right;
    let step = (r.width() + 10.) / 4.;
    let side = (step - 10.).min(86.);
    let mirror = if sign.mirror { MINT } else { LINE };
    let mut all = vec![
        (
            Pic::File("i_cancela"),
            RED,
            t!("mesa.tirar"),
            Do::Remove,
            Knob::X,
        ),
        (
            Pic::Icon(Icon::Undo),
            if sign.undo { CREAM } else { LINE },
            t!("mesa.desfazer"),
            Do::Undo,
            Knob::Lt,
        ),
    ];
    if sign.tab == Tab::Shop {
        let turn = (
            Pic::File("i_gira"),
            GOLD,
            t!("mesa.virar"),
            Do::Turn,
            Knob::Y,
        );
        let pair = (
            Pic::File("i_trocar"),
            mirror,
            t!("mesa.espelho"),
            Do::Mirror,
            Knob::Rt,
        );
        all.splice(0..0, [turn, pair]);
    }
    let mut picks = vec![];
    let first = 4 - all.len();
    for (i, (pic, tone, name, act, key)) in all.into_iter().enumerate() {
        let x = r.min.x + (first + i) as f32 * step;
        let node = Node {
            border: UiRect::all(px(3)),
            border_radius: BorderRadius::MAX,
            ..rect(x, r.max.y - FEET + 22., side, side)
        };
        let disc = button(ui, frame, node.clone(), act, Some(tone));
        ui.cmd
            .entity(disc)
            .insert((node, BackgroundColor(color(0x0b1424))));
        let inner = side * 0.58;
        let gap = (side - inner) / 2. - 3.;
        let pic = studio.pic(ui, disc, rect(gap, gap, inner, inner), pic);
        let hold = Node {
            position_type: PositionType::Absolute,
            left: px(-24),
            right: px(-24),
            top: px(side + 2.),
            ..default()
        };
        let hold = ui.cmd.spawn((ChildOf(disc), hold, Pickable::IGNORE)).id();
        let name = caption(ui, hold, 0., name, 18., CREAM);
        if sign.gear.pad() {
            caps(ui, disc, (side - 24., -8.), &press(sign.gear, "", key), 24.);
        }
        if matches!(act, Do::Turn | Do::Remove) {
            picks.push(Pick {
                disc,
                pic,
                name,
                tone,
            });
        }
    }
    picks
}

/// Uma coluna em que cada coisa vem embaixo da outra.
fn column(ui: &mut Ui, parent: Entity) -> Entity {
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(20),
        width: percent(100),
        flex_direction: FlexDirection::Column,
        row_gap: px(16),
        ..default()
    };
    ui.cmd.spawn((ChildOf(parent), node, Pickable::IGNORE)).id()
}

/// Um parágrafo da coluna.
fn text(ui: &mut Ui, parent: Entity, text: &str, size: f32, c: u32) {
    let e = ui.label(parent, 0., 0., text, size, c);
    let node = Node {
        width: percent(100),
        ..default()
    };
    ui.cmd
        .entity(e)
        .insert((node, TextLayout::default(), Pickable::IGNORE));
}

/// Desenhos e uma frase na mesma linha.
fn line(ui: &mut Ui, studio: &Studio, parent: Entity, pics: &[(Pic, f32)], text: &str, size: f32) {
    let line = row(ui, parent, 10.);
    for (pic, side) in pics {
        let node = Node {
            width: px(*side),
            height: px(*side),
            flex_shrink: 0.,
            ..default()
        };
        studio.pic(ui, line, node, *pic);
    }
    word(ui, line, text, size, CREAM, false);
}

fn meter(ui: &mut Ui, parent: Entity, m: &Meter) {
    let node = Node {
        width: percent(100),
        height: px(50),
        ..default()
    };
    let hold = ui.cmd.spawn((ChildOf(parent), node, Pickable::IGNORE)).id();
    ui.label(hold, 0., 0., m.value.clone(), 23., CREAM);
    let e = ui.label(hold, 0., 3., m.end.clone(), 19., 0xb9c7da);
    ui.cmd.entity(e).insert(Node {
        position_type: PositionType::Absolute,
        right: px(0),
        top: px(3),
        ..default()
    });
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(34),
        width: percent(100),
        height: px(14),
        ..default()
    };
    let bar = ui.panel(hold, node, 0x26374f, 1.);
    let node = Node {
        width: percent(m.part.clamp(0., 1.) * 100.),
        height: percent(100),
        ..default()
    };
    ui.panel(bar, node, m.tone, 1.);
}

/// A coluna da direita: a peça da vez ou, sem nenhuma, a máquina ou a magia inteira.
pub fn card(
    ui: &mut Ui,
    studio: &Studio,
    parent: Entity,
    g: &Game,
    sign: &Sign,
    about: Option<Good>,
) {
    let all = column(ui, parent);
    // Quantas linhas de 74 ainda cabem depois dos medidores.
    let room = sign.floor.right.height() - FEET - 150.;
    let title = |ui: &mut Ui, name: &str| {
        let line = row(ui, all, 0.);
        word(ui, line, name, 28., CREAM, true);
    };
    match about {
        Some(Good::Part(part)) => {
            title(ui, part.name());
            let line = row(ui, all, 18.);
            let side = Node {
                width: px(124),
                height: px(124),
                flex_shrink: 0.,
                ..default()
            };
            studio.pic(ui, line, side, Pic::Shot(Shot::Part(part)));
            let list = Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(9),
                ..default()
            };
            let list = ui.cmd.spawn((ChildOf(line), list, Pickable::IGNORE)).id();
            for (file, words) in shop::facts(g, part) {
                self::line(ui, studio, list, &[(Pic::File(file), 30.)], &words, 20.);
            }
            text(ui, all, part.about(), 19., 0xb9c7da);
        }
        Some(Good::Sketch(s)) => {
            title(ui, s.name());
            let side = Node {
                width: px(150),
                height: px(150),
                ..default()
            };
            studio.pic(ui, all, side, pics::good(Good::Sketch(s)));
            text(ui, all, &super::lacks(g, s, sign.slot).1, 19., 0xb9c7da);
        }
        Some(Good::Perk(_)) => {}
        Some(Good::Rune(r)) => {
            title(ui, r.name());
            let mana = t!("grimorio.mana", n = r.mana());
            let icons = [(pics::rune(r), 72.), (Pic::File("s_mana"), 30.)];
            line(ui, studio, all, &icons, &mana, 20.);
            let Rune::Gem(gem) = r else {
                text(ui, all, r.about(), 19., 0xb9c7da);
                return;
            };
            let deed = t!("grimorio.em_inimigos", feito = gem.effect().deed());
            text(ui, all, &deed, 19., 0xb9c7da);
            for (x, e) in book::mixes(g, gem) {
                let icons = [r, x].map(|r| (pics::rune(r), 34.));
                let icons = [
                    icons[0],
                    icons[1],
                    (Pic::File("seta"), 16.),
                    (pics::effect(e), 34.),
                ];
                line(ui, studio, all, &icons, e.name(), 20.);
            }
        }
        None if sign.tab == Tab::Shop => {
            for m in shop::meters(g, sign.slot) {
                meter(ui, all, &m);
            }
            let crew = shop::crew(&g.kit.plans[sign.slot]);
            if crew.is_empty() {
                text(ui, all, t!(shop::BARE), 19., 0xb9c7da);
            }
            for (part, name) in crew.into_iter().take((room / 74.) as usize) {
                let line = row(ui, all, 14.);
                let node = Node {
                    width: px(58),
                    height: px(58),
                    flex_shrink: 0.,
                    ..default()
                };
                studio.pic(ui, line, node, Pic::Shot(Shot::Part(part)));
                let list = Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                };
                let list = ui.cmd.spawn((ChildOf(line), list, Pickable::IGNORE)).id();
                word(ui, list, &name, 20., CREAM, false);
                word(ui, list, shop::trait_of(part), 18., 0xb9c7da, false);
            }
        }
        None => {
            let circle = &g.kit.circles[sign.slot];
            let spell = Spell::read(circle);
            meter(ui, all, &book::meter(circle, &spell));
            if spell.roots.is_empty() {
                text(ui, all, book::lack(circle), 19., 0xb9c7da);
            }
            for n in spell.roots.iter().take(2) {
                text(ui, all, &book::deed(n.form, n.effect), 19., CREAM);
            }
            for (e, change) in book::changes(&spell).into_iter().take(3) {
                line(ui, studio, all, &[(pics::effect(e), 28.)], change, 19.);
            }
        }
    }
}
