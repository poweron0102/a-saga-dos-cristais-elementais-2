//! A Cidadela-Forja por dentro: a continuação do prólogo, num mapa próprio. A cidade
//! inteira fica ao ar livre, e cada interior é uma sala à parte, mais ao sul no mesmo
//! mapa: passa-se pela porta atrás da cortina, sem carregar nada.
//!
//! As plantas estão em `plans.rs`. A história, em `docs/HISTORIA.md`.
use super::{
    game::Game,
    kit::Kit,
    rooms::{Area, Theme},
    sculpt::*,
};
use bevy::prelude::*;
use std::sync::OnceLock;

mod plans;
mod story;
pub mod yard;

pub use story::story;

pub const TOWN: usize = 20;
pub const TAVERN: usize = 21;
pub const WORKSHOP: usize = 22;
pub const CELLAR: usize = 23;
/// Interiores que a história só abre depois do primeiro Veio e do segundo.
pub const LIBRARY: usize = 24;
pub const DEPOT: usize = 25;
pub const TOWER: usize = 26;

const WIDE: i32 = 112;
/// Quantas fileiras a parte ao ar livre ocupa, com a estrada que some de vista.
const OPEN: i32 = 150;
/// De uma sala até a próxima. De dentro de uma não se vê a outra.
const APART: i32 = 50;

const fn area(
    n: usize,
    name: &'static str,
    theme: Theme,
    zoom: f32,
    size: IVec2,
    plan: fn(&mut Sculptor),
) -> Area {
    let at = match n {
        // Doze blocos a oeste, para o rio e a outra margem.
        TOWN => IVec2::new(12, 0),
        _ => IVec2::new(50, OPEN + APART * (n - TOWN) as i32),
    };
    Area {
        name,
        over: if n == TOWN { Some("jogo.lugar") } else { None },
        theme,
        zoom,
        at,
        size,
        base: 0.,
        exit: Vec2::ZERO,
        plan,
    }
}

pub static AREAS: [Area; 4] = [
    area(
        TOWN,
        "area.cidade",
        Theme::Ash,
        17.5,
        IVec2::new(100, 136),
        plans::town,
    ),
    area(
        TAVERN,
        "area.taverna",
        Theme::Hearth,
        13.5,
        IVec2::new(20, 14),
        plans::tavern,
    ),
    area(
        WORKSHOP,
        "area.oficina",
        Theme::Cellar,
        13.,
        IVec2::new(17, 13),
        plans::workshop,
    ),
    area(
        CELLAR,
        "area.porao",
        Theme::Cellar,
        12.5,
        IVec2::new(14, 13),
        plans::cellar,
    ),
];

/// Porta entre dois lugares. A marca fica na planta de `from`: primeiro a soleira, depois
/// onde a dupla reaparece ao voltar. Do outro lado, a saída é a marca `S` da sala.
pub struct Door {
    pub from: usize,
    pub mark: char,
    pub to: usize,
}
const fn door(from: usize, mark: char, to: usize) -> Door {
    Door { from, mark, to }
}
pub const DOORS: [Door; 6] = [
    door(TOWN, '1', TAVERN),
    door(TOWN, '2', WORKSHOP),
    // O alçapão, no fundo da oficina.
    door(WORKSHOP, 'P', CELLAR),
    door(TOWN, '3', LIBRARY),
    door(TOWN, '4', DEPOT),
    door(TOWN, '5', TOWER),
];
/// A porta por onde se entra nesta sala.
pub fn way_in(room: usize) -> Option<&'static Door> {
    DOORS.iter().find(|d| d.to == room)
}

/// Já existe sala atrás desta porta?
pub fn built(n: usize) -> bool {
    n < TOWN + AREAS.len()
}

/// A porta está aberta para a dupla? A oficina do casal só abre com a missão do Tico.
pub fn open(kit: &Kit, to: usize) -> bool {
    built(to) && (to != WORKSHOP || kit.errands.workshop())
}
/// A marca por onde se sai desta sala para chegar àquela.
pub fn toward(from: usize, to: usize) -> Option<char> {
    // De dentro para fora: a porta que dá em `to`, ou na sala que leva a ela.
    let mut step = to;
    while let Some(d) = way_in(step) {
        if d.from == from {
            return Some(d.mark);
        }
        step = d.from;
    }
    way_in(from).map(|_| 'S')
}

/// A faixa do mapa em que esta fileira cai, e de quem ela é.
fn band(z: f32) -> &'static Area {
    let n = (z - OPEN as f32) / APART as f32 + 0.5;
    &AREAS[(n.max(0.) as usize).min(AREAS.len() - 1)]
}
pub fn theme(z: f32) -> Theme {
    band(z).theme
}

/// Quanto o olhar sobe neste ponto do mapa, de 0 a 1, em blocos. Na praça a câmera se
/// inclina para trás, e a torre do relógio cabe no quadro.
pub fn gaze(at: Vec2) -> f32 {
    let p = at - corner();
    let up = ((33. - p.y) / 9.).clamp(0., 1.);
    let aside = ((20. - (p.x - 50.).abs()) / 5.).clamp(0., 1.);
    let k = up * aside;
    k * k * (3. - 2. * k)
}

/// De qual Veio é o bairro deste ponto do mapa: Fogo a noroeste, Água a sudoeste, Terra a
/// sudeste e Ar a nordeste, cada um do lado da sua saída.
pub fn quarter(x: f32, z: f32) -> usize {
    let p = Vec2::new(x, z) - AREAS[0].at.as_vec2();
    match (p.x < 50., p.y < 50.) {
        (true, true) => 0,
        (true, false) => 1,
        (false, false) => 2,
        (false, true) => 3,
    }
}

/// O meio da praça do relógio, em blocos do mapa.
pub fn square() -> Vec3 {
    let p = corner() + Vec2::new(50., 21.5);
    Vec3::new(p.x, plans::UPPER, p.y)
}

/// O zero da planta da cidade, na conta da tela.
pub fn corner() -> Vec2 {
    (AREAS[0].at + MARGIN).as_vec2()
}

/// O mapa como foi esculpido, antes de alguém mexer nele.
pub fn room() -> &'static Room {
    static MAP: OnceLock<Room> = OnceLock::new();
    MAP.get_or_init(|| {
        let last = AREAS.last().unwrap();
        let mut s = Sculptor::new(WIDE, last.at.y + last.size.y);
        for (n, a) in AREAS.iter().enumerate() {
            s.pen(n, a.at, a.base);
            (a.plan)(&mut s);
        }
        s.finish(|p| {
            let theme = theme(p.y as f32 + 0.5);
            Lay {
                theme,
                level: 0.,
                airy: false,
                calm: false,
                indoors: theme != Theme::Ash,
                plain: true,
                ridge: 0.,
                sea: false,
            }
        })
    })
}
pub fn map() -> Room {
    room().clone()
}

/// O carro de dois lugares, parado e virado para o norte.
fn park(g: &mut Game, at: Vec2) {
    let (slot, plan) = g.duo_plan();
    let feet = g.world.land.floor(at, 99.);
    if let Ok(car) = g.world.summon(&plan, at, 0., Some(slot), feet) {
        g.world.ready_car(car, at, 0.);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        prologue::{
            game::{Notice, Session, Turn},
            kit::{Kit, Level, Step},
            rooms::{self, slot, spot},
        },
        rules::{
            MINE, RUDEUS,
            land::{CELL, CURB, Land, STEP, Tile},
        },
    };

    /// A cidade depois da chegada, com a oficina já aberta.
    fn play(room: usize, coop: bool) -> Session {
        let mut kit = Kit::arriving(room, Level::Normal);
        kit.errands.settled = true;
        kit.errands.spark = Step::Going;
        let mut s = Session::new(kit, coop);
        run(&mut s, 0.2);
        s
    }
    fn run(s: &mut Session, secs: f32) {
        for _ in 0..(secs * 60.) as usize {
            s.tick();
        }
    }
    /// Põe alguém na soleira e espera a cortina.
    fn step_on(s: &mut Session, who: usize, c: char) {
        {
            let mut g = s.game.lock().unwrap();
            let at = g.spot(c);
            let y = g.world.land.floor(at, 99.);
            g.world.heroes[who].place(at, y);
        }
        run(s, 1.);
    }

    #[test]
    fn toda_porta_aberta_leva_a_sala_dela_e_traz_de_volta() {
        for d in DOORS.iter().filter(|d| built(d.to)) {
            let mut s = play(TOWN, false);
            let car = s.game.lock().unwrap().world.machines[0].id;
            // Ao porão só se chega por dentro da oficina.
            if let Some(first) = way_in(d.from) {
                step_on(&mut s, RUDEUS, first.mark);
            }
            step_on(&mut s, RUDEUS, d.mark);
            {
                let g = s.game.lock().unwrap();
                assert_eq!((g.room, g.kit.room), (d.to, d.to), "porta {}", d.mark);
                let inside = g.spot('r');
                for h in &g.world.heroes {
                    assert!(h.at.distance(inside) < 4., "alguém ficou na rua");
                }
                assert!(g.world.machine(car).is_some(), "o carro espera lá fora");
            }
            // Parado do lado de dentro ninguém sai sozinho, nem volta a entrar.
            run(&mut s, 2.);
            assert_eq!(s.game.lock().unwrap().room, d.to);
            step_on(&mut s, RUDEUS, 'S');
            run(&mut s, 2.);
            let g = s.game.lock().unwrap();
            assert_eq!(g.room, d.from);
            let out = g.spots(d.from, d.mark)[1];
            assert!(g.world.heroes[RUDEUS].at.distance(out) < 1.5);
        }
    }

    /// A cortina ainda abre, e quem acabou de sair já voltou à soleira.
    #[test]
    fn quem_volta_correndo_entra_de_novo() {
        let mut s = play(TOWN, false);
        step_on(&mut s, RUDEUS, '1');
        for (c, room) in [('S', TOWN), ('1', TAVERN)] {
            for _ in 0..120 {
                if s.game.lock().unwrap().room == room {
                    break;
                }
                let mut g = s.game.lock().unwrap();
                let at = g.spot(c);
                let y = g.world.land.floor(at, 99.);
                g.world.heroes[RUDEUS].place(at, y);
                drop(g);
                s.tick();
            }
            let g = s.game.lock().unwrap();
            assert_eq!(g.room, room);
            assert!(g.curtain.is_some(), "a cortina ainda está abrindo");
        }
    }

    #[test]
    fn o_carro_espera_quem_continua_de_dentro_de_casa() {
        let mut s = play(TAVERN, false);
        assert!(s.game.lock().unwrap().world.machines.is_empty());
        step_on(&mut s, RUDEUS, 'S');
        let g = s.game.lock().unwrap();
        assert_eq!((g.room, g.world.machines.len()), (TOWN, 1));
    }

    #[test]
    fn porta_sem_sala_so_avisa() {
        let mut s = play(TOWN, false);
        for d in DOORS.iter().filter(|d| !built(d.to)) {
            step_on(&mut s, RUDEUS, d.mark);
            let g = s.game.lock().unwrap();
            assert_eq!(g.room, TOWN);
            let said = g.notice.map(|n| n.0);
            assert_eq!(said, Some(Notice::Says("aviso.trancada")), "{}", d.mark);
        }
    }

    /// A folha fechada segura quem anda contra ela, e da soleira ainda se ouve o aviso.
    #[test]
    fn ninguem_entra_na_folha_de_porta_fechada() {
        let mut s = play(TOWN, false);
        for d in DOORS.iter().filter(|d| !built(d.to)) {
            for x in [-0.9, -0.4, 0., 0.4, 0.9] {
                let sill = s.game.lock().unwrap().spot(d.mark);
                for who in [RUDEUS, MINE] {
                    let mut g = s.game.lock().unwrap();
                    let at = sill + Vec2::new(x, 1.5) * CELL;
                    let y = g.world.land.floor(at, 99.);
                    g.world.heroes[who].place(at, y);
                }
                // Um segundo inteiro empurrando a porta.
                for _ in 0..60 {
                    s.game.lock().unwrap().orders.walk[RUDEUS] = Vec2::NEG_Y;
                    s.tick();
                }
                let g = s.game.lock().unwrap();
                let at = g.world.heroes[RUDEUS].at;
                let front = (at.y - sill.y) / CELL + 0.55;
                assert!(front > 0.3, "porta {}: entrou até {front} em {x}", d.mark);
                assert!(at.distance(sill) < 0.9, "{}: nem chegou, em {x}", d.mark);
            }
        }
    }

    /// Sozinho, só quem está na mão abre a porta. A dois, qualquer um dos dois.
    #[test]
    fn o_parceiro_do_computador_nao_abre_porta() {
        for coop in [false, true] {
            let mut s = play(TOWN, coop);
            step_on(&mut s, MINE, '1');
            let room = s.game.lock().unwrap().room;
            assert_eq!(room, if coop { TAVERN } else { TOWN });
        }
    }

    #[test]
    fn do_fim_do_prologo_se_chega_a_cidade_com_tudo() {
        let mut s = Session::new(Kit::arriving(rooms::HEART, Level::Normal), false);
        run(&mut s, 0.2);
        let before = s.game.lock().unwrap().kit.clone();
        // Como na partida: a cortina do fim fecha, e o mundo para quando ela ia abrir.
        s.game.lock().unwrap().draw(Turn::End, 1.4);
        for _ in 0..200 {
            s.tick();
            if s.game.lock().unwrap().ended {
                break;
            }
        }
        {
            let mut g = s.game.lock().unwrap();
            assert!(g.ended && g.curtain.is_some());
            g.descend();
        }
        run(&mut s, 4.5);
        let g = s.game.lock().unwrap();
        assert!(g.scene, "a dupla sobe o morro conversando");
        assert_eq!((g.room, g.map()), (TOWN, rooms::Map::City));
        assert!(!g.ended && g.world.boiler.is_none());
        assert_eq!((&g.kit.stock, &g.kit.plans), (&before.stock, &before.plans));
        assert_eq!(g.world.machines.len(), 1, "é de carro que se chega");
        assert!(g.world.heroes.iter().all(|h| h.ride.is_some()));
        assert_eq!(g.memory().room, TOWN, "o save continua daqui");
        let line = g.line.as_ref().map(|l| l.talk.clone());
        assert_eq!(line.as_deref(), Some("combinado"));
    }

    /// As conversas que esperavam um baú do mapa velho achavam que alguém o tinha pegado.
    #[test]
    fn recomecar_a_area_nao_solta_conversa_de_segredo() {
        let mut s = play(rooms::GATE, false);
        s.game.lock().unwrap().draw(Turn::Restart, 0.1);
        run(&mut s, 1.);
        let g = s.game.lock().unwrap();
        for id in ["fogo2", "poco", "bloco2", "rodas2", "ar2", "agua2", "placa"] {
            assert!(!g.kit.said.contains(id), "{id}");
        }
    }

    fn mark(r: &Room, n: usize, c: char, k: usize) -> Vec2 {
        r.marks[slot(n)][&c][k]
    }
    /// Anda de `from` a `to` com degraus de até `up`?
    fn reaches(land: &Land, from: Vec2, to: Vec2, up: f32) -> bool {
        let goal = [(to, land.floor(to, 99.))];
        let field = land.field(
            land.whole(),
            goal.into_iter(),
            |i| land.walkable(i),
            up,
            false,
        );
        let (mut at, mut y) = (from, land.floor(from, 99.));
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

    #[test]
    fn toda_marca_cai_em_chao_firme() {
        let r = map();
        assert_eq!(r.marks.len(), AREAS.len());
        for (n, marks) in r.marks.iter().enumerate() {
            for (c, spots) in marks {
                for p in spots {
                    let i = r.land.find(*p).expect("marca dentro do mapa");
                    let at = (*p - spot(n + TOWN, 0., 0.)) / CELL;
                    let ok = r.land.firm(i) && !r.land.solid(i);
                    assert!(ok, "{}, marca {c} em {at}", AREAS[n].name);
                }
            }
            for c in ['r', 'm'] {
                assert_eq!(marks[&c].len(), 1, "{}, marca {c}", AREAS[n].name);
            }
        }
    }

    #[test]
    fn do_portao_se_chega_a_toda_porta_e_se_volta() {
        let r = map();
        for d in &DOORS {
            let start = mark(&r, d.from, 'r', 0);
            let [sill, out] = [0, 1].map(|k| mark(&r, d.from, d.mark, k));
            assert!(reaches(&r.land, start, sill, STEP), "porta {}", d.mark);
            assert!(reaches(&r.land, out, start, STEP), "volta da {}", d.mark);
            assert!(
                out.distance(sill) > 1.2,
                "a porta {} prende quem sai",
                d.mark
            );
        }
        for n in TAVERN..TOWN + AREAS.len() {
            let (from, way) = (mark(&r, n, 'r', 0), mark(&r, n, 'S', 0));
            assert!(reaches(&r.land, from, way, STEP), "{}", AREAS[slot(n)].name);
            assert!(from.distance(way) > 1.2, "quem entra já sairia");
        }
    }

    /// A dupla chega de carro, entrega a sopa com ele e sobe até a praça.
    #[test]
    fn toda_rua_tem_rampa_para_o_carro() {
        let r = map();
        let start = mark(&r, TOWN, 'r', 0);
        for c in ['1', '2', '3', '4', '5'] {
            let out = mark(&r, TOWN, c, 1);
            assert!(reaches(&r.land, start, out, CURB), "até a porta {c}");
            assert!(reaches(&r.land, out, start, CURB), "da porta {c}");
        }
        for c in ['A', 'N', 'T', 'X'] {
            for k in 0..r.marks[0][&c].len() {
                let at = mark(&r, TOWN, c, k);
                assert!(reaches(&r.land, start, at, CURB), "até {c} {k}");
            }
        }
    }

    #[test]
    fn as_saidas_estao_fechadas() {
        let r = map();
        let start = mark(&r, TOWN, 'r', 0);
        let mut doors = 0;
        for c in &r.land.cells {
            doors += usize::from(c.tile == Tile::Gate);
        }
        assert!(doors > 0);
        for k in 0..4 {
            let out = mark(&r, TOWN, 'Q', k);
            assert!(!reaches(&r.land, start, out, STEP), "saída {k} aberta");
            let mut land = r.land.clone();
            for c in &mut land.cells {
                if c.tile == Tile::Gate {
                    c.tile = Tile::Floor;
                }
            }
            assert!(reaches(&land, start, out, STEP), "saída {k} sem caminho");
        }
    }

    /// Ninguém cai do mapa: em volta da planta tudo é parede, mesmo onde parece dar para
    /// passar. E a estrada por onde a dupla chegou segue até sumir de vista, sem buraco.
    #[test]
    fn a_estrada_do_portao_continua_mas_ninguem_sai_por_ela() {
        let r = map();
        let at = |x: f32, z: f32| r.land.find(spot(TOWN, x, z)).expect("dentro do mapa");
        let w = r.land.w as usize;
        for i in (0..r.land.cells.len()).filter(|i| r.land.walkable(*i)) {
            let (x, z) = ((i % w) as i32 - MARGIN, (i / w) as i32 - MARGIN);
            // O abismo do pátio é de propósito: quem cai nele volta para a beirada.
            let p = Vec2::new(x as f32, z as f32) + 0.5;
            let yard = yard::within((p + MARGIN as f32) * CELL);
            if theme(z as f32) == Theme::Ash && !yard {
                let near = [i - 1, i + 1, i - w, i + w];
                let pit = near.iter().any(|k| r.land.cells[*k].tile == Tile::Void);
                assert!(!pit, "buraco ao lado de {x}, {z}");
            }
        }
        // O meio da estrada, do portão até onde ela some.
        let line = [
            (50., 86.),
            (50., 96.),
            (49.5, 103.),
            (46., 113.),
            (44., 124.),
        ];
        let mut last = r.scape[at(50., 85.5)].top;
        for w in line.windows(2) {
            for k in 0..40 {
                let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
                let p = a.lerp(b, k as f32 / 40.);
                let i = at(p.x, p.y);
                let top = r.scape[i].top;
                assert!((top - last).abs() < 0.6, "degrau em {p}: {last} e {top}");
                assert_eq!(r.land.solid(i), p.y >= 107., "parede em {p}");
                last = top;
            }
        }
        // Nem subindo degrau de qualquer altura alguém passa dali para o sul.
        let mut open = vec![at(49., 101.)];
        let mut seen = vec![false; r.land.cells.len()];
        while let Some(i) = open.pop() {
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            let z = (i / w) as i32 - MARGIN;
            assert!(z < 107, "dá para sair por {}, {z}", (i % w) as i32 - MARGIN);
            let near = [i - 1, i + 1, i - w, i + w];
            open.extend(near.into_iter().filter(|k| r.land.walkable(*k)));
        }
    }

    /// Ninguém atravessa poço, árvore, barraca nem barco.
    #[test]
    fn coisa_grande_da_rua_tem_corpo() {
        use crate::game::prologue::rooms::{Build, Prop};
        let r = map();
        let mut found = 0;
        for prop in &r.props {
            let Prop::Town(x, z, build) = *prop else {
                continue;
            };
            // O barco é comprido: a proa e a popa também seguram.
            let ends: &[f32] = match build {
                Build::Well | Build::Tree | Build::Stall(_) => &[0.],
                Build::Boat => &[-2.4, 0., 2.4],
                _ => continue,
            };
            for end in ends {
                let i = r.land.find((Vec2::new(x, z + end) + MARGIN as f32) * CELL);
                assert!(r.land.solid(i.unwrap()), "{prop:?}");
            }
            found += 1;
        }
        assert!(found > 8);
    }

    /// Os moradores de fora do muro ficam onde a dupla chega para conversar.
    #[test]
    fn a_dupla_chega_aos_moradores_de_fora() {
        let r = map();
        let start = mark(&r, TOWN, 'r', 0);
        for k in 0..r.marks[0][&'C'].len() {
            let at = mark(&r, TOWN, 'C', k);
            assert!(reaches(&r.land, start, at, STEP), "até {k}");
            assert!(reaches(&r.land, at, start, STEP), "de {k}");
        }
    }

    /// Os portões dos Veios ainda não abrem, e quem chega neles fica sabendo.
    #[test]
    fn portao_de_veio_avisa_que_esta_fechado() {
        for k in 0..4 {
            let mut s = play(TOWN, false);
            {
                let mut g = s.game.lock().unwrap();
                let at = g.spots(TOWN, 'q')[k];
                let y = g.world.land.floor(at, 99.);
                g.world.heroes[RUDEUS].place(at, y);
            }
            run(&mut s, 0.3);
            let g = s.game.lock().unwrap();
            let said = g.notice.map(|n| n.0);
            assert_eq!(said, Some(Notice::Says("aviso.trancada")), "portão {k}");
            assert_eq!(g.room, TOWN);
        }
    }

    /// Nada entre a câmera e uma porta pode esconder quem está nela.
    #[test]
    fn da_camera_se_ve_toda_porta() {
        let r = map();
        let way = Vec2::from_angle(-crate::game::camera::ANGLE).rotate(Vec2::Y);
        let slope = crate::game::camera::TILT.tan();
        for (n, marks) in r.marks.iter().enumerate() {
            for (c, spots) in marks {
                for p in spots {
                    let eye = r.land.floor(*p, 99.) / CELL + 1.;
                    for k in 2..40 {
                        let far = k as f32 * 0.5;
                        let Some(i) = r.land.find(*p + way * far * CELL) else {
                            break;
                        };
                        let top = r.scape[i].top;
                        let name = AREAS[n].name;
                        assert!(top < eye + far * slope, "{name}, {c}: {top} a {far}");
                    }
                }
            }
        }
    }
}
