use super::*;

const HIDE: u32 = 0x603743;
const LINEN: u32 = 0xffedcf;
const INK: u32 = 0x302039;

fn boots(p: &mut Painter, r: At, w: f32, trim: u32) {
    for s in SIDES {
        let x = s * w;
        let leg = p.pivot(r, v(x, 0.51, 0.), Joint::Leg(s));
        p.piece(leg, Tube, DARK, v(x, 0.39, 0.), v(0.23, 0.39, 0.24));
        p.piece(leg, Box, HIDE, v(x, 0.15, 0.06), v(0.28, 0.25, 0.4));
        p.piece(leg, Box, DARK, v(x, 0.045, 0.06), v(0.3, 0.09, 0.43));
        p.piece(leg, Tube, trim, v(x, 0.27, 0.), v(0.3, 0.075, 0.32));
    }
}

fn head(p: &mut Painter, r: At, skin: u32, eyes: u32) -> At {
    let h = p.pivot(r, v(0., 1.21, 0.), Joint::Head);
    // Olhar um pouco acima do horizonte para ler as expressões na câmera alta.
    let center = v(0., 1.62, 0.);
    let tilt = pitch(-0.34);
    let h = p.group(h, center - tilt * center, tilt);
    face(p, h, skin, eyes, 0x963c42);
    h
}

fn hair(p: &mut Painter, h: At, base: u32, light: u32) {
    p.piece(h, Ball, base, v(0., 1.73, -0.155), v(1.22, 1.13, 1.04));
    p.piece(h, Ball, light, v(0., 1.97, -0.065), v(1.26, 0.78, 1.16));
    for s in SIDES {
        p.part(
            h,
            Ball,
            base,
            v(s * 0.49, 1.84, 0.17),
            v(0.26, 0.58, 0.43),
            roll(s * 0.23),
        );
    }
}

fn hand(p: &mut Painter, r: At, s: f32, grip: Vec3, sleeve: u32, cuff: u32, glove: u32) -> At {
    let shoulder = v(grip.x * 0.78, 1.02, 0.);
    let a = p.pivot(r, shoulder, Joint::Arm(s));
    p.piece(a, Ball, sleeve, shoulder, v(0.37, 0.4, 0.41));
    rod(p, a, sleeve, shoulder, grip, 0.255);
    rod(
        p,
        a,
        cuff,
        shoulder.lerp(grip, 0.5),
        shoulder.lerp(grip, 0.78),
        0.293,
    );
    p.piece(a, Ball, glove, grip, Vec3::splat(0.265));
    a
}

fn apron(p: &mut Painter, r: At, shirt: u32, cloth: u32, trim: u32) {
    boots(p, r, 0.215, trim);
    p.piece(r, Ball, shirt, v(0., 0.84, 0.), v(1.03, 0.96, 0.83));
    p.piece(r, Skirt, shirt, v(0., 0.58, 0.), v(1.1, 0.47, 0.88));
    p.piece(r, Tube, trim, v(0., 0.74, 0.), v(1.08, 0.105, 0.88));
    p.piece(r, Box, cloth, v(0., 0.72, 0.4), v(0.68, 0.73, 0.1));
    p.piece(r, Box, trim, v(0., 0.422, 0.452), v(0.68, 0.055, 0.026));
    for s in SIDES {
        rod(
            p,
            r,
            cloth,
            v(s * 0.255, 1., 0.407),
            v(s * 0.35, 1.19, 0.03),
            0.094,
        );
        p.piece(
            r,
            Ball,
            trim,
            v(s * 0.255, 1.014, 0.452),
            Vec3::splat(0.067),
        );
    }
}

pub(super) fn brasa(p: &mut Painter, r: At) {
    let skin = 0xbf704e;
    let fire = 0xff7918;
    apron(p, r, 0x422f3c, 0x854338, GOLD);
    for s in SIDES {
        let pos = v(0.66 * s, 0.81, 0.33);
        let a = hand(p, r, s, pos, skin, HIDE, 0x452e35);
        p.piece(a, Ball, skin, v(s * 0.55, 0.98, 0.053), v(0.42, 0.46, 0.43));
        if s < 0. {
            let hammer = p.group(a, pos, roll(0.45) * yaw(-0.38));
            p.piece(hammer, Tube, BRASS, v(0., 0.19, 0.), v(0.126, 1.14, 0.126));
            p.piece(hammer, Tube, GOLD, v(0., -0.34, 0.), v(0.18, 0.105, 0.18));
            p.piece(hammer, Box, IRON, v(0., 0.68, 0.), v(0.67, 0.4, 0.41));
            p.piece(hammer, Box, STEEL, v(-0.342, 0.68, 0.), v(0.14, 0.46, 0.46));
            p.piece(hammer, Box, BRASS, v(0., 0.68, 0.), v(0.185, 0.46, 0.457));
            p.part(
                hammer,
                Box,
                GOLD,
                v(0., 0.68, 0.23),
                Vec3::splat(0.106),
                roll(0.785),
            );
            p.part(
                hammer,
                Wedge,
                STEEL,
                v(0.363, 0.68, 0.),
                v(0.38, 0.26, 0.39),
                roll(-FRAC_PI_2),
            );
        }
    }
    let h = head(p, r, skin, INK);
    hair(p, h, 0x302333, 0x482f38);
    for s in SIDES {
        for i in 0..4 {
            let k = i as f32;
            p.piece(
                h,
                Ball,
                0x392a38,
                v(s * (0.46 - 0.045 * k), 1.43, -0.21 - 0.11 * k),
                Vec3::splat(0.405),
            );
        }
        p.piece(h, Ball, GOLD, v(s * 0.56, 1.42, 0.104), Vec3::splat(0.093));
        p.part(
            h,
            Box,
            INK,
            v(s * 0.217, 1.75, 0.5),
            v(0.21, 0.055, 0.047),
            roll(s * 0.29),
        );
    }
    p.piece(h, Ball, fire, v(0., 2.035, -0.05), v(1.375, 0.835, 1.28));
    p.piece(
        h,
        Tube,
        0xcc411a,
        v(0., 1.925, -0.041),
        v(1.327, 0.141, 1.23),
    );
    p.piece(h, Tube, fire, v(0., 1.978, -0.042), v(1.35, 0.137, 1.265));
    for s in SIDES {
        p.part(
            h,
            Ball,
            0xd85416,
            v(0.388 * s, 2.174, 0.34),
            v(0.276, 0.046, 0.136),
            roll(-s * 0.435) * pitch(-0.854),
        );
        p.part(
            h,
            Ball,
            0xce4412,
            v(0.309 * s, 2.235, -0.46),
            v(0.383, 0.046, 0.107),
            roll(-s * 0.346) * pitch(0.716),
        );
    }
    for (x, y, d) in [
        (-0.182, 2.252, 0.124),
        (-0.096, 2.207, 0.079),
        (-0.237, 2.198, 0.094),
    ] {
        p.part(
            h,
            Orb,
            0x9a4526,
            v(x, y, 0.418),
            v(d, 0.052, d),
            pitch(-0.663),
        );
    }
    p.piece(r, Box, HIDE, v(0., 0.681, 0.468), v(0.672, 0.131, 0.06));
    p.piece(r, Box, GOLD, v(0.033, 0.681, 0.502), v(0.193, 0.163, 0.031));
    p.piece(r, Box, HIDE, v(0.033, 0.681, 0.521), v(0.101, 0.08, 0.03));
    p.piece(h, Ball, 0xe9521a, v(-0.652, 1.88, 0.01), Vec3::splat(0.243));
    for k in [0., 1.] {
        spike(
            p,
            h,
            fire,
            v(-0.66, 1.88, 0.),
            v(-1.06 + 0.17 * k, 1.86 - 0.42 * k, -0.09),
            0.22,
        );
    }
}

pub(super) fn selenio(p: &mut Painter, r: At) {
    let robe = 0x532c89;
    let trim = 0xc579ee;
    let skin = 0xffcca7;
    let white = 0xf9f5ff;
    let r = p.nest(r, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(1.1));
    boots(p, r, 0.142, GOLD);
    p.piece(r, Skirt, robe, v(0., 0.706, 0.), v(0.835, 1.117, 0.68));
    p.piece(r, Tube, trim, v(0., 0.184, 0.), v(0.85, 0.09, 0.695));
    p.piece(r, Tube, GOLD, v(0., 0.273, 0.), v(0.861, 0.056, 0.711));
    for s in SIDES {
        let pos = v(s * 0.562, 0.878, 0.317);
        let a = hand(p, r, s, pos, robe, trim, skin);
        p.part(
            a,
            Skirt,
            robe,
            v(s * 0.45, 0.84, 0.084),
            v(0.436, 0.52, 0.466),
            roll(s * 0.39),
        );
        if s > 0. {
            let staff = p.group(a, pos, roll(-0.204));
            p.piece(
                staff,
                Tube,
                0x734038,
                v(0., 0.22, 0.),
                v(0.092, 2.16, 0.092),
            );
            for y in [-0.81, 1.066, 1.235] {
                p.piece(staff, Tube, GOLD, v(0., y, 0.), v(0.139, 0.089, 0.139));
            }
            p.gem(staff, 0xcd67ff, v(0., 1.409, 0.), 0.218);
        }
    }
    let h = head(p, r, skin, INK);
    p.part(
        h,
        Ball,
        0x643598,
        v(-0.171, 2.114, -0.356),
        v(1.131, 0.827, 0.937),
        roll(0.26),
    );
    p.piece(h, Ball, robe, v(0., 1.776, -0.143), v(1.483, 1.46, 1.25));
    spike(
        p,
        h,
        robe,
        v(0., 2.104, -0.087),
        v(-0.721, 2.25, -0.858),
        0.843,
    );
    for s in SIDES {
        p.part(
            h,
            Ball,
            robe,
            v(0.587 * s, 1.72, 0.104),
            v(0.397, 1.269, 0.702),
            roll(s * 0.249),
        );
        rod(
            p,
            h,
            trim,
            v(s * 0.703, 1.199, 0.47),
            v(s * 0.39, 2.05, 0.505),
            0.102,
        );
        rod(
            p,
            h,
            trim,
            v(s * 0.39, 2.05, 0.505),
            v(0., 2.201, 0.494),
            0.102,
        );
        p.part(
            h,
            Ball,
            white,
            v(0.213 * s, 1.74, 0.515),
            v(0.29, 0.1, 0.091),
            roll(s * 0.224),
        );
        p.part(
            h,
            Ball,
            white,
            v(0.139 * s, 1.406, 0.572),
            v(0.347, 0.142, 0.136),
            roll(-s * 0.473),
        );
        spike(
            p,
            h,
            0xced4ee,
            v(0.249 * s, 1.292, 0.381),
            v(0.206 * s, 0.842, 0.574),
            0.383,
        );
    }
    p.piece(h, Ball, white, v(0., 1.212, 0.375), v(0.792, 0.539, 0.449));
    spike(p, h, white, v(0., 1.183, 0.405), v(0., 0.522, 0.742), 0.651);
    // Runa bordada sobre a pala.
    let rune = p.group(h, v(0., 2.288, 0.383), pitch(-0.727));
    p.piece(rune, Ball, 0x7943ae, Vec3::ZERO, v(0.862, 0.481, 0.384));
    for (a, b) in [
        ((-0.07, -0.109), (-0.07, 0.077)),
        ((-0.07, 0.077), (0.024, 0.135)),
        ((0.024, 0.135), (0.105, 0.048)),
        ((0.105, 0.048), (-0.009, -0.025)),
        ((-0.009, -0.025), (0.091, -0.108)),
    ] {
        rod(
            p,
            rune,
            GLOW | 0xef8aff,
            v(a.0, a.1, 0.192),
            v(b.0, b.1, 0.192),
            0.037,
        );
    }
}

pub(super) fn odete(p: &mut Painter, r: At) {
    let skin = 0xffc193;
    let sun = 0xffce43;
    apron(p, r, 0x8e4b3d, sun, LINEN);
    p.piece(r, Skirt, 0x843b38, v(0., 0.438, 0.), v(1.286, 0.418, 0.982));
    p.piece(r, Tube, 0xeb9956, v(0., 0.263, 0.), v(1.266, 0.071, 0.961));
    p.piece(r, Box, 0xe39830, v(0., 0.66, 0.47), v(0.377, 0.19, 0.038));
    p.piece(r, Box, LINEN, v(0., 0.748, 0.495), v(0.39, 0.045, 0.035));
    for s in SIDES {
        p.part(
            r,
            Ball,
            LINEN,
            v(s * 0.171, 1.117, 0.338),
            v(0.344, 0.206, 0.181),
            roll(0.36 * s),
        );
        p.part(
            r,
            Ball,
            sun,
            v(s * 0.163, 0.768, -0.505),
            v(0.49, 0.246, 0.215),
            roll(s * 0.4),
        );
        p.part(
            r,
            Box,
            0xf0b334,
            v(s * 0.124, 0.57, -0.511),
            v(0.108, 0.396, 0.058),
            pitch(0.207) * roll(s * 0.474),
        );
        let pos = v(0.667 * s, 0.843, 0.302);
        let a = hand(p, r, s, pos, 0xa5543e, LINEN, skin);
        if s > 0. {
            let cup = p.group(a, pos, roll(-0.095));
            p.piece(
                cup,
                Tube,
                0xaf5831,
                v(0.244, 0.099, 0.),
                v(0.426, 0.465, 0.426),
            );
            for y in [-0.087, 0.289] {
                p.piece(cup, Tube, GOLD, v(0.244, y, 0.), v(0.451, 0.065, 0.451));
            }
            for i in 0..6 {
                let t = i as f32 * PI / 3.;
                p.piece(
                    cup,
                    Ball,
                    LINEN,
                    v(0.243 + 0.119 * t.cos(), 0.326, 0.125 * t.sin()),
                    Vec3::splat(0.213),
                );
            }
            p.piece(cup, Ball, 0xfff9df, v(0.228, 0.384, 0.), Vec3::splat(0.251));
        }
    }
    p.piece(r, Ball, 0xd1802c, v(0., 0.763, -0.599), Vec3::splat(0.146));
    let h = head(p, r, skin, 0x482737);
    hair(p, h, 0x91838e, 0xc6b7bd);
    for i in -2..=2 {
        let k = i as f32;
        p.part(
            h,
            Ball,
            if i % 2 == 0 { 0xe9dfdb } else { 0xc8bbc0 },
            v(k * 0.204, 2.063 - k.abs() * 0.057, 0.316 - 0.057 * k.abs()),
            v(0.408, 0.508, 0.465),
            roll(0.453 + k * 0.232),
        );
    }
    p.piece(
        h,
        Tube,
        0x9d3b39,
        v(0., 2.318, -0.325),
        v(0.656, 0.112, 0.662),
    );
    p.piece(h, Tube, GOLD, v(0., 2.351, -0.325), v(0.671, 0.032, 0.668));
    p.piece(
        h,
        Ball,
        0xe9dfdb,
        v(0., 2.524, -0.362),
        v(0.679, 0.545, 0.658),
    );
    for s in SIDES {
        p.part(
            h,
            Ball,
            0xa39ba1,
            v(s * 0.216, 1.758, 0.499),
            v(0.213, 0.067, 0.066),
            roll(-s * 0.127),
        );
        rod(
            p,
            h,
            0x963c42,
            v(s * 0.038, 1.412, 0.525),
            v(s * 0.109, 1.448, 0.516),
            0.026,
        );
    }
}

fn tunic(p: &mut Painter, r: At, coat: u32, trim: u32) {
    boots(p, r, 0.168, trim);
    p.piece(r, Skirt, coat, v(0., 0.789, 0.), v(0.865, 0.816, 0.682));
    p.piece(r, Tube, trim, v(0., 0.4, 0.), v(0.869, 0.082, 0.693));
    p.piece(r, Tube, HIDE, v(0., 0.716, 0.), v(0.784, 0.128, 0.64));
    p.piece(r, Box, GOLD, v(0., 0.716, 0.325), v(0.176, 0.144, 0.064));
}

pub(super) fn varga(p: &mut Painter, r: At) {
    let red = 0xe71e3b;
    let silver = 0xc9e3ea;
    tunic(p, r, IRON, STEEL);
    let cape = p.pivot(r, v(0., 1.113, -0.21), Joint::Cloak);
    p.part(
        cape,
        Skirt,
        red,
        v(0., 0.878, -0.382),
        v(1.27, 0.753, 0.417),
        pitch(0.404),
    );
    p.part(
        cape,
        Tube,
        0x791d36,
        v(0., 0.545, -0.522),
        v(1.269, 0.095, 0.438),
        pitch(0.404),
    );
    for s in SIDES {
        p.part(
            cape,
            Box,
            GOLD,
            v(s * 0.272, 0.885, -0.584),
            v(0.039, 0.567, 0.041),
            pitch(0.404) * roll(s * 0.406),
        );
    }
    p.part(
        cape,
        Box,
        GOLD,
        v(0., 0.783, -0.661),
        v(0.175, 0.175, 0.04),
        pitch(0.404) * roll(0.785),
    );
    p.piece(r, Ball, STEEL, v(0., 0.963, 0.), v(0.816, 0.537, 0.71));
    p.piece(r, Tube, IRON, v(0., 1.151, 0.), v(0.886, 0.234, 0.761));
    p.piece(r, Tube, silver, v(0., 1.21, 0.), v(0.911, 0.132, 0.795));
    for s in SIDES {
        let pos = v(s * 0.616, 0.774, 0.31);
        let a = hand(p, r, s, pos, IRON, STEEL, HIDE);
        let pad = p.group(a, v(s * 0.491, 1.063, 0.), roll(-s * 0.28));
        p.piece(pad, Ball, STEEL, Vec3::ZERO, v(0.543, 0.486, 0.666));
        p.piece(pad, Tube, IRON, v(0., -0.082, 0.), v(0.545, 0.139, 0.682));
        p.piece(pad, Tube, silver, v(0., -0.049, 0.), v(0.56, 0.058, 0.693));
        p.piece(pad, Ball, GOLD, v(0., -0.078, 0.335), Vec3::splat(0.083));
        if s < 0. {
            let lance = p.group(a, pos, roll(0.235));
            p.piece(
                lance,
                Tube,
                0x61303a,
                v(0., 0.624, 0.),
                v(0.089, 2.734, 0.089),
            );
            for y in [-0.689, 1.675, 1.848] {
                p.piece(lance, Tube, GOLD, v(0., y, 0.), v(0.14, 0.093, 0.14));
            }
            p.piece(
                lance,
                Point,
                silver,
                v(0., 2.105, 0.),
                v(0.35, 0.595, 0.164),
            );
            p.piece(
                lance,
                Point,
                IRON,
                v(0., 2.039, 0.05),
                v(0.165, 0.433, 0.133),
            );
            spike(p, lance, red, v(0., 1.78, 0.), v(-0.25, 1.405, -0.18), 0.21);
        }
    }
    p.part(
        r,
        Box,
        GOLD,
        v(0., 1.028, 0.387),
        v(0.172, 0.172, 0.069),
        roll(0.785),
    );
    p.piece(r, Ball, red, v(0., 1.028, 0.421), Vec3::splat(0.109));
    let h = head(p, r, 0xffbc91, DARK);
    hair(p, h, 0x16182c, 0x272639);
    p.piece(
        h,
        Ball,
        0x202038,
        v(0., 1.531, -0.286),
        v(1.32, 0.828, 0.92),
    );
    for s in SIDES {
        p.part(
            h,
            Ball,
            0x1e2033,
            v(s * 0.519, 1.589, 0.123),
            v(0.238, 0.866, 0.407),
            roll(-s * 0.096),
        );
        spike(
            p,
            h,
            0x22253b,
            v(s * 0.499, 1.777, -0.054),
            v(s * 0.774, 1.382, -0.181),
            0.376,
        );
        p.part(
            h,
            Box,
            DARK,
            v(s * 0.224, 1.747, 0.506),
            v(0.222, 0.041, 0.037),
            roll(0.355 * s),
        );
    }
    p.part(
        h,
        Ball,
        0x39384e,
        v(0.166, 2.013, 0.383),
        v(0.85, 0.412, 0.376),
        roll(-0.507),
    );
    p.part(
        h,
        Ball,
        0x28263b,
        v(-0.354, 1.976, 0.32),
        v(0.354, 0.646, 0.351),
        roll(-0.675),
    );
    rod(
        p,
        h,
        0xc45549,
        v(-0.258, 1.802, 0.469),
        v(-0.306, 1.404, 0.444),
        0.027,
    );
}

pub(super) fn tico(p: &mut Painter, r: At) {
    let r = p.nest(r, Vec3::ZERO, Quat::IDENTITY, Vec3::splat(0.69));
    let skin = 0xffc295;
    let mint = 0x51babc;
    tunic(p, r, 0x945137, HIDE);
    p.piece(r, Tube, mint, v(0., 1.104, 0.), v(0.715, 0.143, 0.615));
    for s in SIDES {
        let pos = v(0.546 * s, 0.809, 0.298);
        let a = hand(p, r, s, pos, mint, LINEN, skin);
        p.part(
            r,
            Box,
            HIDE,
            v(0., 0.943, 0.312),
            v(0.28, 0.038, 0.045),
            roll(s * 0.563),
        );
        if s > 0. {
            let key = p.group(a, pos, roll(-0.459));
            p.piece(key, Box, STEEL, v(0., 0.146, 0.), v(0.157, 1.007, 0.119));
            p.piece(key, Box, IRON, v(0., 0.335, 0.052), v(0.095, 0.39, 0.038));
            p.piece(key, Box, 0xc2dce5, v(0., 0.655, 0.), v(0.477, 0.175, 0.193));
            for k in SIDES {
                p.part(
                    key,
                    Box,
                    0xc2dce5,
                    v(k * 0.163, 0.784, 0.),
                    v(0.129, 0.28, 0.193),
                    roll(-k * 0.236),
                );
            }
            p.piece(key, Orb, GOLD, v(0., 0.643, 0.089), Vec3::splat(0.101));
        }
    }
    let h = head(p, r, skin, INK);
    hair(p, h, 0x67332d, 0x8a4330);
    for i in -2..=2 {
        let k = i as f32;
        spike(
            p,
            h,
            if i % 2 == 0 { 0x91412b } else { 0xae5930 },
            v(0.192 * k, 2.123, 0.289 - 0.054 * k.abs()),
            v(0.245 * k + 0.094, 1.754, 0.594 - 0.108 * k.abs()),
            0.382,
        );
        for s in SIDES {
            spike(
                p,
                h,
                if s > 0. { 0x9a4829 } else { 0x7b3729 },
                v(k * 0.189, 2.116, s * 0.137),
                v(k * 0.332 + 0.153, 2.537 - 0.163 * k.abs(), s * 0.453),
                0.463,
            );
        }
    }
    for s in SIDES {
        let x = s * 0.228;
        for d in [0.441, 0.421, 0.401, 0.381] {
            p.piece(h, Hoop, 0x452136, v(x, 1.612, 0.579), v(d, d, 1.));
        }
        p.piece(
            h,
            Disc,
            0x97edff | GLASS,
            v(x, 1.612, 0.575),
            v(0.375, 0.375, 1.),
        );
        rod(
            p,
            h,
            HIDE,
            v(s * 0.444, 1.59, 0.573),
            v(s * 0.58, 1.596, 0.017),
            0.043,
        );
    }
    p.piece(h, Box, HIDE, v(0., 1.631, 0.584), v(0.1, 0.041, 0.047));
    p.piece(h, Ball, INK, v(0., 1.334, 0.479), v(0.215, 0.143, 0.11));
    p.piece(
        h,
        Ball,
        0xff8381,
        v(0., 1.311, 0.523),
        v(0.137, 0.067, 0.039),
    );
}

pub(super) fn nilo(p: &mut Painter, r: At) {
    let skin = 0xdda479;
    let sea = 0x2d7295;
    let straw = 0xefbc63;
    tunic(p, r, sea, 0x194560);
    p.piece(r, Ball, LINEN, v(0., 0.972, 0.), v(0.749, 0.584, 0.619));
    for s in SIDES {
        p.part(
            r,
            Box,
            sea,
            v(s * 0.23, 0.959, 0.24),
            v(0.125, 0.434, 0.141),
            roll(-s * 0.111),
        );
        p.piece(
            r,
            Ball,
            GOLD,
            v(s * 0.211, 0.847, 0.316),
            Vec3::splat(0.066),
        );
        let pos = v(s * 0.568, 0.809, 0.284);
        let a = hand(p, r, s, pos, LINEN, sea, skin);
        if s < 0. {
            let pole = p.group(a, pos, roll(0.364) * pitch(0.049));
            p.piece(
                pole,
                Skirt,
                0x9f5429,
                v(0., 0.723, 0.),
                v(0.088, 2.27, 0.088),
            );
            for y in [-0.326, 0.43, 1.17, 1.82] {
                p.piece(pole, Tube, 0xffc47a, v(0., y, 0.), v(0.088, 0.059, 0.088));
            }
            p.part(
                pole,
                Tube,
                0x96452a,
                v(0., 0.231, 0.072),
                v(0.196, 0.09, 0.196),
                pitch(FRAC_PI_2),
            );
            p.part(
                pole,
                Tube,
                LINEN,
                v(0., 0.231, 0.121),
                v(0.138, 0.034, 0.138),
                pitch(FRAC_PI_2),
            );
            let top = v(0., 1.85, 0.);
            let float = top + v(-0.419, -1.152, 0.064);
            rod(p, pole, LINEN, top, float, 0.014);
            p.piece(pole, Ball, 0xf23426, float, v(0.141, 0.206, 0.141));
            p.piece(pole, Tube, LINEN, float, v(0.152, 0.067, 0.152));
        }
    }
    let h = head(p, r, skin, INK);
    p.piece(
        h,
        Ball,
        0x9b9091,
        v(0., 1.697, -0.165),
        v(1.146, 0.693, 0.992),
    );
    for s in SIDES {
        p.piece(
            h,
            Ball,
            0xc9bfbb,
            v(0.497 * s, 1.749, 0.158),
            v(0.219, 0.464, 0.332),
        );
    }
    for s in SIDES {
        p.part(
            h,
            Ball,
            0xc8bfba,
            v(s * 0.136, 1.403, 0.55),
            v(0.353, 0.169, 0.165),
            roll(-s * 0.367),
        );
        p.part(
            h,
            Ball,
            0xbfb4ad,
            v(s * 0.231, 1.751, 0.505),
            v(0.23, 0.074, 0.071),
            roll(-s * 0.23),
        );
    }
    p.piece(
        h,
        Ball,
        0xcc8460,
        v(0., 1.491, 0.567),
        v(0.172, 0.119, 0.152),
    );
    p.piece(h, Tube, straw, v(0., 1.959, -0.036), v(1.916, 0.092, 1.763));
    p.piece(h, Skirt, straw, v(0., 2.172, -0.04), v(1.384, 0.428, 1.286));
    p.piece(
        h,
        Tube,
        0x945334,
        v(0., 2.086, -0.04),
        v(1.367, 0.148, 1.282),
    );
    for i in 0..12 {
        let a = i as f32 * PI / 6.;
        let patch = p.group(h, v(0., 2.009, -0.036), yaw(a));
        for k in SIDES {
            p.part(
                patch,
                Box,
                0xbd7d38,
                v(k * 0.042, 0., 0.805 - 0.069 * a.cos().abs()),
                v(0.026, 0.012, 0.14),
                yaw(0.29),
            );
        }
    }
}

pub(super) fn iris(p: &mut Painter, r: At) {
    let skin = 0xffc69b;
    let sea = 0x197c81;
    let jade = 0x39b2a2;
    boots(p, r, 0.168, GOLD);
    p.piece(r, Skirt, 0x24486a, v(0., 0.818, 0.), v(0.751, 0.712, 0.611));
    p.piece(r, Skirt, 0x286583, v(0., 0.521, 0.), v(1.017, 0.649, 0.767));
    p.piece(r, Tube, GOLD, v(0., 0.228, 0.), v(1.052, 0.063, 0.807));
    p.piece(r, Tube, 0x133551, v(0., 0.789, 0.), v(0.807, 0.121, 0.671));
    p.part(
        r,
        Box,
        GOLD,
        v(0., 0.79, 0.347),
        Vec3::splat(0.112),
        roll(0.785),
    );
    for s in SIDES {
        p.part(
            r,
            Box,
            0x3ba79d,
            v(s * 0.161, 0.491, 0.316),
            v(0.059, 0.493, 0.068),
            pitch(-0.186) * roll(s * 0.427),
        );
    }
    p.piece(r, Tube, sea, v(0., 1.09, 0.), v(0.87, 0.19, 0.691));
    p.gem(r, AQUA, v(0., 1.042, 0.365), 0.127);
    for s in SIDES {
        let pos = v(s * 0.539, 0.819, 0.373);
        let a = hand(p, r, s, pos, LINEN, GOLD, skin);
        if s > 0. {
            let harp = p.group(a, pos + v(0.222, 0.14, 0.116), roll(-0.212) * yaw(-0.243));
            for k in SIDES {
                let end = v(k * 0.323, 0.39, 0.);
                rod(p, harp, 0xa05232, v(k * 0.184, -0.307, 0.), end, 0.101);
                p.piece(harp, Ball, GOLD, end, Vec3::splat(0.169));
                p.piece(harp, Ball, HIDE, end + Vec3::Z * 0.058, Vec3::splat(0.076));
            }
            p.piece(harp, Box, GOLD, v(0., 0.369, 0.), v(0.638, 0.065, 0.072));
            p.piece(harp, Ball, BRASS, v(0., -0.281, 0.), v(0.627, 0.27, 0.222));
            for k in -2..=2 {
                let x = k as f32 * 0.082;
                rod(p, harp, LINEN, v(x, -0.261, 0.), v(x, 0.382, 0.), 0.018);
            }
        }
    }
    let h = head(p, r, skin, 0x113648);
    hair(p, h, sea, jade);
    for s in SIDES {
        spike(
            p,
            h,
            skin,
            v(s * 0.471, 1.537, 0.036),
            v(s * 0.834, 1.84, 0.032),
            0.317,
        );
        spike(
            p,
            h,
            0xe68e79,
            v(s * 0.566, 1.615, 0.111),
            v(s * 0.769, 1.793, 0.061),
            0.128,
        );
        p.piece(
            h,
            Ball,
            GOLD,
            v(s * 0.581, 1.456, 0.091),
            Vec3::splat(0.102),
        );
        let braid = p.pivot(r, v(0.467 * s, 1.724, -0.215), Joint::Tuft(s));
        for i in 0..7 {
            let k = i as f32;
            let even = i % 2 == 0;
            let x = s * (0.547 + 0.059 * (k * 0.563).sin());
            p.part(
                braid,
                Ball,
                if even { sea } else { jade },
                v(x, 1.695 - k * 0.132, -0.307),
                v(0.35 - 0.023 * k, 0.327, 0.344),
                roll(if even { 0.714 } else { -0.714 }),
            );
        }
        p.piece(
            braid,
            Tube,
            GOLD,
            v(s * 0.533, 0.831, -0.307),
            v(0.224, 0.093, 0.23),
        );
        spike(
            p,
            braid,
            jade,
            v(s * 0.533, 0.813, -0.307),
            v(s * 0.592, 0.558, -0.291),
            0.242,
        );
    }
    p.part(
        h,
        Ball,
        0x339e97,
        v(-0.191, 2.019, 0.356),
        v(0.883, 0.402, 0.369),
        roll(0.459),
    );
    p.part(
        h,
        Ball,
        jade,
        v(0.336, 1.996, 0.272),
        v(0.37, 0.668, 0.391),
        roll(0.629),
    );
    for i in 0..6 {
        let k = i as f32;
        p.part(
            h,
            Ball,
            if i % 2 == 0 { sea } else { 0x65c7aa },
            v(
                -0.526 + 0.109 * k,
                1.888 + 0.133 * k - 0.011 * k * k,
                0.359 + 0.059 * k - 0.014 * k * k,
            ),
            v(0.172, 0.264, 0.192),
            roll(-0.812),
        );
    }
}

pub(super) fn faisca(p: &mut Painter, r: At) {
    let blue = 0x229cc5;
    let ice = 0x48ffef;
    let snow = 0xe2fffa;
    let fur = 0x46dbda;
    let dark = 0x0c3048;
    p.piece(r, Ball, blue, v(0., 0.623, -0.063), v(0.729, 0.629, 1.309));
    p.piece(r, Ball, snow, v(0., 0.705, 0.339), v(0.79, 0.747, 0.79));
    for s in SIDES {
        for end in SIDES {
            let x = s * 0.236;
            let z = 0.407 * end;
            let leg = p.pivot(
                r,
                v(x, 0.565, z),
                if end > 0. {
                    Joint::Leg(s)
                } else {
                    Joint::Hind(s)
                },
            );
            p.piece(leg, Ball, fur, v(x, 0.484, z), v(0.282, 0.494, 0.354));
            p.piece(leg, Tube, blue, v(x, 0.266, z), v(0.178, 0.331, 0.192));
            p.piece(
                leg,
                Ball,
                snow,
                v(x, 0.115, z + 0.062),
                v(0.248, 0.221, 0.349),
            );
        }
        spike(
            p,
            r,
            snow,
            v(0.215 * s, 0.817, 0.47),
            v(0.323 * s, 0.48, 0.653),
            0.306,
        );
        spike(
            p,
            r,
            snow,
            v(0.238 * s, 0.861, 0.307),
            v(0.413 * s, 0.788, 0.021),
            0.312,
        );
    }
    let h = p.pivot(r, v(0., 0.832, 0.466), Joint::Head);
    p.piece(h, Ball, fur, v(0., 1.102, 0.614), v(1.121, 0.932, 0.942));
    p.piece(h, Ball, snow, v(0., 0.974, 0.869), v(0.873, 0.433, 0.674));
    p.piece(h, Ball, ice, v(0., 1.074, 1.031), v(0.321, 0.297, 0.368));
    for s in SIDES {
        rod(
            p,
            h,
            dark,
            v(0., 1.005, 1.208),
            v(0.068 * s, 0.961, 1.186),
            0.016,
        );
        rod(
            p,
            h,
            dark,
            v(0.068 * s, 0.961, 1.186),
            v(0.119 * s, 0.979, 1.17),
            0.016,
        );
    }
    p.piece(h, Orb, dark, v(0., 1.046, 1.229), v(0.167, 0.115, 0.111));
    for s in SIDES {
        let ear = p.pivot(h, v(s * 0.34, 1.371, 0.489), Joint::Tuft(s));
        let tip = v(s * 0.637, 1.972, 0.442);
        spike(p, ear, 0x23bcdc, v(s * 0.297, 1.28, 0.503), tip, 0.503);
        spike(
            p,
            ear,
            0x23efea,
            v(s * 0.326, 1.364, 0.58),
            tip + v(0., 0.016, 0.039),
            0.408,
        );
        spike(
            p,
            ear,
            snow,
            v(s * 0.358, 1.39, 0.691),
            v(s * 0.573, 1.821, 0.574),
            0.258,
        );
        spike(
            p,
            h,
            fur,
            v(s * 0.332, 1.106, 0.754),
            v(0.696 * s, 0.927, 0.81),
            0.466,
        );
        spike(
            p,
            h,
            snow,
            v(s * 0.29, 0.944, 0.91),
            v(0.634 * s, 0.811, 0.899),
            0.325,
        );
        let eye = p.group(
            h,
            v(s * 0.261, 1.233, 1.008),
            yaw(s * 0.455) * pitch(-0.277) * roll(-s * 0.403),
        );
        p.piece(eye, Ball, dark, Vec3::ZERO, v(0.207, 0.307, 0.132));
        p.piece(
            eye,
            Ball,
            0x148499,
            v(0., -0.043, 0.031),
            v(0.137, 0.143, 0.076),
        );
        p.piece(eye, Ball, snow, v(-0.018, 0.051, 0.053), Vec3::splat(0.067));
    }
    for s in SIDES {
        p.part(
            h,
            Ball,
            snow,
            v(0.257 * s, 1.389, 0.924),
            v(0.115, 0.062, 0.069),
            pitch(-0.65) * roll(s * 0.4),
        );
        spike(
            p,
            h,
            ice,
            v(0.414 * s, 1.361, 0.479),
            v(0.551 * s, 1.742, 0.404),
            0.247,
        );
    }
    p.part(
        h,
        Box,
        blue,
        v(0., 1.433, 0.877),
        v(0.226, 0.226, 0.074),
        pitch(-0.742) * roll(0.785),
    );
    p.part(
        h,
        Orb,
        AQUA | GLOW,
        v(0., 1.471, 0.912),
        v(0.183, 0.287, 0.157),
        pitch(-0.742),
    );
    let mut tail = r;
    let mut start = v(0., 0.65, -0.501);
    for (i, (end, d, c)) in [
        (v(0.073, 0.745, -0.833), 0.337, blue),
        (v(0.153, 0.943, -1.106), 0.493, fur),
        (v(0.191, 1.226, -1.262), 0.582, ice),
        (v(0.135, 1.792, -1.41), 0.538, snow),
    ]
    .into_iter()
    .enumerate()
    {
        tail = p.pivot(tail, start, Joint::Tail(i as f32));
        if i == 3 {
            spike(p, tail, c, start, end, d);
        } else {
            let delta = end - start;
            span(p, tail, Orb, c, start - delta * 0.51, end + delta * 0.53, d);
            spike(
                p,
                tail,
                if i == 2 { AQUA | GLOW } else { ice },
                start,
                end + v(0.163, 0.146, -0.141),
                d * 0.584,
            );
        }
        start = end;
    }
}
