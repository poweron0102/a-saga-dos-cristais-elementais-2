//! A Oficina do Rudeus e o Grimório da Mine, num painel só com duas abas. O mundo
//! espera enquanto ele está aberto. Aqui ficam o que está na mão e os comandos; a
//! tela é montada em `desk/shop.rs` e `desk/book.rs`.
mod bench;
mod book;
mod shop;

use super::{Stage, pics::Studio, widgets::*};
use crate::game::{
    camera::MainCamera,
    prologue::{
        game::{Game, Hint},
        kit::{Good, RINGS},
    },
    rules::{
        MINE,
        parts::{CORE, DOWN, Key as Cell, Part, Plan},
        spell::{Circle, FOCUS, Hex, Rune, Tone, foresee, ring},
    },
    sound::Speaker,
    ui::{CREAM, Device, GOLD, LINE, MINT, MUTED, NAVY, PINK, RED, SELECTED, Ui, rect},
    visuals::art::color,
};
pub use bench::{build, close, run};
use bevy::{
    camera::visibility::RenderLayers,
    picking::{
        events::{
            PointerClick, PointerDragDrop, PointerDragStart, PointerMove, PointerOut, PointerOver,
        },
        pointer::PointerButton,
    },
    prelude::*,
};

pub fn plugin(app: &mut App) {
    app.init_resource::<Desk>();
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tab {
    Shop,
    Book,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Do {
    Go(Tab),
    Slot(usize),
    Take(Good),
    Place,
    Remove,
    Turn,
    Mirror,
    Undo,
    Clear,
    /// Troca a peça na mão.
    Next(i32),
    /// Vai para a próxima face onde a peça cabe.
    Face(i32),
    Move(IVec2),
    Close,
}

enum Past {
    Plan(usize, Plan),
    Circle(usize, Circle),
}

/// O que obriga a montar a tela de novo.
#[derive(Clone, PartialEq)]
struct Sign {
    tab: Tab,
    slot: usize,
    plans: [Plan; 4],
    circles: [Circle; 4],
    mirror: bool,
    undo: bool,
    pad: bool,
}

/// O que muda sem montar tudo de novo.
struct Sheet {
    root: Entity,
    sign: Sign,
    tiles: Vec<(Good, Entity)>,
    strip: [Entity; 2],
    card: Entity,
    hand: Entity,
    /// Onde o fantasma da runa aparece no livro.
    ghost: Option<Entity>,
}

#[derive(Resource)]
pub struct Desk {
    pub open: Option<Tab>,
    slots: [usize; 2],
    part: Option<Part>,
    dir: Option<u8>,
    mirror: bool,
    /// Peça e face embaixo do mouse, na bancada.
    face: Option<(Cell, u8)>,
    rune: Option<Rune>,
    cell: Option<Hex>,
    info: Option<Good>,
    undo: Vec<Past>,
    note: Option<(String, f32)>,
    acts: Vec<Do>,
    /// Giro, inclinação e distância da câmera da bancada.
    orbit: Vec3,
    /// Mouse na bancada, de -0,5 a 0,5.
    point: Option<Vec2>,
    dragged: bool,
    mouse: Vec2,
    sheet: Option<Sheet>,
    shown: Option<(Option<Good>, Option<Hex>)>,
    hand: Option<Good>,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            open: None,
            slots: [0; 2],
            part: None,
            dir: None,
            mirror: true,
            face: None,
            rune: None,
            cell: None,
            info: None,
            undo: vec![],
            note: None,
            acts: vec![],
            orbit: Vec3::new(std::f32::consts::PI - 0.62, 0.52, 12.2),
            point: None,
            dragged: false,
            mouse: Vec2::new(640., 360.),
            sheet: None,
            shown: None,
            hand: None,
        }
    }
}

const ACROSS: &str = "Roda atravessada não puxa a máquina.";

/// A peça que um clique poria agora, ou por que não dá.
type Trial = Result<(Plan, Vec<Cell>), String>;

impl Desk {
    fn slot(&self, tab: Tab) -> usize {
        self.slots[usize::from(tab == Tab::Book)]
    }
    fn say(&mut self, text: impl Into<String>) {
        self.note = Some((text.into(), 2.6));
    }
    fn in_hand(&self) -> Option<Good> {
        match self.open? {
            Tab::Shop => self.part.map(Good::Part),
            Tab::Book => self.rune.map(Good::Rune),
        }
    }

    fn trial(&self, g: &Game) -> Option<Trial> {
        let ((on, d), part) = (self.face?, self.part?);
        if d == DOWN {
            return Some(Err("Nada cabe embaixo. Use os lados ou o topo.".into()));
        }
        let left = g.kit.left(Good::Part(part));
        if left == 0 {
            return Some(Err(format!("Acabou: {}.", part.sheet().name)));
        }
        let plan = &g.kit.plans[self.slots[0]];
        let limits = g.world.limits;
        let two = plan.attach(on, d, part, self.dir, self.mirror, limits);
        Some(match two {
            // Só resta uma: ela entra sem a gêmea.
            Ok((_, new)) if new.len() as u32 > left => {
                plan.attach(on, d, part, self.dir, false, limits)
            }
            two => two,
        })
    }

    /// O que a faixa diz: a frase principal, a de apoio e o tom.
    fn words(&self, g: &Game) -> (String, String, Tone) {
        let about = |good: Good| match good {
            Good::Part(p) => p.sheet().about.to_owned(),
            Good::Rune(r) => r.about().to_owned(),
        };
        if let Some((text, _)) = &self.note {
            return (text.clone(), String::new(), Tone::Bad);
        }
        match self.open {
            Some(Tab::Shop) => {
                let plan = &g.kit.plans[self.slots[0]];
                match self.trial(g) {
                    Some(Err(e)) => return (e, String::new(), Tone::Bad),
                    Some(Ok((_, new))) => {
                        let part = self.part.unwrap();
                        let two = if new.len() > 1 {
                            "Duas de uma vez: "
                        } else {
                            ""
                        };
                        let text = format!("{two}{}", part.sheet().name);
                        return (text, about(Good::Part(part)), Tone::Good);
                    }
                    None => {}
                }
                if let Some((k, _)) = self.face
                    && let Some(p) = plan.get(k)
                {
                    let part = Good::Part(p.part);
                    return (part.name().into(), about(part), Tone::Good);
                }
                if let Some(good) = self.info {
                    return (good.name().into(), about(good), Tone::Good);
                }
                if let Some(text) = plan.advice() {
                    return (text, String::new(), Tone::Idle);
                }
                if let Some(p) = self.part {
                    let text = format!("{} na mão", p.sheet().name);
                    return (text, "Clique em uma face.".into(), Tone::Good);
                }
                if plan.ready() && plan.exposed() > 1 {
                    return (
                        format!("Fornalha exposta em {} lados", plan.exposed()),
                        "Se ela quebrar, a máquina explode. Encoste peças para proteger.".into(),
                        Tone::Idle,
                    );
                }
                (
                    "Encaixou, funciona.".into(),
                    "Escolha uma peça e clique em uma face.".into(),
                    Tone::Good,
                )
            }
            _ => {
                let circle = &g.kit.circles[self.slots[1]];
                if let (Some(k), Some(r)) = (self.cell, self.rune)
                    && k != FOCUS
                {
                    let (tone, text) = foresee(circle, k, r);
                    return (text, String::new(), tone);
                }
                let there = self.cell.and_then(|k| circle.get(&k)).copied();
                if let Some(good) = there.map(Good::Rune).or(self.info) {
                    return (good.name().into(), about(good), Tone::Good);
                }
                let spell = crate::game::rules::spell::Spell::read(circle);
                if let Some(p) = spell.problems.first().filter(|_| !circle.is_empty()) {
                    return (p.text.clone(), String::new(), Tone::Bad);
                }
                if let Some(p) = spell.warnings.first() {
                    return (p.text.clone(), String::new(), Tone::Idle);
                }
                (
                    "O que encosta, liga.".into(),
                    "Encoste uma forma na Mine e cristais na forma.".into(),
                    Tone::Good,
                )
            }
        }
    }
}

/// Teclado e controle. Abrir para o mundo, fechar solta.
pub fn listen(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut stage: ResMut<Stage>,
    mut desk: ResMut<Desk>,
    mut speaker: Speaker,
) {
    use GamepadButton as B;
    use KeyCode::*;
    let pad = |b: B| pads.iter().any(|p| p.just_pressed(b));
    let tap = |list: &[KeyCode]| keys.any_just_pressed(list.iter().copied());
    let Some(tab) = desk.open else {
        if stage.halted || !(tap(&[Tab]) || pad(B::Select)) {
            return;
        }
        let mut g = stage.game();
        let (bench, book) = (g.kit.bench, g.kit.book);
        let busy = g.scene || g.world.fleeing || g.curtain.is_some() || g.ended;
        if busy || !bench && !book {
            return;
        }
        // Abre no que tem novidade. Sem novidade, no ofício de quem se controla.
        let shop = match (g.fresh_part && bench, g.fresh_rune && book) {
            (true, false) => true,
            (false, true) => false,
            _ => bench && (g.who != MINE || !book),
        };
        g.ghost = None;
        drop(g);
        let tab = if shop {
            self::Tab::Shop
        } else {
            self::Tab::Book
        };
        desk.open = Some(tab);
        desk.undo.clear();
        desk.acts.push(Do::Go(tab));
        stage.halted = true;
        speaker.play("janela", 0.3);
        return;
    };
    let mut acts = vec![];
    if tap(&[Escape, KeyT]) || pad(B::Start) {
        acts.push(Do::Close);
    }
    if tap(&[Tab]) || pad(B::Select) {
        acts.push(Do::Go(match tab {
            self::Tab::Shop => self::Tab::Book,
            self::Tab::Book => self::Tab::Shop,
        }));
    }
    if let Some(i) = [Digit1, Digit2, Digit3, Digit4]
        .iter()
        .position(|k| keys.just_pressed(*k))
    {
        acts.push(Do::Slot(i));
    }
    let next = i32::from(tap(&[KeyE]) || pad(B::RightTrigger))
        - i32::from(tap(&[KeyQ]) || pad(B::LeftTrigger));
    if next != 0 {
        acts.push(Do::Next(next));
    }
    if tap(&[KeyU]) || pad(B::LeftTrigger2) {
        acts.push(Do::Undo);
    }
    if tap(&[Space, Enter]) || pad(B::South) {
        acts.push(Do::Place);
    }
    if tap(&[Delete, Backspace]) || pad(B::East) {
        // Sem nada para tirar, o botão B sai.
        let idle = desk.in_hand().is_none() && desk.face.is_none() && desk.cell.is_none();
        acts.push(if idle { Do::Close } else { Do::Remove });
    }
    let x = i32::from(tap(&[ArrowRight]) || pad(B::DPadRight))
        - i32::from(tap(&[ArrowLeft]) || pad(B::DPadLeft));
    let y = i32::from(tap(&[ArrowDown]) || pad(B::DPadDown))
        - i32::from(tap(&[ArrowUp]) || pad(B::DPadUp));
    match tab {
        self::Tab::Shop => {
            if tap(&[KeyR]) || pad(B::North) {
                acts.push(Do::Turn);
            }
            if tap(&[KeyX]) || pad(B::West) {
                acts.push(Do::Mirror);
            }
            if x + y != 0 {
                acts.push(Do::Face(x + y));
            }
            let held =
                |a: KeyCode, b: KeyCode| f32::from(keys.pressed(a)) - f32::from(keys.pressed(b));
            let stick = pads.iter().map(|p| p.right_stick()).sum::<Vec2>();
            desk.orbit.x += (held(KeyD, KeyA) + stick.x) * 0.03;
            desk.orbit.y = (desk.orbit.y + (held(KeyW, KeyS) + stick.y) * 0.02).clamp(0.08, 1.35);
        }
        self::Tab::Book => {
            if tap(&[KeyX]) {
                acts.push(Do::Remove);
            }
            let x = x + i32::from(tap(&[KeyD])) - i32::from(tap(&[KeyA]));
            let y = y + i32::from(tap(&[KeyS])) - i32::from(tap(&[KeyW]));
            if x != 0 || y != 0 {
                acts.push(Do::Move(IVec2::new(x, y)));
            }
        }
    }
    desk.acts.append(&mut acts);
}

/// Faz o que foi pedido.
pub fn work(
    mut commands: Commands,
    time: Res<Time<Real>>,
    mut stage: ResMut<Stage>,
    mut desk: ResMut<Desk>,
    mut speaker: Speaker,
    camera: Single<Entity, With<MainCamera>>,
) {
    if desk.open.is_none() {
        return;
    }
    if let Some((_, left)) = &mut desk.note {
        *left -= time.delta_secs();
        if *left <= 0. {
            desk.note = None;
        }
    }
    let mut shut = false;
    {
        let mut g = stage.game();
        for act in std::mem::take(&mut desk.acts) {
            let tab = desk.open.unwrap();
            match act {
                Do::Go(to) => {
                    let known = match to {
                        Tab::Shop => g.kit.bench,
                        Tab::Book => g.kit.book,
                    };
                    if !known {
                        continue;
                    }
                    desk.open = Some(to);
                    (desk.face, desk.cell, desk.info) = (None, None, None);
                    match to {
                        Tab::Shop => g.fresh_part = false,
                        Tab::Book => {
                            g.fresh_rune = false;
                            g.drop_hint(Hint::Book);
                        }
                    }
                    // A câmera do mapa descansa: a camada 7 está sempre vazia.
                    commands.entity(*camera).insert(RenderLayers::layer(7));
                }
                Do::Slot(i) => {
                    desk.slots[usize::from(tab == Tab::Book)] = i;
                    desk.face = None;
                    desk.cell = None;
                    speaker.play("foco", 0.22);
                }
                Do::Take(good) => {
                    let same = desk.in_hand() == Some(good);
                    match good {
                        Good::Part(p) => desk.part = (!same).then_some(p),
                        Good::Rune(r) => desk.rune = (!same).then_some(r),
                    }
                    desk.dir = None;
                    speaker.play("foco", 0.22);
                }
                Do::Next(by) => {
                    let all: Vec<Good> = match tab {
                        Tab::Shop => g.kit.parts().into_iter().map(Good::Part).collect(),
                        Tab::Book => g.kit.runes().into_iter().map(Good::Rune).collect(),
                    };
                    let n = all.len() as i32;
                    if n == 0 {
                        continue;
                    }
                    let now = all.iter().position(|x| Some(*x) == desk.in_hand());
                    let at = now.map_or(if by > 0 { 0 } else { n - 1 }, |i| {
                        (i as i32 + by).rem_euclid(n)
                    });
                    match all[at as usize] {
                        Good::Part(p) => desk.part = Some(p),
                        Good::Rune(r) => desk.rune = Some(r),
                    }
                    desk.dir = None;
                    speaker.play("foco", 0.22);
                }
                Do::Mirror => desk.mirror = !desk.mirror,
                Do::Close => shut = true,
                Do::Undo => match desk.undo.pop() {
                    Some(Past::Plan(i, p)) => {
                        g.kit.plans[i] = p;
                        (desk.slots[0], desk.open) = (i, Some(Tab::Shop));
                    }
                    Some(Past::Circle(i, c)) => {
                        g.kit.circles[i] = c;
                        (desk.slots[1], desk.open) = (i, Some(Tab::Book));
                    }
                    None => {}
                },
                Do::Clear => match tab {
                    Tab::Shop => desk.plan(&mut g, Plan::default()),
                    Tab::Book => desk.circle(&mut g, Circle::default()),
                },
                Do::Place if tab == Tab::Shop => desk.fit(&mut g, &mut speaker),
                Do::Place => desk.write(&mut g, &mut speaker),
                Do::Remove if tab == Tab::Shop => {
                    let Some((k, _)) = desk.face else {
                        desk.part = None;
                        continue;
                    };
                    if k == CORE {
                        desk.say("A Fornalha é o coração. Ela fica.");
                        continue;
                    }
                    let next = g.kit.plans[desk.slots[0]].detach(k, desk.mirror);
                    desk.plan(&mut g, next);
                    desk.face = None;
                    speaker.play("vapor", 0.2);
                }
                Do::Remove => {
                    let mut next = g.kit.circles[desk.slots[1]].clone();
                    let gone = desk.cell.and_then(|k| next.remove(&k));
                    if gone.is_some() {
                        desk.circle(&mut g, next);
                        speaker.play("foco", 0.3);
                    } else {
                        desk.rune = None;
                    }
                }
                Do::Turn => desk.aim(&mut g),
                Do::Face(by) => desk.step(&g, by),
                Do::Move(by) => desk.walk(by),
            }
        }
        if shut {
            g.reread();
        }
    }
    if shut {
        desk.open = None;
        (desk.part, desk.rune, desk.face, desk.cell) = (None, None, None, None);
        desk.note = None;
        stage.halted = false;
        commands.entity(*camera).insert(RenderLayers::layer(0));
        speaker.play("confirmar", 0.26);
    }
}

impl Desk {
    fn past(&mut self, p: Past) {
        if self.undo.len() > 80 {
            self.undo.remove(0);
        }
        self.undo.push(p);
        self.note = None;
    }
    fn plan(&mut self, g: &mut Game, next: Plan) {
        let i = self.slots[0];
        let old = std::mem::replace(&mut g.kit.plans[i], next);
        self.past(Past::Plan(i, old));
    }
    fn circle(&mut self, g: &mut Game, next: Circle) {
        let i = self.slots[1];
        let old = std::mem::replace(&mut g.kit.circles[i], next);
        self.past(Past::Circle(i, old));
    }

    /// Encaixa a peça da mão ou, de mão vazia, pega a que está ali.
    fn fit(&mut self, g: &mut Game, speaker: &mut Speaker) {
        match self.trial(g) {
            Some(Ok((next, _))) => {
                self.plan(g, next);
                speaker.play("metal", 0.45);
                self.face = None;
                let part = self.part.unwrap();
                if g.kit.left(Good::Part(part)) == 0 {
                    self.part = None;
                }
            }
            Some(Err(e)) => {
                self.say(e);
                speaker.play("aviso", 0.25);
            }
            None => {
                let Some((k, _)) = self.face.filter(|f| f.0 != CORE) else {
                    return;
                };
                let plan = &g.kit.plans[self.slots[0]];
                let part = plan.get(k).map(|p| p.part);
                let next = plan.detach(k, self.mirror);
                self.plan(g, next);
                self.part = part;
                self.face = None;
                speaker.play("vapor", 0.2);
            }
        }
    }

    fn write(&mut self, g: &mut Game, speaker: &mut Speaker) {
        let Some(k) = self.cell.filter(|k| *k != FOCUS) else {
            return;
        };
        let mut next = g.kit.circles[self.slots[1]].clone();
        let Some(rune) = self.rune else {
            // De mão vazia, pega a peça de volta.
            if let Some(r) = next.remove(&k) {
                self.rune = Some(r);
                self.circle(g, next);
                speaker.play("foco", 0.3);
            }
            return;
        };
        if next.get(&k) == Some(&rune) {
            return;
        }
        if g.kit.left(Good::Rune(rune)) == 0 {
            self.say(format!("{} já está em outra casa.", rune.name()));
            speaker.play("aviso", 0.25);
            return;
        }
        next.insert(k, rune);
        self.circle(g, next);
        speaker.play("runa", 0.35);
        if g.kit.left(Good::Rune(rune)) == 0 {
            self.rune = None;
        }
    }

    /// Aponta a peça: a da mão ou a que já está na máquina.
    fn aim(&mut self, g: &mut Game) {
        let Some((k, d)) = self.face else { return };
        let plan = &g.kit.plans[self.slots[0]];
        if let Some(part) = self.part {
            let at = crate::game::rules::parts::beside(k, d);
            let ways = plan.directions(at, d, part);
            if ways.len() < 2 {
                return self.say("Essa peça é igual de todos os lados.");
            }
            let now = self.dir.unwrap_or(ways[0]);
            let i = ways.iter().position(|x| *x == now).unwrap_or(0);
            let dir = ways[(i + 1) % ways.len()];
            self.dir = Some(dir);
            if part == Part::Wheel && dir != ways[0] {
                self.say(ACROSS);
            }
            return;
        }
        match plan.turn(k, self.mirror) {
            Some(next) => {
                let idle = next
                    .get(k)
                    .is_some_and(|p| p.part == Part::Wheel && !p.rolls());
                self.plan(g, next);
                self.note = None;
                if idle {
                    self.say(ACROSS);
                }
            }
            None => self.say("Essa peça é igual de todos os lados."),
        }
    }

    /// Sem mouse: passa pelas faces em que a peça cabe.
    fn step(&mut self, g: &Game, by: i32) {
        let plan = &g.kit.plans[self.slots[0]];
        let mut all: Vec<(Cell, u8)> = vec![];
        for k in plan.keys() {
            match self.part {
                Some(p) => all.extend(
                    (0..5)
                        .filter(|&d| plan.refuse(k, d, p, g.world.limits).is_none())
                        .map(|d| (k, d)),
                ),
                None => all.push((k, 4)),
            }
        }
        if all.is_empty() {
            return;
        }
        let now = all.iter().position(|f| Some(*f) == self.face);
        let n = all.len() as i32;
        let at = now.map_or(0, |i| (i as i32 + by).rem_euclid(n));
        self.face = Some(all[at as usize]);
        self.dir = None;
    }

    /// Sem mouse: anda pelas casas do livro.
    fn walk(&mut self, by: IVec2) {
        let here = self.cell.unwrap_or(FOCUS);
        let to = match (by.x, by.y) {
            (x, 0) => (here.0 + x as i8, here.1),
            // Subir e descer alterna o lado para não fugir do meio.
            (_, y) if y < 0 => (here.0 + i8::from(here.1 > 0 || here.0 < 0), here.1 - 1),
            _ => (here.0 - i8::from(here.1 < 0 || here.0 > 0), here.1 + 1),
        };
        if ring(to) <= RINGS {
            self.cell = Some(to);
        }
    }
}

// ---------- tela ----------
/// Botão da mesa. O clique pede `act`.
fn button(ui: &mut Ui, parent: Entity, node: Node, act: Do, on: Option<u32>) -> Entity {
    let (fill, edge) = match on {
        Some(PINK) => (0x3a2438, PINK),
        Some(MINT) => (0x143a3a, MINT),
        Some(c) => (SELECTED, c),
        None => (NAVY, LINE),
    };
    let e = ui.plate(parent, node, fill, edge);
    ui.cmd
        .entity(e)
        .observe(move |e: On<PointerClick>, mut desk: ResMut<Desk>| {
            if e.button == PointerButton::Primary {
                desk.acts.push(act);
            }
        })
        .observe(
            move |e: On<PointerOver>, mut all: Query<&mut BorderColor>| {
                if let Ok(mut b) = all.get_mut(e.entity) {
                    *b = BorderColor::all(color(if on.is_some() { edge } else { MUTED }));
                }
            },
        )
        .observe(move |e: On<PointerOut>, mut all: Query<&mut BorderColor>| {
            if let Ok(mut b) = all.get_mut(e.entity) {
                *b = BorderColor::all(color(edge));
            }
        });
    e
}

/// Peça na paleta: quantas sobram, quantas há. Clique pega, arraste leva.
fn tile(
    ui: &mut Ui,
    studio: &Studio,
    parent: Entity,
    (x, y): (f32, f32),
    good: Good,
    g: &Game,
) -> Entity {
    let (left, has) = (g.kit.left(good), g.kit.has(good));
    let e = button(ui, parent, rect(x, y, 66., 72.), Do::Take(good), None);
    ui.cmd
        .entity(e)
        .observe(move |_: On<PointerDragStart>, mut desk: ResMut<Desk>| {
            match good {
                Good::Part(p) => desk.part = Some(p),
                Good::Rune(r) => desk.rune = Some(r),
            }
            desk.dir = None;
        })
        .observe(move |_: On<PointerOver>, mut desk: ResMut<Desk>| desk.info = Some(good))
        .observe(move |_: On<PointerOut>, mut desk: ResMut<Desk>| {
            if desk.info == Some(good) {
                desk.info = None;
            }
        });
    let pic = studio.pic(ui, e, rect(9., 6., 46., 46.), super::pics::good(good));
    let gone = left == 0;
    if gone {
        let image = ImageNode {
            color: Color::srgba(0.7, 0.72, 0.8, 0.38),
            ..studio.image(&ui.assets, super::pics::good(good))
        };
        ui.cmd.entity(pic).insert(image);
    }
    let c = if gone { 0x7d8ba0 } else { CREAM };
    let small = if good.name().len() > 9 { 9.4 } else { 11.5 };
    caption(ui, e, 54. + (11.5 - small) / 2., good.name(), small, c);
    if !good.endless() {
        let c = if gone { RED } else { MINT };
        let line = row(ui, e, 0.);
        ui.cmd.entity(line).insert(Node {
            position_type: PositionType::Absolute,
            right: px(5),
            top: px(2),
            align_items: AlignItems::Baseline,
            ..default()
        });
        word(ui, line, &left.to_string(), 14., c, false);
        word(ui, line, &format!("/{has}"), 11., MUTED, false);
    }
    e
}

fn title(ui: &mut Ui, parent: Entity, x: f32, y: f32, text: &str) {
    ui.label(parent, x, y, text, 14., GOLD);
}

/// Barra com o valor de um lado e o limite do outro.
fn gauge(
    ui: &mut Ui,
    parent: Entity,
    y: f32,
    (value, unit, end): (String, &str, String),
    k: f32,
    c: u32,
) {
    let line = row(ui, parent, 5.);
    ui.cmd.entity(line).insert(Node {
        position_type: PositionType::Absolute,
        left: px(14),
        top: px(y),
        column_gap: px(5),
        align_items: AlignItems::Baseline,
        ..default()
    });
    word(ui, line, &value, 15., CREAM, false);
    word(ui, line, unit, 13., CREAM, false);
    let bar = ui.panel(parent, rect(112., y + 7., 182., 8.), 0x26374f, 1.);
    ui.panel(
        bar,
        Node {
            width: percent(k.clamp(0., 1.) * 100.),
            height: percent(100),
            ..default()
        },
        c,
        1.,
    );
    ui.label(parent, 304., y + 1., end, 13., CREAM);
}

/// Texto que quebra linha e ignora o mouse.
fn prose(ui: &mut Ui, parent: Entity, at: (f32, f32, f32), text: &str, size: f32, c: u32) {
    let e = ui.block(parent, at, text, size, c);
    ui.cmd.entity(e).insert(Pickable::IGNORE);
}

pub fn draw(
    stage: Res<Stage>,
    studio: Res<Studio>,
    device: Res<Device>,
    bench: Res<bench::Bench>,
    mut desk: ResMut<Desk>,
    mut ui: Ui,
    mut b: Brush,
) {
    let desk = &mut *desk;
    let Some(tab) = desk.open else {
        if let Some(old) = desk.sheet.take() {
            ui.cmd.entity(old.root).despawn();
        }
        return;
    };
    let g = stage.game();
    let sign = Sign {
        tab,
        slot: desk.slot(tab),
        plans: g.kit.plans.clone(),
        circles: g.kit.circles.clone(),
        mirror: desk.mirror,
        undo: !desk.undo.is_empty(),
        pad: device.0,
    };
    if desk.sheet.as_ref().is_none_or(|s| s.sign != sign) {
        if let Some(old) = desk.sheet.take() {
            ui.cmd.entity(old.root).despawn();
        }
        desk.sheet = Some(raise(&mut ui, &studio, &bench, &g, sign));
        desk.shown = None;
        desk.hand = None;
        return;
    }
    let hand = desk.in_hand();
    let (a, more, tone) = desk.words(&g);
    let sheet = desk.sheet.as_ref().unwrap();
    // ---------- faixa ----------
    b.text(sheet.strip[0], &a);
    b.text(sheet.strip[1], &more);
    b.ink(
        sheet.strip[0],
        color(match tone {
            Tone::Good => CREAM,
            Tone::Idle => GOLD,
            Tone::Bad => RED,
        }),
    );
    for (good, e) in &sheet.tiles {
        let on = hand == Some(*good);
        let hover = desk.info == Some(*good);
        b.border(
            *e,
            color(if on {
                GOLD
            } else if hover {
                MUTED
            } else {
                LINE
            }),
        );
        b.fill(*e, color(if on { SELECTED } else { NAVY }));
    }
    // ---------- na mão ----------
    if desk.hand != hand {
        desk.hand = hand;
        if let Some(good) = hand {
            let image = studio.image(&ui.assets, super::pics::good(good));
            b.image(sheet.hand, image);
        }
    }
    let far = tab == Tab::Book && desk.cell.is_none_or(|k| k == FOCUS)
        || tab == Tab::Shop && desk.face.is_none();
    b.show(sheet.hand, hand.is_some() && far && !device.0);
    b.place(sheet.hand, desk.mouse + Vec2::new(-10., -10.), 1., 0.);
    // ---------- cartão ----------
    let there = match tab {
        Tab::Shop => desk
            .face
            .and_then(|f| g.kit.plans[desk.slots[0]].get(f.0))
            .map(|p| Good::Part(p.part)),
        Tab::Book => desk
            .cell
            .and_then(|k| g.kit.circles[desk.slots[1]].get(&k))
            .map(|r| Good::Rune(*r)),
    };
    let about = desk.info.or(hand).or(there);
    let shown = (about, desk.cell.filter(|_| desk.rune.is_some()));
    if desk.shown != Some(shown) {
        desk.shown = Some(shown);
        ui.cmd.entity(sheet.card).despawn_related::<Children>();
        match tab {
            Tab::Shop => shop::card(&mut ui, &studio, sheet.card, &g, desk.slots[0], about),
            Tab::Book => book::card(&mut ui, &studio, sheet.card, &g, desk.slots[1], about),
        }
        if let Some(ghost) = sheet.ghost {
            ui.cmd.entity(ghost).despawn_related::<Children>();
            if let (Some(k), Some(r)) = (desk.cell, desk.rune)
                && k != FOCUS
            {
                book::piece(&mut ui, &studio, ghost, k, r, None, 0.55);
            }
            if let Some(k) = desk.cell.filter(|k| *k != FOCUS) {
                book::frame(&mut ui, &studio, ghost, k);
            }
        }
    }
}

/// Monta a tela inteira.
fn raise(ui: &mut Ui, studio: &Studio, bench: &bench::Bench, g: &Game, sign: Sign) -> Sheet {
    let tab = sign.tab;
    let (root, frame) = sheet(ui, 12);
    let back = ui.panel(frame, rect(-1280., -720., 3840., 2160.), 0x050c18, 1.);
    ui.cmd
        .entity(back)
        .observe(|e: On<PointerClick>, mut desk: ResMut<Desk>| {
            // Clique fora larga a peça.
            if e.button == PointerButton::Secondary {
                (desk.part, desk.rune) = (None, None);
            }
        });
    ui.cmd.entity(frame).observe(
        |e: On<PointerMove>, window: Single<&Window>, mut desk: ResMut<Desk>| {
            let size = Vec2::new(window.width(), window.height());
            let k = (size.x / 1280.).min(size.y / 720.).max(0.25);
            desk.mouse = (e.pointer.position - size / 2.) / k + Vec2::new(640., 360.);
        },
    );
    // ---------- topo ----------
    let shop = tab == Tab::Shop;
    let tabs = [
        ("Oficina", "r_rudeus", Do::Go(Tab::Shop), g.kit.bench, shop),
        ("Grimório", "r_mine", Do::Go(Tab::Book), g.kit.book, !shop),
        ("Voltar", "", Do::Close, true, false),
    ];
    for (i, (name, face, act, known, on)) in tabs.into_iter().enumerate() {
        if !known {
            continue;
        }
        let tone = on.then_some(if shop { GOLD } else { PINK });
        let e = button(
            ui,
            frame,
            rect(24. + i as f32 * 134., 10., 124., 50.),
            act,
            tone,
        );
        if face.is_empty() {
            let pic = super::pics::Pic::Icon(crate::game::ui::Icon::Aim);
            studio.pic(ui, e, rect(9., 9., 30., 30.), pic);
        } else {
            let mut node = rect(7., 7., 34., 34.);
            node.border_radius = BorderRadius::MAX;
            studio.pic(ui, e, node, super::pics::Pic::File(face));
        }
        let c = if on { CREAM } else { MUTED };
        let e = ui.label(e, 46., 14., name, 15.5, c);
        ui.cmd.entity(e).insert(Pickable::IGNORE);
    }
    for i in 0..4 {
        let on = i == sign.slot;
        let tone = on.then_some(if shop { GOLD } else { PINK });
        let node = rect(426. + i as f32 * 210., 10., 200., 50.);
        let e = button(ui, frame, node, Do::Slot(i), tone);
        let (over, name) = if shop {
            shop::badge(ui, studio, e, i);
            ((i + 1).to_string(), g.kit.plans[i].name())
        } else {
            book::badge(ui, studio, e, &g.kit.circles[i]);
            let spell = crate::game::rules::spell::Spell::read(&g.kit.circles[i]);
            let name = if spell.valid() || g.kit.circles[i].is_empty() {
                spell.name()
            } else {
                "Incompleta".into()
            };
            let mouse = ["Clique esq.", "Clique dir.", "E", "R"][i];
            (mouse.to_owned(), name)
        };
        for (y, text, size, c) in [(5., over, 12., GOLD), (20., name, 14.5, CREAM)] {
            let e = ui.label(e, 54., y, text, size, c);
            ui.cmd.entity(e).insert(Pickable::IGNORE);
        }
    }
    // ---------- meio ----------
    let middle = ui.panel(frame, rect(316., 74., 536., 478.), 0x0d1b2f, 1.);
    let strip = ui.panel(frame, rect(316., 552., 536., 58.), 0x0b1628, 1.);
    let strip = [(8., 16., CREAM), (31., 13.5, MUTED)]
        .map(|(y, size, c)| caption(ui, strip, y, "", size, c));
    // ---------- direita ----------
    let right = ui.plate(frame, rect(864., 74., 392., 536.), NAVY, LINE);
    let card = ui
        .cmd
        .spawn((ChildOf(right), rect(0., 0., 390., 226.), Pickable::IGNORE))
        .id();
    let (tiles, ghost) = if shop {
        let tiles = shop::shelf(ui, studio, frame, g);
        shop::table(ui, middle, bench, &sign);
        shop::sums(ui, studio, right, g, sign.slot);
        (tiles, None)
    } else {
        let tiles = book::shelf(ui, studio, frame, g);
        let ghost = book::table(ui, studio, middle, g, sign.slot);
        book::sums(ui, studio, right, g, sign.slot);
        (tiles, Some(ghost))
    };
    // ---------- rodapé ----------
    ui.panel(frame, rect(-1280., 624., 3840., 800.), 0x101a2b, 1.);
    let help: [&[(&str, &str)]; 2] = if sign.pad {
        [
            &[
                ("←→", "Mover"),
                ("A", "Encaixar"),
                ("B", "Tirar"),
                ("LB RB", "Peça"),
            ],
            if shop {
                &[
                    ("Y", "Virar"),
                    ("X", "Espelho"),
                    ("R", "Girar"),
                    ("Select", "Grimório"),
                ]
            } else {
                &[
                    ("LT", "Desfazer"),
                    ("Select", "Oficina"),
                    ("Start", "Pronto"),
                ]
            },
        ]
    } else if shop {
        [
            &[
                ("Clique", "Encaixar na face"),
                ("Clique dir.", "Tirar"),
                ("Arraste", "Girar a câmera"),
            ],
            &[
                ("R", "Virar"),
                ("X", "Espelho"),
                ("Q E", "Peça"),
                ("1 a 4", "Projeto"),
            ],
        ]
    } else {
        [
            &[
                ("Arraste", "ou clique para encaixar"),
                ("Clique dir.", "Tirar"),
                ("1 a 4", "Magia"),
            ],
            &[
                ("WASD", "Mover"),
                ("Q E", "Peça"),
                ("Espaço", "Encaixar"),
                ("X", "Tirar"),
            ],
        ]
    };
    for (k, list) in help.into_iter().enumerate() {
        let line = row(ui, frame, 9.);
        ui.cmd.entity(line).insert(Node {
            position_type: PositionType::Absolute,
            left: px(24),
            top: px(642. + k as f32 * 33.),
            column_gap: px(8),
            align_items: AlignItems::Center,
            ..default()
        });
        for (key, what) in list {
            let hold = row(ui, line, 0.);
            let mut node = Node {
                height: px(24),
                padding: UiRect::horizontal(px(7)),
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(5)),
                ..default()
            };
            node.flex_shrink = 0.;
            let e = ui.panel(hold, node, 0x283950, 1.);
            ui.cmd.entity(e).insert(BorderColor::all(color(0x4e6178)));
            word(ui, e, key, 13., CREAM, false);
            let e = word(ui, line, what, 14.5, MUTED, false);
            ui.cmd.entity(e).insert(Node {
                margin: UiRect::right(px(10)),
                ..default()
            });
        }
    }
    let buttons = [
        (891., 131., "U", "Desfazer", Do::Undo, sign.undo),
        (1032., 84., "", "Limpar", Do::Clear, true),
        (1126., 130., "T", "Pronto", Do::Close, true),
    ];
    for (x, w, key, what, act, on) in buttons {
        let main = act == Do::Close;
        let e = button(ui, frame, rect(x, 646., w, 52.), act, main.then_some(MINT));
        let line = row(ui, e, 8.);
        ui.cmd.entity(line).insert(Node {
            width: percent(100),
            height: percent(100),
            column_gap: px(8),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        });
        if !key.is_empty() && !sign.pad {
            let mut node = Node {
                width: px(23),
                height: px(26),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                ..default()
            };
            node.border_radius = BorderRadius::all(px(5));
            let e = ui.panel(line, node, 0x283950, 1.);
            ui.cmd.entity(e).insert(BorderColor::all(color(0x4e6178)));
            word(ui, e, key, 13., if on { CREAM } else { 0x66758b }, false);
        }
        word(
            ui,
            line,
            what,
            15.5,
            if on { CREAM } else { 0x66758b },
            false,
        );
    }
    let hand = studio.pic(
        ui,
        frame,
        rect(0., 0., 52., 52.),
        super::pics::Pic::File("losango"),
    );
    ui.cmd
        .entity(hand)
        .insert((Visibility::Hidden, GlobalZIndex(13)));
    Sheet {
        root,
        sign,
        tiles,
        strip,
        card,
        hand,
        ghost,
    }
}

/// Solta a peça arrastada em cima do alvo.
fn drop_here(ui: &mut Ui, e: Entity) {
    ui.cmd
        .entity(e)
        .observe(|_: On<PointerDragDrop>, mut desk: ResMut<Desk>| {
            if desk.in_hand().is_some() {
                desk.acts.push(Do::Place);
            }
        });
}
