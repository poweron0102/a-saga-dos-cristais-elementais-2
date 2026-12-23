use super::super::surfaces::{BASALT, MAGMA, WATER};
use super::*;

const COAL: u32 = 0x382533 | BASALT;
const LAVA: u32 = 0xf94717 | GLOW;
const EMBER: u32 = 0xff9a21 | GLOW;
const CRUST: u32 = 0xa62b22;

fn flame(p: &mut Painter, r: At, base: Vec3, dir: Vec3, d: f32) {
    let bend = base + dir * 0.58 + v(dir.x * 0.37, 0., 0.036);
    span(p, r, Orb, LAVA, base - dir * 0.15, bend + dir * 0.125, d);
    spike(
        p,
        r,
        0xffdb53 | GLOW,
        base + dir * 0.26,
        base + dir * 0.946 + v(-dir.x * 0.276, 0., 0.115),
        d * 0.58,
    );
    spike(
        p,
        r,
        EMBER,
        bend - dir * 0.268,
        base + dir * 1.241,
        d * 0.808,
    );
    spike(
        p,
        r,
        EMBER,
        base + Vec3::Z * d * 0.332,
        bend + v(0., 0.101, d * 0.232),
        d * 0.525,
    );
}

pub(super) fn ignara(p: &mut Painter, r: At) {
    let body = p.pivot(r, v(0., 0.78, 0.), Joint::Body);
    p.piece(
        body,
        Ball,
        CRUST,
        v(0., 0.764, -0.095),
        v(2.373, 1.326, 2.711),
    );
    p.piece(
        body,
        Ball,
        0xff5614 | MAGMA | GLOW,
        v(0., 1.007, -0.185),
        v(2.199, 0.975, 2.461),
    );
    // A pele incandescente aparece entre as placas sobrepostas.
    for row in -1..=1 {
        let k = row as f32;
        for col in -1..=1 {
            let s = col as f32;
            let plate = p.group(
                body,
                v(
                    0.681 * s,
                    1.426 - 0.152 * s.abs() - 0.086 * k.abs(),
                    k * 0.664 - 0.182,
                ),
                roll(-s * 0.455) * pitch(0.229 * k),
            );
            p.piece(plate, Orb, COAL, Vec3::ZERO, v(0.856, 0.395, 0.829));
            p.part(
                plate,
                Orb,
                0x603645 | BASALT,
                v(0., 0.084, -0.04),
                v(0.703, 0.357, 0.656),
                pitch(0.145),
            );
            for side in SIDES {
                rod(
                    p,
                    plate,
                    LAVA,
                    v(0., 0.269, -0.053),
                    v(side * 0.294, 0.176, side * 0.164),
                    0.074,
                );
            }
            spike(
                p,
                plate,
                COAL,
                v(0., 0.184, -0.101),
                v(s * 0.106, 0.572 - 0.152 * s.abs(), -0.369),
                0.38,
            );
        }
    }
    for s in SIDES {
        for e in SIDES {
            let z = e * 0.774 - 0.112;
            let foot = p.pivot(
                r,
                v(s * 0.802, 0.715, z),
                if e > 0. {
                    Joint::Leg(s)
                } else {
                    Joint::Hind(s)
                },
            );
            let elbow = v(s * 1.254, 0.466, z - e * 0.197);
            let wrist = v(s * 1.348, 0.204, z + 0.152);
            span(
                p,
                foot,
                Orb,
                CRUST,
                v(0.571 * s, 0.839, z),
                elbow + v(s * 0.246, -0.12, 0.),
                0.74,
            );
            p.piece(foot, Orb, COAL, elbow, v(0.717, 0.674, 0.74));
            rod(p, foot, LAVA, elbow, wrist, 0.523);
            p.piece(foot, Orb, COAL, wrist, v(0.682, 0.413, 0.682));
            for i in -1..=1 {
                let k = i as f32;
                spike(
                    p,
                    foot,
                    0xffac45,
                    wrist + v(0.171 * k, -0.014, 0.131),
                    wrist + v(0.313 * k + s * 0.15, -0.147, 0.551 - k.abs() * 0.085),
                    0.199,
                );
            }
        }
    }
    let h = p.pivot(body, v(0., 0.92, 0.702), Joint::Head);
    p.piece(
        h,
        Ball,
        0xcc3218,
        v(0., 1.031, 1.114),
        v(1.928, 1.169, 1.449),
    );
    let jaw = p.pivot(h, v(0., 0.768, 1.146), Joint::Jaw);
    p.piece(
        jaw,
        Orb,
        0xff9323,
        v(0., 0.706, 1.618),
        v(1.578, 0.444, 1.52),
    );
    p.piece(
        jaw,
        Ball,
        0x421327,
        v(0., 0.842, 1.687),
        v(1.513, 0.266, 1.423),
    );
    p.piece(jaw, Ball, LAVA, v(0., 0.949, 1.697), v(0.959, 0.106, 1.103));
    p.piece(
        h,
        Orb,
        0xf54a19,
        v(0., 1.085, 1.731),
        v(1.522, 0.614, 1.353),
    );
    for s in SIDES {
        let eye = p.group(
            h,
            v(0.526 * s, 1.326, 1.688),
            yaw(s * 0.488) * pitch(-0.405) * roll(s * 0.445),
        );
        p.piece(eye, Ball, 0x55172a, Vec3::ZERO, v(0.621, 0.401, 0.244));
        p.piece(eye, Ball, EMBER, v(0., 0.004, 0.082), v(0.45, 0.291, 0.19));
        p.piece(
            eye,
            Ball,
            0x36132a,
            v(-s * 0.039, 0., 0.175),
            v(0.086, 0.263, 0.057),
        );
        p.piece(
            eye,
            Ball,
            0xffface | GLOW,
            v(0.024, 0.083, 0.193),
            Vec3::splat(0.058),
        );
        p.part(
            h,
            Orb,
            0x892137,
            v(0.493 * s, 1.53, 1.471),
            v(1.081, 0.262, 0.517),
            roll(s * 0.472),
        );
        flame(
            p,
            h,
            v(s * 0.658, 1.555, 1.378),
            v(s * 0.546, 0.465, -0.46),
            0.41,
        );
        p.part(
            h,
            Orb,
            0x661828,
            v(0.266 * s, 1.231, 2.253),
            v(0.112, 0.099, 0.195),
            roll(-s * 0.449),
        );
        for k in [0., 1.] {
            spike(
                p,
                h,
                0xffdc91,
                v(s * (0.395 + 0.196 * k), 0.977, 2.167 - 0.239 * k),
                v(s * (0.439 + 0.192 * k), 0.736, 2.192 - 0.197 * k),
                0.181,
            );
            spike(
                p,
                h,
                COAL,
                v(s * 0.75, 1.031 + k * 0.226, 1.243),
                v(s * (1.286 - 0.103 * k), 1.367 + 0.302 * k, 0.872),
                0.457,
            );
        }
    }
    let crown = p.pivot(h, v(0., 1.526, 1.042), Joint::Tuft(1.));
    p.piece(
        crown,
        Column,
        0x9b2622,
        v(0., 1.604, 1.023),
        v(1.211, 0.266, 0.979),
    );
    p.piece(
        crown,
        Column,
        0xffb930 | GLOW,
        v(0., 1.717, 1.023),
        v(1.242, 0.146, 1.039),
    );
    for k in 0..7 {
        let a = k as f32 * 2. * PI / 7.;
        flame(
            p,
            crown,
            v(0.451 * a.sin(), 1.75, 1.023 + 0.364 * a.cos()),
            v(
                0.314 * a.sin(),
                if k == 0 { 0.78 } else { 0.512 },
                -0.15 + 0.199 * a.cos(),
            ),
            0.366,
        );
    }
    p.part(
        crown,
        Box,
        LAVA,
        v(0., 1.766, 1.548),
        v(0.222, 0.222, 0.1),
        roll(0.785),
    );
    let vent = p.pivot(body, v(0., 0.51, 1.117), Joint::Vent);
    p.piece(
        vent,
        Ball,
        MAGMA | EMBER,
        v(0., 0.461, 1.273),
        v(0.883, 0.372, 0.614),
    );
    p.halo(vent, ORANGE, v(0., 0.46, 1.562), 0.813);
    let mut tail = body;
    let mut start = v(0., 0.764, -0.918);
    for (i, (end, d)) in [
        (v(0.051, 0.644, -1.46), 1.052),
        (v(0.223, 0.579, -1.948), 0.85),
        (v(0.487, 0.631, -2.364), 0.628),
        (v(0.86, 1.01, -2.688), 0.485),
        (v(1.394, 1.482, -2.867), 0.352),
    ]
    .into_iter()
    .enumerate()
    {
        tail = p.pivot(tail, start, Joint::Tail(i as f32));
        let dir = end - start;
        span(p, tail, Orb, COAL, start - dir * 0.33, end + dir * 0.277, d);
        span(
            p,
            tail,
            Column,
            LAVA,
            start + dir * 0.716,
            start + dir * 0.892,
            d * 0.969,
        );
        spike(
            p,
            tail,
            CRUST,
            start.lerp(end, 0.521) + Vec3::Y * d * 0.266,
            end + Vec3::Y * d * 0.832,
            d * 0.421,
        );
        start = end;
    }
    flame(p, tail, start, v(0.476, 0.409, -0.011), 0.378);
}

const DEEP: u32 = 0x163763;
const SEA: u32 = 0x287cb2;
const FOAM: u32 = 0x99fdf6;
const FIN: u32 = 0x38ddec | GLOW;

fn whirlpool(p: &mut Painter, r: At) {
    let swirl = p.pivot(r, Vec3::ZERO, Joint::Spin(-0.477));
    p.piece(
        swirl,
        Tube,
        0x146399 | WATER,
        v(0., 0.034, 0.),
        v(4.129, 0.151, 4.129),
    );
    for i in 0..3 {
        let t = i as f32;
        let d = 4.15 - t * 0.935;
        p.piece(
            swirl,
            Tube,
            0x29aace | WATER,
            v(0., 0.051 + 0.046 * t, 0.),
            v(d, 0.104, d),
        );
        p.piece(
            swirl,
            Tube,
            0x175284 | WATER,
            v(0., 0.065 + 0.046 * t, 0.),
            v(d - 0.494, 0.126, d - 0.494),
        );
        for k in 0..9 {
            let a = (k as f32 + t * 0.292) * PI / 4.5;
            let lip = p.group(swirl, v(0., 0.146 + 0.058 * t, 0.), yaw(a));
            p.part(
                lip,
                Ball,
                if k % 3 == 0 { FOAM } else { 0x54d9df },
                v(0., 0., d * 0.458),
                v(d * 0.307, 0.119, 0.207),
                yaw(0.238),
            );
        }
    }
    // Dois arcos emergem do redemoinho, com as pontas submersas.
    for s in SIDES {
        let coil = p.group(r, v(1.364 * s, 0., -0.102 * s), yaw(s * 0.354));
        for i in -2..=2 {
            let a = i as f32 * 0.544;
            let scale = p.group(
                coil,
                v(0., a.cos() * 0.969 - 0.486, a.sin() * 1.19),
                pitch(a),
            );
            p.piece(scale, Ball, SEA, Vec3::ZERO, v(0.863, 0.872, 1.234));
            p.piece(scale, Orb, DEEP, v(0., 0.16, 0.), v(0.724, 0.606, 0.852));
            spike(
                p,
                scale,
                FIN,
                v(0., 0.384, 0.),
                v(0.171 * s, 0.666, -0.246),
                0.325,
            );
        }
    }
}

pub(super) fn mare(p: &mut Painter, r: At) {
    whirlpool(p, r);
    let mut neck = r;
    // O primeiro pivô fica acima da água para o focinho tocar a superfície na queda.
    p.part(
        r,
        Ball,
        SEA,
        v(0., 0.625, -0.286),
        v(1.371, 1.894, 1.391),
        pitch(-0.411),
    );
    p.part(
        r,
        Ball,
        0x74dfe4,
        v(0., 0.597, 0.131),
        v(1.095, 1.818, 0.776),
        pitch(-0.411),
    );
    let mut base = v(0., 1.267, -0.535);
    for (i, (y, z, d)) in [
        (1.933, -0.813, 1.258),
        (2.554, -0.949, 1.137),
        (3.096, -0.787, 1.076),
        (3.562, -0.381, 1.026),
        (3.872, 0.138, 1.136),
    ]
    .into_iter()
    .enumerate()
    {
        let tip = v(0., y, z);
        let axis = tip - base;
        neck = p.pivot(neck, base, Joint::Neck(i as f32));
        let ring = p.group(neck, base.lerp(tip, 0.5), pitch(axis.z.atan2(axis.y)));
        p.piece(ring, Ball, SEA, Vec3::ZERO, v(d, axis.length() + 0.691, d));
        p.piece(
            ring,
            Orb,
            0x74dfe4,
            v(0., 0., d * 0.331),
            v(d * 0.791, axis.length() + 0.421, d * 0.478),
        );
        for s in SIDES {
            for j in [0., 1.] {
                p.part(
                    ring,
                    Orb,
                    if j == 0. { DEEP } else { FIN },
                    v(s * d * 0.471, 0.109 - j * 0.173, 0.),
                    v(0.102, 0.168, 0.328),
                    pitch(-0.346),
                );
            }
        }
        spike(
            p,
            ring,
            DEEP,
            v(0., 0., -d * 0.338),
            v(0., 0.55, -d * 0.912),
            0.44,
        );
        spike(
            p,
            ring,
            FIN,
            v(0., 0.156, -d * 0.508),
            v(0., 0.634, -d * 0.932),
            0.397,
        );
        base = tip;
    }
    let h = p.pivot(neck, base, Joint::Head);
    p.piece(h, Ball, SEA, v(0., 3.966, 0.367), v(1.764, 1.452, 1.781));
    let jaw = p.pivot(h, v(0., 3.68, 0.683), Joint::Jaw);
    p.piece(
        jaw,
        Ball,
        0x67d6dc,
        v(0., 3.53, 1.19),
        v(1.25, 0.532, 1.852),
    );
    p.piece(jaw, Ball, DEEP, v(0., 3.698, 1.209), v(1.228, 0.294, 1.832));
    p.piece(jaw, Ball, FIN, v(0., 3.795, 1.239), v(0.775, 0.152, 1.228));
    p.piece(h, Ball, SEA, v(0., 3.965, 1.205), v(1.272, 0.697, 1.949));
    p.part(
        h,
        Orb,
        0x439fcc,
        v(0., 4.202, 1.29),
        v(0.588, 0.373, 1.292),
        pitch(0.195),
    );
    p.piece(
        h,
        Ball,
        0x349acc,
        v(0., 3.931, 1.821),
        v(1.213, 0.654, 0.872),
    );
    for s in SIDES {
        p.part(
            h,
            Ball,
            DEEP,
            v(s * 0.269, 4.099, 2.129),
            v(0.124, 0.141, 0.164),
            roll(-s * 0.445),
        );
        let eye = p.group(
            h,
            v(s * 0.538, 4.202, 0.971),
            yaw(s * 0.724) * pitch(-0.343) * roll(s * 0.395),
        );
        p.part(
            h,
            Orb,
            0x296a9a,
            v(0.553 * s, 4.37, 0.856),
            v(0.749, 0.228, 0.52),
            roll(s * 0.47),
        );
        p.piece(eye, Ball, DEEP, Vec3::ZERO, v(0.699, 0.406, 0.284));
        p.piece(eye, Ball, FIN, v(0., 0., 0.117), v(0.408, 0.245, 0.19));
        p.piece(
            eye,
            Ball,
            0xf8ffff | GLOW,
            v(-s * 0.054, 0.044, 0.189),
            v(0.114, 0.164, 0.067),
        );
        spike(
            p,
            h,
            DEEP,
            v(s * 0.381, 4.389, 0.715),
            v(s * 0.861, 5.279, -0.621),
            0.519,
        );
        spike(
            p,
            h,
            FIN,
            v(s * 0.499, 4.609, 0.456),
            v(s * 0.861, 5.31, -0.648),
            0.381,
        );
        for k in [0., 1., 2.] {
            spike(
                p,
                h,
                FOAM,
                v(s * (0.406 + 0.058 * k), 3.827, 1.873 - 0.303 * k),
                v(s * (0.394 + 0.072 * k), 3.536 + 0.06 * k, 1.849 - 0.305 * k),
                0.157,
            );
        }
        let fin = p.pivot(h, v(s * 0.667, 3.945, 0.428), Joint::Tuft(s));
        for i in -1..=1 {
            let k = i as f32;
            let blade = p.group(
                fin,
                v(0.617 * s, 3.976 + k * 0.224, 0.343),
                roll(-s * (1.566 - k * 0.574)) * pitch(-0.58),
            );
            p.piece(blade, Wedge, DEEP, v(0., 0.51, 0.), v(0.856, 1.192, 0.193));
            p.piece(
                blade,
                Wedge,
                0x55d0db,
                v(0., 0.476, -0.045),
                v(0.704, 1.064, 0.187),
            );
            p.piece(
                blade,
                Wedge,
                FIN,
                v(0., 0.495, 0.055),
                v(0.714, 1.04, 0.211),
            );
            p.piece(
                blade,
                Ball,
                FOAM,
                v(0., 0.534, 0.137),
                v(0.148, 0.361, 0.094),
            );
        }
    }
    p.part(
        h,
        Orb,
        FIN,
        v(0., 4.528, 0.809),
        v(0.327, 0.569, 0.344),
        pitch(-0.523),
    );
}

const PEARL: u32 = 0xf0fff5;
const MINT: u32 = 0x9fead9;
const TEAL: u32 = 0x298d92;
const SUN: u32 = 0xffc954;

/// Pena afilada, larga no plano da asa e fina na borda.
fn feather(p: &mut Painter, at: At, c: u32, root: Vec3, tip: Vec3, width: f32) {
    let delta = tip - root;
    let axis = delta.normalize();
    // A largura segue a horizontal, perpendicular à haste.
    let across = axis.cross(Vec3::Y).normalize();
    let basis = Quat::from_mat3(&Mat3::from_cols(across, axis, across.cross(axis)));
    let feather = p.group(at, root, basis);
    let len = delta.length();
    p.piece(
        feather,
        Ball,
        c,
        v(0., 0.296 * len, 0.),
        v(width, len * 0.841, 0.181),
    );
    p.piece(
        feather,
        Wedge,
        c,
        v(0., len * 0.688, 0.),
        v(width * 0.926, len * 0.633, 0.114),
    );
}

fn wing(p: &mut Painter, body: At, s: f32) {
    let wing = p.pivot(body, v(s * 0.399, 1.902, 0.027), Joint::Wing(s));
    let wrist = v(s * 1.588, 2.111, 0.219);
    let tip = p.pivot(wing, wrist, Joint::WingTip(s));
    span(
        p,
        tip,
        Ball,
        PEARL,
        wrist - v(s * 0.096, 0.042, 0.),
        v(s * 2.612, 2.636, 0.395),
        0.357,
    );
    span(
        p,
        wing,
        Ball,
        PEARL,
        v(0.112 * s, 1.832, -0.078),
        wrist + v(s * 0.343, 0.011, 0.079),
        0.594,
    );
    for i in 0..6 {
        let k = i as f32;
        let x = 0.52 + 0.178 * k;
        let root = v(x * s, 1.934 + 0.027 * k, 0.025);
        let end = v(
            (x + 0.31 + 0.057 * k) * s,
            1.64 + 0.046 * k,
            -1.165 - 0.113 * k + 0.038 * k * k,
        );
        feather(
            p,
            wing,
            if i % 2 == 0 { 0x63c9bb } else { 0x4ebbae },
            root,
            end,
            0.471,
        );
        feather(
            p,
            wing,
            PEARL,
            root + Vec3::Y * 0.108,
            root.lerp(end, 0.783) + Vec3::Y * 0.138,
            0.413,
        );
    }
    for i in 0..6 {
        let k = i as f32;
        let root = wrist + v(0.072 * k * s, 0.043 * k, -0.135 + 0.045 * k);
        let end = v(
            s * (2.11 + 0.313 * k - 0.022 * k * k),
            1.882 + 0.19 * k,
            -1.311 + 0.152 * k + 0.034 * k * k,
        );
        feather(
            p,
            tip,
            if i < 2 { TEAL } else { 0x72cfbe },
            root,
            end,
            0.486,
        );
        feather(
            p,
            tip,
            if i < 3 { MINT } else { PEARL },
            root + Vec3::Y * 0.063,
            root.lerp(end, 0.819) + Vec3::Y * 0.113,
            0.423,
        );
        feather(
            p,
            tip,
            PEARL,
            root + Vec3::Y * 0.109,
            root.lerp(end, 0.51) + Vec3::Y * 0.161,
            0.343,
        );
        if i > 1 {
            span(
                p,
                tip,
                Orb,
                0xb0fff3 | GLOW,
                root.lerp(end, 0.649) + Vec3::Y * 0.159,
                root.lerp(end, 0.898) + Vec3::Y * 0.072,
                0.063,
            );
        }
    }
    for (at, a, b) in [
        (
            wing,
            v(s * 0.382, 2.055, 0.296),
            wrist + v(0., 0.156, 0.214),
        ),
        (tip, wrist + v(0., 0.156, 0.214), v(s * 2.434, 2.603, 0.449)),
    ] {
        rod(p, at, SUN, a, b, 0.092);
    }
    p.piece(
        tip,
        Orb,
        GOLD,
        wrist + v(0., 0.18, 0.139),
        v(0.461, 0.421, 0.441),
    );
    p.piece(
        tip,
        Orb,
        AQUA | GLOW,
        wrist + v(0., 0.274, 0.206),
        v(0.337, 0.317, 0.32),
    );
}

pub(super) fn zefira(p: &mut Painter, r: At) {
    let body = p.pivot(r, v(0., 1.81, 0.), Joint::Float(1.));
    p.part(
        body,
        Ball,
        MINT,
        v(0., 1.853, -0.134),
        v(1.131, 1.078, 1.833),
        pitch(-0.226),
    );
    p.piece(
        body,
        Ball,
        PEARL,
        v(0., 1.963, 0.333),
        v(1.116, 1.25, 1.029),
    );
    for s in SIDES {
        wing(p, body, s);
        let foot = p.pivot(body, v(s * 0.292, 1.594, 0.04), Joint::Leg(s));
        let ankle = v(s * 0.324, 1.052, -0.148);
        p.part(
            foot,
            Ball,
            MINT,
            v(s * 0.297, 1.426, -0.019),
            v(0.409, 0.601, 0.487),
            pitch(0.247),
        );
        rod(p, foot, GOLD, v(s * 0.298, 1.397, 0.), ankle, 0.164);
        for i in -1..=1 {
            let k = i as f32;
            let toe = ankle + v(k * 0.146, -0.085, 0.253 - k.abs() * 0.068);
            rod(p, foot, SUN, ankle, toe, 0.086);
            spike(p, foot, DEEP, toe, toe + v(k * 0.03, -0.15, 0.043), 0.098);
        }
        for i in 0..3 {
            let k = i as f32;
            spike(
                p,
                body,
                if i == 0 { MINT } else { PEARL },
                v(s * 0.286, 2.087 + 0.139 * k, 0.524),
                v(
                    s * (0.463 + 0.092 * k),
                    1.552 + 0.236 * k,
                    0.543 - 0.126 * k,
                ),
                0.382,
            );
        }
    }
    for i in 0..3 {
        let k = i as f32;
        for s in SIDES {
            let root = v(0.147 * s, 2.308 - 0.059 * k, -0.249 - 0.17 * k);
            feather(
                p,
                body,
                if i % 2 == 0 { PEARL } else { 0x63cbbb },
                root,
                root + v(0.204 * s, -0.136, -0.57),
                0.314,
            );
        }
    }
    p.piece(body, Tube, SUN, v(0., 2.185, 0.351), v(1.015, 0.112, 0.975));
    p.gem(body, AQUA, v(0., 2.118, 0.856), 0.257);
    let h = p.pivot(body, v(0., 2.209, 0.34), Joint::Head);
    p.piece(h, Ball, PEARL, v(0., 2.581, 0.486), v(1.252, 1.131, 1.326));
    for s in SIDES {
        let eye = p.group(
            h,
            v(s * 0.389, 2.683, 0.944),
            yaw(s * 0.714) * pitch(-0.219) * roll(0.503 * s),
        );
        p.piece(eye, Ball, TEAL, Vec3::ZERO, v(0.614, 0.375, 0.183));
        p.piece(
            eye,
            Ball,
            DEEP,
            v(-s * 0.033, 0., 0.036),
            v(0.441, 0.284, 0.152),
        );
        p.piece(
            eye,
            Ball,
            AQUA | GLOW,
            v(-s * 0.047, 0.008, 0.11),
            v(0.237, 0.211, 0.085),
        );
        p.piece(
            eye,
            Ball,
            PEARL,
            v(-s * 0.085, 0.033, 0.146),
            Vec3::splat(0.093),
        );
        let crest = p.pivot(h, v(s * 0.363, 2.711, 0.443), Joint::Tuft(s));
        for k in [0., 1., 2.] {
            let base = v(s * 0.373, 2.473 + 0.186 * k, 0.442);
            let end = v(
                s * (0.967 - 0.079 * k),
                2.998 + 0.296 * k,
                -0.419 - 0.048 * k,
            );
            spike(
                p,
                crest,
                if k == 1. { MINT } else { PEARL },
                base,
                end,
                0.416,
            );
            spike(
                p,
                crest,
                if k == 1. { TEAL } else { MINT },
                base + v(0.064 * s, 0.014, -0.095),
                end + v(0.087 * s, 0.14, -0.114),
                0.349,
            );
        }
    }
    p.part(
        h,
        Box,
        SUN,
        v(0., 2.982, 0.936),
        v(0.234, 0.234, 0.065),
        pitch(-0.712) * roll(0.785),
    );
    p.part(
        h,
        Orb,
        AQUA | GLOW,
        v(0., 3.018, 0.978),
        v(0.161, 0.213, 0.099),
        pitch(-0.712),
    );
    spike(p, h, PEARL, v(0., 2.93, 0.481), v(0., 3.444, -0.334), 0.464);
    p.piece(h, Orb, 0xb06b33, v(0., 2.423, 1.137), v(0.484, 0.23, 0.556));
    p.piece(h, Orb, SUN, v(0., 2.549, 1.187), v(0.539, 0.367, 0.701));
    spike(p, h, SUN, v(0., 2.564, 1.365), v(0., 2.258, 1.579), 0.316);
    // Três fitas com pontas em forma de olho, articuladas em conjunto.
    let mut tail = body;
    let mut a = v(0., 1.736, -0.681);
    for (i, b) in [
        v(0., 1.493, -1.356),
        v(0., 1.247, -2.017),
        v(0., 1.276, -2.622),
        v(0., 1.419, -3.316),
    ]
    .into_iter()
    .enumerate()
    {
        tail = p.pivot(tail, a, Joint::Tail(i as f32));
        for s in [-1., 0., 1.] {
            let k = i as f32;
            let spread = |t: f32| {
                v(
                    s * (0.167 + 0.229 * t),
                    s.abs() * 0.041 * t,
                    s.abs() * 0.098 * t,
                )
            };
            let start = a + spread(k);
            let end = b + spread(k + 1.);
            let color = if s == 0. { PEARL } else { MINT };
            let d = end - start;
            feather(p, tail, color, start - d * 0.139, end + d * 0.424, 0.414);
            rod(
                p,
                tail,
                if s == 0. { GOLD } else { TEAL },
                start + Vec3::Y * 0.085,
                end + Vec3::Y * 0.085,
                0.044,
            );
            if i == 3 {
                let jewel = p.group(tail, end, pitch(0.296));
                p.piece(jewel, Orb, TEAL, Vec3::ZERO, v(0.418, 0.232, 0.826));
                p.piece(jewel, Orb, SUN, v(0., 0.074, 0.), v(0.306, 0.188, 0.57));
                p.piece(
                    jewel,
                    Orb,
                    AQUA | GLOW,
                    v(0., 0.131, 0.),
                    v(0.186, 0.13, 0.362),
                );
                p.piece(jewel, Orb, MINT, v(0., -0.082, 0.), v(0.304, 0.152, 0.541));
            }
        }
        a = b;
    }
}
