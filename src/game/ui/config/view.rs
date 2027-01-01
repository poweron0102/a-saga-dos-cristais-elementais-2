//! Desenho da Oficina e do Grimório.
use super::*;
use crate::game::{
    campaign::Sector,
    magic::{describe, resolve_element},
    visuals::{
        art::{At, GLASS, GLOW, Painter, Shape, v, yaw},
        models,
    },
};
use bevy::picking::hover::Hovered;

const ERROR: u32 = 0xff9686;
const FORMS: [(&str, Icon, &str); 3] = [
    ("Projétil", Icon::Bolt, "9 mana"),
    ("Área", Icon::Area, "24 mana"),
    ("Infusão", Icon::Infuse, "18 mana"),
];

#[derive(Component)]
pub(super) struct Rebuild;
#[derive(Component)]
pub(super) struct Lens(pub f32);
#[derive(Component)]
pub(super) struct Maquette;
#[derive(Component)]
pub(super) struct Edge(u32);

pub(super) fn hover(mut controls: Query<(&Hovered, &Edge, &mut BorderColor), Changed<Hovered>>) {
    for (state, base, mut border) in &mut controls {
        *border = BorderColor::all(color(if !state.0 { base.0 } else { CREAM }));
    }
}

/// A maquete gira com suavidade, sem refazer a malha.
pub(super) fn spin(
    time: Res<Time<Real>>,
    ed: Res<Editor>,
    mut models: Query<&mut Transform, With<Maquette>>,
    lens: Single<(&mut Lens, &mut Camera)>,
) {
    // A imagem da maquete fica guardada na textura. A câmera só acorda quando
    // algo muda, com folga para as malhas novas chegarem à placa.
    let (mut lens, mut camera) = lens.into_inner();
    lens.0 = (lens.0 - time.delta_secs()).max(0.);
    if camera.is_active != (lens.0 > 0.) {
        camera.is_active = lens.0 > 0.;
    }
    let goal = yaw(ed.angle * FRAC_PI_2);
    for mut t in &mut models {
        if t.rotation.angle_between(goal) > 0.001 {
            lens.0 = lens.0.max(0.2);
            t.rotation = t
                .rotation
                .slerp(goal, 1. - (-14. * time.delta_secs()).exp());
        }
    }
}

impl Ui<'_, '_> {
    fn choice(&mut self, parent: Entity, node: Node, action: Edit, edge: u32) -> Entity {
        let fill = match edge {
            GOLD => 0x393039,
            PINK => 0x3b2641,
            MINT => 0x153b39,
            _ => NAVY,
        };
        let e = self.plate(parent, node, fill, edge);
        self.cmd
            .entity(e)
            .insert((Hovered::default(), Edge(edge)))
            .observe(move |_: On<PointerClick>, mut input: MessageWriter<Edit>| {
                input.write(action);
            });
        e
    }
}

/// Uma frase com botões no meio da placa.
fn middle(ui: &mut Ui, plate: Entity, text: &str, gear: Gear, size: f32) {
    let node = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        justify_content: JustifyContent::Center,
        ..default()
    };
    rich(ui, plate, node, Rich::new(text, gear, size, CREAM));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    mut ui: Ui,
    mut p: Painter,
    mut ed: ResMut<Editor>,
    old: Query<(Entity, Option<&Transform>), With<Rebuild>>,
    mut lens: Single<&mut Lens>,
    mode: Res<ControlMode>,
    hands: Res<Hands>,
    devices: Query<Entity, With<Gamepad>>,
    pads_query: Query<&Gamepad>,
) {
    if !ed.dirty {
        return;
    }
    ed.dirty = false;
    let mut turn = yaw(ed.angle * FRAC_PI_2);
    for (e, t) in &old {
        if let Some(t) = t {
            turn = t.rotation;
        }
        ui.cmd.entity(e).despawn();
    }
    let coop = *mode == ControlMode::LocalCoop;
    // A dois, cada coluna mostra as teclas do dono. Rudeus só tem controle quando há dois.
    let gears = if coop {
        let list = pads(&devices);
        let brand = |id| {
            let pad = pads_query.get(pad_for(*mode, id, &list)?).ok()?;
            Some(hands.brand(pad))
        };
        [
            brand(HeroId::Rudeus).unwrap_or(Gear::Keys),
            brand(HeroId::Mine).unwrap_or(hands.pad()),
        ]
    } else {
        [hands.menu(); 2]
    };
    // No Grimório não há maquete para desenhar.
    lens.0 = if coop || ed.side == 0 {
        lens.0.max(0.6)
    } else {
        0.
    };
    let root = ui.frame((DespawnOnExit(PlayState::ConfigMenu), Rebuild), 5);
    ui.veil(root, 1.);
    for (side, name, c) in [(0, "Oficina", GOLD), (1, "Grimório", PINK)] {
        let x = if coop {
            12. + side as f32 * 640.
        } else {
            24. + side as f32 * 226.
        };
        let on = coop || ed.side == side;
        let tab = if coop {
            ui.plate(root, rect(x, 10., 214., 46.), NAVY, c)
        } else {
            ui.choice(
                root,
                rect(x, 10., 214., 46.),
                Edit::Tab(side),
                if on { c } else { LINE },
            )
        };
        let face = if side == 0 { Icon::Rudeus } else { Icon::Mine };
        ui.icon(tab, 8., 5., 34., face);
        ui.label(tab, 52., 11., name, 19., if on { CREAM } else { MUTED });
        if coop {
            let who = match (ed.ready[side], side) {
                (true, _) => "Pronto",
                (_, 0) => "Rudeus",
                _ => "Mine",
            };
            ui.label(tab, 150., 14., who, 16., c);
        }
    }
    if !coop {
        ui.hints(root, 480., 20., gears[0], &["{G|select} Trocar aba"]);
    }
    if coop {
        ui.panel(root, rect(639., 12., 2., 600.), LINE, 1.);
    }
    if coop || ed.side == 0 {
        workshop(&mut ui, root, &ed, coop, gears[0]);
        model(&mut p, &ed, turn);
    }
    if coop || ed.side == 1 {
        grimoire(&mut ui, root, &ed, coop, gears[1]);
    }
    footer(&mut ui, root, &ed, coop, gears);
}

fn workshop(ui: &mut Ui, root: Entity, ed: &Editor, coop: bool, gear: Gear) {
    let grid = ed.grid();
    // Projetos 1 a 3, com o estado de cada um.
    for i in 0..3 {
        let g = &ed.grids[i];
        let fault = ed.fault(i).is_some();
        let edge = if ed.slot == i { GOLD } else { LINE };
        let node = if coop {
            rect(12. + 206. * i as f32, 64., 200., 46.)
        } else {
            rect(704. + 184. * i as f32, 10., 176., 46.)
        };
        let b = ui.choice(root, node, Edit::Slot(i), edge);
        ui.label(b, 12., 5., format!("{}  {}", i + 1, g.name()), 17., CREAM);
        ui.label(
            b,
            12.,
            25.,
            if fault {
                "Rascunho"
            } else if g.armored() {
                "Blindado"
            } else {
                "Pronto"
            },
            14.,
            if fault { ERROR } else { MINT },
        );
    }
    let area = stand(coop);
    let view = ui
        .cmd
        .spawn((
            ChildOf(root),
            rect(area.x, area.y, area.z, area.w),
            ImageNode::new(ed.target.clone()),
        ))
        .id();
    if ed.upgraded {
        ui.label(
            view,
            14.,
            10.,
            format!("Camada {} de 3", ed.cursor.y + 1),
            16.,
            GOLD,
        );
    }
    let piece = ed.piece.spec();
    let bar = ui.panel(view, rect(0., area.w - 36., area.z, 36.), INK, 0.8);
    ui.center(
        bar,
        8.,
        match ed.at(ed.cursor) {
            Some(b) if b.kind == ed.piece => format!("{} nesta casa", piece.name),
            Some(b) => format!("Trocar {} por {}", b.kind.spec().name, piece.name),
            None => format!("Encaixar {}", piece.name),
        },
        16.,
        CREAM,
    );
    // Peças.
    let (x0, y0, w, h, gap, icon) = if coop {
        (392., 118., 118., 62., 6., 30.)
    } else {
        (24., 80., 136., 98., 8., 46.)
    };
    let locked = [
        (BlockKind::Mortar, Sector::Fogo),
        (BlockKind::FieldShield, Sector::Agua),
        (BlockKind::ArcaneSteel, Sector::Terra),
        (BlockKind::Coil, Sector::Ar),
    ];
    let mut cards: Vec<(BlockKind, Option<Sector>)> =
        ed.pieces.iter().map(|k| (*k, None)).collect();
    if ed.upgraded {
        cards.extend(
            locked
                .into_iter()
                .filter(|(k, _)| !ed.pieces.contains(k))
                .map(|(k, s)| (k, Some(s))),
        );
    }
    for (i, (kind, lock)) in cards.into_iter().enumerate() {
        let node = rect(
            x0 + (i % 2) as f32 * (w + gap),
            y0 + (i / 2) as f32 * (h + gap),
            w,
            h,
        );
        if let Some(sector) = lock {
            let b = ui.plate(root, node, INK, LINE);
            ui.icon(b, w - 30., 8., 22., Icon::Lock);
            let e = ui.icon(b, 8., 6., icon, Icon::block(kind));
            ui.cmd.entity(e).insert(ImageNode {
                color: Color::WHITE.with_alpha(0.3),
                ..Icon::block(kind).image(&ui.assets)
            });
            ui.label(
                b,
                9.,
                h - 24.,
                format!("Setor {}", sector.rune().name()),
                14.,
                MUTED,
            );
            continue;
        }
        let edge = if ed.piece == kind { GOLD } else { LINE };
        let b = ui.choice(root, node, Edit::Piece(kind), edge);
        ui.icon(b, 8., 6., icon, Icon::block(kind));
        let spec = kind.spec();
        if !gear.pad() && !coop {
            ui.label(b, w - 20., 6., (i + 1).to_string(), 15., MUTED);
        }
        ui.label(
            b,
            icon + 16.,
            if coop { 8. } else { 26. },
            spec.charge.to_string(),
            17.,
            GOLD,
        );
        ui.icon(
            b,
            icon + 28.,
            if coop { 8. } else { 26. },
            19.,
            Icon::Charge,
        );
        let long = spec.name.chars().count() as f32 * 8.6 > w - 14.;
        ui.label(
            b,
            9.,
            h - 25.,
            spec.name,
            if long { 12. } else { 15. },
            CREAM,
        );
    }
    sheet(ui, root, ed, coop, gear, grid);
}

/// Ficha do projeto: o que faz, quanto custa e o que falta.
fn sheet(ui: &mut Ui, root: Entity, ed: &Editor, coop: bool, gear: Gear, grid: &ConstructGrid) {
    let node = if coop {
        rect(12., 456., 616., 152.)
    } else {
        rect(976., 80., 280., 520.)
    };
    let w = if coop { 616. } else { 280. };
    let s = ui.plate(root, node, NAVY, LINE);
    let stats = grid.summary();
    let now = ed.at(ed.cursor).map_or(0, |b| b.kind.spec().charge);
    let after = stats.charge + ed.piece.spec().charge - now;
    ui.label(
        s,
        16.,
        12.,
        format!("Projeto {}   ·   {}", ed.slot + 1, grid.name()),
        18.,
        GOLD,
    );
    // Barra de Carga com a prévia da peça escolhida.
    let over = stats.charge > ed.limit;
    ui.label(
        s,
        16.,
        42.,
        if after == stats.charge {
            format!("Carga   {} / {}", stats.charge, ed.limit)
        } else {
            format!("Carga   {} → {} / {}", stats.charge, after, ed.limit)
        },
        17.,
        if over || after > ed.limit {
            ERROR
        } else {
            CREAM
        },
    );
    let full = 248.;
    let bar = ui.panel(s, rect(16., 68., full, 12.), 0x2a3850, 1.);
    let part = |n: u32| full * (n as f32 / ed.limit as f32).min(1.);
    if after > stats.charge {
        ui.panel(bar, rect(0., 0., part(after), 12.), GOLD, 0.4);
    }
    ui.panel(
        bar,
        rect(0., 0., part(stats.charge), 12.),
        if over { ERROR } else { MINT },
        1.,
    );
    ui.label(
        s,
        16.,
        88.,
        format!("Sucata   {}        Vida   {:.0}", stats.scrap, stats.hp),
        16.,
        MUTED,
    );
    let fault = ed.fault(ed.slot);
    let mut kinds: Vec<BlockKind> = vec![];
    for (_, b) in grid.blocks() {
        if !kinds.contains(&b.kind) && b.kind != BlockKind::Core {
            kinds.push(b.kind);
        }
    }
    if coop {
        if let Some((_, why)) = &fault {
            ui.block(s, (300., 14., 300.), why.clone(), 16., ERROR);
        } else if let Some(k) = kinds.first() {
            ui.block(s, (300., 14., 300.), k.role(), 16., CREAM);
        }
        ui.block(s, (300., 76., 300.), ed.message.clone(), 16., MINT);
        let keys = ["{M|cima} Modelos", "{U|baixo} Desfazer"];
        ui.hints(s, 16., 114., gear, &keys);
        return;
    }
    let mut y = 122.;
    ui.panel(s, rect(16., y - 6., w - 32., 1.), LINE, 1.);
    if let Some((_, why)) = &fault {
        let box_ = ui.plate(s, rect(12., y, w - 26., 74.), 0x3a1d26, ERROR);
        ui.block(box_, (12., 9., w - 52.), why.clone(), 16., 0xffd2ca);
        y += 84.;
    }
    for kind in kinds.into_iter().take(if fault.is_some() { 3 } else { 4 }) {
        ui.icon(s, 14., y + 4., 34., Icon::block(kind));
        ui.block(s, (56., y, w - 72.), kind.role(), 16., CREAM);
        y += 62.;
    }
    let list = super::models(&ed.pieces, ed.limit);
    if ed.upgraded {
        let b = ui.choice(s, rect(12., 392., w - 26., 52.), Edit::Model, LINE);
        let node = Node {
            position_type: PositionType::Absolute,
            left: px(8),
            width: px(30),
            height: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        };
        rich(ui, b, node, Rich::new("{M|cima}", gear, 16., MUTED));
        ui.label(b, 46., 6., "Modelo pronto", 14., MUTED);
        ui.label(b, 46., 24., list[ed.model % list.len()].0, 17., CREAM);
    }
    let b = ui.choice(s, rect(12., 454., w - 26., 52.), Edit::Undo, LINE);
    ui.icon(b, 10., 12., 26., Icon::Undo);
    ui.label(
        b,
        46.,
        15.,
        format!("Desfazer   ({})", ed.history.len()),
        17.,
        CREAM,
    );
}

fn grimoire(ui: &mut Ui, root: Entity, ed: &Editor, coop: bool, gear: Gear) {
    let x0 = if coop { 640. } else { 0. };
    // Três formas de magia.
    for (i, (name, image, cost)) in FORMS.into_iter().enumerate() {
        let glyph = ed.book.glyphs[i];
        let edge = if ed.form == i { PINK } else { LINE };
        let node = if coop {
            rect(x0 + 12. + i as f32 * 206., 64., 200., 72.)
        } else {
            rect(24., 80. + i as f32 * 176., 280., 166.)
        };
        let b = ui.choice(root, node, Edit::Form(i), edge);
        if coop {
            ui.icon(b, 8., 14., 40., image);
            ui.label(b, 56., 10., name, 17., CREAM);
            ui.label(
                b,
                56.,
                38.,
                glyph.map_or("Sem glifo", Glyph::name),
                15.,
                PINK,
            );
        } else {
            ui.icon(b, 16., 16., 56., image);
            ui.label(b, 90., 20., name, 22., CREAM);
            ui.label(b, 90., 50., cost, 16., MUTED);
            ui.icon(b, 18., 96., 46., Icon::glyph(glyph));
            ui.label(b, 90., 98., "Glifo", 14., MUTED);
            ui.label(b, 90., 116., glyph.map_or("Nenhum", Glyph::name), 18., PINK);
        }
    }
    // Ensaio animado e a frase que explica.
    let (sx, sy, sw, sh) = if coop {
        (x0 + 12., 146., 616., 142.)
    } else {
        (320., 80., 640., 270.)
    };
    let stage = ui.plate(root, rect(sx, sy, sw, sh), 0x142438, LINE);
    let glyph = ed.book.glyphs[ed.form].filter(|_| ed.upgraded);
    rehearsal(
        ui,
        stage,
        ed.form,
        glyph,
        Vec2::new(sw, sh),
        ed.book.favorite.effect(),
    );
    ui.block(
        root,
        (sx + 6., sy + sh + 10., sw - 12.),
        describe(ed.form, glyph),
        19.,
        CREAM,
    );
    // Roda de runas: a segunda escolha mostra a reação que formaria.
    let Favorite(first, second) = ed.book.favorite;
    let effect = ed.book.favorite.effect();
    let (rx, ry, rw, rh, gap) = if coop {
        (x0 + 12., 352., 150., 84., 5.)
    } else {
        (320., 442., 154., 96., 8.)
    };
    ui.label(
        root,
        rx + 4.,
        ry - 26.,
        "Magia favorita, quando nenhuma runa é escolhida",
        16.,
        MUTED,
    );
    for (i, r) in Rune::ALL.into_iter().enumerate() {
        let on = r == first || Some(r) == second;
        let b = ui.choice(
            root,
            rect(rx + i as f32 * (rw + gap), ry, rw, rh),
            Edit::Rune(r),
            if on { PINK } else { LINE },
        );
        ui.icon(b, 10., 12., 44., Icon::rune(r));
        ui.label(b, 62., 14., r.name(), 18., CREAM);
        let result = if second.is_none() && r != first {
            format!("+ {} =", first.name())
        } else if on {
            "Escolhida".into()
        } else {
            "Começar".into()
        };
        ui.label(b, 62., 38., result, 14., MUTED);
        if second.is_none() && r != first {
            ui.label(
                b,
                62.,
                56.,
                resolve_element(first, Some(r)).name(),
                16.,
                PINK,
            );
        }
        if !gear.pad() && !coop {
            ui.label(b, rw - 20., 6., (i + 1).to_string(), 15., MUTED);
        }
    }
    let result = ui.plate(
        root,
        if coop {
            rect(rx, ry + rh + 8., 616., 36.)
        } else {
            rect(rx, ry + rh + 10., 640., 46.)
        },
        0x2b1f36,
        PINK,
    );
    ui.center(
        result,
        if coop { 7. } else { 12. },
        format!("{}   ·   {}", effect.name(), effect.verb()),
        18.,
        CREAM,
    );
    // Glifos, com a origem dos que faltam.
    let mut all = vec![None];
    all.extend(Glyph::ALL.map(Some));
    for (i, g) in all.into_iter().enumerate() {
        let open = ed.upgraded && g.is_none_or(|g| ed.glyphs.contains(&g));
        let node = if coop {
            rect(
                x0 + 12. + (i % 4) as f32 * 155.,
                492. + (i / 4) as f32 * 60.,
                150.,
                54.,
            )
        } else {
            rect(976., 80. + i as f32 * 74., 280., 66.)
        };
        let on = ed.book.glyphs[ed.form] == g && ed.upgraded;
        let b = ui.choice(root, node, Edit::Equip(g), if on { PINK } else { LINE });
        let k = if coop { 34. } else { 46. };
        let e = ui.icon(b, 8., 10., k, Icon::glyph(g));
        if !open {
            ui.cmd.entity(e).insert(ImageNode {
                color: Color::WHITE.with_alpha(0.25),
                ..Icon::glyph(g).image(&ui.assets)
            });
        }
        let name = g.map_or("Sem glifo", Glyph::name);
        let x = k + 20.;
        let ink = if open { CREAM } else { MUTED };
        ui.label(
            b,
            x,
            if coop { 8. } else { 12. },
            name,
            if coop { 15. } else { 18. },
            ink,
        );
        if !open {
            let from = Sector::ALL
                .into_iter()
                .find(|s| Some(s.reward().1) == g)
                .map_or("Baú da sala 3".into(), |s| {
                    format!("Setor de {}", s.rune().name())
                });
            ui.label(b, x, if coop { 28. } else { 37. }, from, 14., MUTED);
        } else if on {
            ui.label(b, x, if coop { 28. } else { 37. }, "Equipado", 14., PINK);
        }
    }
}

fn footer(ui: &mut Ui, root: Entity, ed: &Editor, coop: bool, gears: [Gear; 2]) {
    ui.panel(root, rect(-1280., 624., 3840., 500.), 0x101b2e, 1.);
    let (title, c) = if !ed.message.is_empty() && !coop {
        (ed.message.clone(), MINT)
    } else if ed.room == 3 && !ed.upgraded {
        (
            "Abra o baú da sala para liberar a grade maior.".into(),
            GOLD,
        )
    } else if ed.room == 3 && !(0..3).any(|i| ed.fault(i).is_none() && ed.grids[i].armored()) {
        (
            "Encaixe ferro ao lado de um núcleo com balista ou prisma.".into(),
            GOLD,
        )
    } else if ed.room == 3 && !ed.configured(3) {
        (
            "Agora equipe um glifo em qualquer forma, no Grimório.".into(),
            PINK,
        )
    } else if ed.room == 2 {
        (
            "Prisma e balista já estão prontos. É só concluir.".into(),
            MINT,
        )
    } else {
        (
            "Tudo fica guardado ao sair. Projeto incompleto vira rascunho.".into(),
            MUTED,
        )
    };
    ui.label(root, 24., 636., title, 17., c);
    // Até as placas da direita: em x = 790 sozinho, em 860 a dois.
    let magic = ["{|L} Forma e glifo", "{|LT} + {|A,B,X,Y} Runas"];
    if coop {
        let build = ["{WASD|L} Mover", "{Espaço|ok} Encaixar", "{X} Tirar"];
        ui.hints(root, 24., 674., gears[0], &build);
        ui.hints(root, 440., 674., gears[1], &magic);
    } else {
        // No teclado, cada peça já mostra o número dela.
        let hints: &[&str] = match (gears[0].pad(), ed.side) {
            (true, 0) => &[
                "{|L} Mover",
                "{|LT,RT} Camada",
                "{|LB,RB} Peça",
                "{|ok} Encaixar",
                "{|X} Tirar",
                "{|Y} Girar",
            ],
            (true, _) => &magic,
            (_, 0) => &[
                "{WASD} Mover",
                "{Q,E} Camada",
                "{Espaço} Encaixar",
                "{X} Tirar",
                "{R} Girar",
            ],
            _ => &["{W,S} Forma", "{A,D} Glifo", "{1,2,3,4} Runas"],
        };
        ui.hints(root, 24., 674., gears[0], hints);
    }
    if ed.room == VILLAGE && !coop {
        let b = ui.choice(root, rect(790., 644., 200., 56.), Edit::Test, GOLD);
        middle(ui, b, "{T|voltar} Testar", gears[0], 18.);
    }
    if coop {
        for (i, ready) in ed.ready.into_iter().enumerate() {
            let b = ui.choice(
                root,
                rect(860. + i as f32 * 200., 644., 190., 56.),
                Edit::Ready(i),
                if ready { MINT } else { LINE },
            );
            let text = match (ready, i) {
                (true, _) => "Pronto",
                (_, 0) => "P1 {Enter|start}",
                _ => "P2 {|start}",
            };
            middle(ui, b, text, gears[i], 17.);
        }
    } else {
        let b = ui.choice(root, rect(1006., 644., 250., 56.), Edit::Ready(0), MINT);
        middle(ui, b, "{Enter|start} Concluir", gears[0], 18.);
    }
}

fn model(p: &mut Painter, ed: &Editor, turn: Quat) {
    *p.preview = true;
    let grid = ed.grid();
    let root = p
        .commands
        .spawn((
            Rebuild,
            Maquette,
            DespawnOnExit(PlayState::ConfigMenu),
            Visibility::default(),
            Transform::from_rotation(turn),
        ))
        .id();
    let root = At::from(root);
    for x in 0..grid.size.x {
        for z in 0..grid.size.z {
            let base = ed.place(UVec3::new(x, 0, z));
            let c = if ed.cursor.x == x && ed.cursor.z == z {
                0x429a99
            } else {
                0x4b6274
            };
            p.piece(
                root,
                Shape::Box,
                c,
                base - Vec3::Y * 0.51,
                v(0.89, 0.08, 0.89),
            );
        }
    }
    for (coord, b) in grid.blocks() {
        let block = p.group(root, ed.place(coord), yaw(b.yaw_steps as f32 * FRAC_PI_2));
        models::block(p, block, b.kind);
    }
    // Sombra da peça escolhida na casa livre: mostra o resultado antes de encaixar.
    if ed.at(ed.cursor).is_none() {
        p.piece(
            root,
            Shape::Box,
            GLASS | MINT,
            ed.place(ed.cursor),
            Vec3::splat(0.95),
        );
    }
    outline(p, root, ed.place(ed.cursor), MINT, 0.018);
    if let Some((Some(at), _)) = ed.fault(ed.slot) {
        outline(p, root, ed.place(at), 0xff4030, 0.05);
    }
    p.flush();
    *p.preview = false;
}

fn outline(p: &mut Painter, root: At, center: Vec3, c: u32, thick: f32) {
    for axis in 0..3 {
        for a in [-0.48, 0.48] {
            for b in [-0.48, 0.48] {
                let mut delta = Vec3::ZERO;
                delta[(axis + 1) % 3] = a;
                delta[(axis + 2) % 3] = b;
                let mut size = Vec3::splat(thick);
                size[axis] = 0.96 + thick;
                p.piece(root, Shape::Box, c | GLOW, center + delta, size);
            }
        }
    }
}

/// Peças do ensaio animado do Grimório.
#[derive(Component)]
pub(super) struct Actor {
    index: usize,
    ring: bool,
    form: usize,
    glyph: Option<Glyph>,
    size: Vec2,
}

fn rehearsal(
    ui: &mut Ui,
    stage: Entity,
    form: usize,
    glyph: Option<Glyph>,
    size: Vec2,
    effect: crate::game::magic::Effect,
) {
    let c = crate::game::combat::tint(effect);
    let k = (size.y / 270.).max(0.62);
    let scene = scenery(form, glyph, size);
    for (i, at) in scene.iter().enumerate() {
        let icon = match (form, i) {
            (_, 0) => Icon::Mine,
            (2, 1) => Icon::Ballista,
            (2, 3) if glyph == Some(Glyph::Split) => Icon::Ballista,
            (2, 3) if glyph == Some(Glyph::Ricochet) => Icon::Hammer,
            _ => Icon::Aim,
        };
        let d = if i == 0 { 70. } else { 48. } * k;
        ui.icon(stage, at.x - d * 0.5, at.y - d * 0.5, d, icon);
    }
    for index in 0..9 {
        let ring = index >= 6;
        let mut node = rect(-100., -100., 10., 10.);
        node.border_radius = BorderRadius::MAX;
        node.border = UiRect::all(px(if ring { 4. } else { 0. }));
        ui.cmd.spawn((
            ChildOf(stage),
            node,
            BackgroundColor(if ring { Color::NONE } else { color(c) }),
            BorderColor::all(color(c)),
            Actor {
                index,
                ring,
                form,
                glyph,
                size,
            },
            Pickable::IGNORE,
        ));
    }
}

/// Mine e os três alvos.
fn scenery(form: usize, glyph: Option<Glyph>, s: Vec2) -> [Vec2; 4] {
    if form == 1 {
        return [
            s * Vec2::new(0.42, 0.5),
            s * Vec2::new(0.56, 0.42),
            s * Vec2::new(0.8, 0.3),
            s * Vec2::new(0.32, 0.78),
        ];
    }
    let far = if form == 2 && glyph == Some(Glyph::Enlarge) {
        0.62
    } else {
        0.46
    };
    [
        s * Vec2::new(0.12, 0.5),
        s * Vec2::new(far, 0.5),
        s * Vec2::new(0.84, 0.28),
        s * Vec2::new(0.84, 0.76),
    ]
}

pub(super) fn rehearse(time: Res<Time<Real>>, mut actors: Query<(&Actor, &mut Node)>) {
    let now = time.elapsed_secs();
    for (a, mut node) in &mut actors {
        let (at, d) = pose(a, now).unwrap_or((Vec2::splat(-300.), 4.));
        node.left = px(at.x - d * 0.5);
        node.top = px(at.y - d * 0.5);
        node.width = px(d);
        node.height = px(d);
    }
}

fn pose(a: &Actor, now: f32) -> Option<(Vec2, f32)> {
    use Glyph::*;
    let [me, one, two, three] = scenery(a.form, a.glyph, a.size);
    let swift = a.glyph == Some(Swift);
    let t = now % 2.4;
    let path = |from: Vec2, to: Vec2, start: f32, span: f32| {
        let k = (t - start) / span;
        (0. ..1.).contains(&k).then(|| from.lerp(to, k))
    };
    let k = (a.size.y / 270.).max(0.62);
    let ball = 20. * k;
    let wave = |at: Vec2, r: f32, start: f32| {
        let u = (t - start) / 0.5;
        (0. ..1.)
            .contains(&u)
            .then(|| (at, 2. * r * (1. - (1. - u).powi(3))))
    };
    let i = a.index;
    match (a.form, a.ring) {
        (0, false) => {
            let end = Vec2::new(a.size.x * 0.97, one.y);
            match (a.glyph, i) {
                (Some(Ricochet), 0) => path(me, one, 0.1, 0.6).or(path(one, two, 0.7, 0.6)),
                (Some(Split), 0..3) => path(me, [one, two, three][i], 0.1, 0.9),
                (Some(Echo), 0..2) => path(me, one, 0.1 + 0.45 * i as f32, 0.6),
                (Some(Pierce), 0) => path(me, end, 0.1, 1.3),
                (Some(Swift), 0..4) => path(me, one, 0.05 + 0.5 * i as f32, 0.3),
                (None | Some(Enlarge), 0) => path(me, one, 0.1, 0.75),
                _ => None,
            }
            .map(|p| (p, ball * if a.glyph == Some(Enlarge) { 2.1 } else { 1. }))
        }
        (0, true) => {
            let r = if a.glyph == Some(Enlarge) { 74. } else { 34. } * k;
            match (a.glyph, i - 6) {
                (Some(Ricochet), 0) => wave(one, r, 0.7),
                (Some(Ricochet), 1) => wave(two, r, 1.3),
                (Some(Split), n) => wave([one, two, three][n], r * 0.8, 1.),
                (Some(Echo), n @ 0..2) => {
                    wave(one, r * (1. - 0.25 * n as f32), 0.7 + 0.45 * n as f32)
                }
                (Some(Pierce), 0) => wave(one, r, 0.62),
                (Some(Swift), n) => wave(one, r, 0.35 + 0.5 * n as f32),
                (_, 0) => wave(one, r, 0.85),
                _ => None,
            }
        }
        (1, false) => match (a.glyph, i) {
            (Some(Ricochet), 0) => path(me, two, 0.45, 0.6),
            (Some(Split), 0..4) => {
                let d = Vec2::from_angle(i as f32 * FRAC_PI_2) * a.size.y * 0.9;
                path(me, me + d, 0.4, 0.8)
            }
            _ => None,
        }
        .map(|p| (p, ball)),
        (1, true) => {
            let r = if a.glyph == Some(Enlarge) { 0.46 } else { 0.3 } * a.size.y;
            match (a.glyph, i - 6) {
                (_, 0) => wave(me, r, 0.2),
                (Some(Echo), 1) => wave(me, r * 0.85, 0.95),
                (Some(Swift), n) => wave(me, r, 0.2 + 0.65 * n as f32),
                (Some(Pierce), 1) => wave(one, 30. * k, 0.45),
                _ => None,
            }
        }
        (_, false) => {
            let pace = if swift { 0.22 } else { 0.5 };
            match i {
                0 => path(me, one, 0.05, 0.4),
                1 if a.glyph == Some(Split) || a.glyph == Some(Ricochet) => {
                    path(me, three, 0.05, 0.4)
                }
                2.. => {
                    let to = if a.glyph == Some(Pierce) {
                        one + (two - one) * 1.5
                    } else {
                        two
                    };
                    let start = 0.6 + (i - 2) as f32 * pace;
                    path(one, to, start, 0.4)
                }
                _ => None,
            }
            .map(|p| (p, ball * if i > 1 { 0.6 } else { 1. }))
        }
        (_, true) => {
            let lasting = if a.glyph == Some(Echo) { 2.35 } else { 1.9 };
            let glow = |at: Vec2| {
                (0.45..lasting)
                    .contains(&t)
                    .then(|| (at, (66. + 5. * (t * 9.).sin()) * k))
            };
            match (a.glyph, i - 6) {
                (_, 0) => glow(one),
                (Some(Split | Ricochet), 1) => glow(three),
                _ => None,
            }
        }
    }
}
