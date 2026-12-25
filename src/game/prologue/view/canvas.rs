//! Duas malhas refeitas todo quadro: uma opaca e uma translúcida. É nelas que vivem
//! as partículas, as marcas no chão, os brilhos e os anéis. Uma chamada de desenho
//! para cada, por mais cheia que a tela esteja.
use crate::game::visuals::{
    art::{Art, color},
    surfaces::{ICE, LAYER_SHIFT},
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::NotShadowCaster,
    mesh::{Indices, MeshTag, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::TAU;

#[derive(Default)]
struct Sheet {
    pos: Vec<[f32; 3]>,
    nor: Vec<[f32; 3]>,
    uv: Vec<[f32; 2]>,
    kind: Vec<[f32; 2]>,
    lamp: Vec<[f32; 4]>,
    tint: Vec<[f32; 4]>,
    idx: Vec<u32>,
}

impl Sheet {
    fn clear(&mut self) {
        self.pos.clear();
        self.nor.clear();
        self.uv.clear();
        self.kind.clear();
        self.lamp.clear();
        self.tint.clear();
        self.idx.clear();
    }
    fn dot(&mut self, p: Vec3, n: Vec3, ink: &Ink, alpha: f32) {
        self.pos.push(p.to_array());
        self.nor.push(n.to_array());
        self.uv.push([p.x / 3., p.z / 3.]);
        self.kind.push([ink.layer, alpha]);
        self.lamp.push([0.; 4]);
        self.tint.push([ink.rgb.x, ink.rgb.y, ink.rgb.z, ink.glow]);
    }
    fn mesh(&mut self) -> Mesh {
        // Malha vazia não sobe para a placa de vídeo: um triângulo sem área basta.
        if self.idx.is_empty() {
            let ink = Ink::flat(0);
            for _ in 0..3 {
                self.dot(Vec3::NEG_Y * 900., Vec3::Y, &ink, 0.002);
            }
            self.idx.extend([0, 1, 2]);
        }
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.kind.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, self.lamp.clone())
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.tint.clone())
        .with_inserted_indices(Indices::U32(self.idx.clone()))
    }
}

/// Tinta: cor, quanto brilha sozinha e a textura.
#[derive(Clone, Copy)]
pub struct Ink {
    pub rgb: Vec3,
    pub glow: f32,
    layer: f32,
}

impl Ink {
    pub fn flat(c: u32) -> Self {
        Self {
            rgb: Vec3::from_array(color(c).to_linear().to_f32_array_no_alpha()),
            glow: 0.,
            layer: 0.,
        }
    }
    pub fn lit(c: u32, glow: f32) -> Self {
        Self {
            glow,
            ..Self::flat(c)
        }
    }
    pub fn icy(c: u32) -> Self {
        Self {
            layer: (ICE >> LAYER_SHIFT) as f32,
            ..Self::flat(c)
        }
    }
    pub fn blend(self, other: Self, k: f32) -> Self {
        Self {
            rgb: self.rgb.lerp(other.rgb, k),
            glow: self.glow + (other.glow - self.glow) * k,
            layer: self.layer,
        }
    }
}

#[derive(Resource)]
pub struct Canvas {
    solid: Sheet,
    glass: Sheet,
    meshes: [Handle<Mesh>; 2],
    /// Direção da câmera, para o que sempre olha para ela.
    pub right: Vec3,
    pub up: Vec3,
    pub toward: Vec3,
}

impl Canvas {
    pub fn new(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        art: &Art,
        root: Entity,
    ) -> Self {
        let handles = [&art.opaque, &art.glass].map(|material| {
            let mesh = meshes.add(Sheet::default().mesh());
            commands.spawn((
                ChildOf(root),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::default(),
                Visibility::default(),
                NoFrustumCulling,
                NotShadowCaster,
                MeshTag::default(),
            ));
            mesh
        });
        Self {
            solid: default(),
            glass: default(),
            meshes: handles,
            right: Vec3::X,
            up: Vec3::Y,
            toward: Vec3::Z,
        }
    }

    pub fn wipe(&mut self) {
        self.solid.clear();
        self.glass.clear();
    }
    pub fn show(&mut self, meshes: &mut Assets<Mesh>) {
        for (sheet, handle) in [&mut self.solid, &mut self.glass]
            .into_iter()
            .zip(&self.meshes)
        {
            let _ = meshes.insert(handle.id(), sheet.mesh());
        }
    }

    // ---------- formas ----------
    fn face(sheet: &mut Sheet, p: [Vec3; 4], n: Vec3, ink: &Ink, alpha: f32) {
        let base = sheet.pos.len() as u32;
        for q in p {
            sheet.dot(q, n, ink, alpha);
        }
        sheet.idx.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
    }

    /// Caixinha: caco, faísca, gota, folha. `alpha` zero desenha opaco.
    pub fn cube(&mut self, at: Vec3, size: Vec3, turn: Quat, ink: Ink, alpha: f32) {
        let h = size * 0.5;
        let sheet = if alpha > 0. {
            &mut self.glass
        } else {
            &mut self.solid
        };
        for (n, u, w) in [
            (Vec3::Y, Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z),
            (Vec3::X, Vec3::NEG_Z, Vec3::Y),
            (Vec3::NEG_X, Vec3::Z, Vec3::Y),
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
        ] {
            let corner = |a: f32, b: f32| at + turn * ((n + u * a + w * b) * h);
            Self::face(
                sheet,
                [
                    corner(-1., -1.),
                    corner(1., -1.),
                    corner(1., 1.),
                    corner(-1., 1.),
                ],
                turn * n,
                &ink,
                alpha,
            );
        }
    }

    /// Cristal de oito faces: chama, gelo, brasa.
    pub fn gem(&mut self, at: Vec3, size: Vec3, turn: Quat, ink: Ink, alpha: f32) {
        let h = size * 0.5;
        let sheet = if alpha > 0. {
            &mut self.glass
        } else {
            &mut self.solid
        };
        let tip = |s: f32| at + turn * Vec3::new(0., s * h.y, 0.);
        let ring: [Vec3; 4] = [(1., 0.), (0., -1.), (-1., 0.), (0., 1.)]
            .map(|(x, z)| at + turn * Vec3::new(x * h.x, -h.y * 0.18, z * h.z));
        for i in 0..4 {
            let (a, b) = (ring[i], ring[(i + 1) % 4]);
            for (p, q, r) in [(a, b, tip(1.)), (b, a, tip(-1.))] {
                let n = (q - p).cross(r - p).normalize_or(Vec3::Y);
                let base = sheet.pos.len() as u32;
                for k in [p, q, r] {
                    sheet.dot(k, n, &ink, alpha);
                }
                sheet.idx.extend([base, base + 1, base + 2]);
            }
        }
    }

    /// Disco macio virado para a câmera: brilho, fumaça e vapor.
    pub fn puff(&mut self, at: Vec3, d: f32, ink: Ink, alpha: f32) {
        self.disc(at, self.right * d * 0.5, self.up * d * 0.5, ink, alpha, 0.);
    }

    /// Mancha macia deitada no chão.
    pub fn stain(&mut self, at: Vec3, d: f32, ink: Ink, alpha: f32) {
        self.disc(at, Vec3::X * d * 0.5, Vec3::NEG_Z * d * 0.5, ink, alpha, 0.);
    }

    fn disc(&mut self, at: Vec3, right: Vec3, up: Vec3, ink: Ink, alpha: f32, edge: f32) {
        const N: u32 = 10;
        let n = if edge > 0. { Vec3::Y } else { self.toward };
        let alpha = alpha.max(0.003);
        let g = &mut self.glass;
        let base = g.pos.len() as u32;
        g.dot(at, n, &ink, alpha);
        for (r, k) in [(0.55, 0.55), (1., 0.004)] {
            for i in 0..N {
                let (s, c) = (i as f32 * TAU / N as f32).sin_cos();
                g.dot(
                    at + (right * c + up * s) * r,
                    n,
                    &ink,
                    (alpha * k).max(0.002),
                );
            }
        }
        for i in 0..N {
            let j = (i + 1) % N;
            g.idx.extend([
                base,
                base + 1 + i,
                base + 1 + j,
                base + 1 + i,
                base + 1 + N + i,
                base + 1 + N + j,
                base + 1 + i,
                base + 1 + N + j,
                base + 1 + j,
            ]);
        }
    }

    /// Anel deitado, para ondas na água e pancadas.
    pub fn ring(&mut self, at: Vec3, inner: f32, outer: f32, ink: Ink, alpha: f32) {
        const N: u32 = 28;
        let g = &mut self.glass;
        let base = g.pos.len() as u32;
        let alpha = alpha.max(0.003);
        for (r, a) in [(inner, alpha * 0.1), (outer, alpha)] {
            for i in 0..N {
                let (s, c) = (i as f32 * TAU / N as f32).sin_cos();
                g.dot(
                    at + Vec3::new(c * r, 0., s * r),
                    Vec3::Y,
                    &ink,
                    a.max(0.002),
                );
            }
        }
        for i in 0..N {
            let j = (i + 1) % N;
            g.idx.extend([
                base + i,
                base + j,
                base + N + j,
                base + i,
                base + N + j,
                base + N + i,
            ]);
        }
    }

    /// Pedaço de anel deitado, com o meio virado para a câmera, para a vida não
    /// sumir atrás de quem está em cima dela. `part` vai de 0 a 1.
    pub fn arc(&mut self, at: Vec3, [inner, outer]: [f32; 2], part: f32, ink: Ink, alpha: f32) {
        let n = (part.clamp(0., 1.) * 40.).ceil() as u32;
        if n == 0 || alpha < 0.01 {
            return;
        }
        let middle = self.toward.z.atan2(self.toward.x);
        let half = part.clamp(0., 1.) * TAU / 2.;
        let g = &mut self.glass;
        let base = g.pos.len() as u32;
        for i in 0..=n {
            let a = middle - half + 2. * half * i as f32 / n as f32;
            let d = Vec3::new(a.cos(), 0., a.sin());
            g.dot(at + d * inner, Vec3::Y, &ink, alpha);
            g.dot(at + d * outer, Vec3::Y, &ink, alpha);
        }
        for i in 0..n {
            let k = base + i * 2;
            g.idx.extend([k, k + 2, k + 3, k, k + 3, k + 1]);
            g.idx.extend([k, k + 3, k + 2, k, k + 1, k + 3]);
        }
    }

    /// Fita entre dois pontos, virada para a câmera.
    pub fn streak(&mut self, a: Vec3, b: Vec3, wide: f32, ink: Ink, alpha: [f32; 2]) {
        let side = (b - a).cross(self.toward).normalize_or(self.right) * wide * 0.5;
        let g = &mut self.glass;
        let base = g.pos.len() as u32;
        for (p, k) in [
            (a - side, alpha[0]),
            (a + side, alpha[0]),
            (b + side, alpha[1]),
            (b - side, alpha[1]),
        ] {
            g.dot(p, self.toward, &ink, k.max(0.002));
        }
        g.idx.extend([
            base,
            base + 1,
            base + 2,
            base,
            base + 2,
            base + 3,
            base,
            base + 2,
            base + 1,
            base,
            base + 3,
            base + 2,
        ]);
    }

    /// Polígono convexo deitado no terreno: dobra em cada degrau e desce pela face
    /// que a câmera vê. `poly` e a altura em blocos.
    pub fn drape(
        &mut self,
        poly: &[Vec2],
        top: impl Fn(i32, i32) -> Option<f32>,
        ink: Ink,
        alpha: f32,
    ) {
        let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN);
        for p in poly {
            (lo, hi) = (lo.min(*p), hi.max(*p));
        }
        let (lo, hi) = (lo.floor().as_ivec2(), hi.ceil().as_ivec2());
        let mut cut: Vec<Vec2> = Vec::with_capacity(16);
        for j in lo.y..hi.y {
            for i in lo.x..hi.x {
                let Some(y) = top(i, j) else { continue };
                cut.clear();
                cut.extend_from_slice(poly);
                let (x0, z0) = (i as f32, j as f32);
                clip(&mut cut, Vec2::X, x0);
                clip(&mut cut, Vec2::NEG_X, -(x0 + 1.));
                clip(&mut cut, Vec2::Y, z0);
                clip(&mut cut, Vec2::NEG_Y, -(z0 + 1.));
                if cut.len() < 3 {
                    continue;
                }
                let g = &mut self.glass;
                let base = g.pos.len() as u32;
                for q in &cut {
                    g.dot(Vec3::new(q.x, y + 0.045, q.y), Vec3::Y, &ink, alpha);
                }
                // A volta pode vir em qualquer sentido: desenha dos dois lados.
                for k in 1..cut.len() as u32 - 1 {
                    g.idx
                        .extend([base, base + k, base + k + 1, base, base + k + 1, base + k]);
                }
                // Faces do sul e do leste, até o degrau de baixo.
                for (a, b, edge, axis) in [(0, 1, z0 + 1., true), (1, 0, x0 + 1., false)] {
                    let Some(low) = top(i + a, j + b).filter(|l| *l < y - 0.1 && *l > y - 4.)
                    else {
                        continue;
                    };
                    let on = |q: &&Vec2| {
                        let k = if axis { q.y } else { q.x };
                        (k - edge).abs() < 0.001
                    };
                    let line: Vec<Vec2> = cut.iter().filter(on).copied().collect();
                    let (Some(p), Some(q)) = (line.first(), line.last()) else {
                        continue;
                    };
                    let out = if axis { Vec3::Z } else { Vec3::X } * 0.03;
                    let n = if axis { Vec3::Z } else { Vec3::X };
                    let c = [(p, y + 0.045), (q, y + 0.045), (q, low), (p, low)]
                        .map(|(k, h)| Vec3::new(k.x, h, k.y) + out);
                    Self::face(g, c, n, &ink, alpha);
                    Self::face(g, [c[3], c[2], c[1], c[0]], n, &ink, alpha);
                }
            }
        }
    }
}

/// Corta o polígono pelo meio-plano `n · p >= d`.
fn clip(poly: &mut Vec<Vec2>, n: Vec2, d: f32) {
    let old = std::mem::take(poly);
    for k in 0..old.len() {
        let (a, b) = (old[k], old[(k + 1) % old.len()]);
        let (da, db) = (n.dot(a) - d, n.dot(b) - d);
        if da >= 0. {
            poly.push(a);
        }
        if (da >= 0.) != (db >= 0.) {
            poly.push(a + (b - a) * (da / (da - db)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corte_guarda_a_area_de_dentro() {
        let mut p = vec![
            Vec2::new(0., 0.),
            Vec2::new(4., 0.),
            Vec2::new(4., 4.),
            Vec2::new(0., 4.),
        ];
        clip(&mut p, Vec2::X, 1.);
        clip(&mut p, Vec2::NEG_Y, -3.);
        let area: f32 = (0..p.len())
            .map(|i| p[i].perp_dot(p[(i + 1) % p.len()]) / 2.)
            .sum();
        assert!((area.abs() - 9.).abs() < 0.001, "{area}");
    }
}
