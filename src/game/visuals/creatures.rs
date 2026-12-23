//! Moradores da vila e seres vivos. A frente local é +Z e o chão é y = 0.
use super::{
    art::{Shape::*, *},
    models::face,
};
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI};

mod bosses;
mod village;

use bosses::*;
use village::*;

/// Monta o modelo pelo nome. Devolve falso se o nome não existir.
pub fn paint(p: &mut Painter, at: At, name: &str) -> bool {
    match name {
        "brasa" => brasa(p, at),
        "selenio" => selenio(p, at),
        "odete" => odete(p, at),
        "varga" => varga(p, at),
        "tico" => tico(p, at),
        "nilo" => nilo(p, at),
        "iris" => iris(p, at),
        "faisca" => faisca(p, at),
        "ignara" => ignara(p, at),
        "mare" => mare(p, at),
        "zefira" => zefira(p, at),
        _ => return false,
    }
    true
}

const SIDES: [f32; 2] = [-1., 1.];

/// Liga dois pontos com uma peça de eixo Y. Nos cones, b é a ponta.
fn span(p: &mut Painter, at: At, shape: Shape, c: u32, a: Vec3, b: Vec3, d: f32) {
    let delta = b - a;
    p.part(
        at,
        shape,
        c,
        (a + b) * 0.5,
        v(d, delta.length(), d),
        Quat::from_rotation_arc(Vec3::Y, delta.normalize()),
    );
}

fn rod(p: &mut Painter, at: At, c: u32, a: Vec3, b: Vec3, d: f32) {
    span(p, at, Tube, c, a, b, d)
}

fn spike(p: &mut Painter, at: At, c: u32, a: Vec3, b: Vec3, d: f32) {
    span(p, at, Point, c, a, b, d)
}
