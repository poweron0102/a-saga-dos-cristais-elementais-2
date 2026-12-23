//! Caixa de diálogo, ilustrações e cartões de título.
use super::*;
use crate::game::campaign::script::{Beat, Cinema};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(PlayState::Scene), open)
        .add_systems(Update, play.run_if(in_state(PlayState::Scene)));
}

#[derive(Component)]
struct Talk;
#[derive(Component)]
struct Portrait;
#[derive(Component)]
struct Name;
#[derive(Component)]
struct Shown;
#[derive(Component)]
struct Hidden;
#[derive(Component)]
struct Picture;
#[derive(Component)]
struct Caption;
#[derive(Component)]
struct Title;
#[derive(Component)]
struct TitleText(bool);
#[derive(Component)]
struct More;

fn open(mut ui: Ui, device: Res<Device>) {
    let root = ui.frame(DespawnOnExit(PlayState::Scene), 5);
    let picture = ui
        .cmd
        .spawn((
            ChildOf(root),
            Picture,
            Visibility::Hidden,
            rect(0., 0., 1280., 720.),
            ImageNode::default(),
        ))
        .id();
    let _ = picture;
    // Faixas de cinema: dizem que o controle está com a cena.
    for y in [-360., 650.] {
        ui.panel(root, rect(-1280., y, 3840., 430.), 0x02050b, 1.);
    }
    let strip = ui.panel(root, rect(-1280., 560., 3840., 200.), 0x02050b, 0.9);
    ui.cmd.entity(strip).insert((Caption, Visibility::Hidden));
    let caption = ui.block(root, (190., 584., 900.), "", 22., CREAM);
    ui.cmd.entity(caption).insert((
        Caption,
        TextLayout::default().with_justify(Justify::Center),
        TextShadow::default(),
        Visibility::Hidden,
    ));
    let talk = ui.plate(root, rect(150., 488., 980., 178.), INK, LINE);
    ui.cmd.entity(talk).insert((Talk, Visibility::Hidden));
    let face = ui.portrait(talk, 12., 12., 152., 0);
    ui.cmd.entity(face).insert(Portrait);
    let name = ui.label(talk, 188., 16., "", 21., GOLD);
    ui.cmd.entity(name).insert(Name);
    let font = ui.font(20.);
    let text = ui.block(talk, (188., 52., 760.), "", 20., CREAM);
    // O trecho que falta já ocupa o lugar, para as palavras não pularem de linha.
    ui.cmd.entity(text).insert(Shown).with_child((
        Hidden,
        TextSpan::default(),
        font,
        TextColor(Color::NONE),
    ));
    let more = ui.diamond(talk, 944., 144., 12., MINT);
    ui.cmd.entity(more).insert(More);
    let title = ui
        .cmd
        .spawn((
            ChildOf(root),
            Title,
            Visibility::Hidden,
            rect(0., 250., 1280., 160.),
        ))
        .id();
    ui.shade(title, rect(140., 0., 1000., 150.), 0.9);
    let big = ui.center(title, 26., "", 52., GOLD);
    ui.cmd.entity(big).insert(TitleText(true));
    let small = ui.center(title, 98., "", 20., CREAM);
    ui.cmd.entity(small).insert(TitleText(false));
    let hints: [(&str, &str); 2] = if device.0 {
        [("A", "Avançar"), ("Start", "Pular cena")]
    } else {
        [("E", "Avançar"), ("Esc", "Pular cena")]
    };
    ui.hints(root, 960., 682., &hints);
}

type Shows<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Visibility,
        Has<Talk>,
        Has<Picture>,
        Has<Caption>,
        Has<Title>,
        Has<More>,
    ),
    Or<(
        With<Talk>,
        With<Picture>,
        With<Caption>,
        With<Title>,
        With<More>,
    )>,
>;

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn play(
    cinema: Res<Cinema>,
    assets: Res<AssetServer>,
    mut shows: Shows,
    mut images: ParamSet<(
        Single<&mut ImageNode, With<Portrait>>,
        Single<&mut ImageNode, With<Picture>>,
    )>,
    mut texts: ParamSet<(
        Single<(&mut Text, &mut TextColor), With<Name>>,
        Single<&mut Text, With<Shown>>,
        Single<&mut Text, (With<Caption>, With<Text>)>,
        Query<(&TitleText, &mut Text)>,
    )>,
    mut rest: Single<&mut TextSpan, With<Hidden>>,
    mut last: Local<Option<(usize, Beat)>>,
) {
    let Some(beat) = cinema.beat() else {
        *last = None;
        return;
    };
    let total = beat.text().chars().count();
    let shown = cinema.letters().min(total);
    for (mut vis, talk, picture, caption, title, more) in &mut shows {
        let on = match beat {
            Beat::Say(..) => talk || (more && shown == total),
            Beat::Picture(..) => picture || caption,
            Beat::Card(..) => title,
            // A caixa some durante os movimentos de câmera.
            _ => false,
        };
        vis.set_if_neq(match (on, more) {
            (true, true) => Visibility::Inherited,
            (true, _) => Visibility::Visible,
            _ => Visibility::Hidden,
        });
    }
    let fresh = last.as_ref() != Some(&(cinema.at, *beat));
    if fresh {
        *last = Some((cinema.at, *beat));
        match beat {
            Beat::Say(who, _) => {
                images.p0().rect = Some(portrait_rect(who.portrait()));
                let mut name = texts.p0();
                name.0.0 = who.name().into();
                name.1.0 = color(who.color());
            }
            Beat::Picture(name, _) => {
                images.p1().image = assets.load(format!("ui/cena-{name}.png"));
            }
            Beat::Card(big, small) => {
                for (t, mut text) in &mut texts.p3() {
                    text.0 = if t.0 { *big } else { *small }.into();
                }
            }
            _ => {}
        }
    }
    let cut = beat
        .text()
        .char_indices()
        .nth(shown)
        .map_or(beat.text().len(), |c| c.0);
    let (now, later) = beat.text().split_at(cut);
    match beat {
        Beat::Say(..) => {
            write(&mut texts.p1(), now.into());
            if rest.0 != later {
                rest.0 = later.into();
            }
        }
        Beat::Picture(..) => write(&mut texts.p2(), beat.text().into()),
        _ => {}
    }
}
