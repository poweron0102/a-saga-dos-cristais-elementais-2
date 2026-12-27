//! O roteiro de cada área. Nada na tela diz o que fazer: quem comenta o obstáculo
//! são os dois.
use super::{
    game::{Cx, Game, Hint, Task},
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
    secret(
        cx(GATE),
        &[gem(Gem::Fire)],
        "Canto das raízes",
        "fogo2",
        &[
            "M espanto/apontar: Um cristal de fogo solto! Isso não se acha em qualquer esquina.",
            "R alegre: Achou nessa.",
        ],
    );
    secret(
        cx(QUARRY),
        &[part(Part::Block, 1), part(Part::Plate, 1)],
        "Poço da pedreira",
        "poco",
        &[
            "R sorrisao/comemorar: Eu sabia que valia a pena voltar!",
            "M ironica: Você disse que não valia.",
        ],
    );
    secret(
        cx(SCRAPYARD),
        &[part(Part::Block, 2)],
        "Nicho rachado",
        "bloco2",
        &["R sorrisao/comemorar: Dois blocos inteiros! Isso segura muita pancada."],
    );
    secret(
        cx(GALE),
        &[part(Part::Wheel, 2)],
        "Beirada do passo",
        "rodas2",
        &[
            "R espanto: Duas rodas. Aqui em cima.",
            "M pensativa/dar_de_ombros: O resto do carro foi por ali.",
        ],
    );
    secret(
        cx(GALE),
        &[gem(Gem::Air)],
        "Pedra bamba",
        "ar2",
        &[
            "M alegre: Outro cristal de ar. O vento guardou para mim.",
            "R ironica: E deixou uma pedra tomando conta.",
        ],
    );
    secret(
        cx(CANAL),
        &[gem(Gem::Water)],
        "Ilhota",
        "agua2",
        &["M espanto: Outro de água. O canal devolve o que leva."],
    );
    secret(
        cx(GARAGE),
        &[part(Part::Plate, 2)],
        "Atrás da parede",
        "placa",
        &[
            "R sorrisao/comemorar: Blindagem! Isso vai na frente de quem eu gosto.",
            "M ironica: Da Fornalha.",
            "R tedio: ...Da Fornalha.",
        ],
    );
}

/// Baú de segredo, com a fala de quem achou.
fn secret(
    cx: Cx,
    goods: &[(Good, u32)],
    name: &'static str,
    id: &'static str,
    lines: &'static [&'static str],
) {
    if cx.with(|g| g.kit.secrets.contains(name)) {
        return;
    }
    let spot = if name == "Pedra bamba" { '8' } else { '9' };
    let (at, area) = (cx.mark(spot), cx.1);
    let item = cx.with(|g| g.place(area, at, true, goods, Some(name)));
    cx.along(move |cx| async move {
        cx.taken(item).await;
        cx.say(id, lines);
    });
}

// ---------- 1. Portão da Forja ----------
async fn gate(cx: Cx) {
    let at = |x: f32, z: f32| spot(GATE, x, z);
    let passed = |g: &Game, z: f32| past(g, GATE, z);
    cx.with(|g| g.world.keep_roots = true);
    cx.guard('a', &[(Kind::Automaton, 3)], "1");
    cx.guard('b', &[(Kind::Automaton, 4), (Kind::Thrower, 1)], "34");
    cx.secs(1.2).await;
    cx.say(
        "chegada",
        &[
            "R grito/apontar: Só pra deixar claro: eu vou na frente.",
            "M ironica: Ótimo. Assim você acha as armadilhas primeiro.",
        ],
    );
    cx.along(|cx| async move {
        cx.until(|g| passed(g, 50.)).await;
        cx.say(
            "dormindo",
            &[
                "M pensativa/pensar: Autômatos da guarda. Estão dormindo.",
                "R sorrisao/comemorar: Que bom. Eu sou ótimo em acordar gente.",
            ],
        );
    });
    cx.along(|cx| async move {
        cx.until(|g| g.awake('a')).await;
        cx.with(|g| g.hint(Hint::Melee));
    });
    cx.along(|cx| async move {
        cx.until(|g| g.world.falls.contains_key(&Mode::Spike)).await;
        cx.say(
            "espeto",
            &[
                "M tedio/tedio: Você mirou no espeto?",
                "R confiante: Claro que mirei.",
                "M ironica: Você nem viu o espeto.",
            ],
        );
    });
    cx.along(|cx| async move {
        cx.until(|g| g.world.falls.contains_key(&Mode::Pit)).await;
        cx.say(
            "buraco",
            &["R alegre: Olha só. O buraco faz metade do serviço."],
        );
    });
    cx.secs(2.2).await;
    cx.with(|g| g.hint(Hint::Walk));
    cx.until(|g| g.squad('a') == 0).await;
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
    cx.clue(
        "raizes",
        cut,
        &[
            (
                1.,
                &[
                    "R brava/conversa_brava: O portão virou jardim. Cortar isso vai levar o dia inteiro.",
                    "M pensativa/pensar: Raiz seca. Eu não acenderia nem uma vela perto disso.",
                ],
            ),
            (
                13.,
                &[
                    "R ironica/dar_de_ombros: ...Você anda com uma vela do tamanho do meu braço.",
                    "M confiante: Isso se chama Dardo de Fogo. E eu só estou esperando você pedir.",
                ],
            ),
            (
                18.,
                &["M neutra: Uma faísca numa ponta e ela corre até a outra. Raiz é assim."],
            ),
        ],
    )
    .await;
    cx.until(cut).await;
    if cx.with(|g| g.world.burned) {
        cx.say(
            "queimou",
            &["R grito/susto: Avisa antes!", "M ironica: Avisei."],
        );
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
        cx.say(
            "canto",
            &["M espanto: O fogo foi olhar aquele canto antes da gente."],
        );
    });
    cx.along(|cx| async move {
        cx.until(|g| {
            g.world
                .foes
                .iter()
                .any(|f| f.kind == Kind::Thrower && !f.asleep)
        })
        .await;
        cx.say(
            "pedrada",
            &[
                "R espanto: Aquele ali joga pedra.",
                "M ironica: Então devolve.",
            ],
        );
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
    cx.say(
        "portao1",
        &[
            "R espanto: O portão abriu sozinho.",
            "M ironica: Ou alguém cansou de ouvir a gente bater.",
        ],
    );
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
    cx.say(
        "pedreira",
        &[
            "R espanto: Então foi daqui que saiu a pedra do portão.",
            "M triste: Abriram a montanha e largaram o buraco.",
        ],
    );
    cx.along(move |cx| async move {
        cx.until(move |g| g.world.near(brink, 5.) || !g.world.lies(crystal))
            .await;
        if cx.with(|g| g.world.lies(crystal)) {
            cx.say(
                "corte",
                &[
                    "R tedio/dar_de_ombros: Cadê a estrada?",
                    "M pensativa/pensar: Lá embaixo. Afundou com calçamento e tudo.",
                ],
            );
        }
    });
    cx.until(move |g| {
        let edge = g.world.near(at(23., 38.), 5.) || g.world.near(brink, 4.);
        edge && g.quiet() || !g.world.lies(crystal)
    })
    .await;
    if cx.with(|g| g.world.lies(crystal)) {
        cx.with(|g| g.mark = Some((i, 1.4)));
        cx.say(
            "verde",
            &[
                "M espanto/apontar: Tem uma coisa acesa no fundo da cava.",
                "R alegre: Verde. Coisa verde que brilha é sempre boa.",
                "M ironica: Ou veneno.",
            ],
        );
    }
    cx.taken(crystal).await;
    cx.with(|g| {
        g.mark = None;
        g.kit.book = true;
    });
    cx.say(
        "terra",
        &[
            "M sorrisao/comemorar: Terra! Cavaram a montanha inteira e deixaram a melhor pedra.",
            "R pensativa/dar_de_ombros: E o que ela faz?",
            "M alegre: Vai no lugar do fogo. Ou encostada nele, e os dois viram outra coisa.",
            "R tedio/dar_de_ombros: Outra coisa boa?",
            "M ironica: Outra coisa.",
        ],
    );
    cx.secs(3.).await;
    cx.with(|g| {
        if g.who == RUDEUS && !g.coop {
            g.say("troca", &["M neutra: Me dá um minuto com o livro."]);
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
    cx.clue(
        "degraus",
        move |g| !stuck(g),
        &[
            (
                0.6,
                &[
                    "R brava/conversa_brava: A escada ia até o fundo. Agora acaba no meio.",
                    "M pensativa/apontar: Os degraus estão ali. A terra embaixo deles é que cedeu.",
                ],
            ),
            (
                13.,
                &[
                    "R pensativa/dar_de_ombros: E terra que desceu não sobe.",
                    "M confiante: Não sobe sozinha.",
                ],
            ),
            (
                18.,
                &[
                    "M neutra: O Dardo é o mesmo. Eu só troco o cristal que encosta nele. Sem fogo junto, senão vira lava.",
                ],
            ),
        ],
    )
    .await;
    cx.until(move |g| !stuck(g)).await;
    let shore = at(33., 38.);
    let beside = cx.with(|g| g.world.near(shore, 5.));
    cx.with(|g| {
        g.mark = None;
        g.drop_hint(Hint::Book);
    });
    cx.secs(0.9).await;
    cx.say(
        "subiu",
        &[
            "R espanto: Ela... voltou para o lugar.",
            "M sorrisao/comemorar: Terra fofa obedece. É só chamar.",
        ],
    );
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
            cx.say(
                "bau_do_poco",
                &[
                    "R alegre/apontar: Tem um baú ali no meio.",
                    "M pensativa/pensar: E água em volta. Terra fofa aqui não tem.",
                    "R confiante: Então a gente volta.",
                ],
            );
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
    cx.clue(
        "estrada",
        done,
        &[
            (
                0.6,
                &[
                    "R triste/apontar: Olha a estrada lá embaixo. Inteirinha.",
                    "M pensativa/pensar: Em cima de terra fofa. Igual à escada.",
                ],
            ),
            (
                14.,
                &[
                    "R confiante: Descer eu desço. Do outro lado é que eu não subo.",
                    "M neutra: Então ela é que sobe.",
                ],
            ),
            (20., &["M neutra: Um pedaço de cada vez. É muita estrada."]),
        ],
    )
    .await;
    cx.until(done).await;
    cx.with(|g| g.mark = None);
    cx.secs(0.9).await;
    cx.say(
        "devolvida",
        &[
            "R sorrisao/comemorar: Estrada nova!",
            "M ironica: Velha. Eu só devolvi.",
        ],
    );
    cx.with(|g| g.mark = Some((g.door(), 0.4)));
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
    cx.clue(
        "velha",
        alive,
        &[
            (
                0.4,
                &[
                    "R espanto: Espera. Isso aqui é uma Fornalha das antigas.",
                    "M pensativa/pensar: Isso aqui é ferro-velho.",
                    "R alegre: Ainda tem brasa lá dentro. Só precisa de incentivo.",
                ],
            ),
            (
                13.,
                &[
                    "M ironica: Vai fazer carinho nela ou vai consertar?",
                    "R confiante: Conserto é carinho. Com martelo.",
                ],
            ),
        ],
    )
    .await;
    cx.until(alive).await;
    cx.with(|g| {
        g.mark = None;
        for (p, n) in [(Part::Furnace, 1), (Part::Block, 1), (Part::Wheel, 4)] {
            g.kit.gain(Good::Part(p), n);
        }
        g.kit.plans[0] = parts::cart();
        g.kit.bench = true;
    });
    cx.say(
        "acordou",
        &[
            "R sorrisao/comemorar: Bom dia!",
            "M medo/susto: Rudeus. Ela está olhando pra mim.",
        ],
    );
    cx.secs(2.4).await;
    cx.say(
        "ratos",
        &[
            "M medo: E o chão está se mexendo.",
            "R sorrisao/comemorar: Ratos de corda! Deixa com ela.",
        ],
    );
    cx.secs(1.6).await;
    cx.along(|cx| async move {
        cx.until(|g| g.world.machines.first().is_some_and(|m| m.health() < 0.6))
            .await;
        cx.say(
            "roida",
            &[
                "M brava/apontar: Estão comendo as rodas dela!",
                "R confiante: Então eu ponho de volta. É pra isso que serve martelo.",
            ],
        );
    });
    cx.fight(&[&[(Kind::Rat, 9)], &[(Kind::Rat, 12)]], "2")
        .await;
    cx.secs(0.8).await;
    cx.say(
        "faltacorte",
        &[
            "R sorrisao/comemorar: Viu isso? Passou por cima de tudo!",
            "M ironica: Passou. Só não cortou nada.",
        ],
    );
    let p = cx.mark('i');
    cx.with(|g| g.mark = Some((p, 1.4)));
    let saw = cx.place(p, false, &[part(Part::Saw, 1)]);
    cx.taken(saw).await;
    cx.with(|g| g.mark = None);
    cx.say(
        "serra",
        &[
            "R espanto/apontar: Uma serra! E a frente dela está vazia, coitada.",
            "M tedio/dar_de_ombros: Você está falando de um carrinho.",
        ],
    );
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
    cx.say(
        "ceu",
        &[
            "R alegre: Agora sim. Quando eu chamar, ela cai do céu. Sai de baixo.",
            "M ironica/dar_de_ombros: Do céu. Claro. Por que não do céu?",
        ],
    );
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
    let north = |g: &mut Game| g.world.land.count(rooms::alley(), Tile::Cracked) == 0;
    cx.with(|g| {
        g.teach_summon = false;
        g.mark = Some((at(17., 6.), 0.8));
    });
    cx.clue(
        "beco",
        north,
        &[
            (
                1.2,
                &[
                    "M brava/conversa_brava: Beco sem saída.",
                    "R alegre: Parede rachada não é parede. É porta com preguiça.",
                ],
            ),
            (
                12.,
                &["R confiante: Umas marteladas ou uma serra. O que chegar primeiro."],
            ),
        ],
    )
    .await;
    cx.until(north).await;
    cx.with(|g| {
        g.mark = Some((g.door(), 0.4));
        if !g.kit.secrets.contains("Nicho rachado") {
            g.say(
                "nicho",
                &["M ironica: Tinha outra rachadura dessas perto da entrada, sabia?"],
            );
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
    cx.say(
        "vento",
        &[
            "R grito/conversa_brava: QUE VENTO! NÃO TÔ TE OUVINDO!",
            "M tedio/dar_de_ombros: Eu não falei nada.",
        ],
    );
    cx.along(|cx| async move {
        cx.until(|g| {
            let r = &g.world.heroes[RUDEUS];
            r.airborne && r.ride.is_none() && !past(g, GALE, -4.)
        })
        .await;
        cx.shout(
            "naFrente",
            &["R grito/susto: EU ESTAVA NA FRENTE!", "M ironica: Estava."],
        );
    });
    cx.until(move |g| g.squad('v') == 0 || taken(g)).await;
    cx.with(|g| {
        g.won();
        if !taken(g) {
            g.mark = Some((i, 1.4));
            g.say(
                "pico",
                &[
                    "M espanto/apontar: Ali na ponta. O vento está dando voltas em alguma coisa.",
                    "R medo: É claro que está na ponta.",
                ],
            );
        }
    });
    cx.until(taken).await;
    cx.with(|g| {
        g.mark = None;
        g.back = Some(i - Vec2::X * 1.4);
    });
    cx.say(
        "ar",
        &[
            "M sorrisao/comemorar: Ar! E uma página do Conclave. Chama Sopro.",
            "R pensativa/dar_de_ombros: É igual ao Dardo?",
            "M alegre: É largo. Pega todo mundo que estiver na frente.",
        ],
    );
    cx.along(leaning_rock);
    cx.secs(4.).await;
    cx.with(|g| g.hint(Hint::Book));
    cx.secs(2.5).await;
    cx.say(
        "beirada",
        &[
            "M medo: Rudeus. Tem gente na praça.",
            "R sorrisao/comemorar: Sem parede nenhuma em volta? Coitados.",
        ],
    );
    let drops = |g: &Game| g.world.falls.get(&Mode::Pit).copied().unwrap_or(0);
    let before = cx.with(|g| drops(g));
    cx.along(move |cx| async move {
        cx.until(move |g| drops(g) >= before + 4).await;
        cx.say("voam", &["R espanto: Eles voam!", "M alegre: Só na ida."]);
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
    cx.clue(
        "moinho",
        spun,
        &[
            (
                1.2,
                &[
                    "R pensativa/pensar: O moinho é que puxa o portão. Só que travou.",
                    "M ironica: Tanto vento aqui em cima, e ele escolheu travar.",
                ],
            ),
            (
                12.,
                &["R confiante: Falta um tranco. Um empurrão só, bem na pá."],
            ),
            (
                16.,
                &["M neutra: Um tranco de vento eu sei dar. Vento puro, sem mais nada encostado."],
            ),
        ],
    )
    .await;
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
    cx.say(
        "girou",
        &[
            "R sorrisao/comemorar: Pegou! Olha o portão subindo!",
            "M confiante: Era só pedir com jeito.",
        ],
    );
}

/// Fora do caminho: a pedra alta que tomba e vira passarela até o baú da ilha. É aqui que
/// se descobre a Explosão.
async fn leaning_rock(cx: Cx) {
    let shore = spot(GALE, 14., 25.5);
    let fell = |g: &Game| g.world.land.leans.iter().any(|l| l.since.is_some());
    cx.until(move |g| fell(g) || g.world.near(shore, 4.) && g.quiet())
        .await;
    if !cx.with(|g| fell(g)) {
        cx.say(
            "bamba",
            &[
                "R pensativa/apontar: Aquela pedra está torta para o nosso lado. E rachada no pé.",
                "M ironica: Está só esperando uma desculpa para cair.",
            ],
        );
    }
    cx.along(move |cx| async move {
        cx.secs(14.).await;
        cx.until(move |g| fell(g) || g.world.near(shore, 4.) && g.quiet())
            .await;
        if !cx.with(|g| fell(g)) {
            cx.say(
                "estouro",
                &[
                    "R confiante: Com o martelo era uma pancada só. Se eu chegasse lá.",
                    "M pensativa/pensar: Vento só empurra. Fogo só queima. Agora, os dois no mesmo Dardo...",
                    "R sorrisao/comemorar: Faz barulho?",
                ],
            );
        }
    });
    cx.until(move |g| fell(g)).await;
    cx.secs(1.8).await;
    cx.say(
        "tombou",
        &[
            "R sorrisao/comemorar: Virou ponte!",
            "M confiante: Exatamente como eu planejei.",
            "R ironica: Você fechou os olhos.",
        ],
    );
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
        cx.say(
            "bobina",
            &[
                "R pensativa/pensar: Porta de bobina. Sem raio, ela não abre.",
                "M ironica: Raio eu não faço.",
                "R confiante: Eu faço. Quando achar uma bobina.",
            ],
        );
        cx.with(|g| g.kit.seen.insert("Porta de bobina".into()));
    });
    cx.secs(1.6).await;
    cx.say(
        "fundo",
        &[
            "R triste: Fundo. E armadura não boia.",
            "M ironica: Você também não.",
        ],
    );
    cx.until(|g| g.quiet()).await;
    cx.secs(0.8).await;
    if cx.with(|g| g.world.lies(crystal)) {
        cx.with(|g| g.mark = Some((i, 1.4)));
        cx.say(
            "escuta",
            &[
                "M pensativa/pensar: Escuta. Esse barulho não é do canal.",
                "R neutra: Água caindo. Ali pro lado do mato.",
            ],
        );
    }
    cx.taken(crystal).await;
    cx.with(|g| g.mark = None);
    cx.say(
        "quatro",
        &[
            "M sorrisao/comemorar: Água, direto da nascente. Com essa são os quatro!",
            "R alegre: Fogo, terra, ar e água. E agora?",
            "M piscadela: Agora eu misturo.",
        ],
    );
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
                cx.say("gelo", &["M neutra: Anda. Gelo não espera ninguém."]);
            }
            Some(Crossing::Roots) => cx.say(
                "raiz",
                &[
                    "R medo/dar_de_ombros: Essa ponte está viva?",
                    "M ironica: Um pouco.",
                ],
            ),
            _ => {}
        }
    });
    cx.along(|cx| async move {
        cx.until(|g| {
            let r = &g.world.heroes[RUDEUS];
            r.airborne && r.ride.is_none() && r.at.y < at(0., 36.).y
        })
        .await;
        cx.shout(
            "voou",
            &["R grito/susto: AAAAAH!", "M alegre/comemorar: Funcionou!"],
        );
    });
    cx.clue(
        "rio",
        crossed,
        &[
            (
                9.,
                &[
                    "R tedio/dar_de_ombros: Dá pra endurecer um rio?",
                    "M ironica: Dá pra fazer coisa pior com um rio. Eu só preciso de um jeito mais largo de jogar.",
                ],
            ),
            (
                24.,
                &[
                    "M neutra: Água e vento, no mesmo sopro... isso esfria.",
                    "R espanto/dar_de_ombros: Esfria quanto?",
                    "M ironica: Uns dez segundos de \"quanto\".",
                ],
            ),
            (
                40.,
                &["M neutra: Ou terra molhada. Raiz também segura gente em cima de um rio."],
            ),
        ],
    )
    .await;
    cx.until(crossed).await;
    cx.until(|g| g.squad('n') == 0).await;
    cx.with(|g| {
        g.won();
        g.back = Some(at(18., 21.));
    });
    cx.secs(0.8).await;
    cx.say(
        "doOutroLado",
        &[
            "M triste: Chegou mais gente. Do outro lado.",
            "R alegre: Autômato não nada. Estamos salvos.",
        ],
    );
    let drowned = |g: &Game| g.world.falls.get(&Mode::River).copied().unwrap_or(0);
    let before = cx.with(|g| drowned(g));
    cx.along(move |cx| async move {
        cx.secs(7.).await;
        if cx.with(|g| drowned(g)) > before {
            return;
        }
        cx.say(
            "isca",
            &[
                "R ironica: Eles ficam ali parados, olhando. Faz uma ponte pra eles.",
                "M tedio/dar_de_ombros: Por que eu faria... ah.",
            ],
        );
        cx.until(move |g| {
            drowned(g) > before
                || g.world.foes.iter().any(|f| {
                    let c = g.world.land.cell(f.at);
                    c.is_some_and(|c| c.tile == Tile::River)
                })
        })
        .await;
        cx.secs(0.5).await;
        cx.shout("derrete", &["R grito/apontar: Agora! Esquenta!"]);
    });
    cx.along(move |cx| async move {
        cx.until(move |g| drowned(g) >= before + 3).await;
        cx.say(
            "assustadora",
            &["R medo: Você é assustadora.", "M alegre: Obrigada."],
        );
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
    cx.say(
        "onda",
        &[
            "M espanto/apontar: Uma página do Conclave! Magia que sai para todos os lados.",
            "R pensativa/dar_de_ombros: Inclusive para o meu?",
            "M ironica: Principalmente.",
        ],
    );
    cx.with(|g| g.mark = Some((g.door(), 0.4)));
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
        cx.say(
            "longe",
            &[
                "R espanto: Tá vendo aquele baú?",
                "M pensativa/pensar: Estou vendo o buraco na frente dele.",
                "R alegre: Com um empurrão bem forte...",
                "M ironica: Um dia. Hoje não.",
            ],
        );
        cx.with(|g| g.kit.seen.insert("Baú do outro lado".into()));
    });
    cx.taken(chest).await;
    cx.with(|g| g.mark = None);
    cx.say(
        "bancos",
        &[
            "R sorrisao/comemorar: Um banco! De couro! Com mola!",
            "M neutra: São dois.",
            "R espanto: ...O outro é de carona.",
            "M ironica: Eu não vou a pé atrás dessa coisa.",
        ],
    );
    cx.secs(2.5).await;
    cx.with(|g| g.hint(Hint::Bench));
    let ready = |g: &mut Game| g.kit.built(&[Part::Driver, Part::Rider]).is_some();
    cx.clue(
        "semBanco",
        ready,
        &[
            (
                22.,
                &[
                    "M brava/conversa_brava: Você colocou um lugar pra mim, não colocou?",
                    "R tedio: Estou pensando onde.",
                ],
            ),
            (
                30.,
                &["R neutra: Cada um no seu banco, em cima do carro. Não tem segredo."],
            ),
        ],
    )
    .await;
    cx.until(ready).await;
    cx.with(|g| {
        g.drop_hint(Hint::Bench);
        g.world.open(Tile::Hatch, rooms::bounds(GARAGE));
        g.teach_summon = true;
    });
    cx.say(
        "sobe",
        &[
            "R alegre: Banco do piloto, banco de carona. Sobe.",
            "M pensativa/dar_de_ombros: Isso tem cinto?",
            "R espanto/dar_de_ombros: O que é cinto?",
        ],
    );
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
    cx.say(
        "horda",
        &[
            "M medo: Rudeus. Conta comigo: um, dois, três...",
            "R grito/apontar: Para de contar e acende alguma coisa!",
        ],
    );
    cx.along(|cx| async move {
        cx.secs(9.).await;
        if cx.with(|g| g.world.machines.iter().all(|m| m.effect.is_none())) {
            cx.say(
                "tempera",
                &[
                    "M alegre/dar_de_ombros: Posso esquentar essa serra?",
                    "R alegre: Pode. Só não esquenta o volante.",
                ],
            );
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
        cx.shout(
            "voo",
            &[
                "R grito/susto: AAAAAH! VOCÊ PODIA TER AVISADO!",
                "M sorrisao/comemorar: Eu disse \"confia\"!",
            ],
        );
    });
    cx.clue(
        "ponte",
        lowered,
        &[
            (
                1.5,
                &[
                    "R brava/conversa_brava: A alavanca da ponte ficou do lado de lá. Genial.",
                    "M alegre: Fica ali na beirada.",
                    "R tedio/dar_de_ombros: Por quê?",
                    "M ironica: Confia.",
                ],
            ),
            (
                16.,
                &[
                    "M neutra: Só preciso de vento. Vento puro, sem nada mais encostado nele.",
                    "R triste: E eu preciso saber pra quê.",
                ],
            ),
            (
                22.,
                &[
                    "R brava/conversa_brava: Se eu abaixar o escudo, até uma brisa sua me derruba.",
                    "M ironica: É mais ou menos esse o plano.",
                ],
            ),
        ],
    )
    .await;
    cx.until(lowered).await;
    cx.say(
        "baixou",
        &["R alegre: Pronto. Agora passa todo mundo. Inclusive as rodas."],
    );
    // A porta de carga: quem a abre é o peso do carro com os dois dentro.
    let dock = at(18., -2.6);
    cx.with(|g| {
        g.mind.errand = None;
        g.mark = Some((dock, 1.6));
    });
    cx.along(move |cx| async move {
        cx.until(move |g| g.world.near(dock, 2.2)).await;
        if cx.with(|g| g.rider_casts()) {
            return;
        }
        cx.say(
            "peso",
            &[
                "R brava/conversa_brava: Placa de carga. Comigo em cima, nem se mexe.",
                "M ironica: E olha que você se esforça.",
                "R alegre: Ela quer um carro. Com a gente dentro.",
            ],
        );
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
    cx.say(
        "carga",
        &[
            "R sorrisao/comemorar: Aí! Peso suficiente.",
            "M brava: Fale por você.",
        ],
    );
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
        g.who = RUDEUS;
        g.ghost = None;
        g.music = None;
        g.hush();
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
    cx.say(
        "trovao",
        &[
            "M pensativa/dar_de_ombros: Isso foi um trovão?",
            "R neutra: Estamos embaixo da terra.",
        ],
    );
    let mouth = spot(CHASE, 10., rooms::LONG as f32 + 1.);
    cx.until(move |g| g.world.heroes[RUDEUS].at.y < mouth.y - 10.5)
        .await;
    cx.with(|g| {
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
            cx.until(behind(stops[0].y - 30.)).await;
            cx.say(
                "olhos",
                &[
                    "R grito/apontar: Eu olho pra frente, você olha pra trás!",
                    "M grito/susto: Atrás está PIOR!",
                ],
            );
            // Na terra fofa, a Mine é quem abre o caminho.
            cx.until(behind(soft + 9.)).await;
            cx.shout(
                "afundou",
                &[
                    "R grito/susto: A pista afundou ali!",
                    "M confiante: É terra fofa. Dirige que eu ergo!",
                ],
            );
            cx.until(behind(wall + 9.)).await;
            cx.shout(
                "parede",
                &[
                    "M grito/susto: Rudeus, parede. Rudeus. PAREDE!",
                    "R sorrisao/comemorar: É das rachadas!",
                ],
            );
            cx.until(behind(wall - 12.)).await;
            cx.say(
                "sorrindo",
                &[
                    "M medo: Ela está sorrindo.",
                    "R pensativa/pensar: Máquina não sorri.",
                    "M grito/susto: ESSA ESTÁ.",
                ],
            );
            cx.until(behind(stops[2].y - 8.)).await;
            cx.say(
                "atalho",
                &[
                    "R alegre: Conheço um atalho!",
                    "M grito/conversa_brava: Você nunca veio aqui!",
                ],
            );
        }
    });
    cx.along(|cx| async move {
        cx.until(|g| g.world.boiler.as_ref().is_some_and(|b| b.open))
            .await;
        cx.shout(
            "bocaFuga",
            &[
                "R medo/dar_de_ombros: O que ela está fazendo?",
                "M grito/susto: Abrindo a boca!",
                "R grito/conversa_brava: E você vai deixar?",
            ],
        );
    });
    cx.along(|cx| async move {
        cx.until(|g| {
            let c = g.world.boiler.as_ref().and_then(|b| b.chase);
            c.is_some_and(|c| c.choked > 0)
        })
        .await;
        cx.shout("engoliu", &["M sorrisao/comemorar: Engoliu essa!"]);
    });
    cx.along(|cx| async move {
        cx.until(|g| {
            let hurt = |b: &Boiler| b.chase.is_some() && b.dents(&g.world) > 0.45;
            g.world.boiler.as_ref().is_some_and(hurt)
        })
        .await;
        cx.shout(
            "rachou",
            &[
                "M alegre: A placa dela está rachando!",
                "R grito/apontar: Então continua! Vai fazer falta depois!",
            ],
        );
        cx.until(|g| {
            g.world
                .boiler
                .as_ref()
                .is_some_and(|b| b.dents(&g.world) >= 1.)
        })
        .await;
        cx.shout("semPlaca", &["M sorrisao/comemorar: A placa caiu inteira!"]);
    });
    cx.shout("segura", &["R grito/susto: SEGURA!"]);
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
                g.say(
                    "conserto",
                    &[
                        "R grito/apontar: Segura o volante!",
                        "M grito/susto: Eu?!",
                        "R alegre: Só enquanto eu martelo!",
                    ],
                );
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
    cx.shout("porta", &["R grito/susto: PORTA, PORTA, PORTA!"]);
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
    cx.say(
        "trancou",
        &["R alegre: A porta segurou.", "M triste: Por enquanto."],
    );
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
    cx.say(
        "trancou",
        &["R alegre: A porta segurou.", "M triste: Por enquanto."],
    );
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
    cx.say(
        "minuto",
        &[
            "R neutra: Ela vai derrubar isso. A gente tem um minuto.",
            "M confiante: Então arruma essa lata. E eu arrumo o livro.",
        ],
    );
    cx.with(|g| g.mark = Some((supply, 1.)));
    cx.taken(chest).await;
    cx.with(|g| {
        g.mark = None;
        g.hint_for(Hint::Bench, Hint::Book);
    });
    cx.secs(15.).await;
    cx.with(|g| knock(g, 0.6));
    cx.say("vem", &["M medo: Rudeus.", "R neutra: Eu ouvi."]);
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
        g.show_title("Guardião da Antecâmara", "Autômato Caldeira", true);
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
    cx.say(
        "dentro",
        &["M triste/triste: Tinha uma coisa acesa dentro dela."],
    );
    cx.taken(heart).await;
    cx.with(|g| g.mark = None);
    cx.say(
        "relicario",
        &[
            "R espanto: É um coração de máquina.",
            "M neutra: É um cofre de magia. Cabe uma inteira aqui dentro.",
            "R alegre: Então as duas coisas funcionam juntas.",
            "M piscadela: Não conta pra ninguém.",
        ],
    );
    cx.until(|g| g.quiet()).await;
    cx.with(|g| {
        unlock(g, HEART);
        g.mark = Some((g.door(), 0.4));
        g.last_room = true;
    });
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
        cx.say(
            "bebendo",
            &[
                "R espanto/dar_de_ombros: A mão dela virou um canudo?",
                "M pensativa/pensar: É uma caldeira. Sem água, ela derrete.",
                "R grito/apontar: E a outra mão solta vapor! Vem pelo lado do canudo!",
            ],
        );
        cx.until(|g| acts(g, |b| b.sips >= 1)).await;
        if cx.with(|g| acts(g, |b| b.grabbed)) {
            return;
        }
        cx.say(
            "bebeu",
            &[
                "R triste: Bebeu tudo e ficou mais brava.",
                "M confiante: Então, na próxima, ela não tira o braço de lá.",
            ],
        );
        cx.until(|g| acts(g, |b| b.sips >= 2 || b.grabbed)).await;
        if !cx.with(|g| acts(g, |b| b.grabbed)) {
            cx.say(
                "bebeu2",
                &["M confiante: Já fiz um rio inteiro virar chão hoje. Um braço é fácil."],
            );
        }
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.act == Act::Steam && b.steaming))
            .await;
        cx.say(
            "vapor",
            &[
                "R grito/susto: Isso atravessou a sala inteira!",
                "M neutra: É a água que ela bebeu. Quando os dentes ficarem azuis, sai da frente.",
            ],
        );
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.act == Act::Held)).await;
        cx.shout(
            "presa",
            &["M grito/apontar: Prendi! O braço, Rudeus, o braço!"],
        );
    });
    cx.along(|cx| async move {
        cx.secs(25.).await;
        if cx.with(|g| acts(g, |b| b.arms() > 1 && !b.grabbed)) {
            cx.say(
                "braco",
                &["R brava/conversa_brava: Esse braço é duro demais. Não faz nem cócega."],
            );
        }
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.open && b.mouth == MOUTH)).await;
        cx.say(
            "boca",
            &["M ironica/dar_de_ombros: Ela abriu a boca. Isso é falta de educação ou convite?"],
        );
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.torches)).await;
        cx.say(
            "gira",
            &[
                "M medo: Ela virou um pião de fogo!",
                "R confiante: Pião tonto é pião parado. Deixa ela bater num pilar.",
            ],
        );
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.act == Act::Dizzy && b.lasts > 3.))
            .await;
        cx.say(
            "tonta",
            &["R sorrisao/comemorar: Bateu a cabeça! A Fornalha está à mostra!"],
        );
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.arms() == 1)).await;
        cx.say(
            "umBraco",
            &[
                "R sorrisao/comemorar: Um já foi! Olha ela, pulando de uma mão só!",
                "M neutra: Ela tem outra. E o vapor agora sai pelo ombro.",
            ],
        );
        cx.with(|g| g.call(&[(Kind::Rat, 8)], &[at(21., 12.)]));
        cx.until(|g| acts(g, |b| b.arms() == 0)).await;
        cx.say(
            "semBraco",
            &[
                "M alegre: Sem braço ela não bebe. Acabou o vapor!",
                "R grito/susto: Então por que ela está GIRANDO?",
            ],
        );
        cx.with(|g| g.call(&[(Kind::Rat, 10)], &[at(13., 12.5), at(29., 12.5)]));
    });
    cx.along(|cx| async move {
        cx.until(|g| acts(g, |b| b.act == Act::Panic)).await;
        cx.shout("pane", &["R grito/susto: Ela vai explodir! CORRE!"]);
    });
}

#[cfg(test)]
mod tests {
    use crate::game::visuals::mine;

    /// Toda fala pede um rosto e um gesto que o modelo tem.
    #[test]
    fn falas_usam_rostos_e_gestos_que_existem() {
        let mut lines = 0;
        for piece in include_str!("script.rs").split('"') {
            let Some(rest) = piece.strip_prefix("R ").or(piece.strip_prefix("M ")) else {
                continue;
            };
            let Some((tone, _)) = rest.split_once(": ") else {
                continue;
            };
            let (mood, act) = tone.split_once('/').unwrap_or((tone, "conversa"));
            mine::face::mood(mood);
            mine::clip(act);
            lines += 1;
        }
        assert!(lines > 150, "{lines}");
    }
}
