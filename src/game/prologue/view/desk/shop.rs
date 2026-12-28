//! A Oficina: paleta por família, a bancada no meio e as contas da máquina.
use super::{super::pics, bench, *};
use crate::game::{
    prologue::view::pics::{Pic, Shot},
    rules::parts::Family,
};
use bevy::picking::events::{PointerPress, PointerScroll};
use pics::Studio;

/// Quanto a peça levada pelo dedo fica acima dele, em partes da altura da bancada.
const RAISED: f32 = 0.09;

/// A foto do projeto num botão de 50 de altura, `z` vezes maior.
pub fn badge(ui: &mut Ui, studio: &Studio, parent: Entity, i: usize, z: f32) {
    let node = rect(4. * z, 2. * z, 46. * z, 46. * z);
    studio.pic(ui, parent, node, Pic::Shot(Shot::Plan(i)));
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
            // Levada pelo dedo, a peça mira um pouco acima dele, onde dá para ver.
            let up = if desk.carry { RAISED } else { 0. };
            desk.point = (e.hit.position).map(|p| p.truncate() - Vec2::Y * up);
        })
        .observe(|e: On<PointerOut>, mut desk: ResMut<Desk>| {
            desk.point = None;
            // O dedo que sai deixa escolhida a peça em que tocou.
            if !desk.gear.pad() && (!e.pointer.id.is_touch() || desk.carry) {
                desk.face = None;
            }
        })
        .observe(|e: On<PointerPress>, mut desk: ResMut<Desk>| {
            desk.dragged = false;
            desk.point = e.hit.position.map(|p| p.truncate());
        })
        .observe(|e: On<PointerDrag>, mut desk: ResMut<Desk>| {
            let slack = if e.pointer.id.is_touch() { JITTER } else { 5. };
            if e.distance.length() > slack {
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
            // De mão vazia o toque só escolhe a peça: tirar tem botão próprio.
            let only_picks = e.pointer.id.is_touch() && desk.part.is_none();
            if !desk.dragged && !only_picks {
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
    if sign.floor.big {
        // O espelho fica com os outros botões, embaixo do polegar.
        return edges;
    }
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
pub fn trait_of(part: Part) -> &'static str {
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

/// A Carga e a vida da máquina.
pub fn meters(g: &Game, slot: usize) -> [Meter; 2] {
    let plan = &g.kit.plans[slot];
    let limit = g.world.limits.project;
    let (charge, hp) = (plan.charge(), plan.hp());
    let speed = if plan.wheels() > 0 {
        format!("{} casas/s", number(plan.speed()))
    } else {
        "fica parada".into()
    };
    [
        Meter {
            value: format!("{charge} de Carga"),
            end: format!("limite {limit}"),
            part: charge as f32 / limit as f32,
            tone: GOLD,
        },
        Meter {
            value: format!("{} de vida", hp.round()),
            end: speed,
            part: hp / 1000.,
            tone: 0x7ddc6a,
        },
    ]
}

/// As peças que dão caráter à máquina, das armas para o resto, com quantas há de cada.
pub fn crew(plan: &Plan) -> Vec<(Part, String)> {
    let mut parts: Vec<Part> = vec![];
    for (_, p) in &plan.0 {
        if !parts.contains(&p.part) && !matches!(p.part, Part::Furnace | Part::Block) {
            parts.push(p.part);
        }
    }
    parts.sort_by_key(|p| std::cmp::Reverse((p.melee() || p.shoots(), p.sheet().charge)));
    let name = |part: Part| match (plan.count(part), part.sheet().name) {
        (1, name) => name.to_owned(),
        (n, name) => format!("{n}× {name}"),
    };
    parts.into_iter().map(|p| (p, name(p))).collect()
}

/// Quando ainda não há nada além da Fornalha.
pub const BARE: &str = "Só a Fornalha por enquanto. Escolha uma peça na esquerda.";

pub fn sums(ui: &mut Ui, studio: &Studio, parent: Entity, g: &Game, slot: usize) {
    let plan = &g.kit.plans[slot];
    for (m, y) in meters(g, slot).iter().zip([238., 262.]) {
        gauge(ui, parent, y, m);
    }
    let parts = crew(plan);
    for (i, (part, name)) in parts.iter().take(6).enumerate() {
        let (x, y) = (14. + (i % 2) as f32 * 188., 293. + (i / 2) as f32 * 42.);
        let pic = Pic::Shot(Shot::Part(*part));
        studio.pic(ui, parent, rect(x, y, 36., 36.), pic);
        ui.label(parent, x + 42., y, name, 14.5, CREAM);
        ui.label(parent, x + 42., y + 18., trait_of(*part), 12.5, MUTED);
    }
    if parts.is_empty() {
        prose(ui, parent, (14., 296., 360.), BARE, 13.5, MUTED);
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

/// Quanto uma peça custa, aguenta e quantas sobram.
pub fn facts(g: &Game, part: Part) -> Vec<(&'static str, String)> {
    let sheet = part.sheet();
    let left = g.kit.left(Good::Part(part));
    let mut all = vec![
        ("s_carga", format!("{} de Carga", sheet.charge)),
        ("s_vida", format!("{} de vida", sheet.hp.round())),
    ];
    if part != Part::Furnace {
        all.push(("i_mochila", format!("{left} sobrando")));
    }
    all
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
    for (i, (file, text)) in facts(g, part).into_iter().enumerate() {
        let y = 52. + i as f32 * 27.;
        studio.pic(ui, parent, rect(146., y, 23., 23.), Pic::File(file));
        ui.label(parent, 176., y + 1., text, 14.5, CREAM);
    }
    prose(ui, parent, (16., 146., 358.), sheet.about, 14., MUTED);
}
