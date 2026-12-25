//! O roteiro de cada sala. Nada na tela diz o que fazer: quem comenta o obstáculo
//! são os dois.
use super::{
    game::{Cx, Game, Hint, Task, Turn},
    kit::Good,
    sculpt::MARGIN,
};
use crate::game::rules::{
    Cue, Kind, MINE, Mode, Phase, RUDEUS,
    boiler::{Act, Boiler, MOUTH},
    land::{CELL, Crossing, Tile},
    parts::{self, Part},
    spell::{Form, Gem, Rune},
};
use bevy::prelude::*;

/// Ponto em blocos da área de jogo, na medida das regras.
fn at(x: f32, z: f32) -> Vec2 {
    (Vec2::new(x, z) + MARGIN as f32) * CELL
}
/// Alguém da dupla já passou desta linha, indo para o norte?
fn passed(g: &Game, z: f32) -> bool {
    let line = at(0., z).y;
    g.world
        .heroes
        .iter()
        .any(|h| h.able() && h.sinking <= 0. && h.at.y < line)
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
        0 => Box::pin(gate(cx)),
        1 => Box::pin(scrapyard(cx)),
        2 => Box::pin(canal(cx)),
        3 => Box::pin(garage(cx)),
        4 => Box::pin(chase(cx)),
        super::rooms::BENCH_ROOM => Box::pin(super::bench::script(cx)),
        _ => Box::pin(heart(cx)),
    }
}

/// Baú de segredo, com a fala de quem achou.
fn secret(
    cx: &Cx,
    goods: &[(Good, u32)],
    name: &'static str,
    id: &'static str,
    lines: &'static [&'static str],
) {
    let item = cx.with(|g| g.place(g.world.land.mark('9'), true, goods, Some(name)));
    cx.along(move |cx| async move {
        cx.taken(item).await;
        cx.say(id, lines);
    });
}

// ---------- 1. Portão da Forja ----------
async fn gate(cx: Cx) {
    secret(
        &cx,
        &[gem(Gem::Fire)],
        "Canto das raízes",
        "fogo2",
        &[
            "M espanto/apontar: Um cristal de fogo solto! Isso não se acha em qualquer esquina.",
            "R alegre: Achou nessa.",
        ],
    );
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
        g.world.land.count(Tile::Root)
    });
    let cut = move |g: &mut Game| g.world.burned || g.world.land.count(Tile::Root) + 4 < whole;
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
        g.world.open('G');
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

// ---------- 2. O ferro-velho ----------
async fn scrapyard(cx: Cx) {
    secret(
        &cx,
        &[part(Part::Block, 2)],
        "Nicho rachado",
        "bloco2",
        &["R sorrisao/comemorar: Dois blocos inteiros! Isso segura muita pancada."],
    );
    let spot = cx.mark('X');
    let old = cx.with(|g| {
        let id = g.world.leave(&parts::cart(), spot, 0.25, 0);
        g.mark = Some((spot, 1.6));
        id
    });
    let alive = move |g: &mut Game| g.world.machine(old).is_none_or(|m| m.phase == Phase::Live);
    cx.until(move |g| g.world.near(spot, 7.)).await;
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
    let saw = cx.with(|g| {
        let p = g.world.land.mark('i');
        g.mark = Some((p, 1.4));
        g.place(p, false, &[part(Part::Saw, 1)], None)
    });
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
        g.world.open('G');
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
    let north = |g: &mut Game| {
        let line = at(0., 8.).y;
        let land = &g.world.land;
        !(0..land.cells.len()).any(|i| land.cells[i].tile == Tile::Cracked && land.spot(i).y < line)
    };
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

// ---------- 3. O canal ----------
async fn canal(cx: Cx) {
    secret(
        &cx,
        &[gem(Gem::Water)],
        "Ilhota",
        "agua2",
        &["M espanto: Outro de água. O canal devolve o que leva."],
    );
    let i = cx.mark('i');
    let crystals = cx.with(|g| {
        g.place(g.world.land.mark('8'), true, &[], None);
        [
            (gem(Gem::Water), -1.8),
            (gem(Gem::Earth), -0.6),
            (gem(Gem::Air), 0.6),
            (form(Form::Breath), 1.8),
        ]
        .map(|(good, dx)| g.place(i + Vec2::X * dx, false, &[good], None))
    });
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
    cx.with(|g| g.mark = Some((i, 1.4)));
    cx.until(move |g| crystals.iter().any(|c| !g.world.lies(*c)))
        .await;
    cx.with(|g| g.mark = None);
    cx.until(move |g| crystals.iter().all(|c| !g.world.lies(*c)))
        .await;
    cx.with(|g| g.kit.book = true);
    cx.say(
        "quatro",
        &[
            "M espanto: Água, terra e ar. Quem larga isso no chão?",
            "R ironica: Quem saiu correndo.",
            "M alegre: Com o meu fogo são os quatro. E quando dois encostam na mesma magia, viram outra coisa.",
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
    let crossed = |g: &mut Game| passed(g, 30.);
    cx.along(|cx| async move {
        cx.until(|g| g.world.land.cells.iter().any(|c| c.over.is_some()))
            .await;
        let kind = cx.with(|g| {
            let mut all = g.world.land.cells.iter().filter_map(|c| c.over);
            all.next().map(|o| o.kind)
        });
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
    let page = cx.with(|g| {
        let p = g.world.land.mark('5');
        g.mark = Some((p, 1.));
        g.world.open('G');
        g.place(p, true, &[form(Form::Wave)], None)
    });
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

// ---------- 4. A garagem ----------
async fn garage(cx: Cx) {
    secret(
        &cx,
        &[part(Part::Plate, 2)],
        "Atrás da parede",
        "placa",
        &[
            "R sorrisao/comemorar: Blindagem! Isso vai na frente de quem eu gosto.",
            "M ironica: Da Fornalha.",
            "R tedio: ...Da Fornalha.",
        ],
    );
    let chest = cx.with(|g| {
        g.place(g.world.land.mark('7'), true, &[], None);
        let p = g.world.land.mark('i');
        g.mark = Some((p, 1.));
        let goods = [
            part(Part::Driver, 1),
            part(Part::Rider, 1),
            part(Part::Block, 1),
        ];
        g.place(p, true, &goods, None)
    });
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
        g.world.open('H');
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
    cx.with(|g| {
        g.mind.errand = None;
        g.together = true;
        g.mark = Some((g.door(), 0.4));
    });
    cx.until(|g| passed(g, 7.) && !g.rider_casts()).await;
    cx.say(
        "ape",
        &[
            "R brava/conversa_brava: Esse corredor não acaba nunca. A pé, eu não vou.",
            "M ironica: Nem eu. Traz o carro.",
        ],
    );
}

// ---------- 5. Corre ----------
/// Põe a dupla no carro e a Caldeira atrás, no ponto em que a fuga recomeça.
fn set_off(g: &mut Game, from: Vec2) -> u32 {
    if let Some(mut b) = g.world.boiler.take() {
        b.leave(&mut g.world);
    }
    let w = &mut g.world;
    w.foes.retain(|f| f.kind == Kind::Barrel);
    w.notices.clear();
    w.arrivals.clear();
    w.casts.clear();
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
    if let Some(m) = w.machine_mut(car) {
        m.rush = 1.2;
    }
    let mut b = Boiler::new(w, from + Vec2::Y * 10.5, 0.);
    b.pursue(car);
    w.boiler = Some(b);
    w.cues.clear();
    car
}

async fn chase(cx: Cx) {
    let stops = cx.with(|g| {
        let mut all: Vec<Vec2> = g.world.land.all('V').to_vec();
        all.sort_by(|a, b| b.y.total_cmp(&a.y));
        g.music = Some("chefe");
        set_off(g, all[0]);
        all
    });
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
            cx.until(behind(stops[1].y + 27.)).await;
            cx.shout(
                "parede",
                &[
                    "M grito/susto: Rudeus, parede. Rudeus. PAREDE!",
                    "R sorrisao/comemorar: É das rachadas!",
                ],
            );
            cx.until(behind(stops[1].y - 12.)).await;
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
    cx.secs(0.5).await;
    cx.say(
        "segura",
        &[
            "M pensativa/dar_de_ombros: Isso foi um trovão?",
            "R neutra: Estamos embaixo da terra.",
            "M medo: ...",
            "R grito/susto: SEGURA!",
        ],
    );
    cx.with(|g| {
        g.hint(Hint::Flee);
        g.sound("rugido", 0.8);
    });
    let mut stop = 0;
    let mut hatched: Vec<Vec2> = vec![];
    let end = at(0., 8.).y;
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
                for i in 0..16 {
                    g.world.after(0.2 + i as f32 * 0.09, |w| {
                        if let Some(id) = w.heroes[RUDEUS].ride {
                            w.mend(id);
                        }
                    });
                }
            }
            for p in g.world.land.all('1').to_vec() {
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
                .filter(|f| f.limb.is_none() && !f.dead && f.at.y > line)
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
    cx.with(|g| g.draw(Turn::Enter(5), 0.45));
}

// ---------- 6. Coração da Forja ----------
fn boiler<R>(g: &mut Game, f: impl FnOnce(&mut Boiler) -> R) -> Option<R> {
    g.world.boiler.as_mut().map(f)
}
fn acts(g: &Game, f: impl FnOnce(&Boiler) -> bool) -> bool {
    g.world.boiler.as_ref().is_some_and(f)
}

fn knock(g: &mut Game, hard: f32) {
    let p = g.world.ground(at(21., 40.), 0.6);
    g.world.cue(Cue::Dust(p, hard));
    g.world.cue(Cue::Stomp(p, hard));
}

async fn heart(cx: Cx) {
    let chest = cx.with(|g| {
        let p = g.world.land.mark('5');
        let goods = [part(Part::Saw, 1), part(Part::Plate, 1)];
        g.place(p, true, &goods, None)
    });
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
    cx.with(|g| g.mark = Some((g.world.land.mark('5'), 1.)));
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
    cx.with(|g| {
        let first =
            (0..g.world.land.cells.len()).find(|&i| g.world.land.cells[i].tile == Tile::Cracked);
        if let Some(i) = first {
            g.world.crumble(i);
        }
        let p = g.world.ground(at(21., 41.5), 1.);
        g.world.cue(Cue::Boom {
            at: p,
            r: 3.,
            effect: None,
        });
        g.sound("rugido", 0.9);
        g.music = Some("chefe");
        let from = g.world.land.mark('B');
        g.world.boiler = Some(Boiler::new(&mut g.world, from, 0.));
    });
    let center = cx.mark('C');
    cx.until(move |g| {
        boiler(g, |b| {
            b.at.y -= 3.4 * crate::game::rules::TICK;
            b.pace = 3.4;
            b.at.y < center.y
        })
        .unwrap()
    })
    .await;
    cx.with(|g| {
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
    let heart = cx.with(|g| {
        g.hush();
        g.sound("vitoria", 0.7);
        let (low, high) = (at(10., 13.), at(32., 34.));
        let p = g.world.boiler.as_ref().unwrap().at.clamp(low, high);
        g.mark = Some((p, 1.4));
        g.place(p, false, &[part(Part::Reliquary, 1)], None)
    });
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
        g.world.open('G');
        g.mark = Some((g.door(), 0.4));
        g.last_room = true;
    });
}

/// Os comentários da luta. É por eles que se aprende a vencer a Caldeira.
fn boss_talk(cx: &Cx) {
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
                "R alegre: E pra beber ela enfia o braço no canal...",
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
        cx.until(|g| acts(g, |b| b.act == Act::Steam && b.jet))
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
                "M neutra: Ela tem outra. E continua com sede.",
            ],
        );
        cx.with(|g| g.call(&[(Kind::Rat, 8)], &[at(21., 12.)]));
        cx.until(|g| acts(g, |b| b.arms() == 0)).await;
        cx.say(
            "semBraco",
            &[
                "M alegre: Sem braço ela não anda, e não bebe.",
                "R grito/apontar: E sem beber, ela esquenta. Olha a Fornalha!",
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
