//! A Oficina do Rudeus e o Grimório da Mine, num painel só com duas abas. O mundo
//! espera enquanto ele está aberto. Aqui ficam o que está na mão e os comandos; a
//! tela é montada em `desk/shop.rs` e `desk/book.rs`.
mod bench;
mod book;
mod shop;
mod steer;

use super::{
    Stage,
    hands::{Gear, Grip, Hands},
    pics::Studio,
    widgets::*,
};
use crate::game::{
    camera::MainCamera,
    prologue::{
        game::{Game, Hint},
        kit::{Good, RINGS},
    },
    rules::{
        MINE, RUDEUS,
        parts::{CORE, DOWN, Key as Cell, Part, Plan, beside},
        spell::{Circle, FOCUS, Hex, Rune, Tone, around, foresee, ring},
    },
    sound::Speaker,
    ui::{CREAM, GOLD, LINE, MINT, MUTED, NAVY, PINK, RED, Repeat, SELECTED, Ui, cross, rect},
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
    platform::collections::HashMap,
    prelude::*,
};
use steer::Stop;

/// Segurar o X por este tempo limpa tudo. Solto antes de `TAP`, tira só uma peça.
const WIPE: f32 = 0.7;
const TAP: f32 = 0.3;

pub fn plugin(app: &mut App) {
    app.init_resource::<Desk>()
        .add_systems(PreUpdate, thaw.run_if(resource_exists::<Stage>));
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
    /// Larga a peça da mão. De mão vazia, sai.
    Drop,
    /// Troca a peça na mão.
    Next(i32),
    /// Leva o cursor para um lado da tela.
    Move(IVec2),
    /// Anda pela paleta da esquerda.
    Shelf(IVec2),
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
    gear: Gear,
    /// Com o que a Mine lança, para os nomes das magias.
    casts: Gear,
}

/// O que muda sem montar tudo de novo.
struct Sheet {
    root: Entity,
    sign: Sign,
    tiles: Vec<Tile>,
    strip: [Entity; 2],
    card: Entity,
    hand: Entity,
    /// Onde o fantasma da runa aparece no livro.
    ghost: Option<Entity>,
    /// Os lados da moldura do cursor na bancada.
    edges: Vec<Entity>,
    /// O que A e B fazem agora, no rodapé do controle.
    verbs: Vec<Entity>,
    /// A tecla de voltar, que com uma peça na mão só larga a peça.
    exit: Entity,
    /// Enche o botão de limpar enquanto se segura o X.
    wipe: Entity,
}

/// Peça na paleta, e onde ela está.
struct Tile {
    good: Good,
    e: Entity,
    at: Vec2,
}

/// O que se lembra de um controle enquanto a mesa está aberta.
#[derive(Default)]
struct Palm {
    /// Já largou as alavancas desde que a tela abriu. Quem andava quando o outro abriu a
    /// mesa não mexe no cursor.
    calm: bool,
    /// O mesmo para a alavanca da direita, que gira a bancada.
    still: bool,
    lean: IVec2,
    stick: Repeat,
    cross: Repeat,
    /// Há quanto tempo segura o X.
    wipe: Option<f32>,
}

impl Palm {
    /// O que os botões deste controle pedem agora.
    fn read(&mut self, pad: &Gamepad, tab: Tab, slot: usize, dt: f32) -> Vec<Do> {
        use GamepadButton as B;
        let tap = |b: B| pad.just_pressed(b);
        let mut acts = vec![];
        // ---------- direções ----------
        self.lean = steer::lean(pad.left_stick(), self.lean);
        let mut cross = cross(pad);
        if cross.x != 0 {
            // Um eixo por vez: o polegar passa pelos dois ao trocar de lado.
            cross.y = 0;
        }
        self.calm |= self.lean == IVec2::ZERO && cross == IVec2::ZERO;
        self.still |= pad.right_stick().length() <= 0.2;
        if self.calm {
            let moves = [
                (Do::Shelf as fn(IVec2) -> Do, self.cross.step(cross, dt)),
                (Do::Move, self.stick.step(self.lean, dt)),
            ];
            let moves = moves.into_iter().filter(|m| m.1 != IVec2::ZERO);
            acts.extend(moves.map(|(act, by)| act(by)));
        }
        // ---------- botões ----------
        let next = i32::from(tap(B::RightTrigger)) - i32::from(tap(B::LeftTrigger));
        if next != 0 {
            acts.push(Do::Slot((slot as i32 + next).rem_euclid(4) as usize));
        }
        for (b, act) in [
            (B::LeftTrigger2, Do::Undo),
            (B::South, Do::Place),
            (B::East, Do::Drop),
            (B::Start, Do::Close),
        ] {
            if tap(b) {
                acts.push(act);
            }
        }
        if tab == Tab::Shop {
            if tap(B::North) {
                acts.push(Do::Turn);
            }
            if tap(B::RightTrigger2) {
                acts.push(Do::Mirror);
            }
        }
        // ---------- tirar ou limpar ----------
        if tap(B::West) {
            self.wipe = Some(0.);
        } else if let Some(t) = &mut self.wipe {
            *t += dt;
            let t = *t;
            if t >= WIPE {
                acts.push(Do::Clear);
                self.wipe = None;
            } else if !pad.pressed(B::West) {
                if t < TAP {
                    acts.push(Do::Remove);
                }
                self.wipe = None;
            }
        }
        acts
    }
}

#[derive(Resource)]
pub struct Desk {
    pub open: Option<Tab>,
    slots: [usize; 2],
    part: Option<Part>,
    dir: Option<u8>,
    mirror: bool,
    /// Peça e face embaixo do cursor, na bancada.
    face: Option<(Cell, u8)>,
    /// Por onde o cursor passou: aonde chegou, de onde e por que lado. O lado contrário
    /// desfaz o caminho. Vale para a câmera daquele lugar.
    trail: (Vec3, Vec<((Cell, u8), (Cell, u8), IVec2)>),
    rune: Option<Rune>,
    cell: Option<Hex>,
    info: Option<Good>,
    /// Onde o direcional está na paleta, e a coluna de quem desce por ela.
    tile: Option<Good>,
    lane: f32,
    undo: Vec<Past>,
    note: Option<(String, f32)>,
    acts: Vec<Do>,
    /// Giro, inclinação e distância da câmera da bancada.
    orbit: Vec3,
    /// Mouse na bancada, de -0,5 a 0,5.
    point: Option<Vec2>,
    dragged: bool,
    mouse: Vec2,
    /// O aparelho de quem mexeu por último.
    gear: Gear,
    palms: HashMap<Entity, Palm>,
    /// Quanto do X já se segurou para limpar tudo, de 0 a 1.
    wipe: f32,
    /// O mundo volta no quadro seguinte, para o botão que fechou não virar golpe.
    thaw: bool,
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
            trail: default(),
            rune: None,
            cell: None,
            info: None,
            tile: None,
            lane: 0.,
            undo: vec![],
            note: None,
            acts: vec![],
            orbit: Vec3::new(std::f32::consts::PI - 0.62, 0.52, 12.2),
            point: None,
            dragged: false,
            mouse: Vec2::new(640., 360.),
            gear: Gear::Keys,
            palms: default(),
            wipe: 0.,
            thaw: false,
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

    /// O direcional parou numa peça que acabou.
    fn gone(&self, g: &Game) -> Option<(String, String, Tone)> {
        let good = self.tile.filter(|t| self.info == Some(*t))?;
        (g.kit.left(good) == 0).then(|| {
            let more = match good {
                Good::Part(_) => "Para usar aqui, tire de um projeto.",
                Good::Rune(_) => "Para usar aqui, tire de outra casa.",
            };
            (format!("Acabou: {}.", good.name()), more.into(), Tone::Idle)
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
                if let Some(text) = self.gone(g) {
                    return text;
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
                    return (text, "Agora escolha uma face.".into(), Tone::Good);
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
                    "Escolha uma peça e encaixe em uma face.".into(),
                    Tone::Good,
                )
            }
            _ => {
                let circle = &g.kit.circles[self.slots[1]];
                if let (Some(k), Some(r)) = (self.cell, self.rune) {
                    let (tone, text) = foresee(circle, k, r);
                    // A regra fala em clique, e no controle não há.
                    let text = text.replace("no clique", "na hora");
                    return (text, String::new(), tone);
                }
                if let Some(text) = self.gone(g) {
                    return text;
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

/// O quadro seguinte ao de fechar: o mundo volta a andar.
fn thaw(mut desk: ResMut<Desk>, mut stage: ResMut<Stage>) {
    if desk.thaw {
        desk.thaw = false;
        stage.halted = false;
    }
}

/// Teclado e controle. Abrir para o mundo, fechar solta.
#[allow(clippy::too_many_arguments)]
pub fn listen(
    keys: Res<ButtonInput<KeyCode>>,
    clicks: Res<ButtonInput<MouseButton>>,
    pads: Query<(Entity, &Gamepad)>,
    hands: Res<Hands>,
    time: Res<Time<Real>>,
    mut stage: ResMut<Stage>,
    mut desk: ResMut<Desk>,
    mut speaker: Speaker,
) {
    use KeyCode::*;
    let tap = |list: &[KeyCode]| keys.any_just_pressed(list.iter().copied());
    let desk = &mut *desk;
    // Quem ainda anda com a alavanca de antes de a mesa abrir não mexeu nela.
    let walks = |e| desk.palms.get(&e).is_none_or(|p| !p.calm);
    let gear = match hands.last {
        Grip::Pad(e) if desk.open.is_some() && walks(e) => desk.gear,
        _ => hands.menu(),
    };
    if desk.gear.pad() && !gear.pad() && clicks.get_just_pressed().next().is_some() {
        // O mouse assume: o cursor passa a ser o que está embaixo dele.
        (desk.face, desk.cell) = (None, None);
    }
    desk.gear = gear;
    let select = |p: &(Entity, &Gamepad)| p.1.just_pressed(GamepadButton::Select);
    let Some(tab) = desk.open else {
        let by = if tap(&[Tab]) {
            Some(Grip::Keys)
        } else {
            pads.iter().find(select).map(|p| Grip::Pad(p.0))
        };
        let Some(by) = by.filter(|_| !stage.halted) else {
            return;
        };
        let owner = hands.owner(by);
        if hands.pair.is_some() && owner.is_none() {
            return;
        }
        let mut g = stage.game();
        let (bench, book) = (g.kit.bench, g.kit.book);
        let busy = g.scene || g.world.fleeing || g.curtain.is_some() || g.ended;
        if busy || !bench && !book {
            return;
        }
        let shop = match (owner, g.fresh_part && bench, g.fresh_rune && book) {
            // A dois, cada um abre o que é do seu ofício.
            (Some(who), ..) => bench && (who == RUDEUS || !book),
            // Sozinho, abre no que tem novidade. Sem novidade, no ofício de quem se
            // controla.
            (_, true, false) => true,
            (_, false, true) => false,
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
        desk.gear = owner.map_or(gear, |who| hands.gear(who));
        desk.undo.clear();
        desk.palms.clear();
        desk.acts.push(Do::Go(tab));
        stage.halted = true;
        speaker.play("janela", 0.3);
        return;
    };
    let mut acts = vec![];
    let dt = time.delta_secs();
    let slot = desk.slot(tab);
    desk.wipe = 0.;
    for (e, pad) in &pads {
        let palm = desk.palms.entry(e).or_default();
        acts.append(&mut palm.read(pad, tab, slot, dt));
        // Um toque curto não chega a mexer no botão.
        let held = palm.wipe.map_or(0., |t| (t - TAP / 2.) / (WIPE - TAP / 2.));
        desk.wipe = desk.wipe.max(held);
    }
    if tap(&[Escape, KeyT]) {
        acts.push(Do::Close);
    }
    if tap(&[Tab]) || pads.iter().any(|p| select(&p)) {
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
    let next = i32::from(tap(&[KeyE])) - i32::from(tap(&[KeyQ]));
    if next != 0 {
        acts.push(Do::Next(next));
    }
    if tap(&[KeyU]) {
        acts.push(Do::Undo);
    }
    if tap(&[Space, Enter]) {
        acts.push(Do::Place);
    }
    if tap(&[Delete, Backspace]) {
        // Sem nada para tirar, sai.
        let idle = desk.in_hand().is_none() && desk.face.is_none() && desk.cell.is_none();
        acts.push(if idle { Do::Close } else { Do::Remove });
    }
    let side = |a: KeyCode, b: KeyCode| i32::from(tap(&[a])) - i32::from(tap(&[b]));
    let mut by = IVec2::new(side(ArrowRight, ArrowLeft), side(ArrowDown, ArrowUp));
    match tab {
        self::Tab::Shop => {
            if tap(&[KeyR]) {
                acts.push(Do::Turn);
            }
            if tap(&[KeyX]) {
                acts.push(Do::Mirror);
            }
            let held =
                |a: KeyCode, b: KeyCode| f32::from(keys.pressed(a)) - f32::from(keys.pressed(b));
            let sticks = pads
                .iter()
                .filter(|p| desk.palms.get(&p.0).is_some_and(|x| x.still))
                .map(|p| p.1.right_stick());
            let stick = sticks.filter(|s| s.length() > 0.2).sum::<Vec2>();
            desk.orbit.x += (held(KeyD, KeyA) + stick.x) * 1.8 * dt;
            let tilt = desk.orbit.y + (held(KeyW, KeyS) + stick.y) * 1.2 * dt;
            desk.orbit.y = tilt.clamp(0.08, 1.35);
        }
        self::Tab::Book => {
            if tap(&[KeyX]) {
                acts.push(Do::Remove);
            }
            by += IVec2::new(side(KeyD, KeyA), side(KeyS, KeyW));
        }
    }
    if by != IVec2::ZERO {
        acts.push(Do::Move(by));
    }
    desk.acts.append(&mut acts);
}

/// Faz o que foi pedido.
pub fn work(
    mut commands: Commands,
    time: Res<Time<Real>>,
    stage: Res<Stage>,
    mut desk: ResMut<Desk>,
    mut speaker: Speaker,
    camera: Single<Entity, With<MainCamera>>,
) {
    let Some(before) = desk.open else {
        return;
    };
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
                    desk.dir = None;
                    speaker.play("foco", 0.22);
                }
                Do::Take(good) => {
                    let same = desk.in_hand() == Some(good);
                    desk.hold(good);
                    if same {
                        desk.drop();
                    }
                    speaker.play("foco", 0.22);
                }
                Do::Drop => {
                    if desk.in_hand().is_some() {
                        desk.drop();
                        speaker.play("foco", 0.22);
                    } else {
                        shut = true;
                    }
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
                    desk.hold(all[at as usize]);
                    speaker.play("foco", 0.22);
                }
                Do::Shelf(by) => {
                    if desk.browse(&g, by) {
                        speaker.play("foco", 0.22);
                    }
                }
                Do::Mirror => desk.mirror = !desk.mirror,
                Do::Close => shut = true,
                Do::Undo => {
                    match desk.undo.pop() {
                        Some(Past::Plan(i, p)) => {
                            g.kit.plans[i] = p;
                            (desk.slots[0], desk.open) = (i, Some(Tab::Shop));
                        }
                        Some(Past::Circle(i, c)) => {
                            g.kit.circles[i] = c;
                            (desk.slots[1], desk.open) = (i, Some(Tab::Book));
                        }
                        None => {}
                    }
                    // A peça que voltou para o lugar não fica também na mão.
                    if desk.in_hand().is_some_and(|x| g.kit.left(x) == 0) {
                        desk.drop();
                        // De mão vazia o cursor aponta peças: fica na que voltou.
                        let plan = &g.kit.plans[desk.slots[0]];
                        let back = desk.face.map(|(k, d)| (beside(k, d), d));
                        if back.is_some_and(|f| plan.has(f.0)) {
                            desk.face = back;
                        }
                    }
                }
                Do::Clear => {
                    match tab {
                        Tab::Shop => desk.plan(&mut g, Plan::default()),
                        Tab::Book => desk.circle(&mut g, Circle::default()),
                    }
                    (desk.face, desk.cell) = (None, None);
                    speaker.play("vapor", 0.2);
                }
                Do::Place if tab == Tab::Shop => desk.fit(&mut g, &mut speaker),
                Do::Place => desk.write(&mut g, &mut speaker),
                Do::Remove if tab == Tab::Shop => {
                    let Some((k, _)) = desk.face else {
                        if !desk.gear.pad() {
                            desk.part = None;
                        }
                        continue;
                    };
                    if k == CORE {
                        desk.say("A Fornalha é o coração. Ela fica.");
                        continue;
                    }
                    let next = g.kit.plans[desk.slots[0]].detach(k, desk.mirror);
                    desk.plan(&mut g, next);
                    speaker.play("vapor", 0.2);
                }
                Do::Remove => {
                    let mut next = g.kit.circles[desk.slots[1]].clone();
                    let gone = desk.cell.and_then(|k| next.remove(&k));
                    if gone.is_some() {
                        desk.circle(&mut g, next);
                        speaker.play("foco", 0.3);
                    } else if !desk.gear.pad() {
                        desk.rune = None;
                    }
                }
                Do::Turn => desk.aim(&mut g),
                Do::Move(by) => {
                    let was = (desk.face, desk.cell);
                    (desk.info, desk.note) = (None, None);
                    match tab {
                        Tab::Shop => desk.step(&g, by),
                        Tab::Book => desk.cell = steer::hex(desk.cell, by).or(desk.cell),
                    }
                    if was != (desk.face, desk.cell) {
                        speaker.play("foco", 0.16);
                    }
                }
            }
        }
        match desk.open {
            Some(Tab::Shop) => desk.rest(&g),
            _ => desk.point_rune(&g),
        }
        if shut {
            g.reread();
        }
    }
    if desk.open != Some(before) {
        // A alavanca que ficou inclinada não mexe no cursor da outra aba.
        desk.palms.clear();
    }
    if shut {
        desk.open = None;
        (desk.part, desk.rune, desk.face, desk.cell) = (None, None, None, None);
        (desk.tile, desk.info, desk.note) = (None, None, None);
        desk.thaw = true;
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
        if g.kit.plans[i] != next {
            let old = std::mem::replace(&mut g.kit.plans[i], next);
            self.past(Past::Plan(i, old));
        }
    }
    fn circle(&mut self, g: &mut Game, next: Circle) {
        let i = self.slots[1];
        if g.kit.circles[i] != next {
            let old = std::mem::replace(&mut g.kit.circles[i], next);
            self.past(Past::Circle(i, old));
        }
    }
    fn hold(&mut self, good: Good) {
        match good {
            Good::Part(p) => self.part = Some(p),
            Good::Rune(r) => self.rune = Some(r),
        }
        self.dir = None;
    }
    /// Larga a peça da aba aberta.
    fn drop(&mut self) {
        match self.open {
            Some(Tab::Shop) => self.part = None,
            _ => self.rune = None,
        }
    }
    /// O cursor é das teclas ou do controle, e não do mouse?
    fn steered(&self) -> bool {
        self.gear.pad() || self.point.is_none()
    }

    /// Encaixa a peça da mão ou, de mão vazia, pega a que está ali.
    fn fit(&mut self, g: &mut Game, speaker: &mut Speaker) {
        match self.trial(g) {
            Some(Ok((next, _))) => {
                self.plan(g, next);
                speaker.play("metal", 0.45);
                self.dir = None;
                let part = self.part.unwrap();
                if g.kit.left(Good::Part(part)) == 0 {
                    self.part = None;
                    // De mão vazia o cursor aponta peças: fica na que entrou.
                    self.face = self.face.map(|(k, d)| (beside(k, d), d));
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
                let Some(piece) = plan.get(k) else { return };
                let next = plan.detach(k, self.mirror);
                self.plan(g, next);
                (self.part, self.info) = (Some(piece.part), None);
                // O fantasma aparece no lugar de onde ela saiu.
                self.face = piece
                    .on
                    .and_then(|on| Some((on, (0..5).find(|&d| beside(on, d) == k)?)));
                speaker.play("vapor", 0.2);
            }
        }
    }

    fn write(&mut self, g: &mut Game, speaker: &mut Speaker) {
        let Some(k) = self.cell else {
            return;
        };
        let mut next = g.kit.circles[self.slots[1]].clone();
        let Some(rune) = self.rune else {
            // De mão vazia, pega a peça de volta.
            if let Some(r) = next.remove(&k) {
                (self.rune, self.info) = (Some(r), None);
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
            let at = beside(k, d);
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

    /// Onde o cursor pode parar agora.
    fn stops(&self, g: &Game) -> Vec<Stop<(Cell, u8)>> {
        let plan = &g.kit.plans[self.slots[0]];
        bench::View::new(self.orbit).stops(plan, self.part, g.world.limits)
    }

    /// Sem mouse: leva o cursor para aquele lado da tela.
    fn step(&mut self, g: &Game, by: IVec2) {
        self.point = None;
        let all = self.stops(g);
        let Some(now) = self.face else {
            self.face = steer::central(bench::SIZE / 2., &all).map(|i| all[i].what);
            return;
        };
        if self.trail.0 != self.orbit {
            self.trail = (self.orbit, vec![]);
        }
        let back = self.trail.1.last().copied();
        let back = back.filter(|(to, from, way)| {
            *to == now && *way == -by && all.iter().any(|s| s.what == *from)
        });
        let next = if let Some((_, from, _)) = back {
            self.trail.1.pop();
            from
        } else {
            let view = bench::View::new(self.orbit);
            let Some(to) = view.step(now, by, self.part.is_some(), &all) else {
                return;
            };
            self.trail.1.push((to, now, by));
            to
        };
        self.face = Some(next);
        self.dir = None;
    }

    /// Sem mouse, o cursor não fica onde não serve: vai para o lugar mais perto de onde
    /// estava. Peça na mão de quem está no controle sempre tem uma face.
    fn rest(&mut self, g: &Game) {
        let held = self.part.is_some();
        if !self.steered() || self.face.is_none() && !(held && self.gear.pad()) {
            return;
        }
        let all = self.stops(g);
        let next = match self.face {
            None => steer::central(bench::SIZE / 2., &all).map(|i| all[i].what),
            Some(now) => bench::near(&g.kit.plans[self.slots[0]], now, held, &all),
        };
        if next.is_some() && next != self.face {
            if held {
                self.dir = None;
            }
            self.face = next;
        }
    }

    /// O mesmo no livro: runa na mão de quem está no controle sempre tem uma casa.
    fn point_rune(&mut self, g: &Game) {
        if self.gear.pad() && self.rune.is_some() && self.cell.is_none() {
            let circle = &g.kit.circles[self.slots[1]];
            let all = around(FOCUS);
            let free = all.iter().find(|k| !circle.contains_key(*k));
            self.cell = free.or(all.first()).copied();
        }
    }

    /// Anda pela paleta e pega a peça em que parou, se sobrou alguma. Diz se andou.
    fn browse(&mut self, g: &Game, by: IVec2) -> bool {
        let Some(sheet) = &self.sheet else {
            return false;
        };
        let place = |good: Good| sheet.tiles.iter().position(|t| t.good == good);
        let now = self.in_hand().or(self.tile).and_then(place);
        let to = match now {
            Some(i) => {
                let spots: Vec<Vec2> = sheet.tiles.iter().map(|t| t.at).collect();
                if self.tile != Some(sheet.tiles[i].good) {
                    self.lane = spots[i].x;
                }
                steer::shelf(&spots, i, by, &mut self.lane)
            }
            None => 0,
        };
        let Some(good) = sheet.tiles.get(to).map(|t| t.good) else {
            return false;
        };
        // Contra a borda a peça destacada volta para a mão, se ela a largou e há sobra.
        if now == Some(to) && (self.in_hand().is_some() || g.kit.left(good) == 0) {
            return false;
        }
        (self.tile, self.note) = (Some(good), None);
        if g.kit.left(good) > 0 {
            self.info = None;
            self.hold(good);
        } else {
            // Acabou: só o cartão dela aparece.
            self.info = Some(good);
            self.drop();
        }
        true
    }

    /// Uma linha para o `diz` do laboratório.
    #[cfg(feature = "lab")]
    pub fn report(&self, g: &Game) -> String {
        let plan = &g.kit.plans[self.slots[0]];
        let parts: Vec<String> = (plan.0.iter())
            .map(|(k, p)| format!("{:?}{k:?}>{}", p.part, p.dir))
            .collect();
        format!(
            "mesa {:?} vagas {:?} mão {:?} paleta {:?} face {:?} casa {:?} espelho {} desfazer {} limpa {:.2}\n  projeto {}\n  círculo {:?}",
            self.open,
            self.slots,
            self.in_hand(),
            self.tile,
            self.face,
            self.cell,
            self.mirror,
            self.undo.len(),
            self.wipe,
            parts.join(" "),
            g.kit.circles[self.slots[1]],
        )
    }
}

// ---------- tela ----------
/// As teclas de um comando da mesa, no aparelho de quem mexeu por último.
fn press(gear: Gear, typed: &'static str, b: Knob) -> Vec<Key> {
    match gear {
        Gear::Keys => vec![Key::Cap(typed)],
        gear => knob(b, gear == Gear::Sony),
    }
}

/// O direcional inteiro, em cruz.
fn dpad(ui: &mut Ui, parent: Entity, size: f32) {
    let node = Node {
        width: px(size),
        height: px(size),
        flex_shrink: 0.,
        ..default()
    };
    let e = ui.cmd.spawn((ChildOf(parent), node)).id();
    let arm = size * 0.36;
    let side = (size - arm) / 2.;
    // A quina dourada embaixo, como nas teclas.
    for (c, y) in [(0xb98d4c, 2.), (CREAM, 0.)] {
        ui.panel(e, rect(side, y, arm, size), c, 1.);
        ui.panel(e, rect(0., side + y, size, arm), c, 1.);
    }
}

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
) -> Tile {
    let (left, has) = (g.kit.left(good), g.kit.has(good));
    let e = button(ui, parent, rect(x, y, 66., 72.), Do::Take(good), None);
    ui.cmd
        .entity(e)
        .observe(move |_: On<PointerDragStart>, mut desk: ResMut<Desk>| {
            desk.hold(good);
        })
        .observe(move |_: On<PointerOver>, mut desk: ResMut<Desk>| {
            if !desk.gear.pad() {
                desk.info = Some(good);
            }
        })
        .observe(move |_: On<PointerOut>, mut desk: ResMut<Desk>| {
            if desk.info == Some(good) && !desk.gear.pad() {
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
    Tile {
        good,
        e,
        at: Vec2::new(x, y),
    }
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

/// Monta a tela quando muda algo que mexe com ela toda.
pub fn draw(
    stage: Res<Stage>,
    studio: Res<Studio>,
    hands: Res<Hands>,
    clicks: Res<ButtonInput<MouseButton>>,
    bench: Res<bench::Bench>,
    mut desk: ResMut<Desk>,
    mut ui: Ui,
) {
    let desk = &mut *desk;
    let Some(tab) = desk.open else {
        if let Some(old) = desk.sheet.take() {
            ui.cmd.entity(old.root).despawn();
        }
        return;
    };
    let g = stage.game();
    // Trocar as teclas no meio de um clique faria o botão sumir debaixo dele.
    let clicked = clicks.get_pressed().next().is_some();
    let gears = match &desk.sheet {
        Some(s) if clicked => (s.sign.gear, s.sign.casts),
        _ => (desk.gear, hands.gear(MINE)),
    };
    let sign = Sign {
        tab,
        slot: desk.slot(tab),
        plans: g.kit.plans.clone(),
        circles: g.kit.circles.clone(),
        mirror: desk.mirror,
        undo: !desk.undo.is_empty(),
        gear: gears.0,
        casts: gears.1,
    };
    if desk.sheet.as_ref().is_none_or(|s| s.sign != sign) {
        if let Some(old) = desk.sheet.take() {
            ui.cmd.entity(old.root).despawn();
        }
        desk.sheet = Some(raise(&mut ui, &studio, &bench, &g, sign));
        desk.shown = None;
        desk.hand = None;
    }
}

/// Acerta o que muda sem montar nada. Vem depois de [`draw`], já com a tela nova no
/// lugar, para ela não piscar.
pub fn paint(
    stage: Res<Stage>,
    studio: Res<Studio>,
    mut desk: ResMut<Desk>,
    mut ui: Ui,
    mut b: Brush,
) {
    let desk = &mut *desk;
    let (Some(tab), Some(sheet)) = (desk.open, &desk.sheet) else {
        return;
    };
    let g = stage.game();
    let hand = desk.in_hand();
    // ---------- faixa ----------
    let (a, more, tone) = desk.words(&g);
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
    // ---------- paleta ----------
    let pad = sheet.sign.gear.pad();
    for t in &sheet.tiles {
        let on = hand == Some(t.good);
        // O direcional está aqui, mas a peça acabou ou foi largada.
        let stop = pad && hand.is_none() && desk.tile == Some(t.good);
        let hover = desk.info == Some(t.good);
        let edge = match () {
            () if on => GOLD,
            () if stop => CREAM,
            () if hover => MUTED,
            () => LINE,
        };
        b.border(t.e, color(edge));
        b.fill(t.e, color(if on { SELECTED } else { NAVY }));
        b.node(t.e, |n| {
            n.border = UiRect::all(px(if pad && (on || stop) { 2. } else { 1. }));
        });
    }
    // ---------- na mão ----------
    if desk.hand != hand {
        desk.hand = hand;
        if let Some(good) = hand {
            let image = studio.image(&ui.assets, super::pics::good(good));
            b.image(sheet.hand, image);
        }
    }
    let far = tab == Tab::Book && desk.cell.is_none() || tab == Tab::Shop && desk.face.is_none();
    b.show(sheet.hand, hand.is_some() && far && !pad);
    b.place(sheet.hand, desk.mouse + Vec2::new(-10., -10.), 1., 0.);
    // ---------- cursor da bancada ----------
    if let Some(face) = desk.face.filter(|_| desk.steered()) {
        let corners = bench::View::new(desk.orbit).corners(face, hand.is_some());
        for (i, e) in sheet.edges.iter().enumerate() {
            let (a, z) = (corners[i], corners[(i + 1) % 4]);
            let long = a.distance(z) + 3.;
            b.node(*e, |n| n.width = px(long));
            let at = (a + z) / 2. - Vec2::new(long, 4.) / 2.;
            b.place(*e, at, 1., (z - a).to_angle());
        }
    }
    for e in &sheet.edges {
        b.show(*e, desk.face.is_some() && desk.steered());
    }
    // ---------- rodapé do controle ----------
    if let [a, z] = sheet.verbs[..] {
        let held = hand.is_some();
        b.text(a, if held { "Encaixar" } else { "Pegar" });
        b.text(z, if held { "Largar" } else { "Sair" });
        b.show(sheet.exit, !held);
    }
    b.wide(sheet.wipe, desk.wipe);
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
    let shown = (about, desk.cell);
    if desk.shown != Some(shown) {
        desk.shown = Some(shown);
        ui.cmd.entity(sheet.card).despawn_related::<Children>();
        match tab {
            Tab::Shop => shop::card(&mut ui, &studio, sheet.card, &g, desk.slots[0], about),
            Tab::Book => book::card(&mut ui, &studio, sheet.card, &g, desk.slots[1], about),
        }
        if let Some(ghost) = sheet.ghost {
            ui.cmd.entity(ghost).despawn_related::<Children>();
            if let Some(k) = desk.cell {
                if let Some(r) = desk.rune {
                    book::piece(&mut ui, &studio, ghost, k, r, None, 0.55);
                }
                book::frame(&mut ui, &studio, ghost, k);
            }
        }
    }
}

/// Monta a tela inteira.
fn raise(ui: &mut Ui, studio: &Studio, bench: &bench::Bench, g: &Game, sign: Sign) -> Sheet {
    let (tab, gear) = (sign.tab, sign.gear);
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
    let swap = press(gear, "Tab", Knob::Select);
    let tabs = [
        ("Oficina", "r_rudeus", Tab::Shop, g.kit.bench, &swap),
        ("Grimório", "r_mine", Tab::Book, g.kit.book, &swap),
        ("Voltar", "", tab, true, &press(gear, "Esc", Knob::B)),
    ];
    let mut exit = Entity::PLACEHOLDER;
    for (i, (name, face, to, known, keys)) in tabs.into_iter().enumerate() {
        if !known {
            continue;
        }
        let back = face.is_empty();
        let (act, on) = if back {
            (Do::Close, false)
        } else {
            (Do::Go(to), to == tab)
        };
        let tone = on.then_some(if shop { GOLD } else { PINK });
        let e = button(
            ui,
            frame,
            rect(24. + i as f32 * 134., 10., 124., 50.),
            act,
            tone,
        );
        if back {
            let pic = super::pics::Pic::Icon(crate::game::ui::Icon::Aim);
            studio.pic(ui, e, rect(9., 9., 30., 30.), pic);
        } else {
            let mut node = rect(7., 7., 34., 34.);
            node.border_radius = BorderRadius::MAX;
            studio.pic(ui, e, node, super::pics::Pic::File(face));
        }
        // A aba aberta não precisa da tecla que leva até ela.
        let (y, c) = if on { (14., CREAM) } else { (4., MUTED) };
        let text = ui.label(e, 46., y, name, 15.5, c);
        ui.cmd.entity(text).insert(Pickable::IGNORE);
        if !on {
            // Fica com a última, que é a de voltar.
            exit = caps(ui, e, (46., 25.), keys, 17.);
        }
    }
    // No controle, LB e RB ficam nas pontas da fileira por onde andam.
    let (left, step) = if gear.pad() {
        (464., 190.)
    } else {
        (426., 210.)
    };
    if gear.pad() {
        for (x, b) in [(426., Knob::Lb), (1225., Knob::Rb)] {
            caps(ui, frame, (x, 22.), &press(gear, "", b), 24.);
        }
    }
    for i in 0..4 {
        let on = i == sign.slot;
        let tone = on.then_some(if shop { GOLD } else { PINK });
        let node = rect(left + i as f32 * step, 10., step - 10., 50.);
        let e = button(ui, frame, node, Do::Slot(i), tone);
        let name = if shop {
            shop::badge(ui, studio, e, i);
            let n = ui.label(e, 54., 5., (i + 1).to_string(), 12., GOLD);
            ui.cmd.entity(n).insert(Pickable::IGNORE);
            g.kit.plans[i].name()
        } else {
            book::badge(ui, studio, e, &g.kit.circles[i]);
            // Como se lança: a mesma tabela que o jogo usa.
            let seat = Seat {
                who: MINE,
                gear: sign.casts,
                ..default()
            };
            let line = caps(ui, e, (54., 3.), &keys(Deed::Cast(i), &seat), 17.);
            word(ui, line, "para lançar", 11.5, GOLD, false);
            let spell = crate::game::rules::spell::Spell::read(&g.kit.circles[i]);
            if spell.valid() || g.kit.circles[i].is_empty() {
                spell.name()
            } else {
                "Incompleta".into()
            }
        };
        let y = if shop { 20. } else { 24. };
        let e = ui.label(e, 54., y, name, 14.5, CREAM);
        ui.cmd.entity(e).insert(Pickable::IGNORE);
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
    let (tiles, ghost, edges) = if shop {
        let tiles = shop::shelf(ui, studio, frame, g);
        let edges = shop::table(ui, middle, bench, &sign);
        shop::sums(ui, studio, right, g, sign.slot);
        (tiles, None, edges)
    } else {
        let tiles = book::shelf(ui, studio, frame, g);
        let ghost = book::table(ui, studio, middle, g, sign.slot);
        book::sums(ui, studio, right, g, sign.slot);
        (tiles, Some(ghost), vec![])
    };
    // ---------- rodapé ----------
    ui.panel(frame, rect(-1280., 624., 3840., 800.), 0x101a2b, 1.);
    let verbs = legend(ui, frame, gear, shop);
    // ---------- botões da direita ----------
    let line = row(ui, frame, 10.);
    ui.cmd.entity(line).insert(Node {
        position_type: PositionType::Absolute,
        right: px(24),
        top: px(646),
        column_gap: px(10),
        ..default()
    });
    let mut wipe = Entity::PLACEHOLDER;
    let pad = gear.pad();
    let buttons = [
        (press(gear, "U", Knob::Lt), "Desfazer", Do::Undo, sign.undo),
        (
            if pad {
                press(gear, "", Knob::X)
            } else {
                vec![]
            },
            "Limpar",
            Do::Clear,
            true,
        ),
        (press(gear, "T", Knob::Start), "Pronto", Do::Close, true),
    ];
    for (keys, what, act, on) in buttons {
        let main = act == Do::Close;
        let node = Node {
            height: px(52),
            min_width: px(if main { 130 } else { 84 }),
            padding: UiRect::horizontal(px(15)),
            column_gap: px(8),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        };
        let e = button(ui, line, node, act, main.then_some(MINT));
        let c = if on { CREAM } else { 0x66758b };
        if act == Do::Clear {
            let node = Node {
                border_radius: BorderRadius::px(11., 3., 11., 3.),
                ..rect(0., 0., 0., 50.)
            };
            wipe = ui.panel(e, node, RED, 0.45);
            ui.cmd.entity(wipe).insert(Pickable::IGNORE);
        }
        for key in keys {
            cap(ui, e, key, 23.);
        }
        if act == Do::Clear && pad {
            word(ui, e, "Segure:", 13., MUTED, false);
        }
        word(ui, e, what, 15.5, c, false);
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
        edges,
        verbs,
        exit,
        wipe,
    }
}

/// Teclas soltas num canto. Devolve a fileira, para o texto que vier depois.
fn caps(ui: &mut Ui, parent: Entity, (x, y): (f32, f32), keys: &[Key], size: f32) -> Entity {
    let line = row(ui, parent, 3.);
    ui.cmd.entity(line).insert(Node {
        position_type: PositionType::Absolute,
        left: px(x),
        top: px(y),
        column_gap: px(5),
        align_items: AlignItems::Center,
        ..default()
    });
    for key in keys {
        cap(ui, line, *key, size);
    }
    line
}

/// O rodapé: o que cada tecla faz, na ordem em que se precisa. No controle, devolve os
/// textos de A e B, que mudam com a peça na mão.
fn legend(ui: &mut Ui, frame: Entity, gear: Gear, shop: bool) -> Vec<Entity> {
    use Key::{Cap, Left, Right};
    let pad = gear.pad();
    let on = |all: &[Knob]| {
        all.iter()
            .flat_map(|b| press(gear, "", *b))
            .collect::<Vec<_>>()
    };
    let rows = match (pad, shop) {
        (true, true) => [
            vec![
                (vec![], "Peça"),
                (on(&[Knob::LeftStick]), "Mover"),
                (on(&[Knob::A]), "Encaixar"),
                (on(&[Knob::X]), "Tirar"),
                (on(&[Knob::B]), "Largar"),
            ],
            vec![
                (on(&[Knob::Y]), "Virar"),
                (on(&[Knob::Rt]), "Espelho"),
                (on(&[Knob::RightStick]), "Girar a câmera"),
                (on(&[Knob::Lb, Knob::Rb]), "Projeto"),
            ],
        ],
        (true, false) => [
            vec![
                (vec![], "Peça"),
                (on(&[Knob::LeftStick]), "Mover"),
                (on(&[Knob::A]), "Encaixar"),
            ],
            vec![
                (on(&[Knob::X]), "Tirar"),
                (on(&[Knob::B]), "Largar"),
                (on(&[Knob::Lb, Knob::Rb]), "Magia"),
            ],
        ],
        (false, true) => [
            vec![
                (vec![Left], "Encaixar na face"),
                (vec![Right], "Tirar"),
                (vec![Cap("Arraste")], "Girar a câmera"),
            ],
            vec![
                (vec![Cap("R")], "Virar"),
                (vec![Cap("X")], "Espelho"),
                (vec![Cap("Q"), Cap("E")], "Peça"),
                (vec![Cap("1 a 4")], "Projeto"),
                (vec![Cap("Setas")], "Mover"),
                (vec![Cap("Espaço")], "Encaixar"),
            ],
        ],
        (false, false) => [
            vec![
                (vec![Cap("Arraste")], "ou clique para encaixar"),
                (vec![Right], "Tirar"),
                (vec![Cap("1 a 4")], "Magia"),
            ],
            vec![
                (vec![Cap("WASD")], "Mover"),
                (vec![Cap("Q"), Cap("E")], "Peça"),
                (vec![Cap("Espaço")], "Encaixar"),
                (vec![Cap("X")], "Tirar"),
            ],
        ],
    };
    let mut verbs = vec![];
    for (k, list) in rows.into_iter().enumerate() {
        let line = row(ui, frame, 8.);
        ui.cmd.entity(line).insert(Node {
            position_type: PositionType::Absolute,
            left: px(24),
            top: px(641. + k as f32 * 33.),
            column_gap: px(8),
            align_items: AlignItems::Center,
            ..default()
        });
        for (keys, what) in list {
            let hold = row(ui, line, 3.);
            if keys.is_empty() {
                dpad(ui, hold, 24.);
            }
            for key in keys {
                cap(ui, hold, key, 24.);
            }
            let e = word(ui, line, what, 14.5, MUTED, false);
            ui.cmd.entity(e).insert(Node {
                margin: UiRect::right(px(10)),
                ..default()
            });
            if pad && matches!(what, "Encaixar" | "Largar") {
                verbs.push(e);
            }
        }
    }
    verbs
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

#[cfg(test)]
mod tests {
    use super::*;
    use GamepadButton as B;

    const DT: f32 = 1. / 60.;

    struct Hand {
        pad: Gamepad,
        palm: Palm,
        tab: Tab,
    }

    impl Hand {
        fn new(tab: Tab) -> Self {
            let (pad, palm) = default();
            Self { pad, palm, tab }
        }
        fn read(&mut self) -> Vec<Do> {
            let acts = self.palm.read(&self.pad, self.tab, 0, DT);
            self.pad.digital_mut().clear();
            acts
        }
        /// Aperta, espera `n` quadros e solta.
        fn hold(&mut self, b: B, n: usize) -> Vec<Do> {
            self.pad.digital_mut().press(b);
            let mut acts: Vec<Do> = (0..n).flat_map(|_| self.read()).collect();
            self.pad.digital_mut().release(b);
            acts.extend(self.read());
            acts
        }
        fn tilt(&mut self, x: f32, y: f32) {
            let axes = [(GamepadAxis::LeftStickX, x), (GamepadAxis::LeftStickY, y)];
            for (axis, v) in axes {
                self.pad.analog_mut().set(axis, v);
            }
        }
    }

    #[test]
    fn each_button_does_one_thing() {
        let mut hand = Hand::new(Tab::Shop);
        hand.read();
        for (b, act) in [
            (B::South, Do::Place),
            (B::East, Do::Drop),
            (B::North, Do::Turn),
            (B::RightTrigger2, Do::Mirror),
            (B::LeftTrigger2, Do::Undo),
            (B::RightTrigger, Do::Slot(1)),
            (B::LeftTrigger, Do::Slot(3)),
            (B::Start, Do::Close),
            (B::DPadDown, Do::Shelf(IVec2::Y)),
            (B::DPadRight, Do::Shelf(IVec2::X)),
        ] {
            assert_eq!(hand.hold(b, 2), vec![act], "{b:?}");
        }
        // No livro não há o que virar nem espelhar.
        hand.tab = Tab::Book;
        assert_eq!(hand.hold(B::North, 2), vec![]);
        assert_eq!(hand.hold(B::RightTrigger2, 2), vec![]);
    }

    #[test]
    fn a_tap_on_x_removes_and_holding_it_clears() {
        let mut hand = Hand::new(Tab::Book);
        assert_eq!(hand.hold(B::West, 6), vec![Do::Remove]);
        assert_eq!(hand.hold(B::West, 60), vec![Do::Clear]);
        // Quem desistiu no meio não perde nada.
        assert_eq!(hand.hold(B::West, 30), vec![]);
    }

    #[test]
    fn a_stick_already_tilted_waits_to_be_released() {
        let mut hand = Hand::new(Tab::Shop);
        hand.tilt(1., 0.);
        for i in 0..90 {
            // Quem anda também entorta o caminho.
            hand.tilt((i as f32 * 0.1).cos(), (i as f32 * 0.1).sin());
            assert_eq!(hand.read(), vec![]);
        }
        hand.tilt(0., 0.);
        assert_eq!(hand.read(), vec![]);
        hand.tilt(0., 1.);
        assert_eq!(hand.read(), vec![Do::Move(IVec2::NEG_Y)]);
        // Segurar repete, e devagar no começo.
        let more: Vec<Do> = (0..42).flat_map(|_| hand.read()).collect();
        assert_eq!(more, vec![Do::Move(IVec2::NEG_Y); 4]);
    }
}
