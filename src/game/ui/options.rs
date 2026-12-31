//! Opções: gráficos, som e conforto. Tudo vale na hora, sem reiniciar.
use super::*;
use crate::game::{
    lang::{Spoken, t},
    prologue::view::{
        hands::Hands,
        menus::{Act, tips},
    },
    settings::{Preset, Settings},
};

/// Pedido para abrir. Usado pelo menu e pela pausa.
#[derive(Resource, Default)]
pub struct Open(pub bool);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Open>().add_systems(
        Update,
        (
            open.run_if(resource_changed::<Open>.or_eager(resource_changed::<Spoken>)),
            change,
        )
            .chain(),
    );
}

const DEPTH: usize = 2;

#[derive(Component)]
struct Screen;
#[derive(Component)]
struct Value(Row);
#[derive(Component)]
struct About;

/// As linhas, na ordem da tela.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Row {
    Language,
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
    Fullscreen,
    Counter,
    Shake,
    Flashes,
    Volume,
    Music,
    Voices,
    Back,
}

const ROWS: [Row; 19] = [
    Row::Language,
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
    Row::Fullscreen,
    Row::Counter,
    Row::Shake,
    Row::Flashes,
    Row::Volume,
    Row::Music,
    Row::Voices,
    Row::Back,
];

impl Row {
    fn name(self) -> &'static str {
        t!(match self {
            Self::Language => "opcoes.idioma",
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
            Self::Back => "opcoes.voltar",
        })
    }
    fn about(self) -> &'static str {
        t!(match self {
            Self::Language => "opcoes.idioma.sobre",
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
            Self::Back => "opcoes.voltar.sobre",
        })
    }
    /// Só liga e desliga, ou refaz a tela: segurar a direção não repete.
    fn flips(self) -> bool {
        matches!(
            self,
            Self::Language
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

fn value(s: &Settings, row: Row) -> String {
    let yes = |b: bool| t!(if b { "valor.ligado" } else { "valor.desligado" }).to_owned();
    match row {
        Row::Language => s.language.name().into(),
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
        Row::Back => String::new(),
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
        Row::Back => {}
    }
    // Escolha manual encerra o ajuste automático.
    s.measured = true;
    s.relabel();
}

const LEVELS: [u32; 11] = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100];

fn open(
    mut ui: Ui,
    open: Res<Open>,
    spoken: Res<Spoken>,
    settings: Res<Settings>,
    (hands, zoom): (Res<Hands>, Res<UiScale>),
    mut focus: ResMut<Focus>,
    old: Query<Entity, With<Screen>>,
) {
    if !open.0 || !old.is_empty() && !spoken.is_changed() {
        return;
    }
    let mut at = 0;
    for e in &old {
        // A língua acabou de mudar aqui mesmo: a tela se refaz na mesma linha.
        at = focus.at(DEPTH);
        ui.cmd.entity(e).despawn();
    }
    focus.open(DEPTH, ROWS.len(), at);
    let root = ui.frame(Screen, 20);
    ui.veil(root, 1.);
    ui.label(root, 70., 34., t!("opcoes.titulo"), 40., CREAM);
    if hands.menu().touch() || zoom.0 < super::Screen::SMALL {
        return large(&mut ui, root, &settings, at, hands.menu().touch());
    }
    for (i, line) in ROWS.into_iter().enumerate() {
        let last = line == Row::Back;
        let gap = if last { 10. } else { 0. };
        let y = 94. + i as f32 * 30.5 + gap;
        let row = ui.item(root, rect(70., y, 640., 28.), DEPTH, i);
        ui.label(row, 18., 4., line.name(), 17., CREAM);
        let e = ui.label(row, 360., 4., value(&settings, line), 17., MINT);
        ui.cmd.entity(e).insert(Value(line));
        if !last {
            for (x, sign, up) in [(312., "‹", false), (598., "›", true)] {
                let b = ui.label(row, x, -2., sign, 24., GOLD);
                turns(&mut ui, b, line, up);
            }
        }
    }
    let side = ui.plate(root, rect(750., 94., 460., 300.), NAVY, LINE);
    ui.icon(side, 24., 22., 44., Icon::Gear);
    let about = ui.block(side, (24., 84., 410.), ROWS[at].about(), 19., CREAM);
    ui.cmd.entity(about).insert(About);
    tips(&mut ui, root, rect(750., 638., 460., 26.), &footer());
}

fn footer() -> [(Act, &'static str); 2] {
    [
        (Act::Turn, t!("rodape.mudar")),
        (Act::Back, t!("rodape.voltar")),
    ]
}

/// As mesmas linhas da altura do dedo: o idioma ao lado do título e o resto em duas
/// colunas.
fn large(ui: &mut Ui, root: Entity, settings: &Settings, at: usize, touch: bool) {
    for (i, line) in ROWS.into_iter().enumerate() {
        let (x, y) = match line {
            Row::Back => {
                let row = ui.item(root, rect(70., 642., 150., 54.), DEPTH, i);
                ui.label(row, 40., 13., line.name(), 20., CREAM);
                break;
            }
            Row::Language => (650., 24.),
            _ => (
                70. + ((i - 1) / 9) as f32 * 580.,
                96. + ((i - 1) % 9) as f32 * 60.,
            ),
        };
        let row = ui.item(root, rect(x, y, 560., 54.), DEPTH, i);
        ui.label(row, 20., 14., line.name(), 19., CREAM);
        // O valor fica no meio das duas setas.
        let hold = ui.cmd.spawn((ChildOf(row), rect(306., 0., 192., 52.))).id();
        ui.cmd.entity(hold).insert(Pickable::IGNORE);
        let e = ui.center(hold, 17., value(settings, line), 18., MINT);
        ui.cmd.entity(e).insert(Value(line));
        for (x, sign, up) in [(246., "‹", false), (498., "›", true)] {
            let node = Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..rect(x, 0., 60., 52.)
            };
            let b = ui.cmd.spawn((ChildOf(row), node)).id();
            let text = ui.label(b, 0., 0., sign, 32., GOLD);
            ui.cmd
                .entity(text)
                .insert((Node::default(), Pickable::IGNORE));
            turns(ui, b, line, up);
        }
    }
    let about = ui.block(root, (250., 646., 640.), ROWS[at].about(), 18., MUTED);
    ui.cmd.entity(about).insert(About);
    if !touch {
        tips(ui, root, rect(920., 656., 300., 26.), &footer());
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
    mut open: ResMut<Open>,
    mut focus: ResMut<Focus>,
    mut settings: ResMut<Settings>,
    screen: Query<Entity, With<Screen>>,
    fresh: Query<(), Added<Screen>>,
    mut values: Query<(&Value, &mut Text), Without<About>>,
    mut about: Query<&mut Text, With<About>>,
) {
    // O toque que abriu a tela não pode valer também para a primeira linha.
    if !open.0 || !focus.active(DEPTH) || !fresh.is_empty() {
        return;
    }
    let row = ROWS[focus.at(DEPTH)];
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    if nav.back || (press && row == Row::Back) {
        for e in &screen {
            commands.entity(e).despawn();
        }
        open.bypass_change_detection().0 = false;
        focus.close(DEPTH);
        settings.save();
        return;
    }
    // Segurar corre pelas listas, mas não fica ligando e desligando.
    let side = (nav.left || nav.right) && !(nav.again && row.flips());
    if row != Row::Back && (side || press) {
        adjust(&mut settings, row, !nav.left);
    }
    if settings.is_changed() || focus.is_changed() {
        for (v, mut text) in &mut values {
            write(&mut text, value(&settings, v.0));
        }
        for mut text in &mut about {
            write(&mut text, row.about().into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_press_that_opens_the_screen_changes_nothing() {
        let mut app = App::new();
        app.insert_resource(Open(true))
            .insert_resource(Nav {
                ok: true,
                ..default()
            })
            .init_resource::<Focus>()
            .init_resource::<Settings>()
            .add_systems(Update, change);
        app.world_mut()
            .resource_mut::<Focus>()
            .open(DEPTH, ROWS.len(), 0);
        app.world_mut().spawn(Screen);
        let before = app.world().resource::<Settings>().clone();
        app.update();
        assert_eq!(*app.world().resource::<Settings>(), before);
        app.update();
        assert_ne!(*app.world().resource::<Settings>(), before);
    }

    #[test]
    fn every_row_changes_and_presets_follow() {
        let mut s = Settings::default();
        for row in ROWS.into_iter().filter(|r| *r != Row::Back) {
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
            (Row::Shake, false),
            (Row::Volume, true),
        ] {
            let at = ROWS.iter().position(|r| *r == row).unwrap();
            let mut app = App::new();
            app.insert_resource(Open(true))
                .insert_resource(Nav {
                    right: true,
                    again: true,
                    ..default()
                })
                .init_resource::<Focus>()
                .init_resource::<Settings>()
                .add_systems(Update, change);
            app.world_mut()
                .resource_mut::<Focus>()
                .open(DEPTH, ROWS.len(), at);
            app.world_mut().spawn(Screen);
            let before = app.world().resource::<Settings>().clone();
            app.update();
            app.update();
            let same = *app.world().resource::<Settings>() == before;
            assert_eq!(same, !moves, "{row:?}");
        }
    }
}
