//! O pátio de treino. Os guardas guardam debaixo dos alçapões os autômatos que trouxeram da
//! montanha, e o sargento os solta para quem quiser testar um projeto. O quadro ao lado do
//! portão mostra os desafios, que estão em `prologue/feats.rs`.
use super::{TOWN, corner};
use crate::game::{
    lang::t,
    prologue::{
        folk::{Soul, extra},
        game::{Cx, Fight, Game},
    },
    rules::{Cue, Feat, Kind, MINE, RUDEUS, TICK, land::CELL},
};
use bevy::prelude::*;

/// Um treino: quem sai dos alçapões em cada leva.
pub struct Drill {
    /// O nome dele nas tabelas de texto e no save.
    pub id: &'static str,
    pub waves: &'static [&'static [(Kind, usize)]],
}

use Kind::{Automaton, Rat, Thrower};
pub const DRILLS: [Drill; 5] = [
    Drill {
        id: "aquecimento",
        waves: &[&[(Automaton, 4)]],
    },
    Drill {
        id: "enxame",
        waves: &[&[(Rat, 12)], &[(Rat, 14)]],
    },
    Drill {
        id: "pedrada",
        waves: &[&[(Thrower, 3), (Automaton, 2)], &[(Thrower, 4)]],
    },
    Drill {
        id: "patrulha",
        waves: &[
            &[(Automaton, 6), (Thrower, 1)],
            &[(Automaton, 6), (Thrower, 2)],
        ],
    },
    Drill {
        id: "tudo",
        waves: &[
            &[(Automaton, 5), (Rat, 8)],
            &[(Thrower, 3), (Automaton, 5)],
            &[(Rat, 12), (Automaton, 6), (Thrower, 2)],
        ],
    },
];

impl Drill {
    pub fn name(&self) -> &'static str {
        t!(&format!("treino.{}", self.id))
    }
    /// Quantos de cada um saem ao todo nesta dificuldade, na ordem em que aparecem.
    pub fn crowd(&self, g: &Game) -> Vec<(Kind, usize)> {
        let mut all: Vec<(Kind, usize)> = vec![];
        for (kind, n) in self.waves.iter().copied().flatten() {
            let n = g.headcount(*n);
            match all.iter_mut().find(|a| a.0 == *kind) {
                Some(a) => a.1 += n,
                None => all.push((*kind, n)),
            }
        }
        all
    }
}

/// O que se pede ao sargento.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Order {
    Start(usize),
    Stop,
}

/// As duas folhas da tela do pátio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leaf {
    Feats,
    Drills,
}

/// Um treino em andamento.
#[derive(Clone, Copy, Debug)]
pub struct Bout {
    pub drill: usize,
    /// Há quantos segundos os alçapões abriram.
    pub t: f32,
    /// Há quantos segundos a dupla está fora do pátio.
    out: f32,
}

/// Como o último treino acabou.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score {
    pub drill: usize,
    pub t: f32,
    /// É o melhor tempo até agora.
    pub best: bool,
    /// Quanto ainda fica na tela.
    pub left: f32,
}

#[derive(Debug, Default)]
pub struct Yard {
    pub order: Option<Order>,
    pub now: Option<Bout>,
    pub score: Option<Score>,
    /// A tela que alguém pediu para abrir.
    pub open: Option<Leaf>,
    /// Os desafios que acabaram de ser cumpridos, e quanto cada um ainda fica na tela.
    pub boasts: Vec<(Feat, f32)>,
}

impl Yard {
    /// O que está na tela só por um tempo. Os desafios aparecem um depois do outro.
    pub(in crate::game::prologue) fn fade(&mut self, dt: f32) {
        if let Some(first) = self.boasts.first_mut() {
            first.1 -= dt;
            if first.1 <= 0. {
                self.boasts.remove(0);
            }
        }
        if let Some(s) = &mut self.score {
            s.left -= dt;
            if s.left <= 0. {
                self.score = None;
            }
        }
    }
}

/// Quanto cada desafio cumprido fica na tela.
pub const BOAST: f32 = 4.2;
/// Depois de quanto tempo longe o treino acaba.
const LEAVE: f32 = 2.5;
/// A que distância o sargento chama quem ainda não o conhece.
const HAIL: f32 = 1.9;
/// A que distância do quadro se lê o que está nele.
const READ: f32 = 1.5;

pub fn sergeant() -> Soul {
    extra("sargento")
}

/// O ponto está dentro da cerca, ou na muralha em cima dela?
pub fn within(at: Vec2) -> bool {
    let p = at / CELL - corner();
    (15.5..40.5).contains(&p.x) && (69.4..82.).contains(&p.y)
        || (13. ..44.).contains(&p.x) && (82. ..84.).contains(&p.y)
}

impl Game {
    /// Alguém da dupla está no pátio?
    fn drilling(&self) -> bool {
        let heroes = &self.world.heroes;
        self.room == TOWN && [RUDEUS, MINE].iter().any(|i| within(heroes[*i].at))
    }
    /// Este herói está na frente do quadro?
    pub fn reads(&self, i: usize) -> bool {
        let h = &self.world.heroes[i];
        let board = self.spots(TOWN, 'T').first();
        self.room == TOWN
            && self.kit.errands.settled
            && h.able()
            && h.ride.is_none()
            && !self.scene
            && self.fight.is_none()
            && board.is_some_and(|b| b.distance(h.at) < READ)
    }

    /// Cumpriu um desafio: o prêmio vem na hora, e cada um só paga uma vez.
    pub(in crate::game::prologue) fn boast(&mut self, f: Feat) {
        if !self.kit.errands.settled || !self.kit.feats.insert(f) {
            return;
        }
        self.gain(f.prize(), 1);
        self.yard.boasts.push((f, BOAST));
        self.sound("vitoria", 0.5);
        self.sound("fragmento", 0.5);
        self.save();
    }

    /// Os barris voltam para o lugar, e o que sobrou do treino de antes some.
    fn tidy(&mut self) {
        let w = &mut self.world;
        w.foes.retain(|f| f.kind != Kind::Barrel || !within(f.at));
        for at in self.spots(TOWN, 'E').to_vec() {
            self.world.spawn(Kind::Barrel, at);
        }
    }

    /// Os autômatos desligam onde estão.
    fn unwind(&mut self) {
        let w = &mut self.world;
        w.arrivals.clear();
        w.stones.clear();
        let off: Vec<Vec3> = w
            .foes
            .iter()
            .filter(|f| f.fights())
            .map(|f| f.pos())
            .collect();
        w.foes.retain(|f| !f.fights());
        for at in off {
            w.cue(Cue::Dust(at, 0.5));
        }
        self.fight = None;
        self.last_wave = false;
    }

    /// A dupla caiu no meio do treino: acaba ali, sem contar como queda da história.
    pub(in crate::game::prologue) fn yield_bout(&mut self) -> bool {
        if self.yard.now.take().is_none() {
            return false;
        }
        self.unwind();
        self.back = self.spots(TOWN, 'T').get(1).copied();
        true
    }

    /// O sargento se apresenta, uma vez só. Devolve se foi agora.
    pub(in crate::game::prologue) fn introduce(&mut self) -> bool {
        let fresh = self.kit.said.insert("patio".into());
        if fresh {
            self.bark("patio");
            self.save();
        }
        fresh
    }

    /// O sargento comenta, sem parar ninguém.
    fn bark(&mut self, id: &str) {
        self.chatting = self.folk.iter().position(|p| p.soul == sergeant());
        self.queue(id);
    }
}

/// O pátio inteiro: a conversa da primeira vez e um treino depois do outro.
pub async fn yard(cx: Cx) {
    cx.along(welcome);
    cx.with(|g| {
        g.tidy();
        for f in &mut g.world.foes {
            // Estes já estavam ali quando a dupla chegou.
            f.born = 0.;
        }
    });
    loop {
        cx.until(|g| {
            let order = g.yard.order.take();
            let Some(Order::Start(n)) = order.filter(|_| g.yard.now.is_none()) else {
                return false;
            };
            g.tidy();
            g.yard.score = None;
            g.yard.now = Some(Bout {
                drill: n,
                t: 0.,
                out: 0.,
            });
            g.sound("aviso", 0.4);
            true
        })
        .await;
        // Um respiro para chegar ao meio do pátio, de quem leu o quadro do lado de fora.
        cx.until(|g| {
            let Some(mut b) = g.yard.now else { return true };
            b.out += TICK;
            let late = b.out > 20. || g.yard.order.take() == Some(Order::Stop);
            g.yard.now = (!late).then_some(b);
            late || g.drilling() && b.out > 0.8
        })
        .await;
        cx.with(|g| {
            let Some(b) = &mut g.yard.now else { return };
            (b.t, b.out) = (0., 0.);
            let waves: Vec<Vec<_>> = DRILLS[b.drill].waves.iter().map(|w| w.to_vec()).collect();
            let posts = g.spots(TOWN, 'h').to_vec();
            g.sound("portao", 0.3);
            g.call(&waves[0].clone(), &posts);
            g.fight = Some(Fight::new(waves, posts));
        });
        cx.until(|g| {
            let out = !g.drilling();
            let stop = g.yard.order.take() == Some(Order::Stop);
            let Some(b) = &mut g.yard.now else {
                return true;
            };
            b.t += TICK;
            b.out = if out { b.out + TICK } else { 0. };
            if stop || b.out > LEAVE {
                g.yard.now = None;
                g.unwind();
                return true;
            }
            g.fought()
        })
        .await;
        let fell = cx.with(|g| {
            let Some(b) = g.yard.now.take() else {
                return g.curtain.is_some();
            };
            let id = DRILLS[b.drill].id;
            let best = g.kit.records.get(id).is_none_or(|t| b.t < *t);
            if best {
                g.kit.records.insert(id.into(), b.t);
            }
            g.yard.score = Some(Score {
                drill: b.drill,
                t: b.t,
                best,
                left: 5.,
            });
            g.sound("vitoria", 0.5);
            if g.kit.said.insert("treino_fim".into()) {
                g.bark("treino_fim");
            }
            g.save();
            false
        });
        if fell {
            cx.until(|g| g.curtain.is_none()).await;
            cx.with(|g| {
                // O caminho de volta era só deste tombo.
                g.back = None;
                if g.kit.said.insert("treino_queda".into()) {
                    g.bark("treino_queda");
                }
            });
        }
    }
}

/// O sargento chama quem passa por perto pela primeira vez.
async fn welcome(cx: Cx) {
    if cx.with(|g| g.kit.said.contains("patio")) {
        return;
    }
    cx.until(|g| {
        let Some(at) = g.person(sergeant()).map(|p| p.at) else {
            return false;
        };
        let free = g.room == TOWN && g.quiet() && !g.scene && g.curtain.is_none();
        let us = &g.world.heroes[g.lead()];
        let near = us.able() && us.at.distance(at) < HAIL;
        // A Varga fica perto: quem veio falar com ela não é interrompido.
        let busy = g.beside(g.lead()).is_some_and(|k| g.folk[k].calls);
        g.kit.said.contains("patio") || free && near && !busy
    })
    .await;
    cx.with(|g| g.introduce());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::prologue::{
        city,
        game::Session,
        kit::{Good, Kit, Level, Perk},
        rooms::spot,
    };
    use crate::game::rules::{Mode, parts::Part};

    fn play(coop: bool) -> Session {
        let mut kit = Kit {
            trial: true,
            ..Kit::arriving(TOWN, Level::Normal)
        };
        kit.errands.settled = true;
        kit.said.insert("patio".into());
        let mut s = Session::new(kit, coop);
        run(&mut s, 0.3);
        s
    }
    fn run(s: &mut Session, secs: f32) {
        for _ in 0..(secs * 60.) as usize {
            s.game.lock().unwrap().skip();
            s.tick();
        }
    }
    fn until(s: &mut Session, secs: f32, done: impl Fn(&Game) -> bool) -> bool {
        for _ in 0..(secs * 60.) as usize {
            if done(&s.game.lock().unwrap()) {
                return true;
            }
            run(s, 1. / 60. + 1e-4);
        }
        false
    }
    fn at(s: &mut Session, x: f32, z: f32) {
        let mut g = s.game.lock().unwrap();
        for i in 0..2 {
            let p = spot(TOWN, x + i as f32, z);
            let y = g.world.land.floor(p, 99.);
            g.world.heroes[i].place(p, y);
        }
    }
    fn start(s: &mut Session, n: usize) {
        at(s, 27., 73.);
        s.game.lock().unwrap().yard.order = Some(Order::Start(n));
        assert!(until(s, 4., |g| g.world.fighting()), "ninguém saiu");
    }
    /// Derruba todo mundo que estiver de pé, até o treino acabar.
    fn clear(s: &mut Session, secs: f32) -> bool {
        for _ in 0..(secs * 60.) as usize {
            {
                let mut g = s.game.lock().unwrap();
                if g.yard.now.is_none() {
                    return true;
                }
                let all: Vec<u32> = g
                    .world
                    .foes
                    .iter()
                    .filter(|f| f.fights())
                    .map(|f| f.id)
                    .collect();
                for id in all {
                    g.world.kill(id, Mode::Impact);
                }
            }
            run(s, 1. / 60. + 1e-4);
        }
        false
    }

    #[test]
    fn todo_treino_comeca_acaba_e_guarda_o_melhor_tempo() {
        let mut s = play(false);
        for (n, d) in DRILLS.iter().enumerate() {
            start(&mut s, n);
            assert!(clear(&mut s, 30.), "{} não acaba", d.id);
            let g = s.game.lock().unwrap();
            let score = g.yard.score.expect("o placar aparece");
            assert!(score.best && score.drill == n);
            assert_eq!(g.kit.records[d.id], score.t);
            assert!(!g.world.fighting() && g.fight.is_none());
        }
        // Mais devagar não apaga o melhor.
        let before = s.game.lock().unwrap().kit.records["aquecimento"];
        start(&mut s, 0);
        run(&mut s, 3.);
        assert!(clear(&mut s, 30.));
        let g = s.game.lock().unwrap();
        assert!(!g.yard.score.unwrap().best);
        assert_eq!(g.kit.records["aquecimento"], before);
    }

    /// Todos saem do lado de dentro da cerca, longe do abismo, e têm caminho até a dupla.
    #[test]
    fn quem_sai_do_alcapao_cai_dentro_do_patio() {
        let mut s = play(false);
        for (n, d) in DRILLS.iter().enumerate() {
            start(&mut s, n);
            run(&mut s, 1.5);
            let g = s.game.lock().unwrap();
            assert!(g.world.living() >= 3, "{}", d.id);
            // Quem já levou um tranco pode estar voando por cima do abismo.
            for f in g.world.foes.iter().filter(|f| f.fights() && f.y <= 0.) {
                assert!(within(f.at), "{:?} fora do pátio em {}", f.kind, f.at);
                assert!(
                    !g.world.cut_off(f.at),
                    "{:?} sem caminho em {}",
                    f.kind,
                    f.at
                );
            }
            drop(g);
            s.game.lock().unwrap().yard.order = Some(Order::Stop);
            run(&mut s, 0.2);
            let g = s.game.lock().unwrap();
            assert!(g.yard.now.is_none() && g.world.living() == 0);
        }
    }

    /// Quem sobe na muralha ainda está no treino, e os autômatos sobem atrás: é de lá que se
    /// joga alguém para a queda derrubar.
    #[test]
    fn os_automatos_sobem_a_muralha_atras_da_dupla() {
        // Com dois jogadores parados e sem o carro, para ninguém cair antes de subir.
        let mut s = play(true);
        start(&mut s, 0);
        at(&mut s, 30., 83.);
        {
            let mut g = s.game.lock().unwrap();
            g.world.immortal = true;
            g.world.machines.clear();
        }
        let up = until(&mut s, 14., |g| {
            let high = |f: &crate::game::rules::Foe| f.fights() && f.ground > 2.5 * CELL;
            g.world.foes.iter().any(high)
        });
        assert!(up, "ninguém subiu");
        assert!(s.game.lock().unwrap().yard.now.is_some(), "o treino segue");
    }

    #[test]
    fn sair_do_patio_acaba_o_treino() {
        let mut s = play(false);
        start(&mut s, 3);
        at(&mut s, 50., 76.);
        run(&mut s, 1.);
        assert!(
            s.game.lock().unwrap().yard.now.is_some(),
            "um passo fora não conta"
        );
        run(&mut s, 2.5);
        let g = s.game.lock().unwrap();
        assert!(g.yard.now.is_none() && g.yard.score.is_none());
        assert_eq!(
            g.world.living(),
            0,
            "ninguém corre atrás da dupla pela cidade"
        );
    }

    /// Cair no treino não é derrota: a dupla levanta do lado de fora, e a conta de quedas fica.
    #[test]
    fn cair_no_treino_nao_conta_como_queda() {
        let mut s = play(false);
        start(&mut s, 3);
        let falls = {
            let mut g = s.game.lock().unwrap();
            for h in &mut g.world.heroes {
                (h.hp, h.down) = (0., 99.);
            }
            g.kit.falls
        };
        run(&mut s, 4.);
        let mut s2 = s;
        let g = s2.game.lock().unwrap();
        assert!(g.yard.now.is_none() && g.fight.is_none() && g.world.living() == 0);
        assert_eq!(g.kit.falls, falls);
        assert!(g.world.heroes.iter().all(|h| h.able()), "os dois de pé");
        let door = g.spots(TOWN, 'T')[1];
        assert!(g.world.heroes[RUDEUS].at.distance(door) < 3.);
        drop(g);
        // E o próximo começa normalmente.
        start(&mut s2, 0);
    }

    /// Cada desafio paga uma vez, na hora, e o prêmio já vale.
    #[test]
    fn desafio_paga_uma_vez_e_vale_na_hora() {
        let s = play(false);
        let mut g = s.game.lock().unwrap();
        let saws = g.kit.has(Good::Part(Part::Saw));
        g.boast(Feat::Pit);
        g.boast(Feat::Pit);
        assert_eq!(g.kit.has(Good::Part(Part::Saw)), saws + 1);
        assert_eq!(g.yard.boasts.len(), 1);
        for f in Feat::ALL {
            g.boast(f);
        }
        assert_eq!(g.kit.feats.len(), 17);
        assert_eq!(g.kit.has(Good::Perk(Perk::Load)), 3);
        // Com os três de Carga, e sem guardião nenhum: 16 e 32 viram 22 e 44.
        let limits = g.world.limits;
        assert_eq!((limits.project, limits.field), (22, 44));
        assert!((g.world.heroes[MINE].max - 120.).abs() < 0.01);
        assert_eq!(g.world.mana_max(), 130.);
        assert!(g.kit.sound());
        // O save guarda, e a cidade refeita também.
        let text = ron::to_string(&g.kit).unwrap();
        assert_eq!(ron::from_str::<Kit>(&text).unwrap().feats, g.kit.feats);
        g.rebuild();
        assert!((g.world.heroes[RUDEUS].hp - 120.).abs() < 0.01);
        assert_eq!(g.world.limits, limits);
    }

    /// Antes da conversa na taverna ninguém conhece o quadro, e nada é pago.
    #[test]
    fn no_prologo_ninguem_ganha_desafio() {
        let s = play(false);
        let mut g = s.game.lock().unwrap();
        g.kit.errands.settled = false;
        g.boast(Feat::Pit);
        assert!(g.kit.feats.is_empty() && g.yard.boasts.is_empty());
    }

    /// Do quadro e do sargento se abre a tela, com a mesma tecla de conversar.
    #[test]
    fn a_tecla_de_conversar_abre_o_quadro_e_o_treino() {
        let mut s = play(false);
        let board = s.game.lock().unwrap().spots(TOWN, 'T')[0];
        let man = s.game.lock().unwrap().person_of(sergeant());
        for (p, leaf) in [(board, Leaf::Feats), (man + Vec2::Y * 0.9, Leaf::Drills)] {
            {
                let mut g = s.game.lock().unwrap();
                let y = g.world.land.floor(p, 99.);
                g.world.heroes[RUDEUS].place(p, y);
            }
            run(&mut s, 0.2);
            s.game.lock().unwrap().orders.mount[RUDEUS] = true;
            run(&mut s, 0.1);
            let mut g = s.game.lock().unwrap();
            assert_eq!(g.yard.open.take(), Some(leaf));
        }
    }

    /// Os dois portões do pátio deixam passar o carro da dupla.
    #[test]
    fn o_carro_entra_no_patio() {
        let s = play(false);
        let g = s.game.lock().unwrap();
        let land = &g.world.land;
        for (from, to) in [((45., 76.), (36., 76.)), ((22., 66.), (22., 73.))] {
            let (a, b) = (spot(TOWN, from.0, from.1), spot(TOWN, to.0, to.1));
            let side = (b - a).normalize().perp();
            // A dupla de bancos tem perto de dois blocos de largura.
            for off in [-1.5, 0., 1.5] {
                for k in 0..=40 {
                    let p = a.lerp(b, k as f32 / 40.) + side * off * CELL;
                    let i = land.find(p).unwrap();
                    assert!(
                        land.walkable(i),
                        "não passa em {:?}",
                        p / CELL - city::corner()
                    );
                }
            }
        }
    }
}
