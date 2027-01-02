//! As dicas: a fileira da primeira vez, a de chamar máquina e a tecla em cima da
//! máquina. A dois, cada um tem as suas, com o próprio rosto.
use super::{
    super::{folk::crown, yard::notice_board},
    *,
};
use crate::game::rules::Machine;

/// Um comando na fileira: o desenho do que se faz, as teclas e, quando elas sozinhas
/// não dizem nada, uma palavra.
#[derive(PartialEq)]
struct Act {
    pic: Option<Pic>,
    keys: Vec<Key>,
    word: Option<&'static str>,
}

fn say(word: &'static str) -> Act {
    Act {
        pic: None,
        keys: vec![],
        word: Some(word),
    }
}

pub struct Tip {
    acts: Vec<Act>,
    root: Entity,
    born: f32,
}

/// A fileira que ensina a segurar, mirar e soltar.
pub struct Lesson {
    slot: usize,
    key: Key,
    root: Entity,
    cap: Entity,
    aim: Entity,
    car: Entity,
}

pub struct Prompt {
    root: Entity,
    inside: Entity,
    sign: Option<(Key, Pic, bool)>,
}

/// O rosto num círculo da cor do herói, para dizer de quem é a dica.
fn face(ui: &mut Ui, studio: &Studio, parent: Entity, who: usize, size: f32) {
    let node = Node {
        width: px(size),
        height: px(size),
        flex_shrink: 0.,
        border: UiRect::all(px(2.5)),
        border_radius: BorderRadius::MAX,
        overflow: Overflow::clip(),
        ..default()
    };
    let e = studio.pic(ui, parent, node, Pic::File(FACES[who]));
    ui.cmd.entity(e).insert(BorderColor::all(color(TONES[who])));
}

/// Como se monta uma máquina com o dedo.
const DRAG: &str = "gesto.montar";

/// No toque não há tecla a mostrar: o botão pisca, e a frase diz o gesto.
fn gesture(g: &Game, hint: Hint, s: &Seat) -> Option<&'static str> {
    let any = |deed: fn(usize) -> Deed| (0..4).any(|i| !usable(g, deed(i), s).is_empty());
    let can = |deed| !usable(g, deed, s).is_empty();
    let (on, text): (bool, &str) = match hint {
        Hint::Walk => (can(Deed::Walk), "gesto.andar"),
        Hint::Melee => (can(Deed::Hammer), "gesto.martelo"),
        Hint::Guard => (can(Deed::Guard), "gesto.escudo"),
        Hint::Ask | Hint::Cast if any(Deed::Cast) => (true, "gesto.lancar"),
        Hint::Ask | Hint::Cast => (any(Deed::Ask), "gesto.pedir"),
        Hint::Bench => (can(Deed::Bench), "gesto.oficina"),
        Hint::Book => (can(Deed::Bench), "gesto.grimorio"),
        Hint::Drive => (s.rides && can(Deed::Walk), "gesto.dirigir"),
        Hint::Flee => (can(Deed::Sway), "gesto.desviar"),
    };
    on.then(|| t!(text))
}

/// O que uma dica mostra a quem está neste lugar. O que não é dele sai.
fn acts(g: &Game, hint: Hint, s: &Seat) -> Vec<Act> {
    if s.gear.touch() {
        return gesture(g, hint, s).map(say).into_iter().collect();
    }
    let icon = |i| Some(Pic::Icon(i));
    let file = |f| Some(Pic::File(f));
    // A primeira magia que tem botão: no controle, só a escolhida.
    let first = |deed: fn(usize) -> Deed| {
        let mut all = (0..4).map(deed);
        all.find(|d| !usable(g, *d, s).is_empty())
            .unwrap_or(deed(0))
    };
    let aim = [
        (icon(Icon::Aim), first(Deed::Ask)),
        (icon(Icon::Aim), first(Deed::Cast)),
    ];
    let list = match hint {
        Hint::Walk => vec![(None, Deed::Walk), (file("i_trocar"), Deed::Swap)],
        Hint::Melee => vec![
            (icon(Icon::Hammer), Deed::Hammer),
            (icon(Icon::Shield), Deed::Guard),
            (file("i_esquiva"), Deed::Dodge),
        ],
        // Quem troca de herói no meio da dica passa a ver a do outro.
        Hint::Ask | Hint::Cast => [&[(None, Deed::Pick)], &aim[..]].concat(),
        Hint::Bench => vec![(file("i_oficina"), Deed::Bench)],
        Hint::Book => vec![(icon(Icon::Book), Deed::Bench)],
        Hint::Guard => vec![(icon(Icon::Shield), Deed::Guard)],
        Hint::Drive if !s.rides => vec![],
        Hint::Drive => [
            &[(None, Deed::Walk)],
            &aim[..],
            &[(file("i_sair"), Deed::Mount)],
        ]
        .concat(),
        Hint::Flee => [&[(None, Deed::Sway)], &aim[..]].concat(),
    };
    // WASD todo mundo conhece. O nome de uma alavanca não diz para que ela serve.
    let word = |d| match d {
        _ if !s.gear.pad() => None,
        Deed::Walk if s.rides => Some(t!("dica.dirigir")),
        Deed::Walk => Some(t!("dica.andar")),
        Deed::Sway => Some(t!("dica.desviar")),
        Deed::Pick => Some(t!("dica.escolher")),
        _ => None,
    };
    let all = list.into_iter().map(|(pic, d)| Act {
        pic,
        keys: usable(g, d, s),
        word: word(d),
    });
    let all: Vec<Act> = all.filter(|a| !a.keys.is_empty()).collect();
    // Com conversa no ar o pedido espera, e a dica dele também.
    if all.iter().any(|a| taken(g, &a.keys, s)) {
        return vec![];
    }
    all
}

pub fn draw(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now) {
    let g = now.g;
    // Ninguém abre a Oficina no meio do soco.
    let boss = g.world.boiler.as_ref().is_some_and(|b| !b.over);
    let busy = g.scene || boss || g.world.fighting();
    let calm = |h: &Hint| !busy || !matches!(h, Hint::Bench | Hint::Book);
    for who in [RUDEUS, MINE] {
        let hint = g.hint_of(who).filter(calm);
        let touch = now.seats[who].gear.touch();
        let taught = g.teach_summon && who == g.lead();
        let want = if taught && touch {
            let waits = g.ghost.is_none() && !g.scene;
            waits.then(|| say(t!(DRAG))).into_iter().collect()
        } else {
            hint.map_or(vec![], |h| acts(g, h, &now.seats[who]))
        };
        if hud.tips[who].as_ref().map_or(&vec![], |t| &t.acts) != &want {
            if let Some(old) = hud.tips[who].take() {
                ui.cmd.entity(old.root).despawn();
            }
            if !want.is_empty() {
                let root = strip(ui, now, hud.root, who);
                for a in &want {
                    act(ui, now.studio, root, a);
                }
                hud.tips[who] = Some(Tip {
                    acts: want,
                    root,
                    born: hud.clock,
                });
            }
        }
        if let Some(t) = &hud.tips[who] {
            let k = ((hud.clock - t.born) / 0.3).clamp(0., 1.);
            let up = if g.scene || hud.bars_in > 0.5 {
                -90.
            } else {
                0.
            };
            b.place(
                t.root,
                Vec2::new(0., (1. - k) * 14. + up),
                0.85 + 0.15 * k,
                0.,
            );
            b.show(t.root, !now.see[who] && (touch || !taught));
        }
    }
    lesson(hud, ui, b, now);
}

/// Segurar, mirar e soltar.
fn lesson(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now) {
    let (g, who) = (now.g, now.g.lead());
    let s = &now.seats[who];
    let on = g.teach_summon && g.ghost.is_none() && !g.scene && !s.gear.touch();
    let want = (0..4).filter(|_| on).find_map(|i| {
        let keys = usable(g, Deed::Summon(i), s);
        let key = *keys.first()?;
        (!taken(g, &keys, s)).then_some((i, key))
    });
    if hud.lesson.as_ref().map(|l| (l.slot, l.key)) != want {
        if let Some(old) = hud.lesson.take() {
            ui.cmd.entity(old.root).despawn();
        }
        if let Some((slot, key)) = want {
            let root = strip(ui, now, hud.root, who);
            let cap = cap(ui, root, key, 34.);
            let node = Node {
                width: px(64),
                height: px(64),
                ..default()
            };
            let hold = ui.cmd.spawn((ChildOf(root), node, Pickable::IGNORE)).id();
            let node = rect(10., 10., 44., 44.);
            let aim = now.studio.pic(ui, hold, node, Pic::Icon(Icon::Aim));
            let node = rect(0., 0., 64., 64.);
            let car = now.studio.pic(ui, hold, node, Pic::Shot(Shot::Plan(slot)));
            hud.lesson = Some(Lesson {
                slot,
                key,
                root,
                cap,
                aim,
                car,
            });
        }
    }
    let Some(l) = &hud.lesson else { return };
    let t = (hud.clock / 2.4).fract();
    let held = (0.14..0.56).contains(&t);
    b.place(l.cap, Vec2::new(0., if held { 3. } else { 0. }), 1., 0.);
    // Tecla muda de cor. Botão de controle acende.
    if !matches!(l.key, Key::Pad(..)) {
        b.fill(l.cap, color(if held { 0xa8ffcf } else { CREAM }));
    }
    let lit = Color::srgb(1.7, 1.6, 1.3);
    b.tint(l.cap, if held { lit } else { Color::WHITE });
    b.show(l.aim, held);
    b.show(l.car, (0.56..0.98).contains(&t));
    let pop = ((t - 0.56) / 0.08).clamp(0., 1.);
    b.place(l.car, Vec2::ZERO, 0.6 + 0.4 * pop, 0.);
    b.show(l.root, !now.see[who]);
}

/// Fileira de dicas: no meio e acima da conversa ou, a dois, junto do kit de quem lê.
fn strip(ui: &mut Ui, now: &Now, root: Entity, who: usize) -> Entity {
    // Quem toca tem os botões dos dois lados, e lê no meio.
    let coop = now.g.coop && !now.seats[who].gear.touch();
    let above = coop && now.touch();
    let right = coop && !above && who == MINE;
    let e = ui
        .cmd
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                top: if above {
                    px(300. * now.places.k)
                } else {
                    auto()
                },
                bottom: match (above, coop) {
                    (true, _) => auto(),
                    (_, true) => px(152),
                    _ => px(124),
                },
                left: if right { auto() } else { px(0) },
                right: if right { px(0) } else { auto() },
                width: if coop { px(426) } else { percent(100) },
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(if coop { 18. } else { 24. }),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if coop {
        face(ui, now.studio, e, who, 46.);
    }
    e
}

fn act(ui: &mut Ui, studio: &Studio, parent: Entity, a: &Act) {
    let e = row(ui, parent, 7.);
    if a.pic.is_none() && a.keys.is_empty() {
        // Só a frase, por cima do mapa: pede fundo para ler.
        ui.cmd.entity(e).insert((
            Node {
                padding: UiRect::axes(px(18), px(9)),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            BackgroundColor(color(0x0b1424).with_alpha(0.78)),
        ));
    }
    if let Some(pic) = a.pic {
        let node = Node {
            width: px(44),
            height: px(44),
            ..default()
        };
        studio.pic(ui, e, node, pic);
    }
    // O WASD vai em cruz.
    if let [top, low @ ..] = &a.keys[..]
        && low.len() == 3
    {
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
        cap(ui, grid, *top, 26.);
        let line = row(ui, grid, 4.);
        for k in low {
            cap(ui, line, *k, 26.);
        }
        return;
    }
    for k in &a.keys {
        cap(ui, e, *k, 30.);
    }
    if let Some(text) = a.word {
        let size = if a.keys.is_empty() { 20. } else { 17. };
        word(ui, e, text, size, CREAM, false);
    }
}

pub fn prompt(ui: &mut Ui, root: Entity) -> Prompt {
    let root = loose(ui, root, 0., 0.);
    // Um ponto não tem meio: é esta faixa em volta dele que centra o conteúdo.
    let node = Node {
        justify_content: JustifyContent::Center,
        ..rect(-100., 0., 200., 40.)
    };
    let hold = ui.cmd.spawn((ChildOf(root), node, Pickable::IGNORE)).id();
    let inside = row(ui, hold, 6.);
    Prompt {
        root,
        inside,
        sign: None,
    }
}

/// A tecla de subir, em cima da máquina ao alcance, e a de descer, na que vai explodir. A
/// mesma tecla puxa conversa com quem está perto.
pub fn boarding(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now, sight: &Sight) {
    let (g, w) = (now.g, &now.g.world);
    let quiet = g.scene || w.fleeing;
    // Em que está a tecla: a máquina ou a pessoa, o lugar na tela e o desenho.
    let find = |who: usize| {
        let me = &w.heroes[who];
        if quiet || !g.coop && who != g.who {
            return None;
        }
        let over = |m: &Machine, up: f32| m.pos() * SCALE + Vec3::Y * up;
        if let Some(id) = me.ride {
            let m = w.machine(id).filter(|m| m.panic > 0.)?;
            return Some((m.id, over(m, 4.), "i_sair"));
        }
        // Com o fantasma na mão o mesmo botão gira a peça.
        if !me.able() || g.ghost.is_some() && who == g.lead() {
            return None;
        }
        if let Some(k) = g.listener(who) {
            let at = crown(&g.folk[k]) + Vec3::Y * 0.4;
            return Some((u32::MAX - 1 - k as u32, at, "i_fala"));
        }
        if g.reads(who) {
            return Some((u32::MAX, notice_board(g), "i_quadro"));
        }
        let m = w.machine(g.car_beside(who)?)?;
        let fits = m.panic <= 0. && m.seat(who).is_some();
        fits.then_some((m.id, over(m, 2.7), "i_volante"))
    };
    let all = [RUDEUS, MINE].map(find);
    let same = matches!(all, [Some(a), Some(b)] if a.0 == b.0);
    let clock = hud.clock;
    for (who, q) in hud.prompts.iter_mut().enumerate() {
        let found = all[who].and_then(|(_, place, file)| {
            let keys = usable(g, Deed::Mount, &now.seats[who]);
            Some((place, *keys.first()?, Pic::File(file)))
        });
        b.show(q.root, found.is_some());
        let Some((place, key, pic)) = found else {
            continue;
        };
        let sign = (key, pic, g.coop);
        if q.sign != Some(sign) {
            q.sign = Some(sign);
            ui.cmd.entity(q.inside).despawn_related::<Children>();
            if g.coop {
                face(ui, now.studio, q.inside, who, 32.);
            }
            cap(ui, q.inside, key, 28.);
            let node = Node {
                width: px(34),
                height: px(34),
                ..default()
            };
            now.studio.pic(ui, q.inside, node, pic);
        }
        // Os dois na mesma máquina ficam lado a lado.
        let side = if same { [-64., 64.][who] } else { 0. };
        let bob = (clock * 3.5).sin() * 2.;
        let at = sight.at(place);
        let touch = matches!(key, Key::Spot(_));
        // O aviso é o próprio botão, e tem de caber na ponta do dedo.
        let size = if touch { 1.7 * now.places.k } else { 1. };
        b.place(q.root, at + Vec2::new(side, bob - 14.), size, 0.);
        if touch {
            hud.board_at = Some(Rect::from_center_size(
                at + Vec2::new(side, 6.),
                Vec2::new(150., 90.),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::prologue::{
        kit::{Kit, Level},
        rooms,
        view::hands::Gear,
    };

    fn game(coop: bool) -> Game {
        let mut g = Game::new(Kit::arriving(rooms::GARAGE, Level::Normal), coop);
        g.hush();
        g
    }
    fn seat(g: &Game, who: usize, gear: Gear) -> Seat {
        Seat {
            gear,
            ..Seat::of(g, &Hands::default(), who)
        }
    }
    /// As teclas da dica, uma lista por comando.
    fn shown(g: &Game, hint: Hint, who: usize, gear: Gear) -> Vec<Vec<Key>> {
        let all = acts(g, hint, &seat(g, who, gear));
        all.into_iter().map(|a| a.keys).collect()
    }

    #[test]
    fn in_the_chase_each_one_learns_the_own_part() {
        let mut g = game(true);
        g.world.fleeing = true;
        for h in &mut g.world.heroes {
            h.ride = Some(1);
        }
        let him = shown(&g, Hint::Flee, RUDEUS, Gear::Xbox);
        assert_eq!(him, [knob(Knob::LeftStick, Gear::Xbox)]);
        let her = shown(&g, Hint::Flee, MINE, Gear::Sony);
        assert_eq!(her, [knob(Knob::Rt, Gear::Sony)]);
        // Sozinho, um jogador só aprende as duas.
        g.coop = false;
        for who in [RUDEUS, MINE] {
            let all = shown(&g, Hint::Flee, who, Gear::Xbox);
            let want = [Knob::LeftStick, Knob::Rt].map(|b| knob(b, Gear::Xbox));
            assert_eq!(all, want);
        }
    }

    #[test]
    fn asking_teaches_to_choose_and_waits_for_the_talk() {
        let mut g = game(false);
        let [pick, down] = [Knob::Side, Knob::Down].map(|b| knob(b, Gear::Xbox));
        let ask = |g: &Game, gear| shown(g, Hint::Ask, RUDEUS, gear);
        assert_eq!(ask(&g, Gear::Xbox), [pick, down.clone()]);
        // A terceira magia no direcional continua no mesmo botão.
        g.pick[MINE] = 2;
        assert_eq!(ask(&g, Gear::Xbox).len(), 2);
        assert_eq!(ask(&g, Gear::Keys), [[Key::Cap("Z")]]);
        for c in &mut g.kit.circles[1..] {
            c.clear();
        }
        (g.spells, g.pick[MINE]) = (g.kit.spells(), 0);
        assert_eq!(ask(&g, Gear::Xbox), [down]);
        g.say("chegada");
        assert!(ask(&g, Gear::Xbox).is_empty());
        assert_eq!(ask(&g, Gear::Keys).len(), 1);
        // Quem passou para a Mine vê como se lança, com conversa ou sem.
        g.who = MINE;
        let cast = shown(&g, Hint::Ask, MINE, Gear::Xbox);
        assert_eq!(cast, [knob(Knob::Rt, Gear::Xbox)]);
    }

    #[test]
    fn with_a_finger_the_hint_is_a_phrase() {
        let mut g = game(false);
        let told = |g: &Game, hint, who| gesture(g, hint, &seat(g, who, Gear::Touch));
        assert!(told(&g, Hint::Ask, RUDEUS).unwrap().contains("à Mine"));
        assert!(told(&g, Hint::Guard, MINE).is_none(), "ela não tem escudo");
        assert!(told(&g, Hint::Drive, RUDEUS).is_none(), "ele está a pé");
        g.who = MINE;
        assert!(told(&g, Hint::Ask, MINE).unwrap().contains("para lançar"));
        g.world.fleeing = true;
        g.world.heroes.iter_mut().for_each(|h| h.ride = Some(1));
        assert!(told(&g, Hint::Flee, MINE).is_some());
        // A dois, quem dirige é o Rudeus.
        g.coop = true;
        assert!(told(&g, Hint::Flee, MINE).is_none());
    }

    #[test]
    fn a_hint_of_the_other_shows_nothing() {
        let g = game(false);
        for gear in [Gear::Keys, Gear::Nintendo] {
            assert!(shown(&g, Hint::Guard, MINE, gear).is_empty());
            assert_eq!(shown(&g, Hint::Melee, MINE, gear).len(), 1);
            // A pé, a dica de dirigir não vale.
            assert!(shown(&g, Hint::Drive, RUDEUS, gear).is_empty());
        }
    }
}
