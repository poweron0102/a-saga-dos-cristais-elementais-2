//! O pátio de treino na HUD: a leva e o tempo de um treino, o placar do fim e o desafio que
//! acabou de ser cumprido.
use super::*;
use crate::game::{
    prologue::city::yard::{BOAST, DRILLS},
    rules::Feat,
    ui::{MINT, MUTED, stopwatch},
};

/// A placa de cima, com o nome, as levas e o relógio.
pub struct Board {
    root: Entity,
    name: Entity,
    wave: Entity,
    time: Entity,
}

/// O papel do desafio cumprido, que desce do alto.
pub struct Boast {
    root: Entity,
    feat: Feat,
    seal: Entity,
}

pub fn draw(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now) {
    board(hud, ui, b, now);
    boast(hud, ui, b, now);
}

fn board(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now) {
    let (g, y) = (now.g, &now.g.yard);
    let live = y.now;
    let on = (live.is_some() || y.score.is_some()) && !g.scene;
    if !on {
        if let Some(q) = &hud.bout {
            b.show(q.root, false);
        }
        return;
    }
    let root = hud.root;
    let q = hud.bout.get_or_insert_with(|| {
        let node = Node {
            height: px(44),
            padding: UiRect::axes(px(18), px(6)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: px(16),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(12)),
            ..centered(0., 380., 44.)
        };
        let root = ui.panel(root, node, 0x0b1424, 0.86);
        ui.cmd
            .entity(root)
            .insert((BorderColor::all(color(0x4a5a70)), Pickable::IGNORE));
        let name = word(ui, root, "", 18., CREAM, false);
        let wave = word(ui, root, "", 15., MUTED, false);
        let time = word(ui, root, "", 18., GOLD, false);
        Board {
            root,
            name,
            wave,
            time,
        }
    });
    b.show(q.root, true);
    // Embaixo da barra da sopa, se as duas coisas estiverem acontecendo.
    let top = if g.cargo().pots > 0 { 66. } else { 14. };
    b.node(q.root, |n| n.top = px(top));
    if let Some(bout) = live {
        let waves = DRILLS[bout.drill].waves.len();
        let at = g.fight.as_ref().map_or(0, |f| f.at) + 1;
        b.text(q.name, DRILLS[bout.drill].name());
        let text = if g.fight.is_none() {
            t!("patio.entre").into()
        } else if waves > 1 {
            t!("patio.leva", n = at, total = waves)
        } else {
            String::new()
        };
        b.text(q.wave, &text);
        b.text(q.time, &stopwatch(bout.t as u32));
        b.border(q.root, color(0x4a5a70));
        b.fill(q.root, color(0x0b1424).with_alpha(0.86));
    } else if let Some(s) = y.score {
        b.text(q.name, t!("patio.limpo"));
        b.text(q.wave, if s.best { t!("patio.recorde") } else { "" });
        b.text(q.time, &stopwatch(s.t.ceil() as u32));
        let k = (s.left / 0.5).min(1.);
        b.border(q.root, color(GOLD).with_alpha(k));
        b.fill(q.root, color(0x0b1424).with_alpha(0.86 * k));
    }
}

fn boast(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now) {
    let Some((feat, left)) = now.g.yard.boasts.first().copied() else {
        if let Some(old) = hud.boast.take() {
            ui.cmd.entity(old.root).despawn();
        }
        return;
    };
    if hud.boast.as_ref().is_none_or(|q| q.feat != feat) {
        if let Some(old) = hud.boast.take() {
            ui.cmd.entity(old.root).despawn();
        }
        hud.boast = Some(hang(ui, now.studio, hud.root, feat));
    }
    let Some(q) = &hud.boast else { return };
    b.show(q.root, !now.g.scene);
    let t = BOAST - left;
    let come = 1. - (1. - (t / 0.35).clamp(0., 1.)).powi(3);
    let gone = 1. - (left / 0.35).clamp(0., 1.);
    let y = -190. * (1. - come) - 190. * gone * gone;
    b.place(q.root, Vec2::new(0., y), 1., 0.);
    // O selo bate no papel depois que ele para.
    let hit = ((t - 0.45) / 0.16).clamp(0., 1.);
    b.show(q.seal, hit > 0. && !now.g.scene);
    b.place(q.seal, Vec2::ZERO, 2.2 - 1.2 * hit, -0.25 * hit);
}

fn hang(ui: &mut Ui, studio: &Studio, root: Entity, feat: Feat) -> Boast {
    let node = Node {
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(14)),
        ..centered(70., 470., 132.)
    };
    let root = ui.panel(root, node, 0x0b1424, 0.93);
    ui.cmd
        .entity(root)
        .insert((BorderColor::all(color(GOLD)), Pickable::IGNORE));
    let paper = ImageNode::new(ui.assets.load(format!("ui/quadro/{}.png", feat.id())));
    ui.cmd.spawn((
        ChildOf(root),
        rect(10., 10., 144., 108.),
        paper,
        Pickable::IGNORE,
    ));
    let seal = studio.pic(ui, root, rect(112., 74., 52., 52.), Pic::File("i_selo"));
    ui.label(root, 176., 12., t!("patio.cumprido"), 14., MINT);
    ui.label(root, 176., 32., feat.name(), 23., CREAM);
    studio.pic(
        ui,
        root,
        rect(172., 68., 50., 50.),
        pics::good(feat.prize()),
    );
    ui.label(root, 232., 82., feat.prize().name(), 17., GOLD);
    Boast { root, feat, seal }
}
