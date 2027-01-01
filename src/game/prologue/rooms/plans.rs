//! A planta de cada área do prólogo e dos caminhos entre elas. O que acontece em cada
//! uma está em `script.rs`.
//!
//! Marcas: `r` `m` a dupla, `1` a `5` postos de inimigo, `i` `j` item, `X` a máquina
//! velha, `7` a `9` baús de lado, `E` barril, `M` o salão dos moldes, `F` o fim.
use super::{super::sculpt::*, Prop};
use crate::game::{rules::land::Tile, visuals::surfaces::noise};
use bevy::prelude::*;

/// Passagem da entrada: um corredor curto no sul. É onde a dupla recomeça a área.
fn entry(s: &mut Sculptor, x: i32, z: i32, top: f32) {
    s.floor(x - 3..x + 3, z..z + 7, top, Ground::Cobble)
        .ruin(x - 4..x - 3, z + 1..z + 7, top + 3., 1.6)
        .mark('r', &[(x as f32 - 1.1, z as f32 + 3.)])
        .mark('m', &[(x as f32 + 1.1, z as f32 + 3.6)]);
}

// ---------- 1. Portão da Forja ----------
pub fn gate(s: &mut Sculptor) {
    use Ground::*;
    // A estrada da pedreira, do outro lado do portão.
    s.trail(
        &[(17., 1., 4.5), (18., -5., 4.5), (17., -10., 4.5)],
        6.,
        Dirt,
    );
    // Pátio do norte, um bloco e meio acima do corredor de raízes.
    s.yard(1..33, 7..26, 3., Stone)
        .floor(10..24, 12..22, 3., Stone)
        .hole(12..22, 14..19)
        .floor(15..19, 21..26, 3., Cobble);
    // Patamar do portão e a escada até ele.
    s.floor(12..22, 0..7, 4.5, Stone)
        .stairs(14..20, 7..9, 3.5)
        .floor(14..20, 0..3, 4.5, Cobble)
        .tile(14..20, 3..5, Tile::Gate)
        .block(8..14, 1..5, 9., Brick)
        .block(20..26, 1..5, 9., Brick);
    // Posto do lançador: um bloco acima, com degrau em volta.
    s.floor(24..29, 8..12, 4., Brick)
        .floor(23..24, 9..12, 3.5, Stair)
        .ruin(6..9, 9..11, 6., 1.);
    // Corredor tomado pelas raízes, atrás do portão, com o canto que o fogo descobre.
    s.floor(14..20, 26..36, 1.5, Dirt)
        .stairs(14..20, 24..27, 1.5)
        .tile(14..20, 27..34, Tile::Root)
        .floor(20..26, 30..32, 1.5, Dirt)
        .tile(20..26, 30..32, Tile::Root)
        .yard(26..32, 27..35, 1.5, Grass)
        .floor(26..30, 29..33, 1.5, Dirt)
        .block(10..14, 26..36, 5., Rock);
    // Pátio do sul.
    s.yard(1..33, 36..52, 0., Grass)
        .floor(13..21, 35..52, 0., Dirt)
        .floor(13..21, 37..41, 0., Cobble)
        .hole(12..22, 41..46)
        .floor(9..12, 40..47, 0., Dirt)
        .floor(22..25, 40..47, 0., Dirt);
    // O portão da abertura. Aqui está só o pé dos muros: o que se vê é `Prop::Portal`. As
    // raízes tapam a porta, descem a escada e se espalham na frente dela.
    s.floor(5..29, 37..38, 0., Cobble)
        .block(5..14, 33..36, 3.5, Brick)
        .block(20..29, 33..36, 3.5, Brick)
        .block(5..11, 36..37, 0.5, Brick)
        .block(23..29, 36..37, 0.5, Brick)
        .block(11..14, 36..37, 3.5, Brick)
        .block(20..23, 36..37, 3.5, Brick)
        .stairs(14..20, 34..37, 0.)
        .tile(14..20, 34..37, Tile::Root)
        .tile(15..21, 37..38, Tile::Root);
    // Perto o bastante para o portão já aparecer quando o jogo começa.
    entry(s, 17, 47, 0.);
    s.stakes(0..1, 38..48)
        .stakes(0..1, 10..20)
        .stakes(32..33, 14..21)
        .stakes(32..33, 40..47);
    s.rough(1..33, 7..52, |p| {
        (p.x - 17.).abs() > 7. && !(p.y > 8. && p.y < 13. && p.x > 21.)
    });
    s.mark('1', &[(7., 39.), (27., 39.), (17., 39.4)])
        .mark('3', &[(6.5, 11.), (28., 16.), (5.5, 20.), (28.5, 23.)])
        .mark('4', &[(26.5, 10.)])
        .mark('9', &[(29.4, 31.)])
        .mark('E', &[(6.5, 23.5), (29., 13.4)]);
    s.props([
        Prop::Arch(17., 4.),
        Prop::Brazier(12.8, 6.),
        Prop::Brazier(21.2, 6.),
        Prop::Portal(17., 36.),
        Prop::Torch(13.4, 47.4),
        Prop::Torch(20.6, 47.4),
        Prop::Column(10., 24.2, 3.2),
        Prop::Column(24., 24.2, 1.6),
        Prop::Column(4.4, 45., 1.4),
        Prop::Milestone(21.6, 49.6),
        Prop::Crates(30., 49.4, 3),
        Prop::Crates(3.6, 9.6, 2),
        Prop::Crystal(29.8, 28.6, 0x6fb6ff),
        Prop::Gear(9.6, 7.4, 3.6, 0.22),
        Prop::Gear(24.4, 7.4, 3.6, -0.22),
    ]);
}

// ---------- 2. A pedreira ----------
/// Fileiras de cada trecho da estrada que afundou, do sul para o norte.
pub const SUNK: [std::ops::Range<i32>; 3] = [10..13, 7..10, 5..7];

/// De onde saiu a pedra do portão: bancadas de terra que descem até um fundo com
/// cristais, e um corte na montanha em que a estrada afundou.
pub fn quarry(s: &mut Sculptor) {
    use Ground::*;
    // Bancada de cima, por onde a estrada chega.
    s.yard(2..28, 31..52, 0., Dirt);
    entry(s, 12, 50, 0.);
    s.floor(9..15, 50..58, 0., Dirt);
    // A cava, um bloco por bancada.
    s.yard(20..49, 20..49, -1., Dirt)
        .yard(23..48, 22..48, -1., Rock)
        .yard(26..47, 25..47, -3., Dirt)
        .trail(
            &[(16., 37., 0.), (23., 37., -1.), (30., 36., -3.)],
            4.,
            Stair,
        )
        // O fim da escada cedeu: dá para pular para dentro, e não para voltar.
        .sink(25..31, 32..41, Stair, Slabs, |_, _| -3.);
    // O morrinho do cristal: terra revirada em volta da pedra que o segurava.
    s.disc(30.5, 29.5, 2.9, -2.5, Dirt)
        .disc(30.5, 29.5, 1.5, -2., Rock);
    // Poço que encheu quando pararam de bombear. A ilha fica para quem voltar.
    s.river(33..45, 33..45, -3.)
        .floor(37..41, 37..41, -3., Rock)
        .floor(38..40, 38..40, -2.5, Rock);
    // Beirada do norte e o corte que atravessa a estrada.
    s.yard(24..46, 12..20, 1.5, Stone)
        .floor(20..48, 5..13, 1.5, Rock)
        .gap(20..48, 5..13)
        .trail(
            &[
                (12., 50., 0.),
                (12., 38., 0.),
                (15., 27., 0.),
                (22., 19.5, 1.),
                (31., 16.5, 1.5),
                (36., 15., 1.5),
            ],
            5.,
            Dirt,
        )
        .floor(33..39, 13..16, 1.5, Cobble)
        .yard(29..43, 0..5, 1.5, Stone)
        .floor(33..39, 3..5, 1.5, Cobble)
        .trail(&[(36., 4., 1.5), (36., 1., 2.)], 6., Cobble);
    // A estrada está lá embaixo, inteira, em cima do barranco que cedeu.
    s.slope(29..43, 5..13, -6., Dirt)
        .slope(31..41, 5..13, -3.5, Dirt)
        .floor(33..39, 5..13, 1.5, Cobble);
    for (z, low) in SUNK.into_iter().zip([-0.5, -1.5, -0.5]) {
        s.sink(33..39, z, Cobble, Slabs, |x, z| {
            // Um canto mais alto deixa voltar quem pulou para dentro.
            if z == 12 && x < 35 {
                0.5
            } else {
                low + 0.5 * f32::from(noise(x, z).is_multiple_of(4))
            }
        });
    }
    s.rough(2..28, 31..52, |p| {
        (p.x - 13.).abs() > 4. && (p.y - 37.).abs() > 4.
    });
    // O caminho para o ferro-velho.
    s.trail(
        &[(36., 1., 2.), (37., -4., 2.5), (36., -11., 3.5)],
        6.,
        Dirt,
    );
    s.mark('1', &[(7., 40.), (18., 34.), (18.4, 42.5)])
        .mark('3', &[(28., 33.), (35., 28.5), (39.5, 29.), (28.5, 41.)])
        .mark('4', &[(23., 45.)])
        .mark('i', &[(30.5, 29.5)])
        .mark('9', &[(39., 39.)])
        .mark('E', &[(24.6, 30.4), (42.4, 29.6)]);
    s.props([
        Prop::Torch(8.6, 48.4),
        Prop::Torch(15.6, 48.4),
        Prop::Crane(21.8, 27.),
        Prop::Rails(24.6, 43.6, 6., 0),
        Prop::Cart(24.6, 44.6),
        Prop::Rails(35.4, 26.8, 8., 1),
        Prop::Cart(38., 26.8),
        Prop::Crystal(33.4, 27.2, 0x8ce440),
        Prop::Crystal(27.4, 27.2, 0x8ce440),
        Prop::Crystal(44.8, 31.4, 0x8ce440),
        Prop::Crystal(4.6, 34.4, 0x8ce440),
        Prop::Crates(5.4, 46.6, 3),
        Prop::Crates(43.2, 18.4, 2),
        Prop::Column(31.8, 14.6, 3.4),
        Prop::Column(41.4, 1.5, 1.4),
        Prop::Torch(32.2, 3.6),
        Prop::Torch(39.8, 14.4),
        // Pedra cortada à espera do vagão, e uma debaixo do guindaste.
        Prop::Blocks(21.4, 47.6, 6),
        Prop::Blocks(41.4, 27., 8),
        Prop::Blocks(25.7, 28.8, 3),
        // Cristais que nascem do chão, em volta do verde e no fim da estrada.
        Prop::Sprouts(28.2, 31.4, 0x8ce440),
        Prop::Sprouts(33., 30.9, 0x8ce440),
        Prop::Sprouts(30.2, 26.9, 0xffc24a),
        Prop::Sprouts(30.8, 1.9, 0x8ce440),
        Prop::Sprouts(39.9, 2.9, 0x6fb6ff),
        Prop::Sprouts(41.5, -0.5, 0x8ce440),
    ]);
}

// ---------- 3. O ferro-velho ----------
pub fn scrapyard(s: &mut Sculptor) {
    use Ground::*;
    // Depois da rachadura a estrada sobe para o passo.
    s.trail(&[(17., 1., 2.5), (16., -5., 3.), (17., -11., 4.)], 6., Dirt);
    // Beco do norte, fechado pela rachadura.
    s.floor(12..22, 0..8, 2.5, Stone)
        .tile(14..20, 4..6, Tile::Cracked)
        .block(9..14, 1..6, 7., Rock)
        .block(20..25, 1..6, 7., Rock)
        .floor(14..20, 0..4, 2.5, Cobble);
    s.yard(1..33, 7..23, 2., Dirt)
        .floor(11..23, 8..22, 2., Stone)
        .stairs(14..20, 7..8, 2.5)
        .block(6..9, 11..14, 4., Iron)
        .block(25..27, 10..12, 3.5, Iron)
        // O corpo do monte cavado: ninguém o atravessa.
        .block(3..9, 13..16, 3., Iron);
    // Escada de lajes: por aqui o carrinho já passa.
    s.floor(14..20, 22..28, 1.5, Stone)
        .stairs(14..20, 22..26, 0.5)
        .tile(14..20, 26..28, Tile::Gate)
        .floor(14..20, 26..28, 0., Cobble)
        .tile(14..20, 26..28, Tile::Gate)
        .block(10..14, 24..27, 4.5, Brick)
        .block(20..24, 24..27, 4.5, Brick);
    s.yard(1..33, 27..45, 0., Dirt)
        .floor(10..24, 28..45, 0., Stone);
    // Nicho atrás da outra rachadura.
    s.floor(1..6, 36..40, 0., Dirt)
        .floor(6..8, 36..40, 0., Dirt)
        .tile(6..8, 36..40, Tile::Cracked)
        .block(1..8, 34..36, 2.5, Rock)
        .block(1..7, 40..41, 1., Rock);
    entry(s, 17, 43, 0.);
    s.stakes(0..1, 9..20).stakes(32..33, 11..19);
    s.rough(1..33, 8..45, |p| {
        (p.x - 17.).abs() > 9. && !(p.y > 33. && p.y < 42. && p.x < 10.)
    });
    s.mark('X', &[(17., 33.)])
        .mark('i', &[(9.5, 34.)])
        .mark('2', &[(4.5, 30.), (29.5, 30.5), (29.5, 41.)])
        .mark('4', &[(5., 9.5), (29., 9.), (4.5, 20.), (29.5, 20.)])
        .mark('9', &[(3.2, 38.)]);
    s.props([
        Prop::Scrap(28., 35.4, 7),
        Prop::Scrap(4.4, 32.4, 5),
        Prop::Scrap(26.4, 43.2, 5),
        // O monte pela metade, e o trilho que levou o resto para o norte.
        Prop::Heap(6.1, 14.6, 0),
        Prop::Rails(9.7, 18.2, 9.2, 1),
        Prop::Rails(14.4, 13.5, 10., 0),
        Prop::Rails(14.4, 7., 2., 0),
        Prop::Scrap(30.2, 14.6, 5),
        Prop::Scrap(8.8, 42.6, 4),
        Prop::Brazier(13., 29.4),
        Prop::Brazier(21., 29.4),
        Prop::Torch(12.6, 9.4),
        Prop::Torch(21.4, 9.4),
        Prop::Crates(24.6, 20.8, 3),
        Prop::Pipe(30.6, 27.6, 3.4),
        Prop::Gear(7., 25.6, 4.2, 0.18),
        Prop::Gear(27.4, 24.8, 3.2, -0.25),
        Prop::Arch(17., 2.6),
    ]);
}

// ---------- 4. O passo dos ventos ----------
/// Crista de montanha sem morro em volta, só abismo. O vento leva quem não segura.
pub fn gale(s: &mut Sculptor) {
    use Ground::*;
    // Platô da chegada.
    s.yard(31..50, 42..56, 1., Grass)
        .floor(37..43, 55..64, 0., Cobble)
        .stairs(37..43, 53..56, 0.);
    entry(s, 40, 57, 0.);
    // A crista, estreita, até a praça.
    s.trail(
        &[
            (40., 53., 1.),
            (37., 46., 1.),
            (31., 40., 2.),
            (27., 34., 3.),
        ],
        5.,
        Stone,
    );
    s.disc(23., 25., 10.6, 3., Stone)
        .disc(23., 25., 4.6, 3., Mosaic);
    for j in 16..34 {
        for i in 14..32 {
            let d = Vec2::new(i as f32 + 0.5 - 23., j as f32 + 0.5 - 25.).length();
            if (5.6..6.6).contains(&d) {
                s.floor(i..i + 1, j..j + 1, 3., Cobble);
            }
        }
    }
    // O pico do cristal, numa ponta que o vento varre por todos os lados. É alto para o
    // vale aparecer dali por cima da crista inteira.
    s.trail(
        &[(31., 23., 3.), (36., 22., 6.5), (41., 20., 10.5)],
        3.,
        Stone,
    )
    .disc(44., 18.5, 5.2, 10.5, Grass)
    .disc(44., 18.5, 2.6, 11., Mosaic);
    // Uma ilha a oeste da praça. A pedra que está em pé nela é a única ponte.
    s.floor(12..16, 23..28, 3., Cobble)
        .disc(1.5, 25.5, 4.8, 3., Grass)
        .floor(2..6, 23..28, 3., Rock)
        .lean(5, 24..27);
    // O portão do moinho e a descida para o canal.
    s.trail(&[(17., 19., 3.), (13., 14., 3.), (12., 10., 3.)], 6., Stone)
        .floor(9..15, 0..12, 3., Cobble)
        .tile(9..15, 7..9, Tile::Gate)
        .block(4..9, 6..10, 7.5, Brick)
        .block(15..20, 5..9, 8., Brick)
        .vane(15..20, 9..10, 8., 3.);
    // Pilares do cano que leva o vento do moinho até a Forja, cada um mais alto.
    s.block(25..27, -3..-1, 6.5, Brick)
        .block(29..31, -14..-12, 8., Brick)
        .block(33..35, -25..-23, 10., Brick);
    // Uma beirada mais baixa, que quase não se vê do platô.
    s.floor(48..52, 47..51, 0., Rock)
        .floor(49..53, 51..55, -1., Rock)
        .floor(46..53, 55..59, -2., Rock);
    s.mark('1', &[(35., 43.), (30.4, 39.), (28.4, 35.4)])
        .mark('4', &[(23., 23.)])
        .mark('i', &[(44., 18.5)])
        .mark('2', &[(16., 19.6), (30., 30.5), (17., 31.), (28.6, 18.4)])
        .mark('9', &[(47.6, 57.)])
        .mark('8', &[(1.5, 25.5)]);
    s.props([
        Prop::Mill(17.5, 10., 8.6),
        Prop::Arch(12., 8.),
        Prop::Brazier(8.2, 12.8),
        Prop::Flag(33.4, 53.6, 4.6),
        Prop::Flag(48.4, 44.8, 5.2),
        Prop::Flag(31.6, 27.6, 5.),
        Prop::Flag(13.6, 30.2, 4.4),
        Prop::Flag(33.6, 20.4, 6.4),
        // No pico, só as laterais: dali a câmera olha para o sul, por cima da dupla.
        Prop::Flag(48.5, 18.6, 5.6),
        Prop::Crystal(47.4, 16.6, 0xe4fff8),
        Prop::Crystal(39.6, 18.5, 0xe4fff8),
        Prop::Crystal(24.6, 34.2, 0xe4fff8),
        Prop::Column(35., 50.4, 1.8),
        Prop::Column(46.6, 50.4, 3.4),
        Prop::Column(19., 16.8, 1.4),
        Prop::Column(29.4, 20.6, 2.2),
        Prop::Torch(36.4, 52.),
        Prop::Torch(43.8, 52.),
        Prop::Emblem(23., 25., 3., 0.6),
        Prop::Duct(20.2, 6.6, 5.8, -8.6, 1.25),
        Prop::Duct(26., -2., 4., -11., 1.25),
        Prop::Duct(30., -13., 4., -11., 1.25),
    ]);
}

// ---------- 5. O canal ----------
/// Vem do protótipo de relevo aprovado: praça, dois mirantes, ponte de dois
/// andares, torres dos lançadores e a clareira do outro lado do rio.
pub fn canal(s: &mut Sculptor) {
    use Ground::*;
    // A escadaria que desce do passo.
    s.trail(
        &[
            (17., 86., 7.),
            (17., 83., 7.),
            (19., 75., 3.5),
            (16., 67., 0.),
            (17., 59., -1.5),
        ],
        6.,
        Cobble,
    );
    // Terraço do portão, e a estrada da garagem.
    s.trail(&[(18., 1., 5.), (18., -11., 6.)], 6., Cobble);
    s.floor(12..24, 1..9, 5., Stone)
        .floor(15..21, 0..9, 5., Cobble)
        .tile(15..21, 3..5, Tile::Gate)
        .block(9..15, 1..5, 10., Brick)
        .block(21..27, 1..5, 10., Brick)
        .stairs(15..21, 9..12, 3.5)
        .block(13..15, 9..11, 5.5, Brick)
        .block(21..23, 9..11, 5.5, Brick);
    // Praça, com a arena meia laje mais funda.
    s.yard(7..30, 11..24, 3., Stone)
        .floor(10..26, 12..23, 3., Stone);
    for j in 12..23 {
        for i in 10..26 {
            let d = Vec2::new(i as f32 + 0.5 - 18., j as f32 + 0.5 - 17.5).length();
            if d < 4.8 {
                let kind = if d > 3.8 { Stair } else { Mosaic };
                s.floor(i..i + 1, j..j + 1, 2.5, kind);
            }
        }
    }
    // Torres dos lançadores: uma de pedra, outra um barranco.
    s.floor(27..31, 11..15, 5.5, Brick)
        .floor(26..27, 11..12, 5., Stair)
        .floor(26..27, 12..13, 4.5, Stair)
        .floor(26..27, 13..14, 4., Stair)
        .floor(26..27, 14..15, 3.5, Stair)
        .floor(29..32, 17..21, 5., Grass)
        .floor(28..29, 17..21, 4., Grass);
    // Mirante de oeste e a porta de bobina.
    s.floor(1..8, 11..24, 5., Grass)
        .floor(8..10, 13..17, 4., Rock)
        .floor(2..5, 14..19, 5., Cobble)
        .floor(5..7, 14..24, 5., Cobble)
        .ruin(1..2, 19..24, 8., 1.8)
        .block(0..1, 14..19, 9., Brick)
        .tile(1..2, 14..19, Tile::Coil);
    // Escada da praça até a margem do norte.
    s.floor(9..29, 24..30, 0., Grass)
        .stairs(14..20, 23..28, 0.5)
        .block(13..14, 22..27, 3.5, Brick)
        .block(20..21, 22..27, 3.5, Brick)
        .floor(14..20, 28..30, 0., Cobble);
    // O rio, com a ilhota do cristal.
    s.river(0..33, 30..36, 0.)
        .floor(25..29, 31..35, 0., Grass)
        .floor(26..28, 32..34, 0.5, Grass);
    // Clareira, mirante do sul e a ponte por cima de tudo.
    s.yard(3..32, 36..50, 0., Grass)
        .floor(12..23, 36..50, 0., Dirt)
        .floor(1..8, 38..43, 5., Grass)
        .floor(8..10, 39..42, 3., Rock)
        .floor(10..11, 40..42, 2., Grass)
        .floor(11..12, 40..42, 1., Grass)
        .deck(5..7, 24..38, 5.);
    s.stairs(14..20, 48..51, -1.5);
    entry(s, 17, 51, -1.5);
    // A nascente: a água cai da montanha numa gruta aberta, a oeste da clareira.
    s.yard(-17..1, 43..58, 0., Grass)
        .floor(-17..0, 40..43, 7., Rock)
        .block(-17..0, 40..43, 7., Rock)
        .block(-19..-16, 41..52, 5., Rock)
        .river(-15..-3, 43..50, 0.)
        .floor(-10..-7, 47..52, 0., Rock)
        .floor(-9..-8, 46..47, 0., Rock)
        .trail(&[(-7., 53., 0.), (1., 52., 0.), (6., 47., 0.)], 4., Dirt);
    s.rough(3..32, 24..50, |p| (p.x - 17.).abs() > 5.);
    s.mark('i', &[(-8.5, 47.6)])
        .mark('9', &[(27., 33.)])
        .mark('8', &[(2.6, 16.5)])
        .mark('7', &[(3., 40.4)])
        .mark('3', &[(29., 13.), (30.5, 19.)])
        .mark('4', &[(12.5, 15.), (18., 14.), (23.5, 20.)])
        .mark('5', &[(18., 16.)])
        .mark('1', &[(6., 47.), (28., 46.)]);
    s.props([
        Prop::Arch(18., 4.),
        Prop::Coil(1.5, 16.5),
        Prop::Brazier(13., 7.6),
        Prop::Brazier(23., 7.6),
        Prop::Brazier(12.6, 28.8),
        Prop::Brazier(21.4, 28.8),
        Prop::Brazier(12.2, 49.4),
        Prop::Torch(22.8, 25.2),
        Prop::Torch(23.8, 37.4),
        Prop::Torch(11.2, 45.),
        Prop::Column(12.6, 12.8, 3.4),
        Prop::Column(12.6, 21.4, 2.1),
        Prop::Column(23.6, 12.6, 1.3),
        Prop::Column(24.4, 22., 3.4),
        Prop::Crates(24.6, 17.6, 2),
        Prop::Crates(27.8, 41.4, 3),
        Prop::Crystal(31., 18.2, 0x49edcb),
        Prop::Gear(11.9, 6.2, 4.4, 0.25),
        Prop::Gear(24.1, 6.2, 4.4, -0.25),
        Prop::Fall(-9., 43., 7.7),
        Prop::Fall(-13., 43., 7.7),
        Prop::Crystal(-5.4, 50.8, 0x58b4ff),
        Prop::Crystal(-12.4, 51.6, 0x58b4ff),
        Prop::Torch(1.6, 54.2),
        // A marca pela metade, em volta do baú das páginas.
        Prop::Emblem(18., 16., 2.95, 0.45),
        Prop::Vent(13.9, 11.5, 3.2),
    ]);
}

// ---------- 6. A garagem ----------
pub fn garage(s: &mut Sculptor) {
    use Ground::*;
    // A doca: uma placa que só o peso de um carro cheio afunda, a porta de carga e o
    // túnel que entra na montanha.
    s.floor(14..22, -15..0, 3., Iron)
        .tile(14..22, -7..-5, Tile::Gate)
        .block(10..14, -14..0, 8., Rock)
        .block(22..26, -14..0, 8., Rock);
    // Saída do norte. Da ponte até ela, só chão liso e lajes: o carro passa.
    s.floor(11..25, 0..9, 3., Iron)
        .floor(14..22, 0..9, 3., Cobble)
        .block(24..30, 0..4, 8., Iron)
        .yard(2..34, 4..12, 3., Stone)
        .floor(12..24, 4..12, 3., Iron)
        .floor(17..19, 6..8, 3., Mosaic)
        .tile(17..19, 6..8, Tile::Plate);
    // O santuário do Relicário, encostado na muralha: um degrau de mosaico entre dois
    // muros, fechado por uma grade. A marca de quem o guardou fica no chão da frente.
    s.block(3..12, 0..4, 8., Iron)
        .floor(3..13, 4..12, 3., Stone)
        .floor(4..9, 4..7, 3.5, Mosaic)
        .block(3..4, 4..8, 4.5, Brick)
        .block(9..10, 4..8, 4.5, Brick)
        .tile(4..9, 7..8, Tile::Gate);
    // Quatro blocos: a esquiva não passa, o vento da Mine passa.
    s.gap(2..34, 12..16)
        .floor(15..21, 12..16, 3., Plank)
        .tile(15..21, 12..16, Tile::Span);
    // Pátio de testes.
    s.yard(1..35, 16..40, 3., Iron)
        .floor(4..32, 16..38, 3., Stone)
        .floor(14..22, 16..39, 3., Iron)
        .block(6..9, 21..23, 5.5, Iron)
        .block(27..30, 21..23, 5., Iron)
        .block(6..9, 31..33, 5.5, Iron)
        .block(27..30, 31..33, 5., Iron);
    // Do lado de lá do vão, o baú que fica para outro dia.
    s.gap(34..44, 23..30)
        .floor(44..52, 22..31, 3., Iron)
        .floor(46..50, 24..29, 3., Mosaic);
    // Escada larga de lajes e a oficina de baixo.
    s.floor(14..22, 38..43, 1.5, Stone)
        .stairs(14..22, 38..43, 0.5)
        .floor(14..22, 43..45, 0., Iron)
        .tile(14..22, 43..45, Tile::Hatch)
        .block(9..14, 40..45, 4.5, Brick)
        .block(22..27, 40..45, 4.5, Brick);
    s.yard(2..34, 45..54, 0., Stone)
        .floor(6..30, 45..53, 0., Iron)
        .floor(1..6, 47..51, 0., Dirt)
        .tile(5..7, 47..51, Tile::Cracked)
        .block(1..7, 45..47, 2.5, Rock)
        .block(1..6, 51..52, 1., Rock);
    entry(s, 18, 52, 0.);
    s.stakes(0..1, 19..27).stakes(0..1, 29..36);
    s.mark('i', &[(18., 49.)])
        .mark('9', &[(3., 49.)])
        .mark('7', &[(48., 26.5)])
        .mark('2', &[(4.5, 19.), (31.5, 19.), (4.5, 35.5), (31.5, 36.)])
        .mark('E', &[(15.2, 20.6), (20.8, 20.6)]);
    s.props([
        Prop::Dock(18., -2.6),
        Prop::Arch(18., -5.6),
        Prop::Vault(18., -10.4, 12., 7.4, 8.),
        Prop::Torch(14.7, -0.4),
        Prop::Torch(21.3, -0.4),
        Prop::Emblem(6.7, 9.3, 1.7, 0.35),
        Prop::Torch(3.5, 7.5),
        Prop::Torch(9.5, 7.5),
        Prop::Brazier(12.6, 5.4),
        Prop::Brazier(23.4, 5.4),
        Prop::Brazier(12.4, 37.4),
        Prop::Brazier(23.6, 37.4),
        Prop::Torch(13., 46.6),
        Prop::Torch(23., 46.6),
        Prop::Torch(46., 23.6),
        Prop::Torch(50.4, 29.8),
        Prop::Scrap(28.6, 50.6, 5),
        Prop::Scrap(31., 26.6, 5),
        Prop::Scrap(3.4, 27.8, 4),
        Prop::Crates(8.4, 52., 3),
        Prop::Pipe(31.6, 46.6, 3.),
        Prop::Pipe(4.4, 17., 3.6),
        Prop::Gear(9.2, 2.6, 4.4, 0.2),
        Prop::Gear(27., 2.6, 4.4, -0.2),
        // Da ponte à doca, com a placa entre os dois sulcos, e túnel adentro.
        Prop::Ruts(18., 5.5, 11.8),
        Prop::Ruts(18., -9.4, 9.),
    ]);
}

// ---------- 7. Corre ----------
/// Trechos da pista, na ordem em que o carro passa. `<` e `>` dizem o lado do
/// estorvo no mapa. O comprimento está em passos do protótipo.
const TRACK: [(&str, i32); 80] = [
    ("reta", 20),
    ("seta>", 2),
    ("reta", 6),
    ("buraco<", 5),
    ("seta<", 2),
    ("reta", 6),
    ("buraco>", 5),
    ("reta", 4),
    ("barris", 5),
    ("reta", 4),
    ("muro", 1),
    ("rachada", 2),
    ("reta", 5),
    ("seta<", 2),
    ("terra", 1),
    ("reta", 7),
    ("fofa>", 7),
    ("reta", 6),
    ("ratos", 8),
    ("reta", 4),
    ("pilares", 7),
    ("reta", 6),
    ("volta", 1),
    ("seta>", 2),
    ("reta", 6),
    ("buraco<", 6),
    ("seta<", 2),
    ("reta", 6),
    ("buraco>", 6),
    ("reta", 4),
    ("setas", 2),
    ("reta", 6),
    ("meio", 7),
    ("reta", 5),
    ("barris", 5),
    ("reta", 4),
    ("ratos", 8),
    ("seta>", 2),
    ("reta", 7),
    ("fofa<", 8),
    ("reta", 5),
    ("muro", 1),
    ("rachada", 2),
    ("reta", 6),
    ("volta", 1),
    ("reta", 3),
    ("seta>", 2),
    ("reta", 6),
    ("buraco<", 4),
    ("seta<", 2),
    ("reta", 6),
    ("buraco>", 4),
    ("seta>", 2),
    ("reta", 6),
    ("buraco<", 4),
    ("reta", 5),
    ("barris", 5),
    ("setas", 2),
    ("reta", 6),
    ("meio", 7),
    ("reta", 4),
    ("ratos", 8),
    ("reta", 4),
    ("muro", 1),
    ("rachada", 2),
    ("seta<", 2),
    ("reta", 7),
    ("fofa>", 9),
    ("reta", 5),
    ("volta", 1),
    ("pilares", 7),
    ("reta", 5),
    ("barris", 4),
    ("seta>", 2),
    ("reta", 6),
    ("buraco<", 7),
    ("reta", 5),
    ("muro", 1),
    ("rachada", 2),
    ("reta", 16),
];
/// Quanto a terra fofa da pista afundou: fundo demais para o carro descer e subir.
const SUNKEN: f32 = 4.;
/// Largura livre da pista e o que sobra atrás do carro na largada, em blocos.
const LANE: i32 = 16;
const BEHIND: i32 = 28;
/// Largura do buraco e do trecho afundado.
const HOLE: i32 = 8;
const SOFT: i32 = 11;

const fn blocks(n: i32) -> i32 {
    (n * 3 + 1) / 2
}
/// Comprimento da pista, em blocos.
pub const LONG: i32 = {
    let (mut sum, mut i) = (BEHIND + 4, 0);
    while i < TRACK.len() {
        sum += blocks(TRACK[i].1);
        i += 1;
    }
    sum
};
/// Quanto a pista sobe do túnel até o coração da Forja.
pub const CLIMB: f32 = (LONG / 26) as f32 * 0.5;

pub fn chase(s: &mut Sculptor) {
    use Ground::*;
    let long = LONG;
    let (x0, x1) = (2, 2 + LANE);
    let middle = (x0 + x1) / 2;
    let base = |z: i32| ((long - z) / 26) as f32 * 0.5;
    for z in 0..long {
        let kind = if z % 26 == long % 26 { Stair } else { Iron };
        s.floor(x0..x1, z..z + 1, base(z), kind);
    }
    let mut z = long - BEHIND;
    s.mark('r', &[(middle as f32 - 1., z as f32)])
        .mark('m', &[(middle as f32 + 1., z as f32)])
        .mark('V', &[(middle as f32, z as f32 - 1.)]);
    let mut props = vec![];
    for (kind, n) in TRACK {
        let n = blocks(n);
        let from = z - n;
        let at = |k: f32| from as f32 + k * 1.5;
        match kind {
            "volta" => {
                s.mark('V', &[(middle as f32, from as f32)]);
            }
            // As setas ficam no começo do trecho, bem antes do que elas avisam.
            "seta<" => props.push(Prop::Arrow(middle as f32 - 2.5, z as f32 - 1.5, -1.)),
            "seta>" => props.push(Prop::Arrow(middle as f32 + 2.5, z as f32 - 1.5, 1.)),
            "setas" => props.extend([
                Prop::Arrow(x0 as f32 + 4., z as f32 - 1.5, -1.),
                Prop::Arrow(x1 as f32 - 4., z as f32 - 1.5, 1.),
            ]),
            "buraco<" => {
                s.gap(x0..x0 + HOLE, from..z);
            }
            "buraco>" => {
                s.gap(x1 - HOLE..x1, from..z);
            }
            // A pista afundou em cima de terra fofa. A Terra a devolve inteira. Sem
            // ela, sobra uma beirada estreita do outro lado.
            "fofa<" | "fofa>" => {
                let side = if kind == "fofa<" {
                    x0..x0 + SOFT
                } else {
                    x1 - SOFT..x1
                };
                for row in from..z {
                    s.floor(side.clone(), row..row + 1, base(row), Iron);
                }
                let low = base(z) - SUNKEN;
                s.sink(side, from..z, Iron, Slabs, |_, _| low);
            }
            // Só marcas para as falas.
            "muro" => {
                s.mark('X', &[(middle as f32, z as f32 - 0.5)]);
            }
            "terra" => {
                s.mark('T', &[(middle as f32, z as f32 - 0.5)]);
            }
            "meio" => {
                s.gap(middle - 2..middle + 2, from..z);
            }
            "rachada" => {
                s.tile(x0..x1, from..z, Tile::Cracked);
            }
            "pilares" => {
                let top = base(from) + 2.;
                // Entre o pilar e a mureta o carro passa com folga, até de viés.
                s.block(x0 + 5..x0 + 8, from + 1..from + 4, top, Brick)
                    .block(x1 - 8..x1 - 5, from + 7..from + 9, top, Brick);
            }
            "barris" => {
                s.mark(
                    'E',
                    &[
                        (x0 as f32 + 3.5, at(1.5)),
                        (x1 as f32 - 3.5, at(1.5)),
                        (middle as f32, at(3.5)),
                    ],
                );
            }
            "ratos" => {
                for k in [3.5, 6.5] {
                    for x in [4., 0., -4.] {
                        s.mark('1', &[(middle as f32 + x, at(k))]);
                    }
                }
            }
            _ => {}
        }
        z = from;
    }
    // Muretas baixas dos dois lados: a câmera olha para trás e por cima delas.
    for z in 0..long {
        let top = base(z) + if z % 7 < 2 { 2.5 } else { 1.5 };
        s.block(x0 - 2..x0, z..z + 1, top, Brick)
            .block(x1..x1 + 2, z..z + 1, top, Brick);
        if z % 21 == 9 {
            props.push(Prop::Torch(x0 as f32 - 1., z as f32));
            props.push(Prop::Torch(x1 as f32 + 1., z as f32 + 8.));
        }
        if z % 63 == 30 {
            props.push(Prop::Pipe(x0 as f32 - 1.2, z as f32, 6.));
            props.push(Prop::Gear(x1 as f32 + 1.6, z as f32, 5., 0.4));
        }
    }
    s.props(props);
    // As duas pontas afunilam para a boca do túnel.
    for (z, out) in [(long - 2..long, 0), (0..2, 0), (2..4, 2)] {
        s.block(x0..x0 + 4 - out, z.clone(), base(z.start) + 4., Brick)
            .block(x1 - 4 + out..x1, z.clone(), base(z.start) + 4., Brick);
    }
}

// ---------- 8. Coração da Forja ----------
/// Onde a história do prólogo acaba: na beirada sul do mirante, com o vale embaixo.
pub const LOOKOUT: Vec2 = Vec2::new(54., -27.5);

/// A caverna de magma no topo da montanha: a arena é uma ilha no meio do lago de lava, e
/// o lado de fora só aparece no fim.
pub fn heart(s: &mut Sculptor) {
    use Ground::*;
    s.floor(15..27, 0..8, 2., Iron)
        .floor(18..24, 0..8, 2., Cobble)
        .tile(18..24, 3..5, Tile::Gate)
        .block(10..18, 1..5, 8., Iron)
        .block(24..32, 1..5, 8., Iron)
        .stairs(17..25, 8..11, 0.5);
    s.yard(2..40, 10..40, 0., Iron)
        .floor(5..37, 11..39, 0., Iron)
        .floor(11..31, 13..36, 0., Stone);
    for j in 13..36 {
        for i in 11..31 {
            let d = Vec2::new(i as f32 + 0.5 - 21., j as f32 + 0.5 - 24.5).length();
            if d < 6.4 {
                let kind = if d > 5.4 { Iron } else { Mosaic };
                s.floor(i..i + 1, j..j + 1, 0., kind);
            }
        }
    }
    // Os dois canais em que ela bebe.
    s.river(2..8, 17..32, 0.).river(34..40, 17..32, 0.);
    // De cada lado, o pilar por onde o cano sai.
    s.block(4..6, 15..17, 4.5, Brick)
        .block(36..38, 15..17, 4.5, Brick);
    // Pilares que seguram a investida.
    s.block(9..11, 13..15, 3., Brick)
        .block(31..33, 13..15, 3., Brick)
        .block(9..11, 34..36, 2., Brick)
        .block(31..33, 34..36, 2., Brick);
    // A porta por onde se chega, e por onde ela entra.
    s.floor(17..25, 38..61, 0., Iron)
        .tile(17..25, 41..43, Tile::Gate)
        .block(11..17, 40..43, 2.5, Iron)
        .block(25..31, 40..43, 2.5, Iron)
        .block(13..17, 43..60, 6., Rock)
        .block(25..29, 43..60, 6., Rock);
    s.mark('r', &[(20., 27.)])
        .mark('m', &[(22., 27.4)])
        .mark('5', &[(21., 14.)])
        .mark('B', &[(21., 47.)])
        .mark('C', &[(21., 33.)])
        .mark('2', &[(13., 12.5), (29., 12.5)]);
    s.props([
        Prop::Emblem(21., 24.5, 4.6, 0.),
        Prop::Arch(21., 4.),
        Prop::Vault(21., 51.6, 12., 16.8, 6.2),
        Prop::Brazier(15.8, 11.6),
        Prop::Brazier(26.2, 11.6),
        Prop::Brazier(12.4, 37.4),
        Prop::Brazier(29.6, 37.4),
        Prop::Gear(12., 6.4, 5.4, 0.3),
        Prop::Gear(30., 6.4, 5.4, -0.3),
        Prop::Fall(5., 17., 3.4),
        Prop::Fall(37., 17., 3.4),
    ]);
    // Encosto das duas engrenagens, ao lado do portão.
    s.block(9..15, 5..8, 3.5, Rock)
        .block(27..33, 5..8, 3.5, Rock);
    summit(s);
    // Pedras que a lava ainda não comeu.
    for (x, z, high) in [
        (-6, 14, 1.5),
        (-8, 27, 0.5),
        (-5, 35, 2.),
        (-4, -8, 3.),
        (-6, -20, 4.),
        (44, 14, -0.5),
        (45, 30, -0.5),
        (43, -14, 0.5),
    ] {
        s.block(x..x + 2, z..z + 2, high, Rock);
    }
    s.molten(-12..51, -30..45, -1.5);
}

/// Do portão do norte em diante, com `z` negativo: o salão dos moldes, a subida por fora
/// da montanha e o mirante.
fn summit(s: &mut Sculptor) {
    use Ground::*;
    // O caminho passa por cima da lava entre duas muretas, com uma praça no meio.
    s.block(14..18, 0..1, 4., Iron)
        .block(24..28, 0..1, 4., Iron)
        .block(17..25, -28..0, 3., Brick)
        .block(15..27, -18..-11, 3., Brick)
        .floor(18..24, -28..1, 2., Cobble)
        .floor(16..26, -17..-12, 2., Iron);
    // Um pedestal para cada molde. Os do leste ficam na frente da dupla, e são mais baixos.
    for z in [-13, -27] {
        s.block(3..14, z..z + 11, 3., Stone)
            .block(28..39, z..z + 11, 1., Stone);
    }
    // O portal no fim do salão. A subida dá a volta por trás do mirante, que assim não tem
    // nada entre ele e o lago.
    s.trail(
        &[
            (21., -31., 2.),
            (22., -35., 2.),
            (29., -37., 4.),
            (39., -40., 9.),
            (49., -40.5, 12.),
            (54., -40.5, 13.),
            (54., -35., 15.),
        ],
        5.,
        Stone,
    )
    .disc(21.5, -34.5, 4., 2., Stone)
    .floor(18..24, -33..-28, 2., Cobble)
    .block(9..18, -31..-28, 8., Rock)
    .block(24..30, -31..-28, 4., Rock);
    // O mirante, com o que sobrou da mureta nos dois cantos da beirada.
    s.disc(54.5, -31.5, 4.8, 15., Stone)
        .disc(54.5, -31.5, 2.6, 15., Mosaic)
        .floor(51..58, -30..-26, 15., Stone)
        .block(51..52, -27..-26, 16., Brick)
        .block(56..58, -27..-26, 15.5, Brick);
    s.mark('M', &[(21., -13.)])
        .mark('F', &[(LOOKOUT.x, LOOKOUT.y)]);
    s.props([
        Prop::Mold(8.5, -7.5, 0),
        Prop::Mold(8.5, -21.5, 0),
        Prop::Mold(33.5, -7.5, 0),
        Prop::Mold(33.5, -21.5, 0),
        Prop::Vent(13.5, -12.5, 3.),
        Prop::Vent(28.5, -26.5, 3.4),
        Prop::Pipe(3.5, -19., 2.4),
        Prop::Pipe(28.5, -4., 2.6),
        Prop::Pipe(39.9, -20., 5.),
        Prop::Brazier(15.5, -17.5),
        Prop::Brazier(26.5, -17.5),
        Prop::Brazier(15.5, -11.5),
        Prop::Brazier(26.5, -11.5),
        Prop::Torch(17.5, -27.4),
        Prop::Torch(24.5, -27.4),
        Prop::Arch(21., -29.5),
        Prop::Column(18.9, -34.4, 2.4),
        Prop::Column(57.2, -33.2, 1.4),
        Prop::Brazier(57.3, -30.6),
    ]);
}
