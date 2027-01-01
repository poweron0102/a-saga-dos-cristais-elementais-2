//! Painéis da vitrine: bonecos à esquerda, movimentos à direita e o tempo embaixo.
use super::{
    Cast, Performer,
    roster::{self, FACES},
};
use crate::game::{
    ui,
    visuals::{
        art::{color, yaw},
        mine::face::Face,
    },
};
use bevy::{
    input::mouse::MouseScrollUnit,
    picking::{
        events::{PointerClick, PointerDrag, PointerPress, PointerScroll},
        hover::Hovered,
    },
    prelude::*,
    ui::UiGlobalTransform,
};

const CREAM: u32 = 0xfff2d8;
const GOLD: u32 = 0xf7c576;
const MUTED: u32 = 0xb9c9dc;
const NAVY: u32 = 0x101a2b;
const LINE: u32 = 0x344358;
const SELECTED: u32 = 0x4a4038;
const HOVER: u32 = 0x243149;

const MARGIN: f32 = 14.;
pub const LEFT: f32 = 206.;
pub const RIGHT: f32 = 250.;
const ROW: f32 = 25.;
const HEAD: f32 = 30.;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Tab {
    #[default]
    Moves,
    Faces,
    Lines,
}

#[derive(Resource, Default)]
struct Open(Tab);

/// Tab esconde a interface, para ver ou gravar só o boneco.
#[derive(Resource, Default)]
pub struct Hidden(pub bool);

#[derive(Component, Clone, Copy, PartialEq)]
enum Pick {
    Who(usize),
    Act(usize),
    Mood(Option<usize>),
    Say(usize),
    Tab(Tab),
    Pause,
    Speed(f32),
    Again,
}

/// Altura da linha dentro da lista, para a rolagem chegar nela.
#[derive(Component)]
struct Row(f32);
#[derive(Component)]
struct Scroll;
#[derive(Component)]
struct Thumb(Entity);
#[derive(Component)]
struct Panel;
#[derive(Component)]
struct Names;
#[derive(Component)]
struct Choices;
#[derive(Component)]
struct Title;
#[derive(Component)]
struct Track;
#[derive(Component)]
struct Fill;
#[derive(Component)]
struct Moment;
#[derive(Component)]
struct Balloon;
#[derive(Component)]
struct Speech;

pub fn plugin(app: &mut App) {
    app.init_resource::<Open>()
        .init_resource::<Hidden>()
        .init_resource::<ui::Screen>()
        .add_systems(Startup, build)
        .add_systems(Update, (ui::scale, hide, fill, paint, follow, tell).chain())
        .add_systems(PostUpdate, thumbs.before(bevy::ui::UiSystems::Prepare));
}

fn font(assets: &AssetServer, size: f32) -> TextFont {
    let file = if size >= 16. {
        "fonts/SpaceGrotesk-Bold.ttf"
    } else {
        "fonts/SpaceGrotesk-Medium.ttf"
    };
    TextFont {
        font: assets.load(file).into(),
        font_size: FontSize::Px(size),
        ..default()
    }
}

fn label(assets: &AssetServer, words: impl Into<String>, size: f32, c: u32) -> impl Bundle {
    (
        Text::new(words),
        font(assets, size),
        TextColor(color(c)),
        Pickable::IGNORE,
    )
}

fn plate(node: Node) -> impl Bundle {
    (
        Panel,
        Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(10)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(10)),
            ..node
        },
        BackgroundColor(color(NAVY).with_alpha(0.97)),
        BorderColor::all(color(LINE)),
    )
}

/// Botão que escolhe alguma coisa. O texto entra como filho.
fn button(parent: &mut ChildSpawnerCommands, assets: &AssetServer, pick: Pick, words: &str) {
    chip(parent, assets, pick, words, Node::default());
}

fn chip(p: &mut ChildSpawnerCommands, assets: &AssetServer, pick: Pick, words: &str, node: Node) {
    p.spawn((
        pick,
        Hovered::default(),
        Node {
            height: px(ROW),
            padding: UiRect::horizontal(px(9)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(6)),
            flex_shrink: 0.,
            ..node
        },
        BackgroundColor(Color::NONE),
    ))
    .observe(click)
    .with_child(label(assets, words, 14., CREAM));
}

fn heading(p: &mut ChildSpawnerCommands, assets: &AssetServer, words: &str) {
    p.spawn((
        Node {
            height: px(HEAD),
            padding: UiRect::new(px(9), px(0), px(0), px(4)),
            align_items: AlignItems::End,
            flex_shrink: 0.,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_child(label(assets, words, 12., GOLD));
}

/// Lista que rola, com a marca de onde se está ao lado.
fn list(p: &mut ChildSpawnerCommands, tag: impl Bundle) {
    p.spawn((Node {
        flex_grow: 1.,
        min_height: px(0),
        ..default()
    },))
        .with_children(|p| {
            let body = p
                .spawn((
                    tag,
                    Scroll,
                    Node {
                        flex_grow: 1.,
                        flex_direction: FlexDirection::Column,
                        overflow: Overflow::scroll_y(),
                        margin: UiRect::right(px(8)),
                        ..default()
                    },
                    ScrollPosition::default(),
                ))
                .observe(roll)
                .id();
            p.spawn((
                Thumb(body),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(0),
                    width: px(4),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(color(MUTED).with_alpha(0.45)),
                Pickable::IGNORE,
            ));
        });
}

fn build(mut commands: Commands, assets: Res<AssetServer>, cast: Res<Cast>) {
    let assets = &*assets;
    // O fundo inteiro: arrastar gira o boneco, a roda aproxima.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            GlobalZIndex(-1),
        ))
        .observe(orbit)
        .observe(zoom);
    commands
        .spawn(plate(Node {
            left: px(MARGIN),
            top: px(MARGIN),
            bottom: px(MARGIN),
            width: px(LEFT),
            ..default()
        }))
        .with_children(|p| list(p, Names));
    commands
        .spawn(plate(Node {
            right: px(MARGIN),
            top: px(MARGIN),
            bottom: px(MARGIN),
            width: px(RIGHT),
            ..default()
        }))
        .with_children(|p| {
            p.spawn((Title, label(assets, cast.entry().name.clone(), 22., CREAM)));
            p.spawn(Node {
                margin: UiRect::vertical(px(8)),
                column_gap: px(4),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|p| {
                button(p, assets, Pick::Tab(Tab::Moves), "Movimentos");
                button(p, assets, Pick::Tab(Tab::Faces), "Rosto");
                button(p, assets, Pick::Tab(Tab::Lines), "Falas");
            });
            list(p, Choices);
        });
    commands
        .spawn(plate(Node {
            left: px(LEFT + MARGIN * 2.),
            right: px(RIGHT + MARGIN * 2.),
            bottom: px(MARGIN),
            row_gap: px(6),
            ..default()
        }))
        .with_children(|p| {
            p.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: px(4),
                ..default()
            })
            .with_children(|p| {
                let wide = |w| Node {
                    width: px(w),
                    justify_content: JustifyContent::Center,
                    ..default()
                };
                chip(p, assets, Pick::Pause, "Pausar", wide(72.));
                // A área de clique é mais alta que o traço.
                p.spawn((
                    Track,
                    Node {
                        flex_grow: 1.,
                        height: px(24),
                        margin: UiRect::horizontal(px(8)),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                ))
                .observe(|e: On<PointerPress>, seek: Seek| seek.to(e.pointer.position))
                .observe(|e: On<PointerDrag>, seek: Seek| seek.to(e.pointer.position))
                .with_children(|p| {
                    p.spawn((
                        Node {
                            width: percent(100),
                            height: px(6),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(color(LINE)),
                        Pickable::IGNORE,
                    ))
                    .with_child((
                        Fill,
                        Node {
                            width: percent(0),
                            height: percent(100),
                            border_radius: BorderRadius::all(px(3)),
                            ..default()
                        },
                        BackgroundColor(color(GOLD)),
                        Pickable::IGNORE,
                    ));
                });
                p.spawn(Node {
                    width: px(92),
                    ..default()
                })
                .with_child((Moment, label(assets, "", 13., MUTED)));
                for (speed, words) in [(0.25, "¼×"), (0.5, "½×"), (1., "1×")] {
                    chip(p, assets, Pick::Speed(speed), words, wide(36.));
                }
                chip(p, assets, Pick::Again, "Repetir", wide(72.));
            });
            p.spawn((
                label(
                    assets,
                    "Arraste para girar     Roda aproxima     WASD anda     ↑↓ movimento     ←→ boneco     , . quadro     Tab esconde",
                    12.,
                    MUTED,
                ),
                TextLayout::justify(Justify::Center),
            ));
        });
    commands
        .spawn((
            Balloon,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: px(LEFT + MARGIN * 2.),
                right: px(RIGHT + MARGIN * 2.),
                bottom: px(112),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    padding: UiRect::axes(px(20), px(12)),
                    border_radius: BorderRadius::all(px(12)),
                    ..default()
                },
                BackgroundColor(color(NAVY).with_alpha(0.9)),
                Pickable::IGNORE,
            ))
            .with_child((Speech, label(assets, "", 19., CREAM)));
        });
}

fn click(e: On<PointerClick>, picks: Query<&Pick>, mut cast: ResMut<Cast>, mut open: ResMut<Open>) {
    let Ok(pick) = picks.get(e.entity) else {
        return;
    };
    match *pick {
        Pick::Who(i) => cast.choose(i),
        Pick::Act(i) => cast.play(i),
        Pick::Mood(mood) => cast.mood = mood,
        Pick::Say(n) => cast.say(n),
        Pick::Tab(tab) => open.0 = tab,
        Pick::Pause => cast.paused ^= true,
        Pick::Speed(speed) => cast.speed = speed,
        Pick::Again => cast.again ^= true,
    }
}

fn orbit(
    e: On<PointerDrag>,
    mut cast: ResMut<Cast>,
    mut performer: Query<&mut Transform, With<Performer>>,
) {
    for mut at in &mut performer {
        at.rotation = yaw(e.delta.x * 0.011) * at.rotation;
    }
    cast.tilt = (cast.tilt + e.delta.y * 0.006).clamp(0.02, 1.35);
}

/// Passos da roda. O painel de toque manda pixels.
fn notches(e: &PointerScroll) -> f32 {
    match e.unit {
        MouseScrollUnit::Line => e.y,
        MouseScrollUnit::Pixel => e.y / 40.,
    }
}

fn zoom(e: On<PointerScroll>, mut cast: ResMut<Cast>) {
    cast.zoom = (cast.zoom * 0.88f32.powf(notches(&e))).clamp(0.3, 4.);
}

fn roll(e: On<PointerScroll>, mut lists: Query<(&mut ScrollPosition, &ComputedNode)>) {
    if let Ok((mut at, node)) = lists.get_mut(e.entity) {
        let next = at.0.y - notches(&e) * ROW * 2.;
        at.0.y = next.clamp(0., slack(node));
    }
}

/// Quanto a lista passa do espaço que tem.
fn slack(node: &ComputedNode) -> f32 {
    ((node.content_size().y - node.size().y) * node.inverse_scale_factor()).max(0.)
}

#[derive(bevy::ecs::system::SystemParam)]
struct Seek<'w, 's> {
    cast: ResMut<'w, Cast>,
    window: Single<'w, 's, &'static Window>,
    track: Single<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform), With<Track>>,
}

impl Seek<'_, '_> {
    /// Leva o movimento ao ponto da linha do tempo e para ali.
    fn to(mut self, pointer: Vec2) {
        let (node, place) = *self.track;
        let Some(at) = node.normalize_point(*place, pointer * self.window.scale_factor()) else {
            return;
        };
        let cast = &mut *self.cast;
        if let Some(act) = cast.acts.get(cast.act) {
            // O fim do laço é o começo dele.
            cast.clock = (at.x + 0.5).clamp(0., 0.999) * act.length;
            (cast.paused, cast.line) = (true, None);
        }
    }
}

fn hide(
    keys: Res<ButtonInput<KeyCode>>,
    mut hidden: ResMut<Hidden>,
    mut panels: Query<&mut Visibility, With<Panel>>,
) {
    if keys.just_pressed(KeyCode::Tab) {
        hidden.0 ^= true;
        for mut seen in &mut panels {
            *seen = if hidden.0 {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            };
        }
    }
}

/// Refaz as listas quando muda o boneco ou a aba.
fn fill(
    mut commands: Commands,
    assets: Res<AssetServer>,
    cast: Res<Cast>,
    mut open: ResMut<Open>,
    names: Single<Entity, With<Names>>,
    choices: Single<Entity, With<Choices>>,
    mut title: Single<&mut Text, With<Title>>,
    mut last: Local<Option<(usize, u32, Tab, bool)>>,
) {
    let assets = &*assets;
    if last.is_none() {
        commands.entity(*names).with_children(|p| {
            grouped(
                p,
                assets,
                cast.list.iter().map(|e| (e.group, e.name.as_str())),
                Pick::Who,
            );
        });
    }
    let lines = roster::lines(&cast.entry().key);
    let gone = match open.0 {
        Tab::Moves => false,
        Tab::Faces => !cast.face,
        Tab::Lines => !cast.face || lines.is_empty(),
    };
    // Enquanto o modelo abre, a aba espera por ele.
    if gone && cast.ready {
        open.0 = Tab::Moves;
    }
    let key = (cast.who, cast.revision, open.0, cast.face);
    if *last == Some(key) {
        return;
    }
    *last = Some(key);
    title.0.clone_from(&cast.entry().name);
    commands
        .entity(*choices)
        .despawn_children()
        .insert(ScrollPosition::default())
        .with_children(|p| match open.0 {
            Tab::Moves => grouped(
                p,
                assets,
                cast.acts.iter().map(|a| (a.group, a.label.as_str())),
                Pick::Act,
            ),
            Tab::Faces => {
                button(p, assets, Pick::Mood(None), "Segue o movimento");
                for (i, (_, words)) in FACES.iter().enumerate() {
                    button(p, assets, Pick::Mood(Some(i)), words);
                }
            }
            Tab::Lines => {
                for (i, (words, ..)) in lines.iter().enumerate() {
                    let node = Node {
                        height: auto(),
                        padding: UiRect::axes(px(9), px(7)),
                        ..default()
                    };
                    p.spawn((
                        Pick::Say(i),
                        Hovered::default(),
                        Node {
                            border_radius: BorderRadius::all(px(6)),
                            flex_shrink: 0.,
                            ..node
                        },
                        BackgroundColor(Color::NONE),
                    ))
                    .observe(click)
                    .with_child(label(assets, *words, 14., CREAM));
                }
            }
        });
}

/// Linhas com um título a cada grupo novo.
fn grouped<'a>(
    p: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    rows: impl Iterator<Item = (&'a str, &'a str)>,
    pick: fn(usize) -> Pick,
) {
    let (mut y, mut group) = (0., "");
    for (i, (next, words)) in rows.enumerate() {
        if next != group {
            heading(p, assets, next);
            (group, y) = (next, y + HEAD);
        }
        p.spawn((
            Row(y),
            pick(i),
            Hovered::default(),
            Node {
                height: px(ROW),
                padding: UiRect::horizontal(px(9)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(6)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .observe(click)
        .with_child(label(assets, words, 14., CREAM));
        y += ROW;
    }
}

/// Cor de cada botão: escolhido, com o cursor em cima ou parado.
fn paint(
    cast: Res<Cast>,
    open: Res<Open>,
    mut picks: Query<(&Pick, &Hovered, &mut BackgroundColor, &mut Node, &Children)>,
    mut words: Query<(&mut Text, &mut TextColor)>,
) {
    for (pick, hover, mut back, mut node, inside) in &mut picks {
        let on = match *pick {
            Pick::Who(i) => cast.who == i,
            Pick::Act(i) => cast.act == i && cast.line.is_none(),
            Pick::Mood(mood) => cast.mood == mood,
            Pick::Say(n) => cast.line == Some(n),
            Pick::Tab(tab) => open.0 == tab,
            Pick::Pause => cast.paused,
            Pick::Speed(speed) => cast.speed == speed,
            Pick::Again => cast.again,
        };
        back.set_if_neq(BackgroundColor(if on {
            color(SELECTED)
        } else if hover.0 {
            color(HOVER)
        } else {
            Color::NONE
        }));
        if let Pick::Tab(tab) = *pick {
            let lines = !roster::lines(&cast.entry().key).is_empty();
            let shown = match tab {
                Tab::Moves => true,
                Tab::Faces => cast.face,
                Tab::Lines => cast.face && lines,
            };
            let display = if shown { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }
        for &e in inside {
            if let Ok((mut text, mut ink)) = words.get_mut(e) {
                ink.set_if_neq(TextColor(color(if on { GOLD } else { CREAM })));
                if *pick == Pick::Pause {
                    let word = if cast.paused { "Tocar" } else { "Pausar" };
                    if text.0 != word {
                        text.0 = word.into();
                    }
                }
            }
        }
    }
}

/// Rola a lista até o escolhido quando a troca vem do teclado.
fn follow(
    cast: Res<Cast>,
    rows: Query<(&Row, &Pick, &ChildOf)>,
    mut lists: Query<(&mut ScrollPosition, &ComputedNode)>,
    mut last: Local<(usize, usize)>,
) {
    let now = (cast.who, cast.act);
    if *last == now {
        return;
    }
    let mut seen = false;
    for (row, pick, parent) in &rows {
        if *pick != Pick::Who(now.0) && *pick != Pick::Act(now.1) {
            continue;
        }
        let Ok((mut at, node)) = lists.get_mut(parent.0) else {
            continue;
        };
        let tall = node.size().y * node.inverse_scale_factor();
        if tall <= 0. {
            continue;
        }
        seen = true;
        // O título do grupo entra junto quando se sobe.
        let y = at.0.y.min(row.0 - HEAD).max(row.0 + ROW - tall);
        if at.0.y != y {
            at.0.y = y.clamp(0., slack(node));
        }
    }
    if seen {
        *last = now;
    }
}

fn thumbs(mut thumbs: Query<(&Thumb, &mut Node)>, lists: Query<(&ScrollPosition, &ComputedNode)>) {
    for (thumb, mut node) in &mut thumbs {
        let Ok((at, list)) = lists.get(thumb.0) else {
            continue;
        };
        let (view, all) = (list.size().y, list.content_size().y);
        let tall = view * list.inverse_scale_factor();
        let (height, top) = if all > view + 1. {
            let height = tall * view / all;
            (height, (tall - height) * (at.0.y / slack(list)).min(1.))
        } else {
            (0., 0.)
        };
        if node.height != px(height) || node.top != px(top) {
            (node.height, node.top) = (px(height), px(top));
        }
    }
}

/// Linha do tempo e balão da fala.
fn tell(
    cast: Res<Cast>,
    faces: Query<&Face>,
    mut fill: Single<&mut Node, With<Fill>>,
    mut moment: Single<&mut Text, (With<Moment>, Without<Speech>)>,
    mut balloon: Single<&mut Visibility, With<Balloon>>,
    mut speech: Single<&mut Text, With<Speech>>,
) {
    if let Some(act) = cast.acts.get(cast.act) {
        let t = cast.clock.min(act.length);
        fill.width = percent(t / act.length * 100.);
        let words = format!("{t:.2} / {:.2} s", act.length).replace('.', ",");
        if moment.0 != words {
            moment.0 = words;
        }
    }
    let line = cast
        .line
        .and_then(|n| roster::lines(&cast.entry().key).get(n));
    balloon.set_if_neq(match line {
        Some(_) => Visibility::Inherited,
        None => Visibility::Hidden,
    });
    if let (Some(line), Ok(face)) = (line, faces.single()) {
        let shown: String = line.0.chars().take(face.letters()).collect();
        if speech.0 != shown {
            speech.0 = shown;
        }
    }
}
