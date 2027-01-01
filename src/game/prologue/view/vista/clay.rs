//! A massa de que o vale é feito: malha em construção e as peças simples.
use crate::game::visuals::surfaces::LAYER_SHIFT;
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use std::f32::consts::TAU;

/// Um canto: onde está, para onde olha, a cor e o lugar no desenho. O que o `w` da cor e o
/// lugar querem dizer depende da peça, e está em `vista.wesl`.
#[derive(Clone, Copy)]
pub struct Corner {
    pub at: Vec3,
    pub normal: Vec3,
    pub tint: Vec4,
    pub uv: Vec2,
}

/// Cor de um bloco, com a camada da tira pintada no `w`.
fn painted(c: Vec3, layer: u32) -> Vec4 {
    c.extend((layer >> LAYER_SHIFT) as f32)
}

#[derive(Default)]
pub struct Clay {
    pos: Vec<Vec3>,
    normal: Vec<Vec3>,
    tint: Vec<Vec4>,
    uv: Vec<Vec2>,
    idx: Vec<u32>,
}

/// De que é feita a face de uma construção.
#[derive(Clone, Copy, PartialEq)]
pub enum Stuff {
    /// Parede com janelas.
    Wall = 0,
    /// Muro de pedra, sem janela.
    Stone = 1,
    Roof = 2,
    Crystal = 3,
    Metal = 4,
}

#[derive(Clone, Copy)]
pub struct Paint(pub Vec3, pub Stuff);
impl Paint {
    fn tint(self) -> Vec4 {
        self.0.extend(self.1 as u8 as f32 / 4.)
    }
}

impl Clay {
    pub fn corner(&mut self, c: Corner) -> u32 {
        self.pos.push(c.at);
        self.normal.push(c.normal);
        self.tint.push(c.tint);
        self.uv.push(c.uv);
        self.pos.len() as u32 - 1
    }
    /// Quatro cantos já postos, em volta.
    pub fn patch(&mut self, [a, b, c, d]: [u32; 4]) {
        self.idx.extend([a, b, c, a, c, d]);
    }
    pub fn quad(&mut self, corners: [Corner; 4]) {
        let at = corners.map(|c| self.corner(c));
        self.patch(at);
    }
    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.tint)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uv)
        .with_inserted_indices(Indices::U32(self.idx))
    }

    // ---------- blocos ----------
    /// Topo de bloco, com o meio em `at`. `layer` é a camada da tira pintada, e `tile`, de
    /// quanto em quanto ela se repete.
    pub fn lid(&mut self, at: Vec3, half: Vec2, c: Vec3, layer: u32, tile: f32) {
        let corner = |x: f32, z: f32| {
            let at = at + Vec3::new(x * half.x, 0., z * half.y);
            Corner {
                at,
                normal: Vec3::Y,
                tint: painted(c, layer),
                uv: at.xz() / tile,
            }
        };
        self.quad([
            corner(-1., 1.),
            corner(1., 1.),
            corner(1., -1.),
            corner(-1., -1.),
        ]);
    }

    /// Lateral de bloco: `at` é o meio da beirada de cima, e `half`, dali até o canto
    /// direito de quem olha.
    pub fn wall(&mut self, at: Vec3, half: Vec3, drop: f32, c: Vec3, layer: u32, tile: f32) {
        let normal = half.cross(Vec3::Y).normalize_or_zero();
        let corner = |x: f32, y: f32, c: Vec3| {
            let at = at + half * x - Vec3::Y * y;
            Corner {
                at,
                normal,
                tint: painted(c, layer),
                uv: Vec2::new(at.dot(half.normalize_or_zero()), -at.y) / tile,
            }
        };
        // O pé é mais escuro: ali a luz mal chega.
        let foot = c * 0.72;
        self.quad([
            corner(-1., drop, foot),
            corner(1., drop, foot),
            corner(1., 0., c),
            corner(-1., 0., c),
        ]);
    }

    // ---------- construções ----------
    /// Face lisa. O desenho dela se mede em blocos. A que dá as costas ao olho não entra.
    pub fn face(&mut self, at: [Vec3; 4], out: Vec3, uv: [Vec2; 4], paint: Paint) {
        let out = out.normalize_or_zero();
        if out.dot(at[0].normalize()) > 0.2 {
            return;
        }
        let tint = paint.tint();
        let k = [0, 1, 2, 3].map(|k| Corner {
            at: at[k],
            normal: out,
            tint,
            uv: uv[k],
        });
        self.quad(k);
    }

    /// Caixa com o meio do pé em `at`.
    pub fn block(&mut self, at: Vec3, turn: Quat, size: Vec3, paint: Paint) {
        let Vec3 { x, y, z } = size / 2.;
        for (way, half, deep) in [
            (Vec3::Z, x, z),
            (Vec3::NEG_Z, x, z),
            (Vec3::X, z, x),
            (Vec3::NEG_X, z, x),
        ] {
            let side = Vec3::Y.cross(way);
            let v = |s: f32, h: f32| at + turn * (way * deep + side * s * half + Vec3::Y * h);
            let w = |s: f32, h: f32| Vec2::new(s * half, h);
            let h = y * 2.;
            self.face(
                [v(-1., 0.), v(1., 0.), v(1., h), v(-1., h)],
                turn * way,
                [w(-1., 0.), w(1., 0.), w(1., h), w(-1., h)],
                paint,
            );
        }
        let v = |a: f32, b: f32| at + turn * Vec3::new(a * x, y * 2., b * z);
        let top = Paint(
            paint.0,
            if paint.1 == Stuff::Wall {
                Stuff::Stone
            } else {
                paint.1
            },
        );
        self.face(
            [v(-1., 1.), v(1., 1.), v(1., -1.), v(-1., -1.)],
            turn * Vec3::Y,
            [Vec2::new(0., 9.); 4],
            top,
        );
    }

    /// Casa de duas águas: a cumeeira corre no `x` dela, e o beiral passa da parede.
    pub fn house(
        &mut self,
        at: Vec3,
        turn: Quat,
        size: Vec3,
        ridge: f32,
        wall: Paint,
        roof: Paint,
    ) {
        self.block(at, turn, size, wall);
        let (x, y, z) = (size.x / 2., size.y, size.z / 2.);
        let v = |a: f32, b: f32, c: f32| at + turn * Vec3::new(a, b, c);
        let slope = Vec2::new(z, ridge).length();
        let (eave, lip) = (0.8, 0.7);
        let low = y - ridge * eave / z;
        for s in [-1., 1.] {
            let (a, b) = (x + lip, (z + eave) * s);
            self.face(
                [
                    v(-a, low, b),
                    v(a, low, b),
                    v(a, y + ridge, 0.),
                    v(-a, y + ridge, 0.),
                ],
                turn * Vec3::new(0., z, ridge * s),
                [
                    Vec2::new(-a, 0.),
                    Vec2::new(a, 0.),
                    Vec2::new(a, slope),
                    Vec2::new(-a, slope),
                ],
                roof,
            );
            // O oitão, com a ponta repetida.
            let tip = v(x * s, y + ridge, 0.);
            let foot = Vec2::new(0., y);
            self.face(
                [v(x * s, y, z), v(x * s, y, -z), tip, tip],
                turn * Vec3::X * s,
                [foot; 4],
                Paint(wall.0, Stuff::Stone),
            );
        }
    }

    /// Peça de torno: o perfil é raio e altura, de baixo para cima. Com poucos lados ela
    /// tem quina, com muitos é redonda.
    pub fn lathe(
        &mut self,
        at: Vec3,
        lean: Quat,
        sides: usize,
        profile: &[(f32, f32)],
        paint: Paint,
    ) {
        let round = sides > 8;
        for part in profile.windows(2) {
            let ((r0, y0), (r1, y1)) = (part[0], part[1]);
            let slope = Vec2::new(y1 - y0, r0 - r1).normalize_or_zero();
            for k in 0..sides {
                let turn = |k: f32| k / sides as f32 * TAU;
                let out = |a: f32| lean * Vec3::new(a.sin() * slope.x, slope.y, a.cos() * slope.x);
                let (a, b) = (turn(k as f32 - 0.5), turn(k as f32 + 0.5));
                let middle = out(turn(k as f32));
                if middle.dot(at.normalize()) > 0.3 {
                    continue;
                }
                let wide = r0.max(r1) * (b - a);
                let point = |r: f32, y: f32, a: f32, side: f32| Corner {
                    at: at + lean * Vec3::new(a.sin() * r, y, a.cos() * r),
                    normal: if round { out(a) } else { middle },
                    tint: paint.tint(),
                    uv: Vec2::new(side * wide, y),
                };
                self.quad([
                    point(r0, y0, a, -0.5),
                    point(r0, y0, b, 0.5),
                    point(r1, y1, b, 0.5),
                    point(r1, y1, a, -0.5),
                ]);
            }
        }
    }
}
