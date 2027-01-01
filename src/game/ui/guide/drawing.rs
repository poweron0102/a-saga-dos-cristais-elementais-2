//! O desenho do aparelho, que responde ao de verdade: botão afunda e acende, alavanca
//! anda, gatilho desce o quanto se aperta. Os corpos saem de `tools/controles.py`, e os
//! lugares daqui são os pontos deles.
use super::{super::*, table::Command};
use crate::game::{
    lang::t,
    prologue::view::{
        glyphs::{Key, Knob, SHEET, cut},
        widgets::Brush,
    },
};

/// O corpo de um controle, em pontos do desenho dele.
pub struct Body {
    file: &'static str,
    size: Vec2,
    /// O botão de baixo, o da direita, o da esquerda e o de cima, e o raio deles.
    faces: [Vec2; 4],
    face: f32,
    /// O meio do direcional e metade do comprimento dele.
    cross: (Vec2, f32),
    /// Os dois botões do meio, e a altura do desenho deles.
    small: ([Vec2; 2], f32),
    sticks: [Vec2; 2],
    /// Raio da alavanca.
    stick: f32,
    /// O botão de ombro da esquerda: canto e tamanho. O outro é o espelho.
    shoulder: (Vec2, Vec2),
}

const fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

const XBOX: Body = Body {
    file: "xbox",
    size: at(1162., 764.),
    faces: [
        at(886., 321.),
        at(968., 240.),
        at(805., 240.),
        at(886., 160.5),
    ],
    face: 42.,
    cross: (at(426., 431.), 92.),
    small: ([at(493.5, 241.5), at(667., 241.5)], 66.),
    sticks: [at(269.5, 240.), at(732., 421.5)],
    stick: 62.,
    shoulder: (at(182., 11.), at(238., 78.)),
};
const SONY: Body = Body {
    file: "playstation",
    size: at(1147., 741.),
    faces: [
        at(929.5, 312.5),
        at(1014., 226.),
        at(846., 226.),
        at(929.5, 140.),
    ],
    face: 42.,
    cross: (at(219., 226.), 106.),
    small: ([at(310.5, 98.), at(835.5, 98.)], 92.),
    sticks: [at(395.5, 385.), at(752., 385.)],
    stick: 59.,
    shoulder: (at(176., 7.), at(116., 45.)),
};
const NINTENDO: Body = Body {
    file: "nintendo",
    size: at(1129., 730.),
    faces: [
        at(878., 325.),
        at(960., 243.),
        at(794.5, 243.),
        at(878., 163.5),
    ],
    face: 46.,
    cross: (at(403.5, 407.5), 90.),
    small: ([at(480.5, 243.), at(647.5, 243.)], 66.),
    sticks: [at(252.5, 239.), at(721.5, 410.)],
    stick: 64.,
    shoulder: (at(139., 11.), at(249., 91.)),
};

impl Body {
    /// O meio do desenho na tela, e a largura dele.
    pub const MIDDLE: Vec2 = at(640., 394.);
    const WIDE: f32 = 540.;

    fn of(gear: Gear) -> &'static Self {
        match gear {
            Gear::Sony => &SONY,
            Gear::Nintendo => &NINTENDO,
            _ => &XBOX,
        }
    }
    fn zoom(&self) -> f32 {
        Self::WIDE / self.size.x
    }
    /// Do desenho para a tela.
    fn put(&self, p: Vec2) -> Vec2 {
        Self::MIDDLE + (p - self.size / 2.) * self.zoom()
    }
    /// O meio do botão de ombro de um lado.
    fn bumper(&self, right: bool) -> Vec2 {
        let p = self.shoulder.0 + self.shoulder.1 / 2.;
        if right { at(self.size.x - p.x, p.y) } else { p }
    }
}

/// Onde um botão está na tela.
pub fn spot(gear: Gear, b: Knob) -> Option<Vec2> {
    let body = Body::of(gear);
    let (cross, arm) = body.cross;
    let lift = Vec2::Y * TRIGGER.y * 0.62;
    let p = match b.on(gear) {
        Knob::A => body.faces[0],
        Knob::B => body.faces[1],
        Knob::X => body.faces[2],
        Knob::Y => body.faces[3],
        Knob::Lb => body.bumper(false),
        Knob::Rb => body.bumper(true),
        Knob::Lt => body.bumper(false) - lift,
        Knob::Rt => body.bumper(true) - lift,
        Knob::Up => cross - Vec2::Y * arm * 0.7,
        Knob::Down => cross + Vec2::Y * arm * 0.7,
        Knob::West | Knob::Side => cross - Vec2::X * arm * 0.7,
        Knob::East => cross + Vec2::X * arm * 0.7,
        Knob::Cross | Knob::Tall => cross,
        Knob::Select => body.small.0[0],
        Knob::Start => body.small.0[1],
        Knob::LeftStick | Knob::LeftPress => body.sticks[0],
        Knob::RightStick | Knob::RightPress => body.sticks[1],
        Knob::Ok | Knob::Back => return None,
    };
    Some(body.put(p))
}

/// Tamanho do gatilho, em pontos do desenho.
const TRIGGER: Vec2 = Vec2::new(178., 113.);
/// Quanto a alavanca e o gatilho andam, também em pontos do desenho.
const TILT: f32 = 24.;
const PULL: f32 = 30.;
/// Aceso: a cor do desenho multiplicada.
const LIT: Color = Color::srgb(1.75, 1.6, 1.25);

/// Uma peça que se mexe.
struct Part {
    what: What,
    e: Entity,
    /// O clarão embaixo dela.
    halo: Option<Entity>,
    k: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum What {
    /// Botão que afunda. Um braço do direcional só aparece aceso.
    Press(Knob),
    Arm(Knob),
    Shoulder(Knob),
    Trigger(Knob),
    Stick(bool),
    /// Tecla do teclado ou botão do mouse, com a cor de quando está solta.
    Cap(Key, u32),
    Click(Key),
}

pub struct Device {
    pub pad: bool,
    gear: Gear,
    parts: Vec<Part>,
    /// O que está apertado agora.
    down: Vec<Knob>,
    typed: Vec<Key>,
}

/// As teclas do desenho: o nome, onde começa, a fileira e a largura.
const BOARD: [(&str, f32, f32, f32); 31] = [
    ("Esc", 0., 0., 54.),
    ("1", 70., 0., 42.),
    ("2", 117., 0., 42.),
    ("3", 164., 0., 42.),
    ("4", 211., 0., 42.),
    ("5", 258., 0., 42.),
    ("6", 305., 0., 42.),
    ("Tab", 0., 1., 66.),
    ("Q", 71., 1., 42.),
    ("W", 118., 1., 42.),
    ("E", 165., 1., 42.),
    ("R", 212., 1., 42.),
    ("T", 259., 1., 42.),
    ("A", 83., 2., 42.),
    ("S", 130., 2., 42.),
    ("D", 177., 2., 42.),
    ("F", 224., 2., 42.),
    ("G", 271., 2., 42.),
    ("H", 318., 2., 42.),
    ("J", 365., 2., 42.),
    ("K", 412., 2., 42.),
    ("Z", 105., 3., 42.),
    ("X", 152., 3., 42.),
    ("C", 199., 3., 42.),
    ("V", 246., 3., 42.),
    ("B", 293., 3., 42.),
    ("Enter", 340., 3., 114.),
    ("", 0., 2., 78.),
    ("", 0., 3., 100.),
    ("Espaço", 105., 4., 230.),
    ("Setas", 340., 4., 114.),
];

/// As teclas de verdade de uma tecla do desenho.
pub fn typed(key: Key) -> Option<Vec<KeyCode>> {
    use KeyCode::*;
    let Key::Cap(name) = key else {
        return matches!(key, Key::Left | Key::Right | Key::Point).then(Vec::new);
    };
    if name == t!("tecla.espaco") {
        return Some(vec![Space]);
    }
    Some(match name {
        "Espaço" => vec![Space],
        "Setas" => vec![ArrowUp, ArrowDown, ArrowLeft, ArrowRight],
        "WASD" => vec![KeyW, KeyA, KeyS, KeyD],
        "Esc" => vec![Escape],
        "Tab" => vec![Tab],
        "Enter" => vec![Enter],
        "1" => vec![Digit1],
        "2" => vec![Digit2],
        "3" => vec![Digit3],
        "4" => vec![Digit4],
        "Q" => vec![KeyQ],
        "W" => vec![KeyW],
        "E" => vec![KeyE],
        "R" => vec![KeyR],
        "T" => vec![KeyT],
        "A" => vec![KeyA],
        "S" => vec![KeyS],
        "D" => vec![KeyD],
        "F" => vec![KeyF],
        "G" => vec![KeyG],
        "H" => vec![KeyH],
        "J" => vec![KeyJ],
        "K" => vec![KeyK],
        "Z" => vec![KeyZ],
        "X" => vec![KeyX],
        "C" => vec![KeyC],
        "V" => vec![KeyV],
        "B" => vec![KeyB],
        _ => return None,
    })
}

/// O alto de um nó pelo meio e pelo tamanho.
fn around(p: Vec2, w: f32, h: f32) -> Node {
    rect(p.x - w / 2., p.y - h / 2., w, h)
}

impl Device {
    pub fn build(ui: &mut Ui, root: Entity, gear: Gear, all: &[Command]) -> Self {
        let mut d = Self {
            pad: gear.pad(),
            gear,
            parts: vec![],
            down: vec![],
            typed: vec![],
        };
        if d.pad {
            d.controller(ui, root);
        } else {
            d.keyboard(ui, root, all);
        }
        d
    }

    fn part(&mut self, what: What, e: Entity, halo: Option<Entity>) {
        self.parts.push(Part {
            what,
            e,
            halo,
            k: 0.,
        });
    }

    fn controller(&mut self, ui: &mut Ui, root: Entity) {
        let body = Body::of(self.gear);
        let z = body.zoom();
        let image = |ui: &Ui, name: &str| {
            ImageNode::new(ui.assets.load(format!("ui/controles/{name}.png")))
        };
        let put = |ui: &mut Ui, node: Node, image: ImageNode| {
            ui.cmd
                .spawn((ChildOf(root), node, image, Pickable::IGNORE))
                .id()
        };
        let halo = |ui: &mut Ui, p: Vec2, d: f32| {
            let mut pic = ImageNode::new(ui.assets.load("ui/hud/sombra.png"));
            pic.color = Color::NONE;
            put(ui, around(p, d, d), pic)
        };
        // Um chão claro embaixo, para o corpo escuro não sumir no fundo.
        let floor = halo(ui, Body::MIDDLE + Vec2::Y * 14., 1.);
        let mut node = around(Body::MIDDLE + Vec2::Y * 10., 760., 470.);
        node.border_radius = BorderRadius::MAX;
        let mut pic = ImageNode::new(ui.assets.load("ui/hud/sombra.png"));
        pic.color = color(0x4b6fc0).with_alpha(0.3);
        ui.cmd.entity(floor).insert((node, pic));
        // Os gatilhos ficam atrás do corpo e somem nele quando se aperta.
        for (right, b) in [(false, Knob::Lt), (true, Knob::Rt)] {
            let p = body.put(body.bumper(right) - Vec2::Y * TRIGGER.y * 0.42);
            let mut pic = image(ui, "gatilho");
            pic.flip_x = right;
            let e = put(ui, around(p, TRIGGER.x * z, TRIGGER.y * z), pic);
            self.part(What::Trigger(b), e, None);
        }
        let pic = image(ui, body.file);
        put(
            ui,
            around(Body::MIDDLE, body.size.x * z, body.size.y * z),
            pic,
        );
        for (right, b) in [(false, Knob::Lb), (true, Knob::Rb)] {
            let mut pic = image(ui, &format!("{}_ombro", body.file));
            pic.flip_x = right;
            pic.color = Color::NONE;
            let size = body.shoulder.1 * z;
            let e = put(
                ui,
                around(body.put(body.bumper(right)), size.x, size.y),
                pic,
            );
            self.part(What::Shoulder(b), e, None);
        }
        // Os desenhos da folha têm 64 de altura, e o botão redondo ocupa 57 deles.
        let glyph = |ui: &mut Ui, b: Knob, p: Vec2, tall: f32| {
            let cell = cut(b, self.gear);
            let pic = ImageNode {
                rect: Some(cell),
                ..ImageNode::new(ui.assets.load(SHEET))
            };
            let h = tall * z * 64. / 57.;
            put(ui, around(body.put(p), h * cell.width() / 64., h), pic)
        };
        let (cross, arm) = body.cross;
        let mut parts = vec![];
        glyph(ui, Knob::Cross, cross, arm * 2.);
        // Cada braço aceso é um pedaço do desenho do lado dele, e dois podem acender.
        for (b, x, y) in [
            (Knob::Up, 21., 0.),
            (Knob::Down, 21., 41.),
            (Knob::West, 0., 20.5),
            (Knob::East, 41., 20.5),
        ] {
            let cell = cut(b, self.gear);
            let from = cell.min + at(x, y);
            let (w, h) = if x == 21. { (22., 23.) } else { (23., 23.) };
            let unit = arm * 2. * z / 57.;
            let p = body.put(cross) + (at(x + w / 2., y + h / 2.) - 32.) * unit;
            let pic = ImageNode {
                rect: Some(Rect::from_corners(from, from + at(w, h))),
                color: Color::NONE,
                ..ImageNode::new(ui.assets.load(SHEET))
            };
            let e = put(ui, around(p, w * unit, h * unit), pic);
            parts.push((What::Arm(b), e, None));
        }
        for (i, b) in [Knob::A, Knob::B, Knob::X, Knob::Y].into_iter().enumerate() {
            let p = body.faces[i];
            let lit = halo(ui, body.put(p), body.face * 5. * z);
            let e = glyph(ui, b, p, body.face * 2.);
            parts.push((What::Press(b), e, Some(lit)));
        }
        for (i, b) in [Knob::Select, Knob::Start].into_iter().enumerate() {
            let p = body.small.0[i];
            let lit = halo(ui, body.put(p), 150. * z);
            let e = glyph(ui, b, p, body.small.1);
            parts.push((What::Press(b), e, Some(lit)));
        }
        for right in [false, true] {
            let p = body.put(body.sticks[usize::from(right)]);
            let lit = halo(ui, p, body.stick * 5. * z);
            let pic = image(ui, "alavanca");
            let d = body.stick * 2. * z * 160. / 140.;
            let e = put(ui, around(p, d, d), pic);
            parts.push((What::Stick(right), e, Some(lit)));
        }
        for (what, e, halo) in parts {
            self.part(what, e, halo);
        }
    }

    fn keyboard(&mut self, ui: &mut Ui, root: Entity, all: &[Command]) {
        const PITCH: f32 = 49.;
        let corner = Body::MIDDLE + at(-292., -118.);
        let tray = around(corner + at(227., 2. * PITCH + 22.), 490., 5. * PITCH + 22.);
        ui.slab(root, tray, "placa");
        let used: Vec<Vec<KeyCode>> = all
            .iter()
            .flat_map(|c| &c.keys)
            .filter_map(|k| typed(*k))
            .collect();
        for (name, x, line, w) in BOARD {
            let codes = typed(Key::Cap(name)).unwrap_or_default();
            let on = used.iter().flatten().any(|c| codes.contains(c));
            let (face, side, ink) = if on {
                (CREAM, 0xb98d4c, NAVY)
            } else {
                (0x33415e, 0x1c2740, 0x71819f)
            };
            let p = corner + at(x, line * PITCH);
            let mut node = rect(p.x, p.y, w, 43.);
            node.border_radius = BorderRadius::all(px(9));
            ui.panel(root, node, side, 1.);
            let node = Node {
                border_radius: BorderRadius::all(px(8)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..rect(p.x, p.y, w, 38.)
            };
            let top = ui.panel(root, node, face, 1.);
            let label = match name {
                "Espaço" => t!("tecla.espaco"),
                "Setas" => t!("tecla.setas"),
                name => name,
            };
            let size = if label.chars().count() > 1 { 14. } else { 18. };
            let e = ui.label(top, 0., 0., label, size, ink);
            let font = ui.font(16.).with_font_size(size);
            ui.cmd.entity(e).insert((Node::default(), font));
            if !name.is_empty() {
                self.part(What::Cap(Key::Cap(name), face), top, None);
            }
        }
        // ---------- mouse ----------
        let p = corner + at(530., 2. * PITCH + 20.);
        let (w, h) = (104., 149.);
        for (name, what) in [
            ("mouse", None),
            ("mouse_aceso", Some(Key::Left)),
            ("mouse_aceso", Some(Key::Right)),
        ] {
            let mut pic = ImageNode::new(ui.assets.load(format!("ui/controles/{name}.png")));
            pic.flip_x = what == Some(Key::Right);
            if what.is_some() {
                pic.color = Color::NONE;
            }
            let node = around(p, w, h);
            let e = ui
                .cmd
                .spawn((ChildOf(root), node, pic, Pickable::IGNORE))
                .id();
            if let Some(key) = what {
                self.part(What::Click(key), e, None);
            }
        }
    }

    /// Lê os aparelhos e mexe o desenho.
    pub fn follow(
        &mut self,
        b: &mut Brush,
        pads: &Query<&Gamepad>,
        keys: &ButtonInput<KeyCode>,
        clicks: &ButtonInput<MouseButton>,
        dt: f32,
    ) {
        let value = |k: Knob| {
            let button = k.button()?;
            let each = pads.iter().map(|p| {
                let full = f32::from(u8::from(p.pressed(button)));
                p.get(button).unwrap_or(0.).max(full)
            });
            Some(each.fold(0., f32::max))
        };
        let stick = |right: bool| {
            let each = pads.iter().map(|p| {
                let s = if right {
                    p.right_stick()
                } else {
                    p.left_stick()
                };
                s.clamp_length_max(1.)
            });
            each.fold(
                Vec2::ZERO,
                |a, s| if s.length() > a.length() { s } else { a },
            )
        };
        self.down.clear();
        self.typed.clear();
        if self.pad {
            use Knob::*;
            for k in [
                A, B, X, Y, Lb, Rb, Lt, Rt, Up, Down, West, East, Select, Start, LeftPress,
                RightPress,
            ] {
                if value(k).is_some_and(|v| v > 0.12) {
                    self.down.push(k);
                }
            }
            for (right, k) in [(false, LeftStick), (true, RightStick)] {
                if stick(right).length() > 0.25 {
                    self.down.push(k);
                }
            }
        }
        let z = Body::of(self.gear).zoom();
        let quick = 1. - (-28. * dt).exp();
        let slow = 1. - (-9. * dt).exp();
        for part in &mut self.parts {
            let on = match part.what {
                What::Press(k) | What::Arm(k) | What::Shoulder(k) | What::Trigger(k) => {
                    value(k).unwrap_or(0.)
                }
                What::Stick(right) => {
                    let k = if right {
                        Knob::RightPress
                    } else {
                        Knob::LeftPress
                    };
                    value(k).unwrap_or(0.)
                }
                What::Cap(key, _) => {
                    let codes = typed(key).unwrap_or_default();
                    f32::from(u8::from(keys.any_pressed(codes)))
                }
                What::Click(key) => {
                    let button = if key == Key::Left {
                        MouseButton::Left
                    } else {
                        MouseButton::Right
                    };
                    f32::from(u8::from(clicks.pressed(button)))
                }
            };
            if on > 0.12
                && let What::Cap(key, _) | What::Click(key) = part.what
            {
                self.typed.push(key);
            }
            // Acende na hora e apaga devagar.
            let rate = if on > part.k { quick } else { slow };
            part.k += (on - part.k) * rate;
            let k = part.k;
            let tint = Color::WHITE.mix(&LIT, k);
            match part.what {
                What::Press(_) => {
                    b.tint(part.e, tint);
                    b.place(part.e, Vec2::Y * 2.5 * k, 1. - 0.1 * k, 0.);
                }
                What::Arm(_) | What::Shoulder(_) | What::Click(_) => {
                    b.tint(part.e, Color::WHITE.with_alpha(k.min(1.)));
                }
                What::Trigger(_) => {
                    b.tint(part.e, Color::WHITE.mix(&Color::srgb(3.2, 2.4, 1.3), k));
                    b.place(part.e, Vec2::Y * PULL * z * k, 1., 0.);
                }
                What::Stick(right) => {
                    let by = stick(right) * at(1., -1.) * TILT * z;
                    b.tint(part.e, tint);
                    b.place(part.e, by, 1. - 0.08 * k, 0.);
                }
                What::Cap(_, face) => {
                    b.fill(part.e, color(face).mix(&color(0xffb45c), k));
                    b.place(part.e, Vec2::Y * 4. * k, 1., 0.);
                }
            }
            if let Some(halo) = part.halo {
                let more = match part.what {
                    What::Stick(right) => stick(right).length() * 0.7,
                    _ => 0.,
                };
                let c = color(0xffc36a).with_alpha(k.max(more) * 0.85);
                b.tint(halo, c);
            }
        }
    }

    /// Ninguém aperta nada.
    pub fn idle(&self) -> bool {
        self.down.is_empty() && self.typed.is_empty()
    }

    /// Esta tecla de uma linha está apertada?
    pub fn pressed(&self, key: Key) -> bool {
        let on = |k: Knob| self.down.contains(&k);
        match key {
            Key::Pad(b, gear) => match b.on(gear) {
                Knob::Side => on(Knob::West) || on(Knob::East),
                Knob::Tall => on(Knob::Up) || on(Knob::Down),
                Knob::Cross => [Knob::Up, Knob::Down, Knob::West, Knob::East]
                    .into_iter()
                    .any(on),
                b => on(b),
            },
            Key::Cap(_) => {
                let codes = typed(key).unwrap_or_default();
                let mut all = self.typed.iter().filter_map(|k| typed(*k)).flatten();
                all.any(|c| codes.contains(&c))
            }
            key => self.typed.contains(&key),
        }
    }

    /// Onde este botão está na tela. O teclado não tem traços.
    pub fn spot(&self, key: Key) -> Option<Vec2> {
        match key {
            Key::Pad(b, gear) => spot(gear, b),
            _ => None,
        }
    }

    /// Quanto o traço para antes do meio deste botão.
    pub fn rim(&self, key: Key) -> f32 {
        let body = Body::of(self.gear);
        let Key::Pad(b, gear) = key else { return 0. };
        let r = match b.on(gear) {
            Knob::A | Knob::B | Knob::X | Knob::Y => body.face,
            Knob::Select | Knob::Start => 26.,
            Knob::LeftStick | Knob::RightStick | Knob::LeftPress | Knob::RightPress => body.stick,
            _ => 0.,
        };
        r * body.zoom()
    }

    /// Um dos dois botões do meio?
    pub fn central(&self, key: Key) -> bool {
        matches!(key, Key::Pad(Knob::Select | Knob::Start, _))
    }
}

/// O traço fino de uma linha até o botão, com um ponto na ponta.
pub struct Line {
    parts: [Entity; 2],
}

/// A cor do traço apagado.
const THREAD: u32 = 0x8fa6cf;

impl Line {
    pub fn new(ui: &mut Ui, root: Entity, from: Vec2, to: Vec2) -> Self {
        let by = to - from;
        let node = around((from + to) / 2., by.length(), 1.4);
        let thread = ui.panel(root, node, THREAD, 0.5);
        ui.cmd.entity(thread).insert((
            UiTransform::from_rotation(Rot2::radians(by.to_angle())),
            Pickable::IGNORE,
        ));
        let mut node = around(to, 7., 7.);
        node.border_radius = BorderRadius::MAX;
        let dot = ui.panel(root, node, THREAD, 0.8);
        ui.cmd.entity(dot).insert(Pickable::IGNORE);
        Self {
            parts: [thread, dot],
        }
    }

    pub fn light(&self, b: &mut Brush, k: f32) {
        for (e, rest) in self.parts.into_iter().zip([0.42, 0.85]) {
            let c = color(THREAD).mix(&color(GOLD), k);
            b.fill(e, c.with_alpha(rest + (1. - rest) * k));
        }
    }
}
