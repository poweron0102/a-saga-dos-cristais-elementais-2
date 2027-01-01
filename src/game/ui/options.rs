//! Opções, em abas: jogo, controles, vídeo e som. Tudo vale na hora, sem reiniciar.
use super::*;
use crate::game::{
    lang::{Spoken, t},
    prologue::view::{
        glyphs::{Key, Knob, cap},
        hands::Hands,
        menus::{Act, tips},
        seats::gadget,
    },
    settings::{Preset, Settings},
};

/// Pedido para abrir. Usado pelo menu e pela pausa.
#[derive(Resource, Default)]
pub struct Open(pub bool);

/// A aba aberta. Fica guardada para a próxima vez.
#[derive(Resource, Default, PartialEq)]
struct Page(usize);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Open>()
        .init_resource::<Page>()
        .add_systems(
            Update,
            (
                open.run_if(
                    resource_changed::<Open>
                        .or_eager(resource_changed::<Spoken>)
                        .or_eager(resource_changed::<Page>),
                ),
                change,
                tell,
            )
                .chain(),
        );
}

const DEPTH: usize = 2;

#[derive(Component)]
struct Screen;
#[derive(Component)]
struct Value(Row);
/// A barra de um valor em porcentagem.
#[derive(Component)]
struct Gauge(Row);
/// A placa que explica a linha em foco, e o que ela mostra agora.
#[derive(Component, Default)]
struct About(Option<(Place, Gear)>);

/// As linhas, na ordem da tela.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Row {
    Language,
    Fullscreen,
    Counter,
    Shake,
    Flashes,
    Buttons,
    Guide,
    Quality,
    Scale,
    Adaptive,
    Shadows,
    Smooth,
    Bloom,
    Particles,
    Lights,
    Sync,
    Cap,
    Volume,
    Music,
    Voices,
}

struct Sheet {
    /// O nome na tabela de textos.
    name: &'static str,
    rows: &'static [Row],
}

const SHEETS: [Sheet; 4] = [
    Sheet {
        name: "opcoes.aba.jogo",
        rows: &[
            Row::Language,
            Row::Fullscreen,
            Row::Counter,
            Row::Shake,
            Row::Flashes,
        ],
    },
    Sheet {
        name: "guia.titulo",
        rows: &[Row::Buttons, Row::Guide],
    },
    Sheet {
        name: "opcoes.aba.video",
        rows: &[
            Row::Quality,
            Row::Scale,
            Row::Adaptive,
            Row::Shadows,
            Row::Smooth,
            Row::Bloom,
            Row::Particles,
            Row::Lights,
            Row::Sync,
            Row::Cap,
        ],
    },
    Sheet {
        name: "opcoes.aba.som",
        rows: &[Row::Volume, Row::Music, Row::Voices],
    },
];

/// O que está em foco. As abas também são um item: dá para usar a tela só com as setas.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Tabs,
    Row(Row),
    Back,
}

/// Quantos itens tem uma aba: as abas, as linhas e o de voltar.
fn count(sheet: usize) -> usize {
    SHEETS[sheet].rows.len() + 2
}

fn place(sheet: usize, at: usize) -> Place {
    match (at, SHEETS[sheet].rows.get(at.wrapping_sub(1))) {
        (0, _) => Place::Tabs,
        (_, Some(row)) => Place::Row(*row),
        _ => Place::Back,
    }
}

impl Row {
    fn name(self) -> &'static str {
        t!(match self {
            Self::Language => "opcoes.idioma",
            Self::Buttons => "opcoes.botoes",
            Self::Guide => "opcoes.guia",
            Self::Quality => "opcoes.qualidade",
            Self::Scale => "opcoes.resolucao",
            Self::Adaptive => "opcoes.ajuste",
            Self::Shadows => "opcoes.sombras",
            Self::Smooth => "opcoes.serrilhado",
            Self::Bloom => "opcoes.brilho",
            Self::Particles => "opcoes.particulas",
            Self::Lights => "opcoes.luzes",
            Self::Sync => "opcoes.sincronia",
            Self::Cap => "opcoes.quadros",
            Self::Fullscreen => "opcoes.tela_cheia",
            Self::Counter => "opcoes.contador",
            Self::Shake => "opcoes.tremor",
            Self::Flashes => "opcoes.claroes",
            Self::Volume => "opcoes.volume",
            Self::Music => "opcoes.musica",
            Self::Voices => "opcoes.vozes",
        })
    }
    fn about(self) -> &'static str {
        t!(match self {
            Self::Language => "opcoes.idioma.sobre",
            Self::Buttons => "opcoes.botoes.sobre",
            Self::Guide => "opcoes.guia.sobre",
            Self::Quality => "opcoes.qualidade.sobre",
            Self::Scale => "opcoes.resolucao.sobre",
            Self::Adaptive => "opcoes.ajuste.sobre",
            Self::Shadows => "opcoes.sombras.sobre",
            Self::Smooth => "opcoes.serrilhado.sobre",
            Self::Bloom => "opcoes.brilho.sobre",
            Self::Particles => "opcoes.particulas.sobre",
            Self::Lights => "opcoes.luzes.sobre",
            Self::Sync => "opcoes.sincronia.sobre",
            Self::Cap => "opcoes.quadros.sobre",
            Self::Fullscreen => "opcoes.tela_cheia.sobre",
            Self::Counter => "opcoes.contador.sobre",
            Self::Shake => "opcoes.tremor.sobre",
            Self::Flashes => "opcoes.claroes.sobre",
            Self::Volume => "opcoes.volume.sobre",
            Self::Music => "opcoes.musica.sobre",
            Self::Voices => "opcoes.vozes.sobre",
        })
    }
    /// Só liga e desliga, ou refaz a tela: segurar a direção não repete.
    fn flips(self) -> bool {
        matches!(
            self,
            Self::Language
                | Self::Buttons
                | Self::Adaptive
                | Self::Bloom
                | Self::Sync
                | Self::Fullscreen
                | Self::Counter
                | Self::Shake
                | Self::Flashes
        )
    }
}

/// Quanto da barra está cheio, para o que é porcentagem.
fn gauge(s: &Settings, row: Row) -> Option<f32> {
    let part = match row {
        Row::Scale => s.scale,
        Row::Particles => s.particles,
        Row::Volume => s.volume,
        Row::Music => s.music,
        Row::Voices => s.voices,
        _ => return None,
    };
    Some((part as f32 / 100.).min(1.))
}

fn value(s: &Settings, row: Row) -> String {
    let yes = |b: bool| t!(if b { "valor.ligado" } else { "valor.desligado" }).to_owned();
    match row {
        Row::Language => s.language.name().into(),
        Row::Buttons => s.buttons.name().into(),
        Row::Guide => String::new(),
        Row::Quality => s.preset.name().into(),
        Row::Scale if s.relief > 0 => {
            t!(
                "valor.escala_agora",
                escala = s.scale,
                agora = s.resolution()
            )
        }
        Row::Scale => format!("{} %", s.scale),
        Row::Adaptive => yes(s.adaptive),
        Row::Shadows => t!(match s.shadows {
            0 => "valor.sombras.nenhuma",
            512 => "valor.sombras.baixas",
            1024 => "valor.sombras.medias",
            _ => "valor.sombras.altas",
        })
        .into(),
        Row::Smooth => match (s.msaa, s.fxaa) {
            (2, _) => "MSAA 2×".into(),
            (4.., _) => "MSAA 4×".into(),
            (_, true) => "FXAA".into(),
            _ => yes(false),
        },
        Row::Bloom => yes(s.bloom),
        Row::Particles => format!("{} %", s.particles),
        Row::Lights => s.lights.to_string(),
        Row::Sync => yes(s.vsync),
        Row::Cap if s.fps_cap == 0 => t!("valor.sem_limite").into(),
        Row::Cap => format!("{} fps", s.fps_cap),
        Row::Fullscreen => yes(s.fullscreen),
        Row::Counter => yes(s.show_fps),
        Row::Shake => yes(s.shake),
        Row::Flashes => yes(s.flashes),
        Row::Volume => format!("{} %", s.volume),
        Row::Music => format!("{} %", s.music),
        Row::Voices => format!("{} %", s.voices),
    }
}

/// Próximo valor da lista, sem dar a volta.
fn step<T: PartialEq + Copy>(list: &[T], now: T, up: bool) -> T {
    let i = list.iter().position(|v| *v == now).unwrap_or(0);
    let i = if up {
        (i + 1).min(list.len() - 1)
    } else {
        i.saturating_sub(1)
    };
    list[i]
}

fn adjust(s: &mut Settings, row: Row, up: bool) {
    match row {
        Row::Language => {
            s.language = s.language.turn(up);
            return;
        }
        Row::Buttons => {
            s.buttons = s.buttons.turn(up);
            return;
        }
        Row::Guide => return,
        Row::Quality => {
            let now = if s.preset == Preset::Personalizado {
                Preset::Medio
            } else {
                s.preset
            };
            s.apply(step(&Preset::LIST, now, up));
            s.measured = true;
            return;
        }
        Row::Scale => s.scale = step(&[50, 60, 70, 80, 90, 100], s.scale.div_ceil(10) * 10, up),
        Row::Adaptive => s.adaptive = !s.adaptive,
        Row::Shadows => s.shadows = step(&[0, 512, 1024, 2048], s.shadows, up),
        Row::Smooth => {
            let list = [(1, false), (1, true), (2, false), (4, false)];
            let now = if s.msaa > 1 {
                (s.msaa, false)
            } else {
                (1, s.fxaa)
            };
            (s.msaa, s.fxaa) = step(&list, now, up);
        }
        Row::Bloom => s.bloom = !s.bloom,
        Row::Particles => s.particles = step(&[0, 30, 60, 100], s.particles, up),
        Row::Lights => s.lights = step(&[0, 2, 4, 8, 12], s.lights, up),
        Row::Sync => s.vsync = !s.vsync,
        Row::Cap => s.fps_cap = step(&[30, 45, 60, 90, 120, 144, 0], s.fps_cap, up),
        Row::Fullscreen => s.fullscreen = !s.fullscreen,
        Row::Counter => s.show_fps = !s.show_fps,
        Row::Shake => s.shake = !s.shake,
        Row::Flashes => s.flashes = !s.flashes,
        Row::Volume => s.volume = step(&LEVELS, s.volume.div_ceil(10) * 10, up),
        Row::Music => s.music = step(&LEVELS, s.music.div_ceil(10) * 10, up),
        Row::Voices => s.voices = step(&LEVELS, s.voices.div_ceil(10) * 10, up),
    }
    // Escolha manual encerra o ajuste automático.
    s.measured = true;
    s.relabel();
}

const LEVELS: [u32; 11] = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100];

#[allow(clippy::too_many_arguments)]
fn open(
    mut ui: Ui,
    open: Res<Open>,
    page: Res<Page>,
    spoken: Res<Spoken>,
    settings: Res<Settings>,
    (hands, zoom): (Res<Hands>, Res<UiScale>),
    mut focus: ResMut<Focus>,
    old: Query<Entity, With<Screen>>,
) {
    if !open.0 || !old.is_empty() && !spoken.is_changed() && !page.is_changed() {
        return;
    }
    // Abre na primeira linha, e não nas abas.
    let mut at = 1;
    for e in &old {
        // A língua ou a aba acabou de mudar aqui mesmo: a tela se refaz no mesmo item.
        at = focus.at(DEPTH);
        ui.cmd.entity(e).despawn();
    }
    focus.open(DEPTH, count(page.0), at);
    let root = ui.frame(Screen, 20);
    ui.veil(root, 1.);
    ui.dusk(root, 0.8);
    ui.heading(root, (60., 30.), t!("opcoes.selo"), t!("opcoes.titulo"));
    // Dedo e tela pequena pedem linha alta: em vez de uma coluna, duas.
    let touch = hands.menu().touch();
    let big = touch || zoom.0 < super::Screen::SMALL;
    tabs(&mut ui, root, page.0);
    let rows = SHEETS[page.0].rows;
    let (pitch, tall) = if big { (66., 58.) } else { (47., 42.) };
    let half = if big {
        rows.len().div_ceil(2).max(4)
    } else {
        rows.len()
    };
    for (i, row) in rows.iter().enumerate() {
        let (x, y) = ((i / half) as f32 * 592., (i % half) as f32 * pitch);
        let wide = if big { 576. } else { 730. };
        let node = rect(52. + x, 148. + y, wide, tall);
        line(&mut ui, root, node, *row, i + 1, big, &settings);
    }
    let node = rect(52., 654., 190., if big { 54. } else { 42. });
    let back = ui.ribbon(root, node, DEPTH, rows.len() + 1);
    let y = if big { 14. } else { 8. };
    ui.label(back, 46., y, t!("opcoes.voltar"), 21., CREAM);
    // ---------- a explicação ----------
    let node = if big {
        rect(52., 498., 1176., 132.)
    } else {
        rect(816., 148., 412., 196.)
    };
    let about = ui.slab(root, node, "placa");
    ui.cmd.entity(about).insert(About::default());
    if !touch {
        let list = [
            (Act::Choose, t!("rodape.selecionar")),
            (Act::Turn, t!("rodape.mudar")),
            (Act::Page, t!("rodape.aba")),
            (Act::Back, t!("rodape.voltar")),
        ];
        let node = Node {
            justify_content: JustifyContent::End,
            ..rect(620., 664., 608., 26.)
        };
        tips(&mut ui, root, node, &list);
    }
}

/// As abas, que são o primeiro item da tela. O mouse e o dedo vão direto numa delas.
fn tabs(ui: &mut Ui, root: Entity, now: usize) {
    let wide = 164.;
    let from = 1228. - SHEETS.len() as f32 * wide;
    let node = rect(from - 10., 34., SHEETS.len() as f32 * wide + 20., 72.);
    let bar = ui.ribbon(root, node, DEPTH, 0);
    for (i, sheet) in SHEETS.iter().enumerate() {
        let on = i == now;
        let name = if on { "placa_viva" } else { "placa" };
        let node = rect(18. + i as f32 * wide, 9., wide - 8., 54.);
        let e = ui.slab(bar, node, name);
        let c = if on { CREAM } else { MUTED };
        let text = ui.center(e, 16., t!(sheet.name), 18., c);
        ui.cmd.entity(text).insert(Pickable::IGNORE);
        ui.cmd.entity(e).remove::<Pickable>().observe(
            move |mut e: On<PointerClick>, mut page: ResMut<Page>| {
                e.propagate(false);
                page.set_if_neq(Page(i));
            },
        );
    }
}

/// Uma opção: o nome, o valor entre as setas e, no que é porcentagem, a barra.
fn line(
    ui: &mut Ui,
    root: Entity,
    node: Node,
    row: Row,
    index: usize,
    big: bool,
    settings: &Settings,
) {
    let e = ui.ribbon(root, node, DEPTH, index);
    let (y, tall) = if big { (16., 58.) } else { (9., 42.) };
    ui.label(e, 46., y, row.name(), 19., CREAM);
    if row == Row::Guide {
        return;
    }
    // O valor fica no meio das duas setas, e o dedo tem onde acertar.
    let (x, wide, arrow) = if big {
        (300., 180., 48.)
    } else {
        (404., 240., 40.)
    };
    let hold = ui
        .cmd
        .spawn((ChildOf(e), rect(x + arrow, 0., wide, tall)))
        .id();
    ui.cmd.entity(hold).insert(Pickable::IGNORE);
    let text = ui.center(hold, y, value(settings, row), 18., GOLD);
    ui.cmd.entity(text).insert(Value(row));
    if let Some(k) = gauge(settings, row) {
        let node = Node {
            border_radius: BorderRadius::MAX,
            overflow: Overflow::clip(),
            ..rect(wide / 2. - 80., tall - 8., 160., 4.)
        };
        let bar = ui.bar(hold, node, MINT);
        ui.cmd.entity(bar).insert((
            Gauge(row),
            Node {
                width: percent(k * 100.),
                height: percent(100),
                ..default()
            },
        ));
    }
    for (x, sign, up) in [(x, "‹", false), (x + arrow + wide, "›", true)] {
        let node = Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..rect(x, 0., arrow, tall - 4.)
        };
        let b = ui.cmd.spawn((ChildOf(e), node)).id();
        let text = ui.label(b, 0., 0., sign, 28., GOLD);
        ui.cmd
            .entity(text)
            .insert((Node::default(), Pickable::IGNORE));
        turns(ui, b, row, up);
    }
}

/// Tocar na seta muda a linha sem contar como toque nela.
fn turns(ui: &mut Ui, e: Entity, row: Row, up: bool) {
    ui.cmd
        .entity(e)
        .observe(move |mut e: On<PointerClick>, mut s: ResMut<Settings>| {
            e.propagate(false);
            adjust(&mut s, row, up);
        });
}

#[allow(clippy::too_many_arguments)]
fn change(
    mut commands: Commands,
    nav: Res<Nav>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut open: ResMut<Open>,
    mut page: ResMut<Page>,
    mut focus: ResMut<Focus>,
    mut settings: ResMut<Settings>,
    mut guide: ResMut<guide::Open>,
    screen: Query<Entity, With<Screen>>,
    fresh: Query<(), Added<Screen>>,
    (hands, state): (Option<Res<Hands>>, Option<Res<State<GameState>>>),
) {
    // O toque que abriu a tela não pode valer também para a primeira linha.
    if !open.0 || !focus.active(DEPTH) || !fresh.is_empty() {
        return;
    }
    let at = place(page.0, focus.at(DEPTH));
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    if nav.back || press && at == Place::Back {
        for e in &screen {
            commands.entity(e).despawn();
        }
        open.bypass_change_detection().0 = false;
        focus.close(DEPTH);
        settings.save();
        return;
    }
    // ---------- trocar de aba ----------
    let pad = |b| i32::from(pads.iter().any(|p| p.just_pressed(b)));
    let back = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let mut turn = pad(GamepadButton::RightTrigger) - pad(GamepadButton::LeftTrigger)
        + i32::from(keys.just_pressed(KeyCode::Tab)) * if back { -1 } else { 1 };
    if at == Place::Tabs && !nav.again {
        turn += i32::from(nav.right || press) - i32::from(nav.left);
    }
    if turn != 0 {
        let n = SHEETS.len() as i32;
        page.0 = (page.0 as i32 + turn).rem_euclid(n) as usize;
        // Quem veio pelo atalho continua na primeira linha, e não onde a outra aba estava.
        if at != Place::Tabs {
            focus.open(DEPTH, count(page.0), 1);
        }
        return;
    }
    let Place::Row(row) = at else { return };
    if row == Row::Guide {
        if press {
            let village = state.is_some_and(|s| *s.get() == GameState::Playing);
            guide.0 = Some(if village {
                guide::Book::Village
            } else {
                let coop = hands.is_some_and(|h| h.pair.is_some());
                guide::Book::Prologue { coop }
            });
        }
        return;
    }
    // Segurar corre pelas listas, mas não fica ligando e desligando.
    let side = (nav.left || nav.right) && !(nav.again && row.flips());
    if side || press {
        adjust(&mut settings, row, !nav.left);
    }
}

/// Escreve os valores e explica a linha em foco. Corre também com a tela de controles por
/// cima, que mexe numa das opções daqui.
#[allow(clippy::too_many_arguments)]
fn tell(
    mut ui: Ui,
    page: Res<Page>,
    focus: Res<Focus>,
    settings: Res<Settings>,
    hands: Res<Hands>,
    mut values: Query<(&Value, &mut Text)>,
    mut gauges: Query<(&Gauge, &mut Node)>,
    mut about: Query<(Entity, &mut About, &ComputedNode, &mut Node), Without<Gauge>>,
) {
    if settings.is_changed() {
        for (v, mut text) in &mut values {
            write(&mut text, value(&settings, v.0));
        }
        for (g, mut node) in &mut gauges {
            let k = gauge(&settings, g.0).unwrap_or(0.);
            node.width = percent(k * 100.);
        }
    }
    let gear = settings.buttons.chosen().unwrap_or(hands.pad());
    let at = place(page.0, focus.at(DEPTH));
    for (e, mut about, size, mut node) in &mut about {
        if about.0 == Some((at, gear)) || size.size.x == 0. {
            continue;
        }
        about.0 = Some((at, gear));
        ui.cmd.entity(e).despawn_related::<Children>();
        let (name, text) = match at {
            Place::Tabs => (t!(SHEETS[page.0].name), t!("opcoes.abas.sobre")),
            Place::Row(row) => (row.name(), row.about()),
            Place::Back => (t!("opcoes.voltar"), t!("opcoes.voltar.sobre")),
        };
        let wide = size.size.x * size.inverse_scale_factor;
        // Os botões como vão aparecer durante o jogo.
        let buttons = at == Place::Row(Row::Buttons);
        if wide < 600. {
            node.height = px(if buttons { 366. } else { 196. });
        }
        ui.label(e, 28., 24., name, 24., GOLD);
        ui.block(e, (28., 62., wide - 56.), text, 18., CREAM);
        if buttons {
            let (x, y) = if wide > 600. {
                (820., 16.)
            } else {
                (28., 206.)
            };
            gadget(&mut ui, e, rect(x + 100., y, 156., 104.), gear);
            let node = Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                ..rect(x, y + 104., wide - x, 40.)
            };
            let row = ui.cmd.spawn((ChildOf(e), node)).id();
            for knob in [Knob::A, Knob::B, Knob::X, Knob::Y, Knob::Rb, Knob::Rt] {
                cap(&mut ui, row, Key::Pad(knob, gear), 33.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tela aberta numa linha, com estes comandos.
    fn app(row: Row, nav: Nav) -> App {
        let holds = |s: &Sheet| s.rows.contains(&row);
        let page = SHEETS.iter().position(holds).unwrap();
        let at = SHEETS[page].rows.iter().position(|r| *r == row).unwrap();
        let mut app = App::new();
        app.insert_resource(Open(true))
            .insert_resource(Page(page))
            .insert_resource(nav)
            .init_resource::<Focus>()
            .init_resource::<Settings>()
            .init_resource::<guide::Open>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_systems(Update, change);
        let mut focus = app.world_mut().resource_mut::<Focus>();
        focus.open(DEPTH, count(page), at + 1);
        app.world_mut().spawn(Screen);
        app
    }

    #[test]
    fn the_press_that_opens_the_screen_changes_nothing() {
        let nav = Nav {
            ok: true,
            ..default()
        };
        let mut app = app(Row::Language, nav);
        let before = app.world().resource::<Settings>().clone();
        app.update();
        assert_eq!(*app.world().resource::<Settings>(), before);
        app.update();
        assert_ne!(*app.world().resource::<Settings>(), before);
    }

    #[test]
    fn every_row_changes_and_presets_follow() {
        let mut s = Settings::default();
        let rows = SHEETS.iter().flat_map(|s| s.rows);
        for &row in rows.filter(|r| **r != Row::Guide) {
            let before = value(&s, row);
            adjust(&mut s, row, true);
            if value(&s, row) == before {
                adjust(&mut s, row, false);
            }
            assert_ne!(value(&s, row), before, "{row:?}");
        }
        assert_eq!(s.preset, Preset::Personalizado);
        adjust(&mut s, Row::Quality, false);
        assert_eq!(s.preset, Preset::Baixo);
    }

    #[test]
    fn holding_does_not_flip_a_switch() {
        for (row, moves) in [
            (Row::Language, false),
            (Row::Buttons, false),
            (Row::Shake, false),
            (Row::Volume, true),
        ] {
            let nav = Nav {
                right: true,
                again: true,
                ..default()
            };
            let mut app = app(row, nav);
            let before = app.world().resource::<Settings>().clone();
            app.update();
            app.update();
            let same = *app.world().resource::<Settings>() == before;
            assert_eq!(same, !moves, "{row:?}");
        }
    }

    #[test]
    fn the_shoulder_buttons_turn_the_page() {
        let mut app = app(Row::Voices, Nav::default());
        app.update();
        let mut pad = Gamepad::default();
        pad.digital_mut().press(GamepadButton::RightTrigger);
        app.world_mut().spawn(pad);
        app.update();
        // Da última aba volta para a primeira, já na primeira linha.
        assert_eq!(app.world().resource::<Page>().0, 0);
        assert_eq!(app.world().resource::<Focus>().at(DEPTH), 1);
    }

    #[test]
    fn the_arrows_alone_reach_every_page() {
        let mut app = app(
            Row::Language,
            Nav {
                right: true,
                ..default()
            },
        );
        app.world_mut()
            .resource_mut::<Focus>()
            .open(DEPTH, count(0), 0);
        app.update();
        for want in [1, 2, 3, 0] {
            app.update();
            assert_eq!(app.world().resource::<Page>().0, want);
        }
    }
}
