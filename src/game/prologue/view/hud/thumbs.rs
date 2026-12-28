//! Os botões redondos e o direcional da tela de toque. As magias e as máquinas são as
//! casas dos kits, em [`super::kits`]. Os lugares vêm de [`super::super::touch`].
use super::{super::touch::STICK, *};
use crate::game::rules::HEAL_WAIT;

/// O que se vê quando um botão está com a cor inteira.
const SOLID: f32 = 0.62;

struct Button {
    spot: Spot,
    root: Entity,
    disc: Entity,
    /// O aro do martelo, que é o mesmo do retrato.
    frame: Option<Entity>,
    pic: Entity,
    pie: Entity,
    secs: Entity,
    name: Entity,
    tone: u32,
}

pub struct Thumbs {
    all: Vec<Button>,
    stick: Entity,
    ring: Entity,
    knob: Entity,
    /// Uma seta para cada lado: cima, direita, baixo e esquerda.
    ways: [Entity; 4],
    /// O sinal no retrato do parceiro: tocar nele troca de herói.
    swap: Entity,
    /// O botão que se arrasta vira uma alavanca.
    pull: Entity,
    tip: Entity,
    out: f32,
}

/// O desenho de um botão, a cor e o nome na tabela de textos.
fn icon(spot: Spot) -> Option<(Pic, u32, &'static str)> {
    Some(match spot {
        Spot::Main => (Pic::Icon(Icon::Hammer), GOLD, "botao.martelo"),
        Spot::Shield => (Pic::Icon(Icon::Shield), 0x7fb6ff, "botao.escudo"),
        Spot::Dodge => (Pic::File("i_esquiva"), 0x78eddb, "botao.esquiva"),
        Spot::Heal => (Pic::Icon(Icon::Potion), 0x7ddc6a, "botao.cura"),
        Spot::Book => (Pic::Icon(Icon::Book), GOLD, "botao.mochila"),
        Spot::Pause => (Pic::Icon(Icon::Pause), CREAM, "botao.pausa"),
        Spot::Spin => (Pic::File("i_gira"), GOLD, "botao.girar"),
        Spot::Cancel => (Pic::File("i_cancela"), 0xff5a45, "botao.desistir"),
        _ => return None,
    })
}

/// Um quadrado dentro do botão, em parte do lado dele.
fn inner(part: f32) -> Node {
    let side = percent((1. - part) * 50.);
    Node {
        position_type: PositionType::Absolute,
        left: side,
        top: side,
        width: percent(part * 100.),
        height: percent(part * 100.),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::MAX,
        ..default()
    }
}

impl Thumbs {
    pub fn new(ui: &mut Ui, studio: &Studio, root: Entity) -> Self {
        let kinds = [
            Spot::Main,
            Spot::Shield,
            Spot::Dodge,
            Spot::Heal,
            Spot::Book,
            Spot::Pause,
            Spot::Spin,
            Spot::Cancel,
        ];
        let stick = loose(ui, root, 0., 0.);
        let disc = |ui: &mut Ui, parent: Entity, wide: f32| {
            let node = Node {
                border: UiRect::all(px(wide)),
                border_radius: BorderRadius::MAX,
                ..rect(0., 0., 0., 0.)
            };
            let e = ui.panel(parent, node, INK, 0.3);
            ui.cmd
                .entity(e)
                .insert((BorderColor::all(color(CREAM)), Pickable::IGNORE));
            e
        };
        let ring = disc(ui, stick, 3.);
        let ways = [(); 4].map(|()| {
            let e = studio.pic(ui, stick, rect(0., 0., 16., 20.), Pic::File("seta"));
            ui.cmd.entity(e).insert(UiTransform::default());
            e
        });
        let knob = disc(ui, stick, 3.);
        let all = kinds.map(|spot| button(ui, studio, root, spot)).into();
        let swap = disc(ui, root, 2.);
        studio.pic(ui, swap, inner(0.72), Pic::File("i_trocar"));
        let pull = disc(ui, root, 3.);
        let tip = disc(ui, root, 4.);
        for e in [pull, tip] {
            ui.cmd.entity(e).insert(Visibility::Hidden);
        }
        Self {
            all,
            stick,
            ring,
            knob,
            ways,
            swap,
            pull,
            tip,
            out: 0.,
        }
    }
}

fn button(ui: &mut Ui, studio: &Studio, parent: Entity, spot: Spot) -> Button {
    let (pic, tone, _) = icon(spot).expect("botão sem desenho");
    let root = loose(ui, parent, 0., 0.);
    let big = spot == Spot::Main;
    let mut node = inner(if big { 0.85 } else { 1. });
    node.border = UiRect::all(px(if big { 0. } else { 3. }));
    let disc = ui.panel(root, node, INK, SOLID);
    ui.cmd
        .entity(disc)
        .insert((BorderColor::all(color(tone)), Pickable::IGNORE));
    let frame = big.then(|| studio.pic(ui, root, inner(1.05), Pic::File("m_rudeus")));
    let mut node = inner(if big { 0.54 } else { 0.62 });
    node.border_radius = default();
    let pic = studio.pic(ui, root, node, pic);
    let pie = ui
        .cmd
        .spawn((
            ChildOf(root),
            inner(0.94),
            BackgroundGradient::default(),
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let secs = word(ui, pie, "", 26., CREAM, false);
    let line = Node {
        position_type: PositionType::Absolute,
        left: px(-60),
        right: px(-60),
        top: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    let name_line = ui.cmd.spawn((ChildOf(root), line, Pickable::IGNORE)).id();
    let label = word(ui, name_line, "", 19., CREAM, false);
    Button {
        spot,
        root,
        disc,
        frame,
        pic,
        pie,
        secs,
        name: label,
        tone,
    }
}

/// Um círculo com o meio ali.
fn round(at: Vec2, r: f32) -> impl FnOnce(&mut Node) {
    move |n| {
        (n.left, n.top) = (px(at.x - r), px(at.y - r));
        (n.width, n.height) = (px(r * 2.), px(r * 2.));
    }
}

/// O que a dica do momento pede para apertar.
fn taught(hint: Option<Hint>, spot: Spot) -> bool {
    match hint {
        Some(Hint::Melee) => matches!(spot, Spot::Main | Spot::Shield | Spot::Dodge),
        Some(Hint::Guard) => spot == Spot::Shield,
        Some(Hint::Bench | Hint::Book) => spot == Spot::Book,
        Some(Hint::Drive) => spot == Spot::Dodge,
        _ => false,
    }
}

pub fn draw(hud: &mut Hud, ui: &Ui, b: &mut Brush, now: &Now) {
    let (g, f, k) = (now.g, now.fingers, now.places.k);
    let clock = hud.clock;
    let calm = hud
        .kits
        .iter()
        .flatten()
        .map(|k| k.out())
        .fold(1., f32::min);
    let t = &mut hud.thumbs;
    t.out += (calm - t.out) * (1. - (-10. * now.dt).exp());
    let calm = 1. - 0.5 * t.out;
    let aiming = f.aiming();
    let ghost = g.ghost.is_some();
    let busy = aiming.is_some() || ghost;
    let live = |s: Spot| f.live.contains(&s);
    let who = now.seats.iter().position(|s| s.gear.touch());
    let who = who.map_or(RUDEUS, |i| if g.coop { i } else { g.who });
    let me = &g.world.heroes[who];
    let hint = g.hint_of(who).filter(|_| now.touch());
    for q in &t.all {
        let on = match q.spot {
            // Com a magia no botão grande, quem o desenha é a casa dela.
            Spot::Main => live(Spot::Main) && !now.seats[who].casts() && !now.seats[who].rides,
            Spot::Cancel => busy && !f.live.is_empty(),
            Spot::Book | Spot::Pause => live(q.spot) && !busy,
            s => live(s),
        };
        b.show(q.root, on);
        if !on {
            continue;
        }
        let (at, r) = now.places.at(q.spot);
        b.node(q.root, round(at, r));
        let held = f.held(q.spot);
        let over = q.spot == Spot::Cancel && f.gone_over();
        let mut name = icon(q.spot).map_or("", |i| i.2);
        if q.spot == Spot::Dodge {
            let mut file = "i_esquiva";
            if me.ride.is_some() {
                (file, name) = ("i_sair", "botao.descer");
            }
            b.image(q.pic, now.studio.image(&ui.assets, Pic::File(file)));
        }
        let mut alpha = match q.spot {
            Spot::Cancel | Spot::Spin => 1.,
            _ if busy => 0.32,
            Spot::Pause | Spot::Book => 0.85,
            _ => calm,
        };
        // Sem ninguém ferido a cura não serve.
        let other = &g.world.heroes[1 - who];
        let hurt = |h: &crate::game::rules::Hero| h.down > 0. || h.hp < h.max;
        if q.spot == Spot::Heal && !hurt(me) && !hurt(other) {
            alpha = alpha.min(0.45);
        }
        let beat = taught(hint, q.spot) && (clock * 5.).sin() > 0.;
        let tone = color(if beat || held { CREAM } else { q.tone });
        let fill = if held || over { 0.92 } else { SOLID };
        b.fill(q.disc, color(INK).with_alpha(fill * alpha));
        b.border(q.disc, tone.with_alpha(alpha));
        b.tint(q.pic, Color::WHITE.with_alpha(alpha));
        if let Some(e) = q.frame {
            b.tint(e, Color::WHITE.with_alpha(alpha));
        }
        let size = match () {
            () if over => 1.18,
            () if held => 0.93,
            () if beat => 1.07,
            () => 1.,
        };
        b.place(q.root, Vec2::ZERO, size, 0.);
        let wait = if q.spot == Spot::Heal {
            me.heal_wait
        } else {
            0.
        };
        b.show(q.pie, wait > 0.05);
        if wait > 0.05 {
            let ink = color(INK).with_alpha(0.8);
            b.pie(q.pie, &[(wait / HEAL_WAIT, ink), (1., Color::NONE)]);
            b.text(q.secs, &format!("{}", wait.ceil()));
        }
        let named = now.see[who] || q.spot == Spot::Spin;
        b.show(q.name, named);
        if named {
            b.text(q.name, t!(name));
        }
    }

    b.show(t.swap, live(Spot::Mate));
    if live(Spot::Mate) {
        let (at, r) = now.places.at(Spot::Mate);
        b.node(t.swap, round(at + Vec2::splat(r * 0.76), 19. * k));
        b.fill(t.swap, color(INK).with_alpha(0.92));
        let beat = matches!(hint, Some(Hint::Walk)) && (clock * 5.).sin() > 0.;
        b.place(t.swap, Vec2::ZERO, if beat { 1.25 } else { 1. }, 0.);
    }

    // ---------- direcional ----------
    b.show(t.stick, live(Spot::Stick));
    if live(Spot::Stick) {
        let (home, r) = now.places.at(Spot::Stick);
        let (at, v) = f.stick().unwrap_or((home, Vec2::ZERO));
        let used = f.held(Spot::Stick);
        let mut alpha = if used { 1. } else { 0.55 * calm };
        if matches!(hint, Some(Hint::Walk | Hint::Flee)) && !used {
            alpha = 0.75 + 0.25 * (clock * 4.).sin();
        }
        b.node(t.ring, round(at, r));
        b.fill(t.ring, color(INK).with_alpha(0.32 * alpha));
        b.border(t.ring, color(CREAM).with_alpha(0.5 * alpha));
        let knob = at + Vec2::new(v.x, -v.y) * r * 0.55;
        b.node(t.knob, round(knob, r * 0.44));
        b.fill(t.knob, color(CREAM).with_alpha(0.36 * alpha));
        b.border(t.knob, color(CREAM).with_alpha(0.95 * alpha));
        for (i, e) in t.ways.iter().enumerate() {
            // Na fuga o carro só vai para os lados.
            b.show(*e, i % 2 == 1 || !g.world.fleeing);
            let way = Vec2::from_angle((i as f32 - 1.) * PI / 2.);
            let p = at + way * r * 0.8 - Vec2::new(8., 10.);
            b.place(*e, p, STICK / 108. * k, way.to_angle());
            b.tint(*e, color(CREAM).with_alpha(0.7 * alpha));
        }
    }

    // ---------- botão arrastado ----------
    let car = (0..4).map(Spot::Machine).find_map(|s| f.on(s));
    let pulled = aiming
        .map(|a| a.0)
        .or(car.filter(|x| ghost && f.pull(x).is_some()));
    b.show(t.pull, pulled.is_some());
    b.show(t.tip, pulled.is_some());
    if let Some(x) = pulled {
        let (at, _) = now.places.at(x.spot);
        let tone = match x.spot {
            Spot::Machine(_) => GOLD,
            Spot::Main if who == RUDEUS && !now.seats[who].casts() => GOLD,
            Spot::Main => spell_tone(g, 0),
            Spot::Spell(i) => spell_tone(g, i),
            _ => CREAM,
        };
        let c = color(if f.dropped(x) { 0xff5a45 } else { tone });
        b.node(t.pull, round(at, 124. * k));
        b.fill(t.pull, c.with_alpha(0.1));
        b.border(t.pull, c.with_alpha(0.9));
        b.node(t.tip, round(x.at, 44. * k));
        b.fill(t.tip, Color::WHITE.with_alpha(0.36));
        b.border(t.tip, Color::WHITE.with_alpha(0.95));
    }
}

fn spell_tone(g: &Game, i: usize) -> u32 {
    g.spells[i].first().map_or(PINK, |n| n.effect.color())
}
