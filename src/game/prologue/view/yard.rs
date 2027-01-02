//! O pátio de treino na tela: o quadro de desafios, a lista de treinos do sargento e as
//! folhas dos alçapões.
use super::{
    Stage,
    menus::{self, Act, tips},
    pics::{self, Studio},
    widgets::{sheet, word},
};
use crate::game::{
    lang::{Spoken, t},
    prologue::{
        city::{
            TOWN,
            yard::{DRILLS, Leaf, Order},
        },
        game::Game,
        kit::{Good, Perk},
        rooms::Map,
    },
    rules::{Feat, Kind, land::SCALE},
    ui::{CREAM, Focus, GOLD, LINE, MINT, MUTED, NAVY, Nav, Ui, rect, stopwatch},
    visuals::{
        Look,
        art::{IRON, Painter, Shape::*, roll, v},
        surfaces::*,
    },
};
use bevy::{picking::events::PointerClick, prelude::*};

/// Quantos desafios cabem numa fileira do quadro.
const ACROSS: usize = 6;

#[derive(Resource, Default)]
pub struct Panel {
    root: Option<Entity>,
    /// A parte da direita, que muda com o item em foco.
    side: Option<Entity>,
    leaf: Option<Leaf>,
    /// O item em foco de cada folha: quem volta acha o lugar em que estava.
    at: [usize; 2],
    shown: Option<usize>,
    /// Uma aba tocada.
    turn: Option<Leaf>,
    /// O mundo volta no quadro seguinte, para o botão que fechou não virar golpe.
    thaw: bool,
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Panel>()
        .init_resource::<Lids>()
        .add_systems(
            Update,
            screen
                .after(menus::pause)
                .before(super::desk::listen)
                .run_if(resource_exists::<Stage>),
        )
        .add_systems(OnExit(crate::game::GameState::Prologue), shut);
}

fn shut(mut commands: Commands, mut panel: ResMut<Panel>, mut lids: ResMut<Lids>) {
    if let Some(e) = panel.root {
        commands.entity(e).try_despawn();
    }
    *panel = default();
    *lids = default();
}

/// Abre, muda de folha e fecha a tela do pátio. O jogo para enquanto ela está aberta.
#[allow(clippy::too_many_arguments)]
fn screen(
    mut ui: Ui,
    nav: Res<Nav>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    studio: Res<Studio>,
    spoken: Res<Spoken>,
    mut focus: ResMut<Focus>,
    mut panel: ResMut<Panel>,
    mut stage: ResMut<Stage>,
) {
    if std::mem::take(&mut panel.thaw) {
        stage.halted = false;
    }
    let Some(leaf) = stage.game().yard.open else {
        return;
    };
    if panel.root.is_none() {
        if stage.halted || stage.game().curtain.is_some() {
            stage.game().yard.open = None;
            return;
        }
        stage.halted = true;
        draw(&mut ui, &mut focus, &mut panel, &stage.game(), leaf);
    } else if spoken.is_changed() {
        draw(&mut ui, &mut focus, &mut panel, &stage.game(), leaf);
    }
    if !focus.active(1) {
        return;
    }
    let side = |b| pads.iter().any(|p| p.just_pressed(b));
    let page = keys.just_pressed(KeyCode::Tab)
        || side(GamepadButton::LeftTrigger)
        || side(GamepadButton::RightTrigger);
    let other = match leaf {
        Leaf::Feats => Leaf::Drills,
        Leaf::Drills => Leaf::Feats,
    };
    let to = panel.turn.take().or(page.then_some(other));
    if let Some(to) = to.filter(|to| *to != leaf) {
        stage.game().yard.open = Some(to);
        draw(&mut ui, &mut focus, &mut panel, &stage.game(), to);
        return;
    }
    let at = focus.at(1);
    panel.at[usize::from(leaf == Leaf::Drills)] = at;
    if panel.shown != Some(at) {
        panel.shown = Some(at);
        if let Some(e) = panel.side {
            ui.cmd.entity(e).despawn_related::<Children>();
            let g = stage.game();
            match leaf {
                Leaf::Feats => feat(&mut ui, &studio, e, &g, Feat::ALL[at]),
                Leaf::Drills => drill(&mut ui, e, &g, at),
            }
        }
    }
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    let order = match leaf {
        Leaf::Drills if press => {
            let on = stage.game().yard.now.is_some();
            Some(if on { Order::Stop } else { Order::Start(at) })
        }
        _ => None,
    };
    if order.is_none() && !nav.back {
        return;
    }
    let mut g = stage.game();
    g.yard.open = None;
    if order.is_some() {
        g.yard.order = order;
    }
    drop(g);
    focus.close(1);
    if let Some(e) = panel.root.take() {
        ui.cmd.entity(e).despawn();
    }
    (panel.side, panel.leaf, panel.shown) = (None, None, None);
    panel.thaw = true;
}

/// Escreve a folha inteira.
fn draw(ui: &mut Ui, focus: &mut Focus, panel: &mut Panel, g: &Game, leaf: Leaf) {
    if let Some(old) = panel.root.take() {
        ui.cmd.entity(old).despawn();
    }
    let (top, root) = sheet(ui, 14);
    ui.dusk(root, 0.93);
    let name = match leaf {
        Leaf::Feats => t!("patio.desafios"),
        Leaf::Drills => t!("patio.treinos"),
    };
    ui.heading(root, (64., 34.), t!("patio.selo"), name);
    tabs(ui, root, leaf);
    let drills = leaf == Leaf::Drills;
    let at = panel.at[usize::from(drills)];
    if drills {
        // No meio de um treino só resta parar.
        let count = if g.yard.now.is_some() {
            1
        } else {
            DRILLS.len()
        };
        focus.open(1, count, at);
        list(ui, root, g);
    } else {
        focus.grid(1, Feat::ALL.len(), at, ACROSS);
        board(ui, root, g);
    }
    let side = rect(930., 132., 290., 486.);
    let side = if drills {
        rect(640., 132., 580., 486.)
    } else {
        side
    };
    panel.side = Some(ui.slab(root, side, "placa"));
    let (go, back) = (t!("patio.comecar"), t!("rodape.voltar"));
    let stop = t!("patio.parar");
    let walk = if drills { Act::Choose } else { Act::Roam };
    let list = [
        (walk, t!("rodape.selecionar")),
        (Act::Ok, if g.yard.now.is_some() { stop } else { go }),
        (Act::Page, t!("rodape.aba")),
        (Act::Back, back),
    ];
    // No quadro não há o que confirmar.
    let list: Vec<_> = list
        .into_iter()
        .filter(|l| drills || l.0 != Act::Ok)
        .collect();
    tips(ui, root, rect(64., 664., 900., 26.), &list);
    (panel.root, panel.leaf, panel.shown) = (Some(top), Some(leaf), None);
}

fn tabs(ui: &mut Ui, root: Entity, leaf: Leaf) {
    for (i, (to, name)) in [
        (Leaf::Feats, "patio.desafios"),
        (Leaf::Drills, "patio.treinos"),
    ]
    .into_iter()
    .enumerate()
    {
        let on = to == leaf;
        let node = Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..rect(904. + i as f32 * 162., 54., 154., 46.)
        };
        let e = ui.plate(root, node, NAVY, if on { GOLD } else { LINE });
        ui.cmd
            .entity(e)
            .observe(move |mut e: On<PointerClick>, mut panel: ResMut<Panel>| {
                e.propagate(false);
                panel.turn = Some(to);
            });
        word(ui, e, t!(name), 18., if on { CREAM } else { MUTED }, false);
    }
}

/// Um papel do quadro, do tamanho do nó.
fn paper(ui: &mut Ui, parent: Entity, node: Node, id: &str, tint: f32) -> Entity {
    let image = ImageNode {
        color: Color::srgb(tint, tint, tint),
        ..ImageNode::new(ui.assets.load(format!("ui/quadro/{id}.png")))
    };
    ui.cmd
        .spawn((ChildOf(parent), node, image, Pickable::IGNORE))
        .id()
}

fn icon(ui: &mut Ui, parent: Entity, node: Node, name: &str) {
    let image = ImageNode::new(ui.assets.load(format!("ui/hud/{name}.png")));
    ui.cmd
        .spawn((ChildOf(parent), node, image, Pickable::IGNORE));
}

// ---------- desafios ----------
fn board(ui: &mut Ui, root: Entity, g: &Game) {
    const W: f32 = 132.;
    const H: f32 = 99.;
    for (i, f) in Feat::ALL.into_iter().enumerate() {
        let (x, y) = (
            64. + (i % ACROSS) as f32 * (W + 10.),
            132. + (i / ACROSS) as f32 * 142.,
        );
        let done = g.kit.feats.contains(&f);
        let shut = !done && !f.lacks(&g.kit).is_empty();
        let card = ui.item(root, rect(x, y, W, 132.), 1, i);
        let tint = if shut { 0.36 } else { 1. };
        paper(ui, card, rect(4., 4., W - 11., H - 8.), f.id(), tint);
        if done {
            icon(ui, card, rect(W - 50., H - 47., 44., 44.), "i_selo");
        } else if shut {
            icon(
                ui,
                card,
                rect(W / 2. - 23., H / 2. - 26., 44., 44.),
                "i_cadeado",
            );
        }
        let node = Node {
            justify_content: JustifyContent::Center,
            ..rect(0., H + 3., W - 3., 20.)
        };
        let line = ui.cmd.spawn((ChildOf(card), node, Pickable::IGNORE)).id();
        let c = if shut { MUTED } else { CREAM };
        word(ui, line, f.name(), 13., c, false);
    }
    // Quantos já foram, numa barra.
    let (n, total) = (g.kit.feats.len(), Feat::ALL.len());
    let text = t!("patio.conta", n = n, total = total);
    ui.label(root, 64., 576., text, 17., CREAM);
    let bar = ui.bar(root, rect(64., 604., 842., 8.), GOLD);
    ui.cmd.entity(bar).insert(Node {
        width: percent(n as f32 / total as f32 * 100.),
        height: percent(100),
        ..default()
    });
}

/// O desafio em foco, à direita.
fn feat(ui: &mut Ui, studio: &Studio, side: Entity, g: &Game, f: Feat) {
    let lacks = f.lacks(&g.kit);
    let done = g.kit.feats.contains(&f);
    let shut = !done && !lacks.is_empty();
    let tint = if shut { 0.5 } else { 1. };
    paper(ui, side, rect(18., 18., 254., 190.), f.id(), tint);
    ui.label(side, 20., 218., f.name(), 25., CREAM);
    ui.block(side, (20., 254., 252.), f.about(), 16., MUTED);
    ui.label(side, 20., 326., t!("patio.premio"), 13.5, MINT);
    studio.pic(ui, side, rect(18., 346., 62., 62.), pics::good(f.prize()));
    let name = f.prize().name();
    if let Good::Perk(p) = f.prize() {
        ui.label(side, 90., 352., name, 18., CREAM);
        ui.block(side, (90., 377., 186.), perk(p), 13.5, MUTED);
    } else {
        ui.label(side, 90., 365., name, 18., CREAM);
    }
    let (pic, text, c) = if done {
        ("i_selo", t!("patio.feito").to_owned(), 0x8fdc8a)
    } else if shut {
        let all: Vec<_> = lacks.iter().map(|n| n.name()).collect();
        let text = t!("patio.falta", o_que = all.join(", "));
        ("i_cadeado", text, GOLD)
    } else {
        return;
    };
    icon(ui, side, rect(20., 426., 36., 36.), pic);
    ui.block(side, (66., 434., 208.), text, 15.5, c);
}

/// Quanto vale um nível desta melhoria.
fn perk(p: Perk) -> &'static str {
    t!(match p {
        Perk::Life => "melhoria.vida.sobre",
        Perk::Mana => "melhoria.mana.sobre",
        Perk::Force => "melhoria.dano.sobre",
        Perk::Load => "melhoria.carga.sobre",
    })
}

// ---------- treinos ----------
fn crowd(g: &Game, n: usize) -> String {
    let each = |(kind, n): (Kind, usize)| match kind {
        Kind::Rat => t!("inimigo.ratos", n = n),
        Kind::Thrower => t!("inimigo.lancadores", n = n),
        _ => t!("inimigo.automatos", n = n),
    };
    let all: Vec<String> = DRILLS[n].crowd(g).into_iter().map(each).collect();
    all.join(" · ")
}

fn record(g: &Game, n: usize) -> Option<String> {
    let t = g.kit.records.get(DRILLS[n].id)?;
    Some(stopwatch(t.ceil() as u32))
}

fn list(ui: &mut Ui, root: Entity, g: &Game) {
    if let Some(b) = g.yard.now {
        let card = ui.card(root, rect(64., 132., 540., 84.), 1, 0);
        ui.label(card, 30., 15., t!("patio.parar"), 23., CREAM);
        ui.label(card, 30., 48., DRILLS[b.drill].name(), 15.5, MUTED);
        return;
    }
    for (i, d) in DRILLS.iter().enumerate() {
        let card = ui.card(root, rect(64., 132. + i as f32 * 98., 540., 86.), 1, i);
        ui.label(card, 30., 15., d.name(), 23., CREAM);
        ui.label(card, 30., 49., crowd(g, i), 15.5, MUTED);
        if let Some(time) = record(g, i) {
            let node = Node {
                justify_content: JustifyContent::FlexEnd,
                ..rect(330., 20., 180., 24.)
            };
            let line = ui.cmd.spawn((ChildOf(card), node, Pickable::IGNORE)).id();
            word(ui, line, &time, 17., GOLD, false);
        }
    }
}

fn drill(ui: &mut Ui, side: Entity, g: &Game, at: usize) {
    paper(ui, side, rect(70., 20., 440., 330.), "treino", 1.);
    let n = g.yard.now.map_or(at, |b| b.drill);
    ui.label(side, 30., 364., DRILLS[n].name(), 25., CREAM);
    let waves = DRILLS[n].waves.len();
    let waves = if waves == 1 {
        t!("patio.leva_so").into()
    } else {
        t!("patio.levas", n = waves)
    };
    let best = match record(g, n) {
        Some(time) => format!("{waves} · {}", t!("patio.melhor", tempo = time)),
        None => waves,
    };
    ui.label(side, 30., 399., best, 16., GOLD);
    ui.block(side, (30., 428., 520.), t!("patio.sobre"), 15.5, MUTED);
}

// ---------- alçapões ----------
/// As duas folhas de cada alçapão. Elas abrem quando alguém vai sair dali.
#[derive(Resource, Default)]
pub struct Lids {
    serial: u32,
    all: Vec<(Vec3, [Entity; 2], f32)>,
}

pub fn lids(
    time: Res<Time>,
    stage: Res<Stage>,
    mut lids: ResMut<Lids>,
    mut p: Painter,
    mut flaps: Query<(&mut Transform, &mut Look)>,
) {
    const HALF: f32 = 0.9;
    let g = stage.game();
    let on = g.map() == Map::City;
    if lids.serial != g.serial || !on {
        for (_, flaps, _) in lids.all.drain(..) {
            for e in flaps {
                p.commands.entity(e).try_despawn();
            }
        }
    }
    if !on {
        return;
    }
    if lids.serial != g.serial || lids.all.is_empty() {
        lids.serial = g.serial;
        for at in g.spots(TOWN, 'h') {
            let y = g.world.land.floor(*at, 99.);
            let at = Vec3::new(at.x, y, at.y) * SCALE;
            let flaps = [-1., 1.].map(|s| {
                let root = p.actor(stage.root, at + v(s * HALF, 0.1, 0.), Quat::IDENTITY);
                for k in 0..3 {
                    let c = [0x8a6a4c, 0x7c5e43, 0x94724f][k] | PLANK;
                    let x = -s * (HALF / 6. + k as f32 * HALF / 3.);
                    p.piece(
                        root,
                        Box,
                        c,
                        v(x, 0., 0.),
                        v(HALF / 3. - 0.02, 0.09, HALF * 2.),
                    );
                }
                for z in [-0.55, 0.55] {
                    let c = v(-s * HALF / 2., 0.055, z);
                    p.piece(root, Box, IRON, c, v(HALF - 0.04, 0.04, 0.14));
                }
                let ring = v(-s * (HALF - 0.16), 0.08, 0.);
                p.piece(root, Tube, IRON, ring, v(0.16, 0.05, 0.16));
                root.entity
            });
            lids.all.push((at, flaps, 0.));
        }
        p.flush();
    }
    let w = &g.world;
    let near = |at: Vec3, q: Vec2| (q * SCALE).distance(at.xz()) < 1.8;
    for (at, pair, open) in &mut lids.all {
        let busy = w.arrivals.iter().any(|a| near(*at, a.at))
            || w.foes
                .iter()
                .any(|f| f.born > 0. && f.kind != Kind::Barrel && near(*at, f.at));
        let goal = f32::from(busy);
        // Abrem num tranco e fecham devagar.
        let rate = if busy { 14. } else { 3.5 };
        *open += (goal - *open) * (1. - (-rate * time.delta_secs()).exp());
        let lit = p.lamps.sample(*at + Vec3::Y);
        for (e, s) in pair.iter().zip([-1., 1.]) {
            let Ok((mut t, mut look)) = flaps.get_mut(*e) else {
                continue;
            };
            let turn = roll(-s * *open * 1.95);
            if t.rotation != turn {
                t.rotation = turn;
            }
            look.set_if_neq(Look { lit, ..default() });
        }
    }
}

/// O quadro de desafios, para quem está na frente dele: onde fica a tecla de ler.
pub fn notice_board(g: &Game) -> Vec3 {
    let at = g.spots(TOWN, 'T')[0];
    let y = g.world.land.floor(at, 99.) * SCALE;
    Vec3::new(at.x * SCALE, y + 3.7, at.y * SCALE - 1.7)
}
