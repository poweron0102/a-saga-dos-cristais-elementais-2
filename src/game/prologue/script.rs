//! O roteiro de cada área. Nada na tela diz o que fazer: quem comenta o obstáculo
//! são os dois. Aqui está só quando cada conversa acontece. O que se diz está na tabela
//! de textos, em `assets/idiomas/`, pelo nome da conversa.
use super::{
    game::{Cx, Game, Hint, Task, Turn, Vista},
    kit::Good,
    rooms::{self, CANAL, CHASE, GALE, GARAGE, GATE, HEART, QUARRY, SCRAPYARD, spot},
};
use crate::game::rules::{
    Cue, Kind, MINE, Mode, Phase, RUDEUS, TICK,
    boiler::{Act, Boiler, MOUTH},
    land::{Area, Crossing, Tile},
    parts::{self, Part},
    spell::{Form, Gem, Rune},
};
use bevy::prelude::*;

/// Alguém da dupla já passou desta linha da área, indo para o norte?
fn past(g: &Game, area: usize, z: f32) -> bool {
    let line = spot(area, 0., z).y;
    g.world
        .heroes
        .iter()
        .any(|h| h.able() && h.sinking <= 0. && h.at.y < line)
}
/// Quantas casas deste tipo ainda há na área.
fn left(g: &Game, area: usize, tile: Tile) -> usize {
    g.world.land.count(rooms::bounds(area), tile)
}
/// Abre os portões da área.
fn unlock(g: &mut Game, area: usize) {
    g.world.open(Tile::Gate, rooms::bounds(area));
}
fn part(p: Part, n: u32) -> (Good, u32) {
    (Good::Part(p), n)
}
fn gem(g: Gem) -> (Good, u32) {
    (Good::Rune(Rune::Gem(g)), 1)
}
fn form(f: Form) -> (Good, u32) {
    (Good::Rune(Rune::Form(f)), 1)
}

pub fn room(cx: Cx, n: usize) -> Task {
    match n {
        GATE => Box::pin(gate(cx)),
        QUARRY => Box::pin(quarry(cx)),
        SCRAPYARD => Box::pin(scrapyard(cx)),
        GALE => Box::pin(gale(cx)),
        CANAL => Box::pin(canal(cx)),
        GARAGE => Box::pin(garage(cx)),
        CHASE => Box::pin(chase(cx)),
        rooms::BENCH_ROOM => Box::pin(super::bench::script(cx)),
        _ => Box::pin(heart(cx)),
    }
}

/// O que vale para o mapa inteiro, seja qual for a área em que se começa: os segredos
/// que faltam e os baús que ninguém alcança ainda. Dá para voltar e buscar.
pub fn begin(cx: &impl Fn(usize) -> Cx) {
    if cx(0).with(|g| g.room == rooms::BENCH_ROOM) {
        return;
    }
    for area in [CANAL, GARAGE] {
        let cx = cx(area);
        let at = cx.mark(if area == CANAL { '8' } else { '7' });
        cx.place(at, true, &[]);
    }
    secret(cx(GATE), &[gem(Gem::Fire)], "Canto das raízes", "fogo2");
    secret(
        cx(QUARRY),
        &[part(Part::Block, 1), part(Part::Plate, 1)],
        "Poço da pedreira",
        "poco",
    );
    secret(
        cx(SCRAPYARD),
        &[part(Part::Block, 2)],
        "Nicho rachado",
        "bloco2",
    );
    secret(
        cx(GALE),
        &[part(Part::Wheel, 2)],
        "Beirada do passo",
        "rodas2",
    );
    secret(cx(GALE), &[gem(Gem::Air)], "Pedra bamba", "ar2");
    secret(cx(CANAL), &[gem(Gem::Water)], "Ilhota", "agua2");
    secret(
        cx(GARAGE),
        &[part(Part::Plate, 2)],
        "Atrás da parede",
        "placa",
    );
}

/// Baú de segredo, com a conversa de quem achou. `name` é o nome dele nos saves.
fn secret(cx: Cx, goods: &[(Good, u32)], name: &'static str, id: &'static str) {
    if cx.with(|g| g.kit.secrets.contains(name)) {
        return;
    }
    let spot = if name == "Pedra bamba" { '8' } else { '9' };
    let (at, area) = (cx.mark(spot), cx.1);
    let item = cx.with(|g| g.place(area, at, true, goods, Some(name)));
    cx.along(move |cx| async move {
        cx.taken(item).await;
        cx.say(id);
    });
}

/// O mirante do passo, no pico do cristal, e o do fim, do outro lado da montanha.
pub fn vista(g: &Game, last: bool) -> Vista {
    let posts = if last {
        let edge = g.spots(HEART, 'F').first().copied().unwrap_or_default();
        [edge + Vec2::X * 0.5, edge - Vec2::X * 0.5]
    } else {
        [spot(GALE, 45.2, 21.4), spot(GALE, 43.7, 21.6)]
    };
    Vista::new(posts, last)
}
/// A dupla para no mirante e a câmera dá a volta até o vale.
async fn look_out(cx: &Cx) {
    cx.with(Game::overlook);
    cx.secs(2.2).await;
}
/// Acabou a conversa: a câmera volta e os comandos também.
async fn look_back(cx: &Cx) {
    cx.until(|g| g.quiet()).await;
    cx.secs(1.2).await;
    cx.with(Game::look_away);
    cx.secs(1.6).await;
    cx.with(Game::leave_vista);
}

// ---------- 1. Portão da Forja Velha ----------
async fn gate(cx: Cx) {
    let at = |x: f32, z: f32| spot(GATE, x, z);
    let passed = |g: &Game, z: f32| past(g, GATE, z);
    cx.with(|g| g.world.keep_roots = true);
    cx.guard('a', &[(Kind::Automaton, 3)], "1");
    cx.guard('b', &[(Kind::Automaton, 4), (Kind::Thrower, 1)], "34");
    cx.secs(1.2).await;
    cx.say("chegada");
    cx.along(|cx| async move {
        cx.until(|g| passed(g, 50.)).await;
        cx.say("dormindo");
    });
    cx.along(|cx| async move {
        cx.until(|g| g.awake('a')).await;
        cx.with(|g| g.hint(Hint::Melee));
    });
    cx.along(|cx| async move {
        cx.until(|g| g.world.falls.contains_key(&Mode::Spike)).await;
        cx.say("espeto");
    });
    cx.along(|cx| async move {
        cx.until(|g| g.world.falls.contains_key(&Mode::Pit)).await;
        cx.say("buraco");
    });
    cx.secs(2.2).await;
    cx.with(|g| g.hint(Hint::Walk));
    cx.until(|g| g.squad('a') == 0).await;
    cx.say("guardas");
    let whole = cx.with(|g| {
        g.won();
        g.world.keep_roots = false;
        g.mark = Some((at(17., 34.), 0.4));
        left(g, GATE, Tile::Root)
    });
    let cut = move |g: &mut Game| g.world.burned || left(g, GATE, Tile::Root) + 4 < whole;
    cx.along(move |cx| async move {
        cx.secs(4.).await;
        cx.with(|g| {
            if !cut(g) {
                g.hint_for(Hint::Ask, Hint::Cast);
            }
        });
    });
    cx.clue("raizes", cut, &[1., 13., 18.]).await;
    cx.until(cut).await;
    if cx.with(|g| g.world.burned) {
        cx.say("queimou");
    }
    cx.until(|g| !g.world.land.burning()).await;
    cx.with(|g| g.mark = None);
    cx.along(|cx| async move {
        cx.until(|g| {
            g.world
                .land
                .cell(at(24.5, 31.5))
                .is_some_and(|c| c.tile != Tile::Root)
        })
        .await;
        cx.say("canto");
    });
    cx.along(|cx| async move {
        cx.until(|g| {
            g.world
                .foes
                .iter()
                .any(|f| f.kind == Kind::Thrower && !f.asleep)
        })
        .await;
        cx.say("pedrada");
        cx.with(|g| {
            if g.who == RUDEUS || g.coop {
                g.hint(Hint::Guard);
            }
        });
    });
    cx.until(|g| g.squad('b') == 0).await;
    cx.with(Game::won);
    cx.secs(0.5).await;
    cx.with(|g| {
        unlock(g, GATE);
        g.mark = Some((g.door(), 0.4));
    });
    cx.say("portao1");
}

// ---------- 2. A pedreira ----------
async fn quarry(cx: Cx) {
    let at = |x: f32, z: f32| spot(QUARRY, x, z);
    // O lançador fica em cima: de dentro da cava ninguém teria como chegar nele.
    cx.guard('q', &[(Kind::Automaton, 3), (Kind::Thrower, 1)], "14");
    cx.guard('s', &[(Kind::Automaton, 5)], "3");
    let i = cx.mark('i');
    let crystal = cx.place(i, false, &[gem(Gem::Earth)]);
    let brink = at(36., 15.);
    let soft = |g: &Game, a: Area| g.world.land.count(a, Tile::Loose) > 0;
    // Quem já está do outro lado não precisa ouvir falar da estrada.
    let across = move |g: &Game| past(g, QUARRY, 4.5);
    let whole = move |g: &mut Game| (0..3).all(|k| !soft(g, rooms::stretch(k)));
    cx.secs(1.4).await;
    cx.say("pedreira");
    cx.along(move |cx| async move {
        cx.until(move |g| g.world.near(brink, 5.) || !g.world.lies(crystal))
            .await;
        if cx.with(|g| g.world.lies(crystal)) {
            cx.say("corte");
        }
    });
    cx.until(move |g| {
        let edge = g.world.near(at(23., 38.), 5.) || g.world.near(brink, 4.);
        edge && g.quiet() || !g.world.lies(crystal)
    })
    .await;
    if cx.with(|g| g.world.lies(crystal)) {
        cx.with(|g| g.mark = Some((i, 1.4)));
        cx.say("verde");
    }
    cx.taken(crystal).await;
    cx.with(|g| {
        g.mark = None;
        g.kit.book = true;
    });
    cx.say("terra");
    cx.secs(3.).await;
    cx.with(|g| {
        if g.who == RUDEUS && !g.coop {
            g.say("troca");
        }
        g.hint(Hint::Book);
    });
    // Primeiro a escada por onde se desceu: pequena, sem inimigo e sem queda.
    let stuck = move |g: &Game| soft(g, rooms::steps());
    cx.with(|g| {
        if stuck(g) {
            g.mark = Some((at(28., 36.5), 1.4));
        }
    });
    cx.clue("degraus", move |g| !stuck(g), &[0.6, 13., 18.])
        .await;
    cx.until(move |g| !stuck(g)).await;
    let shore = at(33., 38.);
    let beside = cx.with(|g| g.world.near(shore, 5.));
    cx.with(|g| {
        g.mark = None;
        g.drop_hint(Hint::Book);
    });
    cx.secs(0.9).await;
    cx.say("subiu");
    // O baú da ilha está à vista, e a Terra que acabou de funcionar não serve ali.
    cx.along(move |cx| async move {
        let found = |g: &Game| g.kit.secrets.contains("Poço da pedreira");
        cx.until(move |g| beside || found(g) || g.world.near(shore, 5.) && !g.world.fighting())
            .await;
        // Quem já tem como atravessar não precisa ouvir que é para depois.
        let later = cx.with(|g| {
            let has = |e| g.kit.has(Good::Rune(Rune::Gem(e))) > 0;
            !found(g) && !has(Gem::Air) && !has(Gem::Water)
        });
        if later {
            cx.say("bau_do_poco");
        }
    });
    // Depois a estrada, com a mesma terra e três vezes maior.
    cx.until(move |g| whole(g) || across(g) || g.world.near(brink, 4.))
        .await;
    cx.along(move |cx| async move {
        for (k, z) in [(0, 11.5), (1, 8.5), (2, 6.)] {
            cx.with(|g| {
                if soft(g, rooms::stretch(k)) && !across(g) {
                    g.mark = Some((at(36., z), 1.4));
                }
            });
            cx.until(move |g| !soft(g, rooms::stretch(k)) || across(g))
                .await;
        }
    });
    let done = move |g: &mut Game| whole(g) || across(g);
    cx.clue("estrada", done, &[0.6, 14., 20.]).await;
    cx.until(done).await;
    cx.with(|g| g.mark = None);
    cx.secs(0.9).await;
    cx.say("devolvida");
    cx.with(|g| g.mark = Some((g.door(), 0.4)));
    // Do outro lado da estrada, já sem ninguém para bater.
    cx.until(|g| past(g, QUARRY, 5.) && g.quiet() && !g.world.fighting())
        .await;
    cx.say("inteiros");
}

// ---------- 3. O ferro-velho ----------
async fn scrapyard(cx: Cx) {
    let at = |x: f32, z: f32| spot(SCRAPYARD, x, z);
    let passed = |g: &Game, z: f32| past(g, SCRAPYARD, z);
    let wreck = cx.mark('X');
    let old = cx.with(|g| {
        let id = g.world.leave(&parts::cart(), wreck, 0.25, 0);
        g.mark = Some((wreck, 1.6));
        id
    });
    let alive = move |g: &mut Game| g.world.machine(old).is_none_or(|m| m.phase == Phase::Live);
    cx.until(move |g| g.world.near(wreck, 7.)).await;
    cx.clue("velha", alive, &[0.4, 13.]).await;
    cx.until(alive).await;
    cx.with(|g| {
        g.mark = None;
        for (p, n) in [(Part::Furnace, 1), (Part::Block, 1), (Part::Wheel, 4)] {
            g.kit.gain(Good::Part(p), n);
        }
        g.kit.plans[0] = parts::cart();
        g.kit.bench = true;
    });
    cx.say("acordou");
    cx.secs(2.4).await;
    cx.say("ratos");
    cx.secs(1.6).await;
    cx.along(|cx| async move {
        cx.until(|g| g.world.machines.first().is_some_and(|m| m.health() < 0.6))
            .await;
        cx.say("roida");
    });
    cx.fight(&[&[(Kind::Rat, 9)], &[(Kind::Rat, 12)]], "2")
        .await;
    cx.secs(0.8).await;
    cx.say("faltacorte");
    // Foi a primeira vez que alguém surgiu do nada, e ela não deixa passar.
    cx.say("invocados");
    let p = cx.mark('i');
    cx.with(|g| g.mark = Some((p, 1.4)));
    let saw = cx.place(p, false, &[part(Part::Saw, 1)]);
    cx.taken(saw).await;
    cx.with(|g| g.mark = None);
    cx.say("serra");
    cx.secs(1.5).await;
    cx.with(|g| g.hint(Hint::Bench));
    cx.until(|g| g.kit.built(&[Part::Saw]).is_some()).await;
    cx.with(|g| g.drop_hint(Hint::Bench));
    cx.secs(0.6).await;
    cx.with(|g| {
        unlock(g, SCRAPYARD);
        g.teach_summon = true;
        g.mark = Some((at(17., 24.), 0.4));
    });
    cx.say("ceu");
    cx.along(|cx| async move {
        cx.until(|g| passed(g, 29.) && g.quiet() && !g.world.fighting())
            .await;
        cx.say("nome");
    });
    cx.until(|g| passed(g, 21.5)).await;
    cx.with(|g| {
        g.mark = None;
        g.back = Some(at(17., 30.));
    });
    cx.fight(
        &[
            &[(Kind::Rat, 10), (Kind::Automaton, 4)],
            &[(Kind::Automaton, 6), (Kind::Rat, 12)],
        ],
        "4",
    )
    .await;
    cx.secs(0.8).await;
    cx.say("monte");
    let north = |g: &mut Game| g.world.land.count(rooms::alley(), Tile::Cracked) == 0;
    cx.with(|g| {
        g.teach_summon = false;
        g.mark = Some((at(17., 6.), 0.8));
    });
    cx.clue("beco", north, &[1.2, 12.]).await;
    cx.until(north).await;
    cx.with(|g| {
        g.mark = Some((g.door(), 0.4));
        if !g.kit.secrets.contains("Nicho rachado") {
            g.say("nicho");
        }
    });
}

// ---------- 4. O passo dos ventos ----------
async fn gale(cx: Cx) {
    let at = |x: f32, z: f32| spot(GALE, x, z);
    cx.guard('v', &[(Kind::Automaton, 3), (Kind::Thrower, 1)], "14");
    let i = cx.mark('i');
    let crystals = [(gem(Gem::Air), -0.7), (form(Form::Breath), 0.7)]
        .map(|(good, dx)| cx.place(i + Vec2::X * dx, false, &[good]));
    let taken = move |g: &mut Game| crystals.iter().all(|c| !g.world.lies(*c));
    cx.secs(1.4).await;
    cx.say("vento");
    cx.along(|cx| async move {
        cx.until(|g| {
            let r = &g.world.heroes[RUDEUS];
            r.airborne && r.ride.is_none() && !past(g, GALE, -4.)
        })
        .await;
        cx.shout("naFrente");
    });
    cx.until(move |g| g.squad('v') == 0 || taken(g)).await;
    cx.with(|g| {
        g.won();
        if !taken(g) {
            g.mark = Some((i, 1.4));
            g.say("pico");
        }
    });
    cx.until(taken).await;
    cx.with(|g| {
        g.mark = None;
        g.back = Some(i - Vec2::X * 1.4);
        g.vista = Some(vista(g, false));
    });
    cx.say("ar");
    // O vale se vê dali mesmo. Quem saiu do pico antes da hora volta para olhar.
    let there = move |g: &Game| g.world.near(i, 3.6);
    cx.until(move |g| (g.quiet() || !there(g)) && !g.world.fighting())
        .await;
    cx.with(|g| {
        if !there(g) {
            g.mark = Some((i, 1.4));
        }
    });
    cx.until(move |g| there(g) && !g.world.fighting()).await;
    cx.with(|g| g.mark = None);
    look_out(&cx).await;
    cx.say("mirante");
    look_back(&cx).await;
    cx.along(leaning_rock);
    cx.with(|g| g.hint(Hint::Book));
    cx.secs(2.5).await;
    cx.say("beirada");
    let drops = |g: &Game| g.world.falls.get(&Mode::Pit).copied().unwrap_or(0);
    let before = cx.with(|g| drops(g));
    cx.along(move |cx| async move {
        cx.until(move |g| drops(g) >= before + 4).await;
        cx.say("voam");
    });
    cx.fight(
        &[
            &[(Kind::Automaton, 5)],
            &[(Kind::Automaton, 6), (Kind::Rat, 6)],
        ],
        "2",
    )
    .await;
    let spun = |g: &mut Game| g.world.land.spun.is_some();
    cx.with(|g| {
        g.back = Some(at(20., 24.));
        if !spun(g) {
            g.mark = Some((at(17.5, 11.), 1.6));
        }
    });
    cx.clue("moinho", spun, &[1.2, 12., 16.]).await;
    cx.until(spun).await;
    cx.with(|g| {
        g.mark = None;
        g.drop_hint(Hint::Book);
    });
    cx.secs(1.3).await;
    cx.with(|g| {
        unlock(g, GALE);
        g.mark = Some((g.door(), 0.4));
    });
    cx.say("girou");
}

/// Fora do caminho: a pedra alta que tomba e vira passarela até o baú da ilha. É aqui que
/// se descobre a Explosão.
async fn leaning_rock(cx: Cx) {
    let shore = spot(GALE, 14., 25.5);
    let fell = |g: &Game| g.world.land.leans.iter().any(|l| l.since.is_some());
    cx.until(move |g| fell(g) || g.world.near(shore, 4.) && g.quiet())
        .await;
    if !cx.with(|g| fell(g)) {
        cx.say("bamba");
    }
    cx.along(move |cx| async move {
        cx.secs(14.).await;
        cx.until(move |g| fell(g) || g.world.near(shore, 4.) && g.quiet())
            .await;
        if !cx.with(|g| fell(g)) {
            cx.say("estouro");
        }
    });
    cx.until(move |g| fell(g)).await;
    cx.secs(1.8).await;
    cx.say("tombou");
}

// ---------- 5. O canal ----------
async fn canal(cx: Cx) {
    let at = |x: f32, z: f32| spot(CANAL, x, z);
    let passed = |g: &Game, z: f32| past(g, CANAL, z);
    let i = cx.mark('i');
    let crystal = cx.place(i, false, &[gem(Gem::Water)]);
    cx.guard('n', &[(Kind::Thrower, 2), (Kind::Automaton, 3)], "34");
    cx.along(|cx| async move {
        cx.until(|g| g.world.near(at(5., 16.5), 2.4) && g.world.living() == 0)
            .await;
        cx.say("bobina");
        cx.with(|g| g.kit.seen.insert("Porta de bobina".into()));
    });
    cx.secs(1.6).await;
    cx.say("fundo");
    cx.until(|g| g.quiet()).await;
    cx.secs(0.8).await;
    if cx.with(|g| g.world.lies(crystal)) {
        cx.with(|g| g.mark = Some((i, 1.4)));
        cx.say("escuta");
    }
    cx.taken(crystal).await;
    cx.with(|g| g.mark = None);
    cx.say("quatro");
    cx.secs(3.).await;
    cx.with(|g| g.hint(Hint::Book));
    let crossed = |g: &mut Game| passed(g, 30.);
    cx.along(|cx| async move {
        // As pedras da pedreira também são travessia, então só conta o rio daqui.
        let laid = |g: &Game| {
            let land = &g.world.land;
            let mut river = land
                .within(rooms::bounds(CANAL))
                .map(|i| land.cells[i])
                .filter(|c| c.tile == Tile::River);
            river.find_map(|c| c.over)
        };
        cx.until(move |g| laid(g).is_some()).await;
        let kind = cx.with(|g| laid(g)).map(|o| o.kind);
        match kind {
            Some(Crossing::Ice | Crossing::HardIce) => {
                cx.say("gelo");
            }
            Some(Crossing::Roots) => cx.say("raiz"),
            _ => {}
        }
    });
    cx.along(|cx| async move {
        cx.until(|g| {
            let r = &g.world.heroes[RUDEUS];
            r.airborne && r.ride.is_none() && r.at.y < at(0., 36.).y || g.room != CANAL
        })
        .await;
        // Quem atravessou de outro jeito e só voa mais adiante não grita por causa do rio.
        if cx.with(|g| g.room == CANAL) {
            cx.shout("voou");
        }
    });
    cx.clue("rio", crossed, &[9., 24., 40.]).await;
    cx.until(crossed).await;
    cx.until(|g| g.squad('n') == 0).await;
    cx.with(|g| {
        g.won();
        g.back = Some(at(18., 21.));
    });
    cx.secs(0.8).await;
    cx.say("doOutroLado");
    let drowned = |g: &Game| g.world.falls.get(&Mode::River).copied().unwrap_or(0);
    let before = cx.with(|g| drowned(g));
    cx.along(move |cx| async move {
        cx.secs(7.).await;
        if cx.with(|g| drowned(g)) > before {
            return;
        }
        cx.say("isca");
        cx.until(move |g| {
            drowned(g) > before
                || g.world.foes.iter().any(|f| {
                    let c = g.world.land.cell(f.at);
                    c.is_some_and(|c| c.tile == Tile::River)
                })
        })
        .await;
        cx.secs(0.5).await;
        cx.shout("derrete");
    });
    cx.along(move |cx| async move {
        cx.until(move |g| drowned(g) >= before + 3).await;
        cx.say("assustadora");
    });
    cx.fight(&[&[(Kind::Automaton, 9)]], "1").await;
    cx.secs(0.6).await;
    let p = cx.mark('5');
    cx.with(|g| {
        g.mark = Some((p, 1.));
        unlock(g, CANAL);
    });
    let page = cx.place(p, true, &[form(Form::Wave)]);
    cx.taken(page).await;
    cx.say("onda");
    cx.with(|g| g.mark = Some((g.door(), 0.4)));
    // O cano fica no alto da praça, perto do portão. Quem já está lá fala dele primeiro, e
    // dentro da montanha já não se fala mais.
    let by_pipe = |g: &mut Game| passed(g, 13.) && g.room == CANAL;
    cx.until(|g| g.quiet() || g.room != CANAL).await;
    if cx.with(by_pipe) {
        cx.say("morna");
    }
    cx.say("margem");
    cx.until(move |g| by_pipe(g) && g.quiet() || g.room != CANAL)
        .await;
    if cx.with(by_pipe) {
        cx.say("morna");
    }
}

// ---------- 6. A garagem ----------
async fn garage(cx: Cx) {
    let at = |x: f32, z: f32| spot(GARAGE, x, z);
    let passed = |g: &Game, z: f32| past(g, GARAGE, z);
    let p = cx.mark('i');
    cx.with(|g| g.mark = Some((p, 1.)));
    let goods = [
        part(Part::Driver, 1),
        part(Part::Rider, 1),
        part(Part::Block, 1),
    ];
    let chest = cx.place(p, true, &goods);
    cx.along(|cx| async move {
        cx.until(|g| g.world.near(at(33., 26.5), 2.6) && !g.world.fighting())
            .await;
        cx.say("longe");
        cx.with(|g| g.kit.seen.insert("Baú do outro lado".into()));
    });
    cx.taken(chest).await;
    cx.with(|g| g.mark = None);
    cx.say("bancos");
    cx.secs(2.5).await;
    cx.with(|g| g.hint(Hint::Bench));
    let ready = |g: &mut Game| g.kit.built(&[Part::Driver, Part::Rider]).is_some();
    cx.clue("semBanco", ready, &[22., 30.]).await;
    cx.until(ready).await;
    cx.with(|g| {
        g.drop_hint(Hint::Bench);
        g.world.open(Tile::Hatch, rooms::bounds(GARAGE));
        g.teach_summon = true;
    });
    cx.say("sobe");
    cx.along(|cx| async move {
        cx.until(|g| g.world.heroes[RUDEUS].ride.is_some()).await;
        cx.with(|g| {
            g.teach_summon = false;
            g.hint(Hint::Drive);
        });
    });
    cx.until(|g| passed(g, 37.)).await;
    cx.with(|g| {
        g.back = Some(at(18., 48.));
        g.sound("rugido", 0.4);
    });
    cx.say("horda");
    cx.along(|cx| async move {
        cx.secs(9.).await;
        if cx.with(|g| g.world.machines.iter().all(|m| m.effect.is_none())) {
            cx.say("tempera");
        }
    });
    cx.fight(
        &[
            &[(Kind::Rat, 12), (Kind::Automaton, 5)],
            &[(Kind::Automaton, 8), (Kind::Thrower, 2), (Kind::Rat, 8)],
        ],
        "2",
    )
    .await;
    let plate = at(18., 7.);
    cx.with(|g| {
        g.back = Some(at(18., 19.));
        g.teach_summon = false;
        g.mark = Some((plate, 0.8));
        g.mind.errand = Some((at(0., 12.).y, plate));
    });
    let lowered = |g: &mut Game| g.world.land.lowered.is_some();
    cx.along(|cx| async move {
        cx.until(|g| {
            let r = &g.world.heroes[RUDEUS];
            r.airborne && r.ride.is_none() && r.at.y < at(0., 16.).y
        })
        .await;
        cx.shout("voo");
    });
    cx.clue("ponte", lowered, &[1.5, 16., 22.]).await;
    cx.until(lowered).await;
    cx.say("baixou");
    // A porta de carga: quem a abre é o peso do carro com os dois dentro.
    let dock = at(18., -2.6);
    cx.with(|g| {
        g.mind.errand = None;
        g.mark = Some((dock, 1.6));
    });
    cx.along(|cx| async move {
        // Ela atravessa a ponte e o alcança do outro lado.
        let far = at(0., 12.).y;
        cx.until(move |g| {
            let [r, m] = &g.world.heroes;
            let met = r.at.y < far && m.at.y < far && r.at.distance(m.at) < 2.4;
            met && g.quiet() && !g.world.fighting() || g.room != GARAGE
        })
        .await;
        if cx.with(|g| g.room == GARAGE) {
            cx.say("machucou");
        }
        cx.until(|g| passed(g, 4.5) && g.quiet() || g.room != GARAGE)
            .await;
        if cx.with(|g| g.room == GARAGE) {
            cx.say("sulcos");
        }
    });
    cx.along(move |cx| async move {
        cx.until(move |g| g.world.near(dock, 2.2)).await;
        if cx.with(|g| g.rider_casts()) {
            return;
        }
        cx.say("peso");
    });
    cx.until(move |g| {
        let car = g.world.heroes[RUDEUS]
            .ride
            .and_then(|id| g.world.machine(id));
        car.is_some_and(|m| m.at.distance(dock) < 2.4) && g.rider_casts()
    })
    .await;
    cx.with(|g| {
        unlock(g, GARAGE);
        g.mark = Some((at(18., -9.), 0.4));
        let p = g.world.ground(dock, 0.);
        g.world.cue(Cue::Plate(p));
    });
    cx.say("carga");
    cx.until(|g| g.rider_casts() && past(g, GARAGE, -8.)).await;
    cx.with(|g| g.arrive(CHASE));
}

// ---------- 7. Corre ----------
/// Põe a dupla no carro e a Caldeira atrás, no ponto em que a fuga recomeça.
fn set_off(g: &mut Game, from: Vec2) -> u32 {
    dents(g);
    if let Some(mut b) = g.world.boiler.take() {
        b.leave(&mut g.world);
    }
    let w = &mut g.world;
    w.foes.retain(|f| f.kind == Kind::Barrel);
    w.notices.clear();
    w.arrivals.clear();
    w.casts.clear();
    let car = board(g, from);
    let w = &mut g.world;
    if let Some(m) = w.machine_mut(car) {
        m.rush = 1.2;
    }
    let mut b = Boiler::new(w, from + Vec2::Y * 10.5, 0.);
    b.pursue(car);
    b.dented(w, g.kit.dents);
    w.boiler = Some(b);
    w.cues.clear();
    car
}

/// Guarda o estrago da placa: ele passa de um trecho a outro, e da fuga para a luta.
fn dents(g: &mut Game) {
    if let Some(b) = g.world.boiler.as_ref().filter(|b| b.chase.is_some()) {
        g.kit.dents = b.dents(&g.world);
    }
}

/// Um carro inteiro em `from`, com os dois já sentados.
fn board(g: &mut Game, from: Vec2) -> u32 {
    let w = &mut g.world;
    w.restore(from);
    for id in w.machines.iter().map(|m| m.id).collect::<Vec<_>>() {
        w.recall(id, true);
    }
    let (slot, plan) = g.duo_plan();
    let w = &mut g.world;
    let feet = w.land.floor(from, 99.);
    let car = w
        .summon(&plan, from, 0., Some(slot), feet)
        .expect("a pista começa livre");
    w.ready_car(car, from, 0.);
    for i in [RUDEUS, MINE] {
        w.mount(i, car);
    }
    car
}

/// O carro com os dois já vem andando: a câmera dá a volta dentro do túnel, e ela
/// arrebenta a boca dele assim que eles saem do outro lado.
async fn break_out(cx: &Cx) {
    cx.with(|g| {
        g.scene = true;
        g.clear_hints();
        g.who = RUDEUS;
        g.ghost = None;
        g.music = None;
        let w = &mut g.world;
        w.foes.retain(|f| f.kind == Kind::Barrel);
        w.arrivals.clear();
        let id = w.heroes[RUDEUS].ride.unwrap();
        // Outra máquina que estivesse em campo fica para trás.
        for other in w.machines.iter().map(|m| m.id).collect::<Vec<_>>() {
            if other != id {
                w.recall(other, true);
            }
        }
        patch_up(g);
    });
    // Quem veio depressa ainda não ouviu estas. Os sulcos seguem túnel adentro.
    cx.say("machucou");
    cx.say("sulcos");
    cx.say("trovao");
    let mouth = spot(CHASE, 10., rooms::LONG as f32 + 1.);
    // Vão devagar enquanto conversam, e não saem do túnel antes de acabar.
    cx.until(move |g| {
        let car = g.world.heroes[RUDEUS].at;
        let pace = g.world.heroes[RUDEUS]
            .ride
            .and_then(|id| g.world.machine(id))
            .map_or(0., |m| m.vel.length());
        let calm = !g.quiet();
        let hold = calm && (pace > 2. || car.y < mouth.y - 8.);
        let to = Vec2::new(((mouth.x - car.x) * 1.2).clamp(-0.8, 0.8), -1.);
        g.haul = (!hold).then_some(to);
        car.y < mouth.y - 10.5
    })
    .await;
    cx.with(|g| {
        g.scene = false;
        g.haul = None;
        let car = g.world.heroes[RUDEUS].ride.unwrap();
        for k in 0..7 {
            let side = Vec2::new((k as f32 - 3.) * 0.8, 0.);
            let p = g.world.ground(mouth + side, 0.8 + (k % 3) as f32 * 0.7);
            g.world.cue(Cue::Crumble(p));
        }
        let p = g.world.ground(mouth, 1.);
        g.world.cue(Cue::Boom {
            at: p,
            r: 3.2,
            effect: None,
        });
        let mut b = Boiler::new(&mut g.world, mouth, 0.);
        b.pursue(car);
        g.world.boiler = Some(b);
    });
}

/// O Rudeus martela o carro sem parar de dirigir.
fn patch_up(g: &mut Game) {
    for i in 0..16 {
        g.world.after(0.2 + i as f32 * 0.09, |w| {
            if let Some(id) = w.heroes[RUDEUS].ride {
                w.mend(id);
            }
        });
    }
}

async fn chase(cx: Cx) {
    let mut stops = cx.posts("V");
    stops.sort_by(|a, b| b.y.total_cmp(&a.y));
    let rolling = cx.with(|g| {
        g.world.fleeing = true;
        g.behind = true;
        g.kit.dents = 0.;
        g.world.open(Tile::Gate, rooms::threshold());
        g.rider_casts()
    });
    if rolling {
        break_out(&cx).await;
    } else {
        cx.with(|g| set_off(g, stops[0]));
        cx.secs(0.5).await;
    }
    cx.with(|g| g.music = Some("chefe"));
    let south = |mut p: Vec<Vec2>| {
        p.sort_by(|a, b| b.y.total_cmp(&a.y));
        p
    };
    let soft = south(cx.posts("T"))[0].y;
    // A primeira parede fica cedo demais para a conversa.
    let wall = south(cx.posts("X"))[1].y;
    let behind = move |z: f32| {
        move |g: &mut Game| g.world.heroes[RUDEUS].at.y < z && g.world.heroes[RUDEUS].ride.is_some()
    };
    cx.along({
        let stops = stops.clone();
        move |cx| async move {
            // Na terra fofa, a Mine é quem abre o caminho.
            cx.until(behind(soft + 9.)).await;
            cx.shout("afundou");
            cx.until(behind(soft - 12.)).await;
            cx.say("olhos");
            cx.until(behind(wall + 9.)).await;
            cx.shout("parede");
            cx.until(behind(wall - 12.)).await;
            cx.say("sorrindo");
            cx.until(behind(stops[2].y - 8.)).await;
            cx.say("atalho");
        }
    });
    // O que é só comentário espera a vez: gritado, cortaria a lenda ou o aviso da pista.
    cx.along(|cx| async move {
        cx.until(|g| g.quiet() && acts(g, |b| b.open)).await;
        // Quem já acertou a boca não precisa da dica.
        if !cx.with(|g| g.kit.said.contains("engoliu")) {
            cx.say("bocaFuga");
        }
    });
    cx.along(|cx| async move {
        cx.until(|g| {
            let c = g.world.boiler.as_ref().and_then(|b| b.chase);
            c.is_some_and(|c| c.choked > 0) && g.quiet()
        })
        .await;
        cx.say("engoliu");
    });
    cx.along(|cx| async move {
        cx.until(|g| {
            let hurt = |b: &Boiler| b.chase.is_some() && b.dents(&g.world) > 0.45;
            g.world.boiler.as_ref().is_some_and(hurt) && g.quiet()
        })
        .await;
        cx.say("rachou");
        cx.until(|g| {
            g.world
                .boiler
                .as_ref()
                .is_some_and(|b| b.dents(&g.world) >= 1.)
                && g.quiet()
        })
        .await;
        cx.say("semPlaca");
    });
    cx.shout("segura");
    cx.say("lenda");
    cx.with(|g| {
        g.hint(Hint::Flee);
        g.sound("rugido", 0.8);
    });
    let mut stop = 0;
    let mut hatched: Vec<Vec2> = vec![];
    let end = spot(CHASE, 0., 15.).y;
    let rats = cx.posts("1");
    loop {
        cx.frame().await;
        let over = cx.with(|g| {
            if std::mem::take(&mut g.rewind) {
                hatched.clear();
                set_off(g, stops[stop]);
                return false;
            }
            let car = g.world.heroes[RUDEUS].at;
            if g.world.heroes[RUDEUS].ride.is_none() {
                return false;
            }
            if stop + 1 < stops.len() && car.y < stops[stop + 1].y {
                stop += 1;
                g.say("conserto");
                patch_up(g);
            }
            for &p in &rats {
                if car.y - p.y < 13. && car.y > p.y && !hatched.contains(&p) {
                    hatched.push(p);
                    let id = g.world.spawn(Kind::Rat, p);
                    g.world.foe_mut(id).unwrap().born = 0.2;
                }
            }
            let line = g.world.boiler.as_ref().map_or(1e9, |b| b.at.y - 0.5);
            let run: Vec<(u32, Kind)> = g
                .world
                .foes
                .iter()
                .filter(|f| f.limb.is_none() && !f.dead)
                .filter(|f| (line..line + 20.).contains(&f.at.y))
                .map(|f| (f.id, f.kind))
                .collect();
            for (id, _) in run {
                g.world.kill(id, Mode::Blast);
            }
            car.y < end
        });
        if over {
            break;
        }
    }
    cx.shout("porta");
    slam(&cx).await;
    cx.with(|g| g.arrive(HEART));
}

/// O carro entra sozinho no coração da Forja, a porta cai atrás dele, e ela dá com a
/// cara na grade. Só depois a câmera volta para o lado de sempre.
async fn slam(cx: &Cx) {
    let at = |x: f32, z: f32| spot(HEART, x, z);
    cx.with(|g| {
        g.scene = true;
        g.clear_hints();
        g.world.immortal = true;
        g.world.notices.clear();
        // Fornalha em pânico explodiria agora, sem ninguém poder martelar.
        if let Some(id) = g.world.heroes[RUDEUS].ride {
            g.world.mend(id);
        }
        dents(g);
        if let Some(mut b) = g.world.boiler.take() {
            b.lag(&mut g.world);
            g.world.boiler = Some(b);
        }
    });
    // Sem carro inteiro ele chega mais devagar, mas chega. Se ele se perdeu ou
    // emperrou, outro aparece dentro do túnel, onde a montanha esconde a troca.
    let mut late = 0.;
    cx.until(move |g| {
        late += TICK;
        if g.world.heroes[RUDEUS].ride.is_none() || late > 9. {
            late = 0.;
            let id = board(g, at(21., 51.));
            if let Some(c) = g.world.boiler.as_mut().and_then(|b| b.chase.as_mut()) {
                c.car = id;
            }
        }
        let car = g.world.heroes[RUDEUS].at;
        let goal = at(21., if car.y > at(0., 46.).y { 44. } else { 26. });
        let to = goal - car;
        g.haul = Some(Vec2::new((to.x * 1.2).clamp(-0.8, 0.8), -1.));
        car.y < at(0., 37.).y
    })
    .await;
    cx.with(|g| {
        g.world.shut(Tile::Gate, rooms::threshold());
        let p = g.world.ground(at(21., 41.), 0.);
        g.world.cue(Cue::Gate(p));
        g.world.cue(Cue::Stomp(p, 1.8));
        g.world.fleeing = false;
        g.music = None;
        g.focus = Some(at(21., 39.));
        if let Some(b) = &mut g.world.boiler {
            b.halt();
        }
    });
    let bars = at(0., 45.6).y;
    cx.until(move |g| {
        let car = g.world.heroes[RUDEUS].at;
        g.haul = (car.y > at(0., 28.).y).then_some(Vec2::new(0., -0.7));
        acts(g, |b| b.at.y <= bars)
            || boiler(g, |b| {
                b.at.x += (at(21., 0.).x - b.at.x) * 0.08;
                b.at.y -= 5. * TICK;
                b.pace = 5.;
                // Na luta ela volta ao tamanho de sempre.
                b.size += (1. - b.size) * 0.06;
            })
            .is_none()
    })
    .await;
    cx.with(|g| {
        g.haul = None;
        boiler(g, |b| b.pace = 0.);
        knock(g, 1.);
        g.sound("rugido", 0.8);
    });
    cx.say("trancou");
    cx.secs(1.9).await;
    cx.with(|g| {
        g.behind = false;
        g.focus = None;
    });
    cx.secs(1.5).await;
    // Do lado de lá do teto do corredor ninguém mais a vê.
    cx.with(|g| {
        if let Some(mut b) = g.world.boiler.take() {
            b.leave(&mut g.world);
        }
        g.world.immortal = false;
        g.scene = false;
    });
}

// ---------- 8. Coração da Forja ----------
fn boiler<R>(g: &mut Game, f: impl FnOnce(&mut Boiler) -> R) -> Option<R> {
    g.world.boiler.as_mut().map(f)
}
fn acts(g: &Game, f: impl FnOnce(&Boiler) -> bool) -> bool {
    g.world.boiler.as_ref().is_some_and(f)
}

fn knock(g: &mut Game, hard: f32) {
    let p = g.world.ground(spot(HEART, 21., 40.6), 0.6);
    g.world.cue(Cue::Dust(p, hard));
    g.world.cue(Cue::Stomp(p, hard));
}

async fn heart(cx: Cx) {
    let at = |x: f32, z: f32| spot(HEART, x, z);
    let supply = cx.mark('5');
    let goods = [part(Part::Saw, 1), part(Part::Plate, 1)];
    let chest = cx.place(supply, true, &goods);
    cx.secs(0.8).await;
    cx.say("trancou");
    cx.along(|cx| async move {
        loop {
            cx.secs(3.4).await;
            if cx.with(|g| g.world.boiler.is_some()) {
                return;
            }
            cx.with(|g| knock(g, 0.35));
        }
    });
    cx.secs(3.).await;
    cx.say("minuto");
    cx.with(|g| g.mark = Some((supply, 1.)));
    cx.taken(chest).await;
    cx.with(|g| {
        g.mark = None;
        g.hint_for(Hint::Bench, Hint::Book);
    });
    cx.say("avo");
    cx.secs(15.).await;
    cx.with(|g| knock(g, 0.6));
    cx.say("vem");
    cx.secs(1.6).await;

    // Ela derruba a parede e entra.
    cx.with(|g| {
        g.scene = true;
        g.focus = Some(at(21., 34.));
        g.hush();
    });
    cx.secs(0.7).await;
    let from = cx.mark('B');
    cx.with(|g| {
        g.world.open(Tile::Gate, rooms::threshold());
        for i in g.world.land.within(rooms::threshold()).collect::<Vec<_>>() {
            if g.world.rng.next() < 0.6 {
                let p = g.world.land.spot(i);
                let p = g.world.ground(p, 0.6);
                g.world.cue(Cue::Crumble(p));
            }
        }
        let p = g.world.ground(at(21., 41.5), 1.);
        g.world.cue(Cue::Boom {
            at: p,
            r: 3.,
            effect: None,
        });
        g.sound("rugido", 0.9);
        g.music = Some("chefe");
        let mut b = Boiler::new(&mut g.world, from, 0.);
        b.dented(&mut g.world, g.kit.dents);
        g.world.boiler = Some(b);
    });
    let center = cx.mark('C');
    cx.until(move |g| {
        boiler(g, |b| {
            b.at.y -= 3.4 * TICK;
            b.pace = 3.4;
            b.at.y < center.y
        })
        .unwrap()
    })
    .await;
    cx.with(|g| {
        // O teto do corredor cede atrás dela. Ninguém mais sai por ali.
        let hole = rooms::patch(HEART, 17..25, 43..46);
        g.world.shut(Tile::Rubble, hole);
        for x in [18., 21., 24.] {
            let p = g.world.ground(at(x, 43.), 1.);
            g.world.cue(Cue::Crumble(p));
        }
        g.world
            .cue(Cue::Stomp(g.world.ground(at(21., 43.), 0.), 1.2));
        boiler(g, |b| b.wake(1.2 + 2.));
        g.show_title(Some("titulo.guardiao"), "titulo.caldeira", true);
    });
    cx.secs(2.).await;
    cx.with(|g| {
        g.scene = false;
        g.focus = None;
        g.back = Some(at(21., 12.));
    });
    boss_talk(&cx);
    cx.until(|g| acts(g, |b| b.over)).await;

    cx.with(|g| {
        g.music = None;
        g.world.immortal = true;
        g.world.arrivals.clear();
        for id in g.world.foes.iter().map(|f| f.id).collect::<Vec<_>>() {
            g.world.kill(id, Mode::Blast);
        }
    });
    cx.secs(1.6).await;
    let p = cx.with(|g| {
        g.hush();
        g.sound("vitoria", 0.7);
        let (low, high) = (at(10., 13.), at(32., 34.));
        let p = g.world.boiler.as_ref().unwrap().at.clamp(low, high);
        g.mark = Some((p, 1.4));
        p
    });
    let heart = cx.place(p, false, &[part(Part::Reliquary, 1)]);
    cx.say("dentro");
    cx.taken(heart).await;
    cx.with(|g| g.mark = None);
    cx.say("relicario");
    cx.until(|g| g.quiet()).await;
    cx.with(|g| {
        unlock(g, HEART);
        g.mark = Some((g.door(), 0.4));
    });
    cx.say("luz");
    // O salão dos moldes fica no caminho da saída. É ali que se entende o que aconteceu,
    // então os dois param, e quem veio correndo ainda ouve o fim da conversa de antes.
    let molds = cx.mark('M');
    cx.until(move |g| g.world.near(molds, 3.6)).await;
    cx.with(|g| {
        g.scene = true;
        g.vista = Some(vista(g, true));
    });
    cx.say("moldes");
    cx.until(|g| g.quiet()).await;
    cx.secs(0.6).await;
    cx.with(|g| g.scene = false);
    let edge = cx.mark('F');
    cx.until(move |g| g.world.near(edge, 2.6)).await;
    cx.with(|g| g.mark = None);
    look_out(&cx).await;
    cx.say("fim");
    cx.until(|g| g.quiet()).await;
    cx.secs(1.8).await;
    cx.with(|g| g.draw(Turn::End, 1.4));
}

/// Os comentários da luta. É por eles que se aprende a vencer a Caldeira.
fn boss_talk(cx: &Cx) {
    let at = |x: f32, z: f32| spot(HEART, x, z);
    cx.along(|cx| async move {
        // Depois de uma queda ela espera no centro até a dupla chegar perto.
        loop {
            cx.until(|g| acts(g, |b| b.act == Act::Wait)).await;
            cx.until(|g| {
                let line = at(0., 16.).y;
                let near = g.world.heroes.iter().any(|h| h.at.y > line);
                acts(g, |b| b.act != Act::Wait || b.t > 20.) || near
            })
            .await;
            cx.with(|g| {
                boiler(g, |b| {
                    if b.act == Act::Wait {
                        b.wake(1.2);
                    }
                })
            });
        }
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.act == Act::Drink)).await;
        cx.say("bebendo");
        cx.until(|g| acts(g, |b| b.sips >= 1)).await;
        if cx.with(|g| acts(g, |b| b.grabbed)) {
            return;
        }
        cx.say("bebeu");
        cx.until(|g| acts(g, |b| b.sips >= 2 || b.grabbed)).await;
        if !cx.with(|g| acts(g, |b| b.grabbed)) {
            cx.say("bebeu2");
        }
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.act == Act::Steam && b.steaming))
            .await;
        cx.say("vapor");
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.act == Act::Held)).await;
        cx.shout("presa");
    });
    cx.along(|cx| async move {
        cx.secs(25.).await;
        if cx.with(|g| acts(g, |b| b.arms() > 1 && !b.grabbed)) {
            cx.say("braco");
        }
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.open && b.mouth == MOUTH)).await;
        cx.say("boca");
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.torches)).await;
        cx.say("gira");
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.act == Act::Dizzy && b.lasts > 3.))
            .await;
        cx.say("tonta");
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.arms() == 1)).await;
        cx.say("umBraco");
        cx.with(|g| g.call(&[(Kind::Rat, 8)], &[at(21., 12.)]));
        cx.until(|g| acts(g, |b| b.arms() == 0)).await;
        cx.say("semBraco");
        cx.with(|g| g.call(&[(Kind::Rat, 10)], &[at(13., 12.5), at(29., 12.5)]));
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.act == Act::Panic)).await;
        cx.shout("pane");
    });
}
