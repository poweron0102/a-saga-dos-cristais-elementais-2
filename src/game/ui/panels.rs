//! Balcões da vila: melhorias, portais, Reator e créditos.
use super::*;
use crate::game::campaign::{
    Progress, REACTOR, Sector, THRONE, Upgrade,
    script::{After, Counter},
    stages::stage,
    village::NpcId,
};

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(PlayState::Panel), open)
        .add_systems(Update, choose.run_if(in_state(PlayState::Panel)));
}

#[derive(Component)]
struct Screen;

/// Fases oferecidas pelo portal aberto.
fn rooms(after: After) -> Vec<u8> {
    match after {
        After::Portal(s) => (s.first()..s.first() + 4).collect(),
        After::Reactor => vec![REACTOR, THRONE],
        _ => vec![],
    }
}

fn open(
    ui: Ui,
    counter: Res<Counter>,
    progress: Res<Progress>,
    focus: ResMut<Focus>,
    device: Res<Device>,
) {
    draw(ui, counter.0, &progress, focus, device.0, None);
}

fn draw(
    mut ui: Ui,
    after: After,
    progress: &Progress,
    mut focus: ResMut<Focus>,
    pad: bool,
    keep: Option<usize>,
) {
    let root = ui.frame((Screen, DespawnOnExit(PlayState::Panel)), 7);
    match after {
        After::Shop(u) => {
            shop(&mut ui, root, u, progress);
            focus.open(1, 2, keep.unwrap_or(0));
        }
        After::Portal(_) | After::Reactor => {
            let list = rooms(after);
            // Começa na próxima fase que falta.
            let at = list
                .iter()
                .position(|r| !progress.cleared.contains(r))
                .unwrap_or(0);
            focus.open(1, list.len(), at);
            portal(&mut ui, root, after, &list, progress);
        }
        _ => {
            credits(&mut ui, root, progress);
            focus.open(1, 1, 0);
            return;
        }
    }
    let keys: [(&str, &str); 2] = if pad {
        [("A", "Confirmar"), ("B", "Voltar")]
    } else {
        [("Enter", "Confirmar"), ("Esc", "Voltar")]
    };
    ui.shade(root, rect(20., 656., 460., 46.), 0.9);
    ui.hints(root, 92., 666., &keys);
}

fn shop(ui: &mut Ui, root: Entity, u: Upgrade, progress: &Progress) {
    let keeper = NpcId::ALL
        .into_iter()
        .find(|n| n.shop() == Some(u))
        .unwrap_or(NpcId::Brasa);
    let panel = ui.plate(root, rect(80., 190., 500., 430.), INK, LINE);
    ui.portrait(panel, 20., 20., 112., 2 + keeper as usize);
    ui.label(panel, 152., 30., keeper.name(), 24., keeper.color());
    ui.label(
        panel,
        152.,
        66.,
        format!("Melhoria de {}", u.name()),
        18.,
        CREAM,
    );
    ui.icon(panel, 152., 96., 28., Icon::Fragment);
    ui.label(
        panel,
        188.,
        99.,
        format!("{} Fragmentos", progress.fragments),
        17.,
        GOLD,
    );
    ui.panel(panel, rect(20., 150., 458., 1.), LINE, 1.);
    let icon = match u {
        Upgrade::Vida => Icon::Heart,
        Upgrade::Dano => Icon::Damage,
        Upgrade::Mana => Icon::Mana,
        Upgrade::Carga => Icon::Charge,
    };
    ui.icon(panel, 24., 168., 72., icon);
    ui.block(panel, (116., 172., 360.), u.effect(), 19., CREAM);
    let level = progress.level(u);
    for i in 0..3 {
        let c = if i < level { GOLD } else { LINE };
        ui.diamond(panel, 122. + i as f32 * 30., 226., 14., c);
    }
    ui.label(panel, 220., 222., format!("Nível {level} de 3"), 16., MUTED);
    let (text, c) = match progress.price(u) {
        None => ("No nível máximo".into(), MUTED),
        Some(0) => ("Receber de presente".into(), MINT),
        Some(p) if p <= progress.fragments => (format!("Melhorar por {p}"), CREAM),
        Some(p) => (
            format!("Faltam {} Fragmentos", p - progress.fragments),
            MUTED,
        ),
    };
    let row = ui.item(panel, rect(20., 270., 458., 60.), 1, 0);
    ui.center(row, 18., text, 19., c);
    let row = ui.item(panel, rect(20., 344., 458., 60.), 1, 1);
    ui.center(row, 18., "Até logo", 19., CREAM);
}

fn portal(ui: &mut Ui, root: Entity, after: After, list: &[u8], progress: &Progress) {
    ui.shade(root, rect(-60., 60., 720., 590.), 0.95);
    let (name, c, icon) = match after {
        After::Portal(s) => (s.name(), s.color(), Icon::rune(s.rune())),
        _ => ("Reator da Convergência", 0xd8b4ff, Icon::Crown),
    };
    ui.icon(root, 92., 84., 64., icon);
    ui.label(root, 172., 80., name, 36., c);
    let about = match after {
        After::Portal(Sector::Fogo) => "Gêiseres em fileiras. Água e Gelo apagam por um tempo.",
        After::Portal(Sector::Agua) => "Canais fundos. Gelo vira ponte, fogo derrete.",
        After::Portal(Sector::Terra) => "O teto cai, e as rochas quebram com Explosão.",
        After::Portal(Sector::Ar) => "Rajadas que empurram. Um bloco faz sombra de vento.",
        _ => "Os quatro perigos juntos, e alguém no fim.",
    };
    ui.label(root, 172., 126., about, 16., MUTED);
    for (i, &room) in list.iter().enumerate() {
        let done = progress.cleared.contains(&room);
        let open = progress.open(room);
        let boss = room % 10 == 3 || room == THRONE;
        let row = ui.item(root, rect(92., 176. + i as f32 * 84., 500., 72.), 1, i);
        let (mark, tint) = if done {
            (Icon::Check, MINT)
        } else if !open {
            (Icon::Lock, MUTED)
        } else if boss {
            (Icon::Crown, GOLD)
        } else {
            (Icon::Quest, GOLD)
        };
        ui.icon(row, 14., 16., 40., mark);
        let title = stage(room).map_or("", |s| s.name);
        ui.label(
            row,
            72.,
            13.,
            if open { title } else { "Bloqueada" },
            20.,
            if open { CREAM } else { MUTED },
        );
        let info = match (done, open, boss) {
            (true, ..) => "Concluída. Dá para repetir",
            (_, false, _) => "Vença a fase anterior",
            (_, _, true) => "Guardião do setor",
            _ => "Disponível",
        };
        ui.label(row, 72., 41., info, 16., tint);
        if !boss {
            let found = progress.memories.contains(&room);
            let e = ui.icon(row, 444., 18., 36., Icon::Memory);
            if !found {
                ui.cmd.entity(e).insert(ImageNode {
                    color: Color::WHITE.with_alpha(0.22),
                    ..Icon::Memory.image(&ui.assets)
                });
            }
        }
    }
    if let After::Portal(s) = after {
        let (piece, glyph) = s.reward();
        let y = 176. + list.len() as f32 * 84. + 12.;
        ui.label(
            root,
            92.,
            y,
            if progress.crystals[s as usize] {
                "Vocês já trouxeram:"
            } else {
                "O guardião deixa:"
            },
            16.,
            MUTED,
        );
        ui.icon(root, 92., y + 26., 40., Icon::block(piece));
        ui.label(root, 140., y + 36., piece.spec().name, 17., CREAM);
        ui.icon(root, 330., y + 26., 40., Icon::glyph(Some(glyph)));
        ui.label(
            root,
            378.,
            y + 36.,
            format!("Glifo {}", glyph.name()),
            17.,
            CREAM,
        );
    }
}

fn credits(ui: &mut Ui, root: Entity, progress: &Progress) {
    ui.veil(root, 1.);
    let image = ui.assets.load("ui/cena-final.png");
    ui.cmd.spawn((
        ChildOf(root),
        rect(0., 0., 1280., 720.),
        ImageNode {
            color: Color::srgb(0.42, 0.42, 0.5),
            ..ImageNode::new(image)
        },
    ));
    ui.center(root, 92., "A Saga dos Cristais Elementais II", 46., GOLD);
    ui.center(
        root,
        168.,
        "Quatro cristais, duas guildas, uma cidade.",
        20.,
        CREAM,
    );
    for (i, line) in [
        format!("Tempo de aventura   {}", clock(progress.seconds)),
        format!("Memórias de Aurélia   {} de 13", progress.memories.len()),
        format!("Fragmentos guardados   {}", progress.fragments),
    ]
    .into_iter()
    .enumerate()
    {
        ui.center(root, 260. + i as f32 * 36., line, 20., CREAM);
    }
    ui.center(
        root,
        420.,
        "Rudeus   •   Mine   •   Brasa   •   Selênio   •   Odete   •   Varga",
        18.,
        MINT,
    );
    ui.center(
        root,
        450.,
        "Tico   •   Nilo   •   Íris   •   Faísca   •   Aurélia",
        18.,
        MINT,
    );
    ui.center(
        root,
        510.,
        "A vila e as fases continuam abertas.",
        17.,
        MUTED,
    );
    let row = ui.item(root, rect(470., 560., 340., 56.), 1, 0);
    ui.center(row, 16., "Continuar na vila", 19., CREAM);
}

#[allow(clippy::too_many_arguments)]
fn choose(
    mut ui: Ui,
    nav: Res<Nav>,
    counter: Res<Counter>,
    device: Res<Device>,
    mut focus: ResMut<Focus>,
    mut progress: ResMut<Progress>,
    mut run: ResMut<Run>,
    mut next: ResMut<NextState<PlayState>>,
    screen: Query<(Entity, Has<ChildOf>), With<Screen>>,
) {
    let press = nav.ok || std::mem::take(&mut focus.bypass_change_detection().click);
    let mut leave = nav.back;
    if press && !leave {
        match counter.0 {
            After::Shop(u) if focus.at(1) == 0 => {
                if progress.buy(u) {
                    run.notify(format!("{} no nível {}", u.name(), progress.level(u)));
                    for (e, _) in &screen {
                        ui.cmd.entity(e).despawn();
                    }
                    draw(ui, counter.0, &progress, focus, device.0, Some(0));
                }
                return;
            }
            After::Portal(_) | After::Reactor => {
                let room = rooms(counter.0)[focus.at(1)];
                if !progress.open(room) {
                    return;
                }
                run.pending = Some(room);
                leave = true;
            }
            _ => leave = true,
        }
    }
    if leave {
        focus.close(1);
        next.set(PlayState::Exploring);
    }
}
