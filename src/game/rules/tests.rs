//! As regras contra os casos dos protótipos, e o que só existe aqui: altura,
//! travessias do rio e a Caldeira nova.
use super::*;
use parts::{CORE, FRONT, Plan};
use serde::Deserialize;
use spell::{Rune, Tone, circle, foresee};

#[derive(Deserialize)]
struct Cases {
    spells: Vec<SpellCase>,
    builds: Vec<BuildCase>,
}
#[derive(Deserialize)]
struct SpellCase {
    pieces: Vec<((i8, i8), String)>,
    valid: bool,
    mana: u32,
    name: String,
    tree: Vec<String>,
    notes: Vec<String>,
    next: ((i8, i8), String),
    good: bool,
    says: String,
}
type Shape3 = Vec<((i8, i8, i8), String, u8)>;
#[derive(Deserialize)]
enum Move {
    Put((i8, i8, i8), u8, String, String, Shape3),
    Take((i8, i8, i8), Shape3),
    Turn((i8, i8, i8), Shape3),
}
#[derive(Deserialize)]
struct BuildCase {
    steps: Vec<Move>,
    charge: u32,
    mass: f32,
    hp: f32,
    speed: f32,
    exposed: usize,
}

fn cases() -> Cases {
    ron::from_str(include_str!("casos.ron")).expect("casos.ron")
}

fn tree(n: &Node) -> String {
    let mut marks: Vec<_> = n.glyphs.iter().map(|g| Rune::Glyph(g).id()).collect();
    marks.sort_unstable();
    let links: Vec<_> = n
        .links
        .iter()
        .map(|l| format!("{}>{}", Rune::Trigger(l.trigger).id(), tree(&l.child)))
        .collect();
    format!(
        "{}:{}:{}{{{}}}({})",
        n.form.id(),
        n.effect.id(),
        n.level,
        marks.join(","),
        links.join(" ")
    )
}

#[test]
fn magias_iguais_as_do_prototipo() {
    for c in cases().spells {
        let pieces: Vec<_> = c.pieces.iter().map(|(k, id)| (*k, id.as_str())).collect();
        let circle = circle(&pieces);
        let s = Spell::read(&circle);
        let why = format!("{:?}", c.pieces);
        assert_eq!(s.valid(), c.valid, "{why}");
        assert_eq!(s.mana, c.mana, "{why}");
        assert_eq!(s.name(), c.name, "{why}");
        let roots: Vec<_> = s.roots.iter().map(|n| tree(n)).collect();
        assert_eq!(roots, c.tree, "{why}");
        let mut notes: Vec<_> = s
            .problems
            .iter()
            .chain(&s.warnings)
            .map(|n| n.text.clone())
            .collect();
        let mut want = c.notes.clone();
        notes.sort();
        want.sort();
        assert_eq!(notes, want, "{why}");
        let rune = Rune::from_id(&c.next.1).unwrap();
        let (tone, says) = foresee(&circle, c.next.0, rune);
        let sorted = |s: &str| {
            let mut v: Vec<String> = s
                .trim_end_matches('.')
                .split(". ")
                .map(Into::into)
                .collect();
            v.sort();
            v
        };
        assert_eq!(tone == Tone::Good, c.good, "{why} {:?}", c.next);
        // Sem efeito, o protótipo cita a primeira forma que achar. A ordem varia.
        if c.good {
            assert_eq!(sorted(&says), sorted(&c.says), "{why} {:?}", c.next);
        }
    }
}

#[test]
fn maquinas_iguais_as_do_prototipo() {
    let key = |k: (i8, i8, i8)| [k.0, k.1, k.2];
    for c in cases().builds {
        let mut plan = Plan::default();
        for step in &c.steps {
            let shape = match step {
                Move::Put(k, d, id, error, shape) => {
                    let part = Part::from_id(id).unwrap();
                    match plan.attach(key(*k), *d, part, None, true, Limits::FULL) {
                        Ok((next, _)) => {
                            assert_eq!(error, "", "{plan:?} {id} {k:?}/{d}");
                            plan = next;
                        }
                        Err(e) => assert_eq!(&e, error, "{plan:?} {id} {k:?}/{d}"),
                    }
                    shape
                }
                Move::Take(k, shape) => {
                    plan = plan.detach(key(*k), true);
                    shape
                }
                Move::Turn(k, shape) => {
                    // No protótipo a roda não virava. Aqui ela vira, a pedido.
                    let wheel = plan.get(key(*k)).is_some_and(|p| p.part == Part::Wheel);
                    if !wheel {
                        plan = plan.turn(key(*k), true).unwrap_or(plan);
                    }
                    shape
                }
            };
            assert_eq!(plan.0.len(), shape.len(), "{plan:?}");
            for (k, id, dir) in shape {
                let p = plan.get(key(*k)).expect("peça no mesmo lugar");
                assert_eq!((p.part.sheet().id, p.dir), (id.as_str(), *dir));
            }
        }
        assert_eq!(plan.charge(), c.charge);
        assert_eq!(plan.exposed(), c.exposed);
        assert!((plan.mass() - c.mass).abs() < 0.01);
        assert!((plan.hp() - c.hp).abs() < 0.01);
        assert!((plan.speed() - c.speed).abs() < 0.01);
    }
}

// ---------- altura, rio e luta ----------
fn world(plan: &[&str], relief: &[&str]) -> World {
    World::new(Land::new(plan, relief), Rigor::EASY)
}
/// Uma arena lisa, com a dupla no sul.
fn arena(w: usize, h: usize) -> World {
    let mut rows = vec!["#".repeat(w)];
    rows.extend((0..h).map(|_| format!("#{}#", ".".repeat(w - 2))));
    let mid = w / 2;
    rows[h - 1].replace_range(mid..mid + 3, "r.m");
    rows.push("#".repeat(w));
    let flat = vec!["-".repeat(w); rows.len()];
    World::new(Land::new(&rows, &flat), Rigor::EASY)
}
fn run(w: &mut World, secs: f32) {
    for _ in 0..(secs / TICK) as usize {
        w.step(TICK);
        w.cues.clear();
    }
}
fn spell(pieces: &[((i8, i8), &str)]) -> Arc<Spell> {
    let s = Spell::read(&circle(pieces));
    assert!(s.valid());
    Arc::new(s)
}
fn walk(w: &mut World, i: usize, dir: Vec2, secs: f32) {
    w.heroes[i].walk = dir;
    run(w, secs);
    w.heroes[i].walk = Vec2::ZERO;
}

#[test]
fn heroi_sobe_um_bloco_e_para_em_um_e_meio() {
    let plan = ["##########", "#r.......#", "#m.......#", "##########"];
    let relief = ["----------", "-00122455-", "-00011444-", "----------"];
    let mut w = world(&plan, &relief);
    walk(&mut w, RUDEUS, Vec2::X, 4.);
    assert!(
        (w.heroes[RUDEUS].ground - 5. * SLAB).abs() < 0.01,
        "meia laje e um bloco"
    );
    walk(&mut w, MINE, Vec2::X, 4.);
    let h = &w.heroes[MINE];
    assert!(
        (h.ground - SLAB).abs() < 0.01,
        "um bloco e meio é parede: {h:?}"
    );
}

#[test]
fn beirada_segura_acima_de_tres_blocos() {
    let plan = ["########", "#rm....#", "########"];
    for (drop, falls) in [("-6666000", true), ("-8888000", false)] {
        let mut w = world(&plan, &["--------", drop, "--------"]);
        walk(&mut w, MINE, Vec2::X, 3.);
        assert_eq!(w.heroes[MINE].ground < 0.1, falls, "{drop}");
        assert_eq!(w.heroes[MINE].hp, 100., "queda não machuca a dupla");
    }
}

#[test]
fn receitas_do_rio() {
    type Recipe<'a> = (&'a [((i8, i8), &'a str)], Option<Crossing>);
    let recipes: [Recipe; 6] = [
        (
            &[((1, 0), "onda"), ((0, 1), "agua"), ((1, -1), "ar")],
            Some(Crossing::Ice),
        ),
        (
            &[((1, 0), "onda"), ((0, 1), "agua"), ((1, -1), "terra")],
            Some(Crossing::Roots),
        ),
        (&[((1, 0), "onda"), ((0, 1), "terra")], None),
        (
            &[((1, 0), "onda"), ((0, 1), "terra"), ((1, -1), "terra")],
            Some(Crossing::Sand),
        ),
        (
            &[((1, 0), "onda"), ((0, 1), "fogo"), ((1, -1), "terra")],
            None,
        ),
        (
            &[
                ((1, 0), "onda"),
                ((0, 1), "agua"),
                ((1, -1), "agua"),
                ((2, 0), "ar"),
                ((2, -1), "ar"),
            ],
            Some(Crossing::HardIce),
        ),
    ];
    for (pieces, want) in recipes {
        let mut w = world(&["#######", "#m.~~r#", "#######"], &["-------"; 3]);
        w.conjure(&spell(pieces), Vec3::new(3., 0., 1.), None, false);
        run(&mut w, 0.5);
        let i = w.land.index(3, 1).unwrap();
        assert_eq!(w.land.cells[i].over.map(|o| o.kind), want, "{pieces:?}");
    }
}

/// Carro parado em cima de uma travessia de cada tipo.
#[test]
fn peso_decide_a_travessia() {
    for (kind, stays) in [
        (Crossing::Ice, false),
        (Crossing::Roots, false),
        (Crossing::HardIce, true),
        (Crossing::Stone, true),
        (Crossing::Sand, true),
    ] {
        let rows = [
            "##########",
            "#r......m#",
            "#........#",
            "#~~~~~~~~#",
            "#~~~~~~~~#",
            "#~~~~~~~~#",
            "#~~~~~~~~#",
            "#........#",
            "##########",
        ];
        let mut w = world(&rows, &["----------"; 9]);
        for c in &mut w.land.cells {
            if c.tile == Tile::River {
                c.over = Some(Over {
                    kind,
                    left: 99.,
                    born: 0.,
                    strain: 0.,
                });
            }
        }
        let id = w.summon(
            &parts::cart(),
            Vec2::new(3.3, 5.) * CELL * 1.5,
            0.,
            Some(0),
            0.,
        );
        let id = id.unwrap_or_else(|_| {
            // Em gelo frágil ela nem cai do céu. Entra andando.
            let at = Vec2::new(5., 5.) * CELL;
            w.land.cells.iter_mut().for_each(|c| {
                c.over = c.over.map(|o| Over {
                    kind: Crossing::Stone,
                    ..o
                })
            });
            let id = w.summon(&parts::cart(), at, 0., Some(0), 0.).unwrap();
            w.land
                .cells
                .iter_mut()
                .for_each(|c| c.over = c.over.map(|o| Over { kind, ..o }));
            id
        });
        let at = Vec2::new(5., 5.) * CELL;
        w.ready_car(id, at, 0.);
        run(&mut w, 1.5);
        assert_eq!(w.machine(id).is_some(), stays, "{kind:?}");
        if kind == Crossing::Sand {
            assert!(w.machine(id).unwrap().mired, "areia atola");
        }
    }
}

#[test]
fn roda_sobe_laje_e_para_no_barranco() {
    let rows = [
        "##############",
        "#............#",
        "#............#",
        "#............#",
        "#............#",
        "#r..........m#",
        "##############",
    ];
    for (step, climbs) in [("-000000123456-", true), ("-000000222222-", false)] {
        let mut w = world(
            &rows,
            &[
                "--------------",
                step,
                step,
                step,
                step,
                "-000000000000-",
                "--------------",
            ],
        );
        let id = w
            .summon(
                &parts::duo_cart(),
                Vec2::new(3.5, 3.) * CELL,
                0.,
                Some(0),
                0.,
            )
            .unwrap();
        w.ready_car(id, Vec2::new(3.2, 3.) * CELL, angle_of(Vec2::X));
        assert!(w.mount(RUDEUS, id));
        for _ in 0..180 {
            w.machine_mut(id).unwrap().command = Some(machine::Command {
                dir: Vec2::X,
                ..default()
            });
            w.step(TICK);
        }
        let g = w.machine(id).unwrap().ground;
        assert_eq!(g > SLAB * 1.9, climbs, "{step}: {g}");
    }
}

#[test]
fn dardo_acerta_lancador_tres_blocos_acima() {
    let rows = ["############", "#m......#.r#", "############"];
    let mut w = world(&rows, &["------------", "-00000006666", "------------"]);
    w.land.cells.iter_mut().for_each(|c| {
        if c.tile == Tile::Wall && c.top == 3. {
            c.top = 2.
        }
    });
    let at = Vec2::new(9.5, 1.5) * CELL;
    let i = w.land.index(8, 1).unwrap();
    w.land.cells[i] = Cell::new(Tile::Floor, 6. * SLAB);
    let id = w.spawn(Kind::Thrower, at);
    w.foe_mut(id).unwrap().born = 0.;
    let hp = w.foe(id).unwrap().hp;
    let chest = w.foe(id).unwrap().chest();
    let fire = spell(&[((1, 0), "dardo"), ((0, 1), "fogo")]);
    w.conjure(&fire, chest, Some(Who::Foe(id)), false);
    run(&mut w, 1.);
    assert!(w.foe(id).unwrap().hp < hp);
}

#[test]
fn espeto_buraco_e_queda() {
    let mut w = world(
        &["###########", "#rm.......^", "###########"],
        &["-----------"; 3],
    );
    let id = w.spawn(Kind::Automaton, Vec2::new(7.5, 1.5) * CELL);
    w.foe_mut(id).unwrap().born = 0.;
    w.fling(id, Vec2::X, 11., 2.);
    run(&mut w, 1.);
    assert_eq!(w.falls.get(&Mode::Spike), Some(&1));

    let mut w = world(
        &["###########", "#rm...    #", "###########"],
        &["-----------"; 3],
    );
    let id = w.spawn(Kind::Automaton, Vec2::new(5.5, 1.5) * CELL);
    w.foe_mut(id).unwrap().born = 0.;
    w.fling(id, Vec2::X, 7., 2.);
    run(&mut w, 1.5);
    assert_eq!(w.falls.get(&Mode::Pit), Some(&1));

    let mut w = world(
        &["###########", "#rm.......#", "###########"],
        &["-----------", "-0066600000", "-----------"],
    );
    let id = w.spawn(Kind::Automaton, Vec2::new(5.5, 1.5) * CELL);
    let f = w.foe_mut(id).unwrap();
    f.born = 0.;
    f.ground = 6. * SLAB;
    let hp = f.hp;
    w.fling(id, Vec2::X, 6., 3.);
    run(&mut w, 1.2);
    assert!(w.foe(id).unwrap().hp < hp - 10., "queda do mirante fere");
}

#[test]
fn martelo_acorda_a_maquina_velha() {
    let mut w = arena(16, 14);
    let at = w.heroes[RUDEUS].at - Vec2::Y * 1.6;
    let id = w.leave(&parts::cart(), at, 0., 0);
    for _ in 0..3 {
        w.heroes[RUDEUS].dir = Vec2::NEG_Y;
        w.hammer(RUDEUS);
        run(&mut w, 0.5);
    }
    assert_eq!(w.machine(id).unwrap().phase, Phase::Live);
}

#[test]
fn carro_de_serra_limpa_a_leva_de_ratos() {
    let mut w = arena(26, 22);
    let at = w.heroes[RUDEUS].at - Vec2::Y * 4.;
    w.summon(&parts::saw_cart(), at, 0., Some(0), 0.).unwrap();
    for k in 0..9 {
        w.arrivals.push(Arrival {
            t: 0.1 * k as f32,
            kind: Kind::Rat,
            at: Vec2::new(8., 3.),
        });
    }
    w.immortal = true;
    let middle = Vec2::new(8.5, 8.);
    w.restore(middle);
    run(&mut w, 25.);
    let left: Vec<_> = w.foes.iter().map(|f| (f.at, f.y, f.vel)).collect();
    let cars: Vec<_> = w
        .machines
        .iter()
        .map(|m| (m.at, m.vel, m.health()))
        .collect();
    // Um rato sozinho roda em volta do carro. Desse quem cuida é a dupla.
    assert!(w.living() <= 1, "sobraram {left:?} {cars:?}");
}

// ---------- Caldeira ----------
/// Arena com canal dos dois lados.
fn forge() -> World {
    let mut rows: Vec<String> = vec!["#".repeat(36)];
    for j in 0..26 {
        rows.push(if (6..20).contains(&j) {
            format!("#~~~~~{}~~~~~#", ".".repeat(24))
        } else {
            format!("#{}#", ".".repeat(34))
        });
    }
    rows[24].replace_range(17..20, "r.m");
    rows.push("#".repeat(36));
    let flat = vec!["-".repeat(36); rows.len()];
    World::new(Land::new(&rows, &flat), Rigor::EASY)
}
fn with_boiler(w: &mut World) {
    let mut b = Boiler::new(w, Vec2::new(12., 8.), 0.);
    b.act = boiler::Act::Choose;
    w.boiler = Some(b);
}

#[test]
fn caldeira_bebe_e_so_entao_solta_vapor() {
    use boiler::Act;
    let mut w = forge();
    with_boiler(&mut w);
    w.immortal = true;
    let mut seen = vec![];
    for _ in 0..(60. / TICK) as usize {
        w.step(TICK);
        w.cues.clear();
        let b = w.boiler.as_ref().unwrap();
        if seen.last() != Some(&b.act) {
            seen.push(b.act);
            if b.act == Act::Steam {
                assert!(b.sips > 0, "vapor só depois de beber");
            }
            if b.act == Act::Drink {
                let tip = b.hands[b.arm].at;
                assert_eq!(
                    w.land.cell(tip).unwrap().tile,
                    Tile::River,
                    "canudo na água"
                );
            }
        }
    }
    for act in [Act::Punch, Act::Fire, Act::Drink, Act::Steam, Act::Charge] {
        assert!(seen.contains(&act), "faltou {act:?} em {seen:?}");
    }
}

#[test]
fn gelo_prende_o_canudo_e_o_braco_cede() {
    use boiler::Act;
    let mut w = forge();
    with_boiler(&mut w);
    w.immortal = true;
    let ice = spell(&[((1, 0), "sopro"), ((0, 1), "agua"), ((1, -1), "ar")]);
    for _ in 0..(120. / TICK) as usize {
        let b = w.boiler.as_ref().unwrap();
        let (act, tip, hand) = (b.act, b.hands[b.arm].at, b.hands[b.arm].part);
        w.mana = 100.;
        if act == Act::Drink && b.t > 1.4 {
            w.heroes[MINE].at = tip + Vec2::new(0., 2.6);
            let aim = Vec3::new(tip.x, 0., tip.y);
            w.conjure(&ice, aim, None, false);
        }
        if act == Act::Held {
            w.hurt(hand, Hit::new(4., Mode::Impact));
        }
        w.step(TICK);
        w.cues.clear();
        if w.boiler.as_ref().unwrap().arms() == 1 {
            break;
        }
    }
    let b = w.boiler.as_ref().unwrap();
    assert!(b.grabbed && b.arms() == 1);
    // Com uma mão a menos, só pulinhos.
    let mut top = 0f32;
    for _ in 0..(12. / TICK) as usize {
        w.step(TICK);
        top = top.max(w.boiler.as_ref().unwrap().pace);
    }
    assert!(top > 0. && top < 1.9, "ritmo de {top}");
}

#[test]
fn magia_na_boca_aberta_engasga() {
    use boiler::Act;
    let mut w = forge();
    with_boiler(&mut w);
    w.immortal = true;
    let fire = spell(&[((1, 0), "dardo"), ((0, 1), "fogo")]);
    for _ in 0..(60. / TICK) as usize {
        let b = w.boiler.as_ref().unwrap();
        if b.open {
            let at = b.muzzle();
            let front = facing(b.angle);
            w.heroes[MINE].at = b.at + front * 4.;
            let who = Who::Foe(b.plate);
            w.conjure(&fire, at, Some(who), false);
            run(&mut w, 0.6);
            let b = w.boiler.as_ref().unwrap();
            assert_eq!(b.mouth, boiler::MOUTH - 1);
            assert_eq!(b.act, Act::Dizzy);
            return;
        }
        w.step(TICK);
        w.cues.clear();
    }
    panic!("a boca não abriu");
}

#[test]
fn blocos_so_do_rudeus() {
    let mut plan = Plan::default();
    plan = plan
        .attach(CORE, FRONT, Part::Block, None, true, Limits::PROLOGUE)
        .unwrap()
        .0;
    let mut w = arena(16, 14);
    let at = w.heroes[RUDEUS].at - Vec2::Y * 3.;
    let id = w.summon(&plan, at, 0., Some(0), 0.).unwrap();
    run(&mut w, 1.5);
    assert!(!w.mount(RUDEUS, id), "sem banco ninguém sobe");
}

/// Distância do herói à peça mais perto, no pior eixo.
fn clear(w: &World, id: u32, i: usize) -> f32 {
    let m = w.machine(id).unwrap();
    let at = turn(w.heroes[i].at - m.at, -m.angle);
    m.blocks
        .iter()
        .filter(|b| b.key[1] <= 1)
        .map(|b| (b.local - at).abs().max_element())
        .fold(f32::MAX, f32::min)
}

#[test]
fn maquina_velha_nao_deixa_ninguem_dentro() {
    for k in 0..8 {
        let mut w = arena(16, 14);
        let at = Vec2::new(8., 7.) * CELL;
        let id = w.leave(&parts::cart(), at, k as f32 * 0.4, 0);
        let middle = w.machine(id).unwrap().at;
        for (h, x) in w.heroes.iter_mut().zip([-0.1, 0.1]) {
            h.place(middle + Vec2::new(x, 0.05), h.ground);
        }
        run(&mut w, 0.5);
        for i in 0..2 {
            assert!(
                clear(&w, id, i) > BLOCK / 2. + 0.1,
                "herói {i} preso, giro {k}"
            );
        }
    }
}

#[test]
fn carro_andando_nao_carrega_quem_esta_dentro() {
    let mut w = arena(30, 14);
    let at = Vec2::new(8., 7.) * CELL;
    let id = w
        .summon(&parts::cart(), at, angle_of(Vec2::X), Some(0), 0.)
        .unwrap();
    w.ready_car(id, at, angle_of(Vec2::X));
    let ground = w.heroes[RUDEUS].ground;
    w.heroes[RUDEUS].place(at, ground);
    for _ in 0..90 {
        w.machine_mut(id).unwrap().command = Some(machine::Command {
            dir: Vec2::X,
            ..default()
        });
        w.step(TICK);
    }
    let m = w.machine(id).unwrap();
    assert!(m.at.x > at.x + 2., "o carro andou");
    assert!(
        w.heroes[RUDEUS].at.distance(m.at) > m.radius,
        "o Rudeus foi levado junto"
    );
}

#[test]
fn roda_rola_para_a_frente_e_vira_com_o_espelho() {
    let plan = parts::cart();
    assert_eq!(plan.wheels(), 4);
    let k = [1, 0, 0];
    let turned = plan.turn(k, true).unwrap();
    assert_eq!(turned.wheels(), 2, "a gêmea vira junto");
    assert!(turned.advice().unwrap().contains("atravessada"));
    assert!(turned.speed() < plan.speed());
    assert!(turned.turn(k, true).unwrap().same(&plan), "volta ao lugar");
    // Na frente da máquina ela também nasce virada para onde se anda.
    let (one, new) = Plan::default()
        .attach(CORE, FRONT, Part::Wheel, None, true, Limits::PROLOGUE)
        .unwrap();
    assert!(one.get(new[0]).unwrap().rolls());
}
