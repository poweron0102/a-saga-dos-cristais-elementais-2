//! O prólogo inteiro num mapa só: onde fica cada área, a luz de cada lugar e os
//! enfeites. A planta de cada área está em `plans.rs`, e o que acontece nela, em
//! `script.rs`.
//!
//! As áreas vão do sul para o norte, sempre com `z` menor. Um caminho liga a saída de
//! uma à entrada da outra, e no meio dele a luz e o chão mudam aos poucos.
use super::{city, sculpt::*};
use crate::game::{
    lang::t,
    rules::land::{self, CELL, Land, Tile},
    visuals::art::{PLOT, plot_of},
};
use bevy::prelude::*;
use std::sync::OnceLock;

mod plans;
pub use plans::LONG;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Theme {
    /// Pedra fria, na boca da Forja.
    Cold,
    /// Terra cavada e pedra ocre.
    Earth,
    /// Ferrugem e sucata.
    Rust,
    /// Alto da montanha, com névoa clara embaixo.
    Gale,
    /// Mata e água, o tema do protótipo de relevo.
    Canal,
    /// Perto do coração da Forja.
    Ember,
    /// O mirante do fim, do lado de fora da montanha: noite clara, com névoa embaixo.
    Night,
    /// A cidade sem os Veios: céu fechado e cor gasta.
    Ash,
    /// Dentro de casa, com fogo aceso.
    Hearth,
    /// Porão, só com a luz que se leva.
    Cellar,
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
    /// Arco por cima de uma passagem.
    Arch(f32, f32),
    /// O portão da abertura: o meio da porta, na linha da muralha. O pé dos muros é da
    /// planta.
    Portal(f32, f32),
    /// Porta de bobina, que ainda não abre.
    Coil(f32, f32),
    Fall(f32, f32, f32),
    /// Guindaste de madeira, com um bloco pendurado.
    Crane(f32, f32),
    /// Trilho: comprimento e quartos de volta.
    Rails(f32, f32, f32, u32),
    /// Vagonete cheia de pedra.
    Cart(f32, f32),
    /// Pás do moinho, na altura dada.
    Mill(f32, f32, f32),
    /// Mastro com pano ao vento.
    Flag(f32, f32, f32),
    /// Placa de peso na frente da porta de carga.
    Dock(f32, f32),
    /// Teto de pedra de um túnel: meio, largura, fundura e altura.
    Vault(f32, f32, f32, f32, f32),
    /// Seta pintada na pista da fuga: -1 aponta para o oeste, 1 para o leste.
    Arrow(f32, f32, f32),
    /// A marca de quem prendeu os Veios, no chão: uma engrenagem com uma runa dentro. Raio,
    /// e quanto o tempo já comeu dela: 0 inteira, 1 quase nada.
    Emblem(f32, f32, f32, f32),
    /// Marco de pedra na beira da estrada, com a marca gasta demais para ler.
    Milestone(f32, f32),
    /// Blocos cortados e empilhados, à espera do vagão.
    Blocks(f32, f32, u32),
    /// Cristais pequenos que brotam do chão, em volta do ponto. Cor.
    Sprouts(f32, f32, u32),
    /// O monte grande de sucata, cavado pela metade. Quartos de volta: 0 deixa o lado cavado
    /// para o sul, 1 para o leste. A planta põe um bloco mais baixo embaixo dele.
    Heap(f32, f32, u32),
    /// Cano grosso que sai de (x, z) e vai até (x + dx, z + dz), subindo pelo caminho: os
    /// dois deslocamentos e a altura acima do chão de cada ponta.
    Duct(f32, f32, f32, f32, f32),
    /// Cano que solta vapor pela boca, virada para o sul. Altura.
    Vent(f32, f32, f32),
    /// Dois sulcos fundos de roda, de sul a norte, com o meio no ponto. Comprimento.
    Ruts(f32, f32, f32),
    /// Construção ou coisa da cidade: o meio dela. Quem desenha é `view/town.rs`.
    Town(f32, f32, Build),
    /// Molde gigante, vazio, com o formato do Relicário: 9 por 9 blocos e 3 de altura.
    /// Quartos de volta: com 0, a base dele fica para o sul. A planta põe um bloco mais
    /// baixo embaixo dele.
    Mold(f32, f32, u32),
}

/// O que há na cidade. A frente de tudo é o sul.
#[derive(Clone, Copy, Debug)]
pub enum Build {
    /// Casa de morador: largura, fundura e altura da parede, e se o oitão dá para a rua.
    Home((f32, f32, f32), bool),
    Tavern,
    Workshop,
    Order,
    Conclave,
    Clock,
    /// O cristal partido do bairro.
    Shard,
    Lamp,
    Tree,
    /// O alto de um torreão da muralha, com ou sem telhado.
    Turret(bool),
    Gate,
    /// Boca de túnel na encosta, virada para o leste.
    Tunnel,
    Dummy,
    Rack,
    Boat,
    /// Cerca: comprimento, e se corre de norte a sul.
    Fence(f32, bool),
    /// Paliçada do pátio: o mesmo.
    Stockade(f32, bool),
    /// O quadro de desafios.
    Notices,
    /// Alçapão no chão. As folhas dele quem abre é `view/yard.rs`.
    Hatch,
    /// Leira da horta, com esta largura.
    Crops(f32),
    Well,
    Logs,
    /// Barraca de feira, com o toldo desta cor.
    Stall(u32),
    Bench,
    /// O que há dentro da taverna, da oficina e do porão dela. O ponto é o meio da sala, e
    /// a conta de dentro começa no canto noroeste.
    Inn,
    Atelier,
    Vault,
}

impl Build {
    /// Do ponto da construção até o zero dela. Só nas salas não é o meio.
    pub fn corner(self) -> Vec2 {
        match self {
            Self::Inn => Vec2::new(-10., -7.),
            Self::Atelier => Vec2::new(-8.5, -6.5),
            Self::Vault => Vec2::new(-7., -5.),
            _ => Vec2::ZERO,
        }
    }
    /// Meia largura e meia fundura do que não deixa passar. O que já tem bloco na planta, e
    /// o que é fino demais, fica com zero.
    pub fn foot(self) -> Vec2 {
        match self {
            Self::Well => Vec2::splat(1.3),
            Self::Stall(_) => Vec2::new(1.7, 1.),
            Self::Rack => Vec2::new(1.5, 0.6),
            Self::Tree | Self::Dummy => Vec2::splat(0.55),
            Self::Logs => Vec2::new(1., 0.8),
            Self::Bench => Vec2::new(1.3, 0.5),
            Self::Boat => Vec2::new(1.6, 2.6),
            Self::Notices => Vec2::new(2.1, 0.55),
            Self::Fence(long, false) | Self::Stockade(long, false) => {
                Vec2::new(long / 2. + 0.2, 0.55)
            }
            Self::Fence(long, true) | Self::Stockade(long, true) => {
                Vec2::new(0.55, long / 2. + 0.2)
            }
            _ => Vec2::ZERO,
        }
    }
    /// Quanto a frente fica do meio. Casa se apoia na rua, e não no bloco que a planta põe
    /// por dentro dela.
    pub fn front(self) -> f32 {
        match self {
            Self::Home((_, d, _), _) => d / 2. + 0.5,
            Self::Tavern | Self::Workshop => 5.5,
            Self::Order => 6.,
            Self::Conclave => 6.2,
            Self::Clock => 6.8,
            Self::Shard => 2.6,
            _ => 0.,
        }
    }
}

impl Prop {
    /// Onde ele está, em blocos da área de jogo.
    pub fn place(&mut self) -> (&mut f32, &mut f32) {
        use Prop::*;
        match self {
            Brazier(x, z) | Torch(x, z) | Arch(x, z) | Coil(x, z) | Portal(x, z) => (x, z),
            Crane(x, z) | Cart(x, z) | Dock(x, z) => (x, z),
            Column(x, z, _) | Pipe(x, z, _) | Fall(x, z, _) => (x, z),
            Mill(x, z, _) | Flag(x, z, _) | Arrow(x, z, _) => (x, z),
            Crates(x, z, _) | Scrap(x, z, _) | Crystal(x, z, _) => (x, z),
            Gear(x, z, ..) | Rails(x, z, ..) | Vault(x, z, ..) => (x, z),
            Milestone(x, z) | Vent(x, z, _) | Ruts(x, z, _) | Town(x, z, _) => (x, z),
            Blocks(x, z, _) | Sprouts(x, z, _) | Heap(x, z, _) | Mold(x, z, _) => (x, z),
            Emblem(x, z, ..) | Duct(x, z, ..) => (x, z),
        }
    }
}

pub const GATE: usize = 0;
pub const QUARRY: usize = 1;
pub const SCRAPYARD: usize = 2;
pub const GALE: usize = 3;
pub const CANAL: usize = 4;
pub const GARAGE: usize = 5;
pub const CHASE: usize = 6;
pub const HEART: usize = 7;
pub const COUNT: usize = 8;
/// Fora do jogo: o mapa gigante, para medir desempenho. Ver `bench.rs`.
pub const BENCH_ROOM: usize = 99;

/// Em qual dos mapas uma área fica. Cada um é esculpido inteiro de uma vez, e só se passa
/// de um a outro atrás da cortina.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Map {
    Prologue,
    City,
    Bench,
}

impl Map {
    pub fn of(n: usize) -> Self {
        match n {
            BENCH_ROOM => Self::Bench,
            n if n >= city::TOWN => Self::City,
            _ => Self::Prologue,
        }
    }
    pub fn carve(self) -> Room {
        match self {
            Self::Prologue => map(),
            Self::City => city::map(),
            Self::Bench => super::bench::map(),
        }
    }
    /// De que tema se vem, para qual se vai, e quanto já se andou entre os dois. Como o
    /// resto daqui, mede `z` em blocos da área de jogo.
    pub fn climate(self, z: f32) -> (Theme, Theme, f32) {
        match self {
            Self::Prologue => climate(z),
            Self::City => (city::theme(z), city::theme(z), 0.),
            Self::Bench => (Theme::Canal, Theme::Canal, 0.),
        }
    }
    /// De que altura a névoa começa a descer.
    pub fn mist(self, z: f32) -> f32 {
        match self {
            Self::Prologue => mist(z),
            _ => 0.,
        }
    }
    /// Altura do chão da área em que a fileira está.
    pub fn level(self, z: f32) -> f32 {
        match self {
            Self::Prologue => level(z),
            _ => 0.,
        }
    }
    /// No fundo deste pedaço pintado há um mar de lava?
    pub fn sea(self, plot: IVec2) -> bool {
        self == Self::Prologue && sea(plot)
    }
    /// A câmera chega a ver este lugar do norte?
    pub fn seen_from_north(self, z: f32) -> bool {
        self == Self::Prologue && seen_from_north(z)
    }
    /// Este lugar é da fuga, em que a câmera olha para trás?
    pub fn on_track(self, z: f32) -> bool {
        self == Self::Prologue && on_track(z)
    }
}

/// A ficha da área, seja de que mapa for.
pub fn sheet(n: usize) -> Option<&'static Area> {
    AREAS
        .get(n)
        .or_else(|| city::AREAS.get(n.checked_sub(city::TOWN)?))
}
/// O número da área dentro do mapa dela, que é como as marcas da planta se guardam.
pub fn slot(n: usize) -> usize {
    match Map::of(n) {
        Map::Prologue => n,
        Map::City => n - city::TOWN,
        Map::Bench => 0,
    }
}

pub struct Area {
    /// O nome dela na tabela de textos.
    pub name: &'static str,
    /// Linha pequena em cima do título, também na tabela.
    pub over: Option<&'static str>,
    pub theme: Theme,
    /// Altura do enquadramento, em blocos.
    pub zoom: f32,
    /// Canto noroeste e tamanho, em blocos da área de jogo.
    pub(super) at: IVec2,
    pub(super) size: IVec2,
    /// Altura do chão de entrada em relação ao começo do mapa.
    pub(super) base: f32,
    /// Por onde se sai, na conta da área.
    pub(super) exit: Vec2,
    pub(super) plan: fn(&mut Sculptor),
}

/// Quantos blocos de caminho há antes de cada área, a partir da pedreira.
const ROADS: [i32; COUNT] = [0, 8, 10, 10, 26, 10, 14, 13];
const SIZES: [IVec2; COUNT] = [
    IVec2::new(34, 58),
    IVec2::new(50, 56),
    IVec2::new(34, 50),
    IVec2::new(54, 62),
    IVec2::new(34, 60),
    IVec2::new(54, 58),
    IVec2::new(20, plans::LONG),
    IVec2::new(42, 47),
];
/// Coluna do canto oeste de cada área: a saída de uma cai na entrada da outra.
const LEFT: [i32; COUNT] = [36, 41, 60, 37, 32, 32, 40, 29];
const WIDE: i32 = 100;
/// Fileiras ao norte da arena do coração, para o salão dos moldes, a subida e o mirante
/// do fim. A planta dela as desenha com `z` negativo, até `-SUMMIT`.
const SUMMIT: i32 = 44;

/// Fileira do canto norte da área.
const fn top(n: usize) -> i32 {
    let (mut z, mut k) = (SUMMIT, COUNT - 1);
    while k > n {
        z += SIZES[k].y + ROADS[k];
        k -= 1;
    }
    z
}

const fn area(
    n: usize,
    name: &'static str,
    theme: Theme,
    base: f32,
    exit: Vec2,
    plan: fn(&mut Sculptor),
) -> Area {
    Area {
        name,
        over: if n == 0 { Some("prologo.nome") } else { None },
        theme,
        zoom: match n {
            SCRAPYARD | CHASE => 17.,
            GALE => 17.5,
            GARAGE => 18.,
            HEART => 20.,
            _ => 16.5,
        },
        at: IVec2::new(LEFT[n], top(n)),
        size: SIZES[n],
        base,
        exit,
        plan,
    }
}

const TUNNEL: f32 = 17.;
pub static AREAS: [Area; COUNT] = [
    area(
        GATE,
        "area.portao",
        Theme::Cold,
        0.,
        Vec2::new(17., 1.),
        plans::gate,
    ),
    area(
        QUARRY,
        "area.pedreira",
        Theme::Earth,
        4.5,
        Vec2::new(36., 2.),
        plans::quarry,
    ),
    area(
        SCRAPYARD,
        "area.ferro_velho",
        Theme::Rust,
        8.,
        Vec2::new(17., 1.),
        plans::scrapyard,
    ),
    area(
        GALE,
        "area.ventos",
        Theme::Gale,
        12.,
        Vec2::new(12., 2.),
        plans::gale,
    ),
    area(
        CANAL,
        "area.canal",
        Theme::Canal,
        8.,
        Vec2::new(18., 1.),
        plans::canal,
    ),
    area(
        GARAGE,
        "area.garagem",
        Theme::Rust,
        TUNNEL - 3.,
        Vec2::new(18., -2.6),
        plans::garage,
    ),
    area(
        CHASE,
        "area.fuga",
        Theme::Ember,
        TUNNEL,
        Vec2::new(10., 1.),
        plans::chase,
    ),
    area(
        HEART,
        "area.coracao",
        Theme::Ember,
        TUNNEL + plans::CLIMB,
        plans::LOOKOUT,
        plans::heart,
    ),
];

pub fn name(n: usize) -> &'static str {
    sheet(n).map_or("Mapa gigante", |a| t!(a.name))
}

/// Ponto da área `n`, em blocos na conta dela, na medida das regras.
pub fn spot(n: usize, x: f32, z: f32) -> Vec2 {
    let corner = sheet(n).map_or(IVec2::ZERO, |a| a.at);
    (Vec2::new(x, z) + (corner + MARGIN).as_vec2()) * CELL
}

/// As casas da área, com o caminho que chega nela e o que sai.
pub fn bounds(n: usize) -> land::Area {
    let a = &AREAS[n];
    let north = ROADS.get(n + 1).map_or(SUMMIT, |road| road / 2);
    let south = ROADS[n] / 2;
    land::Area {
        low: IVec2::new(0, a.at.y - north + MARGIN),
        size: IVec2::new(WIDE + MARGIN * 2, a.size.y + north + south),
    }
}

/// A saída da área, em passos.
pub fn exit(n: usize) -> Vec2 {
    sheet(n).map_or(Vec2::ZERO, |a| spot(n, a.exit.x, a.exit.y))
}
/// Linha que se cruza para entrar na área, em passos.
pub fn doorstep(n: usize) -> f32 {
    (border(n) + MARGIN as f32) * CELL
}

/// Fileira em que a área começa, em blocos da área de jogo: no meio do caminho.
fn border(n: usize) -> f32 {
    let a = &AREAS[n];
    (a.at.y + a.size.y) as f32 + ROADS[n] as f32 / 2.
}

/// De que tema se vem, para qual se vai, e quanto já se andou entre os dois.
fn climate(z: f32) -> (Theme, Theme, f32) {
    for n in 1..COUNT {
        let half = ROADS[n] as f32 / 2. + 4.;
        let k = (border(n) + half - z) / (half * 2.);
        if k < 1. {
            return (AREAS[n - 1].theme, AREAS[n].theme, k.max(0.));
        }
    }
    // Depois dos moldes a caverna se abre para a noite.
    let k = ((AREAS[HEART].at.y - 20) as f32 - z) / 6.;
    (Theme::Ember, Theme::Night, k.clamp(0., 1.))
}

/// Quanto este lugar já está fora da montanha, a caminho do mirante do fim. O salão dos
/// moldes ainda é caverna escura, mesmo na altura em que a luz já vem de fora.
fn outside(p: IVec2) -> f32 {
    let q = p - AREAS[HEART].at;
    ((q.x - q.y - 66) as f32 / 6.).clamp(0., 1.)
}

/// No fundo deste pedaço pintado há um mar de lava? É assim na Forja inteira, menos a
/// leste e ao norte do coração: ali é o lado de fora da montanha, de onde se vê o vale.
/// O mar acaba embaixo do lago da arena, que esconde a beirada dele.
fn sea(plot: IVec2) -> bool {
    let p = (plot.as_vec2() + 0.5) * PLOT - MARGIN as f32;
    let (from, to, k) = climate(p.y);
    let theme = if k > 0.5 { to } else { from };
    let q = p - AREAS[HEART].at.as_vec2();
    let inside = q.x < 43. && q.y > -20. || q.y > AREAS[HEART].size.y as f32 + 13.;
    theme == Theme::Ember && inside
}

/// Altura do chão da área em que a fileira está. Nos caminhos, vai de uma à outra.
fn level(z: f32) -> f32 {
    // A pista sobe por conta própria, e chega ao fim já na altura do coração.
    if z < AREAS[CHASE].at.y as f32 {
        return AREAS[HEART].base;
    }
    mist(z)
}

/// De que altura a névoa começa a descer. Nunca dá um salto, nem no fim da pista.
fn mist(z: f32) -> f32 {
    for n in 1..COUNT {
        let south = AREAS[n - 1].at.y as f32;
        let north = (AREAS[n].at.y + AREAS[n].size.y) as f32;
        if z >= south {
            return AREAS[n - 1].base;
        }
        if z > north {
            let k = (south - z) / (south - north);
            return AREAS[n - 1].base + (AREAS[n].base - AREAS[n - 1].base) * k;
        }
    }
    AREAS[HEART].base
}

/// A câmera chega a ver este lugar do norte? É assim do mirante do fim até o pátio da
/// garagem, onde a fuga começa, e no passo, por causa do outro mirante.
fn seen_from_north(z: f32) -> bool {
    let pass = &AREAS[GALE];
    let pass = pass.at.y as f32..(pass.at.y + pass.size.y) as f32;
    z < (AREAS[GARAGE].at.y + 45) as f32 || pass.contains(&z)
}

/// Este lugar é da fuga, em que a câmera olha para trás?
fn on_track(z: f32) -> bool {
    let a = &AREAS[CHASE];
    ((a.at.y - 2) as f32..(a.at.y + a.size.y + 4) as f32).contains(&z)
}

fn lay(p: IVec2) -> Lay {
    let z = p.y as f32 + 0.5;
    let (from, to, k) = climate(z);
    let mix = drift(p.as_vec2(), 3.4, 77) * 0.76 + 0.12;
    let garage = &AREAS[GARAGE];
    let heart = &AREAS[HEART];
    let gale = &AREAS[GALE];
    // Montanha por cima dos dois túneis.
    let ridge = if (garage.at.y - 13..garage.at.y - 4).contains(&p.y) {
        8.
    } else if (heart.at.y + 45..heart.at.y + 58).contains(&p.y) && p.x < heart.at.x + 43 {
        5.
    } else {
        0.
    };
    let out = outside(p);
    let k = if p.y < heart.at.y { out } else { k };
    let theme = if k > mix { to } else { from };
    let crest = (gale.at.y - 12..gale.at.y + gale.size.y).contains(&p.y);
    Lay {
        theme,
        level: level(z),
        airy: crest || out > 0.5,
        calm: on_track(z),
        indoors: false,
        plain: false,
        ridge,
        sea: theme == Theme::Ember && sea(plot_of((p + MARGIN).as_vec2())),
    }
}

/// O prólogo inteiro. Demora um pouco para esculpir, então fica guardado.
pub fn map() -> Room {
    static MAP: OnceLock<Room> = OnceLock::new();
    MAP.get_or_init(|| {
        let high = top(GATE) + SIZES[GATE].y;
        let mut s = Sculptor::new(WIDE, high);
        for (n, a) in AREAS.iter().enumerate() {
            s.pen(n, a.at, a.base);
            (a.plan)(&mut s);
        }
        s.finish(lay)
    })
    .clone()
}

/// Uma área sozinha, para o mapa de benchmark e os testes.
pub fn solo(n: usize) -> Room {
    let a = &AREAS[n];
    let mut s = Sculptor::new(a.size.x, a.size.y);
    s.pen(0, IVec2::ZERO, 0.);
    (a.plan)(&mut s);
    s.finish(|_| Lay {
        theme: a.theme,
        level: 0.,
        airy: n == GALE,
        calm: n == CHASE,
        indoors: false,
        plain: false,
        ridge: 0.,
        sea: a.theme == Theme::Ember,
    })
}

/// Deixa o mapa como a dupla o encontraria ao chegar na área `n`: o que fechava o
/// caminho antes dela já está aberto. Os segredos continuam escondidos.
pub fn settle(land: &mut Land, n: usize) {
    let mut clear = |area: land::Area, gone: &[Tile]| {
        for i in land.within(area) {
            if gone.contains(&land.cells[i].tile) {
                land.cells[i].tile = Tile::Floor;
            }
        }
    };
    for k in 0..n {
        clear(bounds(k), &[Tile::Gate, Tile::Hatch, Tile::Root]);
    }
    if n > SCRAPYARD {
        clear(alley(), &[Tile::Cracked]);
    }
    if n > QUARRY {
        for i in land.within(bounds(QUARRY)) {
            land.risen(i);
        }
    }
    if n > GALE {
        land.spun = Some(-9.);
    }
    if n > GARAGE {
        let far = land
            .within(bounds(GARAGE))
            .filter(|&i| land.cells[i].tile == Tile::Span);
        let end = far.map(|i| land.column(i).1).max().unwrap_or(0);
        land.lowered = Some((-99., end));
    }
}

/// Um retângulo da área `n`, em casas do terreno.
pub fn patch(n: usize, x: std::ops::Range<i32>, z: std::ops::Range<i32>) -> land::Area {
    land::Area {
        low: AREAS[n].at + IVec2::new(x.start, z.start) + MARGIN,
        size: IVec2::new(x.end - x.start, z.end - z.start),
    }
}
/// A porta do portão da abertura, com as raízes que a tapam.
pub fn mouth() -> land::Area {
    patch(GATE, 14..20, 34..37)
}
/// Quem está em `p` ainda tem o portão da abertura pela frente?
pub fn before_gate(p: Vec2) -> bool {
    p.y > spot(GATE, 0., 36.).y
}
/// A rachadura que fecha o beco do ferro-velho.
pub fn alley() -> land::Area {
    patch(SCRAPYARD, 9..25, 0..8)
}
/// Os degraus que cederam, na descida da cava.
pub fn steps() -> land::Area {
    patch(QUARRY, 25..31, 32..41)
}
/// Os três trechos da estrada que afundou no corte da pedreira, do sul para o norte.
pub fn stretch(k: usize) -> land::Area {
    patch(QUARRY, 33..39, plans::SUNK[k].clone())
}
/// A porta do coração da Forja e o corredor atrás dela.
pub fn threshold() -> land::Area {
    patch(HEART, 17..25, 41..43)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::rules::{
        land::{CURB, SLAB, STEP},
        parts,
    };

    /// Anda de `from` com degraus de até `up` e diz se chega a `to`. Com `open`, tudo o
    /// que se abre pelo caminho já está aberto.
    fn reaches(land: &Land, from: Vec2, to: Vec2, up: f32, open: bool) -> bool {
        let mut land = land.clone();
        if open {
            settle(&mut land, COUNT);
            let doors = [
                Tile::Gate,
                Tile::Hatch,
                Tile::Root,
                Tile::Cracked,
                Tile::Span,
            ];
            for c in &mut land.cells {
                if doors.contains(&c.tile) {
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
        for _ in 0..9000 {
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

    fn mark(r: &Room, n: usize, c: char) -> Vec2 {
        r.marks[n][&c][0]
    }

    #[test]
    fn toda_marca_cai_em_chao_firme() {
        let r = map();
        for (n, marks) in r.marks.iter().enumerate() {
            for (c, spots) in marks {
                for p in spots {
                    let i = r.land.find(*p).expect("marca dentro do mapa");
                    let ok = r.land.firm(i) && !r.land.solid(i);
                    let at = (*p - spot(n, 0., 0.)) / CELL;
                    assert!(ok, "área {n}, marca {c} em {at}");
                }
            }
            for c in ['r', 'm'] {
                assert_eq!(marks[&c].len(), 1, "área {n}, marca {c}");
            }
        }
    }

    #[test]
    fn cada_saida_cai_na_entrada_da_seguinte() {
        let r = map();
        for n in 0..HEART {
            // O rio do canal é o único trecho que pede magia a pé.
            let from = if n == CANAL {
                mark(&r, n, '5')
            } else {
                mark(&r, n, 'r')
            };
            let to = mark(&r, n + 1, 'r');
            assert!(reaches(&r.land, from, to, STEP, true), "da área {n}");
            assert!(doorstep(n + 1) > to.y, "a área {} começa antes", n + 1);
        }
        let start = mark(&r, CANAL, 'r');
        assert!(!reaches(&r.land, start, exit(CANAL), STEP, true));
        assert!(reaches(
            &r.land,
            mark(&r, HEART, 'r'),
            exit(HEART),
            STEP,
            true
        ));
    }

    #[test]
    fn fechado_ninguem_pula_uma_area() {
        let r = map();
        for n in 0..HEART {
            let from = mark(&r, n, 'r');
            let to = mark(&r, n + 1, 'r');
            assert!(!reaches(&r.land, from, to, STEP, false), "área {n}");
        }
    }

    /// Só com a Caldeira vencida o portão do norte abre, e o caminho passa pelos moldes.
    #[test]
    fn do_coracao_se_chega_ao_mirante() {
        let r = map();
        let walks = |a: char, b: char, open: bool| {
            let (from, to) = (mark(&r, HEART, a), mark(&r, HEART, b));
            reaches(&r.land, from, to, STEP, open)
        };
        assert!(walks('r', 'M', true) && walks('r', 'F', true));
        assert!(!walks('r', 'M', false) && !walks('r', 'F', false));
        assert!(walks('M', 'F', false), "dos moldes em diante nada fecha");
        assert_eq!(mark(&r, HEART, 'F'), exit(HEART));
        assert_eq!(bounds(HEART).low.y, MARGIN, "a área vai até o fim do mapa");
    }

    /// Nos dois mirantes a câmera fica atrás da dupla e olha para o sul. Nada pode ser
    /// mais alto que ela entre a dupla e o vale, nem ocupar o lugar dela.
    #[test]
    fn dos_mirantes_o_vale_esta_livre() {
        let r = map();
        let open = 25f32.to_radians().tan();
        // No passo, depois do platô já é outra área, que fica fora do quadro.
        let posts = [
            (GALE, Vec2::new(44., 21.5), 60.),
            (HEART, AREAS[HEART].exit, 40.),
        ];
        for (n, post, end) in posts {
            let floor = r.land.floor(spot(n, post.x, post.y), 99.) / CELL;
            let eye = post - Vec2::Y * 18.;
            for (i, c) in r.scape.iter().enumerate() {
                let (x, z) = r.land.column(i);
                let p = (IVec2::new(x, z) - MARGIN - AREAS[n].at).as_vec2() + 0.5;
                let way = p - eye;
                let ahead = way.y > 0. && way.x.abs() < way.y * open && p.y < end;
                if !c.bare && (ahead || way.length() < 3.) {
                    assert!(c.top < floor + 2.5, "área {n}, em {p}: {}", c.top);
                }
            }
        }
    }

    /// Onde havia morro encostado no chão da arena agora há lava, e uma mureta antes dela.
    #[test]
    fn na_lava_ninguem_pisa_nem_cai_pelo_lado_do_morro() {
        let r = map();
        let mut many = 0;
        for (i, c) in r.scape.iter().enumerate() {
            if c.kind != Ground::Lava {
                continue;
            }
            many += 1;
            assert_eq!(r.land.cells[i].tile, Tile::Void);
            let (x, z) = r.land.column(i);
            for (a, b) in [(1, 0), (0, 1)] {
                let side = r.land.index(x + a, z + b).unwrap();
                let at = IVec2::new(x, z) - MARGIN - AREAS[HEART].at;
                assert_ne!(r.land.cells[side].tile, Tile::Floor, "em {at}");
            }
        }
        assert!(many > 1200, "{many} casas de lava");
    }

    /// Na pista, entre um aperto e outro do lado contrário, o carro precisa de chão
    /// para atravessar de um lado a outro. Ele mede três blocos e vira 45 graus.
    #[test]
    fn a_pista_da_tempo_de_trocar_de_lado() {
        let r = map();
        let a = &AREAS[CHASE];
        // Colunas livres de cada fileira, do sul para o norte.
        let free = |z: i32| -> Vec<bool> {
            (2..18)
                .map(|x| {
                    let p = spot(CHASE, x as f32 + 0.5, z as f32 + 0.5);
                    let c = r.land.cell(p).unwrap();
                    !matches!(c.tile, Tile::Void | Tile::Loose)
                })
                .collect()
        };
        let mut last: Option<(Vec<bool>, i32)> = None;
        for z in (4..a.size.y - 4).rev() {
            let now = free(z);
            if now.iter().all(|f| *f) {
                continue;
            }
            // Três blocos seguidos livres nas duas fileiras: dá para ir reto.
            if let Some((old, at)) = &last {
                let straight = (0..14).any(|x| (x..x + 3).all(|x| old[x] && now[x]));
                assert!(straight || at - z > 9, "fileiras {at} e {z}");
            }
            last = Some((now, z));
        }
    }

    #[test]
    fn rota_de_lajes_do_ferro_velho_ao_fim() {
        let r = map();
        // O rio só leva a pé, então o caminho do carro recomeça na praça.
        for (from, to) in [
            (mark(&r, SCRAPYARD, 'r'), mark(&r, CANAL, 'r')),
            (mark(&r, CANAL, '5'), mark(&r, GARAGE, 'i')),
            (mark(&r, GARAGE, 'i'), mark(&r, CHASE, 'r')),
            (mark(&r, CHASE, 'r'), mark(&r, HEART, 'r')),
        ] {
            let blocks = |p: Vec2| p / CELL - MARGIN as f32;
            let ok = reaches(&r.land, from, to, CURB, true);
            assert!(ok, "de {} a {}", blocks(from), blocks(to));
        }
    }

    #[test]
    fn segredos_e_caminhos_fechados() {
        let r = map();
        let foot = |n, a, b| reaches(&r.land, mark(&r, n, a), mark(&r, n, b), STEP, true);
        assert!(!foot(CANAL, 'r', '9'), "ilhota pede ponte");
        assert!(foot(CANAL, '5', '7'), "mirante sul pela ponte");
        assert!(!foot(CANAL, 'r', '7'), "e não pela clareira");
        assert!(foot(CANAL, 'r', 'i'), "a nascente fica do lado de cá");
        assert!(!foot(GARAGE, 'i', '7'));
        assert!(foot(QUARRY, 'r', 'i'), "o fundo da cava");
        assert!(!foot(QUARRY, 'r', '9'), "o poço pede ponte");
        assert!(!foot(GALE, 'r', '8'), "a pedra ainda está de pé");
        assert!(foot(GALE, 'r', 'i') && foot(GALE, 'r', '9'));
        assert!(foot(GALE, '9', 'r'), "da beirada se volta");
    }

    /// Da cava só se sai com a escada no lugar, e do corte sem magia ninguém fica preso.
    #[test]
    fn a_estrada_da_pedreira_so_passa_erguida() {
        let mut land = map().land;
        let at = |x: f32, z: f32| spot(QUARRY, x, z);
        let walks = |land: &Land, a: Vec2, b: Vec2| reaches(land, a, b, STEP, false);
        let (cliff, pit) = (at(36., 14.5), at(30.5, 36.5));
        let (road, far) = (at(36.5, 11.5), at(36.5, 3.5));
        assert!(walks(&land, cliff, pit), "desce na cava");
        assert!(!walks(&land, pit, cliff), "e não volta");
        assert!(walks(&land, cliff, road) && walks(&land, road, cliff));
        assert!(!walks(&land, cliff, far));
        let raise = |land: &mut Land, a: land::Area| {
            for i in land.within(a) {
                land.risen(i);
            }
        };
        raise(&mut land, steps());
        assert!(walks(&land, pit, cliff), "a escada voltou");
        for k in 0..3 {
            assert!(!walks(&land, cliff, far), "faltam {} trechos", 3 - k);
            raise(&mut land, stretch(k));
        }
        assert!(walks(&land, cliff, far) && walks(&land, far, cliff));
    }

    #[test]
    fn a_pedra_deitada_leva_ao_bau() {
        let r = map();
        let mut land = r.land.clone();
        let (from, to) = (mark(&r, GALE, '4'), mark(&r, GALE, '8'));
        assert!(!reaches(&land, from, to, STEP, false));
        assert_eq!(land.leans.len(), 1);
        land.lay_down(0);
        assert!(reaches(&land, from, to, STEP, false));
        assert!(reaches(&land, to, from, STEP, false));
    }

    /// Vizinho mais baixo que a água ou a lava deixaria a placa dela solta no ar.
    #[test]
    fn toda_agua_tem_margem() {
        let r = map();
        let mut leaks = vec![];
        for (i, c) in r.scape.iter().enumerate() {
            let surface = match c.kind {
                Ground::Bed => c.top + 2. - POOL,
                Ground::Lava => c.top,
                _ => continue,
            };
            let (x, z) = r.land.column(i);
            for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = r.land.index(x + a, z + b).expect("rio dentro do mapa");
                let side = &r.scape[n];
                if side.kind != c.kind && side.top < surface {
                    let p = IVec2::new(x + a, z + b) - MARGIN;
                    let n = (0..COUNT).rev().find(|n| p.y < top(*n) + SIZES[*n].y);
                    let at = p - AREAS[n.unwrap()].at;
                    leaks.push((n, at.x, at.y, side.top - surface, side.wild));
                }
            }
        }
        assert!(leaks.is_empty(), "{} buracos: {leaks:?}", leaks.len());
    }

    /// O morro atravessava o tabuleiro da ponte do canal, com pedra e grama por cima.
    #[test]
    fn nada_atravessa_a_ponte() {
        let r = map();
        let mut decks = 0;
        for (i, c) in r.land.cells.iter().enumerate() {
            let Some(deck) = c.deck.map(|d| d / CELL) else {
                continue;
            };
            decks += 1;
            let (x, z) = r.land.column(i);
            let here = &r.scape[i];
            assert!(here.top < deck - 0.5, "em {x} {z}: {} em {deck}", here.top);
            for a in [-1, 1] {
                let side = r.land.index(x + a, z).unwrap();
                let bank = &r.scape[side];
                let open = r.land.cells[side].deck.is_some() || bank.top < deck - 0.5;
                assert!(open || !bank.wild, "morro ao lado, em {x} {z}");
            }
        }
        assert_eq!(decks, 28);
    }

    #[test]
    fn alturas_sao_meias_lajes_e_cabe_uma_maquina() {
        let r = map();
        for c in &r.land.cells {
            if c.tile == Tile::Floor {
                let k = c.top / SLAB;
                assert!((k - k.round()).abs() < 0.01, "{}", c.top);
            }
        }
        let at = mark(&r, SCRAPYARD, 'X');
        let mut land = r.land;
        land.marks.insert('r', vec![at]);
        land.marks.insert('m', vec![at]);
        let mut w = crate::game::rules::World::new(land, crate::game::rules::Rigor::EASY);
        w.leave(&parts::cart(), at, 0.25, 0);
    }
}
