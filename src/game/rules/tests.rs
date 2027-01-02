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
/// As façanhas que aconteceram nesse tempo.
fn feats(w: &mut World, secs: f32) -> Vec<Feat> {
    let mut all = vec![];
    for _ in 0..(secs / TICK) as usize {
        w.step(TICK);
        all.extend(w.cues.drain(..).filter_map(|c| match c {
            Cue::Feat(f) => Some(f),
            _ => None,
        }));
    }
    all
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
fn quem_para_logo_abaixo_do_degrau_nao_fica_preso() {
    let plan = ["########", "#......#", "#rm....#", "#......#", "########"];
    let relief = ["--------", "-4444000", "-4444000", "-4444000", "--------"];
    for way in [Vec2::X, Vec2::Y, Vec2::NEG_Y] {
        let mut w = world(&plan, &relief);
        while w.heroes[MINE].ground > 0.1 {
            walk(&mut w, MINE, Vec2::X, TICK * 1.5);
        }
        run(&mut w, 1.);
        let from = w.heroes[MINE].at;
        walk(&mut w, MINE, way, 0.25);
        let gone = (w.heroes[MINE].at - from).dot(way);
        assert!(gone > 0.4, "andou {gone} para {way}");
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
    assert_eq!(feats(&mut w, 1.), [Feat::Spike]);
    assert_eq!(w.falls.get(&Mode::Spike), Some(&1));

    let mut w = world(
        &["###########", "#rm...    #", "###########"],
        &["-----------"; 3],
    );
    let id = w.spawn(Kind::Automaton, Vec2::new(5.5, 1.5) * CELL);
    w.foe_mut(id).unwrap().born = 0.;
    w.fling(id, Vec2::X, 7., 2.);
    assert_eq!(feats(&mut w, 1.5), [Feat::Pit]);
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

/// Um autômato parado logo à frente do Rudeus, sem pressa de bater.
fn facing_foe(w: &mut World) -> u32 {
    let at = w.heroes[RUDEUS].at - Vec2::Y * 1.1;
    let id = w.spawn(Kind::Automaton, at);
    let f = w.foe_mut(id).unwrap();
    (f.born, f.hp, f.max, f.wait) = (0., 1e4, 1e4, 9.);
    w.heroes[RUDEUS].dir = Vec2::NEG_Y;
    id
}

/// Bate `blows` vezes seguidas segurando o botão, até o último acertar.
fn combo(w: &mut World, blows: usize) {
    for n in 0..blows {
        while w.heroes[RUDEUS].swing > 0. {
            w.step(TICK);
        }
        w.heroes[RUDEUS].dir = Vec2::NEG_Y;
        w.hammer(RUDEUS);
        assert_eq!(w.heroes[RUDEUS].blow, n % 3);
        while w.heroes[RUDEUS].due > 0. {
            w.step(TICK);
        }
    }
}

/// Os dois primeiros golpes seguram, o terceiro arremessa. As sortes são as pedidas:
/// 30% trava e outros 30% só tonto, 90% as duas coisas, 80% arremessa.
#[test]
fn o_combo_do_martelo() {
    let chance = |blows: usize| {
        let (mut halts, mut dazes, mut throws) = (0, 0, 0);
        for seed in 0..600 {
            let mut w = arena(16, 14);
            w.rng = Rng::new(seed * 7919 + 13);
            let id = facing_foe(&mut w);
            combo(&mut w, blows - 1);
            let f = w.foe_mut(id).unwrap();
            // Um golpe armado que não chega a sair.
            (f.stunned, f.windup, f.wait, f.vel) = (0., 5., 0., Vec2::ZERO);
            let at = f.at;
            while w.heroes[RUDEUS].swing > 0. {
                w.step(TICK);
            }
            w.heroes[RUDEUS].dir = Vec2::NEG_Y;
            w.hammer(RUDEUS);
            while w.heroes[RUDEUS].due > 0. {
                w.step(TICK);
            }
            let f = w.foe(id).unwrap();
            halts += u32::from(f.windup == 0. && f.floored == 0.);
            dazes += u32::from(f.stunned > 0.);
            if f.floored > 0. {
                throws += 1;
                assert_eq!(f.windup, 0.);
            } else {
                assert!(f.at.distance(at) < 0.3, "só o arremesso tira do lugar");
            }
        }
        [halts, dazes, throws].map(|n| n as f32 / 600.)
    };
    let near = |got: [f32; 3], want: [f32; 3]| {
        let ok = got.iter().zip(want).all(|(a, b)| (a - b).abs() < 0.06);
        assert!(ok, "{got:?} e não {want:?}");
    };
    near(chance(1), [0.3, 0.3, 0.]);
    near(chance(2), [0.9, 0.9, 0.]);
    near(chance(3), [0., 0., 0.8]);
}

#[test]
fn o_combo_recomeca_com_a_pausa_e_segue_na_esquiva() {
    let mut w = arena(16, 14);
    combo(&mut w, 2);
    run(&mut w, 0.5);
    w.dodge(RUDEUS);
    run(&mut w, 0.4);
    w.hammer(RUDEUS);
    assert_eq!(w.heroes[RUDEUS].blow, 2, "a esquiva não zera");
    run(&mut w, 1.5);
    w.hammer(RUDEUS);
    assert_eq!(w.heroes[RUDEUS].blow, 0, "a pausa zera");
    // Toque adiantado puxa o próximo sozinho.
    run(&mut w, 0.22);
    w.hammer(RUDEUS);
    run(&mut w, 0.2);
    assert_eq!(w.heroes[RUDEUS].blow, 1);
    // Esquivar antes de acertar devolve o golpe.
    run(&mut w, 0.4);
    w.hammer(RUDEUS);
    run(&mut w, 0.1);
    w.dodge(RUDEUS);
    run(&mut w, 0.3);
    w.hammer(RUDEUS);
    assert_eq!(w.heroes[RUDEUS].blow, 2);
}

#[test]
fn passo_do_golpe_nao_cai_no_buraco() {
    let mut w = world(&["#######", "#mr   #", "#######"], &["-------"; 3]);
    let me = w.heroes[RUDEUS].at;
    let id = w.spawn(Kind::Automaton, me + Vec2::X * 1.6);
    let f = w.foe_mut(id).unwrap();
    (f.born, f.afloat) = (0., 9.);
    for _ in 0..3 {
        w.heroes[RUDEUS].dir = Vec2::X;
        w.hammer(RUDEUS);
        run(&mut w, 0.6);
        assert!(w.heroes[RUDEUS].able(), "caiu no buraco");
    }
}

#[test]
fn esquiva_na_hora_do_golpe_contra_ataca() {
    let mut w = arena(16, 14);
    let id = facing_foe(&mut w);
    let hp = w.heroes[RUDEUS].hp;
    // Cedo demais é só esquiva.
    w.foe_mut(id).unwrap().windup = 0.29;
    w.dodge(RUDEUS);
    assert!(w.heroes[RUDEUS].dash > 0. && w.heroes[RUDEUS].parry <= 0.);

    let mut w = arena(16, 14);
    let id = facing_foe(&mut w);
    let from = w.foe(id).unwrap().at;
    w.foe_mut(id).unwrap().windup = 0.15;
    w.dodge(RUDEUS);
    assert!(w.heroes[RUDEUS].parry > 0. && w.heroes[RUDEUS].dash <= 0.);
    run(&mut w, 1.);
    assert!(w.foe(id).unwrap().at.distance(from) > 3., "foi longe");
    assert_eq!(w.heroes[RUDEUS].hp, hp);

    // A Mine não tem escudo.
    let mut w = arena(16, 14);
    let at = w.heroes[MINE].at - Vec2::Y;
    let id = w.spawn(Kind::Automaton, at);
    let f = w.foe_mut(id).unwrap();
    (f.born, f.windup) = (0., 0.15);
    w.dodge(MINE);
    assert!(w.heroes[MINE].dash > 0. && w.heroes[MINE].parry <= 0.);
}

#[test]
fn contra_ataque_devolve_a_pedra() {
    let mut w = arena(20, 18);
    let me = w.heroes[RUDEUS].at;
    let id = w.spawn(Kind::Thrower, me - Vec2::Y * 6.);
    w.foe_mut(id).unwrap().born = 0.;
    let hp = w.foe(id).unwrap().hp;
    let mut waited = 0.;
    while !w.stones.iter().any(|s| s.at.distance(me) < 1.4) {
        w.heroes[MINE].at = me + Vec2::Y * 2.;
        w.step(TICK);
        waited += TICK;
        assert!(waited < 9., "nenhuma pedra veio");
    }
    w.dodge(RUDEUS);
    assert!(w.heroes[RUDEUS].parry > 0. && w.stones[0].back);
    assert_eq!(feats(&mut w, 1.), [Feat::Return]);
    assert!(w.foe(id).is_none_or(|f| f.dead || f.hp < hp));
    assert_eq!(w.heroes[RUDEUS].hp, w.heroes[RUDEUS].max);
}

/// Alguém de pé, pronto para apanhar, a `to` do meio da arena.
fn stand(w: &mut World, kind: Kind, to: Vec2) -> u32 {
    let id = w.spawn(kind, Vec2::new(12., 8.) + to);
    let f = w.foe_mut(id).unwrap();
    (f.born, f.wait) = (0., 9.);
    id
}

/// As façanhas que não têm teste no lugar delas. Todas saem com o que a dupla leva do
/// prólogo, menos a da magia da máquina, que espera a biblioteca.
#[test]
fn cada_facanha_avisa_quando_acontece() {
    let fresh = || {
        let mut w = arena(24, 18);
        w.cues.clear();
        w
    };
    // Um inimigo contra o outro.
    let mut w = fresh();
    let id = stand(&mut w, Kind::Automaton, Vec2::ZERO);
    stand(&mut w, Kind::Automaton, Vec2::X * 1.5);
    w.fling(id, Vec2::X, 9., 1.);
    assert!(feats(&mut w, 1.).contains(&Feat::Bowl));

    // Um barril sozinho não conta. Com outro ao alcance, sim.
    for (far, want) in [(6., false), (2.4, true)] {
        let mut w = fresh();
        let id = stand(&mut w, Kind::Barrel, Vec2::ZERO);
        stand(&mut w, Kind::Barrel, Vec2::X * far);
        w.hurt(id, Hit::new(9., Mode::Impact));
        assert_eq!(feats(&mut w, 1.).contains(&Feat::Chain), want, "a {far}");
    }

    // Congelado quebra na pancada. Com magia, não.
    for (mode, want) in [(Mode::Magic, false), (Mode::Impact, true)] {
        let mut w = fresh();
        let id = stand(&mut w, Kind::Automaton, Vec2::ZERO);
        w.touch_foe(id, Effect::Ice, 1., Vec2::X);
        w.hurt(id, Hit::new(10., mode));
        assert_eq!(feats(&mut w, 0.1).contains(&Feat::Shatter), want);
    }

    // O vento leva o fogo para o vizinho.
    let mut w = fresh();
    let id = stand(&mut w, Kind::Automaton, Vec2::ZERO);
    let other = stand(&mut w, Kind::Automaton, Vec2::X * 1.4);
    w.touch_foe(id, Effect::Fire, 1., Vec2::X);
    w.touch_foe(id, Effect::Air, 1., Vec2::X);
    assert!(w.foe(other).unwrap().burn > 0.);
    assert!(feats(&mut w, 0.1).contains(&Feat::Flames));
}

/// Três no corte valem com alguém dirigindo. O carro sozinho só limpa.
#[test]
fn a_linha_de_corte_e_de_quem_dirige() {
    for driven in [false, true] {
        let mut w = arena(40, 18);
        let id = w.leave(&parts::duo_cart(), Vec2::new(13., 8.), 0., 0);
        let m = w.machine_mut(id).unwrap();
        (m.phase, m.vel) = (Phase::Live, Vec2::NEG_Y * 6.);
        (m.command, m.turbo) = (Some(default()), 3.);
        if driven {
            w.heroes[RUDEUS].ride = Some(id);
        }
        for k in 0..4 {
            let at = Vec2::new(1., -2.2 - 0.5 * k as f32);
            let rat = stand(&mut w, Kind::Rat, at);
            w.foe_mut(rat).unwrap().rooted = 9.;
        }
        let got = feats(&mut w, 2.);
        let cut = w.falls.get(&Mode::Cut).copied().unwrap_or(0);
        assert!(cut >= 3, "a serra pegou {cut}");
        assert_eq!(got.contains(&Feat::Slice), driven);
    }
}

/// No plano ninguém morre do tombo. Da altura da muralha, que tem três blocos, sim.
#[test]
fn so_de_uma_boa_altura_a_queda_derruba() {
    for (kind, hp, gust) in [
        (Kind::Rat, 16., Effect::Air),
        (Kind::Automaton, 48., Effect::Blast),
    ] {
        let fall = |blocks: f32| {
            let mut w = arena(60, 18);
            let id = stand(&mut w, kind, Vec2::ZERO);
            let f = w.foe_mut(id).unwrap();
            (f.hp, f.y) = (hp, blocks * CELL);
            w.touch_foe(id, gust, 1., Vec2::X);
            assert!(!w.foe(id).unwrap().dead, "{kind:?} caiu antes do tombo");
            feats(&mut w, 1.5).contains(&Feat::Fall)
        };
        assert!(fall(3.), "{kind:?} do alto da muralha");
        assert!(!fall(0.), "{kind:?} no plano");
    }
}

/// A máquina em pane: salva no martelo, ou gasta no meio de três.
#[test]
fn maquina_em_pane_vale_de_dois_jeitos() {
    let broken = |foes: usize| {
        let mut w = arena(24, 18);
        let id = w.leave(&parts::cart(), Vec2::new(12., 8.), 0., 0);
        let m = w.machine_mut(id).unwrap();
        (m.phase, m.command) = (Phase::Live, Some(default()));
        w.hurt_block(id, CORE, 1e6);
        assert!(w.machine(id).unwrap().panic > 0.);
        for k in 0..foes {
            let side = Vec2::from_angle(k as f32 * 2.1) * 1.9;
            stand(&mut w, Kind::Automaton, side);
        }
        w.cues.clear();
        (w, id)
    };
    let (mut w, id) = broken(0);
    w.mend(id);
    assert_eq!(feats(&mut w, 0.1), [Feat::Rescue]);
    for (n, want) in [(2, false), (3, true)] {
        let (mut w, _) = broken(n);
        let got = feats(&mut w, 3.);
        assert_eq!(got.contains(&Feat::Blaze), want, "com {n}: {got:?}");
    }
}

#[test]
fn carro_de_serra_limpa_a_leva_de_ratos() {
    let mut w = arena(26, 22);
    let at = w.heroes[RUDEUS].at - Vec2::Y * 4.;
    w.summon(&parts::saw_cart(), at, 0., Some(0), 0.).unwrap();
    for k in 0..9 {
        w.arrivals.push(Arrival {
            spread: 2.,
            t: 0.1 * k as f32,
            kind: Kind::Rat,
            at: Vec2::new(8., 3.),
        });
    }
    w.immortal = true;
    let middle = Vec2::new(8.5, 8.);
    w.restore(middle);
    let got = feats(&mut w, 25.);
    assert!(got.is_empty(), "sozinho ele não ganha desafio: {got:?}");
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
    for _ in 0..(150. / TICK) as usize {
        w.step(TICK);
        w.cues.clear();
        let b = w.boiler.as_ref().unwrap();
        // Vapor gasta água: ou ela está bebendo, ou já bebeu.
        assert!(!b.steaming || b.sipping() || b.full, "vapor sem água");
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
    for act in [
        Act::Punch,
        Act::Fire,
        Act::Drink,
        Act::Steam,
        Act::Charge,
        Act::Leap,
    ] {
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

/// Arranca os braços que passarem de `left`.
fn cut_arms(w: &mut World, left: usize) {
    for k in 0..2 - left {
        let hand = w.boiler.as_ref().unwrap().hands[k].part;
        w.hurt(hand, Hit::new(1e5, Mode::Impact));
    }
    assert_eq!(w.boiler.as_ref().unwrap().arms(), left);
}

/// Sem um braço o vapor ainda sai, pelo ombro. Sem os dois não há água: só fogo, e
/// ela anda girando.
#[test]
fn cada_braco_perdido_muda_a_luta() {
    use boiler::Act;
    for left in [1, 0] {
        let mut w = forge();
        with_boiler(&mut w);
        w.immortal = true;
        cut_arms(&mut w, left);
        let start = w.boiler.as_ref().unwrap().at;
        let (mut stump, mut spun, mut far) = (false, false, 0f32);
        for _ in 0..(90. / TICK) as usize {
            w.step(TICK);
            w.cues.clear();
            let b = w.boiler.as_ref().unwrap();
            if b.steaming && b.spout.is_some_and(|k| !b.hands[k].alive) {
                stump = true;
            }
            spun |= b.torches && b.act == Act::Spin;
            far = far.max(b.at.distance(start));
            assert!(
                left > 0 || !b.steaming && b.act != Act::Drink,
                "bebeu sem braço"
            );
        }
        assert_eq!((stump, spun), (left == 1, left == 0), "com {left} braços");
        assert!(far > 4., "com {left} braços ela só andou {far}");
    }
}

/// Todo ataque trava a mira e espera antes de bater, também no Difícil.
#[test]
fn todo_ataque_da_tempo_de_sair() {
    use boiler::Act;
    for rigor in [Rigor::EASY, Rigor::NORMAL, Rigor::HARD] {
        let mut w = forge();
        w.rigor = rigor;
        with_boiler(&mut w);
        w.immortal = true;
        for _ in 0..(60. / TICK) as usize {
            w.step(TICK);
            w.cues.clear();
            let b = w.boiler.as_ref().unwrap();
            if matches!(
                b.act,
                Act::Punch | Act::Fire | Act::Steam | Act::Charge | Act::Leap | Act::Spin
            ) {
                assert!(b.hit >= 1.2 - 0.02, "{:?} avisa só {} s", b.act, b.hit);
                assert!(b.t >= b.hit || !(b.jet || b.steaming || b.torches));
            }
        }
    }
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

/// Terra ergue terra fofa inteira, com quem estiver nela, e não quebra pedra.
#[test]
fn terra_ergue_e_so_estouro_quebra() {
    let shots = |gem: &[&str]| {
        let mut pieces = vec![((1, 0), "dardo")];
        pieces.extend([(0, 1), (1, -1)].into_iter().zip(gem.iter().copied()));
        spell(&pieces)
    };
    let shoot = |w: &mut World, s: &Arc<Spell>, to: Vec2| {
        let aim = w.ground(to, 0.);
        w.mana = 100.;
        cast::conjure(w, s, aim, None, false);
        run(w, 2.);
    };
    let rows = [
        "############",
        "#..........#",
        "#m.....CC..#",
        "#.r....CC..#",
        "#..........#",
        "############",
    ];
    for (gems, breaks) in [
        (&["terra"][..], false),
        (&["terra", "fogo"], false),
        (&["terra", "ar"], false),
        (&["fogo", "ar"], true),
    ] {
        let mut w = world(&rows, &["------------"; 6]);
        let to = Vec2::new(7.5, 2.5) * CELL;
        shoot(&mut w, &shots(gems), to);
        let left = w.land.count(w.land.whole(), Tile::Cracked);
        assert_eq!(left == 0, breaks, "{gems:?}");
    }

    let mut w = arena(16, 8);
    for i in 0..w.land.cells.len() {
        let (x, y) = w.land.column(i);
        if (6..9).contains(&x) && (2..5).contains(&y) {
            let c = &mut w.land.cells[i];
            c.tile = Tile::Loose;
            c.soil = Some(Soil {
                low: c.top,
                goal: c.top + 3. * CELL,
                patch: 1,
                since: None,
            });
        }
    }
    let low = w.land.floor(Vec2::splat(3.5) * CELL, 99.);
    let on = Vec2::new(7.5, 3.5) * CELL;
    w.heroes[MINE].place(Vec2::new(3.5, 3.5) * CELL, low);
    w.heroes[RUDEUS].place(on, low);
    shoot(&mut w, &shots(&["fogo"]), on);
    assert_eq!(
        w.land.count(w.land.whole(), Tile::Loose),
        9,
        "fogo não ergue"
    );
    shoot(&mut w, &shots(&["terra"]), on);
    assert_eq!(w.land.count(w.land.whole(), Tile::Loose), 0);
    let r = &w.heroes[RUDEUS];
    assert!((r.feet() - low - 3. * CELL).abs() < 0.05, "{}", r.feet());
    assert!(r.sinking <= 0. && r.at.distance(on) < 1.);
}

/// Magia só fica em quem está vivo: na máquina ela escorre, sem empurrar nem reforçar nada.
/// O Relicário guarda o que vem depois da forma que bateu, e por isso magia curta se gasta.
#[test]
fn magia_escorre_da_maquina_e_o_relicario_guarda_o_resto() {
    let cast = |plan: &Plan, pieces: &[((i8, i8), &str)]| {
        let mut w = arena(24, 16);
        let at = w.heroes[MINE].at - Vec2::Y * 4.;
        let id = w.summon(plan, at, 0., Some(0), 0.).unwrap();
        run(&mut w, 1.5);
        let m = w.machine_mut(id).unwrap();
        (m.command, m.vel) = (Some(default()), Vec2::ZERO);
        let (at, aim) = (m.at, m.pos() + Vec3::Y * 0.3);
        w.mana = 100.;
        w.cues.clear();
        cast::conjure(&mut w, &spell(pieces), aim, None, false);
        for _ in 0..90 {
            w.step(TICK);
        }
        let m = w.machine(id).unwrap();
        assert!(m.at.distance(at) < 0.1, "a magia empurrou o carro");
        let kept = m.blocks.iter().find_map(|b| b.charge.clone());
        let slid = w.cues.iter().any(|c| matches!(c, Cue::Slipped(..)));
        let spent = w.cues.iter().any(|c| matches!(c, Cue::Spent(..)));
        (kept, slid, spent)
    };
    let short = [((1, 0), "dardo"), ((0, 1), "ar")];
    let (kept, slid, spent) = cast(&parts::saw_cart(), &short);
    assert!(
        kept.is_none() && slid && !spent,
        "sem Relicário ela escorre"
    );

    let mut vault = parts::saw_cart();
    vault = vault
        .attach(
            CORE,
            parts::BACK,
            Part::Reliquary,
            None,
            true,
            Limits::PROLOGUE,
        )
        .unwrap()
        .0;
    let (kept, slid, spent) = cast(&vault, &short);
    assert!(
        kept.is_none() && !slid && spent,
        "de uma forma só ela se gasta"
    );

    let long = [
        ((1, 0), "dardo"),
        ((0, 1), "fogo"),
        ((2, 0), "tocar"),
        ((3, 0), "onda"),
        ((4, 0), "agua"),
    ];
    let (kept, slid, spent) = cast(&vault, &long);
    let kept = kept.expect("o que vinha depois do Dardo fica");
    assert!(!slid && !spent);
    assert_eq!(kept.spell.first().unwrap().form, spell::Form::Wave);
}
