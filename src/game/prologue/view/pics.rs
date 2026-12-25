//! Os desenhos pequenos da interface: o ícone de cada runa e efeito, e as fotos das
//! peças e das máquinas, tiradas dos mesmos modelos que andam no mapa.
use super::{
    Stage,
    actors::{fit, seat_of},
};
use crate::game::{
    prologue::kit::Good,
    rules::{
        parts::{Part, Plan},
        spell::{Effect, Form, Gem, Glyph, Rune, Trigger},
    },
    ui::{Icon, Ui},
    visuals::{
        art::{GLOW, Painter, Shape::*, pitch, v, yaw},
        machines,
    },
};
use bevy::{
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    prelude::*,
    render::render_resource::TextureFormat,
};

/// Um desenho dentro de uma folha, ou a imagem inteira.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pic {
    /// Folha antiga de ícones.
    Icon(Icon),
    /// Folha das runas novas, 4 × 4.
    Rune(usize),
    /// Arquivo em `ui/hud`, sem a extensão.
    File(&'static str),
    Shot(Shot),
}

/// Foto tirada pelo estúdio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shot {
    Plan(usize),
    Part(Part),
    /// Partes da Caldeira.
    Hand,
    Mouth,
}

const COLUMNS: usize = 8;
const ROWS: usize = 4;
const CELL: usize = 128;
/// Lado da casa no estúdio, em blocos.
const SPAN: f32 = 4.;
/// O estúdio fica no alto, numa camada que a câmera do jogo não vê.
const FAR: Vec3 = Vec3::new(0., 300., 0.);

impl Shot {
    fn cell(self) -> usize {
        match self {
            Self::Plan(i) => i,
            Self::Hand => 4,
            Self::Mouth => 5,
            Self::Part(p) => 6 + Part::ALL.iter().position(|q| *q == p).unwrap_or(0),
        }
    }
}

pub fn rune(r: Rune) -> Pic {
    match r {
        Rune::Gem(g) => Pic::Icon(match g {
            Gem::Fire => Icon::Fire,
            Gem::Water => Icon::Water,
            Gem::Earth => Icon::Earth,
            Gem::Air => Icon::Air,
        }),
        Rune::Form(f) => match f {
            Form::Dart => Pic::Icon(Icon::Bolt),
            Form::Wave => Pic::Icon(Icon::Area),
            Form::Breath => Pic::Rune(0),
            Form::Wall => Pic::Rune(1),
            Form::Seal => Pic::Rune(2),
            Form::Orbit => Pic::Rune(3),
            Form::Link => Pic::Rune(4),
        },
        Rune::Trigger(t) => Pic::Rune(match t {
            Trigger::Touch => 5,
            Trigger::End => 6,
            Trigger::Pulse => 7,
        }),
        Rune::Glyph(g) => match g {
            Glyph::Trail => Pic::Rune(8),
            Glyph::Guide => Pic::Rune(9),
            Glyph::Enlarge => Pic::Icon(Icon::Enlarge),
            Glyph::Split => Pic::Icon(Icon::Split),
            Glyph::Ricochet => Pic::Icon(Icon::Bounce),
            Glyph::Pierce => Pic::Icon(Icon::Pierce),
            Glyph::Swift => Pic::Icon(Icon::Swift),
            Glyph::Echo => Pic::Icon(Icon::Echo),
        },
    }
}

pub fn effect(e: Effect) -> Pic {
    match e {
        Effect::Arcane => Pic::Icon(Icon::Infuse),
        Effect::Fire => Pic::Icon(Icon::Fire),
        Effect::Water => Pic::Icon(Icon::Water),
        Effect::Earth => Pic::Icon(Icon::Earth),
        Effect::Air => Pic::Icon(Icon::Air),
        Effect::Steam => Pic::Rune(10),
        Effect::Magma => Pic::Rune(11),
        Effect::Blast => Pic::Rune(12),
        Effect::Ice => Pic::Rune(13),
        Effect::Roots => Pic::Rune(14),
        Effect::Shards => Pic::Rune(15),
    }
}

pub fn good(g: Good) -> Pic {
    match g {
        Good::Part(p) => Pic::Shot(Shot::Part(p)),
        Good::Rune(r) => rune(r),
    }
}

/// Onde as fotos ficam guardadas.
#[derive(Resource)]
pub struct Studio {
    pub sheet: Handle<Image>,
    plans: Option<[Plan; 4]>,
    models: Vec<Entity>,
    /// Quadros que a câmera ainda fotografa. A primeira vez espera os materiais.
    left: u32,
}

#[derive(Component)]
pub struct Lens;

impl Studio {
    /// Casa da folha, para uma imagem da interface.
    pub fn image(&self, assets: &AssetServer, pic: Pic) -> ImageNode {
        let cell = |k: usize, columns: usize| {
            let at = Vec2::new((k % columns) as f32, (k / columns) as f32) * CELL as f32;
            Some(Rect::from_corners(at, at + CELL as f32))
        };
        match pic {
            Pic::Icon(icon) => icon.image(assets),
            Pic::Rune(k) => ImageNode {
                rect: cell(k, 4),
                ..ImageNode::new(assets.load("ui/runas.png"))
            },
            Pic::File(name) => ImageNode::new(assets.load(format!("ui/hud/{name}.png"))),
            Pic::Shot(shot) => ImageNode {
                rect: cell(shot.cell(), COLUMNS),
                ..ImageNode::new(self.sheet.clone())
            },
        }
    }

    pub fn pic(&self, ui: &mut Ui, parent: Entity, node: Node, pic: Pic) -> Entity {
        let image = self.image(&ui.assets, pic);
        ui.cmd
            .spawn((ChildOf(parent), node, image, Pickable::IGNORE))
            .id()
    }
}

/// A mesma vista da bancada: a frente para a direita de baixo.
fn look() -> Quat {
    yaw(std::f32::consts::PI - 0.62) * pitch(-0.52)
}

pub fn build(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let (w, h) = ((COLUMNS * CELL) as u32, (ROWS * CELL) as u32);
    let sheet = images.add(Image::new_target_texture(
        w,
        h,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    commands.spawn((
        Lens,
        Camera3d::default(),
        bevy::light::cluster::ClusterConfig::Single,
        Camera {
            order: -2,
            clear_color: Color::NONE.into(),
            ..default()
        },
        Msaa::Sample4,
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        RenderTarget::Image(sheet.clone().into()),
        Transform::from_translation(FAR + look() * Vec3::Z * 40.).with_rotation(look()),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: SPAN * ROWS as f32,
            },
            ..OrthographicProjection::default_3d()
        }),
        RenderLayers::layer(1),
    ));
    commands.insert_resource(Studio {
        sheet,
        plans: None,
        models: vec![],
        left: 0,
    });
}

pub fn close(mut commands: Commands, studio: Option<Res<Studio>>, lens: Query<Entity, With<Lens>>) {
    if let Some(studio) = studio {
        for e in &studio.models {
            commands.entity(*e).despawn();
        }
    }
    for e in &lens {
        commands.entity(e).despawn();
    }
    commands.remove_resource::<Studio>();
}

/// Fotografa de novo quando algum projeto muda.
pub fn shoot(
    mut p: Painter,
    stage: Res<Stage>,
    mut studio: ResMut<Studio>,
    mut lens: Single<&mut Camera, With<Lens>>,
) {
    let g = stage.game();
    let fresh = studio.plans.is_none();
    if studio.plans.as_ref() != Some(&g.kit.plans) {
        *p.preview = true;
        for e in std::mem::take(&mut studio.models) {
            p.commands.entity(e).despawn();
        }
        let mut all = vec![Shot::Hand, Shot::Mouth];
        all.extend((0..4).map(Shot::Plan));
        all.extend(Part::ALL.map(Shot::Part));
        for shot in all {
            let e = pose(&mut p, shot, &g.kit.plans);
            studio.models.push(e);
        }
        p.flush();
        *p.preview = false;
        studio.plans = Some(g.kit.plans.clone());
        studio.left = if fresh { 150 } else { 12 };
    }
    let on = studio.left > 0;
    studio.left = studio.left.saturating_sub(1);
    if lens.is_active != on {
        lens.is_active = on;
    }
}

fn pose(p: &mut Painter, shot: Shot, plans: &[Plan; 4]) -> Entity {
    let k = shot.cell();
    let (x, y) = ((k % COLUMNS) as f32, (k / COLUMNS) as f32);
    let right = look() * Vec3::X * (x - (COLUMNS as f32 - 1.) / 2.) * SPAN;
    let up = look() * Vec3::Y * ((ROWS as f32 - 1.) / 2. - y) * SPAN;
    let root = p
        .commands
        .spawn((
            Transform::from_translation(FAR + right + up),
            Visibility::default(),
        ))
        .id();
    let turned = p.group(root, Vec3::ZERO, Quat::IDENTITY);
    match shot {
        Shot::Plan(i) => {
            let plan = &plans[i];
            if plan.0.is_empty() {
                return root;
            }
            let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
            for k in plan.keys() {
                let at = Vec3::new(k[0] as f32, k[1] as f32, k[2] as f32);
                (lo, hi) = (lo.min(at), hi.max(at));
            }
            let size = hi - lo + 1.;
            let wide = (size.x + size.z) * 0.72;
            let tall = size.y * 0.87 + (size.x + size.z) * 0.36;
            let scale = SPAN * 0.92 / wide.max(tall);
            let g = p.nest(turned, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(scale));
            let middle = (lo + hi) / 2.;
            for (k, piece) in &plan.0 {
                let at = Vec3::new(k[0] as f32, k[1] as f32, k[2] as f32) - middle;
                let cell = p.group(g, at, Quat::IDENTITY);
                fit(p, cell, *k, *piece, !plan.has([k[0], k[1] + 1, k[2]]));
            }
        }
        Shot::Part(part) => {
            // A roda é menor que a casa dela, e aparece mais de frente.
            let (size, aside) = match part {
                Part::Wheel => (2.5, 0.35),
                _ => (1.95, 0.),
            };
            let g = p.nest(turned, Vec3::ZERO, yaw(aside), Vec3::splat(size));
            let g = p.nest(g, Vec3::ZERO, seat_of(part, 0), Vec3::ONE);
            machines::part(p, g, part, true);
        }
        Shot::Hand => {
            // A mão dela: palma de ferro e três dedos grossos.
            let g = p.nest(turned, v(0., 0.35, 0.), pitch(0.5), Vec3::splat(1.95));
            p.piece(g, Box, 0x3a4468, Vec3::ZERO, v(1.25, 0.5, 1.1));
            p.piece(g, Tube, 0xffc65f, v(0., 0., 0.72), v(0.95, 0.5, 0.95));
            for x in [-0.44, 0., 0.44] {
                p.piece(g, Box, 0xd9824a, v(x, 0.02, -0.75), v(0.36, 0.5, 0.62));
                p.piece(g, Box, 0xa85c38, v(x, -0.32, -1.02), v(0.34, 0.62, 0.34));
            }
        }
        Shot::Mouth => {
            let g = p.nest(turned, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.95));
            p.piece(g, Box, 0xa85c38, Vec3::ZERO, v(1.7, 1.2, 0.5));
            p.piece(g, Box, 0x1c1a26, v(0., 0., -0.22), v(1.4, 0.86, 0.2));
            p.piece(
                g,
                Box,
                0xff8a2a | GLOW,
                v(0., -0.1, -0.24),
                v(1.1, 0.5, 0.2),
            );
            for x in [-0.45, -0.15, 0.15, 0.45] {
                for s in [-1., 1.] {
                    let at = v(x, s * 0.28, -0.36);
                    p.piece(g, Box, 0xc3d0e6, at, v(0.2, 0.36, 0.14));
                }
            }
        }
    }
    root
}
