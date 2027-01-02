//! A HUD: só fica na tela o que muda a próxima decisão. Um kit por herói nos cantos
//! de baixo, que entra na luta e sai sozinho. O resto aparece onde acontece. A dois,
//! cada um só vê as teclas do próprio aparelho.
mod bout;
mod kits;
mod thumbs;
mod tips;

use self::{
    kits::Kit,
    thumbs::Thumbs,
    tips::{Lesson, Prompt, Tip},
};
use super::{
    Body, Pose, Stage,
    cues::Air,
    hands::Hands,
    pics::{self, Pic, Shot, Studio},
    touch::{Fingers, Spot, Spots},
    widgets::*,
};
use crate::game::{
    camera::MainCamera,
    lang::{Lang, Spoken, t},
    prologue::{
        folk::{EXTRAS, Soul},
        game::{Game, Hint, Notice, Voice},
        kit::Good,
    },
    rules::{MINE, Phase, RUDEUS, boiler::Act, land::SCALE},
    ui::{CREAM, GOLD, INK, Icon, PINK, Screen, Ui, rect},
    visuals::{art::color, mine::face},
};
use bevy::{asset::LoadedFolder, prelude::*};
use std::f32::consts::PI;

const TITLE: f32 = 2.75;
/// Na ordem dos heróis: o nome na tabela de textos, o retrato e a cor de cada um.
pub const NAMES: [&str; 2] = ["heroi.rudeus", "heroi.mine"];
const FACES: [&str; 2] = ["r_rudeus", "r_mine"];
const TONES: [u32; 2] = [GOLD, PINK];

/// O retrato, o nome e a cor de quem fala.
fn bust(who: Voice) -> (&'static str, &'static str, u32) {
    use Soul::*;
    match who {
        Voice::Rudeus => (FACES[RUDEUS], NAMES[RUDEUS], TONES[RUDEUS]),
        Voice::Mine => (FACES[MINE], NAMES[MINE], TONES[MINE]),
        Voice::Passer => ("r_morador", "morador.alguem", CREAM),
        Voice::Folk(soul) => match soul {
            Varga => ("r_varga", "morador.varga", 0x8fc0e8),
            Odete => ("r_odete", "morador.odete", 0xf0b878),
            Brasa => ("r_brasa", "morador.brasa", 0xff8a4a),
            Selenio => ("r_selenio", "morador.selenio", 0xb49af0),
            Tico => ("r_tico", "morador.tico", 0x8ed8a0),
            Nilo => ("r_nilo", "morador.nilo", 0x7ab8c8),
            Iris => ("r_iris", "morador.iris", 0x7fe0c8),
            Faisca => ("r_faisca", "morador.faisca", 0x6fe6dc),
            Extra(n) => {
                let name = EXTRAS[n as usize];
                let known = PASSERS.iter().find(|p| p.0 == name);
                known.map_or(("r_morador", "morador.alguem", CREAM), |p| {
                    (p.1, p.2, CREAM)
                })
            }
        },
    }
}
/// Os figurantes que falam: o nome nas regras, o retrato e o nome na tabela de textos.
const PASSERS: [(&str, &str, &str); 16] = [
    ("guarda_da_muralha", "r_guarda", "morador.guarda"),
    ("guarda_do_portao", "r_portao", "morador.portao"),
    ("sargento", "r_sargento", "morador.sargento"),
    ("avo_do_lenco", "r_avo_lenco", "morador.avo_lenco"),
    ("viuva", "r_viuva", "morador.viuva"),
    ("avo_do_gorro", "r_avo_gorro", "morador.avo_gorro"),
    ("padeira", "r_padeira", "morador.padeira"),
    ("feirante", "r_feirante", "morador.feirante"),
    ("lavadeira", "r_lavadeira", "morador.lavadeira"),
    ("lenhador", "r_lenhador", "morador.lenhador"),
    ("relojoeiro", "r_relojoeiro", "morador.relojoeiro"),
    ("copista", "r_copista", "morador.copista"),
    ("caldeireira", "r_caldeireira", "morador.caldeireira"),
    ("runista", "r_runista", "morador.runista"),
    ("carregador", "r_morador", "morador.alguem"),
    ("escriba", "r_morador", "morador.alguem"),
];

/// O que as partes da HUD consultam neste quadro.
struct Now<'a> {
    g: &'a Game,
    studio: &'a Studio,
    /// O lugar de quem joga com cada herói.
    seats: [Seat; 2],
    /// Quem segura o botão de ver as teclas e os números.
    see: [bool; 2],
    screen: Vec2,
    /// Os botões da tela de toque: onde estão e o que os dedos fazem neles.
    places: Spots,
    fingers: &'a Fingers,
    dt: f32,
}

impl Now<'_> {
    /// Quem lê o que é deste herói: a dois, quem joga com ele. Sozinho, o jogador.
    fn reader(&self, hero: usize) -> &Seat {
        &self.seats[if self.g.coop { hero } else { self.g.who }]
    }
    /// Alguém joga com os dedos na tela?
    fn touch(&self) -> bool {
        self.seats.iter().any(|s| s.gear.touch())
    }
}

/// As teclas de uma ação, se ela serve para algo agora. `keys` só sabe do lugar de quem
/// joga; aqui entra o resto da partida.
fn usable(g: &Game, deed: Deed, s: &Seat) -> Vec<Key> {
    let chase = g.world.fleeing;
    // Quem chama máquina é o Rudeus, e do volante ou caído ele não chama.
    let [rudeus, mine] = &g.world.heroes;
    let builds = g.kit.bench && rudeus.able() && rudeus.ride.is_none();
    let spell = |i| mine.able() && g.fits(MINE, i);
    // Escolher só faz falta com mais de uma opção.
    let many = |kind| (0..4).filter(|&i| g.fits(kind, i)).count() > 1;
    // Com o fantasma na mão ninguém bate nem lança, e o direcional não pede. No toque os
    // botões ficam no lugar deles.
    let busy = g.ghost.is_some() && s.who == g.lead() && !s.gear.touch();
    let on = match deed {
        Deed::Hammer | Deed::Guard => !busy,
        Deed::Walk => !chase && (!s.rides || s.who == RUDEUS || s.crew),
        Deed::Sway => chase,
        // A dois, quem dirige não lança nada.
        Deed::Aim => !s.coop || !s.rides || s.who == MINE,
        Deed::Cast(i) => !busy && spell(i),
        Deed::Ask(i) => !(busy && s.gear.pad()) && spell(i),
        Deed::Summon(i) => builds && g.fits(RUDEUS, i),
        Deed::Pick if s.who == RUDEUS => many(MINE),
        Deed::Pick | Deed::Next => builds && many(RUDEUS),
        Deed::Mount | Deed::Recall => g.kit.bench && !chase,
        Deed::Bench => (g.kit.bench || g.kit.book) && !chase,
        Deed::Swap => !chase,
        _ => true,
    };
    if on { keys(deed, s) } else { vec![] }
}

/// Os botões da tela de toque que servem a quem está neste lugar.
pub fn spots(g: &Game, s: &Seat) -> Vec<Spot> {
    use Deed::*;
    let four = (0..4).flat_map(|i| [Ask(i), Cast(i), Summon(i)]);
    let rest = [
        Walk, Sway, Hammer, Guard, Dodge, Mount, Heal, Swap, See, Bench, Pause, Skip, Spin, Cancel,
    ];
    let mut all = vec![];
    for d in rest.into_iter().chain(four) {
        let fits = match d {
            // Na cena só se passa a fala.
            Skip | Pause => true,
            _ if g.scene => false,
            Spin | Cancel => g.ghost.is_some() && s.who == g.lead(),
            _ => true,
        };
        for key in usable(g, d, s).into_iter().filter(|_| fits) {
            if let Key::Spot(spot) = key
                && !all.contains(&spot)
            {
                all.push(spot);
            }
        }
    }
    all
}

/// O que troca a máquina ou a magia escolhida, para quem está neste lugar.
fn change(kind: usize, s: &Seat) -> Deed {
    if kind == RUDEUS && s.who == RUDEUS {
        Deed::Next
    } else {
        Deed::Pick
    }
}

/// Com conversa no ar, o botão que passa a fala não faz mais nada.
fn taken(g: &Game, held: &[Key], s: &Seat) -> bool {
    !g.quiet() && keys(Deed::Skip, s) == held
}

struct Talk {
    root: Entity,
    face: Entity,
    /// A tecla que passa a fala, de quem mexeu por último.
    skip: Entity,
    keys: Vec<Key>,
    said: Entity,
    rest: Entity,
    serial: u32,
    left: f32,
    top: bool,
}

struct Pointer {
    root: Entity,
    disc: Entity,
    arrow: Entity,
    head: Entity,
    pic: Entity,
    gem: Entity,
}

#[derive(Resource)]
pub struct Hud {
    /// Os desenhos ficam carregados, senão o primeiro uso de cada um pisca vazio.
    _pictures: Handle<LoadedFolder>,
    /// O nó de fora, que se apaga, e o de dentro.
    top: Entity,
    root: Entity,
    kits: [Option<Kit>; 2],
    thumbs: Thumbs,
    /// Onde estão a conversa e o aviso de subir, para os dedos.
    talk_at: Option<Rect>,
    board_at: Option<Rect>,
    bars: [Entity; 2],
    bars_in: f32,
    curtain: Entity,
    edge: Entity,
    title: [Entity; 5],
    title_at: (u32, f32),
    talk: Option<Talk>,
    tips: [Option<Tip>; 2],
    lesson: Option<Lesson>,
    found: Vec<(Good, Entity, Entity, Entity)>,
    /// Em que língua o que se achou está escrito.
    spoken: Lang,
    parts: Entity,
    /// Os quatro quartos da vida da Caldeira: moldura, vida e o rastro do que saiu.
    limbs: Vec<(Entity, Entity, Entity)>,
    /// O retrato dela em camadas, na mesma ordem dos quartos. O corpo é o último.
    layers: Vec<Entity>,
    drained: [f32; 4],
    pointers: Vec<Pointer>,
    prompts: [Prompt; 2],
    numbers: Vec<Entity>,
    signal: Entity,
    signal_left: f32,
    told: Option<Notice>,
    aim: Entity,
    aim_sign: Option<Load>,
    last: f32,
    last_charge: u32,
    last_pick: [usize; 2],
    clock: f32,
    mark: Option<(Vec2, f32)>,
    /// A sopa: o quadro, a barra do calor e as três panelas.
    soup: Option<(Entity, Entity, [Entity; 3])>,
    /// O treino do pátio e o desafio que acabou de ser cumprido.
    bout: Option<bout::Board>,
    boast: Option<bout::Boast>,
}

/// O que se escreve ao lado do fantasma: a máquina, a Carga em uso, as que voltam para
/// a mochila e as teclas.
#[derive(PartialEq)]
struct Load {
    slot: usize,
    used: u32,
    back: Vec<usize>,
    acts: Vec<(Tag, Vec<Key>)>,
}

/// Um comando do fantasma é um desenho ou uma palavra.
#[derive(Clone, Copy, PartialEq)]
enum Tag {
    Pic(&'static str),
    Word(&'static str),
}

impl Hud {
    /// Alguém usou o kit: ele volta à tela.
    fn wake(&mut self) {
        self.last = self.clock;
    }
}

pub fn build(mut ui: Ui, studio: Res<Studio>) {
    let (top, root) = wide(&mut ui, 4);
    let pictures = ui.assets.load_folder("ui/hud");
    let all = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    let edge = studio.pic(&mut ui, root, all.clone(), Pic::File("vinheta"));
    ui.cmd.entity(edge).insert(Visibility::Hidden);
    let mut numbers = vec![];
    for _ in 0..14 {
        let e = ui.label(root, 0., 0., "", 21., CREAM);
        ui.cmd.entity(e).insert((shadow(), Visibility::Hidden));
        numbers.push(e);
    }
    let pointers = (0..12).map(|_| pointer(&mut ui, &studio, root)).collect();
    let prompts = [(); 2].map(|()| tips::prompt(&mut ui, root));
    let signal = loose(&mut ui, root, 0., 0.);
    let aim = loose(&mut ui, root, 0., 0.);
    // Esperam do lado de fora da janela, em cima e embaixo.
    let thumbs = Thumbs::new(&mut ui, &studio, root);
    let bars = [px(-760), percent(100)].map(|top| {
        let node = Node {
            top,
            height: px(760),
            ..all.clone()
        };
        ui.panel(root, node, 0x05080f, 1.)
    });
    let title = title(&mut ui, &studio, root);
    let parts = ui
        .cmd
        .spawn((
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                top: px(8),
                width: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                column_gap: px(6),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .id();
    let curtain = ui.panel(root, all, 0x05080f, 1.);
    ui.cmd.entity(curtain).insert(GlobalZIndex(30));
    ui.cmd.insert_resource(Hud {
        _pictures: pictures,
        top,
        root,
        kits: [None, None],
        thumbs,
        talk_at: None,
        board_at: None,
        bars,
        bars_in: 0.,
        curtain,
        edge,
        title,
        title_at: (0, 99.),
        talk: None,
        tips: [None, None],
        lesson: None,
        found: vec![],
        spoken: default(),
        parts,
        limbs: vec![],
        layers: vec![],
        drained: [1.; 4],
        pointers,
        prompts,
        numbers,
        signal,
        signal_left: 0.,
        told: None,
        aim,
        aim_sign: None,
        last: -99.,
        last_charge: 0,
        last_pick: [0; 2],
        clock: 0.,
        mark: None,
        soup: None,
        bout: None,
        boast: None,
    });
}

pub fn close(mut commands: Commands, hud: Option<Res<Hud>>) {
    if let Some(hud) = hud {
        commands.entity(hud.top).despawn();
    }
    commands.remove_resource::<Hud>();
}

fn title(ui: &mut Ui, studio: &Studio, root: Entity) -> [Entity; 5] {
    let shade = studio.pic(ui, root, centered(4., 920., 270.), Pic::File("sombra"));
    let hold = ui
        .cmd
        .spawn((
            ChildOf(root),
            Node {
                height: auto(),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..centered(74., 1000., 0.)
            },
            Pickable::IGNORE,
        ))
        .id();
    let over = word(ui, hold, "", 15., GOLD, false);
    let name = word(ui, hold, "", 46., CREAM, true);
    let line = studio.pic(
        ui,
        hold,
        Node {
            width: px(340),
            height: px(62),
            ..default()
        },
        Pic::File("orn_titulo"),
    );
    [shade, hold, over, name, line]
}

fn pointer(ui: &mut Ui, studio: &Studio, root: Entity) -> Pointer {
    let e = loose(ui, root, 0., 0.);
    let arrow = ui
        .cmd
        .spawn((ChildOf(e), rect(-40., -40., 80., 80.), Pickable::IGNORE))
        .id();
    let head = studio.pic(ui, arrow, rect(64., 32., 13., 16.), Pic::File("seta"));
    let mut node = rect(-21., -21., 42., 42.);
    node.border = UiRect::all(px(3));
    node.border_radius = BorderRadius::MAX;
    let disc = ui.panel(e, node, 0x0b1424, 1.);
    ui.cmd.entity(disc).insert(BorderColor::all(color(GOLD)));
    let mut node = rect(-18., -18., 36., 36.);
    node.border_radius = BorderRadius::MAX;
    let pic = studio.pic(ui, e, node, Pic::File("r_mine"));
    let gem = studio.pic(ui, e, rect(-13., -20., 26., 40.), Pic::File("marca"));
    Pointer {
        root: e,
        disc,
        arrow,
        head,
        pic,
        gem,
    }
}

/// Selo com o número dentro: coração, engrenagem ou cristal.
fn seal(ui: &mut Ui, studio: &Studio, parent: Entity, name: &'static str, size: f32) -> Entity {
    let e = studio.pic(
        ui,
        parent,
        Node {
            width: px(size),
            height: px(size),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pic::File(name),
    );
    word(ui, e, "", size * 0.36, CREAM, false)
}

type Eye<'w, 's> = Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<MainCamera>>;

#[allow(clippy::too_many_arguments)]
pub fn refresh(
    time: Res<Time>,
    stage: Res<Stage>,
    studio: Res<Studio>,
    air: Res<Air>,
    hands: Res<Hands>,
    (screen, zoom): (Res<Screen>, Res<UiScale>),
    spoken: Res<Spoken>,
    mut fingers: ResMut<Fingers>,
    camera: Eye,
    mut hud: ResMut<Hud>,
    mut ui: Ui,
    mut b: Brush,
) {
    let g = stage.game();
    let g = &*g;
    let now = Now {
        g,
        studio: &studio,
        seats: [RUDEUS, MINE].map(|i| Seat::of(g, &hands, i)),
        see: stage.see.map(|see| see && !g.scene),
        screen: screen.0,
        places: Spots::new(screen.0, zoom.0, g),
        fingers: &fingers,
        dt: time.delta_secs().min(0.1),
    };
    let hud = &mut *hud;
    hud.clock += now.dt;
    let sight = Sight {
        camera: camera.0,
        eye: camera.1,
    };
    b.show(hud.root, !stage.halted);
    (hud.talk_at, hud.board_at) = (None, None);
    kits::draw(hud, &mut ui, &mut b, &now);
    thumbs::draw(hud, &ui, &mut b, &now);
    screens(hud, &mut b, &now);
    talk(hud, &mut ui, &mut b, &now, &now.seats[hands.actor(g)]);
    tips::draw(hud, &mut ui, &mut b, &now);
    found(hud, &mut ui, &mut b, &studio, g, spoken.0);
    limbs(hud, &mut ui, &mut b, &now);
    around(hud, &ui, &mut b, &stage, &now, &sight);
    tips::boarding(hud, &mut ui, &mut b, &now, &sight);
    warmth(hud, &mut ui, &mut b, &now);
    bout::draw(hud, &mut ui, &mut b, &now);
    signal(hud, &mut ui, &mut b, &stage, &now, &sight);
    aiming(hud, &mut ui, &mut b, &now, &sight);
    for (k, e) in hud.numbers.iter().enumerate() {
        // Só a pancada forte vira número.
        let hit = air.numbers.iter().filter(|n| n.1 >= 25.).nth(k);
        b.show(*e, hit.is_some());
        let Some((at, value, age, strong)) = hit else {
            continue;
        };
        let p = sight.at(*at);
        let pop = 1. + (1. - (age / 0.14).min(1.)) * 0.7;
        b.text(*e, &format!("{}", value.round()));
        b.place(*e, p - Vec2::new(13., 13.), pop, 0.);
        let c = color(if *strong { 0xffd25a } else { CREAM });
        b.ink(*e, c.with_alpha(((0.8 - age) * 4.).clamp(0., 1.)));
    }
    let (talk, board) = (hud.talk_at, hud.board_at);
    (fingers.talk, fingers.board) = (talk, board);
}

/// Faixas de cena, cortina, título e a borda vermelha.
fn screens(hud: &mut Hud, b: &mut Brush, now: &Now) {
    let (g, dt) = (now.g, now.dt);
    let goal = f32::from(g.scene);
    hud.bars_in += (goal - hud.bars_in) * (1. - (-9. * dt).exp());
    let h = 74. * hud.bars_in;
    b.place(hud.bars[0], Vec2::new(0., h), 1., 0.);
    b.place(hud.bars[1], Vec2::new(0., -h), 1., 0.);
    for e in hud.bars {
        b.show(e, hud.bars_in > 0.01);
    }
    let dark = g.curtain.map_or(0., |c| c.alpha());
    b.show(hud.curtain, dark > 0.002);
    b.fill(hud.curtain, color(0x05080f).with_alpha(dark));

    // ---------- título ----------
    if hud.title_at.0 != g.titles && dark < 0.4 {
        hud.title_at = (g.titles, 0.);
    }
    hud.title_at.1 += dt;
    let t = hud.title_at.1;
    let total = 0.3 + TITLE;
    let alpha = (t / 0.3).min(1.).min((total + 0.5 - t) / 0.5).max(0.);
    let [shade, hold, over, name, line] = hud.title;
    let on = alpha > 0.002 && g.title.is_some();
    b.show(shade, on);
    b.show(hold, on);
    if let Some((above, what, bad)) = g.title.filter(|_| on) {
        b.text(over, above.map_or("", |k| t!(k)));
        b.text(name, t!(what));
        let c = color(if bad { 0xff8a7a } else { CREAM });
        b.ink(name, c.with_alpha(alpha));
        b.ink(over, color(GOLD).with_alpha(alpha));
        b.tint(shade, color(INK).with_alpha(alpha * 0.82));
        b.tint(line, Color::WHITE.with_alpha(alpha));
        b.place(name, Vec2::ZERO, 0.96 + 0.09 * (t / 5.).min(1.), 0.);
        let open = 1. - (1. - (t / 0.55).min(1.)).powi(3);
        b.node(line, |n| n.width = px(340. * open.max(0.02)));
    }

    // ---------- pouca vida ----------
    let h = &g.world.heroes[g.who];
    let low = !g.coop && h.down <= 0. && h.hp / h.max < 0.35 && !g.scene;
    b.show(hud.edge, low);
    if low {
        let t = (hud.clock / 1.65).fract();
        let beat = 0.42 + 0.34 * (1. - (t / 0.3).min(1.));
        b.tint(hud.edge, color(0xc4231c).with_alpha(beat));
    }
}

/// A caixa de conversa. `s` é de quem mexeu por último, para a tecla de passar.
fn talk(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now, s: &Seat) {
    let (g, studio, dt) = (now.g, now.studio, now.dt);
    let top = g.world.fleeing;
    // No toque os rostos ficam no alto, e a conversa da fuga embaixo deles.
    let high = if now.touch() {
        168. * now.places.k
    } else {
        18.
    };
    if let Some(l) = &g.line
        && hud
            .talk
            .as_ref()
            .is_none_or(|t| t.serial != l.serial || t.top != top)
    {
        if let Some(old) = hud.talk.take() {
            ui.cmd.entity(old.root).despawn();
        }
        let left = l.who == Voice::Rudeus;
        let (photo, name, tone) = bust(l.who);
        let mut node = Node {
            align_items: AlignItems::Center,
            column_gap: px(13),
            min_height: px(86),
            border: UiRect::all(px(2)),
            padding: UiRect::axes(px(15), px(10)),
            flex_direction: if left {
                FlexDirection::Row
            } else {
                FlexDirection::RowReverse
            },
            border_radius: if left {
                BorderRadius::px(22., 7., 22., 7.)
            } else {
                BorderRadius::px(7., 22., 7., 22.)
            },
            ..centered(0., 452., 0.)
        };
        node.height = auto();
        // Na fuga o alto do meio é dela, e o lado esquerdo é só lava.
        if top {
            (node.left, node.margin) = (px(18), default());
            node.width = px(346);
        }
        node.top = if top { px(high) } else { auto() };
        node.bottom = if top { auto() } else { px(22) };
        let root = ui.panel(hud.root, node, 0x0b1424, 0.94);
        ui.cmd
            .entity(root)
            .insert((BorderColor::all(color(tone)), Pickable::IGNORE));
        let mut node = Node {
            width: px(67),
            height: px(67),
            flex_shrink: 0.,
            border: UiRect::all(px(2.5)),
            border_radius: BorderRadius::MAX,
            ..default()
        };
        node.overflow = Overflow::clip();
        // O retrato cora junto com ela, mas só na conversa.
        let red = l.who == Voice::Mine && face::shy(face::mood(l.mood)).0 >= 0.6;
        let photo = if red { "r_mine_corada" } else { photo };
        let face = studio.pic(ui, root, node, Pic::File(photo));
        ui.cmd.entity(face).insert(BorderColor::all(color(tone)));
        let side = ui
            .cmd
            .spawn((
                ChildOf(root),
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    flex_basis: px(0),
                    ..default()
                },
            ))
            .id();
        // O nome de um lado e, sem chamar a atenção, a tecla de passar do outro.
        let head = row(ui, side, 0.);
        ui.cmd.entity(head).insert(Node {
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            height: px(20),
            ..default()
        });
        word(ui, head, t!(name), 14., tone, false);
        let skip = row(ui, head, 3.);
        let text = ui.label(side, 0., 0., "", 17., CREAM);
        let font = ui.font(15.).with_font_size(17.);
        // O texto inteiro já ocupa o lugar, para a caixa não crescer com as letras.
        ui.cmd.entity(text).insert((
            Node::default(),
            TextLayout::default(),
            font.clone(),
            bevy::text::LineHeight::RelativeToFont(1.3),
        ));
        let said = ui
            .cmd
            .spawn((
                ChildOf(text),
                TextSpan::default(),
                font.clone(),
                TextColor(color(CREAM)),
            ))
            .id();
        let rest = ui
            .cmd
            .spawn((
                ChildOf(text),
                TextSpan::new(l.text()),
                font,
                TextColor(Color::NONE),
            ))
            .id();
        hud.talk = Some(Talk {
            root,
            face,
            skip,
            keys: vec![],
            said,
            rest,
            serial: l.serial,
            left: 0.,
            top,
        });
    }
    let bars = hud.bars_in;
    let Some(t) = &mut hud.talk else { return };
    match &g.line {
        Some(l) if l.serial == t.serial => {
            let text = l.text();
            let n = text
                .char_indices()
                .nth(l.shown as usize)
                .map_or(text.len(), |c| c.0);
            b.span(t.said, &text[..n]);
            b.span(t.rest, &text[n..]);
            t.left = (t.left + dt / 0.2).min(1.);
        }
        _ => t.left -= dt / 0.2,
    }
    if t.left <= 0. && g.line.is_none() {
        let old = hud.talk.take().unwrap();
        ui.cmd.entity(old.root).despawn();
        return;
    }
    let keys = usable(g, Deed::Skip, s);
    if t.keys != keys {
        ui.cmd.entity(t.skip).despawn_related::<Children>();
        for key in &keys {
            cap(ui, t.skip, *key, key.tall(16.));
        }
        t.keys = keys;
    }
    // Nas cenas a caixa sobe para dar lugar à faixa preta.
    let lift = if t.top { 0. } else { -70. * bars };
    if g.line.is_some() {
        let Vec2 { x: w, y: h } = now.screen;
        hud.talk_at = Some(match t.top {
            true => Rect::new(18., high, 364., high + 100.),
            false => {
                let y = h - 18. + lift;
                Rect::new(w / 2. - 226., y - 100., w / 2. + 226., y)
            }
        });
    }
    let k = t.left.clamp(0., 1.);
    let away = (1. - k) * (1. - k) * if t.top { -130. - high } else { 130. };
    b.place(t.root, Vec2::new(0., away + lift), 1., 0.);
    let pop = ((k * PI).sin() * 0.12).max(0.);
    b.place(t.face, Vec2::ZERO, 1. + pop, -pop * 0.4);
}

fn found(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, studio: &Studio, g: &Game, lang: Lang) {
    let same =
        hud.found.len() == g.found.len() && hud.found.iter().zip(&g.found).all(|(a, f)| a.0 == f.0);
    if !same || hud.spoken != lang {
        hud.spoken = lang;
        if let Some(first) = hud.found.first() {
            ui.cmd.entity(first.3).despawn();
        }
        hud.found.clear();
        if g.found.is_empty() {
            return;
        }
        let holder = ui
            .cmd
            .spawn((
                ChildOf(hud.root),
                Node {
                    position_type: PositionType::Absolute,
                    top: px(92),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    column_gap: px(26),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        for (good, n, _) in &g.found {
            let e = ui
                .cmd
                .spawn((
                    ChildOf(holder),
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .id();
            let halo = studio.pic(
                ui,
                e,
                Node {
                    width: px(108),
                    height: px(96),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pic::File("sombra"),
            );
            ui.cmd.entity(halo).insert(ImageNode {
                color: color(0xffe7a8).with_alpha(0.62),
                ..studio.image(&ui.assets, Pic::File("sombra"))
            });
            let node = Node {
                width: px(82),
                height: px(82),
                ..default()
            };
            studio.pic(ui, halo, node, pics::good(*good));
            let line = row(ui, e, 7.);
            word(ui, line, good.name(), 20., CREAM, true);
            if *n > 1 {
                word(ui, line, &format!("×{n}"), 20., GOLD, true);
            }
            hud.found.push((*good, e, halo, holder));
        }
    }
    let low = hud.title_at.1 < TITLE + 0.8 && g.title.is_some();
    for ((_, e, _, holder), (_, _, left)) in hud.found.iter().zip(&g.found) {
        let t = 3.6 - left;
        let grow = 1. - (1. - (t / 0.4).clamp(0., 1.)).powi(3);
        let pop = grow + (grow * PI).sin() * 0.16;
        let gone = 1. - (left / 0.4).clamp(0., 1.);
        let at = Vec2::new(0., (1. - grow) * 30. - gone * 30.);
        b.place(*e, at, (0.3 + 0.7 * pop) * (1. - gone * 0.9), 0.);
        b.place(*holder, Vec2::new(0., if low { 122. } else { 0. }), 1., 0.);
    }
}

/// Quanto a sopa ainda está quente, e quantas panelas faltam entregar.
fn warmth(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now) {
    let (g, studio) = (now.g, now.studio);
    let pots = g.cargo().pots as usize;
    let on = pots > 0 && !g.scene;
    if !on {
        if let Some((root, ..)) = hud.soup {
            b.show(root, false);
        }
        return;
    }
    let (root, fill, all) = *hud.soup.get_or_insert_with(|| {
        let node = Node {
            top: px(14),
            height: px(44),
            padding: UiRect::axes(px(12), px(6)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: px(8),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::all(px(12)),
            ..centered(0., 268., 44.)
        };
        let root = ui.panel(hud.root, node, 0x0b1424, 0.86);
        ui.cmd
            .entity(root)
            .insert((BorderColor::all(color(0x5a4636)), Pickable::IGNORE));
        let all = [(); 3].map(|()| {
            let node = Node {
                width: px(30),
                height: px(30),
                flex_shrink: 0.,
                ..default()
            };
            studio.pic(ui, root, node, Pic::File("i_panela"))
        });
        let node = Node {
            width: px(128),
            height: px(12),
            border: UiRect::all(px(1.5)),
            border_radius: BorderRadius::all(px(6)),
            overflow: Overflow::clip(),
            ..default()
        };
        let bar = ui.panel(root, node, INK, 1.);
        ui.cmd.entity(bar).insert(BorderColor::all(color(0x6a4a44)));
        let node = Node {
            width: percent(100),
            height: percent(100),
            ..default()
        };
        (root, ui.panel(bar, node, 0xff8a3a, 1.), all)
    });
    b.show(root, true);
    for (k, e) in all.into_iter().enumerate() {
        let c = if k < pots {
            Color::WHITE
        } else {
            Color::srgba(0.4, 0.45, 0.55, 0.35)
        };
        b.tint(e, c);
    }
    b.wide(fill, g.heat);
    // De laranja a azul, e pulsando quando falta pouco.
    let cold = color(0x6aa8e0).to_linear();
    let warm = color(0xff8a3a)
        .to_linear()
        .mix(&cold, 1. - (g.heat * 1.6).min(1.));
    let beat = if g.heat < 0.25 {
        0.7 + 0.3 * (hud.clock * 8.).sin()
    } else {
        1.
    };
    b.fill(fill, Color::from(warm).with_alpha(beat));
}

/// A vida da Caldeira: o retrato dela, que perde as peças junto com o corpo, e uma
/// barra em quatro quartos. A placa, os dois braços e a Fornalha.
fn limbs(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now) {
    const PORTRAIT: f32 = 136.;
    let (g, studio, dt) = (now.g, now.studio, now.dt);
    let w = &g.world;
    let boss = w.boiler.as_ref().filter(|b| !b.over && !g.scene);
    // O nome dela vem antes. A barra espera o título sair.
    let titled = g.title.is_some() && hud.title_at.1 < TITLE + 0.6;
    b.show(hud.parts, boss.is_some() && !titled);
    let Some(boss) = boss else {
        hud.drained = [1.; 4];
        return;
    };
    if hud.limbs.is_empty() {
        let frame = Node {
            width: px(PORTRAIT),
            height: px(PORTRAIT),
            // O desenho tem folga em cima e embaixo, e só no retrato.
            margin: UiRect::vertical(px(-22)),
            ..default()
        };
        let portrait = ui.panel(hud.parts, frame, 0, 0.);
        let mut layer = |name| {
            let node = rect(0., 0., PORTRAIT, PORTRAIT);
            studio.pic(ui, portrait, node, Pic::File(name))
        };
        let body = layer("caldeira_corpo");
        hud.layers = ["caldeira_placa", "caldeira_braco_d", "caldeira_braco_e"]
            .map(&mut layer)
            .to_vec();
        hud.layers.push(body);
        for k in 0..4 {
            let radius = match k {
                0 => BorderRadius::px(10., 3., 3., 10.),
                3 => BorderRadius::px(3., 10., 10., 3.),
                _ => BorderRadius::all(px(3)),
            };
            let node = Node {
                width: px(112),
                height: px(18),
                border: UiRect::all(px(2)),
                border_radius: radius,
                overflow: Overflow::clip(),
                ..default()
            };
            let cell = ui.panel(hud.parts, node, INK, 0.9);
            let mut stripe = |c| {
                let node = Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                };
                ui.panel(cell, node, c, 1.)
            };
            let trail = stripe(0xffe9c8);
            let fill = stripe(0xff6a3a);
            hud.limbs.push((cell, fill, trail));
        }
    }
    let part = |id: u32| w.foe(id).filter(|f| !f.dead).map_or(0., |f| f.hp / f.max);
    let hands = boss.hands.each_ref().map(|h| {
        let v = if h.alive { part(h.part) } else { 0. };
        let mine = usize::from(h.side > 0.) == boss.arm;
        let tone = match boss.act {
            Act::Held if mine => 2,
            Act::Stuck if mine => 1,
            _ => 0,
        };
        (v, tone)
    });
    let live = f32::from(boss.act != Act::Panic);
    let bare = u8::from(boss.exposed(w) && boss.chase.is_none());
    // Visto de frente, o braço direito dela fica à esquerda da tela.
    let all = [
        (
            part(boss.plate),
            u8::from(boss.open || boss.chase.is_some()),
        ),
        hands[1],
        hands[0],
        (part(boss.furnace), bare),
    ]
    .map(|(v, tone)| (v * live, tone));
    let beat = 0.5 + 0.5 * (hud.clock * 7.).sin();
    for (k, (v, tone)) in all.into_iter().enumerate() {
        let (cell, fill, trail) = hud.limbs[k];
        // O rastro claro mostra o tamanho da pancada antes de sumir.
        let old = &mut hud.drained[k];
        *old = if v > *old {
            v
        } else {
            *old - (*old - v) * (1. - (-3.5 * dt).exp())
        };
        b.wide(fill, v);
        b.wide(trail, *old);
        let gone = v <= 0.;
        let edge = match tone {
            _ if gone => 0x3a2c33,
            1 => 0xffd25a,
            2 => 0x9ff6ff,
            _ => 0x6a4a44,
        };
        b.border(cell, color(edge));
        // Na silhueta, a parte aberta pulsa e a que caiu some.
        let tint = match tone {
            _ if gone && k < 3 => Color::NONE,
            0 => Color::WHITE,
            _ => {
                let glow = color(edge).to_linear() * (0.4 + beat * 0.9);
                Color::from(LinearRgba::WHITE.mix(&glow, 0.55).with_alpha(1.))
            }
        };
        b.tint(hud.layers[k], tint);
    }
}

/// Setas na borda e a marca do caminho.
fn around(hud: &mut Hud, ui: &Ui, b: &mut Brush, stage: &Stage, now: &Now, sight: &Sight) {
    let (g, studio) = (now.g, now.studio);
    let w = &g.world;
    let Vec2 { x: wide, y: tall } = now.screen;
    // Lugar, desenho, cor e se a marca aparece também dentro da tela.
    let mut all: Vec<(Vec2, Option<Pic>, u32, bool)> = vec![];
    if !g.scene && !w.fleeing {
        let other = 1 - g.who;
        let h = &w.heroes[other];
        if h.sinking <= 0. && !g.coop {
            let now = Pose {
                at: h.pos(),
                angle: 0.,
            };
            let at = stage.seen(Body::Hero(other), now).0 + Vec3::Y;
            let weak = h.down > 0. || h.hp < 35.;
            let tone = if weak { 0xff5a45 } else { TONES[other] };
            all.push((sight.at(at), Some(Pic::File(FACES[other])), tone, false));
        }
        let alive: Vec<_> = w.foes.iter().filter(|f| f.fights() && !f.asleep).collect();
        if alive.len() <= 3 && w.arrivals.is_empty() && w.boiler.is_none() {
            for f in alive {
                all.push((sight.at(f.chest() * SCALE), None, 0xff6a4a, false));
            }
        }
        // Quem já está com a tecla de conversar em cima não precisa da marca.
        let near: Vec<_> = [RUDEUS, MINE]
            .into_iter()
            .filter(|i| g.coop || *i == g.who)
            .filter_map(|i| Some(g.folk[g.listener(i)?].soul))
            .collect();
        for goal in g.goals() {
            if goal.here && near.contains(&goal.soul) {
                continue;
            }
            // Quem chama tem o balão em cima da cabeça. Uma porta, a marca de sempre.
            let (photo, _, tone) = bust(Voice::Folk(goal.soul));
            let up = if goal.here {
                goal.soul.size() * 2.3 + 0.35
            } else {
                2.7
            };
            let at = sight.at(goal.at * SCALE + Vec3::Y * up);
            all.push((at, Some(Pic::File(photo)), tone, true));
        }
        if let Some((p, y)) = g.mark.filter(|_| w.living() == 0) {
            let at = Vec3::new(p.x, w.ground(p, 0.).y + y, p.y) * SCALE + Vec3::Y * 0.9;
            // Um respiro antes de apontar o caminho.
            let since = match hud.mark {
                Some((q, t)) if q == p => t,
                _ => hud.clock,
            };
            hud.mark = Some((p, since));
            if hud.clock - since > 1.2 {
                all.push((sight.at(at), None, 0xffcf7f, true));
            }
        } else {
            hud.mark = None;
        }
        if let Some(boss) = w.boiler.as_ref().filter(|b| b.act == Act::Held && !b.over) {
            let p = boss.hands[boss.arm].at;
            let at = Vec3::new(p.x * SCALE, boss.ground * SCALE + 2.6, p.y * SCALE);
            all.push((sight.at(at), None, 0x9ff6ff, true));
        }
        for m in w.machines.iter().filter(|m| m.panic > 0.) {
            let at = sight.at(m.pos() * SCALE + Vec3::Y * 3.);
            let pic = m.slot.map(|s| Pic::Shot(Shot::Plan(s)));
            all.push((at, pic, 0xff4a2a, false));
        }
    }
    // Onde já há um rosto na borda: dois na mesma direção ficam lado a lado.
    let mut taken: Vec<Vec2> = vec![];
    for (k, q) in hud.pointers.iter().enumerate() {
        let Some((at, pic, tone, always)) = all.get(k).copied() else {
            b.show(q.root, false);
            continue;
        };
        let inside = over(at, 12., 12., wide - 24., tall - 24.);
        if inside && !always || at.x < -9000. {
            b.show(q.root, false);
            continue;
        }
        b.show(q.root, true);
        b.show(q.arrow, !inside);
        b.show(q.disc, !inside);
        b.show(q.pic, !inside && pic.is_some());
        b.show(q.gem, inside || pic.is_none());
        b.tint(q.gem, color(tone));
        if inside {
            let bob = (hud.clock * 3.5).sin() * 5.;
            b.place(q.root, at + Vec2::new(0., bob - 18.), 1., 0.);
            continue;
        }
        let middle = Vec2::new(wide / 2., tall / 2. - 20.);
        let to = at - middle;
        let a = to.y.atan2(to.x);
        // No toque os botões ocupam os cantos, e as setas ficam para dentro.
        let inset = if now.touch() {
            440. * now.places.k
        } else {
            54.
        };
        let side = (wide / 2. - inset) / a.cos().abs().max(1e-3);
        // No alto do meio fica a barra da sopa.
        let roof = if g.cargo().pots > 0 { 112. } else { 80. };
        let high = tall / 2. - if to.y < 0. { roof } else { 122. };
        let high = high / a.sin().abs().max(1e-3);
        let mut edge = middle + Vec2::from_angle(a) * side.min(high);
        let along = if high < side { Vec2::X } else { Vec2::Y };
        let inward = -along * (edge - middle).dot(along).signum();
        for _ in 0..60 {
            if taken.iter().all(|t| t.distance(edge) > 52.) {
                break;
            }
            edge += inward * 4.;
        }
        taken.push(edge);
        b.place(q.root, edge, 1., 0.);
        b.place(q.arrow, Vec2::ZERO, 1., a);
        b.tint(q.head, color(tone));
        b.border(q.disc, color(tone));
        if let Some(pic) = pic {
            b.image(q.pic, studio.image(&ui.assets, pic));
        }
    }
}

/// O que não deu para fazer vira um gesto no lugar certo: a casa treme, o cristal
/// vazio salta da Mine, o timão aparece riscado.
fn signal(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, stage: &Stage, now: &Now, sight: &Sight) {
    let (g, studio) = (now.g, now.studio);
    let notice = g.notice.map(|n| n.0);
    let fresh = g.notice.is_some_and(|n| n.1 > 2.17);
    if (notice != hud.told || fresh && hud.signal_left < 1.)
        && let Some(notice) = notice
    {
        hud.wake();
        ui.cmd.entity(hud.signal).despawn_related::<Children>();
        hud.signal_left = 1.5;
        let mut shaken = None;
        let line = row(ui, hud.signal, 5.);
        let icon = |ui: &mut Ui, pic: Pic, crossed: bool| {
            let node = Node {
                width: px(40),
                height: px(40),
                ..default()
            };
            let e = studio.pic(ui, line, node, pic);
            if crossed {
                studio.pic(ui, e, rect(12., 12., 28., 28.), Pic::File("i_cancela"));
            }
        };
        match notice {
            Notice::Waits(slot, _) => shaken = Some(slot),
            Notice::Lost(slot) => shaken = slot,
            Notice::NoMana => {
                let e = seal(ui, studio, line, "s_mana", 46.);
                let n = Text::new((g.world.mana as u32).to_string());
                ui.cmd.entity(e).insert(n);
                if let Some(k) = &mut hud.kits[MINE] {
                    k.run_dry();
                }
            }
            Notice::NoSeat => icon(ui, Pic::File("i_volante"), true),
            Notice::Says(key) => {
                icon(ui, Pic::File("i_oficina"), true);
                word(ui, line, t!(key), 15., CREAM, false);
            }
        }
        if let (Some(i), Some(k)) = (shaken, &mut hud.kits[RUDEUS]) {
            k.refuse(i);
        }
    }
    hud.told = notice;
    hud.signal_left = (hud.signal_left - now.dt).max(0.);
    b.show(hud.signal, hud.signal_left > 0. && !g.scene);
    // Em cima de quem errou, e não de quem se controla.
    let h = &g.world.heroes[g.told];
    let pose = Pose {
        at: h.pos(),
        angle: 0.,
    };
    let at = sight.at(stage.seen(Body::Hero(g.told), pose).0 + Vec3::Y * 2.5);
    let t = 1.5 - hud.signal_left;
    let jerk = (t * 60.).sin() * 5. * (1. - (t / 0.3).min(1.));
    let x = at.x.clamp(90., now.screen.x - 90.) - 22.;
    b.place(hud.signal, Vec2::new(x + jerk, at.y.max(30.) - 40.), 1., 0.);
}

/// A única hora em que a Carga importa: com o fantasma de uma máquina na mão.
fn aiming(hud: &mut Hud, ui: &mut Ui, b: &mut Brush, now: &Now, sight: &Sight) {
    let (g, studio) = (now.g, now.studio);
    b.show(hud.aim, g.ghost.is_some());
    let Some(gh) = &g.ghost else {
        hud.aim_sign = None;
        return;
    };
    let limit = g.world.limits.field;
    let cost = g.kit.plans[gh.slot].charge();
    // As mais velhas voltam para a mochila até caber.
    let mut left: Vec<_> = g
        .world
        .machines
        .iter()
        .filter(|m| m.phase != Phase::Dormant && m.slot != Some(gh.slot))
        .collect();
    let mut back = vec![];
    while !left.is_empty() && left.iter().map(|m| m.charge).sum::<u32>() + cost > limit {
        back.push(left.remove(0).slot.unwrap_or(0));
    }
    let used: u32 = left.iter().map(|m| m.charge).sum();
    let load = Load {
        slot: gh.slot,
        used,
        back,
        acts: handling(g, gh.slot, now.reader(RUDEUS)),
    };
    if hud.aim_sign.as_ref() != Some(&load) {
        ui.cmd.entity(hud.aim).despawn_related::<Children>();
        let stack = ui
            .cmd
            .spawn((
                ChildOf(hud.aim),
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(4),
                    ..rect(-150., 0., 300., 0.)
                },
            ))
            .id();
        let line = row(ui, stack, 8.);
        let e = seal(ui, studio, line, "s_carga", 42.);
        ui.cmd.entity(e).insert(Text::new(cost.to_string()));
        let bar = row(ui, line, 2.);
        for k in 0..limit.div_ceil(2) {
            let here = k * 2;
            let c = if here < used {
                0x8b9cb4
            } else if here < used + cost {
                0xffd25a
            } else {
                0x1a2a44
            };
            let node = Node {
                width: px(6),
                height: px(14),
                border: UiRect::all(px(1)),
                ..default()
            };
            let e = ui.panel(bar, node, c, 1.);
            ui.cmd.entity(e).insert(BorderColor::all(color(INK)));
        }
        let line = row(ui, stack, 4.);
        for &slot in &load.back {
            let node = Node {
                width: px(44),
                height: px(44),
                ..default()
            };
            studio.pic(ui, line, node.clone(), Pic::Shot(Shot::Plan(slot)));
            studio.pic(ui, line, node, Pic::File("i_mochila"));
        }
        // Os desenhos numa fileira, e as palavras noutra, que pede fundo para ler.
        let lines = [row(ui, stack, 6.), row(ui, stack, 6.)];
        if load.acts.iter().any(|a| matches!(a.0, Tag::Word(_))) {
            ui.cmd.entity(lines[1]).insert((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(7),
                    padding: UiRect::axes(px(9), px(4)),
                    border_radius: BorderRadius::all(px(9)),
                    ..default()
                },
                BackgroundColor(color(0x0b1424).with_alpha(0.72)),
            ));
        }
        for (tag, keys) in &load.acts {
            let line = lines[usize::from(matches!(tag, Tag::Word(_)))];
            if let Tag::Pic(file) = tag {
                let node = Node {
                    width: px(26),
                    height: px(26),
                    ..default()
                };
                studio.pic(ui, line, node, Pic::File(file));
            }
            for k in keys {
                cap(ui, line, *k, 22.);
            }
            if let Tag::Word(text) = tag {
                word(ui, line, text, 14., CREAM, false);
            }
        }
        hud.aim_sign = Some(load);
    }
    let at = sight.at(Vec3::new(gh.at.x, gh.y, gh.at.y) * SCALE);
    let x = at.x.clamp(130., now.screen.x - 130.);
    let y = (at.y + 62.).min(now.screen.y - 220.);
    b.place(hud.aim, Vec2::new(x, y), 1., 0.);
}

/// O que dá para fazer com o fantasma na mão. No controle vai junto o que não se
/// adivinha: soltar o botão põe a máquina, e outro troca de máquina. No toque os botões
/// de girar e desistir já estão na tela.
fn handling(g: &Game, slot: usize, s: &Seat) -> Vec<(Tag, Vec<Key>)> {
    if s.gear.touch() {
        return vec![];
    }
    let mut all = vec![
        (Tag::Pic("i_gira"), keys(Deed::Spin, s)),
        (Tag::Pic("i_cancela"), keys(Deed::Cancel, s)),
    ];
    if s.gear.pad() {
        let put = usable(g, Deed::Summon(slot), s);
        all.push((Tag::Word(t!("dica.outra")), usable(g, change(RUDEUS, s), s)));
        all.push((Tag::Word(t!("dica.soltar")), put));
    }
    all.retain(|a| !a.1.is_empty());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{
        prologue::{
            kit::{Kit as Bag, Level},
            rooms,
            view::hands::Gear,
        },
        rules::{Land, World, parts},
    };

    const GEARS: [Gear; 4] = [Gear::Keys, Gear::Xbox, Gear::Sony, Gear::Nintendo];

    /// A dupla com três magias e duas máquinas, num chão vazio.
    fn game(coop: bool) -> Game {
        let mut g = Game::new(Bag::arriving(rooms::GARAGE, Level::Normal), coop);
        g.kit.plans[1] = parts::duo_cart();
        g.world = World::new(Land::empty(40, 40), Level::Normal.rigor());
        for (i, h) in g.world.heroes.iter_mut().enumerate() {
            h.place(Vec2::new(18. + i as f32, 18.), 0.);
        }
        g.hush();
        g
    }
    fn board(g: &mut Game, who: &[usize]) {
        let at = g.world.heroes[RUDEUS].at + Vec2::Y * 3.;
        let id = g.world.summon(&parts::duo_cart(), at, 0., Some(1), 0.);
        let id = id.unwrap();
        g.world.machine_mut(id).unwrap().phase = Phase::Live;
        for i in who {
            assert!(g.world.mount(*i, id));
        }
    }
    /// Este comando aparece para quem joga com este herói?
    fn has(g: &Game, who: usize, gear: Gear, deed: Deed) -> bool {
        let seat = Seat {
            gear,
            ..Seat::of(g, &Hands::default(), who)
        };
        !usable(g, deed, &seat).is_empty()
    }

    #[test]
    fn together_nobody_sees_what_is_of_the_other() {
        use Deed::*;
        for gear in GEARS {
            let mut g = game(true);
            let him = |g: &Game, d| has(g, RUDEUS, gear, d);
            let her = |g: &Game, d| has(g, MINE, gear, d);
            for d in [Ask(0), Swap] {
                assert!(!him(&g, d) && !her(&g, d), "{gear:?} {d:?}");
            }
            assert!(him(&g, Summon(0)) && !him(&g, Cast(0)));
            assert!(her(&g, Cast(0)) && !her(&g, Summon(0)));
            board(&mut g, &[RUDEUS, MINE]);
            // Um só dirige, e a outra só lança.
            assert!(him(&g, Walk) && !him(&g, Cast(0)) && !him(&g, Aim));
            assert!(her(&g, Cast(0)) && !her(&g, Walk));
            g.world.fleeing = true;
            assert!(him(&g, Sway) && her(&g, Cast(0)) && !her(&g, Sway));
            for d in [Mount, Recall, Bench, Swap] {
                assert!(!him(&g, d) && !her(&g, d), "{gear:?} {d:?}");
            }
        }
    }

    #[test]
    fn what_is_missing_does_not_show() {
        use Deed::*;
        for gear in GEARS {
            let mut g = game(false);
            assert!(has(&g, RUDEUS, gear, Summon(0)) && has(&g, RUDEUS, gear, Bench));
            // Com ele no volante, ninguém chama máquina.
            board(&mut g, &[RUDEUS]);
            g.who = MINE;
            assert!(!has(&g, MINE, gear, Summon(0)) && has(&g, MINE, gear, Cast(0)));
            // Antes da Oficina e do Grimório, nada de máquina nem de menu.
            let mut g = game(false);
            (g.kit.bench, g.kit.book) = (false, false);
            for d in [Summon(0), Mount, Recall, Bench] {
                assert!(!has(&g, RUDEUS, gear, d), "{gear:?} {d:?}");
            }
        }
    }

    #[test]
    fn the_ghost_only_teaches_what_works() {
        let mut g = Game::new(Bag::arriving(rooms::GARAGE, Level::Normal), false);
        let at = |g: &Game, who, gear| Seat {
            gear,
            ..Seat::of(g, &Hands::default(), who)
        };
        let words = |g: &Game, who, gear| {
            let all = handling(g, 0, &at(g, who, gear));
            all.into_iter().map(|a| a.1).collect::<Vec<_>>()
        };
        let [x, b, rb, down] =
            [Knob::X, Knob::B, Knob::Rb, Knob::Down].map(|k| knob(k, Gear::Xbox));
        // Com uma máquina só, o direcional do Rudeus escolhe magia, e não máquina.
        assert_eq!(words(&g, RUDEUS, Gear::Xbox), [&x, &b, &rb].map(Vec::clone));
        assert_eq!(words(&g, RUDEUS, Gear::Keys).len(), 2);
        g.kit.plans[1] = parts::cart();
        let lb = knob(Knob::Lb, Gear::Xbox);
        assert_eq!(words(&g, RUDEUS, Gear::Xbox)[2], lb);
        g.who = MINE;
        let sides = knob(Knob::Side, Gear::Xbox);
        assert_eq!(words(&g, MINE, Gear::Xbox)[2..], [sides, down]);
    }
}
