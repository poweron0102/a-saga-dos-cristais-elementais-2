//! O Grimório: sete casas com a Mine no meio. O que encosta, liga.
use super::{super::pics, *};
use crate::game::{
    prologue::view::pics::Pic,
    rules::spell::{Effect, Form, Gem, Spell, around, hexes},
};
use pics::Studio;

/// O desenho da magia num botão de 50 de altura, `z` vezes maior.
pub fn badge(ui: &mut Ui, studio: &Studio, parent: Entity, circle: &Circle, z: f32) {
    let rect = |x: f32, y: f32, side: f32| rect(x * z, y * z, side * z, side * z);
    let spell = Spell::read(circle);
    let Some(n) = spell.first() else {
        let pic = Pic::Icon(crate::game::ui::Icon::Book);
        studio.pic(ui, parent, rect(10., 9., 32.), pic);
        return;
    };
    let form = pics::rune(Rune::Form(n.form));
    studio.pic(ui, parent, rect(8., 5., 34.), form);
    if n.effect != Effect::Arcane {
        studio.pic(ui, parent, rect(26., 23., 22.), pics::effect(n.effect));
    }
}

/// O nome da magia, se ela já sai.
pub fn name(circle: &Circle) -> String {
    let spell = Spell::read(circle);
    if spell.valid() || circle.is_empty() {
        spell.name()
    } else {
        t!("grimorio.incompleta").into()
    }
}

/// Meio da casa, dentro do painel do livro.
pub fn center(k: Hex) -> Vec2 {
    let (q, r) = (f32::from(k.0), f32::from(k.1));
    Vec2::new(268. + 142. * (q + r / 2.), 239. + 123. * r)
}

fn boxed(at: Vec2, w: f32, h: f32) -> Node {
    rect(at.x - w / 2., at.y - h / 2., w, h)
}

fn tinted(ui: &mut Ui, studio: &Studio, parent: Entity, node: Node, file: &'static str, c: Color) {
    let e = studio.pic(ui, parent, node, Pic::File(file));
    let image = ImageNode {
        color: c,
        ..studio.image(&ui.assets, Pic::File(file))
    };
    ui.cmd.entity(e).insert(image);
}

/// Casa apontada.
pub fn frame(ui: &mut Ui, studio: &Studio, parent: Entity, k: Hex) {
    let c = color(CREAM).with_alpha(0.75);
    tinted(
        ui,
        studio,
        parent,
        boxed(center(k), 142., 163.),
        "hex_linha",
        c,
    );
}

/// Uma peça na casa dela: forma em hexágono, cristal em losango, o resto redondo.
pub fn piece(
    ui: &mut Ui,
    studio: &Studio,
    parent: Entity,
    k: Hex,
    r: Rune,
    effect: Option<Effect>,
    alpha: f32,
) {
    let at = center(k);
    let tone = match (r, effect) {
        (Rune::Gem(g), _) => g.effect().color(),
        (Rune::Form(_), Some(e)) => e.color(),
        (Rune::Form(_), None) => 0xff98c5,
        _ => 0xffd36a,
    };
    let bed = color(tone).mix(&color(0x0d1b2f), 0.74).with_alpha(alpha);
    let edge = color(tone).with_alpha(alpha);
    let white = Color::WHITE.with_alpha(alpha);
    let icon = |ui: &mut Ui, at: Vec2, size: f32, pic: Pic| {
        let e = studio.pic(ui, parent, boxed(at, size, size), pic);
        let image = ImageNode {
            color: white,
            ..studio.image(&ui.assets, pic)
        };
        ui.cmd.entity(e).insert(image);
    };
    match r {
        Rune::Form(_) => {
            tinted(ui, studio, parent, boxed(at, 120., 138.), "hex", bed);
            tinted(ui, studio, parent, boxed(at, 122., 141.), "hex_linha", edge);
            icon(ui, at - Vec2::Y * 9., 62., pics::rune(r));
            if let Some(e) = effect.filter(|e| *e != Effect::Arcane) {
                let node = Node {
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::MAX,
                    ..boxed(at + Vec2::new(38., -39.), 50., 50.)
                };
                let disc = ui.panel(parent, node, 0x0b1424, 1.);
                ui.cmd
                    .entity(disc)
                    .insert((BorderColor::all(edge), Pickable::IGNORE));
                icon(ui, at + Vec2::new(38., -39.), 33., pics::effect(e));
                let hold = ui
                    .cmd
                    .spawn((
                        ChildOf(parent),
                        boxed(at + Vec2::Y * 40., 110., 18.),
                        Pickable::IGNORE,
                    ))
                    .id();
                caption(ui, hold, 0., e.name(), 12.5, tone);
            }
        }
        Rune::Gem(_) => {
            tinted(
                ui,
                studio,
                parent,
                boxed(at, 94., 110.),
                "losango_alto",
                bed,
            );
            tinted(
                ui,
                studio,
                parent,
                boxed(at, 96., 112.),
                "losango_linha",
                edge,
            );
            icon(ui, at, 48., pics::rune(r));
        }
        _ => {
            let node = Node {
                border: UiRect::all(px(2.5)),
                border_radius: BorderRadius::MAX,
                ..boxed(at, 88., 88.)
            };
            let disc = ui.panel(parent, node, 0x0b1424, 1.);
            ui.cmd.entity(disc).insert((
                BackgroundColor(bed),
                BorderColor::all(edge),
                Pickable::IGNORE,
            ));
            icon(ui, at, 52., pics::rune(r));
        }
    }
}

/// Traço com pontos entre duas casas ligadas.
fn bond(ui: &mut Ui, parent: Entity, a: Vec2, b: Vec2, tone: u32) {
    let middle = (a + b) / 2.;
    let to = b - a;
    let turn = UiTransform::from_rotation(Rot2::radians(to.y.atan2(to.x)));
    let line = ui.panel(parent, boxed(middle, 78., 13.), tone, 0.42);
    ui.cmd.entity(line).insert((turn, Pickable::IGNORE));
    for i in -1..=1 {
        let node = Node {
            border_radius: BorderRadius::MAX,
            ..boxed(middle + to.normalize() * i as f32 * 12., 6., 6.)
        };
        let e = ui.panel(parent, node, tone, 1.);
        ui.cmd.entity(e).insert(Pickable::IGNORE);
    }
}

/// O livro aberto. Devolve o nó onde o fantasma da peça aparece.
pub fn table(ui: &mut Ui, studio: &Studio, middle: Entity, g: &Game, slot: usize) -> Entity {
    let circle = &g.kit.circles[slot];
    let spell = Spell::read(circle);
    for (d, alpha) in [(464., 0.34), (446., 0.2)] {
        let node = Node {
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            ..boxed(center(FOCUS), d, d)
        };
        let e = ui.panel(middle, node, NAVY, 0.);
        ui.cmd
            .entity(e)
            .insert(BorderColor::all(color(0x9a8a78).with_alpha(alpha)));
    }
    for k in hexes(RINGS).into_iter().filter(|k| *k != FOCUS) {
        let at = center(k);
        let bed = color(0x13253f);
        tinted(ui, studio, middle, boxed(at, 136., 157.), "hex", bed);
        let edge = color(0x35496a);
        tinted(ui, studio, middle, boxed(at, 136., 157.), "hex_linha", edge);
    }
    // ---------- ligações ----------
    for (k, form) in &spell.forms {
        let tone = form.node.effect.color();
        if form.order == Some(0) && around(FOCUS).contains(k) {
            bond(ui, middle, center(FOCUS), center(*k), 0xff98c5);
        }
        for v in form.gems.iter().chain(&form.marks) {
            bond(ui, middle, center(*v), center(*k), tone);
        }
    }
    // ---------- peças ----------
    for (k, r) in circle.iter().filter(|(k, _)| ring(**k) <= RINGS) {
        let form = spell.forms.get(k);
        piece(ui, studio, middle, *k, *r, form.map(|f| f.node.effect), 1.);
        // Três elementos brigando na mesma forma.
        if form.is_some_and(|f| f.brawl) {
            let at = center(*k) + Vec2::new(38., -39.);
            studio.pic(ui, middle, boxed(at, 40., 40.), Pic::File("i_cancela"));
        }
    }
    let face = |d: f32, wide: f32| Node {
        border: UiRect::all(px(wide)),
        border_radius: BorderRadius::MAX,
        ..boxed(center(FOCUS), d, d)
    };
    let e = ui.panel(middle, face(130., 3.), 0x0b1424, 1.);
    ui.cmd.entity(e).insert(BorderColor::all(color(PINK)));
    let e = studio.pic(ui, middle, face(114., 2.), Pic::File("r_mine"));
    ui.cmd.entity(e).insert(BorderColor::all(color(PINK)));
    let ghost = ui
        .cmd
        .spawn((ChildOf(middle), rect(0., 0., 536., 478.), Pickable::IGNORE))
        .id();
    // ---------- onde o mouse encosta ----------
    for k in hexes(RINGS).into_iter().filter(|k| *k != FOCUS) {
        let e = ui
            .cmd
            .spawn((ChildOf(middle), boxed(center(k), 138., 120.)))
            // Só o mouse que anda leva o cursor: a tela refeita não o puxa de volta.
            .observe(move |_: On<PointerMove>, mut desk: ResMut<Desk>| {
                if !desk.gear.pad() {
                    desk.cell = Some(k);
                }
            })
            .observe(move |e: On<PointerOut>, mut desk: ResMut<Desk>| {
                // O dedo que sai deixa escolhida a casa em que tocou.
                let stays = desk.gear.pad() || e.pointer.id.is_touch() && !desk.carry;
                if desk.cell == Some(k) && !stays {
                    desk.cell = None;
                }
            })
            .observe(move |e: On<PointerClick>, mut desk: ResMut<Desk>| {
                desk.cell = Some(k);
                if e.pointer.id.is_touch() && (desk.rune.is_none() || desk.carry) {
                    // De mão vazia o toque só escolhe: tirar tem botão próprio.
                    return;
                }
                desk.acts.push(match e.button {
                    PointerButton::Secondary => Do::Remove,
                    _ => Do::Place,
                });
            })
            .observe(move |e: On<PointerDragStart>, mut desk: ResMut<Desk>| {
                // Arrastar uma peça do livro a tira de lá.
                if desk.rune.is_none() && !e.pointer.id.is_touch() {
                    desk.cell = Some(k);
                    desk.acts.push(Do::Place);
                }
            })
            .observe(move |e: On<PointerDrag>, mut desk: ResMut<Desk>| {
                let far = e.pointer.id.is_touch() && e.distance.length() > JITTER;
                if far && desk.rune.is_none() && !desk.carry {
                    desk.cell = Some(k);
                    desk.acts.push(Do::Place);
                    desk.carry = true;
                }
            })
            .id();
        drop_here(ui, e);
    }
    ghost
}

/// O que cada elemento faz com o mapa, na tabela de textos.
fn scenery(e: Effect) -> &'static [&'static str] {
    match e {
        Effect::Arcane => &[],
        Effect::Fire => &[
            "cenario.queima_raizes",
            "cenario.derrete_gelo",
            "cenario.acende_braseiro",
        ],
        Effect::Water => &["cenario.apaga_fogo", "cenario.empurra_leve"],
        Effect::Earth => &["cenario.ergue_terra", "cenario.banco_de_areia"],
        Effect::Air => &["cenario.empurra_perto", "cenario.espalha_fogo"],
        Effect::Steam => &["cenario.flutua", "cenario.derrete_gelo"],
        Effect::Magma => &["cenario.vira_pedra", "cenario.queima_raizes"],
        Effect::Blast => &["cenario.quebra_rocha", "cenario.queima_raizes"],
        Effect::Ice => &["cenario.congela_rio", "cenario.escorrega"],
        Effect::Roots => &["cenario.ponte_viva", "cenario.ponte_queima"],
        Effect::Shards => &["cenario.corta_raizes"],
    }
}

/// Quanto a magia gasta de mana.
pub fn meter(circle: &Circle, spell: &Spell) -> Meter {
    let times = 100 / spell.mana.max(1);
    let end = if circle.is_empty() {
        String::new()
    } else if times > 1 {
        t!("grimorio.seguidas", n = times)
    } else {
        t!("grimorio.uma_por_vez").into()
    };
    Meter {
        value: t!("grimorio.mana", n = spell.mana),
        end,
        part: spell.mana as f32 / 60.,
        tone: 0x5ab8ff,
    }
}

/// O que falta para a magia existir.
pub fn lack(circle: &Circle) -> &'static str {
    t!(if circle.is_empty() {
        "grimorio.circulo_vazio"
    } else {
        "grimorio.nada_encosta"
    })
}

/// O que a forma faz, com o que os cristais põem nela.
pub fn deed(form: Form, effect: Effect) -> String {
    let text = Rune::Form(form).about();
    if effect == Effect::Arcane {
        return text.into();
    }
    let then = t!("grimorio.em_inimigos", feito = effect.deed());
    format!("{text} {then}")
}

/// O que a magia muda no mapa.
pub fn changes(spell: &Spell) -> Vec<(Effect, &'static str)> {
    let mut effects: Vec<Effect> = vec![];
    for n in spell.roots.iter().take(3) {
        if n.effect != Effect::Arcane && !effects.contains(&n.effect) {
            effects.push(n.effect);
        }
    }
    let all = effects.into_iter();
    all.flat_map(|e| scenery(e).iter().map(move |t| (e, t!(t))))
        .collect()
}

pub fn sums(ui: &mut Ui, studio: &Studio, parent: Entity, g: &Game, slot: usize) {
    let circle = &g.kit.circles[slot];
    let spell = Spell::read(circle);
    gauge(ui, parent, 238., &meter(circle, &spell));
    if spell.roots.is_empty() {
        prose(ui, parent, (14., 272., 360.), lack(circle), 14., MUTED);
    }
    for (i, n) in spell.roots.iter().take(3).enumerate() {
        let y = 268. + i as f32 * 74.;
        let pic = pics::rune(Rune::Form(n.form));
        studio.pic(ui, parent, rect(14., y, 36., 36.), pic);
        let line = row(ui, parent, 7.);
        ui.cmd.entity(line).insert(Node {
            position_type: PositionType::Absolute,
            left: px(58),
            top: px(y),
            column_gap: px(7),
            align_items: AlignItems::Baseline,
            ..default()
        });
        for (text, size, c) in [
            (t!("grimorio.na_hora"), 12.5, GOLD),
            (&n.title(), 15.5, CREAM),
        ] {
            let e = ui.label(line, 0., 0., text, size, c);
            ui.cmd.entity(e).insert(Node::default());
        }
        let text = deed(n.form, n.effect);
        prose(ui, parent, (58., y + 21., 318.), &text, 13.5, MUTED);
    }
    let all = changes(&spell);
    if all.is_empty() {
        return;
    }
    ui.panel(parent, rect(14., 430., 362., 1.), LINE, 1.);
    title(ui, parent, 14., 437., t!("grimorio.no_cenario"));
    for (i, (e, text)) in all.into_iter().take(3).enumerate() {
        let y = 459. + i as f32 * 24.;
        studio.pic(ui, parent, rect(14., y, 19., 19.), pics::effect(e));
        ui.label(parent, 39., y, text, 13.5, CREAM);
    }
}

/// Dois cristais diferentes na mesma forma viram outra coisa: o outro cristal e o que sai.
pub fn mixes(g: &Game, gem: Gem) -> Vec<(Rune, Effect)> {
    let others = g.kit.runes().into_iter();
    others
        .filter(|x| matches!(x, Rune::Gem(x) if *x != gem))
        .filter_map(|x| {
            let dart = ((1, 0), Rune::Form(Form::Dart));
            let mix = Circle::from([dart, ((0, 1), Rune::Gem(gem)), ((1, -1), x)]);
            Some((x, Spell::read(&mix).first()?.effect))
        })
        .collect()
}

/// Cartão do alto: a runa da vez. Sem nenhuma, o que dois cristais viram juntos.
pub fn card(
    ui: &mut Ui,
    studio: &Studio,
    parent: Entity,
    g: &Game,
    slot: usize,
    about: Option<Good>,
) {
    let big = |ui: &mut Ui, x: f32, y: f32, text: &str| {
        let e = ui.label(parent, x, y, text, 22., CREAM);
        let font = ui.font(40.).with_font_size(22.);
        ui.cmd.entity(e).insert(font);
    };
    let Some(Good::Rune(r)) = about else {
        let spell = Spell::read(&g.kit.circles[slot]);
        let halo = Pic::File("sombra");
        let e = studio.pic(ui, parent, rect(75., 4., 240., 190.), halo);
        let tone = spell.first().map_or(0x4a6a9a, |n| n.effect.color());
        ui.cmd.entity(e).insert(ImageNode {
            color: color(tone).with_alpha(0.4),
            ..studio.image(&ui.assets, halo)
        });
        let pic = match spell.first() {
            Some(n) => pics::rune(Rune::Form(n.form)),
            None => Pic::Icon(crate::game::ui::Icon::Book),
        };
        studio.pic(ui, parent, rect(137., 38., 116., 116.), pic);
        if let Some(n) = spell.first().filter(|n| n.effect != Effect::Arcane) {
            studio.pic(
                ui,
                parent,
                rect(219., 100., 66., 66.),
                pics::effect(n.effect),
            );
        }
        let e = caption(ui, parent, 190., &spell.name(), 21., CREAM);
        let font = ui.font(40.).with_font_size(21.);
        ui.cmd.entity(e).insert(font);
        return;
    };
    studio.pic(ui, parent, rect(18., 16., 72., 72.), pics::rune(r));
    big(ui, 104., 18., r.name());
    studio.pic(ui, parent, rect(104., 52., 23., 23.), Pic::File("s_mana"));
    ui.label(
        parent,
        134.,
        53.,
        t!("grimorio.mana", n = r.mana()),
        14.5,
        CREAM,
    );
    match r {
        Rune::Gem(gem) => {
            let deed = t!("grimorio.em_inimigos", feito = gem.effect().deed());
            prose(ui, parent, (18., 96., 356.), &deed, 14., MUTED);
            for (i, (x, e)) in mixes(g, gem).into_iter().enumerate() {
                let y = 124. + i as f32 * 31.;
                studio.pic(ui, parent, rect(18., y, 26., 26.), pics::rune(r));
                ui.label(parent, 50., y + 2., "+", 16., MUTED);
                studio.pic(ui, parent, rect(66., y, 26., 26.), pics::rune(x));
                ui.label(parent, 98., y + 2., "=", 16., MUTED);
                studio.pic(ui, parent, rect(116., y, 26., 26.), pics::effect(e));
                let text = format!("{}: {}", e.name(), e.deed());
                ui.label(parent, 150., y + 4., text, 14., CREAM);
            }
        }
        r => prose(ui, parent, (18., 100., 356.), r.about(), 14., MUTED),
    }
}
