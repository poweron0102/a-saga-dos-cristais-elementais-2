//! Segurar Q ou ↑: a lista de comandos. Cada um vê a sua, do lado do próprio kit, e só
//! com o que dá para fazer ali onde está.
use super::*;

pub type Line = (Vec<Key>, String);

/// Tudo o que se pode fazer, na ordem da lista, com o nome na tabela de textos. O que
/// não serve agora sai em `lines`.
fn deeds(g: &Game, s: &Seat) -> Vec<(Vec<Deed>, &'static str)> {
    let rudeus = s.who == RUDEUS;
    let all = |deed: fn(usize) -> Deed| (0..4).map(deed).collect::<Vec<_>>();
    // Um jogador só com os dois no carro: ele dirige e ela lança.
    let hers = !rudeus && !s.crew;
    let pick = |on: bool, yes: &'static str, no: &'static str| if on { yes } else { no };
    vec![
        (
            vec![Deed::Walk],
            pick(s.rides, "comando.dirigir", "comando.andar"),
        ),
        (vec![Deed::Sway], "comando.desviar"),
        (vec![Deed::Aim], "comando.mirar"),
        (vec![Deed::Hammer], "comando.martelo"),
        (vec![Deed::Guard], "comando.escudo"),
        (
            vec![Deed::Dodge],
            pick(rudeus, "comando.contra_atacar", "comando.esquivar"),
        ),
        (
            all(Deed::Cast),
            pick(hers, "comando.lancar", "comando.mine_lanca"),
        ),
        (
            vec![Deed::Pick],
            pick(rudeus, "comando.escolher_magia", "comando.escolher_maquina"),
        ),
        (all(Deed::Ask), "comando.pedir"),
        (all(Deed::Summon), "comando.segurar.chamar"),
        (vec![Deed::Next], "comando.outra_maquina"),
        (
            vec![Deed::Mount],
            match (s.rides, rudeus) {
                (true, _) => "comando.descer",
                (_, true) => "comando.subir",
                _ => "comando.carona",
            },
        ),
        (
            vec![Deed::Recall],
            pick(
                Deed::Recall.holds(s.gear),
                "comando.segurar.recolher",
                "comando.recolher",
            ),
        ),
        (vec![Deed::Heal], "comando.curar"),
        (
            vec![Deed::HealAlly],
            pick(
                rudeus,
                "comando.segurar.curar_mine",
                "comando.segurar.curar_rudeus",
            ),
        ),
        (
            vec![Deed::Swap],
            pick(rudeus, "comando.jogar_mine", "comando.jogar_rudeus"),
        ),
        (
            vec![Deed::Bench],
            match (g.kit.bench, g.kit.book) {
                (true, true) => "comando.menus",
                (true, false) => "mesa.oficina",
                _ => "mesa.grimorio",
            },
        ),
        (vec![Deed::Skip], "comando.passar"),
        (vec![Deed::Pause], "comando.pausar"),
    ]
}

/// As linhas da lista de quem está neste lugar. O que é de segurar entra na linha do
/// toque quando o botão é o mesmo.
pub fn lines(g: &Game, s: &Seat) -> Vec<Line> {
    let mut out: Vec<Line> = vec![];
    for (deeds, name) in deeds(g, s) {
        let text = t!(name);
        let keys: Vec<Key> = deeds.iter().flat_map(|d| usable(g, *d, s)).collect();
        if keys.is_empty() {
            continue;
        }
        let holds = deeds[0].holds(s.gear);
        match out.last_mut() {
            Some((same, before)) if holds && *same == keys => {
                *before = t!("comando.tocar_ou_segurar", toque = before, acao = text);
            }
            _ if holds => out.push((keys, t!("comando.segurar", acao = text))),
            _ => out.push((keys, text.into())),
        }
    }
    out
}

pub fn build(ui: &mut Ui, root: Entity, who: usize) -> Entity {
    let e = ui.panel(root, Node::default(), 0x0b1424, 0.86);
    let edge = px(20);
    ui.cmd.entity(e).insert((
        Visibility::Hidden,
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            left: if who == RUDEUS { edge } else { auto() },
            right: if who == RUDEUS { auto() } else { edge },
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            padding: UiRect::axes(px(17), px(12)),
            border_radius: BorderRadius::px(14., 5., 14., 5.),
            ..default()
        },
    ));
    e
}

pub fn draw(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now) {
    let g = now.g;
    for who in [RUDEUS, MINE] {
        let panel = hud.lists[who];
        // Com a máquina na mão os botões são outros, e já aparecem ao lado dela.
        // No toque os nomes aparecem nos próprios botões.
        let on =
            now.see[who] && !now.seats[who].gear.touch() && (g.ghost.is_none() || who != g.lead());
        b.show(panel, on);
        if !on {
            continue;
        }
        // Na fuga a conversa fica no alto.
        let top = px(if g.world.fleeing { 150. } else { 16. });
        b.node(panel, |n| n.top = top);
        let lines = lines(g, &now.seats[who]);
        if hud.listed[who] == lines {
            continue;
        }
        ui.cmd.entity(panel).despawn_related::<Children>();
        word(ui, panel, t!(NAMES[who]), 19., TONES[who], true);
        // A coluna das teclas tem a largura da fileira mais larga.
        let grid = ui
            .cmd
            .spawn((
                ChildOf(panel),
                Node {
                    display: Display::Grid,
                    grid_template_columns: vec![GridTrack::auto(); 2],
                    align_items: AlignItems::Center,
                    column_gap: px(14),
                    row_gap: px(5),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (keys, text) in &lines {
            let left = row(ui, grid, 4.);
            for key in keys {
                cap(ui, left, *key, 20.);
            }
            word(ui, grid, text, 14., CREAM, false);
        }
        hud.listed[who] = lines;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        prologue::{
            kit::{Kit, Level},
            rooms,
            view::hands::Gear,
        },
        rules::{Land, World, parts},
    };

    const GEARS: [Gear; 3] = [Gear::Keys, Gear::Xbox, Gear::Sony];

    /// A dupla com três magias e duas máquinas, a segunda com os dois bancos.
    fn game(coop: bool) -> Game {
        let mut g = Game::new(Kit::arriving(rooms::GARAGE, Level::Normal), coop);
        g.kit.plans[1] = parts::duo_cart();
        g.world = World::new(Land::empty(40, 40), Level::Normal.rigor());
        for (i, h) in g.world.heroes.iter_mut().enumerate() {
            h.place(Vec2::new(18. + i as f32, 18.), 0.);
        }
        g.hush();
        g
    }
    fn board(g: &mut Game, who: &[usize]) {
        let at = g.world.heroes[RUDEUS].at + Vec2::Y * 3.;
        let id = g.world.summon(&parts::duo_cart(), at, 0., Some(1), 0.);
        let id = id.unwrap();
        g.world.machine_mut(id).unwrap().phase = Phase::Live;
        for i in who {
            assert!(g.world.mount(*i, id));
        }
    }
    fn seat(g: &Game, who: usize, gear: Gear) -> Seat {
        let hands = Hands::default();
        Seat {
            gear,
            ..Seat::of(g, &hands, who)
        }
    }
    fn texts(g: &Game, who: usize, gear: Gear) -> Vec<String> {
        let all = lines(g, &seat(g, who, gear));
        all.into_iter().map(|l| l.1).collect()
    }
    fn has(all: &[String], part: &str) -> bool {
        all.iter().any(|t| t.contains(part))
    }

    #[test]
    fn the_list_fits_above_the_kit() {
        for (coop, aboard) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut g = game(coop);
            if aboard {
                board(&mut g, &[RUDEUS, MINE]);
            }
            for who in [RUDEUS, MINE] {
                for gear in GEARS {
                    let n = lines(&g, &seat(&g, who, gear)).len();
                    // Do alto até os selos de vida, a 28 pontos por linha.
                    assert!(n > 5 && 16. + 54. + n as f32 * 28. < 530., "{n}");
                }
            }
        }
    }

    #[test]
    fn together_nobody_sees_what_is_of_the_other() {
        for gear in GEARS {
            let mut g = game(true);
            let [him, her] = [RUDEUS, MINE].map(|i| texts(&g, i, gear));
            for t in [&him, &her] {
                assert!(!has(t, "Pedir") && !has(t, "Escolher") && !has(t, "Jogar"));
            }
            assert!(has(&him, "chamar máquina") && !has(&him, "Lançar"));
            assert!(has(&her, "Lançar") && !has(&her, "máquina"));
            board(&mut g, &[RUDEUS, MINE]);
            let [him, her] = [RUDEUS, MINE].map(|i| texts(&g, i, gear));
            // Um só dirige, e a outra só lança.
            assert!(has(&him, "Dirigir") && !has(&him, "Mine lança") && !has(&him, "Mirar"));
            assert!(has(&her, "Lançar") && !has(&her, "Dirigir") && !has(&her, "Andar"));
            g.world.fleeing = true;
            let [him, her] = [RUDEUS, MINE].map(|i| texts(&g, i, gear));
            assert!(has(&him, "Desviar") && !has(&him, "Descer") && !has(&him, "Oficina"));
            assert!(has(&her, "Lançar") && !has(&her, "Desviar"));
        }
    }

    #[test]
    fn alone_in_the_car_both_lists_say_the_same() {
        for gear in GEARS {
            let mut g = game(false);
            board(&mut g, &[RUDEUS, MINE]);
            let core = |g: &Game, who| {
                let all = lines(g, &seat(g, who, gear));
                let same = ["Dirigir", "Mine lança", "Desviar"];
                all.into_iter()
                    .filter(|l| same.contains(&l.1.as_str()))
                    .collect::<Vec<_>>()
            };
            let him = core(&g, RUDEUS);
            assert_eq!(him.len(), 2);
            assert_eq!(him[1].0.len(), 3);
            g.who = MINE;
            assert_eq!(him, core(&g, MINE));
            g.world.fleeing = true;
            assert_eq!(core(&g, MINE).len(), 2);
        }
    }

    #[test]
    fn alone_the_partner_does_what_was_asked() {
        // Ele dirige e ela ficou a pé: os botões de golpe pedem as magias.
        for gear in GEARS {
            let mut g = game(false);
            board(&mut g, &[RUDEUS]);
            let all = lines(&g, &seat(&g, RUDEUS, gear));
            let ask = all.iter().find(|l| l.1 == "Pedir magia à Mine").unwrap();
            assert_eq!(ask.0.len(), 3);
            assert!(!all.iter().any(|l| l.1.contains("chamar máquina")));
            // Com ele no volante, ela também não chama máquina.
            g.who = MINE;
            let hers = texts(&g, MINE, gear);
            assert!(!has(&hers, "máquina: ") && !has(&hers, "chamar"));
            assert!(has(&hers, "Andar") && has(&hers, "Lançar"));
        }
    }

    #[test]
    fn holding_is_told_and_what_is_missing_is_not() {
        let mut g = game(false);
        let him = texts(&g, RUDEUS, Gear::Xbox);
        let hold = "Subir na máquina. Segurar: recolher a máquina";
        assert!(has(&him, hold) && has(&him, "Segurar: mirar. Soltar"));
        assert!(has(&him, "Passar para outra máquina") && has(&him, "Escolher a magia"));
        let typed = texts(&g, RUDEUS, Gear::Keys);
        assert!(!has(&typed, "Subir na máquina.") && has(&typed, "Recolher a máquina"));
        assert!(!has(&typed, "Escolher") && !has(&typed, "outra máquina"));
        // Uma máquina e uma magia só: não há o que escolher.
        g.kit.plans[1] = default();
        for c in &mut g.kit.circles[1..] {
            c.clear();
        }
        g.spells = g.kit.spells();
        let him = texts(&g, RUDEUS, Gear::Xbox);
        assert!(!has(&him, "outra máquina") && !has(&him, "Escolher"));
        assert!(has(&him, "Pedir magia") && has(&him, "chamar máquina"));
        // Antes da Oficina e do Grimório, nada de máquina nem de menu.
        (g.kit.bench, g.kit.book) = (false, false);
        let him = texts(&g, RUDEUS, Gear::Xbox);
        assert!(!has(&him, "máquina") && !has(&him, "Oficina") && !has(&him, "Grimório"));
    }
}
