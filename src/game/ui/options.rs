//! Opções: gráficos, som e conforto. Tudo vale na hora, sem reiniciar.
use super::*;
use crate::game::{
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
        (open.run_if(resource_changed::<Open>), change).chain(),
    );
}

const DEPTH: usize = 2;

#[derive(Component)]
struct Screen;
#[derive(Component)]
struct Value(usize);
#[derive(Component)]
struct About;

/// Nome, explicação e se pesa mais na placa de vídeo.
const ROWS: [(&str, &str); 17] = [
    (
        "Qualidade gráfica",
        "Ajusta de uma vez as opções abaixo. Médio é o alvo para vídeo integrado.",
    ),
    (
        "Resolução do 3D",
        "A opção que mais ajuda em vídeo fraco. A interface continua nítida.",
    ),
    (
        "Ajuste automático",
        "Baixa a resolução do 3D por conta própria quando o jogo ameaça travar.",
    ),
    (
        "Sombras",
        "Desligadas, sobra só a sombra redonda sob os personagens.",
    ),
    (
        "Antisserrilhado",
        "FXAA é barato e suaviza um pouco o texto do mundo. MSAA é mais limpo e pesa mais.",
    ),
    (
        "Brilho",
        "Luz que transborda de cristais e magias. Só para placas dedicadas.",
    ),
    (
        "Partículas",
        "Fagulhas do cenário e estilhaços dos impactos.",
    ),
    (
        "Luzes de magia",
        "Quantos projéteis iluminam o cenário ao mesmo tempo.",
    ),
    (
        "Sincronia vertical",
        "Evita cortes na imagem. Desligar reduz o atraso dos comandos.",
    ),
    (
        "Limite de quadros",
        "Um teto estável gasta menos bateria e esquenta menos.",
    ),
    ("Tela cheia", "Sem borda, na resolução do monitor."),
    ("Mostrar quadros", "Contador no canto superior direito."),
    ("Tremor de tela", "Impactos e chegada dos chefes."),
    (
        "Clarões",
        "Brilho branco nos acertos. Desligue se incomodar a vista.",
    ),
    ("Volume geral", "Efeitos e música."),
    ("Música", "Só a trilha."),
    ("Voltar", "As opções já estão salvas."),
];

fn value(s: &Settings, row: usize) -> String {
    let yes = |b: bool| if b { "Ligado" } else { "Desligado" }.to_owned();
    match row {
        0 => s.preset.name().into(),
        1 if s.relief > 0 => format!("{} % (agora {} %)", s.scale, s.resolution()),
        1 => format!("{} %", s.scale),
        2 => yes(s.adaptive),
        3 => match s.shadows {
            0 => "Desligadas".into(),
            512 => "Baixas".into(),
            1024 => "Médias".into(),
            _ => "Altas".into(),
        },
        4 => match (s.msaa, s.fxaa) {
            (2, _) => "MSAA 2×".into(),
            (4.., _) => "MSAA 4×".into(),
            (_, true) => "FXAA".into(),
            _ => "Desligado".into(),
        },
        5 => yes(s.bloom),
        6 => format!("{} %", s.particles),
        7 => s.lights.to_string(),
        8 => yes(s.vsync),
        9 if s.fps_cap == 0 => "Sem limite".into(),
        9 => format!("{} fps", s.fps_cap),
        10 => yes(s.fullscreen),
        11 => yes(s.show_fps),
        12 => yes(s.shake),
        13 => yes(s.flashes),
        14 => format!("{} %", s.volume),
        15 => format!("{} %", s.music),
        _ => String::new(),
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

fn adjust(s: &mut Settings, row: usize, up: bool) {
    match row {
        0 => {
            let now = if s.preset == Preset::Personalizado {
                Preset::Medio
            } else {
                s.preset
            };
            s.apply(step(&Preset::LIST, now, up));
            s.measured = true;
            return;
        }
        1 => s.scale = step(&[50, 60, 70, 80, 90, 100], s.scale.div_ceil(10) * 10, up),
        2 => s.adaptive = !s.adaptive,
        3 => s.shadows = step(&[0, 512, 1024, 2048], s.shadows, up),
        4 => {
            let list = [(1, false), (1, true), (2, false), (4, false)];
            let now = if s.msaa > 1 {
                (s.msaa, false)
            } else {
                (1, s.fxaa)
            };
            (s.msaa, s.fxaa) = step(&list, now, up);
        }
        5 => s.bloom = !s.bloom,
        6 => s.particles = step(&[0, 30, 60, 100], s.particles, up),
        7 => s.lights = step(&[0, 2, 4, 8, 12], s.lights, up),
        8 => s.vsync = !s.vsync,
        9 => s.fps_cap = step(&[30, 45, 60, 90, 120, 144, 0], s.fps_cap, up),
        10 => s.fullscreen = !s.fullscreen,
        11 => s.show_fps = !s.show_fps,
        12 => s.shake = !s.shake,
        13 => s.flashes = !s.flashes,
        14 => s.volume = step(&LEVELS, s.volume.div_ceil(10) * 10, up),
        15 => s.music = step(&LEVELS, s.music.div_ceil(10) * 10, up),
        _ => {}
    }
    // Escolha manual encerra o ajuste automático.
    s.measured = true;
    s.relabel();
}

const LEVELS: [u32; 11] = [0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100];

fn open(
    mut ui: Ui,
    open: Res<Open>,
    settings: Res<Settings>,
    (hands, zoom): (Res<Hands>, Res<UiScale>),
    mut focus: ResMut<Focus>,
    old: Query<Entity, With<Screen>>,
) {
    if !open.0 || !old.is_empty() {
        return;
    }
    focus.open(DEPTH, ROWS.len(), 0);
    let root = ui.frame(Screen, 20);
    ui.veil(root, 1.);
    ui.label(root, 70., 34., "Opções", 40., CREAM);
    if hands.menu().touch() || zoom.0 < super::Screen::SMALL {
        return large(&mut ui, root, &settings, hands.menu().touch());
    }
    for (i, (name, _)) in ROWS.into_iter().enumerate() {
        let gap = if i == ROWS.len() - 1 { 10. } else { 0. };
        let y = 96. + i as f32 * 34. + gap;
        let row = ui.item(root, rect(70., y, 640., 31.), DEPTH, i);
        ui.label(row, 18., 5., name, 17., CREAM);
        let e = ui.label(row, 360., 5., value(&settings, i), 17., MINT);
        ui.cmd.entity(e).insert(Value(i));
        if i < ROWS.len() - 1 {
            for (x, sign, up) in [(312., "‹", false), (598., "›", true)] {
                let b = ui.label(row, x, -1., sign, 24., GOLD);
                turns(&mut ui, b, i, up);
            }
        }
    }
    let side = ui.plate(root, rect(750., 96., 460., 300.), NAVY, LINE);
    ui.icon(side, 24., 22., 44., Icon::Gear);
    let about = ui.block(side, (24., 84., 410.), ROWS[0].1, 19., CREAM);
    ui.cmd.entity(about).insert(About);
    let list = [(Act::Turn, "Mudar"), (Act::Back, "Voltar")];
    tips(&mut ui, root, rect(750., 638., 460., 26.), &list);
}

/// As mesmas linhas em duas colunas, da altura do dedo.
fn large(ui: &mut Ui, root: Entity, settings: &Settings, touch: bool) {
    let last = ROWS.len() - 1;
    for (i, (name, _)) in ROWS.into_iter().enumerate() {
        if i == last {
            let row = ui.item(root, rect(70., 642., 150., 54.), DEPTH, i);
            ui.label(row, 40., 13., name, 20., CREAM);
            break;
        }
        let (x, y) = (70. + (i / 8) as f32 * 580., 96. + (i % 8) as f32 * 67.);
        let row = ui.item(root, rect(x, y, 560., 58.), DEPTH, i);
        ui.label(row, 20., 16., name, 19., CREAM);
        // O valor fica no meio das duas setas.
        let hold = ui.cmd.spawn((ChildOf(row), rect(306., 0., 192., 56.))).id();
        ui.cmd.entity(hold).insert(Pickable::IGNORE);
        let e = ui.center(hold, 17., value(settings, i), 18., MINT);
        ui.cmd.entity(e).insert(Value(i));
        for (x, sign, up) in [(246., "‹", false), (498., "›", true)] {
            let node = Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..rect(x, 0., 60., 56.)
            };
            let b = ui.cmd.spawn((ChildOf(row), node)).id();
            let text = ui.label(b, 0., 0., sign, 32., GOLD);
            ui.cmd
                .entity(text)
                .insert((Node::default(), Pickable::IGNORE));
            turns(ui, b, i, up);
        }
    }
    let about = ui.block(root, (250., 646., 640.), ROWS[0].1, 18., MUTED);
    ui.cmd.entity(about).insert(About);
    if !touch {
        let list = [(Act::Turn, "Mudar"), (Act::Back, "Voltar")];
        tips(ui, root, rect(920., 656., 300., 26.), &list);
    }
}

/// Tocar na seta muda a linha sem contar como toque nela.
fn turns(ui: &mut Ui, e: Entity, row: usize, up: bool) {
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
    let row = focus.at(DEPTH);
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    if nav.back || (press && row == ROWS.len() - 1) {
        for e in &screen {
            commands.entity(e).despawn();
        }
        open.bypass_change_detection().0 = false;
        focus.close(DEPTH);
        settings.save();
        return;
    }
    // Segurar corre pelas listas, mas não fica ligando e desligando.
    let toggle = matches!(row, 2 | 5 | 8 | 10..=13);
    let side = (nav.left || nav.right) && !(nav.again && toggle);
    if row < ROWS.len() - 1 && (side || press) {
        adjust(&mut settings, row, !nav.left);
    }
    if settings.is_changed() || focus.is_changed() {
        for (v, mut text) in &mut values {
            write(&mut text, value(&settings, v.0));
        }
        for mut text in &mut about {
            write(&mut text, ROWS[row].1.into());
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
        for (row, (name, _)) in ROWS.iter().enumerate().take(16) {
            let before = value(&s, row);
            adjust(&mut s, row, true);
            if value(&s, row) == before {
                adjust(&mut s, row, false);
            }
            assert_ne!(value(&s, row), before, "{name}");
        }
        assert_eq!(s.preset, Preset::Personalizado);
        adjust(&mut s, 0, false);
        assert_eq!(s.preset, Preset::Baixo);
    }

    #[test]
    fn holding_does_not_flip_a_switch() {
        for (row, moves) in [(12, false), (14, true)] {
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
                .open(DEPTH, ROWS.len(), row);
            app.world_mut().spawn(Screen);
            let before = app.world().resource::<Settings>().clone();
            app.update();
            app.update();
            let same = *app.world().resource::<Settings>() == before;
            assert_eq!(same, !moves, "{}", ROWS[row].0);
        }
    }
}
