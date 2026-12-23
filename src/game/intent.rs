use super::{
    PlayState, Tick,
    camera::{MainCamera, relative},
    campaign::{
        script::Cue,
        terrain::{Phase, Relic, Rock, Totem},
    },
    constructs::{ConstructBlock, Workshop, grid::BlockKind},
    enemies::Enemy,
    heroes::{Hero, HeroId, survival::Vitality},
    settings::Settings,
    simulating,
    tutorial::{Run, Salvage},
};
use bevy::prelude::*;
use leafwing_input_manager::{plugin::InputManagerSystem, prelude::*};

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlMode {
    Solo(HeroId),
    LocalCoop,
}

/// Último herói que a pessoa escolheu no solo. Trocar porque ele caiu não conta.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chosen(pub HeroId);

impl Default for Chosen {
    fn default() -> Self {
        Self(HeroId::Rudeus)
    }
}

impl Default for ControlMode {
    fn default() -> Self {
        Self::Solo(HeroId::Rudeus)
    }
}

impl ControlMode {
    pub fn human(self, id: HeroId) -> bool {
        !matches!(self,Self::Solo(active) if active!=id)
    }
    pub fn reset(&mut self) {
        if let Self::Solo(active) = self {
            *active = HeroId::Rudeus;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TacticalPing {
    Combo,
    Protect,
    Infuse,
    Follow,
}

#[derive(Component, Default, Debug, Clone)]
pub struct PlayerIntent {
    pub movement: Vec2,
    pub aim: Vec2,
    pub distance: f32,
    pub primary: bool,
    pub secondary: bool,
    pub special: bool,
    pub dash: bool,
    pub heal_self: bool,
    pub heal_ally: bool,
    pub interact: bool,
    pub selection: Option<usize>,
    pub rotate: bool,
    pub dismantle: bool,
    pub ping: Option<TacticalPing>,
}

impl PlayerIntent {
    /// Consome bordas uma vez, mesmo quando há vários ticks no mesmo frame.
    pub fn consume(&mut self) {
        self.dash = false;
        self.heal_self = false;
        self.heal_ally = false;
        self.special = false;
        self.selection = None;
        self.rotate = false;
        self.dismantle = false;
        self.ping = None;
    }
}

#[derive(Actionlike, PartialEq, Eq, Clone, Copy, Hash, Debug, Reflect)]
enum Action {
    #[actionlike(DualAxis)]
    Move,
    #[actionlike(DualAxis)]
    Aim,
    Primary,
    Secondary,
    Special,
    Dash,
    Heal,
    Interact,
    Rotate,
    Dismantle,
    One,
    Two,
    Three,
    Four,
    Combo,
    Protect,
    Infuse,
    Follow,
}

#[derive(Component, Default)]
pub struct Binding {
    source: Option<(bool, Option<Entity>)>,
    healing: f32,
    pointer: bool,
    special_target: Option<Vec2>,
    buttons: [BufferedButton; 4],
    mouse: Option<Vec2>,
}

// O teclado pode enviar um toque inteiro entre dois passos de física. Guardamos
// a borda até o primeiro passo disponível ou por 150 ms no fim da recarga.
#[derive(Default, Clone, Copy)]
struct BufferedButton {
    pending: f32,
    held: bool,
}

impl BufferedButton {
    fn sample(&mut self, pressed: bool, held: bool) {
        if pressed {
            self.pending = 0.15;
        }
        self.held = held;
    }

    fn take(&mut self, cooldown: f32, dt: f32) -> bool {
        let pressed = self.pending > 0. && cooldown <= dt;
        if pressed {
            self.pending = 0.;
        } else {
            super::decay(&mut self.pending, dt);
        }
        pressed || self.held
    }
}

pub fn pads(pads: &Query<Entity, With<Gamepad>>) -> Vec<Entity> {
    let mut list: Vec<_> = pads.iter().collect();
    list.sort_by_key(|e| e.index());
    list
}

pub fn pad_for(mode: ControlMode, id: HeroId, devices: &[Entity]) -> Option<Entity> {
    match mode {
        ControlMode::Solo(_) => devices.first(),
        ControlMode::LocalCoop if devices.len() >= 2 => devices.get(id as usize),
        ControlMode::LocalCoop if id == HeroId::Mine => devices.first(),
        _ => None,
    }
    .copied()
}

fn bindings(id: HeroId, keyboard: bool, pad: Option<Entity>) -> InputMap<Action> {
    use Action::*;
    use GamepadButton as B;
    use KeyCode as K;
    let mut map = InputMap::default();
    if keyboard {
        map.insert_dual_axis(Move, VirtualDPad::wasd())
            .insert_dual_axis(Aim, VirtualDPad::arrow_keys());
        map.insert(Primary, MouseButton::Left)
            .insert(Secondary, MouseButton::Right);
        map.insert_multiple([
            (Primary, K::KeyJ),
            (Secondary, K::KeyK),
            (Special, K::KeyE),
            (Dash, K::ShiftLeft),
            (Dash, K::Space),
            (Heal, K::KeyQ),
            (Interact, K::KeyC),
            (Rotate, K::KeyR),
            (Dismantle, K::KeyH),
            (One, K::Digit1),
            (Two, K::Digit2),
            (Three, K::Digit3),
            (Four, K::Digit4),
            (Combo, K::KeyZ),
            (Protect, K::KeyX),
            (Infuse, K::KeyV),
            (Follow, K::KeyB),
        ]);
    }
    if let Some(device) = pad {
        map.set_gamepad(device);
        map.insert_dual_axis(Move, GamepadStick::LEFT)
            .insert_dual_axis(Aim, GamepadStick::RIGHT);
        map.insert_multiple([
            (Primary, B::RightTrigger2),
            (Secondary, B::LeftTrigger2),
            (Special, B::RightTrigger),
            (Interact, B::RightThumb),
        ]);
        if id == HeroId::Rudeus {
            map.insert_multiple([
                (One, B::DPadLeft),
                (Two, B::DPadUp),
                (Three, B::DPadRight),
                (Rotate, B::DPadDown),
                (Dismantle, B::East),
                (Primary, B::West),
                (Dash, B::South),
                (Heal, B::LeftTrigger),
            ]);
        } else {
            map.insert_multiple([
                (One, B::South),
                (Two, B::East),
                (Three, B::West),
                (Four, B::North),
                (Dash, B::LeftTrigger),
                (Heal, B::DPadUp),
            ]);
        }
    }
    map
}

pub struct ControlsPlugin;
impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(InputManagerPlugin::<Action>::default())
            .add_systems(OnEnter(PlayState::ConfigMenu), clear_input)
            .add_systems(OnEnter(PlayState::Paused), clear_input)
            .add_systems(OnEnter(PlayState::Scene), clear_input)
            .add_systems(OnEnter(PlayState::Panel), clear_input)
            .add_systems(Update, scene_input.run_if(in_state(PlayState::Scene)))
            .add_systems(Update, menus.run_if(simulating))
            .add_systems(
                PreUpdate,
                (switch, assign)
                    .chain()
                    .after(bevy::input::InputSystems)
                    .before(InputManagerSystem::Update)
                    .run_if(simulating),
            )
            .add_systems(
                PreUpdate,
                translate
                    .after(InputManagerSystem::Update)
                    .run_if(simulating),
            )
            .add_systems(
                FixedUpdate,
                trigger.before(Tick::Intents).run_if(simulating),
            );
    }
}

fn clear_input(mut heroes: Query<(&mut PlayerIntent, &mut Binding)>) {
    for (mut input, mut binding) in &mut heroes {
        *input = default();
        binding.healing = 0.;
        binding.buttons = default();
        binding.mouse = None;
        binding.pointer = false;
        binding.special_target = None;
    }
}

/// Avança ou pula a cena. Pular exige um botão próprio, para não sair sem querer.
fn scene_input(
    keys: Res<ButtonInput<KeyCode>>,
    clicks: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    mut cue: ResMut<Cue>,
) {
    use GamepadButton as B;
    use KeyCode as K;
    let pad = |buttons: [B; 2]| pads.iter().any(|p| p.any_just_pressed(buttons));
    cue.next |= keys.any_just_pressed([K::Space, K::Enter, K::KeyE, K::KeyJ])
        || clicks.just_pressed(MouseButton::Left)
        || pad([B::South, B::RightTrigger]);
    cue.skip |= keys.just_pressed(K::Escape) || pad([B::Start, B::Start]);
}

fn menus(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut run: ResMut<Run>,
    mut state: ResMut<NextState<PlayState>>,
) {
    let pressed = |button| pads.iter().any(|p| p.just_pressed(button));
    if !matches!(*state, NextState::Unchanged) {
        return;
    }
    if keys.any_just_pressed([KeyCode::Escape, KeyCode::F1]) || pressed(GamepadButton::Start) {
        state.set(PlayState::Paused);
    } else if keys.just_pressed(KeyCode::Tab) || pressed(GamepadButton::Select) {
        if run.can_configure() {
            state.set(PlayState::ConfigMenu);
        } else if run.engaged {
            run.notify("Oficina bloqueada durante o combate");
        } else {
            run.notify("A Oficina será liberada na segunda sala do prólogo");
        }
    }
}

fn switch(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    mut mode: ResMut<ControlMode>,
    mut chosen: ResMut<Chosen>,
    mut heroes: Query<(&Hero, &Vitality, &mut PlayerIntent)>,
) {
    if let ControlMode::Solo(active) = &mut *mode {
        let fallen = heroes
            .iter()
            .any(|(h, v, _)| h.id == *active && v.downed.is_some());
        if fallen
            || keys.just_pressed(KeyCode::KeyF)
            || pads
                .iter()
                .any(|p| p.just_pressed(GamepadButton::LeftThumb))
        {
            let other = active.partner();
            if heroes
                .iter()
                .any(|(h, v, _)| h.id == other && v.downed.is_none())
            {
                *active = other;
                if !fallen {
                    chosen.0 = other;
                }
                for (_, _, mut input) in &mut heroes {
                    *input = default();
                }
            }
        }
    }
}

fn assign(
    mut commands: Commands,
    mode: Res<ControlMode>,
    devices: Query<Entity, With<Gamepad>>,
    mut heroes: Query<(Entity, &Hero, &mut Binding)>,
) {
    let devices = pads(&devices);
    for (entity, h, mut binding) in &mut heroes {
        let human = mode.human(h.id);
        let pad = pad_for(*mode, h.id, &devices).filter(|_| human);
        let keyboard = human
            && (matches!(*mode, ControlMode::Solo(_))
                || (h.id == HeroId::Rudeus && devices.len() < 2));
        if binding.source != Some((keyboard, pad)) {
            *binding = Binding {
                source: Some((keyboard, pad)),
                ..default()
            };
            commands.entity(entity).insert((
                bindings(h.id, keyboard, pad),
                ActionState::<Action>::default(),
            ));
        }
    }
}

type Controlled<'a> = (
    &'a Hero,
    &'a Transform,
    &'a ActionState<Action>,
    &'a mut Binding,
    &'a mut PlayerIntent,
);

fn trigger(
    mode: Res<ControlMode>,
    time: Res<Time<Fixed>>,
    mut heroes: Query<(&Hero, &Transform, &mut Binding, &mut PlayerIntent)>,
) {
    let dt = time.delta_secs();
    for (h, t, mut binding, mut input) in &mut heroes {
        if !mode.human(h.id) {
            continue;
        }
        let cast = if h.id == HeroId::Mine { h.attack } else { 0. };
        let [primary, secondary, special, dash] = &mut binding.buttons;
        input.primary = primary.take(h.attack, dt);
        input.secondary = secondary.take(cast, dt);
        input.special = special.take(cast, dt);
        input.dash = dash.take(h.dash_cd, dt);
        // A mira pode voltar ao inimigo enquanto Mine termina a magia anterior.
        // Infusão deve acertar a estrutura que estava selecionada ao apertar E.
        if input.special
            && let Some(target) = binding.special_target.take()
        {
            let delta = target - t.translation.xz();
            input.aim = delta.try_normalize().unwrap_or(h.facing);
            input.distance = delta.length();
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
struct Targets<'w, 's> {
    enemies: Query<'w, 's, (&'static Transform, &'static Enemy)>,
    crates: Query<'w, 's, &'static Transform, With<Salvage>>,
    blocks: Query<'w, 's, &'static ConstructBlock>,
    shop: Res<'w, Workshop>,
    totems: Query<'w, 's, (&'static Transform, &'static Totem, &'static Phase)>,
    rocks: Query<'w, 's, &'static Transform, With<Rock>>,
    relics: Query<'w, 's, &'static Transform, With<Relic>>,
}

impl Targets<'_, '_> {
    fn assist(
        &self,
        run: &Run,
        h: &Hero,
        origin: Vec2,
        actions: &ActionState<Action>,
    ) -> Option<Vec2> {
        use Action::*;
        let mine = h.id == HeroId::Mine;
        let placing = !mine
            && (actions.just_pressed(&Special)
                || self.shop.preview
                || [One, Two, Three].iter().any(|a| actions.just_pressed(a)));
        let dismantling = !mine && actions.just_pressed(&Dismantle);
        let casting = mine && actions.just_pressed(&Special);
        let prism = mine && run.locks.contains(&false);
        let warded = mine && self.enemies.iter().any(|(_, e)| e.ward.is_some());
        let closest = |a: &Vec2, b: &Vec2| a.length_squared().total_cmp(&b.length_squared());
        // Com o escudo de Aurélia erguido, o prisma antigo é o melhor alvo.
        if warded && !casting && !self.relics.is_empty() {
            return self
                .relics
                .iter()
                .map(|t| t.translation.xz() - origin)
                .min_by(closest);
        }
        if dismantling || casting || prism {
            let turret = casting
                && run.room == 2
                && run.locks == [true; 2]
                && !run.infused
                && self
                    .blocks
                    .iter()
                    .any(|b| b.kind == BlockKind::MiniBallista && b.pos.distance(origin) < 7.5);
            let target = self
                .blocks
                .iter()
                .filter(|b| !turret || b.kind == BlockKind::MiniBallista)
                .filter(|b| !prism || casting || b.kind == BlockKind::CrystalPrism)
                .map(|b| b.pos - origin)
                .filter(|d| {
                    d.length()
                        < if casting {
                            7.5
                        } else if dismantling {
                            7.
                        } else {
                            13.
                        }
                })
                .min_by(closest);
            if target.is_some() || casting || dismantling {
                return target;
            }
        }
        if placing && !actions.pressed(&Primary) && !actions.pressed(&Secondary) {
            if !run.engaged
                && ((run.room == 2 && !run.locks[0]) || (run.room == 3 && !run.plate))
                && (1.3..6.).contains(&origin.length())
            {
                return Some(-origin);
            }
            return None;
        }
        let target = self
            .enemies
            .iter()
            .filter(|(_, e)| mine || !e.airborne)
            .map(|(t, _)| t.translation.xz() - origin)
            .filter(|d| d.length() < if mine { 13. } else { 3.5 })
            .min_by(closest);
        if target.is_none() && mine {
            self.totems
                .iter()
                .filter(|(_, t, phase)| !t.lit && phase.0 == run.step)
                .map(|(t, ..)| t.translation.xz() - origin)
                .filter(|d| d.length() < 13.)
                .min_by(closest)
        } else if target.is_none() && !mine && actions.pressed(&Primary) {
            self.crates
                .iter()
                .chain(&self.rocks)
                .map(|t| t.translation.xz() - origin)
                .filter(|d| d.length() < 2.8)
                .min_by(closest)
        } else {
            target
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn translate(
    time: Res<Time>,
    mode: Res<ControlMode>,
    camera: Single<(&Camera, &GlobalTransform), With<MainCamera>>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    clicks: Res<ButtonInput<MouseButton>>,
    settings: Res<Settings>,
    targets: Targets,
    mut heroes: Query<Controlled>,
    mut run: ResMut<Run>,
) {
    use Action::*;
    let (cam, ct) = *camera;
    let mouse = window.cursor_position();
    // Com escala reduzida, a câmera 3D desenha numa tela menor que a janela.
    let zoom = settings.resolution() as f32 / 100.;
    let ray = mouse.and_then(|p| cam.viewport_to_world(ct, p * zoom).ok());
    for (h, t, actions, mut binding, mut input) in &mut heroes {
        if !mode.human(h.id) {
            continue;
        }
        let movement = actions.axis_pair(&Move);
        input.movement = if movement.length() > 0.15 {
            relative(movement.clamp_length_max(1.))
        } else {
            Vec2::ZERO
        };
        let stick = actions.axis_pair(&Aim);
        if binding.source.is_some_and(|(kb, _)| kb) {
            if clicks.any_pressed([MouseButton::Left, MouseButton::Right])
                || mouse
                    .zip(binding.mouse)
                    .is_some_and(|(a, b)| a.distance_squared(b) > 1.)
            {
                binding.pointer = true;
            }
            binding.mouse = mouse;
            if keys.any_pressed([KeyCode::KeyJ, KeyCode::KeyK]) {
                binding.pointer = false;
            }
        }
        let origin = t.translation.xz();
        let offset = if stick.length() > 0.2 {
            binding.pointer = false;
            relative(stick.normalize()) * 3.
        } else if binding.pointer
            && let Some(r) = ray
        {
            let height = if h.id == HeroId::Rudeus
                && (targets.shop.preview || actions.just_pressed(&Special))
            {
                0.
            } else {
                0.92
            };
            r.intersect_plane(Vec3::Y * height, InfinitePlane3d::new(Vec3::Y))
                .map_or(h.facing * 3., |d| r.get_point(d).xz() - origin)
        } else {
            targets
                .assist(&run, h, origin, actions)
                .unwrap_or_else(|| input.movement.try_normalize().unwrap_or(h.facing) * 3.)
        };
        if actions.just_pressed(&Special) {
            binding.special_target = Some(origin + offset);
        }
        input.distance = offset.length();
        input.aim = offset.try_normalize().unwrap_or(h.facing);
        input.interact = actions.pressed(&Interact);
        for (buffer, action) in binding
            .buttons
            .iter_mut()
            .zip([Primary, Secondary, Special, Dash])
        {
            buffer.sample(
                actions.just_pressed(&action),
                matches!(action, Primary | Secondary) && actions.pressed(&action),
            );
        }
        input.rotate |= actions.just_pressed(&Rotate);
        input.dismantle |= actions.just_pressed(&Dismantle);
        if actions.pressed(&Heal) {
            let before = binding.healing;
            binding.healing += time.delta_secs();
            input.heal_ally |= before < 0.45 && binding.healing >= 0.45;
        } else if binding.healing > 0. {
            input.heal_self |= binding.healing < 0.45;
            binding.healing = 0.;
        }
        if let Some(i) = [One, Two, Three, Four]
            .iter()
            .position(|a| actions.just_pressed(a))
        {
            input.selection = Some(i);
        }
        if matches!(*mode, ControlMode::Solo(_)) {
            // R3 funciona como modificador das quatro ações no modo solo.
            if input.interact {
                binding.buttons = default();
            }
            for (action, modifier, ping, label) in [
                (Combo, Primary, TacticalPing::Combo, "Combar aqui"),
                (
                    Protect,
                    Secondary,
                    TacticalPing::Protect,
                    "Construir / proteger",
                ),
                (Infuse, Special, TacticalPing::Infuse, "Infundir"),
                (Follow, Dash, TacticalPing::Follow, "Seguir"),
            ] {
                if actions.just_pressed(&action)
                    || (input.interact && actions.just_pressed(&modifier))
                {
                    input.ping = Some(ping);
                    run.notify(label);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::input::{
        InputPlugin,
        gamepad::{
            GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent,
            RawGamepadEvent,
        },
    };

    #[test]
    fn buffers_a_tap_once_even_if_released_before_a_tick() {
        let mut b = BufferedButton::default();
        let step = 1. / 60.;
        b.sample(true, true);
        b.sample(false, false);
        assert!(!b.take(0.08, step));
        assert!(b.take(0., step));
        assert!(!b.take(0., step));
        b.sample(true, false);
        for _ in 0..12 {
            assert!(!b.take(0.5, step));
        }
        assert!(!b.take(0., step));
    }

    #[test]
    fn controllers_are_bound_to_separate_heroes() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            InputPlugin,
            InputManagerPlugin::<Action>::default(),
        ));
        let devices = [
            app.world_mut().spawn_empty().id(),
            app.world_mut().spawn_empty().id(),
        ];
        for gamepad in devices {
            app.world_mut().write_message(GamepadConnectionEvent {
                gamepad,
                connection: GamepadConnection::Connected {
                    name: "Teste".into(),
                    vendor_id: None,
                    product_id: None,
                },
            });
        }
        let mode = ControlMode::LocalCoop;
        assert_eq!(pad_for(mode, HeroId::Rudeus, &devices[..1]), None);
        assert_eq!(pad_for(mode, HeroId::Mine, &devices[..1]), Some(devices[0]));
        let [rudeus, mine] = [HeroId::Rudeus, HeroId::Mine].map(|id| {
            app.world_mut()
                .spawn(bindings(id, false, pad_for(mode, id, &devices)))
                .id()
        });
        app.update();
        app.update();
        for (controller, button) in [
            (devices[0], GamepadButton::South),
            (devices[1], GamepadButton::East),
        ] {
            app.world_mut().write_message(RawGamepadEvent::Button(
                RawGamepadButtonChangedEvent::new(controller, button, 1.),
            ));
        }
        app.update();
        let actions = |entity| app.world().get::<ActionState<Action>>(entity).unwrap();
        assert!(actions(rudeus).pressed(&Action::Dash));
        assert!(!actions(rudeus).pressed(&Action::Dismantle));
        assert!(actions(mine).pressed(&Action::Two));
        assert!(!actions(mine).pressed(&Action::One));
    }
}
