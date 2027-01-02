//! A planta da cidade e de cada interior. Aqui está o chão, a altura e o lugar de cada
//! coisa. O desenho das construções fica em `view/town.rs`.
//!
//! A cidade sobe do portão, ao sul, até a torre do relógio, ao norte, em três andares de
//! três blocos. A câmera olha do sul: casa alta fica sempre do lado norte da rua, e do
//! lado sul só o que é baixo.
//!
//! Marcas: `r` `m` a dupla, `X` o carro, `1` a `5` as portas (soleira e saída), `A` as
//! casas da sopa, `V` a Varga, `G` os guardas da muralha, `N` o Nilo, `T` o quadro do pátio
//! e o portão dele, `h` os alçapões, `E` os barris de treino, `C` o
//! povoado de fora do muro, `Q` o lado de fora das quatro saídas: Fogo, Água, Terra e Ar,
//! e `q` o lado de dentro delas.
//! Nos interiores, `S` é a saída.
use super::super::{
    rooms::{Build, Prop},
    sculpt::*,
};
use crate::game::rules::land::Tile;
use bevy::prelude::*;
use std::ops::Range;

type Span = Range<i32>;

/// Altura de cada andar da cidade.
const MIDDLE: f32 = 3.;
pub const UPPER: f32 = 6.;

/// Uma casa: o bloco que as regras e a sombra conhecem, com o telhado em degraus, e a
/// casca que `view/town.rs` desenha por fora dele.
fn house(s: &mut Sculptor, x: Span, z: Span, floor: f32, tall: f32, build: Build) {
    let eave = floor + tall;
    s.block(x.clone(), z.clone(), eave, Ground::Brick);
    let gable = matches!(build, Build::Home(_, true));
    for j in z.start + 1..z.end - 1 {
        for i in x.start + 1..x.end - 1 {
            let (k, all) = if gable { (i, &x) } else { (j, &z) };
            let up = (k - all.start).min(all.end - 1 - k).min(5) as f32;
            s.block(i..i + 1, j..j + 1, eave + up * 0.5, Ground::Plank);
        }
    }
    let middle = |r: &Span| (r.start + r.end) as f32 / 2.;
    s.props([Prop::Town(middle(&x), middle(&z), build)]);
}

/// Casa de morador.
fn home(s: &mut Sculptor, x: Span, z: Span, floor: f32, tall: f32, gable: bool) {
    let size = (x.len() as f32, z.len() as f32, tall);
    house(s, x, z, floor, tall, Build::Home(size, gable));
}

/// Porta ainda fechada na parede do sul: a folha é parede, e a soleira fica do lado de fora,
/// encostada nela. `posts` são as casas dos pilares do pórtico, na fileira da soleira.
fn shut(s: &mut Sculptor, c: char, x: i32, z: i32, posts: &[i32]) {
    s.mark(
        c,
        &[(x as f32, z as f32 + 0.55), (x as f32, z as f32 + 2.5)],
    );
    for i in posts {
        s.tile(*i..*i + 1, z..z + 1, Tile::Wall);
    }
}

/// Vão de porta aberto na parede do sul, com a soleira dentro dela e uma tocha de cada
/// lado. A marca leva a soleira e o lugar de quem sai.
fn door(s: &mut Sculptor, c: char, x: i32, z: i32, floor: f32, lit: bool) {
    s.floor(x - 1..x + 1, z - 1..z, floor, Ground::Plank)
        .mark(c, &[(x as f32, z as f32 - 0.5), (x as f32, z as f32 + 1.7)]);
    if lit {
        let z = z as f32 + 0.6;
        s.props([
            Prop::Torch(x as f32 - 1.8, z),
            Prop::Torch(x as f32 + 1.8, z),
        ]);
    }
}

pub fn town(s: &mut Sculptor) {
    use Ground::*;
    grounds(s);
    village(s);
    walls(s);
    river(s);
    // Ruas: a principal sobe do portão à praça, e as outras duas cortam a cidade de uma
    // saída à outra.
    s.floor(47..53, 69..86, 0., Cobble)
        .floor(15..85, 63..69, 0., Cobble)
        .floor(46..54, 50..63, 0., Cobble)
        .stairs(46..54, 44..50, 0.5)
        .floor(15..85, 37..43, MIDDLE, Cobble)
        .floor(46..54, 34..44, MIDDLE, Cobble)
        .stairs(46..54, 28..34, MIDDLE + 0.5);

    // ---- Andar de baixo, ao norte da rua: a oficina fechada e a taverna, frente a frente.
    house(s, 35..45, 52..62, 0., 4., Build::Workshop);
    door(s, '2', 40, 62, 0., false);
    house(s, 56..69, 52..62, 0., 4.5, Build::Tavern);
    door(s, '1', 63, 62, 0., true);
    home(s, 16..22, 51..56, 0., 4.2, true);
    home(s, 24..30, 55..62, 0., 4., false);
    home(s, 71..77, 55..62, 0., 4.3, true);
    home(s, 79..84, 51..56, 0., 4., false);
    // ---- Ao sul da rua só o que é baixo: o pátio de treino, a horta e uma casinha.
    training(s);
    for z in [71, 74, 77] {
        s.floor(60..72, z..z + 2, 0.5, Slabs);
    }
    home(s, 76..82, 73..79, 0., 2.5, false);

    // ---- Andar do meio: a Ordem a oeste e o Conclave a leste.
    house(s, 21..34, 25..36, MIDDLE, 5., Build::Order);
    shut(s, '4', 28, 36, &[26, 29]);
    s.block(26..28, 27..30, MIDDLE + 19., Iron);
    // O Conclave: um corpo comprido e baixo, para não tapar quem está na praça, o do meio um
    // andar mais alto e a cúpula em cima dele.
    s.tile(57..81, 35..36, Tile::Wall)
        .block(57..81, 29..35, MIDDLE + 4.4, Stone)
        .block(58..80, 31..34, MIDDLE + 5.6, Stone)
        .block(63..75, 27..36, MIDDLE + 6.9, Stone);
    for (r, up) in [(3.5, 12.), (3.1, 14.5), (1.9, 16.2), (0.8, 19.)] {
        s.disc(69., 31.3, r, MIDDLE + up, Stone);
    }
    s.tile(63..75, 27..36, Tile::Wall)
        .props([Prop::Town(69., 31., Build::Conclave)]);
    shut(s, '3', 69, 36, &[65, 67, 70, 72]);
    home(s, 15..20, 25..30, MIDDLE, 3.6, false);
    // Uma loja baixa ao lado da escada, que da praça não tapa ninguém.
    home(s, 37..43, 31..36, MIDDLE, 2.6, false);

    // ---- Os quatro cristais partidos, cada um perto da saída do seu Veio.
    for (x, z, floor) in [
        (17.6, 33.2, MIDDLE),
        (19., 59.4, 0.),
        (81.6, 59.4, 0.),
        (83.4, 31., MIDDLE),
    ] {
        s.disc(x, z, 1.6, floor + 8.5, Mosaic)
            .tile(
                x as i32 - 3..x as i32 + 4,
                z as i32 - 2..z as i32 + 3,
                Tile::Wall,
            )
            .props([Prop::Town(x, z, Build::Shard)]);
    }
    // O passeio por cima do andar de baixo, com mureta na beirada.
    s.yard(16..45, 43..49, MIDDLE, Grass)
        .yard(55..84, 43..49, MIDDLE, Grass)
        .block(15..46, 49..50, MIDDLE + 0.5, Brick)
        .block(54..85, 49..50, MIDDLE + 0.5, Brick)
        .block(45..46, 44..49, MIDDLE + 0.5, Brick)
        .block(54..55, 44..49, MIDDLE + 0.5, Brick);

    // ---- Praça do relógio.
    s.floor(37..65, 15..28, UPPER, Cobble)
        .disc(50., 21.5, 5., UPPER, Mosaic);
    // A torre, na proporção em que o prólogo a mostra do alto da montanha.
    for (r, up) in [(5.8, 5.5), (4.7, 13.), (3.1, 34.)] {
        s.disc(50., 10., r, UPPER + up, Brick);
    }
    s.tile(43..57, 4..16, Tile::Wall)
        .props([Prop::Town(50., 10., Build::Clock)]);
    shut(s, '5', 50, 16, &[48, 51]);

    // ---- Quem mora onde.
    s.mark('A', &[(27., 63.), (41., 37.), (79., 80.)])
        .mark('V', &[(45.8, 77.)])
        .mark('G', &[(22., 83.), (26., 83.), (70., 83.)])
        .mark('X', &[(48., 98.4)])
        .mark('r', &[(49., 101.)])
        .mark('m', &[(51., 101.6)]);
    s.props([
        Prop::Torch(46.2, 87.),
        Prop::Torch(53.8, 87.),
        Prop::Brazier(44.4, 78.6),
        Prop::Brazier(55.4, 64.4),
        Prop::Crates(36.4, 63.2, 2),
        Prop::Town(32.5, 58., Build::Well),
        Prop::Town(46.2, 61.2, Build::Logs),
        Prop::Town(57.4, 70.6, Build::Stall(0x8a4a3c)),
        Prop::Town(74.4, 70.8, Build::Stall(0x4f6a72)),
        // O barco do Nilo.
        Prop::Town(7., 73., Build::Boat),
        Prop::Crates(11.6, 79., 3),
        Prop::Crates(11.4, 58., 2),
    ]);
    for z in [72., 75., 78.] {
        s.props([Prop::Town(66., z, Build::Crops(11.6))]);
    }
    // Os postes, nas beiradas das ruas e nos cantos da praça.
    for (x, z) in [
        (18., 68.6),
        (33., 68.6),
        (46.4, 69.6),
        (54.2, 70.4),
        (69.8, 69.6),
        (81., 69.6),
        (45.4, 62.6),
        (55.2, 51.2),
        (44.8, 51.2),
        (22.6, 43.6),
        (34., 43.6),
        (44.6, 43.4),
        (55.4, 43.4),
        (66., 43.6),
        (77.6, 43.6),
        (38.2, 26.),
        (61.8, 26.),
        (38.6, 16.6),
        (61.4, 16.6),
    ] {
        s.props([Prop::Town(x, z, Build::Lamp)]);
    }
    // O passeio, com as árvores que a cidade plantou e os bancos.
    for (x, z) in [
        (20., 46.8),
        (29.4, 47.2),
        (40., 46.6),
        (60.4, 46.8),
        (71.4, 47.2),
        (81.4, 46.6),
    ] {
        s.props([Prop::Town(x, z, Build::Tree)]);
    }
    for x in [25., 36.8, 63.6, 75.] {
        s.props([Prop::Town(x, 45.6, Build::Bench)]);
    }
}

/// O pátio de treino, encostado na muralha: 24 por 12 blocos. O abismo se abriu no dia em que
/// os cristais racharam, e os guardas acharam serventia para ele. A escada da muralha sobe
/// daqui de dentro: lá de cima se joga alguém de uma boa altura.
fn training(s: &mut Sculptor) {
    s.yard(15..41, 69..82, 0., Ground::Dirt)
        .hole(21..27, 75..79)
        .stakes(15..16, 69..82)
        .stakes(30..40, 69..70)
        .floor(38..40, 80..82, 3., Ground::Stone);
    for k in 0..6 {
        s.floor(32 + k..33 + k, 80..82, 0.5 * (k + 1) as f32, Ground::Stair);
    }
    s.mark('T', &[(43.2, 72.9), (43., 76.)])
        .mark('h', &[(28.6, 73.), (18.8, 73.), (36.6, 74.6), (31., 77.4)])
        .mark(
            'E',
            &[
                (38.6, 71.3),
                (33.2, 71.3),
                (17.4, 74.6),
                (17.6, 79.8),
                (34., 78.6),
                (28.6, 78.6),
            ],
        );
    s.props([
        // Dois portões: o da rua das casas e o do lado da rua principal, perto do quadro.
        Prop::Town(17.8, 69.5, Build::Stockade(3.6, false)),
        Prop::Town(27.2, 69.5, Build::Stockade(5.6, false)),
        Prop::Town(40.5, 71.5, Build::Stockade(4.6, true)),
        Prop::Town(40.5, 80.1, Build::Stockade(3.8, true)),
        Prop::Town(43.2, 71.2, Build::Notices),
        Prop::Town(18.8, 71.1, Build::Rack),
        Prop::Town(25., 70.9, Build::Dummy),
        Prop::Town(26.9, 70.7, Build::Dummy),
        Prop::Town(28.8, 70.9, Build::Dummy),
        Prop::Torch(20.2, 70.6),
        Prop::Torch(39.4, 78.6),
        Prop::Town(28.6, 73., Build::Hatch),
        Prop::Town(18.8, 73., Build::Hatch),
        Prop::Town(36.6, 74.6, Build::Hatch),
        Prop::Town(31., 77.4, Build::Hatch),
    ]);
}

/// O chão dos três andares.
fn grounds(s: &mut Sculptor) {
    use Ground::*;
    s.floor(15..85, 50..82, 0., Dirt)
        .yard(15..46, 50..63, 0., Stone)
        .yard(54..85, 50..63, 0., Stone)
        .yard(54..85, 69..82, 0., Grass)
        .floor(15..85, 24..50, MIDDLE, Stone)
        .floor(36..66, 5..28, UPPER, Stone);
    // Os muros de arrimo da praça sobem do andar do meio.
    s.block(34..36, 24..28, UPPER + 0.5, Brick)
        .block(66..68, 24..28, UPPER + 0.5, Brick)
        .block(36..46, 27..28, UPPER + 0.5, Brick)
        .block(54..66, 27..28, UPPER + 0.5, Brick);
}

/// Do lado de fora do portão o morro da cidade desce para o sul em patamares tortos, com
/// uma colina de cada lado da estrada. É a altura do chão dali.
fn foothill(p: Vec2) -> f32 {
    let ease = |k: f32| {
        let k = k.clamp(0., 1.);
        k * k * (3. - 2. * k)
    };
    let knoll = |x: f32, z: f32, r: f32, up: f32| up * ease(1. - p.distance(Vec2::new(x, z)) / r);
    let z = p.y + (drift(p, 9., 21) - 0.5) * 8.;
    let down = 2. * ease((z - 90.) / 7.) + 2. * ease((z - 101.) / 7.);
    knoll(25., 95., 12., 4.5) + knoll(77., 94., 12., 4.) + knoll(38., 107., 8., 2.) - down
}

/// O povoado de fora do muro: quem não coube lá dentro, a horta deles e a estrada, que
/// segue até sumir de vista. `C` é onde os moradores daqui ficam.
fn village(s: &mut Sculptor) {
    use Ground::*;
    /// Dali para o sul ninguém passa.
    const END: i32 = 107;
    for j in 85..END {
        for i in 20..82 {
            let p = Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
            // A borda serpenteia, e para lá dela a paisagem é que manda.
            let wave = |along: f32, salt: i32| drift(Vec2::new(along, 0.), 5., salt) * 5.;
            if p.x < 20. + wave(p.y, 22) || p.x > 82. - wave(p.y, 23) {
                continue;
            }
            let kind = if drift(p, 4., 24) > 0.8 { Dirt } else { Grass };
            s.floor(i..i + 1, j..j + 1, snap(foothill(p), 0.5), kind);
        }
    }
    s.trail(
        &[
            (50., 85., 0.),
            (50., 91., 0.),
            (50., 96., -1.5),
            (49.5, 103., -2.),
            (46., 113., -3.5),
            (44., 124., -4.),
            (47., 136., -3.),
        ],
        6.,
        Dirt,
    );
    for (x, z, gable) in [
        (36..42, 88..93, false),
        (25..31, 91..96, true),
        (57..63, 87..92, true),
        (69..76, 90..95, false),
    ] {
        hut(s, x, z, gable);
    }
    // Caminhos de terra batida, da estrada até cada porta.
    for (from, to) in [
        ((48., 96.5), (39., 94.5)),
        ((39., 95.), (28.5, 97.5)),
        ((52., 95.5), (60., 93.5)),
        ((60., 94.), (72., 96.5)),
    ] {
        let (a, b) = (Vec2::from(from), Vec2::from(to));
        for k in 0..60 {
            let p = a.lerp(b, k as f32 / 59.);
            let p = p + Vec2::Y * (drift(p, 4., 25) - 0.5) * 1.6;
            let (i, j) = (p.x as i32, p.y as i32);
            for (i, j) in [(i, j), (i, j + 1)] {
                let top = s.top(i, j);
                s.floor(i..i + 1, j..j + 1, top, Dirt);
            }
        }
    }
    // O poço, num chão liso ao lado do caminho.
    let bed = snap(foothill(Vec2::new(44.5, 99.5)), 0.5);
    s.floor(43..46, 98..101, bed, Dirt);
    // A horta, cavada na encosta, e a cerca baixa dela.
    let bed = snap(foothill(Vec2::new(62., 101.)), 0.5);
    s.floor(57..68, 98..104, bed, Grass);
    for z in [99, 101, 103] {
        s.floor(58..67, z..z + 1, bed + 0.5, Slabs);
    }
    // A estrada continua, mas daqui para trás não se volta.
    s.tile(36..60, END..136, Tile::Wall);
    s.mark(
        'C',
        &[
            (41., 95.),
            (29., 98.),
            (58.5, 94.),
            (73., 97.),
            (55.6, 101.),
        ],
    );
    s.props([
        Prop::Milestone(54.4, 94.),
        Prop::Torch(46.2, 97.),
        Prop::Torch(53.6, 104.),
        Prop::Torch(41.4, 112.),
        Prop::Crates(43.4, 92.4, 2),
        Prop::Crates(68., 94.6, 2),
        Prop::Cart(64.6, 95.6),
        Prop::Blocks(33.4, 95.4, 3),
        Prop::Town(44.5, 99.5, Build::Well),
        Prop::Town(62.5, 97.7, Build::Fence(11., false)),
        Prop::Town(56.8, 101., Build::Fence(6., true)),
        Prop::Town(33., 90.6, Build::Logs),
        Prop::Town(66., 92.4, Build::Logs),
        Prop::Town(62.5, 99.5, Build::Crops(8.6)),
        Prop::Town(62.5, 101.5, Build::Crops(8.6)),
        Prop::Town(62.5, 103.5, Build::Crops(8.6)),
    ]);
}

/// Casinha de aldeão, no nível do chão em frente dela. A porta é só de ver.
fn hut(s: &mut Sculptor, x: Span, z: Span, gable: bool) {
    let front = Vec2::new((x.start + x.end) as f32 / 2., z.end as f32 + 0.5);
    let floor = snap(foothill(front), 0.5);
    s.floor(
        x.start - 1..x.end + 1,
        z.start - 1..z.end + 2,
        floor,
        Ground::Dirt,
    );
    home(s, x, z, floor, 2.5, gable);
}

/// A muralha. A do sul se sobe pela escada do pátio, e em cima dela os guardas passam frio. Nas
/// quatro saídas dos Veios, portões fechados.
fn walls(s: &mut Sculptor) {
    use Ground::*;
    // Sul: passeio de ronda com parapeito do lado de fora.
    for x in [13..47, 53..87] {
        s.floor(x.clone(), 82..84, 3., Stone)
            .block(x, 84..85, 3.5, Brick);
    }
    s.block(44..47, 82..85, 4.5, Brick)
        .block(53..56, 82..85, 4.5, Brick)
        .props([
            Prop::Town(45.5, 83.5, Build::Turret(false)),
            Prop::Town(54.5, 83.5, Build::Turret(false)),
            Prop::Town(50., 83.5, Build::Gate),
        ]);
    // Oeste e leste, por andar. A do leste é baixa, e a da beira do rio também: a câmera
    // olha por cima delas.
    s.block(13..15, 69..82, 1., Brick)
        .block(13..15, 50..63, 1., Brick)
        .block(13..15, 43..50, MIDDLE + 4., Brick)
        .block(13..15, 22..37, MIDDLE + 4., Brick)
        .block(85..87, 69..82, 2., Brick)
        .block(85..87, 50..63, 2., Brick)
        .block(85..87, 43..50, MIDDLE + 2., Brick)
        .block(85..87, 22..37, MIDDLE + 2., Brick);
    // Norte, dando a volta na praça.
    s.block(15..36, 22..24, MIDDLE + 5., Brick)
        .block(66..85, 22..24, MIDDLE + 5., Brick)
        .block(34..36, 3..24, UPPER + 2.5, Brick)
        .block(66..68, 3..24, UPPER + 1., Brick)
        .block(36..66, 3..5, UPPER + 3., Brick);
    // As ameias, uma casa sim e outra não. Nos cantos do norte, torreões com telhado.
    for (x, z) in [
        (13..44, 84..85),
        (56..87, 84..85),
        (13..14, 69..82),
        (13..14, 50..63),
        (13..14, 43..50),
        (13..14, 24..37),
        (86..87, 69..82),
        (86..87, 50..63),
        (86..87, 43..50),
        (86..87, 24..37),
        (34..35, 6..22),
        (67..68, 6..22),
        (38..65, 3..4),
    ] {
        for (i, j) in x.flat_map(|i| z.clone().map(move |j| (i, j))) {
            if (i + j) % 2 == 0 {
                let top = s.top(i, j);
                s.block(i..i + 1, j..j + 1, top + 0.7, Brick);
            }
        }
    }
    s.props([
        Prop::Town(35.5, 4.5, Build::Turret(true)),
        Prop::Town(66.5, 4.5, Build::Turret(true)),
    ]);
    // As duas estradas do leste seguem até a beirada do mapa, para fora de vista.
    s.trail(
        &[
            (87.5, 40., MIDDLE),
            (92., 40., MIDDLE),
            (96., 40.6, 1.),
            (124., 46., 1.),
        ],
        6.,
        Dirt,
    )
    .trail(
        &[(87.5, 66., 0.), (100., 67., 0.), (124., 72., 0.)],
        6.,
        Dirt,
    )
    .tile(98..124, 30..80, Tile::Wall);
    // As saídas: Fogo e Ar no andar do meio, Água e Terra no de baixo.
    s.floor(13..15, 37..43, MIDDLE, Cobble)
        .tile(13..14, 37..43, Tile::Gate)
        .floor(85..87, 37..43, MIDDLE, Cobble)
        .tile(86..87, 37..43, Tile::Gate)
        .floor(85..87, 63..69, 0., Cobble)
        .tile(86..87, 63..69, Tile::Gate)
        .floor(13..15, 63..69, 0., Cobble)
        .mark('Q', &[(10.5, 40.), (-10.5, 66.), (90.5, 66.), (90.5, 40.)])
        .mark('q', &[(15., 40.), (-8.2, 66.), (85.2, 66.), (85.2, 40.)]);
}

/// O rio a oeste, baixo, com o cais, o barco encalhado e as duas pontes. Do lado de cá
/// ficou à mostra uma faixa de pedra, e é nela que o barco está preso.
fn river(s: &mut Sculptor) {
    use Ground::*;
    /// De onde a onde o rio aparece, e a parte em que se pode descer ao leito.
    const LONG: Span = 10..136;
    const SHORE: Span = 50..82;
    s.floor(10..13, 55..82, 0., Plank)
        .floor(6..10, LONG, -2., Rock)
        .floor(-9..-6, LONG, -2., Rock)
        .river(-6..6, LONG, -2.);
    // Pedras que a água deixou de fora.
    for (x, z, w, h) in [
        (-3, 54, 3, 2),
        (1, 60, 2, 2),
        (-5, 73, 2, 3),
        (2, 77, 3, 2),
        (-1, 46, 3, 2),
    ] {
        s.floor(x..x + w, z..z + h, -2., Rock)
            .block(x..x + 1, z..z + 1, -1.5, Rock);
    }
    s.block(6..8, 71..75, -1.9, Rock).mark('N', &[(11.4, 73.)]);
    // A rampa do cais até o leito: é por ela que os carrinhos puxam o barco.
    for k in 0..4 {
        s.floor(9 - k..10 - k, 57..61, -0.5 * (k + 1) as f32, Stair);
    }
    // Rio acima e rio abaixo o leito continua, mas ninguém passa.
    s.tile(-9..10, LONG.start..SHORE.start, Tile::Wall).tile(
        -9..10,
        SHORE.end..LONG.end,
        Tile::Wall,
    );
    // A outra margem, e a ponte da Água com a cancela na ponta de lá.
    s.floor(-12..-9, 10..136, 0., Grass)
        .tile(-12..-9, 10..136, Tile::Wall)
        .floor(-12..-9, 63..69, 0., Cobble)
        .deck(-9..10, 63..69, 0.)
        .floor(10..13, 63..69, 0., Cobble)
        .tile(-10..-9, 63..69, Tile::Gate);
    // A estrada do Fogo passa bem mais alto, na altura do andar do meio.
    s.floor(9..13, 37..43, MIDDLE, Cobble)
        .floor(-12..-9, 37..43, MIDDLE, Cobble)
        .deck(-9..9, 37..43, MIDDLE);
    far_roads(s);
}

/// Para onde vão as duas estradas do outro lado do rio. Dali ninguém passa: é para se ver da
/// ponte que elas levam a algum lugar.
fn far_roads(s: &mut Sculptor) {
    use Ground::*;
    // A do Fogo entra na encosta por um túnel.
    for j in 32..48 {
        for i in -22..-15 {
            let p = Vec2::new(i as f32, j as f32);
            // O paredão cai para os lados, e por cima da boca é sempre alto.
            let aside = ((p.y - 39.5).abs() - 4.).max(0.);
            let top = 6.5 + snap(drift(p, 3., 31) * 2.5, 0.5) - snap(aside * 0.8, 0.5);
            let kind = if i < -17 && drift(p, 3., 32) > 0.4 {
                Grass
            } else {
                Rock
            };
            s.block(i..i + 1, j..j + 1, MIDDLE + top, kind);
        }
    }
    s.floor(-15..-12, 37..43, MIDDLE, Cobble)
        .props([Prop::Town(-15., 40., Build::Tunnel)]);
    // A da Água dobra para o sul e acompanha o rio até sumir de vista.
    s.trail(
        &[
            (-13.5, 66., 0.),
            (-15., 70., 0.),
            (-15.5, 78., 0.),
            (-14.5, 92., 0.),
            (-15.5, 112., 0.),
            (-14.5, 136., 0.),
        ],
        5.,
        Dirt,
    )
    .props([
        Prop::Milestone(-11.2, 70.4),
        Prop::Town(-11., 61.8, Build::Lamp),
        Prop::Town(-11., 82., Build::Fence(9., true)),
    ])
    .tile(-24..-12, 10..136, Tile::Wall);
}

/// A taverna da Odete: o fogão ao fundo, a Ordem a oeste, o Conclave a leste e a única
/// mesa vazia no meio. `O` a Odete, `B` a Brasa, `L` o Selênio, `P` os lugares do meio.
pub fn tavern(s: &mut Sculptor) {
    use Ground::*;
    shell(s, 20, 14, 4., Plank, 9..11);
    s.block(8..12, 1..2, 4., Stone);
    // O fogão, o balcão, as duas mesas compridas e a do meio. Quem os desenha é a tela: aqui
    // é só por onde não se passa.
    for (x, z) in [
        (8..12, 2..4),
        (13..18, 3..4),
        (17..19, 1..3),
        (4..6, 4..10),
        (14..16, 6..11),
        (9..11, 6..8),
    ] {
        s.block(x, z, 0.04, Plank);
    }
    s.mark('O', &[(10.9, 4.6)])
        .mark('B', &[(7.5, 6.8)])
        .mark('L', &[(12.5, 6.9)])
        .mark('P', &[(9.3, 5.4), (10.7, 5.4)])
        .mark('r', &[(9.3, 11.4)])
        .mark('m', &[(10.7, 11.6)]);
    s.props([
        Prop::Town(10., 7., Build::Inn),
        Prop::Torch(1.5, 12.2),
        Prop::Torch(18.4, 12.2),
    ]);
}

/// A oficina fechada do casal, cheia de máquina pela metade. No fundo, o alçapão do porão.
/// `P` é o alçapão.
pub fn workshop(s: &mut Sculptor) {
    use Ground::*;
    shell(s, 17, 13, 4., Plank, 7..9);
    // As duas bancadas e a máquina pela metade.
    for (x, z) in [(2..8, 1..3), (1..2, 5..10), (6..9, 6..8)] {
        s.block(x, z, 0.04, Plank);
    }
    // A escada do alçapão desce para o norte, com uma mureta em volta.
    for k in 0..4 {
        s.floor(12..14, 6 - k..7 - k, -0.5 * (k + 1) as f32, Stair);
    }
    s.block(11..12, 3..7, 0.5, Plank)
        .block(14..15, 3..7, 0.5, Plank)
        .block(11..15, 2..3, 0.5, Plank)
        .mark('P', &[(13., 3.9), (13., 8.3)])
        .mark('r', &[(7.3, 10.2)])
        .mark('m', &[(8.7, 10.4)]);
    s.props([
        Prop::Town(8.5, 6.5, Build::Atelier),
        Prop::Scrap(3.8, 10.6, 6),
        Prop::Scrap(14.2, 10.2, 5),
        Prop::Crates(15., 1.9, 2),
    ]);
}

/// O porão da oficina fechada. `F` a Faísca, `D` o desenho, `L` o lampião.
pub fn cellar(s: &mut Sculptor) {
    use Ground::*;
    shell(s, 14, 10, 3.5, Stone, 9..11);
    // A escada do alçapão, que aqui dentro desce para o norte.
    for k in 0..3 {
        s.floor(9..11, 9 + k..10 + k, 0.5 * (k + 1) as f32, Stair);
    }
    s.block(8..9, 10..12, 1.5, Rock)
        .block(11..12, 10..12, 1.5, Rock)
        .block(2..9, 1..2, 0.04, Stone)
        .block(1..2, 3..7, 0.04, Stone)
        .mark('S', &[(10., 11.6)])
        .mark('r', &[(9.4, 7.8)])
        .mark('m', &[(10.6, 7.4)])
        .mark('F', &[(3., 7.6)])
        .mark('D', &[(4.5, 2.8)])
        .mark('L', &[(8., 2.4)]);
    s.props([
        Prop::Town(7., 5., Build::Vault),
        Prop::Gear(10.2, 1.5, 2.4, 0.),
        Prop::Scrap(12., 7.8, 4),
    ]);
}

/// Casa de boneca: parede alta ao norte e a oeste, rodapé ao sul e a leste, por onde a
/// câmera olha, e o vão da porta no rodapé do sul.
fn shell(s: &mut Sculptor, wide: i32, deep: i32, tall: f32, floor: Ground, way: Span) {
    use Ground::*;
    s.floor(1..wide - 1, 1..deep - 1, 0., floor)
        .block(0..wide, 0..1, tall, Brick)
        .block(0..1, 1..deep, tall, Brick)
        .block(wide - 1..wide, 1..deep, 0.5, Brick)
        .block(1..wide - 1, deep - 1..deep, 0.5, Brick)
        .floor(way.clone(), deep - 1..deep, 0., Mosaic);
    if tall >= 4. {
        let x = (way.start + way.end) as f32 / 2.;
        s.mark('S', &[(x, deep as f32 - 0.4)]);
    }
}
