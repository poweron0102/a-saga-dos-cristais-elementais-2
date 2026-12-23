//! Dados das fases: mapa, objetivos em sequência e ondas de inimigos.
//!
//! Legenda extra dos mapas: algarismos e as letras A, B, C e F marcam objetos
//! da fase (totens, trancas e placas), ligados pelos passos em `steps`.
use crate::game::{
    enemies::{BossKind, Kind},
    magic::Effect,
    maps::Plan,
};
use bevy::prelude::*;

pub type Wave = &'static [(Kind, u8)];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Goal {
    /// Alguém da dupla passa para o norte desta linha do mapa.
    Cross(i32),
    Waves(&'static [Wave]),
    /// Cada totem pede um elemento ou reação.
    Totems(&'static [(u8, Effect)]),
    /// Trancas acesas só por feixe refratado em prisma.
    Locks(&'static [u8]),
    /// Todas ocupadas ao mesmo tempo, por tantos segundos.
    Plates(&'static [u8], f32),
    Boss(BossKind),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Then {
    Nothing,
    /// Abre os portões internos com esta letra.
    Open(u8),
    /// Desliga um grupo de gêiseres.
    Calm(u8),
    /// Muda a direção do vento.
    Wind(Vec2),
    /// Esvazia os canais: a água vira chão.
    Drain,
}

#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub goal: Goal,
    pub then: Then,
    pub hint: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Peril {
    None,
    /// Gêiseres em fileiras alternadas.
    Geysers,
    /// Gêiseres em uma frente que varre o mapa.
    Sweep,
    /// Pedras do teto miram um herói.
    Rockfall,
    /// Rajadas na direção dada.
    Wind(Vec2),
    /// O canal começa congelado e o fogo o derrete.
    Frozen,
}

pub struct Stage {
    pub room: u8,
    pub name: &'static str,
    pub plan: Plan,
    pub peril: Peril,
    /// Marcas de objetos que também são gêiseres.
    pub hot: &'static [u8],
    pub steps: &'static [Step],
}

use Effect::*;
use Goal::*;
use Kind::{Automaton as A, Golem as G, Sentry as S, Shooter as L, Wasp as V};
use Then::*;

const fn step(goal: Goal, then: Then, hint: &'static str) -> Step {
    Step { goal, then, hint }
}

pub fn stage(room: u8) -> Option<&'static Stage> {
    STAGES.iter().find(|s| s.room == room)
}

pub static STAGES: &[Stage] = &[
    Stage {
        room: 10,
        name: "Escadaria das Brasas",
        peril: Peril::Geysers,
        hot: b"2",
        plan: &[
            "##*##rrr##*##",
            "#f##.rrr.##f#",
            ".....===.....",
            "#fsssssssssf#",
            "#esswssswsse#",
            "#sssswswssss#",
            "#csswssswssc#",
            "#essssssssse#",
            "###f#EEE#f###",
            ".....===.....",
            "..#fsssssf#..",
            "..ssss2ssssm.",
            "..#fsssssf#..",
            ".....===.....",
            "...##DDD##...",
            ".#fsssssssf#.",
            ".#essssssse#.",
            ".#ss1vsssss#.",
            ".#cssssssse#.",
            ".#f#.rrr.#f#.",
            "....#r@r#....",
        ],
        steps: &[
            step(
                Totems(&[(b'1', Water)]),
                Nothing,
                "Mine: Água (2) e dispare (J) no totem azul.",
            ),
            step(Waves(&[&[(A, 2)]]), Open(b'D'), "Derrote os autômatos."),
            step(
                Plates(b"2", 3.),
                Open(b'E'),
                "Mine: Água (2) e Área (K) esfriam o gêiser. Fiquem na placa por 3 s.",
            ),
            step(
                Waves(&[&[(V, 3)], &[(A, 2), (L, 2)]]),
                Nothing,
                "Lute entre as fileiras de gêiseres.",
            ),
        ],
    },
    Stage {
        room: 11,
        name: "Câmara das Válvulas",
        peril: Peril::Geysers,
        hot: b"",
        plan: &[
            "###*##rrr##*###",
            "#ff#..rrr..#ff#",
            "#esss.===.ssse#",
            "#ss3sssssssssm#",
            "#sssxxsssxxsss#",
            "#ssxxsxsxsxxss#",
            "#fsssssssssssf#",
            "#ssswwsssww2ss#",
            "#sswwswswswwss#",
            "#essssscssssse#",
            "#sssvvsssvvsss#",
            "#ss1vsvsvsvsss#",
            "#fsssssssssssf#",
            "#ccsssssssssce#",
            "###f#srrrs#f###",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[
            step(
                Waves(&[&[(A, 2), (L, 1)]]),
                Nothing,
                "Três grupos de gêiseres. Derrote a guarda primeiro.",
            ),
            step(
                Totems(&[(b'1', Water)]),
                Calm(b'v'),
                "Mine: Água (2) no totem desliga os gêiseres do sul.",
            ),
            step(
                Waves(&[&[(V, 3)]]),
                Nothing,
                "Vespas! Esquive da linha marcada.",
            ),
            step(
                Totems(&[(b'2', Ice)]),
                Calm(b'w'),
                "Mine: Gelo, que é Água (2) e Ar (4), desliga o meio.",
            ),
            step(Waves(&[&[(A, 2), (L, 2)]]), Nothing, "Derrote a onda."),
            step(
                Totems(&[(b'3', Steam)]),
                Calm(b'x'),
                "Mine: Vapor, que é Fogo (1) e Água (2), desliga o norte.",
            ),
            step(
                Waves(&[&[(A, 2), (V, 4)]]),
                Nothing,
                "Última onda da câmara.",
            ),
        ],
    },
    Stage {
        room: 12,
        name: "Ponte dos Foles",
        peril: Peril::Sweep,
        hot: b"",
        plan: &[
            "##*##rrr##*##",
            "#f##.rrr.##f#",
            ".....===.....",
            "#fsesssssesf#",
            "#3sssssssss4#",
            "#sssxsssxsss#",
            "#csssssssssc#",
            "#essssxsssse#",
            "#fsssssssssf#",
            "####.EEE.####",
            "....vvvvv....",
            "....vvvvv....",
            ".#s1vvvvv....",
            ".#ssvvvvvss#.",
            "....vvvvv2s#.",
            "....vvvvv....",
            "....vvvvv....",
            "..##.DDD.##..",
            ".#fsssssssf#.",
            ".#essssssse#.",
            ".#cssssssscm.",
            ".##f#rrr#f##.",
            "....#r@r#....",
        ],
        steps: &[
            step(
                Waves(&[&[(A, 2), (L, 2)]]),
                Open(b'D'),
                "Limpe a entrada da ponte.",
            ),
            step(
                Plates(b"12", 0.6),
                Open(b'E'),
                "Uma placa em cada abrigo. Deixe uma estrutura ou o parceiro numa delas.",
            ),
            step(
                Locks(b"34"),
                Nothing,
                "Implante (E) no meio, à vista das duas trancas.",
            ),
            step(
                Waves(&[&[(V, 4), (L, 1)], &[(G, 1), (L, 2), (V, 2)]]),
                Nothing,
                "Golem de brasa! Ataque pelas costas ou derreta a armadura.",
            ),
        ],
    },
    Stage {
        room: 13,
        name: "Trono da Salamandra",
        peril: Peril::None,
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "#f##..rrr..##f#",
            "..fsssssssssf..",
            ".fsssssssssssf.",
            ".sssssssssssss.",
            ".sss#sssss#sss.",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            ".sss#sssss#sss.",
            ".sssssssssssss.",
            ".fsssssssssssf.",
            "..fsssssssssf..",
            "......===......",
            "....#srrrs#....",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[step(
            Boss(BossKind::Ignara),
            Nothing,
            "Ignara inchou? Mine lança Água. Rudeus corre para trás de um pilar.",
        )],
    },
    Stage {
        room: 20,
        name: "Cais Afogado",
        peril: Peril::None,
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "#f#...rrr...#f#",
            "......===......",
            "#fsesssssssesf#",
            "#csssssssssssc#",
            "#essssssssssse#",
            "#sssss~~~sssss#",
            "#2ss~~~~~~~sss#",
            "#~~~~~~~~~~~~~#",
            "#~~~~~s3s~~~~~#",
            "#~~~~~sss~~~~m#",
            "#~~~~~~~~~~~~~#",
            "#~~~~~~~~~~~~~#",
            "#sssssssssssss#",
            "#ses1sssssssec#",
            "#f#sssssssss#f#",
            "..##..===..##..",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[
            step(
                Totems(&[(b'1', Ice)]),
                Nothing,
                "Mine: Gelo é Água (2) e Ar (4). Dispare (J) no totem.",
            ),
            step(
                Cross(5),
                Nothing,
                "Mine: Gelo sobre a água cria uma ponte por 10 s. Atravessem.",
            ),
            step(Waves(&[&[(A, 2)]]), Nothing, "Derrote os autômatos."),
            step(
                Plates(b"23", 0.6),
                Nothing,
                "Uma placa fica na ilhota. Congele o caminho e deixe algo sobre cada uma.",
            ),
            step(
                Waves(&[&[(A, 2), (L, 1)], &[(A, 1), (L, 1), (S, 1)]]),
                Nothing,
                "A Sentinela cura os outros. Derrube-a primeiro.",
            ),
        ],
    },
    Stage {
        room: 21,
        name: "Salão das Comportas",
        peril: Peril::None,
        hot: b"",
        plan: &[
            "###*##rrr##*###",
            "#fff#.rrr.#fff#",
            ".....#DDD#.....",
            "#fsesssssssesf#",
            "#ssssssssssssc#",
            "#1s~~~~~~~~~s2#",
            "#ss~~~~~~~~~ss#",
            "#ss~~~sss~~~ss#",
            "#e#~~~sss~~~#e#",
            "#ss~~~sss~~~ss#",
            "#ss~~~~~~~~~ss#",
            "#3s~~~~~~~~~s4#",
            "#sssssssssssss#",
            "#cssesssssessm#",
            "###f#srrrs#f###",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[
            step(
                Waves(&[&[(A, 3), (L, 1)]]),
                Nothing,
                "Derrote a guarda do salão.",
            ),
            step(
                Locks(b"12"),
                Drain,
                "Implante (E) na ilha central. Gelo abre o caminho.",
            ),
            step(
                Waves(&[&[(A, 2), (S, 1)], &[(A, 1), (L, 2), (S, 1)]]),
                Nothing,
                "O salão secou. Lute no piso recém-aberto.",
            ),
            step(
                Totems(&[(b'3', Water), (b'4', Roots)]),
                Open(b'D'),
                "Mine: Água (2) num totem. Raízes, que é Água (2) e Terra (3), no outro.",
            ),
        ],
    },
    Stage {
        room: 22,
        name: "Canal Invertido",
        peril: Peril::Frozen,
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "#f##..rrr..##f#",
            "......===......",
            "#fsesssssssesf#",
            "#csssssssssss3#",
            "#essssssssssse#",
            "#~~~~~~~~~~~~~#",
            "#~~~~~~~~~~~~~#",
            "#~ss~~~~~~~ss~#",
            "#~s1~~~~~~~2s~#",
            "#~~~~~~~~~~~~~#",
            "#~~~~~~~~~~~~~#",
            "#~~~~~~m~~~~~~#",
            "#sssssssssssss#",
            "#4ssssssssssse#",
            "#f#ssssssssc#f#",
            "..##..===..##..",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[
            step(
                Waves(&[&[(A, 4)]]),
                Nothing,
                "Mine: Fogo (1) em Área (K) derrete o gelo e afunda quem vem por ele.",
            ),
            step(
                Plates(b"12", 0.6),
                Nothing,
                "Duas ilhotas, duas placas: uma estrutura e um herói, ou duas estruturas.",
            ),
            step(
                Waves(&[&[(A, 2), (L, 2), (S, 1)]]),
                Nothing,
                "Derrote a onda. Cuidado com o gelo sob seus pés.",
            ),
            step(
                Totems(&[(b'3', Fire), (b'4', Ice)]),
                Nothing,
                "Mine: Fogo (1) ao norte. Gelo, que é Água (2) e Ar (4), ao sul.",
            ),
            step(
                Waves(&[&[(G, 1), (L, 1), (S, 1)]]),
                Nothing,
                "Golem com Sentinela. Separe os dois.",
            ),
        ],
    },
    Stage {
        room: 23,
        name: "Poço da Maré-Funda",
        peril: Peril::None,
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "#f##..rrr..##f#",
            "#sss~~~~~~~sss#",
            "#sss~~~1~~~sss#",
            "#ssss~~~~~ssss#",
            "#sssssssssssss#",
            "#~~sssssssss~~#",
            "#~2~sssssss~3~#",
            "#~~sssssssss~~#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#f#sssssssss#f#",
            "......===......",
            "....#srrrs#....",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[step(
            Boss(BossKind::Mare),
            Nothing,
            "Com a cabeça fora d'água e as barbatanas acesas, use Gelo, Terra ou Raízes.",
        )],
    },
    Stage {
        room: 30,
        name: "Galeria Rachada",
        peril: Peril::None,
        hot: b"",
        plan: &[
            "##*##rrr##*##",
            "#####rrr#####",
            "#fsss===sssf#",
            "#essssssssse#",
            "#sssssssssss#",
            "#cssss*ssssc#",
            "#essssssssse#",
            "####.EEE.####",
            "#2sRsssssss3#",
            "#ssRssssssss#",
            "#mRRssesssse#",
            "#f##.DDD.##f#",
            "#ssssssssss.#",
            "#essssssss.1#",
            "#ssssRRsss..#",
            "#cssssssssse#",
            "#f##srrrs##f#",
            "...##rrr##...",
            "...###@###...",
        ],
        steps: &[
            step(
                Totems(&[(b'1', Shards)]),
                Open(b'D'),
                "Mine: Estilhaços é Terra (3) e Ar (4). O totem está além do vão.",
            ),
            step(Waves(&[&[(A, 2), (L, 1)]]), Nothing, "Derrote a patrulha."),
            step(
                Plates(b"23", 0.6),
                Open(b'E'),
                "Quebre a rocha rachada com o martelo ou Explosão e ocupe as duas placas.",
            ),
            step(
                Waves(&[&[(G, 1)], &[(A, 1), (L, 1)]]),
                Nothing,
                "O Golem protege a frente. Dê a volta, ou use Ar e Estilhaços.",
            ),
        ],
    },
    Stage {
        room: 31,
        name: "Mina dos Ecos",
        peril: Peril::Rockfall,
        hot: b"",
        plan: &[
            "###*##rrr##*###",
            "#f#..#rrr#..#f#",
            "#..#..DDD..#..#",
            "#fsesssssssesf#",
            "#1sRsssssssRs2#",
            "#ssRsss*sssRss#",
            "#RRsssssssssRR#",
            "#essss*s*sssse#",
            "#sssssssssssss#",
            "#csssss*sssssc#",
            "#essssssssssse#",
            "#mRssssssssssf#",
            "###f#srrrs#f###",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[
            step(
                Waves(&[&[(G, 1), (A, 1)]]),
                Nothing,
                "O teto mira em você. Leve o Golem para baixo da sombra.",
            ),
            step(
                Locks(b"12"),
                Open(b'D'),
                "Quebre as rochas e implante (E) à vista das duas trancas.",
            ),
            step(
                Waves(&[&[(A, 2), (L, 2)], &[(G, 1), (A, 1), (L, 1)]]),
                Nothing,
                "Use as pedras do teto a seu favor.",
            ),
        ],
    },
    Stage {
        room: 32,
        name: "Ossuário de Pedra",
        peril: Peril::None,
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "#f##..rrr..##f#",
            "#####.===.#####",
            "#fesssssssssef#",
            "#4sssssssssss5#",
            "#sssssssssssss#",
            "#e*sssssssss*e#",
            "#ssRssRsRssRss#",
            "#sssssssssssss#",
            "#1sssss3sssss2#",
            "#sssssssssssss#",
            "#ssRssRsRssRss#",
            "#c*sssssssss*c#",
            "#sssssssssssss#",
            "#essssssssssse#",
            "#f##ssssssR#mf#",
            "..##..rrr..##..",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[
            step(
                Waves(&[&[(L, 4)]]),
                Nothing,
                "Atiradores! As rochas protegem os dois lados. Escolha qual quebrar.",
            ),
            step(
                Plates(b"123", 0.6),
                Nothing,
                "Três placas: projetos leves gastam menos Carga.",
            ),
            step(Waves(&[&[(A, 3), (L, 1)]]), Nothing, "Derrote a onda."),
            step(
                Totems(&[(b'4', Blast), (b'5', Roots)]),
                Nothing,
                "Mine: Explosão é Fogo (1) e Ar (4). Raízes é Água (2) e Terra (3).",
            ),
            step(
                Waves(&[&[(G, 1), (L, 1)], &[(G, 1)]]),
                Nothing,
                "Dois Golens. Mantenha distância entre eles.",
            ),
        ],
    },
    Stage {
        room: 33,
        name: "Câmara do Colosso",
        peril: Peril::None,
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "####..rrr..####",
            "#fsssssssssssf#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#ssRsssssssRss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#ssRsssssssRss#",
            "#sssssssssssss#",
            "#fsssssssssssf#",
            "####..rrr..####",
            "....#srrrs#....",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[step(
            Boss(BossKind::Bragao),
            Nothing,
            "Arranque as três placas com Ar, Explosão ou Estilhaços. O martelo também serve.",
        )],
    },
    Stage {
        room: 40,
        name: "Pátio dos Moinhos",
        peril: Peril::Wind(Vec2::X),
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "......rrr......",
            "......===......",
            "#fsesssssssesf#",
            "#csssssssssssc#",
            "#essssssssssse#",
            "......===......",
            "......===......",
            "#f....===....f#",
            "#sssssssssssss#",
            "#2sssssssssssm#",
            "#essssssssssse#",
            "#f....===....f#",
            "......===......",
            "#sssssssssssss#",
            "#csssss1sssssc#",
            "#f##srrrrrs##f#",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[
            step(
                // Mais longo que a pausa entre rajadas: obriga a resistir a uma.
                Plates(b"1", 5.5),
                Nothing,
                "Segure a placa durante a rajada. Escudo (K) ou estrutura não saem do lugar.",
            ),
            step(Waves(&[&[(A, 2)]]), Nothing, "Derrote os autômatos."),
            step(
                Totems(&[(b'2', Air)]),
                Wind(Vec2::NEG_Y),
                "Mine: Ar (4) no totem gira o moinho e muda o vento.",
            ),
            step(
                Waves(&[&[(V, 3)], &[(A, 2), (L, 1), (V, 2)]]),
                Nothing,
                "O vento agora sopra para o norte. Aproveite o embalo.",
            ),
        ],
    },
    Stage {
        room: 41,
        name: "Ponte dos Ventos",
        peril: Peril::Wind(Vec2::X),
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "......rrr......",
            "......===......",
            "#fsesssssssesf#",
            "#csssssssssssc#",
            "#essssssssssse#",
            "####..DDD..####",
            "......===......",
            "3s....===....s4",
            "ss====ese====ss",
            "......sss......",
            "......===......",
            "1s....===....s2",
            "ss====sss====ss",
            "m.....===......",
            "......===......",
            "#essssssssssse#",
            "#csssssssssssc#",
            "#f##srrrrrs##f#",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[
            step(
                Waves(&[&[(L, 2), (V, 2)]]),
                Nothing,
                "Blocos fazem sombra de vento. Construa um abrigo.",
            ),
            step(
                Plates(b"12", 0.6),
                Nothing,
                "Placas em braços opostos. O vento leva heróis, mas não estruturas.",
            ),
            step(
                Locks(b"34"),
                Open(b'D'),
                "Implante (E) no cruzamento norte, à vista das duas trancas.",
            ),
            step(
                Waves(&[&[(V, 4), (A, 1)], &[(A, 2), (L, 2), (V, 2)]]),
                Nothing,
                "Última defesa da torre.",
            ),
        ],
    },
    Stage {
        room: 42,
        name: "Coroa da Tormenta",
        peril: Peril::Wind(Vec2::NEG_X),
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "......rrr......",
            "......===......",
            "..#fsssssssf#..",
            ".#essssssssse#.",
            "#ss3sssssssss5#",
            "#sssss...sssss#",
            "#esss.....ssse#",
            "#sss.......sss#",
            "#esss.....ssse#",
            "#sssss...ssssm#",
            "#1sssssssssss2#",
            ".#essss4sssse#.",
            "..#fsssssssf#..",
            "..##.srrrs.##..",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[
            step(
                Waves(&[&[(V, 4), (L, 1)]]),
                Wind(Vec2::X),
                "O vento muda a cada objetivo.",
            ),
            step(
                Totems(&[(b'1', Earth), (b'2', Roots)]),
                Wind(Vec2::Y),
                "Mine: Terra (3) a oeste. Raízes, que é Água (2) e Terra (3), a leste.",
            ),
            step(
                Waves(&[&[(A, 3), (L, 2)]]),
                Wind(Vec2::NEG_X),
                "A parede de antes pode estar no caminho agora.",
            ),
            step(
                Locks(b"345"),
                Nothing,
                "Implante (E) ao norte do anel, à vista das três trancas.",
            ),
            step(
                Waves(&[&[(G, 1), (L, 1), (V, 3)]]),
                Nothing,
                "O Golem não sai do lugar. Use o vento contra as Vespas.",
            ),
        ],
    },
    Stage {
        room: 43,
        name: "Ninho da Tempestade",
        peril: Peril::None,
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "......rrr......",
            "....sssssss....",
            "..sssssssssss..",
            ".sssssssssssss.",
            ".sssssssssssss.",
            "sssssssssssssss",
            "sssssssssssssss",
            "sssssssssssssss",
            "sssssssssssssss",
            ".sssssssssssss.",
            ".sssssssssssss.",
            "..sssssssssss..",
            "....sssssss....",
            "......===......",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[step(
            Boss(BossKind::Zefira),
            Nothing,
            "Asas abertas? Use Terra, Raízes ou Fogo para derrubá-la. Aparar três penas também serve.",
        )],
    },
    Stage {
        room: 50,
        name: "Convergência",
        peril: Peril::Geysers,
        hot: b"12",
        plan: &[
            "##*####rrr####*##",
            "#fff###DDD###fff#",
            "#fesssssssssssef#",
            "#Asss#sssss#sssB#",
            "#ssss#sssss#ssss#",
            "#v1vss#sss#ss~~~#",
            "#sssssssssssss~3#",
            "#v2vsssssssss~~~#",
            "#essss*sss*sssse#",
            "#sssssssssss4sss#",
            "#5Rsssssssssss7s#",
            "#RRssssssssssss.#",
            "#Rsss#sssss#ss..#",
            "#6Rss#sssss#ss8s#",
            "#CsssssssssssssF#",
            "#cem##srrrs##ecc#",
            "#####.#r@r#.#####",
        ],
        steps: &[
            step(
                Plates(b"12", 1.),
                Nothing,
                "Mine: Água (2) em Área (K) esfria as placas. Ocupem as duas.",
            ),
            step(
                Waves(&[&[(A, 2), (L, 2), (V, 2)]]),
                Calm(b'v'),
                "O Reator reage. Defenda-se.",
            ),
            step(
                Totems(&[(b'3', Ice), (b'4', Roots)]),
                Nothing,
                "Mine: Gelo é Água (2) e Ar (4). Raízes é Água (2) e Terra (3).",
            ),
            step(
                Waves(&[&[(A, 2), (L, 1), (S, 1)]]),
                Nothing,
                "Derrote a onda.",
            ),
            step(
                Locks(b"56"),
                Nothing,
                "Ala da Terra: quebre as rochas e implante (E) à vista das trancas.",
            ),
            step(
                Waves(&[&[(G, 1), (A, 2), (L, 1)]]),
                Wind(Vec2::X),
                "Derrote a onda.",
            ),
            step(
                Plates(b"78", 1.),
                Nothing,
                "Ala do Ar: ocupe as duas placas contra o vento.",
            ),
            step(
                Locks(b"ABCF"),
                Open(b'D'),
                "No centro, um só acende as quatro cores.",
            ),
            step(
                Waves(&[&[(V, 4), (L, 2)], &[(G, 1), (S, 1), (A, 2), (L, 1), (V, 1)]]),
                Nothing,
                "Tudo que você aprendeu, de uma vez.",
            ),
        ],
    },
    Stage {
        room: 51,
        name: "Coroa Prismática",
        peril: Peril::None,
        hot: b"",
        plan: &[
            "##*###rrr###*##",
            "####..rrr..####",
            "#*sssssssssss*#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#sssssssssssss#",
            "#*sssssssssss*#",
            "####..rrr..####",
            "....#srrrs#....",
            "....#srrrs#....",
            "....##r@r##....",
        ],
        steps: &[step(
            Boss(BossKind::Aurelia),
            Nothing,
            "O escudo cai com a runa que vence a cor atual.",
        )],
    },
];

pub const VILLAGE_PLAN: Plan = &[
    "tttttttttt###tttttttttt",
    "ttttttttt##h##ttttttttt",
    "ttttttttt##h##ttttttttt",
    "tttthtthtg#h#gthtthtttt",
    "tgggrggrggrrrggrggrgggt",
    "tggggrrrrrrrrrrrrrggggt",
    "tggggggggrrrrrggggggggt",
    "tggghhhggrrrrrgghhhgggt",
    "tggghhhggrrrrrgghhhgggt",
    "~ggghhhrrrooorrrhhhgggt",
    "~~ggrrrrrrooorrrrrrgggt",
    "~~==rrrrrrooorrrrrrgggt",
    "~~==ggggrrrrrrrggggggtt",
    "~~ggggggrrrrrrrgssssstt",
    "~tghhhggggrrrggrssssstt",
    "ttghhhrrrrrrrrrrssssstt",
    "ttghhhggggr@rgggssssstt",
    "ttggggggggrrrggggggtttt",
    "tttgggggggrrrgggggttttt",
    "tttttttttt===tttttttttt",
    "tttttttttt===tttttttttt",
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::maps::{Terrain, object, solid};

    /// Marcas usadas pelos objetivos de uma fase, com as que viram obstáculo.
    fn marks(goal: Goal) -> Vec<u8> {
        match goal {
            Totems(t) => t.iter().map(|t| t.0).collect(),
            Locks(m) | Plates(m, _) => m.to_vec(),
            _ => vec![],
        }
    }

    #[test]
    fn every_stage_can_be_finished() {
        for stage in STAGES {
            let room = stage.room;
            for (i, row) in stage.plan.iter().enumerate() {
                assert_eq!(row.len(), stage.plan[0].len(), "fase {room}, linha {i}");
                assert!(row.is_ascii(), "fase {room}, linha {i}");
            }
            let mut t = Terrain::new(room, stage.plan);
            let used: Vec<u8> = stage.steps.iter().flat_map(|s| marks(s.goal)).collect();
            for (p, tile) in t.cells() {
                if object(tile) {
                    assert!(
                        used.contains(&tile) || room == 23,
                        "fase {room}: marca solta em {p}"
                    );
                }
            }
            // Com portões abertos, rochas quebradas e canais congelados, tudo é alcançável.
            for y in 0..t.size.y {
                for x in 0..t.size.x {
                    let c = IVec2::new(x, y);
                    if matches!(t.tile(c), b'D' | b'E' | b'R' | b'~') {
                        t.set(c, b's');
                    }
                }
            }
            let reach = t.reachable(t.spawn);
            assert!(reach.contains(&t.gate), "fase {room}: saída isolada");
            let calm = stage.steps.iter().all(|s| matches!(s.goal, Boss(_)));
            assert_eq!(
                t.marks(b'm').count(),
                usize::from(!calm),
                "fase {room}: memória"
            );
            assert!(calm || t.marks(b'e').count() >= 4, "fase {room}: reforços");
            // Totens podem ficar além de um vão, ao alcance de um projétil.
            let far: Vec<u8> = stage
                .steps
                .iter()
                .filter(|s| matches!(s.goal, Totems(_) | Locks(_)))
                .flat_map(|s| marks(s.goal))
                .collect();
            for tile in used.iter().copied().chain(*b"me") {
                for p in t.marks(tile) {
                    let ok = if far.contains(&tile) {
                        reach.iter().any(|r| r.distance(p) < 8.)
                    } else {
                        reach.contains(&p)
                    };
                    assert!(ok, "fase {room}: {} em {p}", tile as char);
                }
            }
            // Cada grupo de trancas cabe num único prisma bem colocado.
            for s in stage.steps {
                let Locks(list) = s.goal else { continue };
                let locks: Vec<Vec2> = list.iter().flat_map(|m| t.marks(*m)).collect();
                let sees = |a: Vec2, b: Vec2| {
                    let n = (a.distance(b) * 5.) as i32;
                    a.distance(b) < 20.
                        && (0..=n).all(|i| !solid(t.tile_at(a.lerp(b, i as f32 / n.max(1) as f32))))
                };
                assert!(
                    reach
                        .iter()
                        .any(|p| !object(t.tile_at(*p)) && locks.iter().all(|l| sees(*p, *l))),
                    "fase {room}: trancas {list:?} sem prisma possível"
                );
            }
            for tile in &used {
                assert_eq!(t.marks(*tile).count(), 1, "fase {room}: {}", *tile as char);
            }
            for s in stage.steps {
                if let Open(d) = s.then {
                    assert!(stage.plan.iter().any(|r| r.as_bytes().contains(&d)));
                }
                if let Waves(waves) = s.goal {
                    for w in waves {
                        assert!(w.iter().map(|w| w.1).sum::<u8>() <= 6);
                    }
                }
            }
        }
    }
}
