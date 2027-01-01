//! A bancada: a máquina de verdade em cima de um prato que gira, desenhada por uma
//! câmera própria. O raio do mouse acha a peça e a face.
use super::{
    super::actors::fit,
    Desk, Tab,
    steer::{Stop, Veil, toward},
};
use crate::game::{
    prologue::view::Stage,
    rules::parts::{Key, Limits, Part, Piece, Plan, SIDES, UP, beside, mirror},
    visuals::{
        Look,
        art::{DAY, Painter, Shape::*, pitch, v, yaw},
        surfaces::Gloss,
    },
};
use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::TextureFormat,
};
use std::f32::consts::TAU;

/// Longe do mapa e do estúdio das fotos, na mesma camada deles.
const FAR: Vec3 = Vec3::new(0., 600., 0.);
pub const SIZE: Vec2 = Vec2::new(536., 478.);
const SHARP: f32 = 1.5;
const FOV: f32 = 0.5;

/// Uma peça e o lado dela.
pub type Face = (Key, u8);

#[derive(Resource)]
pub struct Bench {
    pub image: Handle<Image>,
    root: Option<Entity>,
    plan: Option<Plan>,
    cubes: HashMap<Key, Entity>,
    ghosts: Vec<Entity>,
    trial: Option<(Vec<(Key, Piece)>, bool)>,
    day: bool,
}

#[derive(Component)]
pub struct Lens;

pub fn build(mut commands: Commands, mut images: ResMut<Assets<Image>>, mut desk: ResMut<Desk>) {
    *desk = Desk::default();
    let size = (SIZE * SHARP).as_uvec2();
    let image = images.add(Image::new_target_texture(
        size.x,
        size.y,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    commands.spawn((
        Lens,
        Camera3d::default(),
        bevy::light::cluster::ClusterConfig::Single,
        Camera {
            order: -1,
            is_active: false,
            clear_color: crate::game::visuals::art::color(0x0d1b2f).into(),
            ..default()
        },
        Msaa::Sample4,
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        RenderTarget::Image(image.clone().into()),
        Transform::from_translation(FAR),
        Projection::Perspective(PerspectiveProjection {
            fov: FOV,
            near: 1.,
            ..default()
        }),
        RenderLayers::layer(1),
    ));
    commands.insert_resource(Bench {
        image,
        root: None,
        plan: None,
        cubes: default(),
        ghosts: vec![],
        trial: None,
        day: false,
    });
}

pub fn close(
    mut commands: Commands,
    bench: Option<Res<Bench>>,
    lens: Query<Entity, With<Lens>>,
    mut desk: ResMut<Desk>,
) {
    if let Some(root) = bench.and_then(|b| b.root) {
        commands.entity(root).despawn();
    }
    for e in &lens {
        commands.entity(e).despawn();
    }
    if let Some(sheet) = desk.sheet.take() {
        commands.entity(sheet.root).despawn();
    }
    desk.open = None;
    commands.remove_resource::<Bench>();
}

fn spot(k: Key) -> Vec3 {
    Vec3::new(k[0] as f32, k[1] as f32 + 0.58, k[2] as f32)
}

/// Meio de uma face.
fn facing((k, d): Face) -> Vec3 {
    spot(k) + side(d) * 0.5
}
fn side(d: u8) -> Vec3 {
    let s = SIDES[d as usize];
    Vec3::new(s[0] as f32, s[1] as f32, s[2] as f32)
}

/// O que a câmera da bancada vê, em contas: onde cada coisa cai no painel e o que está
/// na frente do quê.
pub struct View {
    eye: Vec3,
    look: Quat,
}

impl View {
    pub fn new(orbit: Vec3) -> Self {
        let look = yaw(orbit.x) * pitch(-orbit.y);
        Self {
            eye: Vec3::Y * 0.75 + look * Vec3::Z * orbit.z,
            look,
        }
    }
    fn at(&self, p: Vec3) -> Vec2 {
        let q = self.look.inverse() * (p - self.eye);
        SIZE / 2. + Vec2::new(q.x, -q.y) / -q.z * (SIZE.y / 2. / (FOV / 2.).tan())
    }
    /// A peça e a face embaixo de um ponto do painel: a volta de [`Self::at`].
    pub fn pick(&self, plan: &Plan, at: Vec2) -> Option<Face> {
        let q = (at - SIZE / 2.) / (SIZE.y / 2. / (FOV / 2.).tan());
        let way = Dir3::new(self.look * Vec3::new(q.x, -q.y, -1.)).ok()?;
        pick(plan, Ray3d::new(self.eye, way))
    }
    /// A face está virada para cá, e sem nada na frente do meio dela?
    fn sees(&self, plan: &Plan, face: Face) -> bool {
        let to = Dir3::new(facing(face) - self.eye);
        to.is_ok_and(|to| pick(plan, Ray3d::new(self.eye, to)) == Some(face))
    }
    /// O lado da peça que se vê mais de frente.
    fn front(&self, plan: &Plan, k: Key) -> Option<u8> {
        let turned = |d: u8| (self.eye - facing((k, d))).normalize().dot(side(d));
        (0..6)
            .filter(|&d| self.sees(plan, (k, d)))
            .max_by(|&a, &b| turned(a).total_cmp(&turned(b)))
    }
    /// Os quatro cantos da moldura do cursor, na ordem: em cima da face onde a peça da
    /// mão entra ou, de mão vazia, em volta da peça apontada.
    pub fn corners(&self, (k, d): Face, held: bool) -> [Vec2; 4] {
        if !held {
            let all = [0, 1, 2, 3, 4, 5, 6, 7].map(|i| {
                let one = |bit: u32| if i & bit == 0 { -0.44 } else { 0.44 };
                self.at(spot(k) + Vec3::new(one(1), one(2), one(4)))
            });
            let lo = all.into_iter().reduce(Vec2::min).unwrap();
            let hi = all.into_iter().reduce(Vec2::max).unwrap();
            return [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
        }
        let across = if d < 4 { side((d + 1) % 4) } else { Vec3::X };
        let up = side(d).cross(across);
        [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
            .map(|(a, b)| self.at(facing((k, d)) + (across * a + up * b) * 0.49))
    }
    /// Onde o cursor pode parar: as faces em que a peça cabe ou, de mão vazia, as
    /// peças da máquina, cada uma pelo lado que se vê.
    pub fn stops(&self, plan: &Plan, part: Option<Part>, limits: Limits) -> Vec<Stop<Face>> {
        let Some(part) = part else {
            let one = |k: Key| {
                let d = self.front(plan, k);
                Stop {
                    what: (k, d.unwrap_or(UP)),
                    at: self.at(spot(k)),
                    veil: match d {
                        Some(_) => Veil::Clear,
                        None if (0..5).all(|d| plan.has(beside(k, d))) => Veil::Shut,
                        None => Veil::Hidden,
                    },
                }
            };
            return plan.keys().map(one).collect();
        };
        plan.keys()
            .flat_map(|k| (0..5).map(move |d| (k, d)))
            .filter(|&(k, d)| plan.refuse(k, d, part, limits).is_none())
            .map(|f| Stop {
                what: f,
                at: self.at(facing(f)),
                veil: if self.sees(plan, f) {
                    Veil::Clear
                } else {
                    Veil::Hidden
                },
            })
            .collect()
    }
    /// Para onde o cursor vai quando se aponta um lado.
    pub fn step(&self, now: Face, by: IVec2, held: bool, all: &[Stop<Face>]) -> Option<Face> {
        let from = self.at(if held { facing(now) } else { spot(now.0) });
        toward(from, by.as_vec2(), all).map(|i| all[i].what)
    }
}

/// A parada mais perto de onde o cursor estava, que pode já não servir.
pub fn near(plan: &Plan, now: Face, held: bool, all: &[Stop<Face>]) -> Option<Face> {
    // De mão vazia vale a peça, por qualquer lado.
    let same = |s: &&Stop<Face>| s.what.0 == now.0 && (!held || s.what.1 == now.1);
    if let Some(s) = all.iter().find(same) {
        return Some(s.what);
    }
    let cell = |(k, d): Face| if held { beside(k, d) } else { k };
    let at = cell(now);
    let best = all.iter().min_by_key(|s| {
        let to = cell(s.what);
        let far: i32 = (0..3).map(|i| i32::from(to[i] - at[i]).pow(2)).sum();
        // Peça presa em roda quase nunca é o que se quer.
        let wheel = held && plan.get(s.what.0).is_some_and(|p| p.part == Part::Wheel);
        (s.veil, wheel, far, s.what.1 != now.1)
    });
    best.map(|s| s.what)
}

/// Prato com a grade, o aro e a seta que diz qual é a frente.
fn plate(p: &mut Painter, root: Entity) {
    p.piece(root, Tube, 0x14233c, v(0., -0.14, 0.), v(5.9, 0.2, 5.9));
    p.piece(root, Tube, 0xc98a3c, v(0., -0.17, 0.), v(6.08, 0.2, 6.08));
    p.piece(root, Tube, 0x0b1526, v(0., -0.42, 0.), v(6.5, 0.3, 6.5));
    for i in -2..=3 {
        // Cada linha vai só até o aro.
        let at = i as f32 - 0.5;
        let long = (2.66f32.powi(2) - at * at).sqrt().min(2.5) * 2.;
        p.piece(root, Box, 0x3f5473, v(at, -0.035, 0.), v(0.025, 0.02, long));
        p.piece(root, Box, 0x3f5473, v(0., -0.035, at), v(long, 0.02, 0.025));
    }
    for i in 0..14 {
        let turn = yaw(i as f32 / 14. * TAU);
        let at = turn * v(0., -0.03, 2.78);
        p.part(root, Box, 0xf0ab4c, at, v(0.07, 0.03, 0.26), turn);
    }
    for (x, a) in [(-0.13, 0.62), (0.13, -0.62)] {
        let at = v(x, -0.02, -2.42);
        p.part(root, Box, 0xffc65f, at, v(0.11, 0.03, 0.42), yaw(-a));
    }
}

/// Primeira peça que o raio acerta e a face por onde entra.
fn pick(plan: &Plan, ray: Ray3d) -> Option<(Key, u8)> {
    let mut best: Option<(f32, Key, u8)> = None;
    for k in plan.keys() {
        let from = ray.origin - spot(k);
        let dir = *ray.direction;
        let (mut near, mut far, mut face) = (f32::MIN, f32::MAX, 0);
        for axis in 0..3 {
            let d = if dir[axis].abs() < 1e-5 {
                1e-5
            } else {
                dir[axis]
            };
            let (a, b) = ((-0.5 - from[axis]) / d, (0.5 - from[axis]) / d);
            if a.min(b) > near {
                near = a.min(b);
                let sign = if d > 0. { -1 } else { 1 };
                face = (0..6)
                    .find(|&i| SIDES[i as usize][axis] == sign)
                    .unwrap_or(0);
            }
            far = far.min(a.max(b));
        }
        if near < far && far > 0. && best.is_none_or(|(d, ..)| near < d) {
            best = Some((near, k, face));
        }
    }
    best.map(|(_, k, d)| (k, d))
}

pub fn run(
    mut p: Painter,
    stage: Res<Stage>,
    desk: Res<Desk>,
    mut bench: ResMut<Bench>,
    mut lens: Single<(&mut Camera, &mut Transform), With<Lens>>,
    mut looks: Query<&mut Look>,
    mut materials: ResMut<Assets<Gloss>>,
) {
    let on = desk.open == Some(Tab::Shop);
    if bench.day != on {
        // A bancada tem luz de dia. O mapa, escondido, recebe a dele de volta depois.
        bench.day = on;
        let mood = if on { DAY } else { stage.mood };
        let settings = p.settings.clone();
        p.art.tune(&mut materials, Some(mood), &settings);
    }
    if lens.0.is_active != on {
        lens.0.is_active = on;
    }
    if !on {
        return;
    }
    let g = stage.game();
    let plan = &g.kit.plans[desk.slots[0]];
    *p.preview = true;
    let root = *bench.root.get_or_insert_with(|| {
        let root = p
            .commands
            .spawn((Transform::from_translation(FAR), Visibility::default()))
            .id();
        plate(&mut p, root);
        root
    });
    // ---------- câmera ----------
    let view = View::new(desk.orbit);
    lens.1
        .set_if_neq(Transform::from_translation(FAR + view.eye).with_rotation(view.look));
    // ---------- peças ----------
    let old = bench.plan.take();
    let fresh = old.as_ref() != Some(plan);
    if fresh {
        for (_, e) in bench.cubes.drain() {
            p.commands.entity(e).despawn();
        }
        for (k, piece) in &plan.0 {
            let e = p.actor(root, spot(*k), Quat::IDENTITY);
            fit(&mut p, e, *k, *piece, plan);
            bench.cubes.insert(*k, e.entity);
        }
    }
    bench.plan = Some(plan.clone());
    // ---------- o que um clique faria ----------
    let trial = desk.trial(&g).map(|t| match t {
        Ok((next, new)) => {
            let all = new.iter().filter_map(|k| Some((*k, next.get(*k)?)));
            (all.collect::<Vec<_>>(), true)
        }
        Err(_) => {
            // Mostra em vermelho onde ela não entra.
            let spot = desk.face.zip(desk.part).and_then(|((on, d), part)| {
                let k = beside(on, d);
                let side = if d < 4 && part != Part::Wheel { d } else { 0 };
                let dir = desk.dir.unwrap_or(side);
                let piece = Piece {
                    part,
                    dir,
                    on: Some(on),
                };
                (!plan.has(k) && k[1] >= 0).then_some((k, piece))
            });
            (spot.into_iter().collect(), false)
        }
    });
    if bench.trial != trial {
        for e in bench.ghosts.drain(..) {
            p.commands.entity(e).despawn();
        }
        if let Some((all, good)) = &trial {
            let mut next = plan.clone();
            for (k, piece) in all {
                next.put(*k, *piece);
            }
            for (k, piece) in all {
                let e = p.actor(root, spot(*k), Quat::IDENTITY);
                let cell = p.nest(e, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.97));
                fit(&mut p, cell, *k, *piece, &next);
                p.commands.entity(e.entity).insert(Look {
                    fade: 0.42,
                    kind: if *good { 1 } else { 2 },
                    force: if *good { 0.55 } else { 0.95 },
                    ..default()
                });
                bench.ghosts.push(e.entity);
            }
        }
        bench.trial = trial;
    }
    p.flush();
    *p.preview = false;
    // De mão vazia, a peça embaixo do cursor clareia, junto com a gêmea.
    let lit = desk.face.filter(|_| desk.part.is_none()).map(|f| f.0);
    let twin = lit.filter(|_| desk.mirror).map(mirror).filter(|k| {
        let part = |k: Key| plan.get(k).map(|p| p.part);
        lit.is_some_and(|l| part(l) == part(*k) && part(l) != Some(Part::Furnace))
    });
    for (k, e) in &bench.cubes {
        if let Ok(mut look) = looks.get_mut(*e) {
            let flash = if Some(*k) == lit || Some(*k) == twin {
                0.34
            } else {
                0.
            };
            if look.flash != flash {
                look.flash = flash;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::steer::central, *};
    use crate::game::rules::parts::{CORE, FRONT, RIGHT, cart, duo_cart, saw_cart};

    const ARROWS: [IVec2; 4] = [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y];

    /// Máquinas de vários tamanhos, com cada tipo de peça na mão e sem nenhuma.
    fn benches() -> Vec<(Plan, Option<Part>)> {
        let hands = [
            None,
            Some(Part::Block),
            Some(Part::Wheel),
            Some(Part::Saw),
            Some(Part::Driver),
        ];
        [Plan::default(), cart(), saw_cart(), duo_cart()]
            .iter()
            .flat_map(|p| hands.map(|h| (p.clone(), h)))
            .collect()
    }
    fn orbits() -> impl Iterator<Item = Vec3> {
        (0..24).map(|i| Vec3::new((i % 8) as f32 * 0.8, 0.1 + (i / 8) as f32 * 0.6, 12.2))
    }
    /// Todas as paradas a que se chega só com as setas, a partir da primeira.
    fn reached(view: &View, all: &[Stop<Face>], held: bool) -> Vec<Face> {
        let mut seen: Vec<Face> = central(SIZE / 2., all)
            .map(|i| all[i].what)
            .into_iter()
            .collect();
        let mut i = 0;
        while i < seen.len() {
            for by in ARROWS {
                let to = view.step(seen[i], by, held, all);
                seen.extend(to.filter(|f| !seen.contains(f)));
            }
            i += 1;
        }
        seen
    }

    #[test]
    fn arrows_reach_every_face() {
        for (plan, part) in benches() {
            let mut ever = vec![];
            let mut every = vec![];
            for orbit in orbits() {
                let view = View::new(orbit);
                let all = view.stops(&plan, part, Limits::PROLOGUE);
                let seen = reached(&view, &all, part.is_some());
                let missed = all
                    .iter()
                    .find(|s| s.veil != Veil::Hidden && !seen.contains(&s.what));
                assert_eq!(missed, None, "{} com {part:?} de {orbit}", plan.name());
                every.extend(all.iter().map(|s| (s.what.0, part.map(|_| s.what.1))));
                ever.extend(seen.iter().map(|f| (f.0, part.map(|_| f.1))));
            }
            // As escondidas de um lado aparecem girando a câmera.
            assert!(
                every.iter().all(|f| ever.contains(f)),
                "{} com {part:?}",
                plan.name()
            );
        }
    }

    #[test]
    fn the_view_knows_what_is_in_front() {
        // De frente e um pouco de cima.
        let view = View::new(Vec3::new(std::f32::consts::PI, 0.5, 12.));
        let plan = cart();
        let front = beside(CORE, FRONT);
        assert!(view.sees(&plan, (front, FRONT)) && view.sees(&plan, (CORE, UP)));
        assert!(!view.sees(&plan, (CORE, 2)), "as costas não aparecem");
        assert!(!view.sees(&plan, (CORE, FRONT)), "tem um bloco encostado");
        assert_eq!(view.front(&plan, front), Some(FRONT));
        let [a, .., z] = view.corners((front, FRONT), true);
        assert!(Rect::from_corners(a, z).size().min_element() < SIZE.x);
        assert!((view.at(Vec3::Y * 0.75) - SIZE / 2.).length() < 0.1);
        // O dedo no meio de uma face que se vê acerta essa face.
        for f in [(front, FRONT), (CORE, UP)] {
            assert_eq!(view.pick(&plan, view.at(facing(f))), Some(f));
        }
    }

    #[test]
    fn the_cursor_stays_near_after_fitting() {
        let view = View::new(Vec3::new(1., 0.5, 12.));
        let body = Plan::build(&[(CORE, 2, Part::Block, None)]);
        let now = (CORE, RIGHT);
        let fit = |plan: &Plan, on: Face, part| {
            let limits = Limits::PROLOGUE;
            let (next, _) = plan.attach(on.0, on.1, part, None, true, limits).unwrap();
            let all = view.stops(&next, Some(part), limits);
            (near(&next, on, true, &all).unwrap(), next)
        };
        // A segunda roda vai no bloco de trás, e não em cima da primeira.
        assert_eq!(fit(&body, now, Part::Wheel).0, ([0, 0, 1], RIGHT));
        // Sem outro lugar por perto, a fileira cresce para o mesmo lado.
        assert_eq!(
            fit(&Plan::default(), now, Part::Block).0,
            ([1, 0, 0], RIGHT)
        );
        // Onde ainda serve, fica.
        let all = view.stops(&body, Some(Part::Block), Limits::PROLOGUE);
        assert_eq!(near(&body, now, true, &all), Some(now));
        // De mão vazia, a peça que saiu passa o cursor para a vizinha.
        let all = view.stops(&body, None, Limits::PROLOGUE);
        assert_eq!(
            near(&body, ([1, 0, 1], UP), false, &all).unwrap().0,
            [0, 0, 1]
        );
    }
}
