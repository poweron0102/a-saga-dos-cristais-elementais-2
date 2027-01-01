//! Oficina e Grimório. Sair sempre guarda o trabalho: projetos prontos entram
//! em uso, os incompletos viram rascunho.
mod view;
use super::*;
use crate::game::{
    campaign::{Progress, VILLAGE},
    constructs::{
        UNIT, Workshop,
        grid::{BlockCell, BlockKind, ConstructGrid, LARGE},
        offset,
    },
    intent::{pad_for, pads},
    magic::{Favorite, Glyph, Grimoire, Rune},
};
use bevy::{
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
    render::render_resource::TextureFormat,
};
use std::f32::consts::FRAC_PI_2;

pub(super) struct ConfigPlugin;
impl Plugin for ConfigPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Edit>()
            .add_systems(OnEnter(PlayState::ConfigMenu), open)
            .add_systems(OnExit(PlayState::ConfigMenu), |mut cmd: Commands| {
                cmd.remove_resource::<Editor>()
            })
            .add_systems(
                Update,
                (
                    point,
                    edit,
                    view::draw,
                    view::hover,
                    view::spin,
                    view::rehearse,
                )
                    .chain()
                    .run_if(in_state(PlayState::ConfigMenu)),
            );
    }
}

#[derive(Message, Clone, Copy)]
enum Edit {
    Slot(usize),
    Piece(BlockKind),
    Move(IVec3),
    Select(UVec3),
    Turn(f32),
    Place,
    Remove,
    Undo,
    Model,
    Form(usize),
    Equip(Option<Glyph>),
    Rune(Rune),
    Tab(usize),
    Test,
    Ready(usize),
}

#[derive(Clone)]
struct Snapshot(Box<([ConstructGrid; 3], Grimoire, usize, usize)>);

#[derive(Resource)]
struct Editor {
    grids: [ConstructGrid; 3],
    book: Grimoire,
    history: Vec<Snapshot>,
    slot: usize,
    cursor: UVec3,
    piece: BlockKind,
    /// Ângulo da maquete em quartos de volta.
    angle: f32,
    form: usize,
    side: usize,
    ready: [bool; 2],
    message: String,
    dirty: bool,
    upgraded: bool,
    limit: u32,
    pieces: Vec<BlockKind>,
    glyphs: Vec<Glyph>,
    /// Próximo modelo pronto a aplicar.
    model: usize,
    room: u8,
    target: Handle<Image>,
}

/// Projetos prontos que cabem no que já foi liberado.
fn models(pieces: &[BlockKind], limit: u32) -> Vec<(&'static str, ConstructGrid)> {
    use BlockKind::*;
    let build = |name, parts: &[(u32, u32, u32, BlockKind)]| {
        let mut g = ConstructGrid::empty(LARGE);
        for &(x, y, z, kind) in parts {
            g.set(UVec3::new(x, y, z), Some(BlockCell { kind, yaw_steps: 0 }));
        }
        (name, g)
    };
    [
        build(
            "Balista blindada",
            &[
                (1, 0, 1, Core),
                (1, 1, 1, MiniBallista),
                (0, 0, 1, IronBlock),
                (2, 0, 1, IronBlock),
            ],
        ),
        build(
            "Prisma",
            &[
                (1, 0, 1, Core),
                (1, 1, 1, CrystalPrism),
                (1, 0, 0, IronBlock),
            ],
        ),
        build(
            "Refúgio",
            &[
                (1, 0, 1, Core),
                (1, 1, 1, HealingVaporizer),
                (0, 0, 1, IronBlock),
                (2, 0, 1, IronBlock),
                (1, 0, 0, IronBlock),
            ],
        ),
        build(
            "Torre dupla",
            &[
                (1, 0, 1, Core),
                (1, 1, 1, MiniBallista),
                (0, 0, 1, IronBlock),
                (2, 0, 1, MiniBallista),
            ],
        ),
        build(
            "Morteiro",
            &[
                (1, 0, 1, Core),
                (1, 1, 1, Mortar),
                (1, 0, 0, IronBlock),
                (0, 0, 1, IronBlock),
            ],
        ),
        build(
            "Redoma",
            &[
                (1, 0, 1, Core),
                (1, 1, 1, FieldShield),
                (1, 0, 0, ArcaneSteel),
                (0, 0, 1, IronBlock),
            ],
        ),
        build(
            "Bastião",
            &[
                (1, 0, 1, Core),
                (1, 1, 1, MiniBallista),
                (0, 0, 1, ArcaneSteel),
                (2, 0, 1, ArcaneSteel),
                (1, 0, 0, ArcaneSteel),
            ],
        ),
        build(
            "Repulsor",
            &[
                (1, 0, 1, Core),
                (1, 1, 1, Coil),
                (0, 0, 1, IronBlock),
                (2, 0, 1, IronBlock),
            ],
        ),
    ]
    .into_iter()
    .filter(|(_, g)| {
        g.blocks().all(|(_, b)| pieces.contains(&b.kind)) && g.summary().charge <= limit
    })
    .collect()
}

impl Editor {
    fn new(gear: &Loadout, run: &Run, slot: usize, progress: &Progress) -> Self {
        let upgraded = run.upgraded;
        let grids = gear.editable(upgraded);
        let slot = if run.room == 2 && !run.configured {
            grids
                .iter()
                .position(|g| g.has(BlockKind::CrystalPrism))
                .unwrap_or(slot)
        } else {
            slot
        };
        Self {
            grids,
            book: gear.book.clone(),
            history: vec![],
            slot,
            cursor: if upgraded { UVec3::X } else { UVec3::Y },
            piece: if upgraded {
                BlockKind::IronBlock
            } else {
                BlockKind::CrystalPrism
            },
            angle: 0.,
            form: 0,
            side: 0,
            ready: [false; 2],
            message: String::new(),
            dirty: true,
            upgraded,
            limit: progress.charge(),
            pieces: if upgraded {
                progress.pieces()
            } else {
                BlockKind::BASE[1..3].to_vec()
            },
            glyphs: if upgraded { progress.glyphs() } else { vec![] },
            model: 0,
            room: run.room,
            target: default(),
        }
    }

    fn grid(&self) -> &ConstructGrid {
        &self.grids[self.slot]
    }
    fn at(&self, pos: UVec3) -> Option<BlockCell> {
        self.grid().cells[self.grid().index(pos)]
    }

    // O WASD acompanha o quarto de volta mais próximo da maquete.
    fn local(&self, mut delta: IVec3) -> IVec3 {
        for _ in 0..(self.angle.round() as i32).rem_euclid(4) {
            delta = IVec3::new(-delta.z, delta.y, delta.x);
        }
        delta
    }

    fn remember(&mut self, side: usize) {
        if self.history.len() == 32 {
            self.history.remove(0);
        }
        self.history.push(Snapshot(Box::new((
            self.grids.clone(),
            self.book.clone(),
            self.slot,
            self.form,
        ))));
        self.ready[side] = false;
    }

    fn set(&mut self, value: Option<BlockCell>) {
        if self.at(self.cursor) == value {
            self.message = if value.is_some() {
                "Esta peça já está aqui."
            } else {
                "A casa já está vazia."
            }
            .into();
            return;
        }
        self.remember(0);
        self.grids[self.slot].set(self.cursor, value);
        self.message = value.map_or("Peça retirada.".into(), |b| {
            format!(
                "{} encaixado no projeto {}.",
                b.kind.spec().name,
                self.slot + 1
            )
        });
    }

    fn apply(&mut self, action: Edit, coop: bool) {
        use Edit::*;
        self.message.clear();
        self.dirty = true;
        match action {
            Slot(i) => {
                self.slot = i;
                self.ready[0] = false;
            }
            Piece(kind) => self.piece = kind,
            Move(delta) if self.upgraded => {
                self.cursor = (self.cursor.as_ivec3() + self.local(delta))
                    .clamp(IVec3::ZERO, IVec3::splat(2))
                    .as_uvec3();
            }
            Move(_) => self.message = "O núcleo fica na base. Troque a peça de cima.".into(),
            Select(pos) => self.cursor = pos,
            Turn(k) => {
                self.angle += k;
                // Girar não muda os painéis, só a maquete.
                self.dirty = k.fract() == 0.;
            }
            Place => self.set(Some(BlockCell {
                kind: self.piece,
                yaw_steps: 0,
            })),
            Remove => self.set(None),
            Model if !self.upgraded => {
                self.message = "Os modelos chegam junto com o baú da terceira sala.".into();
            }
            Model => {
                let list = models(&self.pieces, self.limit);
                let (name, grid) = list[self.model % list.len()].clone();
                self.model += 1;
                if *self.grid() != grid {
                    self.remember(0);
                    self.grids[self.slot] = grid;
                }
                self.message = format!("Modelo {name} no projeto {}.", self.slot + 1);
            }
            Form(i) => self.form = i,
            Equip(_) if !self.upgraded => {
                self.message = "Abra o baú da terceira sala para liberar glifos.".into()
            }
            Equip(glyph) if glyph.is_some_and(|g| !self.glyphs.contains(&g)) => {
                self.message = "Este glifo está com o guardião de um setor.".into();
            }
            Equip(glyph) => {
                if self.book.glyphs[self.form] != glyph {
                    self.remember(1);
                    self.book.glyphs[self.form] = glyph;
                }
            }
            // Tocar numa runa escolhe a primeira. Outra completa a reação.
            Rune(r) => {
                self.remember(1);
                self.book.favorite = match self.book.favorite {
                    Favorite(a, None) if a != r => Favorite(a, Some(r)),
                    _ => Favorite(r, None),
                };
                self.message = format!(
                    "Sem escolher runas, Mine lança {}.",
                    self.book.favorite.effect().name()
                );
            }
            Tab(side) => self.side = side,
            Undo => {
                if let Some(Snapshot(old)) = self.history.pop() {
                    (self.grids, self.book, self.slot, self.form) = *old;
                    self.ready = [false; 2];
                    self.message = "Última alteração desfeita.".into();
                } else {
                    self.message = "Nada para desfazer.".into();
                }
            }
            Ready(side) => {
                if coop {
                    self.ready[side] = true;
                } else {
                    self.ready = [true; 2];
                }
            }
            Test => self.ready = [true; 2],
        }
    }

    fn fault(&self, slot: usize) -> Option<(Option<UVec3>, String)> {
        self.grids[slot].fault(self.upgraded, self.limit)
    }

    fn configured(&self, room: u8) -> bool {
        room != 3
            || (self.upgraded
                && (0..3).any(|i| self.fault(i).is_none() && self.grids[i].armored())
                && self.book.glyphs.iter().any(Option::is_some))
    }

    /// Centro de uma casa no espaço da maquete.
    fn place(&self, coord: UVec3) -> Vec3 {
        let size = self.grid().size;
        offset(coord, size, 0)
            - Vec3::Y * (size.y as f32 * 0.465 - if self.upgraded { 0.52 } else { 0.16 })
    }

    /// Casa apontada: o bloco atingido e onde a próxima peça entraria.
    fn pick(&self, ray: Ray3d) -> Option<(Option<UVec3>, UVec3)> {
        let size = self.grid().size;
        let cells = (0..size.element_product())
            .map(|i| UVec3::new(i % size.x, i / size.x / size.z, (i / size.x) % size.z));
        let hit = |c: UVec3| -> Option<(f32, IVec3)> {
            let (lo, hi) = (
                self.place(c) - Vec3::splat(UNIT * 0.5),
                self.place(c) + Vec3::splat(UNIT * 0.5),
            );
            let inv = ray.direction.recip();
            let (a, b) = ((lo - ray.origin) * inv, (hi - ray.origin) * inv);
            let (near, far) = (a.min(b), a.max(b));
            let t = near.max_element();
            if t > far.min_element() || t < 0. {
                return None;
            }
            let axis = near.max_position();
            let mut n = IVec3::ZERO;
            n[axis] = -ray.direction[axis].signum() as i32;
            Some((t, n))
        };
        let nearest = |solid: bool| {
            cells
                .clone()
                .filter(|c| self.at(*c).is_some() == solid)
                .filter(|c| solid || c.y == 0 || self.touches(*c))
                .filter_map(|c| hit(c).map(|(t, n)| (t, c, n)))
                .min_by(|a, b| a.0.total_cmp(&b.0))
        };
        if let Some((_, block, n)) = nearest(true) {
            let next = block.as_ivec3() + n;
            let free = next.cmpge(IVec3::ZERO).all()
                && next.as_uvec3().cmplt(size).all()
                && self.at(next.as_uvec3()).is_none();
            return Some((Some(block), if free { next.as_uvec3() } else { block }));
        }
        nearest(false).map(|(_, c, _)| (None, c))
    }

    fn touches(&self, c: UVec3) -> bool {
        self.grid()
            .blocks()
            .any(|(p, _)| (p.as_ivec3() - c.as_ivec3()).abs().element_sum() == 1)
    }
}

/// Posição e tamanho da maquete na tela.
fn stand(coop: bool) -> Vec4 {
    if coop {
        Vec4::new(12., 118., 372., 330.)
    } else {
        Vec4::new(320., 80., 640., 520.)
    }
}

const EYE: Vec3 = Vec3::new(3.6, 5.2, 7.4);

fn open(
    mut cmd: Commands,
    run: Res<Run>,
    gear: Res<Loadout>,
    shop: Res<Workshop>,
    progress: Res<Progress>,
    mode: Res<ControlMode>,
    mut images: ResMut<Assets<Image>>,
) {
    let size = stand(*mode == ControlMode::LocalCoop) * 1.5;
    let target = images.add(Image::new_target_texture(
        size.z as u32,
        size.w as u32,
        TextureFormat::Bgra8UnormSrgb,
        None,
    ));
    let mut editor = Editor::new(&gear, &run, shop.slot, &progress);
    editor.target = target.clone();
    cmd.insert_resource(editor);
    cmd.spawn((
        DespawnOnExit(PlayState::ConfigMenu),
        view::Lens(2.),
        Camera3d::default(),
        bevy::light::cluster::ClusterConfig::Single,
        Camera {
            order: -1,
            clear_color: color(0x142438).into(),
            ..default()
        },
        Msaa::Off,
        bevy::core_pipeline::tonemapping::Tonemapping::TonyMcMapface,
        RenderTarget::Image(target.into()),
        Transform::from_translation(EYE).looking_at(Vec3::ZERO, Vec3::Y),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: if run.upgraded { 4.35 } else { 2.9 },
            },
            ..OrthographicProjection::default_3d()
        }),
        RenderLayers::layer(1),
    ));
}

/// Mouse sobre a maquete: aponta, encaixa, retira, gira e troca de camada.
#[allow(clippy::too_many_arguments)]
fn point(
    window: Single<&Window>,
    scale: Res<UiScale>,
    clicks: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    wheel: Res<AccumulatedMouseScroll>,
    mode: Res<ControlMode>,
    ed: Res<Editor>,
    lens: Single<(&Camera, &GlobalTransform), With<view::Lens>>,
    mut out: MessageWriter<Edit>,
    mut drag: Local<bool>,
) {
    let coop = *mode == ControlMode::LocalCoop;
    if clicks.just_released(MouseButton::Left) {
        *drag = false;
    }
    if *drag && motion.delta.x != 0. {
        // A fração evita que o arrasto conte como um quarto de volta exato.
        out.write(Edit::Turn(motion.delta.x * 0.0061 + 1e-6));
        return;
    }
    let Some(mouse) = window.cursor_position().filter(|_| coop || ed.side == 0) else {
        return;
    };
    let ui = mouse / scale.0;
    let margin =
        (Vec2::new(window.width(), window.height()) / scale.0 - Vec2::new(1280., 720.)) * 0.5;
    let box_ = stand(coop);
    let local = ui - margin - box_.xy();
    if local.cmplt(Vec2::ZERO).any() || local.cmpgt(box_.zw()).any() {
        return;
    }
    if wheel.delta.y != 0. {
        out.write(Edit::Move(IVec3::Y * wheel.delta.y.signum() as i32));
    }
    let moved = motion.delta != Vec2::ZERO;
    let (left, right) = (
        clicks.just_pressed(MouseButton::Left),
        clicks.just_pressed(MouseButton::Right),
    );
    if !(moved || left || right) {
        return;
    }
    let (camera, eye) = *lens;
    let Ok(ray) = camera.viewport_to_world(eye, local * 1.5) else {
        return;
    };
    let turn = Quat::from_rotation_y(-ed.angle * FRAC_PI_2);
    let ray = Ray3d::new(
        turn * ray.origin,
        Dir3::new(turn * *ray.direction).unwrap_or(Dir3::NEG_Y),
    );
    let Some((block, next)) = ed.pick(ray) else {
        *drag |= left;
        return;
    };
    let goal = if right { block.unwrap_or(next) } else { next };
    let goal = if ed.upgraded { goal } else { UVec3::Y };
    if ed.cursor != goal {
        out.write(Edit::Select(goal));
    }
    if left {
        out.write(Edit::Place);
    } else if right && ed.upgraded {
        out.write(Edit::Remove);
    }
}

/// Alavanca do controle como toque repetido.
#[derive(Default)]
struct Stick(Vec2, f32);

impl Stick {
    fn tap(&mut self, now: Vec2, dt: f32) -> IVec2 {
        let dir = if now.length() < 0.55 {
            Vec2::ZERO
        } else if now.x.abs() > now.y.abs() {
            Vec2::X * now.x.signum()
        } else {
            Vec2::Y * now.y.signum()
        };
        self.1 -= dt;
        if dir == Vec2::ZERO || (dir == self.0 && self.1 > 0.) {
            if dir == Vec2::ZERO {
                self.0 = dir;
            }
            return IVec2::ZERO;
        }
        self.1 = if dir == self.0 { 0.13 } else { 0.32 };
        self.0 = dir;
        dir.as_ivec2()
    }
}

#[allow(clippy::too_many_arguments)]
fn edit(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time<Real>>,
    devices: Query<Entity, With<Gamepad>>,
    pads_query: Query<&Gamepad>,
    mode: Res<ControlMode>,
    mut ed: ResMut<Editor>,
    mut gear: ResMut<Loadout>,
    mut shop: ResMut<Workshop>,
    mut run: ResMut<Run>,
    mut next: ResMut<NextState<PlayState>>,
    mut clicks: MessageReader<Edit>,
    mut sticks: Local<[Stick; 2]>,
    mut heroes: Query<&mut Transform, With<crate::game::heroes::Hero>>,
    hands: Res<Hands>,
) {
    let runes = crate::game::magic::Rune::ALL;
    use Edit::*;
    use GamepadButton as B;
    use KeyCode as K;
    let list = pads(&devices);
    let coop = *mode == ControlMode::LocalCoop;
    let device = |id| pad_for(*mode, id, &list).and_then(|e| pads_query.get(e).ok());
    let pad = |id, button| device(id).is_some_and(|p: &Gamepad| p.just_pressed(button));
    let mut input: Vec<_> = clicks.read().copied().collect();
    let digit = [
        K::Digit1,
        K::Digit2,
        K::Digit3,
        K::Digit4,
        K::Digit5,
        K::Digit6,
        K::Digit7,
        K::Digit8,
        K::Digit9,
    ]
    .iter()
    .position(|k| keys.just_pressed(*k));
    if !coop && (keys.just_pressed(K::KeyG) || pad(HeroId::Rudeus, B::Select)) {
        input.push(Tab(1 - ed.side));
    }
    let key = |k| keys.just_pressed(k);
    // Oficina: teclado e controle de Rudeus.
    if coop || ed.side == 0 {
        let p = |b| pad(HeroId::Rudeus, b);
        let own = |b: fn(Gear) -> B| {
            device(HeroId::Rudeus).is_some_and(|p| p.just_pressed(b(hands.brand(p))))
        };
        let stick = device(HeroId::Rudeus).map_or(Vec2::ZERO, |p| p.left_stick());
        let tap = sticks[0].tap(stick, time.delta_secs());
        let delta = IVec3::new(
            i32::from(key(K::KeyD)) - i32::from(key(K::KeyA)) + tap.x,
            i32::from(key(K::KeyE) || p(B::RightTrigger2))
                - i32::from(key(K::KeyQ) || p(B::LeftTrigger2)),
            i32::from(key(K::KeyS)) - i32::from(key(K::KeyW)) - tap.y,
        );
        if delta != IVec3::ZERO {
            input.push(Move(delta));
        }
        if let Some(kind) = digit.and_then(|i| ed.pieces.get(i)) {
            input.push(Piece(*kind));
        }
        let n = ed.pieces.len();
        let i = ed.pieces.iter().position(|&k| k == ed.piece).unwrap_or(0);
        for (on, k) in [(p(B::RightTrigger), 1), (p(B::LeftTrigger), n - 1)] {
            if on {
                input.push(Piece(ed.pieces[(i + k) % n]));
            }
        }
        for (on, action) in [
            (key(K::KeyP) || p(B::DPadRight), Slot((ed.slot + 1) % 3)),
            (p(B::DPadLeft), Slot((ed.slot + 2) % 3)),
            (key(K::KeyR) || p(B::North), Turn(1.)),
            (key(K::Space) || own(Gear::ok), Place),
            (
                key(K::Delete) || key(K::Backspace) || key(K::KeyX) || p(B::West),
                Remove,
            ),
            (key(K::KeyM) || p(B::DPadUp), Model),
            (p(B::DPadDown), Undo),
        ] {
            if on {
                input.push(action);
            }
        }
    }
    if coop || ed.side == 1 {
        let p = |b| pad(HeroId::Mine, b);
        let k = |c| !coop && key(c);
        let stick = device(HeroId::Mine).map_or(Vec2::ZERO, |p| p.left_stick());
        let tap = sticks[1].tap(stick, time.delta_secs());
        let mut all = vec![None];
        all.extend(ed.glyphs.iter().copied().map(Some));
        let at = all
            .iter()
            .position(|g| *g == ed.book.glyphs[ed.form])
            .unwrap_or(0);
        if k(K::KeyW) || p(B::DPadUp) || tap.y > 0 {
            input.push(Form((ed.form + 2) % 3));
        }
        if k(K::KeyS) || p(B::DPadDown) || tap.y < 0 {
            input.push(Form((ed.form + 1) % 3));
        }
        if k(K::KeyD) || p(B::DPadRight) || tap.x > 0 {
            input.push(Equip(all[(at + 1) % all.len()]));
        }
        if k(K::KeyA) || p(B::DPadLeft) || tap.x < 0 {
            input.push(Equip(all[(at + all.len() - 1) % all.len()]));
        }
        if let Some(r) = digit.filter(|_| !coop).and_then(|i| runes.get(i)) {
            input.push(Rune(*r));
        }
        // No controle as runas usam os mesmos botões do combate, com LT.
        if device(HeroId::Mine).is_some_and(|d| d.pressed(B::LeftTrigger2)) {
            for (b, r) in [B::South, B::East, B::West, B::North]
                .into_iter()
                .zip(runes)
            {
                if p(b) {
                    input.push(Rune(r));
                }
            }
        } else if coop && p(B::Start) {
            input.push(Ready(1));
        }
    }
    let modifier = device(HeroId::Mine).is_some_and(|d| d.pressed(B::LeftTrigger2));
    if key(K::KeyU) || (keys.pressed(K::ControlLeft) && key(K::KeyZ)) {
        input.push(Undo);
    }
    if keys.any_just_pressed([K::Enter, K::Tab, K::Escape]) || pad(HeroId::Rudeus, B::Start) {
        input.push(Ready(0));
    }
    // Como nos outros menus, confirmar e voltar ficam onde a marca manda.
    let back = |p: &Gamepad| p.just_pressed(hands.brand(p).back());
    if !modifier && pads_query.iter().any(back) {
        input.push(Test);
    }
    let test = key(K::KeyT) || input.iter().any(|i| matches!(i, Test)) && run.room == VILLAGE;
    if key(K::KeyT) {
        input.push(Test);
    }
    if input.is_empty() {
        return;
    }
    for action in input {
        ed.apply(action, coop);
    }
    if ed.ready != [true; 2] {
        return;
    }
    let pending = gear.commit(ed.upgraded, &ed.grids, ed.limit);
    gear.book = ed.book.clone();
    shop.slot = ed.slot;
    shop.preview = true;
    run.configured = ed.configured(run.room);
    if !gear.save() {
        run.notify("Sem acesso ao arquivo. Projetos mantidos nesta sessão.");
    } else if pending > 0 {
        run.notify("Guardado. Um projeto incompleto ficou como rascunho.");
    } else if test && run.room == VILLAGE {
        for (i, mut t) in heroes.iter_mut().enumerate() {
            t.translation = Vec3::new(11. + i as f32 * 1.6, 0., 9.4);
        }
        run.notify("Pátio de treino   •   os bonecos aguentam tudo");
    } else {
        run.notify(format!("Guardado   •   Projeto {} em uso", shop.slot + 1));
    }
    next.set(PlayState::Exploring);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn editor(room: u8) -> Editor {
        Editor::new(
            &Loadout::default(),
            &Run {
                upgraded: room >= 3,
                room,
                ..default()
            },
            0,
            &Progress::default(),
        )
    }

    #[test]
    fn editor_tracks_puzzle_and_undo_without_touching_saved_projects() {
        let gear = Loadout::default();
        let mut ed = editor(3);
        ed.apply(Edit::Place, false);
        assert!(ed.grid().armored());
        assert!(!ed.configured(3));
        ed.apply(Edit::Equip(Some(Glyph::Enlarge)), false);
        assert!(ed.configured(3));
        assert!(ed.fault(0).is_none());
        ed.apply(Edit::Equip(Some(Glyph::Swift)), false);
        assert_eq!(ed.book.glyphs[0], Some(Glyph::Enlarge));
        ed.apply(Edit::Undo, false);
        ed.apply(Edit::Undo, false);
        assert_eq!((&ed.grids, &ed.book), (&gear.advanced, &gear.book));
        for _ in 0..4 {
            let first = ed.cursor;
            ed.apply(Edit::Turn(1.), false);
            ed.apply(Edit::Move(IVec3::Y), false);
            assert_eq!(ed.cursor, first + UVec3::Y);
            ed.apply(Edit::Move(IVec3::NEG_Y), false);
        }
    }

    #[test]
    fn mouse_ray_places_on_the_face_and_every_model_is_valid() {
        let mut ed = editor(6);
        // De cima para baixo sobre o núcleo com balista: a peça iria no topo.
        let ray = |x: f32, z: f32| Ray3d::new(Vec3::new(x, 9., z), Dir3::NEG_Y);
        assert_eq!(
            ed.pick(ray(0., 0.)),
            Some((Some(UVec3::ONE), UVec3::new(1, 2, 1)))
        );
        assert_eq!(ed.pick(ray(-0.9, 0.)), Some((None, UVec3::new(0, 1, 1))));
        assert_eq!(ed.pick(ray(9., 0.)), None);
        let all: Vec<_> = BlockKind::BASE
            .into_iter()
            .chain([
                BlockKind::Mortar,
                BlockKind::FieldShield,
                BlockKind::ArcaneSteel,
                BlockKind::Coil,
            ])
            .collect();
        let list = models(&all, 16);
        assert_eq!(list.len(), 8);
        for (name, g) in list {
            assert!(g.fault(true, 16).is_none(), "{name}");
        }
        ed.apply(Edit::Model, false);
        ed.apply(Edit::Model, false);
        assert!(ed.grid().has(BlockKind::CrystalPrism));
        ed.apply(Edit::Undo, false);
        assert!(ed.grid().has(BlockKind::MiniBallista));
    }

    #[test]
    fn favorite_rune_combines_and_starter_shows_the_prism_first() {
        let mut ed = editor(2);
        assert_eq!(ed.slot, 1);
        ed.apply(Edit::Remove, true);
        assert_eq!(ed.fault(1).unwrap().0, Some(UVec3::ZERO));
        ed.apply(Edit::Undo, true);
        // Fogo já era a favorita: Água completa Vapor, de novo recomeça nela.
        ed.apply(Edit::Rune(Rune::Water), true);
        assert_eq!(ed.book.favorite, Favorite(Rune::Fire, Some(Rune::Water)));
        ed.apply(Edit::Rune(Rune::Water), true);
        assert_eq!(ed.book.favorite, Favorite(Rune::Water, None));
        ed.apply(Edit::Rune(Rune::Air), true);
        assert_eq!(ed.book.favorite, Favorite(Rune::Water, Some(Rune::Air)));
        ed.apply(Edit::Ready(1), true);
        assert_eq!(ed.ready, [false, true]);
    }
}
