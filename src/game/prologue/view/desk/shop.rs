//! A Oficina: paleta por família, a bancada no meio e as contas da máquina.
use super::{super::pics, bench, *};
use crate::game::{
    prologue::view::pics::{Pic, Shot},
    rules::parts::Family,
};
use bevy::picking::events::{PointerDrag, PointerPress, PointerScroll};
use pics::Studio;

pub fn badge(ui: &mut Ui, studio: &Studio, parent: Entity, i: usize) {
    let node = rect(4., 2., 46., 46.);
    studio.pic(ui, parent, node, Pic::Shot(Shot::Plan(i)));
}

pub fn shelf(ui: &mut Ui, studio: &Studio, parent: Entity, g: &Game) -> Vec<Tile> {
    let mut y = 73.;
    let mut out = vec![];
    for (_, name, parts) in g.kit.families() {
        title(ui, parent, 26., y, name);
        y += 20.;
        for (i, part) in parts.iter().enumerate() {
            let good = Good::Part(*part);
            let at = (24. + (i % 4) as f32 * 71.5, y + (i / 4) as f32 * 78.);
            out.push(tile(ui, studio, parent, at, good, g));
        }
        y += parts.len().div_ceil(4) as f32 * 78. + 6.;
    }
    out
}

/// A bancada. Devolve os lados da moldura do cursor.
pub fn table(ui: &mut Ui, middle: Entity, bench: &bench::Bench, sign: &Sign) -> Vec<Entity> {
    let e = ui
        .cmd
        .spawn((
            ChildOf(middle),
            rect(0., 0., 536., 478.),
            ImageNode::new(bench.image.clone()),
        ))
        .observe(|e: On<PointerMove>, mut desk: ResMut<Desk>| {
            desk.point = e.hit.position.map(|p| p.truncate());
        })
        .observe(|_: On<PointerOut>, mut desk: ResMut<Desk>| {
            desk.point = None;
            if !desk.gear.pad() {
                desk.face = None;
            }
        })
        .observe(|e: On<PointerPress>, mut desk: ResMut<Desk>| {
            desk.dragged = false;
            desk.point = e.hit.position.map(|p| p.truncate());
        })
        .observe(|e: On<PointerDrag>, mut desk: ResMut<Desk>| {
            if e.distance.length() > 5. {
                desk.dragged = true;
            }
            if desk.dragged {
                desk.orbit.x -= e.delta.x * 0.009;
                desk.orbit.y = (desk.orbit.y + e.delta.y * 0.007).clamp(0.08, 1.35);
            }
        })
        .observe(|e: On<PointerScroll>, mut desk: ResMut<Desk>| {
            let by = 1. - e.y.signum() * 0.08;
            desk.orbit.z = (desk.orbit.z * by).clamp(7., 19.);
        })
        .observe(|e: On<PointerClick>, mut desk: ResMut<Desk>| {
            if !std::mem::take(&mut desk.dragged) {
                desk.acts.push(match e.button {
                    PointerButton::Secondary => Do::Remove,
                    _ => Do::Place,
                });
            }
        })
        .id();
    drop_here(ui, e);
    let edges = (0..4).map(|_| {
        let e = loose(ui, middle, 0., 4.);
        ui.cmd.entity(e).insert(BackgroundColor(color(GOLD)));
        e
    });
    let edges = edges.collect();
    let on = sign.mirror;
    let node = Node {
        width: Val::Auto,
        padding: UiRect::axes(px(8), px(0)),
        column_gap: px(8),
        align_items: AlignItems::Center,
        ..rect(12., 12., 0., 36.)
    };
    let e = button(ui, middle, node, Do::Mirror, on.then_some(GOLD));
    for key in press(sign.gear, "X", Knob::Rt) {
        cap(ui, e, key, 21.);
    }
    let text = if on { "Espelho ligado" } else { "Sem espelho" };
    word(ui, e, text, 13.5, if on { CREAM } else { MUTED }, false);
    edges
}

/// O que a peça faz numa briga, em duas palavras.
fn trait_of(part: Part) -> &'static str {
    match part {
        Part::Driver => "o Rudeus dirige",
        Part::Rider => "a Mine lança dali",
        Part::Reliquary => "guarda a magia",
        _ if part.melee() => "ao encostar",
        _ if part.shoots() => "atira em frente",
        _ => match part.sheet().family {
            Family::Motion => "leva a briga",
            Family::Body => "segura a pancada",
            _ => "",
        },
    }
}

/// O que cada magia da Mine faz com a máquina.
fn combos(plan: &Plan) -> Vec<(Pic, &'static str)> {
    use crate::game::rules::spell::{Effect as E, Form as F};
    let has = |list: &[Part]| list.iter().any(|p| plan.count(*p) > 0);
    let vault = plan.count(Part::Reliquary) > 0;
    let mut out = vec![];
    if vault {
        let pic = Pic::Shot(Shot::Part(Part::Reliquary));
        out.push((pic, "O Relicário guarda a magia que acertar nele"));
    }
    let form = |f| pics::rune(Rune::Form(f));
    if has(&[Part::Saw]) && !vault {
        out.push((form(F::Dart), "O Dardo carrega a arma que acertar"));
    }
    out.push((form(F::Wave), "A Onda ecoa em volta da máquina"));
    if has(&[Part::Saw, Part::Spikes, Part::Fist, Part::Cannon]) {
        let text = "Inimigo congelado se estilhaça: dano triplo";
        out.push((pics::effect(E::Ice), text));
    }
    if has(&[Part::Barrel, Part::Cannon]) {
        out.push((pics::effect(E::Blast), "Explosão bem maior"));
    }
    if has(&[Part::Saw]) {
        out.push((pics::effect(E::Roots), "Quem está preso não sai da frente"));
    }
    if has(&[Part::Wheel]) {
        let text = "Empurrão: a máquina dispara para a frente";
        out.push((pics::effect(E::Air), text));
    }
    out.push((
        pics::effect(E::Fire),
        "Fornalha em brasa: tudo mais rápido por 6 s",
    ));
    out.push((
        pics::effect(E::Earth),
        "Conserta e deixa a lataria dura por 10 s",
    ));
    out.truncate(4);
    out
}

fn number(v: f32) -> String {
    format!("{v:.1}").replace(".0", "").replace('.', ",")
}

pub fn sums(ui: &mut Ui, studio: &Studio, parent: Entity, g: &Game, slot: usize) {
    let plan = &g.kit.plans[slot];
    let limit = g.world.limits.project;
    let (charge, hp) = (plan.charge(), plan.hp());
    let value = (charge.to_string(), "de Carga", format!("limite {limit}"));
    gauge(ui, parent, 238., value, charge as f32 / limit as f32, GOLD);
    let speed = if plan.wheels() > 0 {
        format!("{} casas/s", number(plan.speed()))
    } else {
        "fica parada".into()
    };
    let value = (format!("{}", hp.round()), "de vida", speed);
    gauge(ui, parent, 262., value, hp / 1000., 0x7ddc6a);
    let mut parts: Vec<Part> = vec![];
    for (_, p) in &plan.0 {
        if !parts.contains(&p.part) && !matches!(p.part, Part::Furnace | Part::Block) {
            parts.push(p.part);
        }
    }
    parts.sort_by_key(|p| std::cmp::Reverse((p.melee() || p.shoots(), p.sheet().charge)));
    for (i, part) in parts.iter().take(6).enumerate() {
        let (x, y) = (14. + (i % 2) as f32 * 188., 293. + (i / 2) as f32 * 42.);
        let pic = Pic::Shot(Shot::Part(*part));
        studio.pic(ui, parent, rect(x, y, 36., 36.), pic);
        let n = plan.count(*part);
        let name = part.sheet().name;
        let name = if n > 1 {
            format!("{n}× {name}")
        } else {
            name.into()
        };
        ui.label(parent, x + 42., y, name, 14.5, CREAM);
        ui.label(parent, x + 42., y + 18., trait_of(*part), 12.5, MUTED);
    }
    if parts.is_empty() {
        let text = "Só a Fornalha por enquanto. Escolha uma peça na esquerda.";
        prose(ui, parent, (14., 296., 360.), text, 13.5, MUTED);
        return;
    }
    ui.panel(parent, rect(14., 424., 362., 1.), LINE, 1.);
    title(ui, parent, 14., 430., "Com a magia da Mine");
    for (i, (pic, text)) in combos(plan).into_iter().take(3).enumerate() {
        let y = 451. + i as f32 * 26.;
        studio.pic(ui, parent, rect(14., y, 20., 20.), pic);
        ui.label(parent, 40., y + 1., text, 13.5, CREAM);
    }
}

/// Cartão do alto: a peça da vez, com o que custa, o que aguenta e o que faz.
pub fn card(
    ui: &mut Ui,
    studio: &Studio,
    parent: Entity,
    g: &Game,
    slot: usize,
    about: Option<Good>,
) {
    let Some(Good::Part(part)) = about else {
        // Sem peça na conversa, a máquina inteira.
        let halo = studio.pic(ui, parent, rect(75., 4., 240., 190.), Pic::File("sombra"));
        ui.cmd.entity(halo).insert(ImageNode {
            color: color(0x4a6a9a).with_alpha(0.5),
            ..studio.image(&ui.assets, Pic::File("sombra"))
        });
        let pic = Pic::Shot(Shot::Plan(slot));
        studio.pic(ui, parent, rect(101., 6., 188., 188.), pic);
        let name = g.kit.plans[slot].name();
        let e = caption(ui, parent, 194., &name, 21., CREAM);
        let font = ui.font(40.).with_font_size(21.);
        ui.cmd.entity(e).insert(font);
        return;
    };
    let sheet = part.sheet();
    let pic = Pic::Shot(Shot::Part(part));
    studio.pic(ui, parent, rect(12., 14., 124., 124.), pic);
    let e = ui.label(parent, 146., 18., sheet.name, 22., CREAM);
    let font = ui.font(40.).with_font_size(22.);
    ui.cmd.entity(e).insert(font);
    let left = g.kit.left(about.unwrap());
    let facts = [
        ("s_carga", sheet.charge.to_string(), "de Carga"),
        ("s_vida", format!("{}", sheet.hp.round()), "de vida"),
        ("i_mochila", left.to_string(), "sobrando"),
    ];
    for (i, (file, n, what)) in facts.into_iter().enumerate() {
        if part == Part::Furnace && i == 2 {
            continue;
        }
        let y = 52. + i as f32 * 27.;
        studio.pic(ui, parent, rect(146., y, 23., 23.), Pic::File(file));
        ui.label(parent, 176., y + 1., format!("{n} {what}"), 14.5, CREAM);
    }
    prose(ui, parent, (16., 146., 358.), sheet.about, 14., MUTED);
}
