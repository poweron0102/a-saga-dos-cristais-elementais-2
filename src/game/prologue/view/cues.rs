//! O que aconteceu nas regras vira partícula, luz e som. O que dura (fogo, magia no
//! ar, marca vermelha no chão) é desenhado de novo a cada quadro.
use super::{
    Body, Pose, Stage,
    actors::SIDE,
    canvas::{Canvas, Ink},
    fx::{Bit, Look, Swarm, glow_of, hues},
    ground, relics,
    wand::{self, Wand},
};
use crate::game::{
    prologue::{
        game::Game,
        rooms::{self, Build, Prop, Theme},
        sculpt::MARGIN,
    },
    rules::{
        BLOCK, Cue, Kind, Mark, Notice, RUDEUS, Shape, facing,
        hammer::SLAM,
        land::{Crossing, SCALE, Tile},
        parts::Part,
        spell::Effect,
        turn,
    },
    settings::Settings,
    sound::Speaker,
    visuals::art::{color, v, yaw},
};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// Pedra que a Caldeira arremessa, no meio do voo.
struct Flight {
    from: Vec3,
    to: Vec3,
    t: f32,
    lasts: f32,
    /// Brasa, e não pedra.
    hot: bool,
}

#[derive(Resource, Default)]
pub struct Air {
    flights: Vec<Flight>,
    /// Números de dano que sobem: lugar, valor, idade e se foi golpe forte.
    pub numbers: Vec<(Vec3, f32, f32, bool)>,
    /// Coisa que some deixa a cor certa dos cacos.
    pub hurt: [f32; 2],
}

fn metal(part: Part) -> u32 {
    match part {
        Part::Block | Part::Wheel => 0xa8744c,
        Part::Furnace => 0xd9824a,
        Part::Barrel => 0xe2503c,
        _ => 0xc3d0e6,
    }
}

/// Consome tudo o que aconteceu desde o último quadro.
pub fn hear(
    stage: Res<Stage>,
    settings: Res<Settings>,
    mut swarm: ResMut<Swarm>,
    mut air: ResMut<Air>,
    mut wand: ResMut<Wand>,
    mut speaker: Speaker,
    mut room: Local<u32>,
) {
    let mut g = stage.game();
    swarm.amount = settings.particles as f32 / 100. * 1.25;
    if *room != g.serial {
        *room = g.serial;
        air.flights.clear();
        air.numbers.clear();
    }
    for (name, volume) in std::mem::take(&mut g.sounds) {
        speaker.play(name, volume);
    }
    for cue in std::mem::take(&mut g.cues) {
        if let Cue::Conjure(p, e) = cue {
            wand.spark(p, e);
        }
        one(&g, &mut swarm, &mut air, &mut speaker, cue);
    }
}

fn voice(e: Effect) -> (&'static str, f32) {
    match e {
        Effect::Fire | Effect::Magma => ("foco", 0.35),
        Effect::Blast => ("explosao", 0.45),
        Effect::Water => ("vapor", 0.25),
        Effect::Ice => ("gelo", 0.4),
        Effect::Steam => ("vapor", 0.35),
        Effect::Air => ("vento", 0.4),
        Effect::Earth | Effect::Shards => ("impacto", 0.35),
        _ => ("runa", 0.35),
    }
}

/// O martelo acertou. Os dois primeiros são secos; o terceiro racha o chão.
fn blow(s: &mut Swarm, sound: &mut Speaker, p: Vec3, n: usize, caught: bool) {
    if n < SLAM {
        let k = n as f32;
        s.sparks(p, 7. + 4. * k, 0xffe9b0);
        s.ripple(p, 0.8 + 0.5 * k, 0.16, 0.35, Ink::lit(0xfff2c8, 1.4), 0.6);
        sound.play(if n == 0 { "metal" } else { "impacto" }, 0.32);
        return;
    }
    let floor = p - Vec3::Y * (0.6 * SCALE - 0.08);
    s.ripple(floor, 2.7, 0.34, 0.55, Ink::lit(0xffd890, 1.3), 0.7);
    s.ripple(floor, 1.6, 0.22, 0.3, Ink::lit(0xffffff, 1.4), 0.6);
    s.dust(floor, 9., 0.9, 0xc9b28a);
    s.chips(floor + Vec3::Y * 0.1, 7., 0xa98a68, 4., floor.y);
    if caught {
        s.sparks(p, 14., 0xffd36a);
    }
    sound.play_at("impacto", 0.6, 0.72);
}

fn one(g: &Game, s: &mut Swarm, air: &mut Air, sound: &mut Speaker, cue: Cue) {
    let up = Vec3::Y * 0.1;
    let water = Ink::lit(0xbfe9ff, 0.8);
    match cue {
        // ---------- magia ----------
        // O clarão sai da ponta do cajado, em `wand`.
        Cue::Conjure(_, e) => {
            sound.play("runa", 0.22);
            let (name, volume) = voice(e);
            sound.play(name, volume);
        }
        Cue::Burst(p, e) => {
            s.burst(p * SCALE, e, 1.);
            let (name, volume) = voice(e);
            sound.play(name, volume);
        }
        Cue::Infuse(i, e) => {
            let p = g.world.heroes[i].pos() * SCALE + Vec3::Y;
            s.burst(p, e, 1.2);
            sound.play("runa", 0.4);
        }
        Cue::Ignite(p) => {
            s.burst(p * SCALE + Vec3::Y * 0.5, Effect::Fire, 0.8);
            sound.play("foco", 0.3);
        }
        Cue::Douse(p) => {
            s.steam(p * SCALE + Vec3::Y * 0.5, 5., 0.7);
            sound.play("vapor", 0.25);
        }
        Cue::Melt(p) => {
            s.splash(p * SCALE, 0.5);
            s.steam(p * SCALE, 2., 0.5);
        }
        Cue::Bridge(p, e) => {
            let p = p * SCALE;
            s.burst(p + Vec3::Y * 0.3, e, 0.5);
            sound.play(if e == Effect::Ice { "gelo" } else { "impacto" }, 0.3);
        }
        Cue::Creak(p) => {
            s.chips(p * SCALE + up, 4., 0xd4f6ff, 2., f32::MIN);
            sound.play("gelo", 0.2);
        }
        Cue::Collapse(p) => {
            s.chips(p * SCALE + up, 9., 0xbfe9ff, 3.5, f32::MIN);
            s.splash(p * SCALE - Vec3::Y * 0.6, 0.9);
            sound.play("queda", 0.3);
        }
        Cue::Crumble(p) => {
            let p = p * SCALE;
            s.chips(p + Vec3::Y, 14., 0xa98a68, 4.5, p.y);
            s.dust(p, 6., 1., 0xb99a78);
            sound.play("impacto", 0.45);
        }
        Cue::Heave(p) => {
            let p = p * SCALE;
            s.chips(p + up, 5., 0x7a5232, 3.2, p.y);
            s.dust(p, 2.5, 0.8, 0xa07850);
            sound.play("impacto", 0.16);
        }
        Cue::Cut(p) => {
            let p = p * SCALE;
            s.burst(p + Vec3::Y * 0.6, Effect::Roots, 0.8);
            sound.play("impacto", 0.2);
        }
        // ---------- terreno ----------
        Cue::Plate(p) => {
            s.ripple(p * SCALE + up, 2.2, 0.6, 0.3, Ink::lit(0xffd36a, 1.2), 0.7);
            s.dust(p * SCALE, 6., 0.9, 0xc9b28a);
            sound.play("portao", 0.6);
        }
        Cue::Gate(p) => {
            s.dust(p * SCALE, 10., 1.6, 0xb9a48a);
            sound.play("portao", 0.6);
        }
        Cue::Mill(p) => {
            let p = p * SCALE;
            s.burst(p + Vec3::Y * 3., Effect::Air, 1.6);
            s.dust(p, 6., 1.2, 0xe6ecf4);
            sound.play("vento", 0.5);
            sound.play("metal", 0.4);
        }
        Cue::Splash(p) => {
            let q = ground::surface(&g.world.land, p.xz()).unwrap_or(p.y * SCALE);
            s.splash(Vec3::new(p.x * SCALE, q, p.z * SCALE), 1.5);
            sound.play("vapor", 0.4);
        }
        Cue::Abyss(p) => {
            s.dust(p * SCALE, 5., 0.8, 0x9a8a9a);
            sound.play("queda", 0.4);
        }
        Cue::Back(p) => {
            s.ripple(p * SCALE + up, 1.3, 0.4, 0.4, Ink::lit(0xffffff, 1.), 0.5);
        }
        // Na cidade os autômatos saem do chão, e não de anéis.
        Cue::Portal(p) if g.map() == rooms::Map::City => {
            s.dust(p * SCALE + up, 5., 0.9, 0xb9a48a);
            sound.play("impacto", 0.16);
        }
        Cue::Portal(p) => {
            let p = p * SCALE;
            for k in 0..3 {
                let far = 0.7 + k as f32 * 0.35;
                s.ripple(
                    p + Vec3::Y * (0.08 + k as f32 * 0.5),
                    far,
                    0.5,
                    0.25,
                    Ink::lit(0xff7a4a, 1.5),
                    0.6,
                );
            }
            s.sparks(p + Vec3::Y * 0.7, 8., 0xff8a4a);
            // Uma onda abre muitos anéis de uma vez, e a marca só aparece em alguns.
            if s.rng.next() < 0.3 {
                sigil(s, p + Vec3::Y * 0.1);
            }
            sound.play("portal", 0.22);
        }
        // ---------- pancadas ----------
        Cue::Spark(p) => {
            s.sparks(p * SCALE, 9., 0xffd36a);
            sound.play("metal", 0.35);
        }
        Cue::Clink(p) => {
            s.sparks(p * SCALE, 5., 0xdfe9ff);
            sound.play("metal", 0.22);
        }
        Cue::Thump(p, force) => {
            let p = p * SCALE;
            s.sparks(p, 6. + force * 0.5, 0xffe9b0);
            s.ripple(
                p,
                0.9 + force * 0.05,
                0.2,
                0.5,
                Ink::lit(0xfff2c8, 1.4),
                0.6,
            );
            sound.play("impacto", 0.35);
        }
        Cue::Crash(p, force) => {
            let p = p * SCALE;
            s.sparks(p, 5. + force, 0xffc050);
            s.dust(p, 2. + force * 0.4, 0.9, 0xb9a48a);
            sound.play("impacto", (0.2 + force * 0.02).min(0.6));
        }
        Cue::Shatter(p) => {
            s.burst(p * SCALE, Effect::Ice, 2.2);
            s.chips(p * SCALE, 12., 0xc8f0ff, 5., f32::MIN);
            sound.play("gelo", 0.55);
        }
        Cue::Freeze(p) => {
            s.burst(p * SCALE, Effect::Ice, 1.2);
            sound.play("gelo", 0.4);
        }
        Cue::Flare(a, b) => {
            s.slash(a * SCALE, b * SCALE, 0.5, 0.25, Ink::lit(0xffc27a, 2.));
        }
        Cue::Boom { at, r, effect } => {
            s.boom(at * SCALE, r * 1.1, effect);
            sound.play("explosao", (0.3 + r * 0.12).min(0.8));
        }
        Cue::Impale(p) => {
            s.sparks(p * SCALE + Vec3::Y * 0.6, 12., 0xffb060);
            s.chips(p * SCALE + Vec3::Y * 0.6, 8., 0x7386a6, 4., p.y * SCALE);
            sound.play("metal", 0.5);
        }
        Cue::Stomp(p, r) => {
            let p = p * SCALE;
            s.dust(p, 7. * r, r * 1.1, 0xc2a98c);
            s.chips(p + up, 6. * r, 0x8a7a72, 4.5, p.y);
            for k in 0..2 {
                let far = r * SCALE * (1. + k as f32 * 0.35);
                s.ripple(
                    p + Vec3::Y * 0.09,
                    far,
                    0.35 + k as f32 * 0.12,
                    0.6,
                    Ink::lit(0xffe2b8, 0.8),
                    0.6,
                );
            }
            sound.play("impacto", (0.4 + r * 0.2).min(0.9));
        }
        Cue::Toss(p) => {
            s.dust(p * SCALE, 2., 0.5, 0xc9b9a0);
            sound.play("esquiva", 0.3);
        }
        Cue::Hurt {
            at,
            damage,
            boss,
            dead,
            ..
        } => {
            let p = at * SCALE;
            if !boss {
                s.sparks(p - Vec3::Y * 0.5, 4., 0xffc87a);
            }
            if damage >= 1. && air.numbers.len() < 24 {
                air.numbers
                    .push((p + Vec3::Y * 0.3, damage, 0., dead || damage >= 30.));
            }
            sound.play("dano", 0.18);
        }
        Cue::Died { kind, at, .. } => {
            let p = at * SCALE + Vec3::Y * 0.6;
            let (n, c) = match kind {
                Kind::Rat => (7., 0xb98a5a),
                Kind::Thrower => (14., 0x8a93a8),
                _ => (14., 0xe8dccb),
            };
            s.chips(p, n, c, 4.5, at.y * SCALE);
            s.chips(p, n * 0.4, 0x3a4468, 3.5, at.y * SCALE);
            s.sparks(p, 8., 0xffb04a);
            s.smoke(p, 2., 0.6);
            sound.play("metal", 0.4);
        }
        Cue::Woke(p) => {
            s.ripple(
                p * SCALE + Vec3::Y * 2.2,
                0.6,
                0.35,
                0.3,
                Ink::lit(0xff5a3a, 1.8),
                0.8,
            );
            sound.play("aviso", 0.25);
        }
        // ---------- dupla ----------
        Cue::HeroHurt(i, p, _) => {
            air.hurt[i] = 1.;
            s.sparks(p * SCALE + Vec3::Y, 5., 0xff7a6a);
            sound.play("dano", 0.45);
        }
        Cue::HeroDown(_, p) => {
            s.dust(p * SCALE, 6., 0.8, 0xc9b9a0);
            sound.play("queda", 0.55);
        }
        Cue::HeroUp(_, p) => {
            s.ripple(p * SCALE + up, 1.4, 0.5, 0.4, Ink::lit(0x9affc0, 1.), 0.6);
            sound.play("cura", 0.4);
        }
        Cue::Heal(_, p) => {
            let p = p * SCALE;
            for _ in 0..s.count(14.) {
                let off = Vec3::new(s.rng.swing(), 0., s.rng.swing()) * 0.7;
                let life = 0.7 + s.rng.next() * 0.5;
                s.add(
                    Bit::new(
                        Look::Gem,
                        p + off + up,
                        Vec3::Y * 2.2,
                        0.13,
                        life,
                        Ink::lit(0xd8ffe0, 2.),
                    )
                    .fades(Ink::lit(0x5bff9e, 1.))
                    .slows(0.6),
                );
            }
            s.ripple(p + up, 1.5, 0.6, 0.4, Ink::lit(0x5bff9e, 1.), 0.6);
            sound.play("cura", 0.5);
        }
        Cue::Dodge(p) => {
            s.dust(p * SCALE, 4., 0.6, 0xd6c9b0);
            sound.play("esquiva", 0.35);
        }
        Cue::Whoosh(p) => {
            let _ = p;
            sound.play("esquiva", 0.22);
        }
        Cue::Blow(p, n, caught) => blow(s, sound, p * SCALE, n, caught),
        Cue::Parry(p, dir) => {
            let d = v(dir.x, 0., dir.y);
            let side = v(-d.z, 0., d.x);
            let p = p * SCALE + d * 0.75;
            let ink = Ink::lit(0x9fecff, 1.9);
            // Um arco de luz na frente do escudo.
            let arc = |k: f32| p + side * k + d * (0.3 - k * k * 0.35);
            for k in -4..4 {
                let k = k as f32 * 0.25;
                s.streak([arc(k), arc(k + 0.25)], 0.2, 0.22, ink, [0.8; 2]);
            }
            s.sparks(p, 16., 0xffe9a0);
            s.sparks(p, 8., 0x9fecff);
            s.ripple(p - Vec3::Y * 0.5, 2., 0.28, 0.4, ink, 0.7);
            s.blaze(p, 0x9fecff, 1.4, 0.16);
            sound.play("metal", 0.6);
            sound.play("impacto", 0.4);
        }
        Cue::Picked(_, p) => {
            let p = p * SCALE;
            s.ripple(p, 1.2, 0.45, 0.35, Ink::lit(0xffd36a, 1.6), 0.8);
            s.sparks(p, 10., 0xffe08a);
        }
        // ---------- máquinas ----------
        Cue::Summon(id) => {
            if let Some(m) = g.world.machine(id) {
                let p = m.pos() * SCALE;
                s.ripple(
                    p + up,
                    m.radius * SCALE * 1.4,
                    0.5,
                    0.4,
                    Ink::lit(0x54e6ff, 1.4),
                    0.8,
                );
                s.sparks(p + Vec3::Y, 14., 0x9af2ff);
            }
            sound.play("runa", 0.4);
        }
        Cue::Landed(p, force) => {
            let p = p * SCALE;
            s.dust(p, 8., 1.2, 0xc2a98c);
            s.ripple(
                p + Vec3::Y * 0.08,
                2.2,
                0.35,
                0.5,
                Ink::lit(0xffe2b8, 0.8),
                0.5,
            );
            sound.play("impacto", (0.35 + force * 0.02).min(0.8));
        }
        Cue::Recall { blocks, swap, .. } => {
            let hand = g.world.heroes[RUDEUS].pos() * SCALE + Vec3::Y;
            for (part, at) in blocks {
                let at = at * SCALE;
                s.sparks(at, 3., 0x9af2ff);
                let life = 0.4 + s.rng.next() * 0.2;
                s.add(
                    Bit::new(
                        Look::Chip,
                        at,
                        (hand - at) / life,
                        0.42,
                        life,
                        Ink::flat(metal(part)),
                    )
                    .fades(Ink::lit(0x54e6ff, 1.5))
                    .spins(9.),
                );
            }
            if !swap {
                sound.play("metal", 0.35);
            }
        }
        Cue::MachineLost { .. } => sound.play("queda", 0.5),
        Cue::Mounted(i) => {
            let p = g.world.heroes[i].pos() * SCALE;
            s.ripple(
                p + Vec3::Y * 0.3,
                0.9,
                0.3,
                0.3,
                Ink::lit(0xffd36a, 1.),
                0.6,
            );
        }
        Cue::Slipped(p, e) => {
            // Gotas da cor da magia correm pela lataria até o chão.
            let p = p * SCALE;
            for k in 0..14 {
                let side = Vec2::from_angle(k as f32 * 0.449) * 1.1;
                let from = p + Vec3::new(side.x, s.rng.swing() * 0.3, side.y);
                let way = Vec3::new(side.x, 0.2, side.y) * 0.7;
                s.add(
                    Bit::new(Look::Glow, from, way, 0.22, 0.8, Ink::lit(glow_of(e), 1.3))
                        .falls(9., p.y - 1.2)
                        .grows(0.6),
                );
            }
            s.smoke(p, 2., 0.3);
            sound.play("vapor", 0.25);
        }
        Cue::Dented(p, wear) => {
            s.chips(p * SCALE, 3. + f32::from(wear) * 2., 0x8a93a8, 3., f32::MIN);
            s.sparks(p * SCALE, 6., 0xffb04a);
            sound.play("metal", 0.35);
        }
        Cue::Dropped(p) => {
            s.smoke(p * SCALE, 2., 0.6);
            sound.play("metal", 0.5);
        }
        Cue::Scrap { part, at, vel, .. } => {
            let p = at * SCALE;
            let way = vel * SCALE + Vec3::new(s.rng.swing(), 3.2, s.rng.swing()) * 1.6;
            s.add(
                Bit::new(Look::Chip, p, way, 0.55, 1.5, Ink::flat(metal(part)))
                    .falls(20., p.y - 0.8)
                    .grows(0.7)
                    .spins(9.),
            );
            s.chips(p, 4., metal(part), 3.5, p.y - 0.8);
        }
        Cue::Panic(_) => sound.play("aviso", 0.6),
        Cue::Saved(id) => {
            if let Some(m) = g.world.machine(id) {
                s.steam(m.pos() * SCALE + Vec3::Y, 12., 1.1);
            }
            sound.play("vapor", 0.5);
        }
        Cue::Mended(p) => {
            s.sparks(p * SCALE, 7., 0x9affc0);
            sound.play("metal", 0.35);
        }
        Cue::Rebuilt(p) => {
            s.sparks(p * SCALE, 9., 0x9af2ff);
            s.ripple(p * SCALE, 0.8, 0.3, 0.3, Ink::lit(0x54e6ff, 1.4), 0.7);
            sound.play("confirmar", 0.35);
        }
        Cue::Revived(id) => {
            if let Some(m) = g.world.machine(id) {
                let p = m.pos() * SCALE;
                s.ripple(p + up, 3., 0.7, 0.5, Ink::lit(0xffd36a, 1.4), 0.8);
                s.sparks(p + Vec3::Y, 24., 0xffd36a);
                s.smoke(p + Vec3::Y, 6., 0.9);
            }
            sound.play("vitoria", 0.3);
        }
        Cue::Slice(p, dir) => {
            let p = p * SCALE;
            let side = Vec3::new(dir.x, 0.25, dir.y);
            s.slash(
                p - side * 0.7,
                p + side * 0.7,
                0.3,
                0.14,
                Ink::lit(0xffffff, 1.8),
            );
            s.sparks(p, 5., 0xffc87a);
        }
        Cue::Filled(id, e) => {
            if let Some(m) = g.world.machine(id) {
                s.burst(m.pos() * SCALE + Vec3::Y * 1.4, e, 1.);
            }
            sound.play("prisma", 0.4);
        }
        Cue::Spent(p, e) => {
            let p = p * SCALE;
            s.burst(p, e, 0.8);
            s.ripple(p, 1.3, 0.4, 0.4, Ink::lit(0xffd36a, 1.3), 0.7);
            s.smoke(p + Vec3::Y * 0.3, 3., 0.35);
            sound.play("prisma", 0.35);
        }
        Cue::Emptied(p) => s.smoke(p * SCALE, 2., 0.4),
        // ---------- Caldeira ----------
        Cue::Grabbed(p, e) => {
            let y = ground::surface(&g.world.land, p.xz()).unwrap_or(p.y * SCALE);
            let p = Vec3::new(p.x * SCALE, y, p.z * SCALE);
            s.burst(p + Vec3::Y * 0.4, e, 3.);
            s.splash(p, 1.6);
            s.ripple(p + up, 3., 0.7, 0.6, Ink::lit(glow_of(e), 1.6), 0.8);
            sound.play(if e == Effect::Ice { "gelo" } else { "impacto" }, 0.7);
            sound.play("rugido", 0.35);
        }
        Cue::Choked(p) => {
            s.boom(p * SCALE, 1.5, Some(Effect::Steam));
            s.smoke(p * SCALE, 10., 1.);
            sound.play("explosao", 0.5);
            sound.play("rugido", 0.4);
        }
        Cue::PartLost(_, p) => {
            let p = p * SCALE;
            s.boom(p, 2., None);
            s.chips(p, 26., 0xe8dccb, 7., p.y - 1.6);
            s.chips(p, 14., 0x4c5f86, 6., p.y - 1.6);
            sound.play("explosao", 0.8);
            sound.play("rugido", 0.5);
        }
        Cue::BossPanic(p) => {
            s.boom(p * SCALE + Vec3::Y * 2., 1.6, Some(Effect::Fire));
            sound.play("rugido", 0.8);
            sound.play("aviso", 0.6);
        }
        Cue::BossDown(p) => {
            let p = p * SCALE + Vec3::Y * 1.8;
            s.boom(p, 4.6, None);
            for (n, c) in [(40., 0xe8dccb), (26., 0x4c5f86), (20., 0xffc65f)] {
                s.chips(p, n, c, 11., p.y - 1.8);
            }
            s.steam(p, 24., 2.2);
            sound.play("explosao", 1.);
        }
        Cue::Warn(p, wet) => {
            // Um brilho que fecha no lugar de onde vem o golpe.
            let p = p * SCALE;
            let c = if wet { 0xbfe8ff } else { 0xffb04a };
            s.sparks(p, 9., c);
            s.blaze(p, c, 2.4, 0.28);
            s.ripple(p, 1.9, 0.34, 0.5, Ink::lit(c, 1.6), 0.8);
            sound.play(if wet { "vapor" } else { "metal" }, 0.5);
            sound.play("aviso", 0.4);
        }
        Cue::Swatted(p) => {
            air.flights.retain(|f| f.hot);
            let p = p * SCALE;
            s.boom(p, 1.1, Some(Effect::Earth));
            s.chips(p, 18., 0x8a6a5c, 7., p.y - 3.);
            sound.play("impacto", 0.6);
        }
        Cue::MouthOpen(p) => {
            s.ripple(p * SCALE, 1.2, 0.3, 0.4, Ink::lit(0xff8a34, 1.4), 0.7);
            sound.play("aviso", 0.35);
            sound.play("portao", 0.25);
        }
        Cue::Gulp(p) => {
            let y = ground::surface(&g.world.land, p.xz()).unwrap_or(p.y * SCALE);
            let p = Vec3::new(p.x * SCALE, y + 0.03, p.z * SCALE);
            s.ripple(p, 2.6, 0.9, 0.2, water, 0.6);
            s.splash(p, 0.5);
            sound.play("vapor", 0.16);
        }
        Cue::Drank(p) => {
            s.steam(p * SCALE + Vec3::Y * 4.4, 12., 1.);
            s.ripple(p * SCALE + Vec3::Y * 2., 2.4, 0.5, 0.5, water, 0.7);
            sound.play("rugido", 0.55);
        }
        Cue::Dust(p, force) => {
            s.dust(p * SCALE, 4. + force * 6., 0.8 + force * 0.5, 0xb9a48a);
            sound.play("impacto", 0.2 + force * 0.2);
        }
        Cue::Hurl {
            from,
            to,
            lasts,
            hot,
        } => {
            air.flights.push(Flight {
                from: from * SCALE,
                to: to * SCALE,
                t: 0.,
                lasts,
                hot,
            });
            sound.play(if hot { "foco" } else { "rugido" }, 0.3);
        }
        // Quem conta é o quadro.
        Cue::Feat(_) => {}
    }
}

/// O ar de cada lugar: riscos de vento no alto da montanha, poeira na pedreira.
fn breeze(s: &mut Swarm, g: &Game, eye: Vec3, dt: f32) {
    let (from, to, k) = rooms::Map::of(g.room).climate(eye.z - MARGIN as f32);
    let share = |t: Theme| {
        let mut much = 0.;
        if from == t {
            much += 1. - k;
        }
        if to == t {
            much += k;
        }
        much
    };
    let spot = |s: &mut Swarm| eye + v(s.rng.swing() * 17., s.rng.next() * 6., s.rng.swing() * 13.);
    let high = share(Theme::Gale) + share(Theme::Night) * 0.4;
    for _ in 0..s.count(30. * dt * high) {
        let at = spot(s) - Vec3::X * 7.;
        let vel = v(13. + s.rng.next() * 7., s.rng.swing() * 0.5, 2.5);
        let ink = Ink::lit(0xffffff, 0.9);
        s.add(Bit::new(Look::Dash, at, vel, 0.07, 0.8, ink).clear(0.5));
    }
    for _ in 0..s.count(7. * dt * share(Theme::Earth)) {
        let at = spot(s);
        let vel = v(0.7, 0.12 + s.rng.next() * 0.2, 0.2);
        let ink = Ink::lit(0xffe2a8, 0.7);
        s.add(Bit::new(Look::Glow, at, vel, 0.09, 3.2, ink).clear(0.4));
    }
}

/// O que dura: fogo, brasa, magia no ar, máquina em pane.
pub fn linger(
    time: Res<Time>,
    stage: Res<Stage>,
    wand: Res<Wand>,
    mut swarm: ResMut<Swarm>,
    mut air: ResMut<Air>,
) {
    let g = stage.game();
    let dt = time.delta_secs();
    let s = &mut *swarm;
    let w = &g.world;
    let focus = w.heroes[g.who].at;
    breeze(s, &g, stage.eye, dt);
    for prop in &g.props {
        let Prop::Vent(x, z, h) = *prop else {
            continue;
        };
        // Da conta do mapa para a da tela.
        let q = Vec2::new(x, z) + MARGIN as f32;
        if q.distance_squared(stage.eye.xz()) > 900. {
            continue;
        }
        let Some(i) = w.land.index(q.x as i32, q.y as i32) else {
            continue;
        };
        let (at, way) = relics::spout(v(q.x, g.scape[i].top, q.y), h);
        let puff = 0.6 + 0.4 * (time.elapsed_secs() * 1.7 + x).sin();
        jet(s, at, way, 16. * puff * dt);
    }
    for prop in &g.props {
        // Na cidade só sai fumaça da chaminé da taverna.
        if let Prop::Town(x, z, Build::Tavern) = *prop {
            let at = v(x + 4.6, 11.6, z - 1.4) + v(MARGIN as f32, 0., MARGIN as f32);
            if s.count(dt * 3.) > 0 && at.xz().distance_squared(stage.eye.xz()) < 1600. {
                let way = v(0.5 + s.rng.swing() * 0.3, 1.5, -0.2);
                s.add(
                    Bit::new(Look::Puff, at, way, 0.7, 3.4, Ink::flat(0x8f8a8c))
                        .slows(0.25)
                        .fades(Ink::flat(0x6a6a74))
                        .grows(3.)
                        .clear(0.34),
                );
            }
        }
    }
    for &i in w.land.live() {
        let c = &w.land.cells[i];
        let hot = c.puddle.is_some_and(|p| p.0 == Effect::Magma);
        if c.fire <= 0. && !hot {
            continue;
        }
        let q = w.land.spot(i);
        if q.distance_squared(focus) > 400. {
            continue;
        }
        let at = v(q.x, c.top, q.y) * SCALE;
        let rate = if hot { 5. } else { 13. };
        for _ in 0..s.count(rate * dt) {
            flame(s, at + Vec3::Y * 0.3, 0.42);
        }
        if s.count(dt * 1.6) > 0 {
            s.smoke(at + Vec3::Y * 1.2, 1., 0.6);
        }
        if s.count(dt * 9.) > 0 {
            s.blaze(at + Vec3::Y * 0.7, 0xff8a34, 1.5, 0.16);
        }
    }
    for f in w.around_us().filter(|f| !f.dead) {
        let at = f.pos() * SCALE;
        if f.burn > 0. {
            for _ in 0..s.count(16. * dt) {
                flame(s, at + Vec3::Y * f.tall * 0.8, f.r * 1.4);
            }
        }
        if f.wet > 0. && s.count(dt * 4.) > 0 {
            let [core, _, end] = hues(Effect::Water);
            let p = at + Vec3::Y * f.tall;
            s.add(
                Bit::new(Look::Dash, p, Vec3::NEG_Y, 0.06, 0.5, core)
                    .falls(12., at.y)
                    .fades(end),
            );
        }
        if f.stunned > 0. && f.limb.is_none() && s.count(dt * 5.) > 0 {
            s.sparks(at + Vec3::Y * f.tall * 1.6, 2., 0xffe08a);
        }
        if f.fuse && s.count(dt * 26.) > 0 {
            s.sparks(at + Vec3::Y * f.tall * 1.6, 1., 0xffb040);
        }
        if f.asleep && f.kind != Kind::Barrel && s.count(dt * 0.7) > 0 {
            s.steam(at + Vec3::Y * f.tall * 1.5, 1., 0.25);
        }
    }
    for m in &w.machines {
        let live = !matches!(m.phase, crate::game::rules::Phase::Dormant);
        for b in &m.blocks {
            let at = v(b.at.x, b.h, b.at.y) * SCALE;
            if b.part == Part::Furnace && live && s.count(dt * 3.) > 0 {
                s.smoke(at + Vec3::Y * 1., 1., 0.32);
            }
            if b.wear == 2 && s.count(dt * 6.) > 0 {
                s.smoke(at, 1., 0.4);
                if s.rng.next() < 0.3 {
                    s.sparks(at, 3., 0xffc050);
                }
            }
            if b.cutting && s.count(dt * 34.) > 0 {
                let front = v(b.dir.x, 0., b.dir.y) * 0.8;
                s.sparks(at + front, 2., 0xffc87a);
            }
        }
        let at = m.pos() * SCALE;
        if m.panic > 0. {
            for _ in 0..s.count(30. * dt) {
                flame(s, at + Vec3::Y * 0.9, 0.7);
            }
            s.blaze(at + Vec3::Y, 0xff6a2a, 1.8, 0.05);
        }
        if m.turbo > 0. || m.rush > 0. {
            let front = facing(m.angle);
            let back = at - v(front.x, -0.4, front.y) * m.radius * SCALE * 0.9;
            for _ in 0..s.count(26. * dt) {
                flame(s, back, 0.25);
            }
        }
        let speed = m.vel.length();
        if speed > 2.2 && s.count(dt * speed * 1.4) > 0 {
            s.dust(at, 1., 0.5, 0xc2a98c);
        }
        if m.mired && s.count(dt * 8.) > 0 {
            s.dust(at, 1., 0.7, 0xe2c184);
        }
    }
    for h in &w.heroes {
        if let Some(e) = h.infused
            && s.count(dt * 16.) > 0
        {
            let at = h.pos() * SCALE + v(h.dir.x * 0.5, 1.2, h.dir.y * 0.5);
            s.burst(at, e, 0.12);
        }
    }
    for c in &w.casts {
        let now = Pose {
            at: c.pos(),
            angle: 0.,
        };
        let at = stage.seen(Body::Cast(c.id), now).0;
        let e = c.node.effect;
        let dir = v(c.dir.x, 0., c.dir.y);
        let [core, body, end] = hues(e);
        match &c.shape {
            Shape::Dart { r, .. } => {
                let Some(wand::Flight { at, .. }) = wand.dart(&stage, c) else {
                    continue;
                };
                for _ in 0..s.count(46. * dt) {
                    let off = Vec3::new(s.rng.swing(), s.rng.swing(), s.rng.swing()) * r * 0.8;
                    let look = if e == Effect::Steam {
                        Look::Puff
                    } else {
                        Look::Gem
                    };
                    let size = 0.2 + r * 0.6;
                    s.add(
                        Bit::new(look, at + off, -dir * 1.5 + off, size, 0.34, core)
                            .fades(end)
                            .grows(0.2)
                            .clear(if e == Effect::Steam { 0.4 } else { 0. }),
                    );
                }
                s.blaze(at, glow_of(e), 0.9 + r, 0.05);
            }
            Shape::Breath { reach, half, .. } => {
                if let Some((from, way)) = wand.breath(&stage, c, reach * SCALE) {
                    s.breath(from, way.normalize_or(dir), way.length(), *half, e, dt);
                }
            }
            Shape::Wave { lasts, reach } => {
                let k = (c.t / lasts).clamp(0., 1.);
                let far = reach * SCALE * k;
                for _ in 0..s.count(170. * dt) {
                    let a = s.rng.next() * TAU;
                    let way = v(a.cos(), 0., a.sin());
                    let p = at + way * far + Vec3::Y * (0.1 - 0.5);
                    let look = match e {
                        Effect::Steam => Look::Puff,
                        Effect::Earth | Effect::Shards => Look::Chip,
                        _ => Look::Gem,
                    };
                    s.add(
                        Bit::new(look, p, way * 3. + Vec3::Y * 2.4, 0.3, 0.42, core)
                            .falls(7., at.y - 0.9)
                            .fades(end)
                            .clear(if e == Effect::Steam { 0.4 } else { 0. }),
                    );
                }
                if c.t < dt * 1.5 {
                    let floor = at - Vec3::Y * 0.7;
                    s.ripple(floor, reach * SCALE, lasts * 1.5, 1., body, 0.7);
                    s.ripple(
                        floor + up_by(0.02),
                        reach * SCALE,
                        lasts * 2.,
                        0.35,
                        core,
                        0.8,
                    );
                }
                s.blaze(at, glow_of(e), 1.6, 0.05);
            }
        }
    }
    for f in &mut air.flights {
        f.t += dt;
        let p = arc(f);
        if s.count(dt * 24.) > 0 {
            s.smoke(p, 1., 0.5);
        }
        if f.hot {
            flame(s, p, 0.4);
            flame(s, p, 0.2);
            s.blaze(p, 0xff8a34, 1.2, 0.05);
        } else {
            s.dust(p, 0.4, 0.5, 0x9a7a68);
        }
    }
    air.flights.retain(|f| f.t < f.lasts);
    for n in &mut air.numbers {
        n.2 += dt;
        n.0.y += dt * 1.1;
    }
    air.numbers.retain(|n| n.2 < 0.8);
    for h in &mut air.hurt {
        *h = (*h - dt * 2.2).max(0.);
    }
    s.step(dt);
}

fn up_by(y: f32) -> Vec3 {
    Vec3::Y * y
}

fn flame(s: &mut Swarm, at: Vec3, spread: f32) {
    let [core, _, end] = hues(Effect::Fire);
    let off = Vec3::new(s.rng.swing(), 0.2 * s.rng.next(), s.rng.swing()) * spread;
    let size = 0.26 + s.rng.next() * 0.26;
    let life = 0.4 + s.rng.next() * 0.25;
    let spin = s.rng.swing() * 6.;
    s.add(
        Bit::new(
            Look::Flame,
            at + off,
            Vec3::Y * 2.4 - off * 0.8,
            size,
            life,
            core,
        )
        .fades(end)
        .grows(0.15)
        .spins(spin),
    );
}

fn arc(f: &Flight) -> Vec3 {
    let k = (f.t / f.lasts).clamp(0., 1.);
    f.from.lerp(f.to, k) + Vec3::Y * (k * (1. - k)) * 4. * 6.
}

/// A marca de quem mandou os inimigos, riscada por um instante no chão do anel, na cor
/// dele e mais fraca. Falta um pedaço: quem quiser que preste atenção.
fn sigil(s: &mut Swarm, at: Vec3) {
    /// Raio, e quantos dentes já se apagaram.
    const REACH: f32 = 1.3;
    const LOST: usize = 3;
    let ink = Ink::lit(0xff7a4a, 0.9);
    let teeth = relics::teeth().into_iter().skip(LOST);
    for (line, wide) in relics::RUNE
        .into_iter()
        .map(|l| (l, 0.13))
        .chain(teeth.map(|l| (l, 0.2)))
    {
        let ends = line.map(|p| at + relics::laid(p, REACH));
        s.streak(ends, wide, 0.9, ink, [0.5, 0.5]);
    }
}

/// O cano que solta vapor, no rumo da boca, em sopros que vão e voltam.
fn jet(s: &mut Swarm, at: Vec3, way: Vec3, rate: f32) {
    let [core, _, end] = hues(Effect::Steam);
    for _ in 0..s.count(rate) {
        let stray = v(s.rng.swing(), s.rng.swing(), s.rng.swing());
        let vel = way * (2.6 + s.rng.next() * 1.4) + stray * 0.35 + Vec3::Y * 0.5;
        let life = 1.1 + s.rng.next() * 0.8;
        s.add(
            Bit::new(Look::Puff, at + stray * 0.12, vel, 0.42, life, core)
                .slows(1.3)
                .fades(end)
                .grows(4.2)
                .clear(0.36),
        );
    }
}

// ---------- pintura ----------
fn wedge(n: &Notice, k: f32) -> Vec<Vec2> {
    let at = n.at;
    let spin = |p: Vec2| (at + turn(p, n.angle)) * SCALE;
    match n.mark {
        Mark::Circle { r } => (0..28)
            .map(|i| spin(Vec2::from_angle(i as f32 / 28. * TAU) * r * k))
            .collect(),
        Mark::Cone { r, half } => {
            let mut p = vec![spin(Vec2::ZERO)];
            p.extend((0..=12).map(|i| {
                let a = -half + half * 2. * i as f32 / 12.;
                spin(Vec2::new(a.sin(), -a.cos()) * r * k)
            }));
            p
        }
        Mark::Strip { long, wide } => {
            let h = wide / 2.;
            [(-h, 0.), (h, 0.), (h, -long * k), (-h, -long * k)]
                .map(|(x, y)| spin(Vec2::new(x, y)))
                .to_vec()
        }
    }
}

/// A mira do dedo, deitada no chão: o que a magia alcança, na cor dela. Quem pede só
/// aponta, porque é a Mine que vai se colocar.
fn lead(
    c: &mut Canvas,
    stage: &Stage,
    g: &Game,
    l: super::input::Lead,
    top: impl Fn(i32, i32) -> Option<f32> + Copy,
) {
    use crate::game::rules::spell::Form;
    let h = &g.world.heroes[l.who];
    let pose = Pose {
        at: h.pos(),
        angle: 0.,
    };
    let at = stage.seen(Body::Hero(l.who), pose).0.xz();
    let Some(n) = g.spells[l.slot].first() else {
        return;
    };
    let turn = |v: Vec2| at + (l.way * v.x + l.way.perp() * v.y) * SCALE;
    let arc = |r: f32, half: f32, n: usize| {
        (0..=n).map(move |i| {
            let a = -half + half * 2. * i as f32 / n as f32;
            turn(Vec2::from_angle(a) * r)
        })
    };
    let strip = |from: f32, to: f32, wide: f32| {
        let h = wide / 2.;
        vec![
            turn(Vec2::new(from, -h)),
            turn(Vec2::new(to, -h)),
            turn(Vec2::new(to, h)),
            turn(Vec2::new(from, h)),
        ]
    };
    let shape = match n.form {
        _ if l.who == RUDEUS && !g.rider_casts() => strip(0.6, 5., 0.34),
        Form::Breath => {
            let mut p = vec![at];
            p.extend(arc(4.6, 0.42, 12));
            p
        }
        Form::Wave => arc(2.3, TAU / 2., 32).collect(),
        _ => strip(0.6, 7., 0.5),
    };
    let tone = if l.off { 0x8b9cb4 } else { n.effect.color() };
    let (fill, edge) = (Ink::lit(tone, 0.9), Ink::lit(tone, 1.5));
    let dim = if l.off { 0.4 } else { 1. };
    c.drape(&shape, top, fill, 0.3 * dim);
    let middle = shape.iter().sum::<Vec2>() / shape.len() as f32;
    for i in 0..shape.len() {
        let (a, b) = (shape[i], shape[(i + 1) % shape.len()]);
        let inside = |p: Vec2| p + (middle - p).normalize_or_zero() * 0.09;
        c.drape(&[a, b, inside(b), inside(a)], top, edge, 0.9 * dim);
    }
}

pub fn paint(
    mut commands: Commands,
    time: Res<Time>,
    stage: Res<Stage>,
    settings: Res<Settings>,
    swarm: Res<Swarm>,
    wand: Res<Wand>,
    air: Res<Air>,
    mut canvas: ResMut<Canvas>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut lights: Query<(&mut PointLight, &mut Transform)>,
    mut pool: Local<Vec<Entity>>,
    mut rings: Local<super::rings::Rings>,
) {
    let g = stage.game();
    let now = time.elapsed_secs();
    let c = &mut *canvas;
    c.wipe();
    let w = &g.world;
    let land = &w.land;
    // Onde uma mancha no chão se apoia, bloco a bloco.
    let top = |i: i32, j: i32| -> Option<f32> {
        let cell = &land.cells[land.index(i, j)?];
        match cell.tile {
            Tile::Wall | Tile::Void => None,
            Tile::River if cell.over.is_none() => Some(cell.top * SCALE - 0.2),
            _ => Some(cell.top * SCALE),
        }
    };
    let flat = |p: Vec2| w.ground(p, 0.2).y * SCALE;

    // ---------- avisos ----------
    let red = Ink::lit(0xff3524, 0.55);
    for n in &w.notices {
        let k = (n.t / n.lasts).clamp(0., 1.);
        let whole = wedge(n, 1.);
        c.drape(&whole, top, red, 0.2);
        c.drape(&wedge(n, k.max(0.05)), top, red, 0.26);
        let edge = Ink::lit(0xff6a4a, 1.1);
        let middle = whole.iter().sum::<Vec2>() / whole.len() as f32;
        for i in 0..whole.len() {
            let (a, b) = (whole[i], whole[(i + 1) % whole.len()]);
            let inside = |p: Vec2| p + (middle - p).normalize_or_zero() * 0.11;
            c.drape(&[a, b, inside(b), inside(a)], top, edge, 0.85);
        }
    }
    if let Some(l) = stage.lead.filter(|_| !g.scene) {
        lead(c, &stage, &g, l, top);
    }
    if let Some((p, r)) = g.mark.filter(|m| !stage.hides(&g, m.0 * SCALE)) {
        let y = flat(p) + 0.08;
        let at = v(p.x * SCALE, y, p.y * SCALE);
        let k = 1. + (now * 3.).sin() * 0.06;
        c.ring(
            at,
            r * SCALE * k - 0.16,
            r * SCALE * k,
            Ink::lit(0xffe08a, 1.4),
            0.8,
        );
    }

    // ---------- pés de cada um ----------
    for (i, h) in w.heroes.iter().enumerate() {
        if h.ride.is_some() || h.sinking > 0. {
            continue;
        }
        let now_at = Pose {
            at: h.pos(),
            angle: 0.,
        };
        let at = stage.seen(Body::Hero(i), now_at).0;
        let at = v(at.x, h.ground * SCALE + 0.05, at.z);
        // As cores são as mesmas da conversa e dos kits.
        let c0 = if i == RUDEUS { 0xffc65f } else { 0xff98c5 };
        c.stain(at, 1.25, Ink::flat(0x140c1e), 0.32);
        // No mirante ninguém comanda ninguém.
        if g.vista.is_some_and(|v| v.open) || g.lens.is_some() {
            continue;
        }
        if g.coop || g.who == i {
            c.ring(at + up_by(0.012), 0.56, 0.68, Ink::lit(c0, 1.2), 0.85);
            let d = v(h.dir.x, 0., h.dir.y);
            let side = v(-d.z, 0., d.x);
            c.streak(
                at + d * 0.98 + up_by(0.03),
                at + d * 0.74 + side * 0.15 + up_by(0.03),
                0.09,
                Ink::lit(c0, 1.4),
                [0.9, 0.9],
            );
            c.streak(
                at + d * 0.98 + up_by(0.03),
                at + d * 0.74 - side * 0.15 + up_by(0.03),
                0.09,
                Ink::lit(c0, 1.4),
                [0.9, 0.9],
            );
        }
        if !g.coop && g.who != i {
            c.ring(at + up_by(0.012), 0.58, 0.65, Ink::lit(c0, 0.8), 0.4);
        }
        if h.guard {
            guard(c, at, h.dir);
        }
    }
    // Onde a magia do controle vai pegar no cenário, na cor de quem mira.
    for (i, p) in g.orders.spot.iter().enumerate() {
        let Some(p) = p.filter(|_| !g.scene && !stage.halted) else {
            continue;
        };
        let tone = Ink::lit(if i == RUDEUS { 0xffc65f } else { 0xff98c5 }, 1.4);
        let Some(k) = w.land.find(p.xz()) else {
            continue;
        };
        // A mira pode estar dentro do bloco. A marca fica em cima dele.
        let wall = w.land.solid(k);
        let lift = if wall { 2.25 } else { 0.06 } + (now * 4.).sin() * 0.04;
        let at = v(p.x, w.land.cells[k].top, p.z) * SCALE + Vec3::Y * lift;
        if !wall {
            c.ring(at, 0.4, 0.52, tone, 0.9);
        }
        // Uma ponta para baixo, em cima do bloco, com beirada escura para não sumir.
        let tip = at + Vec3::Y * 0.3;
        for (ink, wide, near) in [(Ink::flat(0x140c1e), 0.34, 0.), (tone, 0.18, 0.04)] {
            for side in [-0.5, 0.5] {
                let from = tip + v(side, 0.62, 0.) + Vec3::splat(near);
                c.streak(from, tip + Vec3::splat(near), wide, ink, [0.95, 0.95]);
            }
        }
    }
    rings.draw(c, &stage, &g, now, time.delta_secs());
    for f in w.around_us().filter(|f| !f.dead && f.limb.is_none()) {
        let at = stage
            .seen(
                Body::Foe(f.id),
                Pose {
                    at: f.pos(),
                    angle: 0.,
                },
            )
            .0;
        if stage.hides(&g, at.xz()) {
            continue;
        }
        let y = f.ground * SCALE + 0.05;
        c.stain(v(at.x, y, at.z), f.r * SCALE * 3., Ink::flat(0x140c1e), 0.3);
        let tall = f.tall * SCALE;
        if f.frozen > 0. {
            let size = v(f.r * 3.4, tall * 1.15, f.r * 3.4);
            c.cube(
                at + Vec3::Y * tall * 0.55,
                size,
                yaw(f.angle + 0.3),
                Ink::icy(0xb4ecff),
                0.42,
            );
        }
        if f.rooted > 0. {
            for k in 0..5 {
                let a = k as f32 * TAU / 5. + f.id as f32;
                let p = at + v(a.cos(), 0., a.sin()) * f.r * SCALE * 1.2;
                let lean = Quat::from_axis_angle(v(a.sin(), 0., -a.cos()), -0.5);
                c.cube(
                    p + Vec3::Y * 0.3,
                    v(0.13, 0.8, 0.13),
                    lean,
                    Ink::flat(0x7a5a38),
                    0.,
                );
            }
        }
        // Vida só de quem já apanhou.
        if f.hp < f.max && !f.asleep && f.kind != Kind::Barrel {
            let p = at + Vec3::Y * (tall * 1.25 + 0.35);
            let half = c.right * 0.55;
            c.streak(p - half, p + half, 0.17, Ink::flat(0x1a1020), [0.8, 0.8]);
            let k = (f.hp / f.max).clamp(0., 1.);
            let front = c.toward * 0.05;
            c.streak(
                p - half + front,
                p - half + c.right * 1.1 * k + front,
                0.1,
                Ink::lit(0xff5a42, 0.9),
                [1., 1.],
            );
        }
    }

    // ---------- pedras e arremessos ----------
    for s in &w.stones {
        let at = v(s.at.x, s.y, s.at.y) * SCALE;
        let ink = if s.back {
            Ink::lit(0x54e6ff, 1.)
        } else {
            Ink::flat(0x8a7a72)
        };
        c.cube(
            at,
            Vec3::splat(0.36),
            yaw(now * 9.) * Quat::from_rotation_x(now * 11.),
            ink,
            0.,
        );
        c.stain(
            v(at.x, flat(s.at) + 0.05, at.z),
            0.7,
            Ink::flat(0x140c1e),
            0.35,
        );
    }
    for f in &air.flights {
        let p = arc(f);
        if f.hot {
            // Uma bola de fogo, com o miolo claro.
            for (size, tone, k) in [(0.95, 0xff6a24, 6.), (0.6, 0xffd27a, -9.)] {
                let turn = yaw(f.t * k) * Quat::from_rotation_x(f.t * k * 1.3);
                c.cube(p, Vec3::splat(size), turn, Ink::lit(tone, 1.8), 0.);
            }
            continue;
        }
        c.cube(
            p,
            Vec3::splat(1.5),
            yaw(f.t * 5.) * Quat::from_rotation_x(f.t * 7.),
            Ink::flat(0x6a5a58),
            0.,
        );
        c.cube(
            p,
            Vec3::splat(1.1),
            yaw(f.t * 5. + 0.7),
            Ink::lit(0xff7a34, 1.),
            0.,
        );
    }

    // ---------- gelo no chão ----------
    for &i in land.live() {
        let cell = &land.cells[i];
        let q = land.spot(i) * SCALE;
        if cell.frost > 0. {
            let k = (cell.frost / 1.5).min(1.);
            c.cube(
                v(q.x, cell.top * SCALE + 0.03, q.y),
                v(1., 0.05, 1.),
                Quat::IDENTITY,
                Ink::icy(0xc8f4ff),
                0.5 * k,
            );
        }
        if let Some((e, left)) = cell.puddle {
            let ink = Ink::lit(glow_of(e), 1.5);
            c.cube(
                v(q.x, cell.top * SCALE + 0.03, q.y),
                v(0.98, 0.06, 0.98),
                Quat::IDENTITY,
                ink,
                (left * 0.8).min(0.8),
            );
        }
        if let Some(o) = cell.over.filter(|o| o.kind.frail() && o.strain > 0.05) {
            // Rachaduras que se abrem antes de ceder.
            let k = o.strain;
            let y = cell.top * SCALE + 0.05;
            let ink = if o.kind == Crossing::Roots {
                Ink::flat(0x3a2418)
            } else {
                Ink::flat(0x2f6f96)
            };
            for n in 0..3 {
                let a = n as f32 * 1.2 + i as f32;
                let d = v(a.cos(), 0., a.sin()) * 0.5 * k;
                c.cube(
                    v(q.x, y, q.y) + d * 0.3,
                    v(0.07, 0.02, 0.95 * k),
                    yaw(a),
                    ink,
                    0.,
                );
            }
        }
    }

    // ---------- máquinas ----------
    for m in &w.machines {
        let at = m.pos() * SCALE;
        if stage.hides(&g, at.xz()) {
            continue;
        }
        let r = m.radius * SCALE;
        c.stain(
            v(at.x, m.ground * SCALE + 0.05, at.z),
            r * 2.4,
            Ink::flat(0x140c1e),
            0.34,
        );
    }
    if let Some(gh) = g.ghost {
        ghost(c, &g, gh, now);
    }

    // ---------- magia no ar ----------
    for x in &w.casts {
        if let Shape::Dart { r, .. } = x.shape {
            let [core, body, _] = hues(x.node.effect);
            let d = 0.42 + r * 0.9;
            let Some(wand::Flight { at, way, tail }) = wand.dart(&stage, x) else {
                continue;
            };
            let dir = way.normalize_or(Vec3::Y);
            let turn = Quat::from_rotation_arc(Vec3::Y, dir);
            c.gem(at, v(d, d * 1.9, d), turn, core, 0.);
            c.puff(at, d * 4., body, 0.4);
            c.streak(at - dir * tail, at, d * 0.9, body, [0., 0.55]);
        }
    }
    swarm.draw(c);
    c.show(&mut meshes);

    // ---------- luz de verdade ----------
    if stage.is_added() {
        pool.clear();
    }
    let want = settings.lights.min(3) as usize;
    while pool.len() < want {
        pool.push(
            commands
                .spawn((
                    ChildOf(stage.root),
                    PointLight {
                        intensity: 0.,
                        range: 9.,
                        ..default()
                    },
                    Transform::default(),
                ))
                .id(),
        );
    }
    let mut best: Vec<_> = swarm.blazes.iter().collect();
    best.sort_by(|a, b| b.power.total_cmp(&a.power));
    for (k, e) in pool.iter().enumerate() {
        let Ok((mut lamp, mut at)) = lights.get_mut(*e) else {
            continue;
        };
        match best.get(k) {
            Some(b) => {
                lamp.color = color(b.color);
                lamp.intensity = 52000. * b.power;
                lamp.range = 6. + b.power * 2.;
                at.translation = b.at + Vec3::Y * 0.6;
            }
            None => lamp.intensity = 0.,
        }
    }
}

/// Escudo do Rudeus: um arco de luz na frente dele.
fn guard(c: &mut Canvas, at: Vec3, dir: Vec2) {
    let a0 = (-dir.x).atan2(-dir.y);
    let ink = Ink::lit(0x7af0ff, 1.1);
    for i in -4..4 {
        let point = |k: f32, y: f32| at + yaw(a0 + k * 0.19) * v(0., y, -0.95);
        let (p, q) = (point(i as f32, 0.5), point(i as f32 + 1., 0.5));
        let (r, s) = (point(i as f32, 1.7), point(i as f32 + 1., 1.7));
        let mid = (p + q + r + s) / 4.;
        let size = v((q - p).length(), 1.2, 0.03);
        c.cube(mid, size, yaw(a0 + (i as f32 + 0.5) * 0.19), ink, 0.24);
        c.streak(r, s, 0.07, ink, [0.9, 0.9]);
        c.streak(p, q, 0.05, ink, [0.6, 0.6]);
    }
}

/// O fantasma da máquina: azul onde cabe, vermelho onde não cabe.
fn ghost(c: &mut Canvas, g: &Game, gh: crate::game::prologue::game::Ghost, now: f32) {
    let plan = &g.kit.plans[gh.slot];
    let tone = if gh.fits { 0x54e6ff } else { 0xff4a34 };
    let (ink, edge) = (Ink::lit(tone, 0.5), Ink::lit(tone, 1.6));
    let mut middle = Vec2::ZERO;
    let mut mass = 0.;
    for (k, p) in &plan.0 {
        let m = p.part.sheet().mass;
        middle += Vec2::new(k[0] as f32, k[2] as f32) * BLOCK * m;
        mass += m;
    }
    middle /= mass.max(0.01);
    let bob = 0.12 + (now * 4.).sin() * 0.05;
    for (k, p) in &plan.0 {
        let local = Vec2::new(k[0] as f32, k[2] as f32) * BLOCK - middle;
        let at = gh.at + turn(local, gh.angle);
        let y = gh.y * SCALE + (k[1] as f32 + 0.5) * SIDE + bob;
        let at = v(at.x * SCALE, y, at.y * SCALE);
        let size = if p.part == Part::Wheel {
            let (long, thin) = (
                SIDE * crate::game::visuals::machines::TIRE * 2.,
                SIDE * 0.32,
            );
            if p.rolls() {
                v(thin, long, long)
            } else {
                v(long, long, thin)
            }
        } else {
            Vec3::splat(SIDE * 0.92)
        };
        let q = yaw(gh.angle);
        c.cube(at, size, q, ink, 0.34);
        let h = size * 0.5;
        for (a, b) in [
            (v(-1., 1., -1.), v(1., 1., -1.)),
            (v(1., 1., -1.), v(1., 1., 1.)),
            (v(1., 1., 1.), v(-1., 1., 1.)),
            (v(-1., 1., 1.), v(-1., 1., -1.)),
            (v(1., -1., 1.), v(1., 1., 1.)),
            (v(-1., -1., 1.), v(-1., 1., 1.)),
        ] {
            c.streak(at + q * (a * h), at + q * (b * h), 0.05, edge, [0.9, 0.9]);
        }
    }
    let floor = v(gh.at.x * SCALE, gh.y * SCALE + 0.06, gh.at.y * SCALE);
    c.ring(floor, 1.5, 1.62, edge, 0.7);
    let front = facing(gh.angle);
    let front = v(front.x, 0., front.y);
    c.streak(
        floor + front * 1.5,
        floor + front * 2.5,
        0.22,
        edge,
        [0.9, 0.1],
    );
}
