//! O que acontece na cidade: a chegada da dupla e as três missões de antes do primeiro
//! Veio. Os passos e as falas estão em `docs/HISTORIA.md`. Cada missão começa do ponto em
//! que o save parou.
use super::{CELLAR, TAVERN, TOWN, park};
use crate::game::{
    prologue::{
        cutscene::{Anchor, Lens, Piece, Thing, talk_over},
        folk::{self, REACH, SOUP, Soul},
        game::{Cx, Game, Stand, Turn},
        kit::{Good, Sketch, Step},
        rooms::spot,
    },
    rules::{
        MINE, RUDEUS, TICK,
        land::CELL,
        parts::Part,
        spell::{Gem, Rune},
    },
};
use bevy::prelude::*;

/// Por quantos segundos a sopa chega quente. A pé dá, para quem não se perde.
pub const WARM: f32 = 58.;

type Shots<'a> = &'a [Option<Lens>];

// ---------- o palco ----------
/// Uma cena num canto da cidade. Os lugares são em blocos da sala, e a altura conta do chão
/// dela ali.
struct Set<'a> {
    cx: &'a Cx,
    room: usize,
    floor: f32,
}

impl<'a> Set<'a> {
    fn new(cx: &'a Cx, room: usize, at: (f32, f32)) -> Self {
        let floor = cx.with(|g| g.world.land.floor(spot(room, at.0, at.1), 99.));
        Self { cx, room, floor }
    }
    fn p(&self, (x, h, z): (f32, f32, f32)) -> Vec3 {
        let p = spot(self.room, x, z);
        Vec3::new(p.x, self.floor + h * CELL, p.y)
    }
    fn lens(&self, eye: (f32, f32, f32), to: (f32, f32, f32), fov: f32) -> Lens {
        Lens::on(Anchor::Spot, self.p(eye), self.p(to), fov)
    }
    fn shoot(&self, l: Lens) {
        self.cx.with(|g| g.film(l));
    }
    async fn say(&self, id: &str, shots: Shots<'_>) {
        talk_over(self.cx, id, shots, |_| ()).await;
    }
    /// A dupla já aparece nestes lugares, virada para `look`.
    fn duo(&self, posts: [(f32, f32); 2], look: (f32, f32)) {
        let room = self.room;
        self.cx.with(|g| {
            let posts = posts.map(|(x, z)| spot(room, x, z));
            let look = spot(room, look.0, look.1);
            for (i, p) in posts.into_iter().enumerate() {
                let floor = g.world.land.floor(p, 99.);
                g.world.heroes[i].place(p, floor);
                g.world.heroes[i].dir = (look - p).normalize_or(Vec2::NEG_Y);
            }
            g.stand = Some(Stand {
                posts,
                look,
                hurry: false,
                t: 0.,
            });
        });
    }
    /// Um morador já aparece neste lugar.
    fn puts(&self, soul: Soul, at: (f32, f32), look: (f32, f32)) {
        let room = self.room;
        self.cx.with(|g| {
            let (at, look) = (spot(room, at.0, at.1), spot(room, look.0, look.1));
            g.bring(soul, room, at, look);
        });
    }
}

/// A cena começa: ninguém anda, e quem está no carro desce.
fn open(g: &mut Game) {
    g.scene = true;
    g.clear_hints();
    (g.mark, g.ghost) = (None, None);
    g.mind.request = None;
    for i in [RUDEUS, MINE] {
        g.world.dismount(i);
        let h = &mut g.world.heroes[i];
        (h.down, h.guard) = (0., false);
    }
}
/// E acaba. A câmera desliza de volta para a do jogo.
fn close(g: &mut Game) {
    (g.scene, g.haul, g.stand, g.lens, g.sat) = (false, None, None, None, None);
    g.grasp = default();
    g.pieces.clear();
    g.chatting = None;
}

/// Máquina parada em cima de alguém, ou na frente da câmera, vai para o lado. Os dois
/// últimos pontos do palco são o de fora da dupla e a câmera.
fn make_way(g: &mut Game, stage: [Vec2; 4]) {
    let [who, near, far, eye] = stage;
    let middle = (who + far) / 2.;
    // Quanto um ponto se afasta da conversa: das pessoas e do que a câmera vê.
    let gap = |p: Vec2| {
        let seen = (0..=8).map(|k| eye.lerp(middle, k as f32 / 8.));
        let all = seen.chain([who, near, far]);
        all.map(|q| q.distance(p)).fold(f32::MAX, f32::min)
    };
    let cars = g.world.machines.iter();
    let cars = cars.filter(|m| gap(m.at) < m.radius + 0.9);
    for (id, r, angle) in cars.map(|m| (m.id, m.radius, m.angle)).collect::<Vec<_>>() {
        let land = &g.world.land;
        let y = land.floor(middle, 99.);
        // Um lugar plano, com folga para o carro inteiro.
        let fits = |p: Vec2| {
            (-3..=3).all(|i| {
                (-3..=3).all(|j| {
                    let q = p + Vec2::new(i as f32, j as f32) * r / 3.;
                    land.find(q)
                        .is_some_and(|k| land.walkable(k) && (land.floor(q, 99.) - y).abs() < 0.3)
                })
            })
        };
        let rings = (0..8).flat_map(|d| (0..16).map(move |k| (3.5 + d as f32 * 0.7, k)));
        let free = rings
            .map(|(d, k)| middle + Vec2::from_angle(k as f32 * 0.393) * d)
            .find(|p| gap(*p) > r + 1. && fits(*p));
        if let Some(p) = free {
            g.world.ready_car(id, p, angle);
        }
    }
}

/// O morador faz isto parado, com esta cara.
fn poses(g: &mut Game, soul: Soul, pose: &'static str, mood: &'static str) {
    if let Some(p) = g.person(soul) {
        (p.pose, p.mood) = (pose, mood);
    }
}

/// Uma conversa com quem dá a missão: os três lado a lado, um pouco virados para a câmera.
/// `at` é onde o morador fica, `yaw` é de que lado se filma, e `side` diz se a dupla está à
/// esquerda dele na tela, com -1, ou à direita, com 1.
async fn meet(cx: &Cx, id: &str, who: Soul, room: usize, at: (f32, f32), yaw: f32, side: f32) {
    cx.with(open);
    let set = Set::new(cx, room, at);
    let (right, near) = (
        Vec2::new(yaw.cos(), -yaw.sin()),
        Vec2::new(yaw.sin(), yaw.cos()),
    );
    let base = Vec2::from(at);
    let xy = |v: Vec2| (v.x, v.y);
    let posts = [1.75, 2.85].map(|d| base + right * side * d + near * (d - 1.75) * 0.4);
    let middle = (posts[0] + posts[1]) / 2.;
    set.puts(who, at, xy(middle + near * 2.7));
    let stage = [
        base,
        posts[0],
        posts[1],
        base + right * side * 1.2 + near * 5.6,
    ];
    cx.with(|g| make_way(g, stage.map(|p| spot(room, p.x, p.y))));
    set.duo(posts.map(xy), xy(base + near * 2.3));
    let size = who.size();
    let from = |to: Vec2, h: f32, far: f32, up: f32, turn: f32, fov: f32| {
        let eye = to + Vec2::from_angle(-turn).rotate(near) * far;
        set.lens((eye.x, h + up, eye.y), (to.x, h, to.y), fov)
    };
    let all = from(base + right * side * 1.2, 1.05, 5.6, 2.6, 0., 0.6).pushed(0.05);
    let (him, his) = (base, 1.42 * size);
    let them = from(middle, 1.2, 3.9, 1.6, 0., 0.58).pushed(0.06);
    let lone = from(him, his, 3., 1.25, -side * 0.3, 0.52).pushed(0.06);
    // Cada fala tem a tomada de quem a diz, e a primeira mostra todos.
    let lines = crate::game::lang::talk(id);
    let shots: Vec<Option<Lens>> = (0..lines.len())
        .map(|n| {
            let ours = lines[n].starts_with("R ") || lines[n].starts_with("M ");
            let before = n > 0 && {
                let l = &lines[n - 1];
                l.starts_with("R ") || l.starts_with("M ")
            };
            match (n, ours) {
                (0, _) => Some(all),
                (_, false) => Some(lone),
                // Os dois estão no mesmo quadro: entre eles não se corta.
                _ if before => None,
                _ => Some(them),
            }
        })
        .collect();
    set.shoot(all);
    cx.secs(0.35).await;
    set.say(id, &shots).await;
    cx.secs(0.15).await;
}

// ---------- a história ----------
/// Da estrada ao fim das missões.
pub async fn story(cx: Cx) {
    cx.with(|g| g.folk = folk::people(g));
    if !cx.with(|g| g.kit.errands.settled) {
        arrival(&cx).await;
    }
    cx.along(car);
    cx.along(spark);
    cx.along(coat);
    cx.along(soup);
    cx.along(super::yard::yard);
    // Com as três feitas, a história espera o primeiro Veio.
    cx.until(|g| g.kit.errands.all() && !g.kit.errands.closed && g.quiet() && !g.scene)
        .await;
    cx.secs(2.6).await;
    cx.until(|g| g.quiet() && !g.scene && g.curtain.is_none())
        .await;
    cx.with(|g| {
        g.kit.errands.closed = true;
        g.save();
        g.draw(Turn::Chapter, 1.1);
    });
}

/// Quem continua de dentro de uma casa só vê o carro ao sair dela.
async fn car(cx: Cx) {
    cx.until(|g| g.room == TOWN).await;
    cx.with(|g| {
        if g.world.machines.is_empty() {
            park(g, g.spot('X'));
        }
    });
}

/// Do pé do morro até a mesa do meio da taverna: cenas `combinado`, `varga`, `odete`,
/// `relatorio`, `marca` e `separar`.
async fn arrival(cx: &Cx) {
    let fresh = |id: &'static str| move |g: &mut Game| !g.kit.said.contains(id);
    if cx.with(|g| g.room == TOWN) && cx.with(fresh("varga")) {
        gate(cx).await;
    }
    cx.along(car);
    // A cidade já se pode ver, mas a taverna é o que importa.
    cx.until(|g| {
        let door = g.spots(TOWN, '1').first().map(|p| (*p, 2.2));
        g.mark = door.filter(|_| g.room == TOWN);
        g.room == TAVERN && g.curtain.is_none_or(|c| c.opening())
    })
    .await;
    table(cx).await;
}

async fn gate(cx: &Cx) {
    let start = spot(TOWN, 50., 105.6);
    cx.with(|g| {
        g.kit.said.remove("combinado");
        open(g);
        park(g, start);
        if let Some(id) = g.world.machines.last().map(|m| m.id) {
            for i in [RUDEUS, MINE] {
                g.world.mount(i, id);
            }
        }
        g.found.clear();
    });
    // Devagar morro acima, com os dois combinando o que contar.
    let stop = spot(TOWN, 0., 88.5).y;
    cx.along(move |cx| async move {
        cx.until(move |g| {
            let car = g.world.heroes[RUDEUS].at;
            let aim = spot(TOWN, 47.7, 0.).x;
            let on = g.world.heroes[RUDEUS].ride.is_some() && car.y > stop;
            g.haul = on.then(|| {
                // Perto do portão ele já vai para o acostamento.
                let side = if car.y < stop + 6. { aim - car.x } else { 0. };
                let way = Vec2::new((side * 0.3).clamp(-0.5, 0.5), -1.);
                // Sobe no passo da conversa. Quem passa as falas não espera por ele.
                let pace = g.world.machines.last().map_or(0., |m| m.vel.length());
                let talks = g.line.is_some() || !g.kit.said.contains("combinado");
                let top = STROLL[usize::from(g.line.is_some())];
                if talks && pace > top { Vec2::ZERO } else { way }
            });
            !on
        })
        .await;
    });
    let seat = |eye: (f32, f32, f32), to: (f32, f32, f32), fov| {
        let [a, b] = [eye, to].map(|(x, y, z)| Vec3::new(x, y, z) * CELL);
        Lens::on(Anchor::Car, a, b, fov)
    };
    // O nome da cidade aparece com o portão dela no alto do morro.
    let hill = seat((2., 4.6, 7.4), (0.4, 2.6, -5.), 0.72).pushed(0.06);
    cx.with(|g| g.film(hill));
    cx.secs(3.6).await;
    // Ela vai atrás dele, e deste lado nem o cajado nem ele tapam o rosto dela.
    let both = seat((-4.3, 3.2, -2.3), (0., 1.85, 0.5), 0.6).pushed(0.06);
    let side = seat((-3.5, 2.9, -1.1), (0., 1.95, 0.8), 0.6).pushed(0.05);
    talk_over(
        cx,
        "combinado",
        &[Some(both), None, Some(side), None],
        |_| (),
    )
    .await;
    cx.until(move |g| g.world.heroes[RUDEUS].at.y <= stop || g.haul.is_none())
        .await;
    cx.secs(0.2).await;

    // A capitã desce do portão com a tocha.
    let set = Set::new(cx, TOWN, (50., 88.));
    cx.with(|g| g.sound("portao", 0.35));
    set.shoot(
        set.lens((51.6, 4.1, 96.2), (50.2, 1.7, 86.), 0.62)
            .pushed(0.1),
    );
    cx.secs(1.1).await;
    meet(cx, "varga", Soul::Varga, TOWN, (52.2, 87.2), 0.2, -1.).await;
    cx.with(|g| {
        close(g);
        let (home, look) = (spot(TOWN, POST.0, POST.1), spot(TOWN, 48., 76.));
        g.send(Soul::Varga, home, look, false);
        g.save();
    });
}

/// O posto da Varga, ao lado do braseiro, do lado de dentro do portão.
const POST: (f32, f32) = (45.8, 77.);
/// Passos por segundo do carro na subida: enquanto se vê o portão, e na conversa.
const STROLL: [f32; 2] = [1.3, 0.33];

/// A dupla na mesa do meio, entre as duas guildas.
async fn table(cx: &Cx) {
    let set = Set::new(cx, TAVERN, (10., 9.));
    cx.with(|g| {
        for id in ["odete", "relatorio", "marca", "separar"] {
            g.kit.said.remove(id);
        }
        open(g);
        poses(g, Soul::Odete, "servir", "neutra");
    });
    set.puts(Soul::Odete, (12.5, 4.7), (11., 9.));
    set.duo([(9.3, 11.2), (10.7, 11.3)], (10.4, 5.));
    set.shoot(
        set.lens((11.4, 5.4, 18.4), (10.2, 1.3, 7.4), 0.66)
            .pushed(0.16),
    );
    cx.secs(0.7).await;
    let odete = set
        .lens((10.6, 2.5, 8.9), (12.4, 1.3, 4.7), 0.56)
        .pushed(0.06);
    let door = set
        .lens((11.9, 2.9, 15.), (9.9, 1.25, 11.), 0.6)
        .pushed(0.05);
    let empty = set
        .lens((10.9, 3.5, 11.6), (10., 0.9, 6.3), 0.66)
        .pushed(0.08);
    cx.with(|g| poses(g, Soul::Odete, "ralhar", "brava"));
    talk_over(cx, "odete", &[Some(odete), Some(door), Some(empty)], |n| {
        if n == 1 {
            cx.with(|g| {
                poses(g, Soul::Odete, "limpar_maos", "neutra");
                // De uma guilda para a outra, procurando onde sentar.
                if let Some(s) = &mut g.stand {
                    s.look = spot(TAVERN, 16.5, 10.);
                }
            });
        }
    })
    .await;

    // Sentados, de frente para o fogo e para os dois chefes.
    let posts = [(9.3, SEATS), (10.7, SEATS)];
    cx.with(|g| {
        g.sat = Some(STOOL);
        g.grasp.slung = true;
        g.pieces = vec![Piece {
            thing: Thing::Meal,
            at: set.p((10., 1.05, 6.45)),
            held: false,
        }];
        g.sound("fala", 0.2);
    });
    set.duo(posts, (10., 9.));
    let all = set
        .lens((10.6, 3.7, 13.), (10., 1.15, 5.9), 0.72)
        .pushed(0.08);
    let duo = set
        .lens((10.5, 2.35, 9.7), (10., 1.3, 5.3), 0.54)
        .pushed(0.05);
    let him = set
        .lens((10.4, 2.4, 9.1), (9.4, 1.25, 5.3), 0.56)
        .pushed(0.05);
    let her = set
        .lens((9.6, 2.4, 9.1), (10.6, 1.25, 5.3), 0.56)
        .pushed(0.05);
    let brasa = set
        .lens((9.2, 2.6, 10.2), (7.6, 1.2, 6.8), 0.56)
        .pushed(0.05);
    let wise = set
        .lens((12., 2.6, 10.4), (12.4, 1.2, 6.9), 0.56)
        .pushed(0.05);
    let heads = set
        .lens((10., 2.9, 11.2), (10., 1.35, 6.2), 0.62)
        .pushed(0.06);
    set.shoot(all);
    cx.secs(1.1).await;
    set.say(
        "relatorio",
        &[
            Some(duo),
            Some(brasa),
            Some(her),
            Some(wise),
            Some(duo),
            None,
        ],
    )
    .await;
    cx.secs(0.5).await;
    set.say(
        "marca",
        &[Some(her), Some(brasa), Some(wise), Some(him), Some(duo)],
    )
    .await;
    cx.secs(0.4).await;
    cx.with(|g| g.music = Some("vila"));
    set.say(
        "separar",
        &[
            Some(brasa),
            Some(wise),
            Some(him),
            Some(her),
            Some(heads),
            Some(wise),
            Some(him),
            Some(brasa),
            Some(wise),
            Some(her),
        ],
    )
    .await;
    cx.secs(0.3).await;
    set.duo([(9.3, 9.3), (10.7, 9.4)], (10., 5.));
    cx.with(|g| {
        close(g);
        g.kit.errands.settled = true;
        // Dali em diante cada um fica no lugar de sempre.
        g.folk = folk::people(g);
        g.save();
    });
}

/// A fileira dos bancos da mesa do meio, e quanto sentar neles ergue alguém, em blocos.
const SEATS: f32 = 5.4;
const STOOL: f32 = 0.16;

// ---------- as missões ----------
/// O morador chama até alguém falar com ele.
async fn called(cx: &Cx, soul: Soul) {
    cx.with(|g| {
        if let Some(p) = g.person(soul) {
            p.calls = true;
        }
    });
    cx.until(move |g| g.asked(soul)).await;
    cx.with(|g| {
        if let Some(p) = g.person(soul) {
            p.calls = false;
        }
    });
}

/// O que se ganhou vai para a mochila e aparece na tela.
fn reward(g: &mut Game, goods: &[(Good, u32)]) {
    for (good, n) in goods {
        g.gain(*good, *n);
        g.found.push((*good, *n, 4.6));
    }
    g.sound("fragmento", 0.5);
    g.sound("vitoria", 0.4);
}

/// Tico e a Faísca, que se escondeu do frio no porão da oficina fechada.
async fn spark(cx: Cx) {
    let step = |cx: &Cx| cx.with(|g| g.kit.errands.spark);
    if step(&cx) == Step::New {
        called(&cx, Soul::Tico).await;
        meet(&cx, "faisca", Soul::Tico, TOWN, (60.4, 65.2), 0.64, -1.).await;
        cx.with(|g| {
            close(g);
            g.kit.errands.spark = Step::Going;
            g.save();
            // Ele corre na frente, e as patas dela ainda brilham no chão.
            let (to, look) = (spot(TOWN, 42.4, 64.2), spot(TOWN, 40., 61.));
            g.send(Soul::Tico, to, look, true);
        });
    }
    if step(&cx) == Step::Going {
        cx.until(|g| {
            let at = spot(CELLAR, 3., 7.6);
            g.room == CELLAR
                && g.quiet()
                && g.curtain.is_none()
                && g.world
                    .heroes
                    .iter()
                    .any(|h| h.able() && h.at.distance(at) < 2.9)
        })
        .await;
        cellar(&cx).await;
    }
    // Os dois sobem junto com a dupla.
    cx.until(|g| g.room == TOWN).await;
    cx.with(|g| {
        let look = spot(TOWN, 60., 68.);
        g.bring(Soul::Tico, TOWN, spot(TOWN, 60.4, 65.2), look);
        g.bring(Soul::Faisca, TOWN, spot(TOWN, 61.8, 65.7), look);
        poses(g, Soul::Tico, "pular", "alegre");
        poses(g, Soul::Faisca, "sentar", "alegre");
        if let Some(p) = g.person(Soul::Tico) {
            p.chat = &["papo-tico2"];
        }
    });
}

async fn cellar(cx: &Cx) {
    cx.with(open);
    let set = Set::new(cx, CELLAR, (5., 7.));
    // Ela ergue a cabeça: alguém achou.
    set.duo([(6.3, 6.5), (7.4, 6.9)], (4.6, 9.4));
    set.puts(Soul::Faisca, (3., 7.6), (6., 8.6));
    cx.with(|g| {
        poses(g, Soul::Faisca, "sentar", "neutra");
        if let Some(p) = g.person(Soul::Faisca) {
            p.does("chamar");
        }
        g.sound("fragmento", 0.35);
    });
    set.shoot(
        set.lens((5.2, 1.7, 10.4), (3.1, 0.55, 7.6), 0.56)
            .pushed(0.1),
    );
    cx.secs(1.3).await;
    // O Tico desce a escada correndo.
    set.puts(Soul::Tico, (9.6, 8.4), (4.6, 7.4));
    cx.with(|g| {
        let (to, look) = (spot(CELLAR, 4.5, 7.3), spot(CELLAR, 5.6, 9.));
        g.send(Soul::Tico, to, look, true);
        poses(g, Soul::Tico, "parada", "alegre");
        poses(g, Soul::Faisca, "sentar", "alegre");
    });
    let wide = set.lens((8., 3.9, 12.), (5.3, 0.9, 7.1), 0.64).pushed(0.08);
    set.shoot(wide);
    cx.secs(1.4).await;
    let tico = set
        .lens((5.9, 2., 10.), (4.1, 0.95, 7.4), 0.54)
        .pushed(0.06);
    let paper = set
        .lens((5.7, 2.5, 4.4), (4.5, 1.05, 1.9), 0.5)
        .pushed(0.08);
    let duo = set
        .lens((7.7, 2.5, 10.2), (6.8, 1.3, 6.7), 0.56)
        .pushed(0.06);
    set.say("faisca_fim", &[Some(tico), Some(paper), Some(duo)])
        .await;
    cx.with(|g| {
        close(g);
        g.kit.errands.spark = Step::Done;
        reward(
            g,
            &[
                (Good::Sketch(Sketch::JetBull), 1),
                (Good::Part(Part::Wheel), 2),
            ],
        );
        g.save();
    });
}

/// O casaco para o guarda que treme em cima da muralha.
async fn coat(cx: Cx) {
    let step = |cx: &Cx| cx.with(|g| g.kit.errands.coat);
    if step(&cx) == Step::New {
        called(&cx, Soul::Varga).await;
        meet(&cx, "casaco", Soul::Varga, TOWN, POST, 0.64, 1.).await;
        cx.with(|g| {
            close(g);
            g.kit.errands.coat = Step::Going;
            g.save();
        });
    }
    if step(&cx) == Step::Going {
        let guard = cx.with(|g| g.keeper("guarda_da_muralha", spot(TOWN, 26., 83.)));
        cx.until(move |g| g.hands_to(guard) && g.quiet() && !g.scene)
            .await;
        cx.with(|g| {
            g.kit.errands.coat = Step::Back;
            let p = &mut g.folk[guard];
            (p.pose, p.mood) = ("parada", "alegre");
            p.does("comemorar");
            g.chatting = Some(guard);
            g.sound("confirmar", 0.4);
            g.say("casaco_entregue");
            g.save();
        });
    }
    if step(&cx) == Step::Back {
        called(&cx, Soul::Varga).await;
        meet(&cx, "casaco_fim", Soul::Varga, TOWN, POST, 0.64, 1.).await;
        cx.with(|g| {
            close(g);
            g.kit.errands.coat = Step::Done;
            reward(
                g,
                &[(Good::Part(Part::Plate), 1), (Good::Part(Part::Spikes), 2)],
            );
            if let Some(p) = g.person(Soul::Varga) {
                p.chat = &["papo-varga2"];
                p.does("continencia");
            }
            g.save();
        });
    }
}

/// Três panelas, três casas no escuro. Se esfriarem, o fogão da Odete está onde sempre
/// esteve.
async fn soup(cx: Cx) {
    const STOVE: (f32, f32) = (10.9, 4.6);
    let step = |cx: &Cx| cx.with(|g| g.kit.errands.soup);
    if step(&cx) == Step::New {
        called(&cx, Soul::Odete).await;
        meet(&cx, "sopa", Soul::Odete, TAVERN, STOVE, 0.12, -1.).await;
        cx.with(|g| {
            close(g);
            g.kit.errands.soup = Step::Going;
            g.save();
        });
    }
    if step(&cx) == Step::Going {
        let doors = cx.with(|g| {
            g.heat = 1.;
            SOUP.map(|(name, at, _)| g.keeper(name, spot(TOWN, at.0, at.1)))
        });
        cx.until(move |g| {
            let served = g.kit.errands.served;
            if served.iter().all(|s| *s) {
                return true;
            }
            if g.scene || g.curtain.is_some() {
                return false;
            }
            let was = g.heat;
            let pace = WARM * g.kit.level.calm();
            g.heat = (g.heat - TICK / pace).max(0.);
            if was > 0. && g.heat == 0. {
                // Não se perde nada: o fogão continua aceso.
                g.sound("vapor", 0.3);
                g.queue("sopa_fria");
            }
            if g.heat < 1. && g.room == TAVERN {
                let odete = g.folk.iter().position(|p| p.soul == Soul::Odete);
                let near = odete.filter(|k| {
                    let at = g.folk[*k].at;
                    g.world.heroes[RUDEUS].at.distance(at) < REACH + 0.5
                });
                if near.is_some() {
                    if g.heat == 0. && g.quiet() {
                        g.chatting = near;
                        g.queue("sopa_quente");
                    }
                    g.heat = 1.;
                    g.sound("vapor", 0.25);
                }
            }
            for (k, who) in doors.into_iter().enumerate() {
                if served[k] || g.heat <= 0. || !g.hands_to(who) || !g.quiet() {
                    continue;
                }
                g.kit.errands.served[k] = true;
                let p = &mut g.folk[who];
                (p.pose, p.mood, p.chat) = ("parada", "alegre", &["papo-sopa"]);
                p.does("comemorar");
                g.chatting = Some(who);
                g.sound("confirmar", 0.4);
                g.say(["sopa_entregue-0", "sopa_entregue-1", "sopa_entregue-2"][k]);
                g.save();
                break;
            }
            false
        })
        .await;
        cx.with(|g| {
            g.kit.errands.soup = Step::Back;
            g.save();
        });
    }
    if step(&cx) == Step::Back {
        called(&cx, Soul::Odete).await;
        meet(&cx, "sopa_fim", Soul::Odete, TAVERN, STOVE, 0.12, -1.).await;
        cx.with(|g| {
            close(g);
            g.kit.errands.soup = Step::Done;
            let gems = scarce(g);
            reward(
                g,
                &[
                    (Good::Rune(Rune::Gem(gems[0])), 1),
                    (Good::Rune(Rune::Gem(gems[1])), 1),
                    (Good::Part(Part::Barrel), 2),
                ],
            );
            if let Some(p) = g.person(Soul::Odete) {
                p.chat = &["papo-odete2"];
            }
            g.save();
        });
    }
}

/// Os dois cristais de que a Mine tem menos. No empate, a sorte decide.
pub fn scarce(g: &mut Game) -> [Gem; 2] {
    let mut gems = [Gem::Fire, Gem::Water, Gem::Earth, Gem::Air].map(|gem| {
        let n = g.kit.has(Good::Rune(Rune::Gem(gem)));
        (n as f32 + g.world.rng.next() * 0.9, gem)
    });
    gems.sort_by(|a, b| a.0.total_cmp(&b.0));
    [gems[0].1, gems[1].1]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        prologue::{
            city,
            folk::Person,
            game::Session,
            kit::{Errands, Kit, Level},
        },
        rules::land::CURB,
    };

    fn play(room: usize, coop: bool, set: impl FnOnce(&mut Errands)) -> Session {
        let mut kit = Kit {
            trial: true,
            ..Kit::arriving(room, Level::Normal)
        };
        set(&mut kit.errands);
        let mut s = Session::new(kit, coop);
        run(&mut s, 0.2);
        s
    }
    /// Passa o tempo, e quem joga passa as falas.
    fn run(s: &mut Session, secs: f32) {
        until(s, secs, |_| false);
    }
    /// Espera algo acontecer. Diz se aconteceu a tempo.
    fn until(s: &mut Session, secs: f32, done: impl Fn(&Game) -> bool) -> bool {
        for _ in 0..(secs * 60.) as usize {
            {
                let mut g = s.game.lock().unwrap();
                if done(&g) {
                    return true;
                }
                g.skip();
            }
            s.tick();
        }
        false
    }
    fn at(s: &mut Session, p: Vec2) {
        let mut g = s.game.lock().unwrap();
        for i in 0..2 {
            let p = p + Vec2::X * i as f32 * 0.3;
            let y = g.world.land.floor(p, 99.);
            g.world.heroes[i].place(p, y);
        }
    }
    fn who(s: &Session, soul: Soul) -> Person {
        let g = s.game.lock().unwrap();
        g.folk.iter().find(|p| p.soul == soul).unwrap().clone()
    }
    /// Chega perto de alguém, puxa conversa e espera a cena acabar.
    fn talk(s: &mut Session, soul: Soul) {
        let p = who(s, soul);
        assert!(p.calls, "{soul:?} não chama ninguém");
        at(s, p.at + p.dir * 0.9);
        run(s, 0.1);
        s.game.lock().unwrap().orders.mount[RUDEUS] = true;
        assert!(until(s, 1., |g| g.scene), "{soul:?} não ouviu");
        assert!(until(s, 40., |g| !g.scene), "{soul:?} não parou de falar");
    }
    /// Passa pela porta que leva àquela sala.
    fn go(s: &mut Session, room: usize) {
        for _ in 0..3 {
            let door = {
                let g = s.game.lock().unwrap();
                if g.room == room {
                    return;
                }
                g.spot(city::toward(g.room, room).expect("há caminho"))
            };
            at(s, door);
            run(s, 1.2);
        }
        assert_eq!(s.game.lock().unwrap().room, room);
    }
    fn kit(s: &Session) -> Kit {
        s.game.lock().unwrap().kit.clone()
    }

    /// Da estrada à taverna, com as seis conversas da história na ordem.
    #[test]
    fn a_chegada_vai_da_estrada_a_mesa_do_meio() {
        let mut s = play(TOWN, false, |_| ());
        let riding = |g: &Game| g.world.heroes.iter().all(|h| h.ride.is_some());
        assert!(riding(&s.game.lock().unwrap()), "os dois chegam de carro");
        assert!(
            until(&mut s, 60., |g| !g.scene),
            "a cena do portão não acaba"
        );
        run(&mut s, 0.1);
        {
            let g = s.game.lock().unwrap();
            for id in ["combinado", "varga"] {
                assert!(g.kit.said.contains(id), "{id}");
            }
            let door = spot(TOWN, 50., 85.).y;
            assert!(g.world.heroes[RUDEUS].at.y > door, "ninguém entrou ainda");
            assert!(g.mark.is_some() && g.goals().is_empty());
        }
        go(&mut s, TAVERN);
        assert!(until(&mut s, 5., |g| g.sat.is_some() || g.scene));
        assert!(until(&mut s, 90., |g| !g.scene), "a conversa não acaba");
        let g = s.game.lock().unwrap();
        for id in ["odete", "relatorio", "marca", "separar"] {
            assert!(g.kit.said.contains(id), "{id}");
        }
        assert!(g.kit.errands.settled && g.sat.is_none() && g.pieces.is_empty());
        assert_eq!(g.goals().len(), 3, "três missões para pedir");
    }

    /// O segredo se combina longe do portão: o carro ainda sobe enquanto os dois falam.
    #[test]
    fn o_combinado_acaba_antes_do_portao() {
        let mut s = play(TOWN, false, |_| ());
        let (mut talked, mut parked) = (0, 0);
        for k in 0..60 * 20 {
            s.tick();
            let g = s.game.lock().unwrap();
            if g.line.as_ref().is_some_and(|l| l.talk == "combinado") {
                talked = k;
            }
            if g.haul.is_some() {
                parked = k;
            }
        }
        assert!(talked > 60 * 8, "a conversa toca inteira: {talked}");
        assert!(
            parked + 60 > talked,
            "parou em {parked}, falou até {talked}"
        );
        assert!(parked < talked + 60 * 3, "ninguém espera o carro: {parked}");
    }

    /// Quem sai no meio da conversa da taverna a ouve inteira ao voltar.
    #[test]
    fn a_conversa_da_taverna_recomeca_do_comeco() {
        let mut kit = Kit::arriving(TAVERN, Level::Normal);
        kit.trial = true;
        for id in ["combinado", "varga", "odete", "relatorio"] {
            kit.said.insert(id.into());
        }
        let mut s = Session::new(kit, false);
        let said = |id: &'static str| move |g: &Game| g.line.as_ref().is_some_and(|l| l.talk == id);
        for id in ["odete", "relatorio", "marca", "separar"] {
            assert!(until(&mut s, 30., said(id)), "{id}");
        }
    }

    #[test]
    fn a_faisca_aparece_e_deixa_o_desenho() {
        let mut s = play(TOWN, false, |e| e.settled = true);
        let wheels = kit(&s).has(Good::Part(Part::Wheel));
        assert!(
            !city::open(&kit(&s), city::WORKSHOP),
            "a oficina abriu cedo"
        );
        talk(&mut s, Soul::Tico);
        run(&mut s, 0.1);
        assert!(!s.game.lock().unwrap().trail.is_empty(), "as patas dela");
        // O Tico corre na frente, e chega à porta.
        let door = spot(TOWN, 40., 62.);
        run(&mut s, 12.);
        assert!(who(&s, Soul::Tico).at.distance(door) < 3.);
        go(&mut s, CELLAR);
        let fox = who(&s, Soul::Faisca).at;
        at(&mut s, fox + Vec2::X * 1.4);
        assert!(until(&mut s, 2., |g| g.scene));
        assert!(until(&mut s, 30., |g| !g.scene));
        let now = kit(&s);
        assert_eq!(now.errands.spark, Step::Done);
        assert_eq!(now.has(Good::Part(Part::Wheel)), wheels + 2);
        assert_eq!(now.sketches(), [Sketch::JetBull]);
        go(&mut s, TOWN);
        run(&mut s, 0.2);
        for soul in [Soul::Tico, Soul::Faisca] {
            assert_eq!(who(&s, soul).room, TOWN, "{soul:?} ficou no porão");
        }
    }

    #[test]
    fn o_casaco_sobe_a_muralha_e_a_varga_agradece() {
        let mut s = play(TOWN, false, |e| e.settled = true);
        talk(&mut s, Soul::Varga);
        {
            let mut g = s.game.lock().unwrap();
            assert!(g.cargo().coat && g.grasp.at.is_some() == g.grasp.slung);
            // Longe do guarda nada se entrega.
            let far = spot(TOWN, 37., 81.);
            let y = g.world.land.floor(far, 99.);
            g.world.heroes[RUDEUS].place(far, y);
        }
        run(&mut s, 1.);
        assert_eq!(kit(&s).errands.coat, Step::Going);
        at(&mut s, spot(TOWN, 27.6, 83.));
        run(&mut s, 1.);
        assert_eq!(kit(&s).errands.coat, Step::Back);
        run(&mut s, 2.);
        assert!(s.game.lock().unwrap().grasp.at.is_none(), "mãos livres");
        talk(&mut s, Soul::Varga);
        let now = kit(&s);
        assert_eq!(now.errands.coat, Step::Done);
        assert_eq!(now.has(Good::Part(Part::Plate)), 1);
        assert_eq!(now.has(Good::Part(Part::Spikes)), 2);
    }

    /// A pé dá tempo, e a sopa que esfria se esquenta de novo.
    #[test]
    fn a_sopa_chega_quente_nas_tres_casas() {
        let mut s = play(TAVERN, false, |e| e.settled = true);
        let gems = |k: &Kit| {
            let of = |g| k.has(Good::Rune(Rune::Gem(g)));
            [Gem::Fire, Gem::Water, Gem::Earth, Gem::Air].map(of)
        };
        let before = gems(&kit(&s));
        talk(&mut s, Soul::Odete);
        assert_eq!(s.game.lock().unwrap().cargo().pots, 3);
        go(&mut s, TOWN);
        let home = |k: usize| spot(TOWN, SOUP[k].1.0, SOUP[k].1.1 + 1.6);
        at(&mut s, home(0));
        run(&mut s, 1.5);
        assert_eq!(kit(&s).errands.served, [true, false, false]);
        // Parado na praça até esfriar: fria não se entrega.
        at(&mut s, spot(TOWN, 50., 40.));
        run(&mut s, WARM);
        assert_eq!(s.game.lock().unwrap().heat, 0.);
        at(&mut s, home(1));
        run(&mut s, 1.5);
        assert_eq!(kit(&s).errands.served, [true, false, false]);
        go(&mut s, TAVERN);
        let odete = who(&s, Soul::Odete);
        at(&mut s, odete.at + Vec2::Y * 1.1);
        run(&mut s, 1.);
        assert!(s.game.lock().unwrap().heat > 0.95, "o fogão esquenta");
        go(&mut s, TOWN);
        for k in [1, 2] {
            at(&mut s, home(k));
            run(&mut s, 2.);
        }
        assert_eq!(kit(&s).errands.soup, Step::Back);
        go(&mut s, TAVERN);
        talk(&mut s, Soul::Odete);
        let now = kit(&s);
        assert_eq!(now.errands.soup, Step::Done);
        assert_eq!(now.has(Good::Part(Part::Barrel)), 2);
        let after = gems(&now);
        let won: u32 = (0..4).map(|i| after[i] - before[i]).sum();
        assert_eq!(won, 2);
        // Vieram os que ela menos tem.
        let low = *before.iter().min().unwrap();
        assert!((0..4).any(|i| after[i] > before[i] && before[i] == low));
    }

    /// Com a porta de cada casa na cabeça, dá para entregar tudo a pé sem esfriar.
    #[test]
    fn a_pe_a_sopa_nao_esfria_para_quem_sabe_o_caminho() {
        let s = play(TOWN, false, |e| e.settled = true);
        let g = s.game.lock().unwrap();
        let land = &g.world.land;
        let mut from = g.spots(TOWN, '1')[1];
        let mut long = 0.;
        for k in [0, 1, 2] {
            let to = spot(TOWN, SOUP[k].1.0, SOUP[k].1.1);
            let path = folk::route(land, from, to);
            let mut last = from;
            for p in path {
                long += p.distance(last);
                last = p;
            }
            from = to;
        }
        let secs = long / 3.7;
        assert!(secs < WARM * 0.85 && secs > WARM * 0.4, "{secs}");
    }

    /// De carro também se entrega, e o carro chega a cada porta.
    #[test]
    fn de_carro_se_entrega_sem_descer() {
        let mut s = play(TOWN, false, |e| {
            (e.settled, e.soup) = (true, Step::Going);
        });
        {
            let mut g = s.game.lock().unwrap();
            let id = g.world.machines[0].id;
            for i in [RUDEUS, MINE] {
                assert!(g.world.mount(i, id));
            }
            let p = spot(TOWN, 30.4, 65.4);
            g.world.ready_car(id, p, 1.57);
        }
        run(&mut s, 1.5);
        assert!(kit(&s).errands.served[0], "a panela ficou no carro");
    }

    /// Com as três feitas a história para na tela de "continua", uma vez só.
    #[test]
    fn a_terceira_missao_leva_a_tela_de_continua() {
        let done = |e: &mut Errands| {
            e.settled = true;
            (e.spark, e.coat, e.soup) = (Step::Done, Step::Done, Step::Done);
            e.served = [true; 3];
        };
        let mut s = play(TOWN, false, done);
        assert!(until(&mut s, 12., |g| g.chapter), "a tela não veio");
        {
            let mut g = s.game.lock().unwrap();
            assert!(g.goals().is_empty());
            g.linger();
            assert!(!g.chapter);
        }
        assert!(!until(&mut s, 12., |g| g.chapter), "veio de novo");
        // E quem continua o save também não a vê de novo.
        let mut s = play(TOWN, false, |e| {
            done(e);
            e.closed = true;
        });
        assert!(!until(&mut s, 8., |g| g.chapter));
    }

    /// Cada missão continua do ponto em que o save parou, e a oficina fica aberta.
    #[test]
    fn toda_missao_continua_do_save() {
        for step in [Step::Going, Step::Back] {
            let mut s = play(TOWN, false, |e| {
                (e.settled, e.coat, e.soup) = (true, step, step);
                e.spark = Step::Going;
                e.served = [step == Step::Back; 3];
            });
            let text = ron::to_string(&kit(&s)).unwrap();
            let back = Kit {
                trial: true,
                ..ron::from_str(&text).unwrap()
            };
            assert_eq!(back, kit(&s));
            let g = s.game.lock().unwrap();
            let n = if step == Step::Going { 1 + 1 + 3 } else { 3 };
            assert_eq!(g.goals().len(), n, "{step:?}");
            drop(g);
            run(&mut s, 1.);
            if step == Step::Back {
                talk(&mut s, Soul::Varga);
                assert_eq!(kit(&s).errands.coat, Step::Done);
            }
        }
    }

    /// Papo de quem mora ali se repete, e não prende ninguém.
    #[test]
    fn com_morador_se_conversa_quantas_vezes_quiser() {
        let mut s = play(TOWN, false, |e| e.settled = true);
        let baker = who(&s, folk::extra("padeira"));
        at(&mut s, baker.at + Vec2::Y * -0.9);
        for _ in 0..2 {
            run(&mut s, 0.3);
            s.game.lock().unwrap().orders.mount[RUDEUS] = true;
            s.tick();
            s.tick();
            s.tick();
            let g = s.game.lock().unwrap();
            let line = g.line.as_ref().expect("ela responde");
            assert_eq!(line.talk, "papo-padeira");
            assert!(g.speaker(line.who).is_some() && !g.scene);
            drop(g);
            assert!(until(&mut s, 5., |g| g.quiet()));
        }
    }

    #[test]
    fn ninguem_fica_dentro_de_parede_nem_de_outra_pessoa() {
        for steps in [Step::New, Step::Going, Step::Done] {
            let s = play(TOWN, false, |e| {
                (e.settled, e.spark) = (true, steps);
            });
            let g = s.game.lock().unwrap();
            for (k, p) in g.folk.iter().enumerate() {
                let i = g.world.land.find(p.at).unwrap();
                // Sentado, o corpo fica em cima do banco.
                let firm = g.world.land.firm(i) && !g.world.land.solid(i);
                assert!(firm, "{:?} em {}", p.soul, p.at / CELL);
                for q in &g.folk[k + 1..] {
                    let near = p.room == q.room && p.at.distance(q.at) < 0.6;
                    assert!(!near, "{:?} em cima de {:?}", p.soul, q.soul);
                }
            }
        }
    }

    /// Quem fala ou tem missão fica onde a dupla chega a pé.
    #[test]
    fn a_dupla_chega_a_todo_mundo_que_fala() {
        let s = play(TOWN, false, |e| e.settled = true);
        let g = s.game.lock().unwrap();
        for p in &g.folk {
            if p.chat.is_empty() && !p.calls {
                continue;
            }
            let from = g.spots(p.room, 'r')[0];
            let path = folk::route(&g.world.land, from, p.at);
            let end = path[path.len().saturating_sub(2)];
            assert!(end.distance(p.at) < REACH, "{:?} em {}", p.soul, end / CELL);
        }
        // Os três da sopa também de carro.
        for (_, at, _) in SOUP {
            let (land, to) = (&g.world.land, spot(TOWN, at.0, at.1));
            let goal = [(to, land.floor(to, 99.))];
            let way = land.field(
                land.whole(),
                goal.into_iter(),
                |i| land.walkable(i),
                CURB,
                false,
            );
            let from = g.spot('X');
            assert!(land.descend(&way, from, land.floor(from, 99.)).is_some());
        }
    }

    /// A dois, quem fica longe demais aparece perto do outro.
    #[test]
    fn a_dois_ninguem_some_da_tela() {
        for coop in [true, false] {
            let mut s = play(TOWN, coop, |e| e.settled = true);
            at(&mut s, spot(TOWN, 50., 40.));
            {
                let mut g = s.game.lock().unwrap();
                let far = spot(TOWN, 50., 100.);
                let y = g.world.land.floor(far, 99.);
                g.world.heroes[MINE].place(far, y);
            }
            if coop {
                run(&mut s, 2.);
                let g = s.game.lock().unwrap();
                let [a, b] = &g.world.heroes;
                assert!(a.at.distance(b.at) < 4., "{}", a.at.distance(b.at));
            }
        }
    }

    /// Um carro não atropela ninguém: a pessoa sai da frente e depois volta.
    #[test]
    fn quem_esta_na_rua_sai_da_frente_do_carro() {
        let mut s = play(TOWN, false, |e| e.settled = true);
        let tico = who(&s, Soul::Tico);
        {
            let mut g = s.game.lock().unwrap();
            let id = g.world.machines[0].id;
            assert!(g.world.mount(RUDEUS, id) && g.world.mount(MINE, id));
            g.world.ready_car(id, tico.at - Vec2::X * 4., 1.57);
        }
        let mut near = 9f32;
        for _ in 0..180 {
            let mut g = s.game.lock().unwrap();
            g.orders.walk[RUDEUS] = Vec2::X;
            drop(g);
            s.tick();
            let g = s.game.lock().unwrap();
            let m = &g.world.machines[0];
            near = near.min(m.at.distance(g.person_of(Soul::Tico)) - m.radius);
        }
        assert!(near > -0.2, "passou por cima: {near}");
        s.game.lock().unwrap().orders.walk[RUDEUS] = Vec2::ZERO;
        run(&mut s, 8.);
        assert!(who(&s, Soul::Tico).at.distance(tico.at) < 0.5, "não voltou");
    }
}
