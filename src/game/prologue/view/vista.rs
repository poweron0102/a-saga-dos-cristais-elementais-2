//! O vale visto dos dois mirantes: o céu, a mata que vai do cinza ao verde, a cidade sem
//! uma luz e o mar de nuvens que esconde o pé da montanha.
//!
//! Fica longe demais para o terreno do jogo, então é um cenário à parte, de uma malha só e
//! com a luz já pintada. Só existe enquanto há um mirante, e só aparece com a câmera
//! virada. A conta daqui é a do olho: `x` para a direita, `y` para cima e `-z` para a
//! frente, com o olho no zero.
use super::{Stage, camera, ground};
use crate::game::{
    prologue::sculpt::{MARGIN, drift, snap},
    rules::land::SCALE,
    visuals::{
        art::{color, pitch, roll, yaw},
        surfaces::noise,
    },
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Cor pronta no vértice, sem luz nem textura.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct Air {
    /// Para onde as nuvens andam.
    #[uniform(0)]
    wind: Vec4,
    /// Nuvem, que deixa ver o que está atrás.
    cloud: bool,
}

impl Material for Air {
    fn fragment_shader() -> ShaderRef {
        "embedded://a_saga_dos_cristais_elementais_2/game/prologue/view/vista.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.cloud {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }
    /// O olho fica no meio da nuvem, e ela seria pintada por último, por cima dos vidros
    /// da montanha.
    fn depth_bias(&self) -> f32 {
        if self.cloud { -10_000. } else { 0. }
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

pub fn plugin(app: &mut App) {
    embedded_asset!(app, "vista.wesl");
    app.add_plugins(MaterialPlugin::<Air>::default());
}

/// O vale que está no mundo, e se é o do fim.
#[derive(Component)]
pub struct Valley(bool);

/// Põe o vale no mundo quando o roteiro marca um mirante, e o mostra com a câmera virada.
pub fn unroll(
    mut commands: Commands,
    stage: Res<Stage>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut paints: ResMut<Assets<Air>>,
    mut old: Query<(Entity, &Valley, &mut Visibility)>,
) {
    let now = {
        let g = stage.game();
        g.vista.map(|v| {
            // A névoa de lá, e não a de onde a dupla está agora.
            let z = v.posts[0].y * SCALE - MARGIN as f32;
            (v.last, camera::lookout(&g, &v), ground::climate(&g, z, 0.))
        })
    };
    let mut standing = false;
    for (e, valley, mut seen) in &mut old {
        if now.is_none_or(|n| n.0 != valley.0) {
            commands.entity(e).despawn();
            continue;
        }
        standing = true;
        seen.set_if_neq(if stage.swing > 0. {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let Some((last, eye, mood)) = now.filter(|_| !standing) else {
        return;
    };
    // A névoa do terreno já é cheia sete blocos abaixo do chão.
    let mist = mood.level - 6.8 - eye.translation.y;
    let scene = Scene::new(last, mood.abyss.truncate(), mist);
    let root = commands
        .spawn((
            Valley(last),
            ChildOf(stage.root),
            Transform::from_translation(eye.translation).with_rotation(yaw(camera::turn(1.))),
            Visibility::Hidden,
        ))
        .id();
    for (clay, cloud) in [(scene.solid(), false), (scene.clouds(), true)] {
        commands.spawn((
            ChildOf(root),
            Mesh3d(meshes.add(clay.mesh())),
            MeshMaterial3d(paints.add(Air {
                wind: Vec4::new(0.022, 0.009, 0., 0.),
                cloud,
            })),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

fn ink(c: u32) -> Vec3 {
    color(c).to_linear().to_vec3()
}
fn smooth(k: f32) -> f32 {
    let k = k.clamp(0., 1.);
    k * k * (3. - 2. * k)
}
/// Sorteio de 0 a 1 que é sempre o mesmo para a mesma casa.
fn dice(x: i32, y: i32) -> f32 {
    (noise(x, y) % 4096) as f32 / 4095.
}

/// Malha em construção: ponto, cor e, nas nuvens, o lugar no desenho delas.
#[derive(Default)]
struct Clay {
    pos: Vec<Vec3>,
    tint: Vec<Vec4>,
    puff: Vec<Vec2>,
    idx: Vec<u32>,
}

impl Clay {
    /// Quatro cantos em volta, cada um com a sua cor.
    fn quad(&mut self, at: [Vec3; 4], tint: [Vec4; 4]) {
        let n = self.pos.len() as u32;
        self.pos.extend(at);
        self.tint.extend(tint);
        self.idx.extend([0, 1, 2, 0, 2, 3].map(|k| n + k));
    }
    fn mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        );
        if !self.puff.is_empty() {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.puff);
        }
        mesh.with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.tint)
            .with_inserted_indices(Indices::U32(self.idx))
    }
}

/// Uma vista: distâncias em blocos a partir do olho, e as cores da hora.
struct Scene {
    last: bool,
    /// Quanto o vale está abaixo do olho.
    drop: f32,
    /// A cidade: para a direita e para a frente.
    city: Vec2,
    /// Até onde a cidade secou o mato.
    blight: f32,
    /// Onde o chão do vale começa e termina.
    reach: (f32, f32),
    /// O céu: no horizonte, logo acima e no alto. E o clarão de um lado.
    low: Vec3,
    middle: Vec3,
    high: Vec3,
    blush: Vec3,
    /// A luz da hora, no claro e na sombra, e de onde ela vem.
    sun: Vec3,
    shade: Vec3,
    from: Vec3,
    /// A cor da névoa do terreno, e a altura dela.
    abyss: Vec3,
    mist: f32,
}

/// Quanto o vale abre para os lados, por bloco para a frente. Cabe na tela mais larga.
const SPREAD: f32 = 0.66;

impl Scene {
    fn new(last: bool, abyss: Vec3, mist: f32) -> Self {
        if last {
            Self {
                last,
                drop: 185.,
                city: Vec2::new(92., 1400.),
                blight: 900.,
                reach: (330., 2300.),
                low: ink(0x8a6a92) * 0.9,
                middle: ink(0x4a4a80) * 0.8,
                high: ink(0x141b3c) * 0.8,
                blush: ink(0xc06a5c) * 0.8,
                sun: ink(0xa9b6ea) * 0.62,
                shade: ink(0x5a5f9c) * 0.42,
                from: Vec3::new(-0.62, 0.62, 0.35).normalize(),
                abyss,
                mist,
            }
        } else {
            Self {
                last,
                drop: 92.,
                city: Vec2::new(86., 760.),
                blight: 560.,
                reach: (170., 1400.),
                low: ink(0xf6d3a6) * 1.25,
                middle: ink(0xb9cbe0) * 1.2,
                high: ink(0x6f9fd2) * 1.1,
                blush: ink(0xffb469) * 1.5,
                sun: ink(0xffdcae) * 1.25,
                shade: ink(0x9db4dc) * 0.62,
                from: Vec3::new(0.7, 0.55, 0.42).normalize(),
                abyss,
                mist,
            }
        }
    }

    // ---------- cor ----------
    /// O que está longe vai tomando a cor do horizonte.
    fn haze(&self, c: Vec3, at: Vec3) -> Vec3 {
        let far = at.length() / (self.reach.1 * 1.5);
        c.lerp(self.low.lerp(self.middle, 0.7), 1. - (-far.powf(1.6)).exp())
    }
    fn lit(&self, c: Vec3, normal: Vec3, at: Vec3) -> Vec4 {
        let light =
            self.shade * (0.75 + 0.25 * normal.y) + self.sun * normal.dot(self.from).max(0.);
        self.haze(c * light, at).extend(1.)
    }
    fn sky(&self, up: f32, side: f32) -> Vec3 {
        let base = if up < 0.13 {
            self.low.lerp(self.middle, smooth(up / 0.13))
        } else {
            self.middle.lerp(self.high, smooth((up - 0.13) / 0.6))
        };
        // O sol se põe à direita, para lá do quadro.
        let glow = (-(side - 0.75).powi(2) * 2.2).exp() * (-up.max(0.) * 7.).exp();
        base.lerp(self.blush, glow * 0.75)
    }

    // ---------- chão ----------
    /// Altura do chão acima da planície da cidade.
    fn hill(&self, p: Vec2) -> f32 {
        let k = self.blight / 560.;
        let far = p.distance(self.city) / self.blight;
        let roll = drift(p, 120. * k, 11) * 30. + drift(p, 44. * k, 12) * 10.;
        // As encostas fecham o vale dos lados, e descem de novo antes de ele acabar: a
        // beirada dele fica embaixo das nuvens.
        let aside = p.x.abs() / p.y;
        let side = smooth((aside - 0.26) / 0.3) * (1. - smooth((aside - 0.48) / 0.14));
        (roll * smooth((far - 0.1) / 0.7) + side * 90. * (0.5 + drift(p, 90. * k, 13))) * k
    }
    /// A estrada que os dois subiram: sai da cidade e some embaixo do mirante.
    fn road(&self, z: f32) -> f32 {
        let k = (z / self.city.y).clamp(0., 1.);
        self.city.x * k + (z * 0.013).sin() * 60. * (1. - k).sqrt() * k
    }
    fn river(&self, z: f32) -> f32 {
        let far = z - self.city.y;
        self.city.x - 74. + (far * 0.008).sin() * 58. + far * 0.16
    }
    /// Cinza perto da cidade, verde perto da montanha, sem lugar nenhum em que mude.
    fn growth(&self, p: Vec2) -> f32 {
        let far = p.distance(self.city) / self.blight;
        smooth(far + (drift(p, 80., 21) - 0.5) * 0.14 - 0.08)
    }

    fn ground(&self, clay: &mut Clay) {
        let (near, far) = self.reach;
        let big = self.blight / 560.;
        // Casas maiores ao longe, para nenhuma ficar menor que o olho vê.
        let zones = [
            (near, near + (far - near) * 0.27, 5.),
            (near + (far - near) * 0.27, near + (far - near) * 0.58, 8.),
            (near + (far - near) * 0.58, far, 12.),
        ];
        for (from, to, side) in zones {
            let side = side * big;
            let (first, end) = ((from / side) as i32, (to / side) as i32);
            for j in first..end {
                let z = (j as f32 + 0.5) * side;
                let wide = ((z * SPREAD + 40.) / side) as i32;
                for i in -wide..=wide {
                    self.tuft(clay, IVec2::new(i, j), side, j == first);
                }
            }
        }
    }

    /// Uma casa do vale: o topo, as faces que se veem e, no mato, uma copa.
    fn tuft(&self, clay: &mut Clay, cell: IVec2, side: f32, first: bool) {
        let p = (cell.as_vec2() + 0.5) * side;
        let height = |p: Vec2| snap(self.hill(p), side * 0.42);
        let h = height(p);
        let (x, z) = (p.x, p.y);
        let life = self.growth(p);
        let far = p.distance(self.city);
        let wet = (x - self.river(z)).abs() < side.max(7.);
        let trodden = (x - self.road(z)).abs() < side * 0.6;
        let patch = drift(p, 34., 31);
        let ash = ink(0xb4afaa).lerp(ink(0x9a9590), patch);
        let grass = ink(0x9cc848).lerp(ink(0x62a84a), patch);
        let mut c = ash.lerp(grass, life);
        if wet {
            c = ink(0x5b6a74).lerp(ink(0x4f93b4), life);
        } else if trodden {
            c = ink(0xa39a90).lerp(ink(0xc9a877), life);
        } else if far < self.blight * 0.5 {
            // Em volta da cidade ainda se vê onde eram as plantações.
            let field = (p / Vec2::new(46., 30.)).floor().as_ivec2();
            c *= 0.86 + 0.26 * dice(field.x + 90, field.y);
        }
        c *= 0.93 + 0.14 * dice(cell.x, cell.y);
        let floor = -self.drop - if wet { side * 0.3 } else { 0. };
        let half = side / 2.;
        self.top(clay, Vec3::new(x, floor + h, -z), Vec2::splat(half), c);
        // Só a face da frente e a que dá para o meio da tela aparecem.
        let drop = if first {
            h + 40.
        } else {
            h - height(p - Vec2::Y * side)
        };
        if drop > 0. {
            self.front(
                clay,
                Vec3::new(x, floor + h, -z + half),
                half,
                drop,
                c * 0.9,
            );
        }
        let inner = -x.signum();
        let drop = h - height(p + Vec2::X * inner * side);
        if drop > 0. {
            let at = Vec3::new(x + inner * half, floor + h, -z);
            self.flank(clay, at, half, drop, inner, c * 0.9);
        }
        // Mata: rala e baixa perto da cidade, fechada perto da montanha.
        let wood = drift(p, 60. * self.blight / 560., 41);
        let thick = 0.62 - 0.2 * life;
        let clear = wet || trodden || far < 88.;
        if clear || wood < thick || dice(cell.x + 500, cell.y) < 0.25 {
            return;
        }
        let tall = side * (0.5 + 0.7 * dice(cell.x, cell.y + 500)) * (0.5 + 0.5 * life);
        let leaf = ink(0x86807c).lerp(ink(0x3c8a44), life) * (0.85 + 0.3 * patch);
        let half = half * (0.6 + 0.25 * dice(cell.x + 40, cell.y + 7));
        let up = floor + h + tall;
        self.top(clay, Vec3::new(x, up, -z), Vec2::splat(half), leaf);
        self.front(clay, Vec3::new(x, up, -z + half), half, tall, leaf);
        let at = Vec3::new(x + inner * half, up, -z);
        self.flank(clay, at, half, tall, inner, leaf);
    }

    fn top(&self, clay: &mut Clay, at: Vec3, half: Vec2, c: Vec3) {
        let v = |x: f32, z: f32| at + Vec3::new(x * half.x, 0., z * half.y);
        let tint = self.lit(c, Vec3::Y, at);
        let at = [v(-1., 1.), v(1., 1.), v(1., -1.), v(-1., -1.)];
        clay.quad(at, [tint; 4]);
    }
    /// Face virada para quem olha, com o meio da beirada de cima em `at`.
    fn front(&self, clay: &mut Clay, at: Vec3, half: f32, drop: f32, c: Vec3) {
        let v = |x: f32, y: f32| at + Vec3::new(x * half, -y, 0.);
        let tint = self.lit(c, Vec3::Z, at);
        let at = [v(-1., drop), v(1., drop), v(1., 0.), v(-1., 0.)];
        clay.quad(at, [tint; 4]);
    }
    fn flank(&self, clay: &mut Clay, at: Vec3, half: f32, drop: f32, way: f32, c: Vec3) {
        let v = |z: f32, y: f32| at + Vec3::new(0., -y, z * half);
        let tint = self.lit(c, Vec3::X * way, at);
        let at = [v(-1., drop), v(1., drop), v(1., 0.), v(-1., 0.)];
        clay.quad(at, [tint; 4]);
    }

    // ---------- cidade ----------
    /// Peça redonda ou de quinas: o perfil é raio e altura, de baixo para cima.
    fn lathe(
        &self,
        clay: &mut Clay,
        at: Vec3,
        lean: Quat,
        sides: usize,
        profile: &[(f32, f32)],
        c: Vec3,
    ) {
        let point = |r: f32, y: f32, k: usize| {
            let a = (k as f32 + 0.5) / sides as f32 * TAU;
            at + lean * Vec3::new(a.cos() * r, y, a.sin() * r)
        };
        for part in profile.windows(2) {
            let ((r0, y0), (r1, y1)) = (part[0], part[1]);
            for k in 0..sides {
                let a = (k as f32 + 1.) / sides as f32 * TAU;
                let slope = Vec2::new(y1 - y0, r0 - r1).normalize_or_zero();
                let normal = lean * Vec3::new(a.cos() * slope.x, slope.y, a.sin() * slope.x);
                let corners = [
                    point(r0, y0, k),
                    point(r0, y0, k + 1),
                    point(r1, y1, k + 1),
                    point(r1, y1, k),
                ];
                clay.quad(corners, [self.lit(c, normal, at); 4]);
            }
        }
    }

    /// A Cidadela-Forja sem uma luz: a torre do relógio, as chaminés sem fumo, as cúpulas
    /// e os quatro cristais, partidos.
    fn citadel(&self, clay: &mut Clay) {
        let home = Vec3::new(self.city.x, -self.drop, -self.city.y);
        let at = |x: f32, y: f32, z: f32| home + Vec3::new(x, y, z);
        let bronze = ink(0x6e5a4c);
        let stone = ink(0x77747c);
        let slate = ink(0x45424f);
        let still = Quat::IDENTITY;
        self.lathe(
            clay,
            home,
            still,
            20,
            &[(84., -6.), (78., 5.)],
            ink(0x6d6864),
        );
        self.lathe(
            clay,
            home,
            still,
            20,
            &[(72., 4.), (71., 14.), (67., 14.)],
            stone,
        );
        for k in 0..10 {
            let a = k as f32 / 10. * TAU + 0.2;
            let p = at(a.cos() * 70., 4., a.sin() * 70.);
            self.lathe(
                clay,
                p,
                still,
                6,
                &[(5., 0.), (4.6, 16.), (5.6, 17.), (0., 24.)],
                stone,
            );
        }
        // Os quatro cristais, um em cada bairro.
        let shards = [
            (Vec2::new(-46., 30.), 0xc06058, 0.34),
            (Vec2::new(-20., 52.), 0x6088b8, 0.2),
            (Vec2::new(26., 50.), 0x68a070, -0.24),
            (Vec2::new(50., 24.), 0xd0d4dc, -0.36),
        ];
        let mut taken: Vec<Vec2> = vec![Vec2::ZERO, Vec2::new(-24., -8.), Vec2::new(27., -4.)];
        for (k, (p, hue, lean)) in shards.into_iter().enumerate() {
            taken.push(p);
            let c = ink(0x8a8890).lerp(ink(hue), 0.34);
            let tilt = roll(lean) * yaw(k as f32);
            let tall = 26. + 4. * dice(k as i32, 3);
            let body = [(5., 0.), (8., 7.), (7., tall), (2.5, tall + 2.)];
            self.lathe(clay, at(p.x, 3., p.y), tilt, 6, &body, c);
            // A ponta caiu para o lado.
            let fallen = roll(1.45 * -lean.signum()) * yaw(0.6);
            let tip = [(6., 0.), (6.4, 5.), (0., 15.)];
            let foot = at(p.x - lean.signum() * 11., 8., p.y + 7.);
            self.lathe(clay, foot, fallen, 6, &tip, c * 0.9);
        }
        // A torre do relógio, parada.
        let tower = [
            (12., 0.),
            (11., 16.),
            (8., 18.),
            (7.4, 50.),
            (9.6, 52.),
            (9.6, 57.),
        ];
        self.lathe(clay, at(0., 4., 0.), still, 8, &tower, bronze);
        self.lathe(
            clay,
            at(0., 61., 0.),
            still,
            8,
            &[(7., 0.), (6.4, 8.), (0., 22.)],
            slate,
        );
        self.lathe(
            clay,
            at(0., 46., 7.4),
            pitch(FRAC_PI_2),
            10,
            &[(4.4, 0.), (4.4, 0.8), (0., 0.8)],
            ink(0xa39c90),
        );
        // Duas torres menores, uma de cada guilda.
        for (x, z, tall, c) in [(-24., -8., 36., bronze), (27., -4., 32., stone)] {
            let body = [
                (7., 0.),
                (5.4, 6.),
                (5., tall),
                (6.6, tall + 1.),
                (6., tall + 6.),
            ];
            self.lathe(clay, at(x, 4., z), still, 8, &body, c);
            let roof = [(6.6, 0.), (4.6, 5.), (0.8, 8.), (0., 20.)];
            self.lathe(clay, at(x, tall + 10., z), still, 8, &roof, slate);
        }
        for i in -7_i32..=7 {
            for j in -7_i32..=7 {
                let nudge = Vec2::new(dice(i, j + 60), dice(i + 60, j)) - 0.5;
                let p = (Vec2::new(i as f32, j as f32) + nudge * 0.5) * 9.4;
                if p.length() > 62. || taken.iter().any(|q| q.distance(p) < 12.) {
                    continue;
                }
                let r = dice(i + 9, j + 9);
                // Mais baixas na beirada, e cada vez mais juntas no meio.
                let tall = (6. + 12. * dice(i + 20, j)) * (1.25 - p.length() / 90.);
                let c = [bronze, stone, ink(0x64565a)][(r * 2.99) as usize];
                let c = c * (0.8 + 0.4 * dice(i, j));
                let foot = at(p.x, 3., p.y);
                match (r * 100.) as i32 % 9 {
                    0 => {
                        // Chaminé sem fumo.
                        let pipe = [
                            (2.4, 0.),
                            (1.9, tall + 20.),
                            (2.8, tall + 21.),
                            (2.8, tall + 23.),
                        ];
                        self.lathe(clay, foot, still, 6, &pipe, bronze);
                    }
                    1 => {
                        let dome = [
                            (6., 0.),
                            (6., tall),
                            (5.2, tall + 3.),
                            (3., tall + 5.4),
                            (0., tall + 6.4),
                        ];
                        self.lathe(clay, foot, still, 8, &dome, c);
                    }
                    _ => {
                        let turn = yaw(PI / 4. * 0.1 * (r - 0.5));
                        let w = 4.4 + 1.6 * dice(i + 3, j + 33);
                        self.lathe(clay, foot, turn, 4, &[(w, 0.), (w, tall)], c);
                        let roof = [(w * 1.12, tall), (w * 0.2, tall + 4.)];
                        self.lathe(clay, foot, turn, 4, &roof, slate * (0.8 + 0.5 * r));
                    }
                }
            }
        }
    }

    // ---------- céu e horizonte ----------
    fn dome(&self, clay: &mut Clay) {
        const FAR: f32 = 4000.;
        const TURN: usize = 48;
        let rings = [
            -0.5, -0.02, 0.02, 0.05, 0.09, 0.14, 0.22, 0.36, 0.7, 1.2, FRAC_PI_2,
        ];
        let corner = |up: f32, k: usize| {
            let side = k as f32 / TURN as f32 * TAU - PI;
            let way = Vec3::new(side.sin() * up.cos(), up.sin(), -side.cos() * up.cos());
            (way * FAR, self.sky(up, side).extend(1.))
        };
        for pair in rings.windows(2) {
            for k in 0..TURN {
                let four = [
                    corner(pair[0], k),
                    corner(pair[0], k + 1),
                    corner(pair[1], k + 1),
                    corner(pair[1], k),
                ];
                clay.quad(four.map(|c| c.0), four.map(|c| c.1));
            }
        }
        if !self.last {
            return;
        }
        for k in 0..260 {
            let side = (dice(k, 71) - 0.5) * 2.4;
            let up = 0.03 + dice(k, 72).powi(2) * 0.6;
            let way = yaw(-side) * pitch(up);
            let size = 2.2 + 3.4 * dice(k, 73).powi(3);
            let middle = way * Vec3::NEG_Z * FAR * 0.95;
            let v = |x: f32, y: f32| middle + way * Vec3::new(x * size, y * size, 0.);
            let bright = (0.5 + 1.3 * dice(k, 74)) * smooth(up / 0.16);
            let tint = self.sky(up, side) + ink(0xdfe6ff) * bright;
            let at = [v(-1., -1.), v(1., -1.), v(1., 1.), v(-1., 1.)];
            clay.quad(at, [tint.extend(1.); 4]);
        }
    }

    /// Três serras, cada uma mais longe, mais alta e mais clara.
    fn ridges(&self, clay: &mut Clay) {
        for k in 0..3 {
            let far = self.reach.1 * (1.06 + 0.22 * k as f32);
            let step = 0.017;
            let top = |i: i32| {
                let p = Vec2::new(i as f32 * 2.2, k as f32 * 40.);
                let h = drift(p, 21., 51 + k) * 0.7 + drift(p, 7., 61 + k) * 0.3;
                snap(h * far * (0.035 + 0.028 * k as f32), far * 0.0036)
            };
            for i in -85..85 {
                let a = i as f32 * step;
                let v = |a: f32, y: f32| Vec3::new(a.sin() * far, y, -a.cos() * far);
                let foot = -self.drop - 60.;
                let peak = -self.drop + top(i);
                let at = [v(a, foot), v(a + step, foot), v(a + step, peak), v(a, peak)];
                let base = ink(0x5f7a6c) * (self.shade + self.sun * 0.35);
                let veil = self.low.lerp(self.middle, 0.35);
                let c = base.lerp(veil, 0.5 + 0.17 * k as f32).extend(1.);
                clay.quad(at, [c; 4]);
            }
        }
    }

    fn solid(&self) -> Clay {
        let mut clay = Clay::default();
        self.ground(&mut clay);
        self.citadel(&mut clay);
        self.ridges(&mut clay);
        self.dome(&mut clay);
        clay
    }

    // ---------- nuvens ----------
    fn clouds(&self) -> Clay {
        let mut clay = Clay::default();
        // O mar de nuvens: cheio em volta da montanha e dos lados, e aberto na frente.
        let big = self.drop / 92.;
        let rings = [
            6., 30., 55., 75., 92., 112., 138., 170., 210., 270., 360., 520., 800., 1300., 2200.,
            3600.,
        ];
        self.sheet(&mut clay, &rings, |r, side| {
            let sides = smooth((side.abs() - 0.45) / 0.12);
            let near = 1. - smooth((r - 62.) / (110. * big));
            let sink = smooth((r - 70.) / (500. * big));
            let y = self.mist + (-self.drop * 0.62 - self.mist) * sink;
            let white = self.low.lerp(self.middle, 0.5);
            let c = self.abyss.lerp(white, smooth((r - 58.) / (420. * big)));
            (y, c, near.max(sides))
        });
        // Fiapos soltos no meio do caminho.
        let rings = [180., 230., 290., 360., 440.].map(|r| r * big);
        self.sheet(&mut clay, &rings, |r, side| {
            let k = (r / big - 180.) / 260.;
            let a = (k * PI).sin().max(0.) * 0.34 * (0.6 + 0.4 * (side * 9. + 1.).sin());
            let c = self.low.lerp(self.middle, 0.55).lerp(self.abyss, 0.25);
            (-self.drop * 0.5, c, a)
        });
        self.streaks(&mut clay);
        clay
    }

    /// Folha em volta do olho: cada anel diz altura, cor e quanto tapa.
    fn sheet(&self, clay: &mut Clay, rings: &[f32], at: impl Fn(f32, f32) -> (f32, Vec3, f32)) {
        const TURN: usize = 96;
        let corner = |r: f32, k: usize| {
            let side = k as f32 / TURN as f32 * TAU - PI;
            let (y, c, a) = at(r, side);
            let p = Vec3::new(side.sin() * r, y, -side.cos() * r);
            (p, c.extend(a), Vec2::new(side * 11., r.ln() * 9.))
        };
        for pair in rings.windows(2) {
            for k in 0..TURN {
                let four = [
                    corner(pair[0], k),
                    corner(pair[0], k + 1),
                    corner(pair[1], k + 1),
                    corner(pair[1], k),
                ];
                if four.iter().all(|c| c.1.w <= 0.001) {
                    continue;
                }
                clay.quad(four.map(|c| c.0), four.map(|c| c.1));
                clay.puff.extend(four.map(|c| c.2));
            }
        }
    }

    /// Nuvens compridas no céu, logo acima das serras.
    fn streaks(&self, clay: &mut Clay) {
        const FAR: f32 = 3700.;
        let rings: [f32; 5] = [0.015, 0.05, 0.085, 0.13, 0.19];
        let full = [0., 0.42, 0.3, 0.4, 0.];
        for n in 0..rings.len() - 1 {
            for k in -40..40 {
                let corner = |n: usize, k: i32| {
                    let (up, side) = (rings[n], k as f32 * 0.04);
                    let way = Vec3::new(side.sin() * up.cos(), up.sin(), -side.cos() * up.cos());
                    let c = self.sky(up * 0.3, side) * 1.12;
                    (way * FAR, c.extend(full[n]), Vec2::new(side * 5., up * 60.))
                };
                let four = [
                    corner(n, k),
                    corner(n, k + 1),
                    corner(n + 1, k + 1),
                    corner(n + 1, k),
                ];
                clay.quad(four.map(|c| c.0), four.map(|c| c.1));
                clay.puff.extend(four.map(|c| c.2));
            }
        }
    }
}
