//! As seis salas do prólogo: planta, tema e enfeites. O que acontece em cada uma
//! está em `script.rs`.
//!
//! Marcas: `r` `m` a dupla, `1` a `5` postos de inimigo, `i` item, `X` a máquina
//! velha, `7` a `9` baús de lado, `E` barril.
use super::sculpt::*;
use crate::game::rules::land::{Land, Tile};
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    /// Pedra fria, na boca da Forja.
    Cold,
    /// Ferrugem e sucata.
    Rust,
    /// Mata e água, o tema do protótipo de relevo.
    Canal,
    /// Perto do coração da Forja.
    Ember,
}

/// Enfeite parado. A tela sabe desenhar cada um. Posição em blocos da área de jogo.
#[derive(Clone, Copy, Debug)]
pub enum Prop {
    Brazier(f32, f32),
    Torch(f32, f32),
    Column(f32, f32, f32),
    Crates(f32, f32, u32),
    /// Monte de sucata.
    Scrap(f32, f32, u32),
    Gear(f32, f32, f32, f32),
    Pipe(f32, f32, f32),
    Crystal(f32, f32, u32),
    /// Arco de saída, no fundo da sala.
    Arch(f32, f32),
    /// Porta de bobina, que ainda não abre.
    Coil(f32, f32),
    Fall(f32, f32, f32),
}

impl Prop {
    /// Onde ele está, em blocos da área de jogo.
    pub fn place(&mut self) -> (&mut f32, &mut f32) {
        use Prop::*;
        match self {
            Brazier(x, z) | Torch(x, z) | Arch(x, z) | Coil(x, z) => (x, z),
            Column(x, z, _) | Pipe(x, z, _) | Fall(x, z, _) => (x, z),
            Crates(x, z, _) | Scrap(x, z, _) | Crystal(x, z, _) => (x, z),
            Gear(x, z, ..) => (x, z),
        }
    }
}

pub struct Room {
    pub name: &'static str,
    /// Linha pequena em cima do título.
    pub over: &'static str,
    pub theme: Theme,
    pub land: Land,
    pub scape: Vec<Scape>,
    pub props: Vec<Prop>,
    /// Altura do enquadramento, em blocos.
    pub zoom: f32,
    pub chase: bool,
}

/// Fora do jogo: o mapa gigante, para medir desempenho. Ver `bench.rs`.
pub const BENCH_ROOM: usize = 6;

pub const NAMES: [&str; 6] = [
    "Portão da Forja",
    "O ferro-velho",
    "O canal",
    "A garagem",
    "Corre",
    "Coração da Forja",
];

pub fn name(n: usize) -> &'static str {
    NAMES.get(n).copied().unwrap_or("Mapa gigante")
}

pub fn room(n: usize) -> Room {
    match n {
        0 => gate(),
        1 => scrapyard(),
        2 => canal(),
        3 => garage(),
        4 => chase(),
        BENCH_ROOM => super::bench::map(),
        _ => heart(),
    }
}

fn build(n: usize, theme: Theme, s: Sculptor, props: Vec<Prop>, zoom: f32) -> Room {
    let (land, scape) = s.finish();
    Room {
        name: NAMES[n],
        over: if n == 0 { "Prólogo" } else { "" },
        theme,
        land,
        scape,
        props,
        zoom,
        chase: false,
    }
}

/// Passagem da entrada: um corredor curto no sul, com a dupla dentro.
fn entry(s: &mut Sculptor, x: i32, z: i32, top: f32) {
    s.floor(x - 3..x + 3, z..z + 7, top, Ground::Cobble)
        .ruin(x - 4..x - 3, z + 1..z + 7, top + 3., 1.6)
        .mark('r', &[(x as f32 - 1.1, z as f32 + 3.)])
        .mark('m', &[(x as f32 + 1.1, z as f32 + 3.6)]);
}

// ---------- 1. Portão da Forja ----------
fn gate() -> Room {
    use Ground::*;
    let mut s = Sculptor::new(34, 58);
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
    // Corredor tomado pelas raízes, com o canto que o fogo descobre.
    s.floor(14..20, 26..36, 1.5, Dirt)
        .stairs(14..20, 24..27, 1.5)
        .tile(14..20, 27..35, Tile::Root)
        .floor(20..26, 30..32, 1.5, Dirt)
        .tile(20..26, 30..32, Tile::Root)
        .yard(26..32, 27..35, 1.5, Grass)
        .floor(26..30, 29..33, 1.5, Dirt)
        .block(10..14, 26..36, 5., Rock);
    // Pátio do sul.
    s.yard(1..33, 36..52, 0., Grass)
        .floor(13..21, 35..52, 0., Dirt)
        .stairs(14..20, 34..37, 0.)
        .hole(12..22, 41..46)
        .floor(9..12, 40..47, 0., Dirt)
        .floor(22..25, 40..47, 0., Dirt);
    entry(&mut s, 17, 51, 0.);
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
    let props = vec![
        Prop::Arch(17., 4.),
        Prop::Brazier(12.8, 6.),
        Prop::Brazier(21.2, 6.),
        Prop::Brazier(12.6, 37.2),
        Prop::Brazier(21.4, 37.2),
        Prop::Torch(13.4, 50.4),
        Prop::Torch(20.6, 50.4),
        Prop::Column(10., 24.2, 3.2),
        Prop::Column(24., 24.2, 1.6),
        Prop::Column(4.4, 45., 1.4),
        Prop::Crates(30., 49.4, 3),
        Prop::Crates(3.6, 9.6, 2),
        Prop::Crystal(29.8, 28.6, 0x6fb6ff),
        Prop::Gear(9.6, 7.4, 3.6, 0.22),
        Prop::Gear(24.4, 7.4, 3.6, -0.22),
    ];
    build(0, Theme::Cold, s, props, 16.5)
}

// ---------- 2. O ferro-velho ----------
fn scrapyard() -> Room {
    use Ground::*;
    let mut s = Sculptor::new(34, 50);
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
        .block(25..27, 10..12, 3.5, Iron);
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
    entry(&mut s, 17, 43, 0.);
    s.stakes(0..1, 9..20).stakes(32..33, 11..19);
    s.rough(1..33, 8..45, |p| {
        (p.x - 17.).abs() > 9. && !(p.y > 33. && p.y < 42. && p.x < 10.)
    });
    s.mark('X', &[(17., 33.)])
        .mark('i', &[(9.5, 34.)])
        .mark('2', &[(4.5, 30.), (29.5, 30.5), (29.5, 41.)])
        .mark('4', &[(5., 9.5), (29., 9.), (4.5, 20.), (29.5, 20.)])
        .mark('9', &[(3.2, 38.)]);
    let props = vec![
        Prop::Scrap(28., 35.4, 7),
        Prop::Scrap(4.4, 32.4, 5),
        Prop::Scrap(26.4, 43.2, 5),
        Prop::Scrap(3.6, 15.4, 6),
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
    ];
    build(1, Theme::Rust, s, props, 17.)
}

// ---------- 3. O canal ----------
/// Vem do protótipo de relevo aprovado: praça, dois mirantes, ponte de dois
/// andares, torres dos lançadores e a clareira do outro lado do rio.
fn canal() -> Room {
    use Ground::*;
    let mut s = Sculptor::new(34, 60);
    // Terraço do portão.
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
    entry(&mut s, 17, 51, -1.5);
    s.rough(3..32, 24..50, |p| (p.x - 17.).abs() > 5.);
    s.mark('i', &[(17., 41.5)])
        .mark('9', &[(27., 33.)])
        .mark('8', &[(2.6, 16.5)])
        .mark('7', &[(3., 40.4)])
        .mark('3', &[(29., 13.), (30.5, 19.)])
        .mark('4', &[(12.5, 15.), (18., 14.), (23.5, 20.)])
        .mark('5', &[(18., 16.)])
        .mark('1', &[(6., 47.), (28., 46.)]);
    let props = vec![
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
    ];
    build(2, Theme::Canal, s, props, 16.5)
}

// ---------- 4. A garagem ----------
fn garage() -> Room {
    use Ground::*;
    let mut s = Sculptor::new(54, 58);
    // Saída do norte. Da ponte até ela, só chão liso e lajes: o carro passa.
    s.floor(11..25, 0..9, 3., Iron)
        .floor(14..22, 0..9, 3., Cobble)
        .block(6..12, 0..4, 8., Iron)
        .block(24..30, 0..4, 8., Iron)
        .yard(2..34, 4..12, 3., Stone)
        .floor(12..24, 4..12, 3., Iron)
        .floor(17..19, 6..8, 3., Mosaic)
        .tile(17..19, 6..8, Tile::Plate);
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
    entry(&mut s, 18, 52, 0.);
    s.stakes(0..1, 19..27).stakes(0..1, 29..36);
    s.mark('i', &[(18., 49.)])
        .mark('9', &[(3., 49.)])
        .mark('7', &[(48., 26.5)])
        .mark('2', &[(4.5, 19.), (31.5, 19.), (4.5, 35.5), (31.5, 36.)])
        .mark('E', &[(15.2, 20.6), (20.8, 20.6)]);
    let props = vec![
        Prop::Arch(18., 1.4),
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
    ];
    build(3, Theme::Rust, s, props, 18.)
}

// ---------- 5. Corre ----------
/// Trechos da pista, na ordem em que o carro passa. `<` e `>` dizem o lado do
/// estorvo no mapa. O comprimento está em passos do protótipo.
const TRACK: [(&str, i32); 71] = [
    ("reta", 24),
    ("seta>", 2),
    ("buraco<", 6),
    ("reta", 7),
    ("seta<", 2),
    ("buraco>", 6),
    ("reta", 6),
    ("barris", 5),
    ("reta", 6),
    ("rachada", 2),
    ("reta", 8),
    ("seta>", 2),
    ("raizes<", 3),
    ("reta", 5),
    ("ratos", 9),
    ("reta", 4),
    ("pilares", 7),
    ("reta", 7),
    ("volta", 1),
    ("seta<", 2),
    ("buraco>", 7),
    ("seta>", 3),
    ("buraco<", 7),
    ("reta", 6),
    ("setas", 2),
    ("meio", 7),
    ("reta", 5),
    ("barris", 5),
    ("reta", 3),
    ("ratos", 8),
    ("reta", 5),
    ("rachada", 2),
    ("reta", 6),
    ("seta<", 2),
    ("raizes>", 3),
    ("reta", 6),
    ("volta", 1),
    ("reta", 5),
    ("raizes<", 3),
    ("reta", 3),
    ("raizes>", 3),
    ("reta", 6),
    ("seta>", 2),
    ("buraco<", 5),
    ("seta<", 2),
    ("buraco>", 5),
    ("seta>", 2),
    ("buraco<", 5),
    ("reta", 6),
    ("ratos", 9),
    ("barris", 5),
    ("reta", 6),
    ("meio", 7),
    ("reta", 5),
    ("rachada", 2),
    ("reta", 6),
    ("volta", 1),
    ("seta>", 2),
    ("buraco<", 8),
    ("reta", 2),
    ("pilares", 7),
    ("reta", 5),
    ("seta<", 2),
    ("buraco>", 8),
    ("reta", 4),
    ("barris", 4),
    ("reta", 5),
    ("meio", 8),
    ("reta", 6),
    ("rachada", 2),
    ("reta", 16),
];
/// Largura livre da pista e o que sobra atrás do carro na largada, em blocos.
const LANE: i32 = 16;
const BEHIND: i32 = 28;

fn chase() -> Room {
    use Ground::*;
    let blocks = |n: i32| (n * 3 + 1) / 2;
    let long: i32 = TRACK.iter().map(|t| blocks(t.1)).sum::<i32>() + BEHIND + 4;
    let mut s = Sculptor::new(LANE + 4, long);
    s.calm = true;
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
    let mut props = vec![Prop::Arch(middle as f32, 2.)];
    for (kind, n) in TRACK {
        let n = blocks(n);
        let from = z - n;
        let at = |k: f32| from as f32 + k * 1.5;
        match kind {
            "volta" => {
                s.mark('V', &[(middle as f32, from as f32)]);
            }
            "seta<" => {
                s.mark('<', &[(middle as f32, from as f32 + 1.)]);
            }
            "seta>" => {
                s.mark('>', &[(middle as f32, from as f32 + 1.)]);
            }
            "setas" => {
                s.mark('<', &[(x0 as f32 + 3., from as f32 + 1.)])
                    .mark('>', &[(x1 as f32 - 3., from as f32 + 1.)]);
            }
            "buraco<" => {
                s.gap(x0..x0 + 9, from..z);
            }
            "buraco>" => {
                s.gap(x1 - 9..x1, from..z);
            }
            "meio" => {
                s.gap(middle - 2..middle + 2, from..z);
            }
            "rachada" => {
                s.tile(x0..x1, from..z, Tile::Cracked);
            }
            "raizes<" => {
                s.tile(x0..x0 + 9, from..z, Tile::Root);
            }
            "raizes>" => {
                s.tile(x1 - 9..x1, from..z, Tile::Root);
            }
            "pilares" => {
                let top = base(from) + 2.;
                s.block(x0 + 3..x0 + 6, from + 1..from + 4, top, Brick)
                    .block(x1 - 6..x1 - 3, from + 7..from + 9, top, Brick);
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
    Room {
        chase: true,
        ..build(4, Theme::Ember, s, props, 17.)
    }
}

// ---------- 6. Coração da Forja ----------
fn heart() -> Room {
    use Ground::*;
    let mut s = Sculptor::new(42, 48);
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
    // Pilares que seguram a investida.
    s.block(9..11, 13..15, 3., Brick)
        .block(31..33, 13..15, 3., Brick)
        .block(9..11, 34..36, 2., Brick)
        .block(31..33, 34..36, 2., Brick);
    // Por aqui ela entra.
    s.floor(17..25, 38..47, 0., Iron)
        .tile(17..25, 40..43, Tile::Cracked)
        .block(11..17, 40..43, 2.5, Iron)
        .block(25..31, 40..43, 2.5, Iron);
    s.mark('r', &[(20., 27.)])
        .mark('m', &[(22., 27.4)])
        .mark('5', &[(21., 14.)])
        .mark('B', &[(21., 45.)])
        .mark('C', &[(21., 33.)])
        .mark('2', &[(13., 12.5), (29., 12.5)]);
    let props = vec![
        Prop::Arch(21., 4.),
        Prop::Brazier(15.8, 11.6),
        Prop::Brazier(26.2, 11.6),
        Prop::Brazier(12.4, 37.4),
        Prop::Brazier(29.6, 37.4),
        Prop::Pipe(3.6, 14.6, 5.),
        Prop::Pipe(38.2, 14.6, 5.),
        Prop::Pipe(6., 12.4, 3.6),
        Prop::Gear(12., 6.4, 5.4, 0.3),
        Prop::Gear(30., 6.4, 5.4, -0.3),
        Prop::Fall(5., 17., 5.),
        Prop::Fall(37., 17., 5.),
    ];
    build(5, Theme::Ember, s, props, 20.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::rules::{
        land::{CELL, CURB, SLAB, STEP},
        parts,
    };

    /// Anda de `from` com degraus de até `up` e diz se chega a `to`.
    fn reaches(land: &Land, from: Vec2, to: Vec2, up: f32, open: bool) -> bool {
        let mut land = land.clone();
        if open {
            for c in &mut land.cells {
                if matches!(
                    c.tile,
                    Tile::Gate | Tile::Hatch | Tile::Root | Tile::Cracked | Tile::Span
                ) {
                    c.tile = Tile::Floor;
                }
            }
        }
        let start = land.floor(from, 99.);
        let field = land.field(
            land.whole(),
            [(to, land.floor(to, 99.))].into_iter(),
            |i| land.walkable(i),
            up,
            false,
        );
        let mut at = from;
        let mut y = start;
        for _ in 0..4000 {
            if at.distance(to) < CELL {
                return true;
            }
            let Some(next) = land.descend(&field, at, y) else {
                return false;
            };
            at = next;
            y = land.floor(at, y);
        }
        false
    }

    #[test]
    fn toda_marca_cai_em_chao_firme() {
        for n in 0..6 {
            let r = room(n);
            for (c, spots) in &r.land.marks {
                for p in spots {
                    let i = r.land.find(*p).expect("marca dentro do mapa");
                    let ok = r.land.firm(i) && !r.land.solid(i);
                    assert!(ok || matches!(c, '<' | '>'), "sala {n}, marca {c} em {p}");
                }
            }
            for c in ['r', 'm'] {
                assert_eq!(r.land.all(c).len(), 1, "sala {n}, marca {c}");
            }
        }
    }

    #[test]
    fn a_pe_se_chega_a_saida() {
        for n in 0..6 {
            let r = room(n);
            let from = r.land.mark('r');
            // A saída fica no meio da borda norte, onde o arco está.
            let Some(Prop::Arch(x, _)) = r.props.iter().find(|p| matches!(p, Prop::Arch(..)))
            else {
                panic!("sala {n} sem saída");
            };
            let to = (Vec2::new(*x, 0.5) + MARGIN as f32) * CELL;
            let river = n == 2;
            assert_eq!(
                reaches(&r.land, from, to, STEP, true),
                !river,
                "sala {n}: só o canal exige magia"
            );
        }
    }

    #[test]
    fn rota_de_lajes_da_garagem_ao_fim_da_fuga() {
        for n in [3, 4] {
            let r = room(n);
            let Some(Prop::Arch(x, _)) = r.props.iter().find(|p| matches!(p, Prop::Arch(..)))
            else {
                unreachable!();
            };
            let from = if n == 3 {
                r.land.mark('i')
            } else {
                r.land.mark('r')
            };
            let to = (Vec2::new(*x, 0.5) + MARGIN as f32) * CELL;
            assert!(reaches(&r.land, from, to, CURB, true), "sala {n}");
        }
    }

    #[test]
    fn segredos_e_caminhos_fechados() {
        let r = room(2);
        let start = r.land.mark('r');
        assert!(
            !reaches(&r.land, start, r.land.mark('9'), STEP, true),
            "ilhota pede ponte"
        );
        let north = r.land.mark('5');
        assert!(
            reaches(&r.land, north, r.land.mark('7'), STEP, true),
            "mirante sul pela ponte"
        );
        assert!(
            !reaches(&r.land, start, r.land.mark('7'), STEP, true),
            "e não pela clareira"
        );
        let r = room(3);
        assert!(!reaches(
            &r.land,
            r.land.mark('i'),
            r.land.mark('7'),
            STEP,
            true
        ));
    }

    #[test]
    fn alturas_sao_meias_lajes_e_cabe_uma_maquina() {
        for n in 0..6 {
            let r = room(n);
            for c in &r.land.cells {
                if c.tile == Tile::Floor {
                    let k = c.top / SLAB;
                    assert!((k - k.round()).abs() < 0.01, "sala {n}: {}", c.top);
                }
            }
        }
        let mut w = crate::game::rules::World::new(room(1).land, crate::game::rules::Rigor::EASY);
        let at = w.land.mark('X');
        w.leave(&parts::cart(), at, 0.25, 0);
    }
}
