//! A Cidadela-Forja vista do alto da montanha: a própria cidade em que se anda, em maquete.
//! As construções vêm de `view/town.rs`, e o chão e o lugar de cada coisa, da planta. O que
//! mudar lá muda aqui.
//!
//! O portão do sul fica virado para o mirante: a estrada que sai dele é a da montanha.
use super::{Scene, clay::Clay, clay::Corner, dice, ink, smooth};
use crate::game::{
    prologue::{
        city as citadel,
        rooms::{Build, Prop},
        sculpt::{Ground, MARGIN, POOL, Scape},
        view::{
            ground::{self, Maquette},
            town,
        },
    },
    visuals::{
        art::{Model, yaw},
        scenery::toned,
        surfaces::{LAYER_SHIFT, SPAN, WATER, noise},
    },
};
use bevy::prelude::*;
use std::{f32::consts::TAU, sync::OnceLock};

/// Quantas vezes a maquete é maior que a cidade. Os blocos e as árvores do vale também são
/// maiores ali, e com isto ela combina com eles.
pub const GRAIN: f32 = 2.4;
/// O meio da cidade na planta.
const HUB: Vec2 = Vec2::new(50., 44.);
/// O pedaço da planta que entra na maquete: da outra margem do rio à muralha do leste, e da
/// muralha do norte ao povoado. Dali em diante o chão é o do vale.
const LOW: Vec2 = Vec2::new(-12., 1.);
const HIGH: Vec2 = Vec2::new(89., 108.);

/// Da praça do relógio a cidade não entra no vale: ali ela é só um morro redondo, com este
/// raio e com o rio a esta distância do meio.
pub const ROUND: f32 = 80.;
pub const MOAT: f32 = 116.;
pub fn mound(r: f32) -> f32 {
    let step = |from: f32, to: f32| 1. - smooth((r - from) / (to - from));
    4. * step(84., 112.) + 11. * step(47., 66.) + 13. * step(20., 36.)
}

/// Quanto cada casa da planta está longe da maquete, em blocos. Nela, é zero.
struct Lot {
    w: i32,
    h: i32,
    far: Vec<f32>,
}

fn lot() -> &'static Lot {
    static LOT: OnceLock<Lot> = OnceLock::new();
    LOT.get_or_init(|| {
        let room = citadel::room();
        let corner = citadel::corner();
        let w = room.land.w;
        // Mais ao sul só há os interiores.
        let h = (corner.y + HIGH.y) as i32 + MARGIN;
        let mut far: Vec<f32> = (0..w * h)
            .map(|i| {
                let p = Vec2::new((i % w) as f32, (i / w) as f32) + 0.5 - corner;
                let inside = p.cmpge(LOW).all() && p.cmple(HIGH).all();
                if inside && !room.scape[i as usize].wild {
                    0.
                } else {
                    f32::INFINITY
                }
            })
            .collect();
        // Duas passadas bastam: uma do canto de cima e outra do de baixo.
        const D: f32 = std::f32::consts::SQRT_2;
        let ahead = [(-1, 0, 1.), (0, -1, 1.), (-1, -1, D), (1, -1, D)];
        for back in [false, true] {
            for k in 0..w * h {
                let i = if back { w * h - 1 - k } else { k };
                let (x, z) = (i % w, i / w);
                for (a, b, step) in ahead {
                    let (x, z) = if back { (x - a, z - b) } else { (x + a, z + b) };
                    if (0..w).contains(&x) && (0..h).contains(&z) {
                        let d = far[(z * w + x) as usize] + step;
                        far[i as usize] = far[i as usize].min(d);
                    }
                }
            }
        }
        Lot { w, h, far }
    })
}

impl Lot {
    fn find(&self, q: Vec2) -> Option<usize> {
        let (x, z) = (q.x.floor() as i32, q.y.floor() as i32);
        ((0..self.w).contains(&x) && (0..self.h).contains(&z)).then(|| (z * self.w + x) as usize)
    }
}

/// O que se vê de cada casa: o chão dela ou a água que o cobre.
fn surface(c: &Scape) -> f32 {
    c.top + if c.kind == Ground::Bed { 2. - POOL } else { 0. }
}

/// Um quadrado do chão: os cantos em volta, para onde olha, a cor e a camada.
fn tile(m: &mut Model, at: [Vec3; 4], n: Vec3, c: Vec3, layer: u32) {
    let layer = (layer >> LAYER_SHIFT) as usize;
    let first = m.pos.len() as u32;
    for p in at {
        let uv = match n.abs().max_element() {
            k if k == n.y => p.xz(),
            k if k == n.x.abs() => Vec2::new(p.z, -p.y),
            _ => Vec2::new(p.x, -p.y),
        };
        m.pos.push(p);
        m.normal.push(n);
        m.uv.push(uv / SPAN[layer]);
        m.layer.push(layer as f32);
        m.tint.push(c.extend(0.));
    }
    m.idx.extend([0, 1, 2, 0, 2, 3].map(|k: u32| first + k));
}

impl Scene {
    // ---------- planta ----------
    /// De um ponto do vale para a conta da tela da cidade, em blocos.
    fn plan(&self, p: Vec2) -> Vec2 {
        citadel::corner() + HUB + Vec2::new(p.x - self.city.x, self.city.y - p.y) / GRAIN
    }
    /// E o contrário: onde a maquete pousa no vale.
    fn place(&self) -> Transform {
        let hub = (citadel::corner() + HUB) * GRAIN;
        let at = Vec3::new(self.city.x - hub.x, -self.drop, -self.city.y - hub.y);
        Transform::from_translation(at).with_scale(Vec3::splat(GRAIN))
    }
    /// Quanto este ponto do vale está longe da maquete, em blocos da cidade.
    pub fn outside(&self, p: Vec2) -> f32 {
        let (lot, q) = (lot(), self.plan(p));
        lot.find(q).map_or_else(
            || {
                let p = q - citadel::corner();
                p.distance(p.clamp(LOW, HIGH))
            },
            |i| lot.far[i],
        )
    }
    /// A altura do chão da cidade neste ponto, e quanto o vale a segue: em volta dela as
    /// encostas são as mesmas que se veem das ruas, e vão virando planície.
    pub fn slope(&self, p: Vec2) -> Option<(f32, f32)> {
        let (lot, q) = (lot(), self.plan(p));
        let i = lot.find(q).filter(|i| lot.far[*i] < 18.)?;
        let cell = Some(&citadel::room().scape[i]).filter(|c| !c.bare)?;
        // Das ruas o morro fecha o quadro. Daqui ele não pode tapar os muros.
        let most = match lot.far[i] {
            0. => f32::INFINITY,
            _ if q.y > citadel::corner().y + 84. => 2.5,
            _ => 9.5,
        };
        // Na planta o rio começa e acaba num morro. Aqui ele segue vale afora.
        let dry = smooth((self.bank(p).abs() - 15.) / 14.);
        let near = 1. - smooth((lot.far[i] - 4.) / 14.);
        Some((surface(cell).min(most) * GRAIN, near * dry))
    }
    /// A linha do olho até o povoado passa a esta altura do chão. Atrás dele, nada a tapa.
    pub fn sight(&self, p: Vec2) -> f32 {
        let front = self.city.y - (HIGH.y - HUB.y) * GRAIN;
        let aside = (p.x / p.y - self.city.x / self.city.y).abs() * self.city.y / GRAIN;
        if p.y > front + 40. || aside > 48. {
            return f32::INFINITY;
        }
        self.drop * (1. - p.y / front).max(0.) - self.hill(p)
    }
    /// Quanto do bloco do vale de meio lado `half` já é da maquete: nada, um pedaço ou tudo.
    pub fn taken(&self, p: Vec2, half: f32) -> Option<bool> {
        let lot = lot();
        let (low, high) = (self.plan(p) - half / GRAIN, self.plan(p) + half / GRAIN);
        let (mut some, mut all) = (false, true);
        for z in low.y.floor() as i32..high.y.ceil() as i32 {
            for x in low.x.floor() as i32..high.x.ceil() as i32 {
                let own = lot
                    .find(Vec2::new(x as f32, z as f32))
                    .is_some_and(|i| lot.far[i] == 0.);
                some |= own;
                all &= own;
            }
        }
        some.then_some(all)
    }

    // ---------- maquete ----------
    pub fn citadel(&self, clay: &mut Clay, maquette: &Maquette) {
        let place = self.place();
        let shade = ground::city_shade(citadel::room());
        for model in [&self.streets(), &maquette.town] {
            clay.stamp(model, place, self.alive, |p, n| shade(p, n));
        }
        self.farms(clay, &maquette.huts);
    }

    /// O chão da cidade, com os degraus, as muralhas e o rio, bloco a bloco.
    fn streets(&self) -> Model {
        let (lot, room) = (lot(), citadel::room());
        let mut m = Model::default();
        for (i, far) in lot.far.iter().enumerate() {
            if *far > 0. {
                continue;
            }
            let cell = &room.scape[i];
            let (x, z) = (i as i32 % lot.w, i as i32 / lot.w);
            let (face, wall, _) = ground::dress(cell.theme, cell.kind, self.alive);
            let k = 0.93 + (noise(x * 7, z * 13) % 16) as f32 * 0.009;
            let (mut c, mut layer) = (ink(toned(face, k)), face);
            let mut side = ink(toned(wall, k));
            let at = Vec2::new(x as f32, z as f32) + 0.5;
            let q = (at - citadel::corner() - HUB) * GRAIN;
            let valley = self.city + Vec2::new(q.x, -q.y);
            match cell.kind {
                Ground::Bed => (c, layer) = (self.water(valley), WATER),
                // Fora dos muros o mato é o do vale, e a maquete não tem beirada.
                Ground::Grass | Ground::Dirt if self.meadow(at) => {
                    let turf = self.turf(valley) * k;
                    c = if cell.kind == Ground::Grass {
                        turf
                    } else {
                        c.lerp(turf, 0.35)
                    };
                    side = side.lerp(c * 0.8, 0.45);
                }
                _ => {}
            }
            let top = surface(cell);
            let v = |a: f32, y: f32, b: f32| Vec3::new(at.x + a * 0.5, y, at.y + b * 0.5);
            tile(
                &mut m,
                [
                    v(-1., top, 1.),
                    v(1., top, 1.),
                    v(1., top, -1.),
                    v(-1., top, -1.),
                ],
                Vec3::Y,
                c,
                layer,
            );
            for (a, b) in [(0., 1.), (1., 0.), (-1., 0.)] {
                let beside = lot.find(at + Vec2::new(a, b));
                let own = beside.filter(|k| lot.far[*k] == 0.);
                // Na beirada a lateral desce mais, até debaixo dos blocos do vale.
                let low = match own {
                    Some(k) => surface(&room.scape[k]),
                    None => beside.map_or(top, |k| room.scape[k].top.min(top)) - 3.,
                };
                if low > top - 0.01 {
                    continue;
                }
                let face = [(-1., low), (1., low), (1., top), (-1., top)]
                    .map(|(s, y)| v(a + b * s, y, b - a * s));
                tile(&mut m, face, Vec3::new(a, 0., b), side, wall);
            }
        }
        m
    }
    /// Este ponto da planta fica fora dos muros?
    fn meadow(&self, at: Vec2) -> bool {
        let p = at - citadel::corner();
        p.y > 85. || p.x < 10. || p.x > 87.
    }

    /// Sítios pela lavoura, em casinhas como as do povoado. Na frente da cidade não há nenhum:
    /// dali eles tapariam o portão.
    fn farms(&self, clay: &mut Clay, huts: &[Model]) {
        for k in 0..42 {
            let luck = |s: i32| dice(k + s * 97, 400 + s);
            // De três em três, em volta de um terreiro.
            let (yard, seat) = (k / 3, k % 3);
            let a = (yard as f32 + 0.7 * dice(yard, 91)) / 14. * TAU;
            let r = 150. + 190. * dice(yard, 92);
            let turn = seat as f32 / 3. * TAU + 2. * dice(yard, 93);
            let round = Vec2::from_angle(turn) * (13. + 4. * luck(2));
            let p = self.city + Vec2::new(a.sin(), -a.cos()) * r + round;
            if a.cos() > 0.45 || self.outside(p) < 12. || !self.dry(p) {
                continue;
            }
            let foot = Vec3::new(p.x, self.hill(p) - self.drop, -p.y);
            let place = Transform::from_translation(foot)
                .with_rotation(yaw((luck(6) - 0.5) * 2.2))
                .with_scale(Vec3::splat(GRAIN));
            let model = &huts[(luck(5) * huts.len() as f32 * 0.999) as usize];
            clay.stamp(model, place, self.alive, |p, n| {
                0.72 + 0.28
                    * if n.y > 0.6 {
                        1.
                    } else {
                        (p.y / 1.4).clamp(0., 1.)
                    }
            });
        }
    }

    /// O clarão de cada cristal vivo e a luz que sobe dele até o céu. São folhas viradas
    /// para o olho: na cor vai o tom, e em `a` a força. Na folha alta `uv.y` passa de 1.
    pub fn shine(&self, clay: &mut Clay) {
        const TALL: f32 = town::CRYSTAL * GRAIN;
        let (place, room) = (self.place(), citadel::room());
        for prop in &room.props {
            let Prop::Town(x, z, Build::Shard) = *prop else {
                continue;
            };
            let at = Vec2::new(x, z) + MARGIN as f32;
            let door = at + Vec2::Y * Build::Shard.front();
            let y = lot().find(door).map_or(0., |i| room.scape[i].top);
            let foot = place.transform_point(Vec3::new(at.x, y, at.y));
            let aside = Vec3::new(-foot.z, 0., foot.x).normalize();
            let toward = -foot.normalize() * 14.;
            let hue = town::VEINS[citadel::quarter(x, z)];
            let tone = ink(hue).lerp(Vec3::ONE, 0.12);
            let mut sheet = |low: f32, high: f32, wide: f32, tall: f32, force: f32| {
                let corner = |sx: f32, sy: f32| Corner {
                    at: foot
                        + toward
                        + aside * sx * wide
                        + Vec3::Y * (low + (high - low) * (sy * 0.5 + 0.5)),
                    normal: Vec3::Y,
                    tint: tone.extend(force),
                    uv: Vec2::new(sx, if tall > 0. { 2. + sy * 0.5 + 0.5 } else { sy }),
                };
                clay.quad([
                    corner(-1., -1.),
                    corner(1., -1.),
                    corner(1., 1.),
                    corner(-1., 1.),
                ]);
            };
            sheet(TALL * 0.5 - 54., TALL * 0.5 + 54., 54., 0., 0.62);
            sheet(TALL * 0.55, TALL * 0.55 + 330., 11., 1., 0.42);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        settings::Settings,
        visuals::{
            art::{self, Lamps, Painter},
            surfaces::Gloss,
        },
    };
    use bevy::ecs::system::RunSystemOnce;

    fn views() -> [Scene; 3] {
        [
            Scene::new(false, Vec3::ONE, -9.),
            Scene::new(true, Vec3::ONE, -9.),
            Scene::title(),
        ]
    }
    /// De um ponto da planta para o vale.
    fn valley(s: &Scene, x: f32, z: f32) -> Vec2 {
        let q = (Vec2::new(x, z) - HUB) * GRAIN;
        s.city + Vec2::new(q.x, -q.y)
    }
    /// Um mundo com o bastante para pintar.
    fn studio() -> World {
        let mut w = World::new();
        w.init_resource::<Assets<Image>>();
        w.init_resource::<Assets<Mesh>>();
        w.init_resource::<Assets<Gloss>>();
        w.init_resource::<Settings>();
        w.init_resource::<Lamps>();
        w.run_system_once(art::setup).unwrap();
        w.flush();
        w
    }

    /// A maquete tem a torre, as duas guildas e a taverna onde a planta as põe, e pintá-la
    /// não deixa nada no mundo.
    #[test]
    fn a_maquete_e_a_cidade_em_que_se_anda() {
        let mut w = studio();
        let count = |w: &World| {
            (
                w.entities().count_spawned(),
                w.resource::<Assets<Mesh>>().len(),
            )
        };
        let before = count(&w);
        let [_, city] = [true, false].map(|whole| {
            let paint = move |mut p: Painter| ground::maquette(&mut p, whole);
            let city = w.run_system_once(paint).unwrap();
            w.flush();
            assert_eq!(count(&w), before, "sobrou alguma coisa no mundo");
            city
        });
        let tallest = |x: f32, z: f32, r: f32| {
            let at = citadel::corner() + Vec2::new(x, z);
            let near = city.town.pos.iter().filter(|p| p.xz().distance(at) < r);
            near.map(|p| p.y).fold(f32::NEG_INFINITY, f32::max)
        };
        let (clock, order, dome) = (
            tallest(50., 10., 7.),
            tallest(27., 29., 5.),
            tallest(69., 31., 6.),
        );
        assert!(clock > 45., "torre do relógio: {clock}");
        assert!(order > 25. && order < clock, "Ordem: {order}");
        assert!(dome > 20. && dome < clock, "Conclave: {dome}");
        assert!(tallest(62.5, 57., 6.) > 7., "taverna");
        assert_eq!(city.huts.len(), 4);
        assert!(city.huts.iter().all(|h| !h.idx.is_empty()));
    }

    /// "Nem uma luz", diz o Rudeus no mirante. Só no menu, antes da catástrofe, ela acende.
    #[test]
    fn sem_os_veios_a_cidade_nao_tem_uma_luz() {
        let mut w = studio();
        for s in views() {
            let alive = s.alive;
            let paint = move |mut p: Painter| ground::maquette(&mut p, alive);
            let city = w.run_system_once(paint).unwrap();
            let mut clay = Clay::default();
            s.citadel(&mut clay, &city);
            assert_eq!(clay.shining() > 0, alive);
        }
    }

    /// O rio e a estrada do vale são os da planta: a água passa embaixo das duas pontes, e a
    /// estrada chega ao portão.
    #[test]
    fn rio_e_estrada_emendam_na_planta() {
        for s in views() {
            for z in 1..109 {
                let p = valley(&s, 0., z as f32);
                assert!(s.bank(p).abs() < 2., "rio fora do leito em {z}");
            }
            let from = valley(&s, 48., 108.);
            let off = (s.road(from.y) - from.x) / GRAIN;
            assert!(off.abs() < 2.5, "a estrada chega a {off} blocos do meio");
        }
    }

    /// Nem morro nem mata entre o mirante e o portão.
    #[test]
    fn do_mirante_se_ve_o_portao() {
        for s in views() {
            for (x, z) in [(50., 86.), (36., 90.), (64., 90.), (19., 62.), (81., 62.)] {
                let p = valley(&s, x, z);
                // O alto de uma porta.
                let goal = s.slope(p).unwrap().0 + 3. * GRAIN - s.drop;
                for k in 20..98 {
                    let k = k as f32 / 100.;
                    let q = p * k;
                    if q.length() < s.reach.0 || s.outside(q) == 0. {
                        continue;
                    }
                    let tree = if s.wooded(q) > 0. { 20. } else { 0. };
                    let top = s.hill(q) + tree - s.drop;
                    assert!(top < goal * k, "{x}, {z}: tapado a {k} do caminho");
                }
            }
        }
    }
}
