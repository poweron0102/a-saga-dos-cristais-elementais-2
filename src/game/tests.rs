use super::{
    constructs::{
        CargaPool, ConstructBlock,
        grid::{BlockCell, BlockKind},
    },
    enemies::Enemy,
    heroes::{Hero, HeroId, survival::Vitality},
    intent::{ControlMode, PlayerIntent},
    magic::Effect,
    persistence::Loadout,
    tutorial::{CHEST, Run},
    *,
};
use bevy::{state::app::StatesPlugin, time::TimeUpdateStrategy};
use std::time::Duration;

const GATE: Vec2 = Vec2::new(0., -14.);

fn game() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        TransformPlugin,
        SimulationPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1. / 60.,
    )))
    .insert_resource(ControlMode::LocalCoop);
    app.world_mut()
        .resource_mut::<campaign::script::Cinema>()
        .instant = true;
    app.finish();
    app.cleanup();
    app.update();
    assert_eq!(
        *app.world().resource::<State<GameState>>().get(),
        GameState::MainMenu
    );
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Playing);
    ticks(&mut app, 3);
    app
}

fn ticks(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}
fn state(app: &App) -> PlayState {
    *app.world().resource::<State<PlayState>>().get()
}
fn run(app: &App) -> &Run {
    app.world().resource::<Run>()
}

fn hero(app: &mut App, id: HeroId) -> Entity {
    let world = app.world_mut();
    world
        .query::<(Entity, &Hero)>()
        .iter(world)
        .find(|(_, h)| h.id == id)
        .unwrap()
        .0
}

fn place(app: &mut App, id: HeroId, pos: Vec2) {
    let e = hero(app, id);
    app.world_mut().get_mut::<Transform>(e).unwrap().translation = ground(pos, 0.);
}

fn action(app: &mut App, id: HeroId, target: Vec2, mut input: PlayerIntent) {
    let e = hero(app, id);
    let dir = target - app.world().get::<Transform>(e).unwrap().translation.xz();
    input.aim = dir.normalize_or_zero();
    input.distance = dir.length();
    *app.world_mut().get_mut::<PlayerIntent>(e).unwrap() = input;
    app.update();
    *app.world_mut().get_mut::<PlayerIntent>(e).unwrap() = default();
}

fn defeat_enemies(app: &mut App) {
    let world = app.world_mut();
    for mut enemy in world.query::<&mut Enemy>().iter_mut(world) {
        enemy.hit(10000., Some(Effect::Shards), Vec2::X);
    }
    ticks(app, 2);
}

fn advance(app: &mut App, room: u8) {
    assert!(run(app).cleared);
    place(app, HeroId::Rudeus, GATE);
    ticks(app, 3);
    assert_eq!(run(app).room, room);
    assert_eq!(state(app), PlayState::Exploring);
    assert_eq!(app.world().resource::<CargaPool>().used, 0);
}

#[test]
fn four_rooms_require_refraction_infusion_armor_and_area() {
    use HeroId::*;
    let mut app = game();
    assert_eq!(run(&app).room, 1);
    place(&mut app, Rudeus, Vec2::ZERO);
    ticks(&mut app, 3);
    assert_eq!(state(&app), PlayState::InCombat);
    defeat_enemies(&mut app);
    advance(&mut app, 2);
    assert!(run(&app).can_configure());
    app.world_mut().resource_mut::<Run>().configured = true;
    action(
        &mut app,
        Rudeus,
        Vec2::ZERO,
        PlayerIntent {
            selection: Some(1),
            special: true,
            ..default()
        },
    );
    ticks(&mut app, 36);
    assert_eq!(app.world().resource::<CargaPool>().used, 3);
    assert_eq!(run(&app).locks, [false; 2]);
    action(
        &mut app,
        Mine,
        Vec2::ZERO,
        PlayerIntent {
            primary: true,
            ..default()
        },
    );
    ticks(&mut app, 34);
    assert_eq!(run(&app).locks, [true; 2]);
    assert_eq!(state(&app), PlayState::InCombat);
    assert!(!run(&app).can_configure());
    let turret = Vec2::new(-2., 2.);
    action(
        &mut app,
        Rudeus,
        turret,
        PlayerIntent {
            selection: Some(0),
            special: true,
            ..default()
        },
    );
    assert!(!run(&app).infused);
    action(
        &mut app,
        Mine,
        turret,
        PlayerIntent {
            selection: Some(1),
            special: true,
            ..default()
        },
    );
    assert!(run(&app).infused);
    let world = app.world_mut();
    assert!(
        world
            .query::<&ConstructBlock>()
            .iter(world)
            .any(|b| b.kind == BlockKind::MiniBallista && b.element == Some(Effect::Water))
    );
    defeat_enemies(&mut app);
    advance(&mut app, 3);
    place(&mut app, Rudeus, CHEST);
    ticks(&mut app, 3);
    assert!(run(&app).upgraded);
    {
        let mut gear = app.world_mut().resource_mut::<Loadout>();
        gear.advanced[0].set(
            UVec3::X,
            Some(BlockCell {
                kind: BlockKind::IronBlock,
                yaw_steps: 0,
            }),
        );
        gear.book.glyphs[0] = Some(magic::Glyph::Ricochet);
        gear.validate().unwrap();
    }
    app.world_mut().resource_mut::<Run>().configured = true;
    action(
        &mut app,
        Rudeus,
        Vec2::ZERO,
        PlayerIntent {
            special: true,
            ..default()
        },
    );
    ticks(&mut app, 48);
    assert!(run(&app).plate);
    assert!(!run(&app).engaged);
    place(&mut app, Mine, Vec2::new(2., 0.));
    action(
        &mut app,
        Mine,
        Vec2::ZERO,
        PlayerIntent {
            secondary: true,
            ..default()
        },
    );
    ticks(&mut app, 3);
    assert_eq!(state(&app), PlayState::InCombat);
    defeat_enemies(&mut app);
    advance(&mut app, 4);
    place(&mut app, Rudeus, Vec2::ZERO);
    ticks(&mut app, 2);
    assert_eq!(state(&app), PlayState::InCombat);
    defeat_enemies(&mut app);
    assert_eq!(state(&app), PlayState::TutorialComplete);
}

#[test]
fn pauses_simulation_and_restarts_after_defeat() {
    let mut app = game();
    app.world_mut().resource_mut::<Run>().pending = Some(2);
    ticks(&mut app, 2);
    let elapsed = run(&app).elapsed;
    app.world_mut()
        .resource_mut::<NextState<PlayState>>()
        .set(PlayState::ConfigMenu);
    ticks(&mut app, 6);
    assert_eq!(run(&app).elapsed, elapsed);
    app.world_mut()
        .resource_mut::<NextState<PlayState>>()
        .set(PlayState::Exploring);
    let world = app.world_mut();
    for mut v in world.query::<&mut Vitality>().iter_mut(world) {
        v.hurt(500.);
    }
    ticks(&mut app, 3);
    assert_eq!(state(&app), PlayState::Defeat);
    app.world_mut().resource_mut::<Run>().pending = Some(2);
    app.world_mut()
        .resource_mut::<NextState<PlayState>>()
        .set(PlayState::Exploring);
    ticks(&mut app, 3);
    assert_eq!(state(&app), PlayState::Exploring);
    let world = app.world_mut();
    assert!(
        world
            .query::<&Vitality>()
            .iter(world)
            .all(|v| v.hp == v.max)
    );
}

#[test]
fn closing_boss_window_does_not_spawn_another_boss_in_the_same_frame() {
    let mut app = game();
    app.world_mut().resource_mut::<Run>().pending = Some(4);
    ticks(&mut app, 2);
    place(&mut app, HeroId::Rudeus, Vec2::ZERO);
    ticks(&mut app, 2);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        125,
    )));
    defeat_enemies(&mut app);
    assert_eq!(state(&app), PlayState::TutorialComplete);
    let world = app.world_mut();
    assert_eq!(world.query::<&Enemy>().iter(world).count(), 0);
}

#[test]
fn armor_breaks_locally_and_core_collapse_frees_charge() {
    let mut app = game();
    app.world_mut().resource_mut::<Run>().pending = Some(4);
    app.update();
    let mut gear = app.world_mut().resource_mut::<Loadout>();
    gear.advanced[0].set(
        UVec3::X,
        Some(BlockCell {
            kind: BlockKind::IronBlock,
            yaw_steps: 0,
        }),
    );
    action(
        &mut app,
        HeroId::Rudeus,
        Vec2::ZERO,
        PlayerIntent {
            special: true,
            ..default()
        },
    );
    assert_eq!(app.world().resource::<CargaPool>().used, 6);
    for (kind, expected_blocks) in [(BlockKind::IronBlock, 2), (BlockKind::Core, 0)] {
        let world = app.world_mut();
        let mut blocks = world.query::<&mut ConstructBlock>();
        blocks
            .iter_mut(world)
            .find(|b| b.kind == kind)
            .unwrap()
            .damage(200., false);
        app.update();
        let world = app.world_mut();
        assert_eq!(blocks.iter(world).count(), expected_blocks);
    }
    assert_eq!(app.world().resource::<CargaPool>().used, 0);
}

#[test]
fn vaporizer_pulses_only_in_range_and_can_be_recycled() {
    let mut app = game();
    app.world_mut().resource_mut::<Run>().pending = Some(4);
    app.update();
    let mut gear = app.world_mut().resource_mut::<Loadout>();
    gear.advanced[0].set(
        UVec3::ONE,
        Some(BlockCell {
            kind: BlockKind::HealingVaporizer,
            yaw_steps: 0,
        }),
    );
    let r = hero(&mut app, HeroId::Rudeus);
    let m = hero(&mut app, HeroId::Mine);
    for entity in [r, m] {
        app.world_mut()
            .get_mut::<Vitality>(entity)
            .unwrap()
            .hurt(50.);
    }
    place(&mut app, HeroId::Rudeus, Vec2::new(-1., 4.8));
    place(&mut app, HeroId::Mine, Vec2::new(7., 4.));
    let at = Vec2::new(-1., 2.5);
    action(
        &mut app,
        HeroId::Rudeus,
        at,
        PlayerIntent {
            special: true,
            ..default()
        },
    );
    ticks(&mut app, 45);
    assert_eq!(app.world().get::<Vitality>(r).unwrap().hp, 99.);
    assert_eq!(app.world().get::<Vitality>(m).unwrap().hp, 50.);
    assert_eq!(app.world().resource::<CargaPool>().used, 4);
    action(
        &mut app,
        HeroId::Rudeus,
        at,
        PlayerIntent {
            dismantle: true,
            ..default()
        },
    );
    assert_eq!(app.world().resource::<CargaPool>().used, 0);
}

#[test]
fn solo_companion_and_water_can_defeat_the_boiler() {
    use HeroId::*;
    use enemies::Pattern;
    let mut app = game();
    app.insert_resource(ControlMode::Solo(Rudeus));
    app.world_mut().resource_mut::<Run>().pending = Some(4);
    ticks(&mut app, 3);
    for target in [Vec2::new(-3., 1.5), Vec2::new(3., 1.5)] {
        action(
            &mut app,
            Rudeus,
            target,
            PlayerIntent {
                special: true,
                ..default()
            },
        );
    }
    app.insert_resource(ControlMode::Solo(Mine));
    action(
        &mut app,
        Mine,
        Vec2::new(3., 1.5),
        PlayerIntent {
            selection: Some(1),
            special: true,
            ..default()
        },
    );
    let mine = hero(&mut app, Mine);
    let mut shock = false;
    let mut piston = false;
    let mut heat = false;
    // O teste usa somente comandos de jogo após a entrada na sala.
    for _ in 0..900 {
        let world = app.world_mut();
        let pos = world.get::<Transform>(mine).unwrap().translation.xz();
        let mut input = PlayerIntent::default();
        if let Some((at, boss)) = world.query::<(&Transform, &Enemy)>().iter(world).next() {
            let delta = at.translation.xz() - pos;
            let dir = delta.normalize_or_zero();
            let phase = boss.pattern;
            piston |= phase == Pattern::Piston;
            heat |= phase == Pattern::Heat;
            shock |= phase == Pattern::Stunned;
            input.aim = dir;
            input.distance = delta.length();
            let h = world.get::<Hero>(mine).unwrap();
            input.primary = h.mana >= 9. && h.attack == 0.;
            if input.primary {
                input.selection = Some(1);
            }
            let v = world.get::<Vitality>(mine).unwrap();
            input.heal_self = v.hp < 65. && v.heal_cd == 0.;
            input.movement = if delta.length() > 6. {
                dir
            } else if delta.length() < 3. {
                -dir
            } else {
                Vec2::ZERO
            };
            if matches!(phase, Pattern::Heat | Pattern::Piston)
                && boss.timer < 0.45
                && h.dash_cd == 0.
            {
                input.movement = dir.perp();
                input.dash = true;
            }
        } else if !run(&app).cleared {
            input.movement = Vec2::NEG_Y;
        }
        *app.world_mut().get_mut::<PlayerIntent>(mine).unwrap() = input;
        ticks(&mut app, 6);
        if matches!(state(&app), PlayState::Defeat | PlayState::TutorialComplete) {
            break;
        }
    }
    assert!(shock && piston && heat);
    assert_eq!(state(&app), PlayState::TutorialComplete);
}

#[test]
fn bridges_block_steps_and_builds_over_the_drop() {
    use HeroId::*;
    let mut app = game();
    place(&mut app, Rudeus, Vec2::new(2., 8.));
    let hero = hero(&mut app, Rudeus);
    app.world_mut()
        .get_mut::<PlayerIntent>(hero)
        .unwrap()
        .movement = Vec2::X;
    ticks(&mut app, 50);
    let pos = app.world().get::<Transform>(hero).unwrap().translation;
    assert!((2.4..3.).contains(&pos.x));
    app.world_mut().resource_mut::<Run>().pending = Some(2);
    ticks(&mut app, 2);
    app.world_mut().resource_mut::<Run>().configured = true;
    action(
        &mut app,
        Rudeus,
        Vec2::new(-5., 6.),
        PlayerIntent {
            special: true,
            ..default()
        },
    );
    assert_eq!(app.world().resource::<CargaPool>().used, 0);
    assert!(run(&app).note.contains("chão firme"));
}

fn keyboard_game() -> (App, impl Fn(&mut App, KeyCode, bool)) {
    use bevy::input::{
        ButtonState, InputPlugin,
        keyboard::{Key, KeyboardInput},
    };
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        TransformPlugin,
        InputPlugin,
        SimulationPlugin,
        intent::ControlsPlugin,
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1. / 60.,
    )));
    let window = app.world_mut().spawn(Window::default()).id();
    app.world_mut().spawn((
        camera::MainCamera,
        Camera::default(),
        GlobalTransform::default(),
    ));
    app.finish();
    app.cleanup();
    app.update();
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Playing);
    ticks(&mut app, 5);
    let press = move |app: &mut App, code, pressed| {
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: Key::Character("x".into()),
            text: None,
            repeat: false,
            window,
            state: if pressed {
                ButtonState::Pressed
            } else {
                ButtonState::Released
            },
        });
    };
    (app, press)
}

#[test]
fn buffered_infusion_keeps_the_ballista_target_after_switching_to_mine() {
    use KeyCode::*;
    let (mut app, press) = keyboard_game();
    let tap = |app: &mut App, keys: &[KeyCode]| {
        for &key in keys {
            press(app, key, true);
        }
        app.update();
        for &key in keys {
            press(app, key, false);
        }
    };
    app.world_mut().resource_mut::<Run>().pending = Some(2);
    ticks(&mut app, 4);
    app.world_mut().resource_mut::<Run>().configured = true;
    tap(&mut app, &[Digit2, KeyE]);
    ticks(&mut app, 34);
    tap(&mut app, &[KeyF]);
    tap(&mut app, &[KeyJ]);
    ticks(&mut app, 38);
    assert_eq!(run(&app).locks, [true; 2]);
    tap(&mut app, &[KeyF]);
    tap(&mut app, &[Digit1, ArrowLeft, KeyE]);
    ticks(&mut app, 29);
    tap(&mut app, &[KeyF]);
    // Mine ainda está terminando o disparo anterior ao receber o comando.
    let mine = hero(&mut app, HeroId::Mine);
    app.world_mut().get_mut::<Hero>(mine).unwrap().attack = 0.10;
    tap(&mut app, &[KeyE]);
    assert!(!run(&app).infused);
    ticks(&mut app, 10);
    assert!(run(&app).infused);
}

#[test]
fn keyboard_reaches_simulation_in_same_frame_and_pause_keeps_the_room() {
    use KeyCode::*;
    let (mut app, press) = keyboard_game();
    let id = hero(&mut app, HeroId::Rudeus);
    let position = |app: &App| app.world().get::<Transform>(id).unwrap().translation.xz();
    let initial = position(&app);
    press(&mut app, KeyW, true);
    press(&mut app, KeyD, true);
    press(&mut app, KeyJ, true);
    app.update();
    let step = position(&app) - initial;
    assert!(step.y < 0. && (step.length() - 5. / 60.).abs() < 0.001);
    assert!(app.world().get::<Hero>(id).unwrap().attack > 0.);
    press(&mut app, ArrowRight, true);
    app.update();
    assert!(
        app.world()
            .get::<Hero>(id)
            .unwrap()
            .facing
            .dot(camera::relative(Vec2::X))
            > 0.999
    );
    press(&mut app, Escape, true);
    ticks(&mut app, 2);
    assert_eq!(state(&app), PlayState::Paused);
    let paused = position(&app);
    ticks(&mut app, 8);
    assert_eq!(position(&app), paused);
    // Voltar da pausa é papel do menu, coberto pelo laboratório.
    app.world_mut()
        .resource_mut::<NextState<PlayState>>()
        .set(PlayState::Exploring);
    ticks(&mut app, 2);
    assert_eq!(state(&app), PlayState::Exploring);
    press(&mut app, KeyF, true);
    app.update();
    assert_eq!(
        *app.world().resource::<ControlMode>(),
        ControlMode::Solo(HeroId::Mine)
    );
    assert_eq!(app.world().resource::<intent::Chosen>().0, HeroId::Mine);
    press(&mut app, KeyF, false);
    // Mine cai: o controle passa a Rudeus, mas a escolha continua sendo Mine.
    let world = app.world_mut();
    for (h, mut v) in world
        .query::<(&heroes::Hero, &mut Vitality)>()
        .iter_mut(world)
    {
        if h.id == HeroId::Mine {
            v.grace = 0.;
            v.hurt(1e6);
        }
    }
    ticks(&mut app, 3);
    assert_eq!(
        *app.world().resource::<ControlMode>(),
        ControlMode::Solo(HeroId::Rudeus)
    );
    assert_eq!(app.world().resource::<intent::Chosen>().0, HeroId::Mine);
}

fn enter(app: &mut App, room: u8) {
    app.world_mut().resource_mut::<Run>().pending = Some(room);
    ticks(app, 3);
    assert_eq!(run(app).room, room);
}

fn progress(app: &mut App) -> Mut<'_, campaign::Progress> {
    app.world_mut().resource_mut::<campaign::Progress>()
}

fn move_to(app: &mut App, tile: u8) -> Vec2 {
    app.world()
        .resource::<maps::Terrain>()
        .marks(tile)
        .next()
        .unwrap_or_else(|| panic!("marca {}", tile as char))
}

/// Avança o bastante para a primeira onda da fase despertar.
fn step_in(app: &mut App) {
    if !run(app).rest {
        return;
    }
    let t = app.world().resource::<maps::Terrain>();
    let from = run(app).anchor.map_or(t.spawn, |a| a.1);
    let goal = t
        .reachable(from)
        .into_iter()
        .filter(|p| (5.2..8.).contains(&p.distance(from)) && t.fits(*p, 0.6))
        .min_by(|a, b| a.y.total_cmp(&b.y))
        .unwrap();
    place(app, HeroId::Rudeus, goal);
    place(app, HeroId::Mine, goal);
    ticks(app, 1);
    assert!(!run(app).rest);
}

/// Põe a dupla dentro da arena até o chefe despertar.
fn solve_entrance(app: &mut App) {
    place(app, HeroId::Rudeus, Vec2::new(0., 5.));
    place(app, HeroId::Mine, Vec2::new(1.5, 5.));
    ticks(app, 5);
}

/// Resolve o objetivo atual da forma mais direta, sem pular a lógica dele.
fn solve(app: &mut App) {
    use campaign::{
        stages::{Goal, stage},
        terrain::{Geyser, Phase, Totem},
    };
    let (room, step) = (run(app).room, run(app).step);
    match stage(room).unwrap().steps[step].goal {
        Goal::Cross(row) => {
            let t = app.world().resource::<maps::Terrain>();
            let goal = t
                .cells()
                .map(|c| c.0)
                .find(|p| t.cell(*p).y == row && t.fits(*p, 0.5))
                .unwrap();
            place(app, HeroId::Rudeus, goal);
            ticks(app, 2);
        }
        Goal::Waves(_) | Goal::Boss(_) => {
            let center = app.world().resource::<maps::Terrain>().size.y;
            if let Goal::Boss(_) = stage(room).unwrap().steps[step].goal {
                assert!(center > 8);
                place(app, HeroId::Rudeus, Vec2::new(0., 5.));
                place(app, HeroId::Mine, Vec2::new(1.5, 5.));
            } else {
                if run(app).rest {
                    // Parada na entrada, a dupla não é atacada e pode abrir a Oficina.
                    ticks(app, 30);
                    assert!(!run(app).engaged && run(app).can_configure());
                }
                step_in(app);
            }
            for _ in 0..40 {
                ticks(app, 5);
                if run(app).step != step || run(app).cleared || run(app).room != room {
                    return;
                }
                let world = app.world_mut();
                for mut e in world.query::<&mut Enemy>().iter_mut(world) {
                    e.arrive = 0.;
                    e.hp = 0.;
                }
            }
            panic!("fase {room}, passo {step}: ondas sem fim");
        }
        Goal::Totems(_) => {
            let world = app.world_mut();
            let spots: Vec<_> = world
                .query::<(&Totem, &Phase, &Transform)>()
                .iter(world)
                .filter(|(_, phase, _)| phase.0 == step)
                .map(|(t, _, at)| (t.effect, at.translation.xz()))
                .collect();
            assert!(!spots.is_empty());
            for (effect, at) in spots {
                let mut commands = app.world_mut().commands();
                combat::burst(&mut commands, at, effect, 1.);
                app.world_mut().flush();
                ticks(app, 2);
            }
        }
        Goal::Locks(marks) => {
            ticks(app, 1);
            assert_eq!(run(app).locks.len(), marks.len());
            assert!(!run(app).locks.contains(&true));
            app.world_mut().resource_mut::<Run>().locks.fill(true);
            ticks(app, 2);
        }
        Goal::Plates(marks, hold) => {
            let world = app.world_mut();
            for mut g in world.query::<&mut Geyser>().iter_mut(world) {
                g.calm = true;
            }
            let a = move_to(app, marks[0]);
            let b = marks.get(1).map(|m| move_to(app, *m)).unwrap_or(a);
            place(app, HeroId::Rudeus, a);
            place(app, HeroId::Mine, b);
            // A terceira placa é trabalho para uma estrutura.
            for mark in &marks[2.min(marks.len())..] {
                let at = move_to(app, *mark);
                app.world_mut().spawn((
                    constructs::ConstructRoot {
                        grid: constructs::grid::ConstructGrid::empty(constructs::grid::LARGE),
                        assembly: 0.,
                    },
                    tutorial::RoomEntity,
                    Transform::from_translation(ground(at, 0.)),
                ));
            }
            for _ in 0..(hold * 60.) as usize + 6 {
                // O vento empurra quem está parado.
                place(app, HeroId::Rudeus, a);
                place(app, HeroId::Mine, b);
                app.update();
                if run(app).step != step {
                    return;
                }
            }
        }
    }
}

#[test]
fn every_campaign_stage_runs_from_start_to_finish() {
    use campaign::{REACTOR, Sector, THRONE, VILLAGE, stages::STAGES};
    let mut app = game();
    app.world_mut().resource_mut::<Loadout>().advanced[0]
        .validate(true)
        .unwrap();
    for stage in STAGES {
        enter(&mut app, stage.room);
        for i in 0..stage.steps.len() {
            assert_eq!(run(&app).step, i, "fase {}", stage.room);
            assert!(!run(&app).cleared);
            let world = app.world_mut();
            for mut v in world.query::<&mut Vitality>().iter_mut(world) {
                v.max = 1e6;
                v.hp = 1e6;
            }
            solve(&mut app);
            if i + 1 < stage.steps.len() {
                assert_eq!(run(&app).step, i + 1, "fase {}, passo {i}", stage.room);
            }
        }
        let room = stage.room;
        assert!(progress(&mut app).cleared.contains(&room), "fase {room}");
        if stage.room % 10 == 3 || room == THRONE {
            // A cena final do chefe leva a dupla de volta para a vila.
            ticks(&mut app, 6);
            assert_eq!(run(&app).room, VILLAGE, "fase {room}");
            assert_eq!(state(&app), PlayState::Exploring);
        } else {
            assert!(run(&app).cleared);
            let gate = app.world().resource::<maps::Terrain>().gate;
            place(&mut app, HeroId::Rudeus, gate);
            ticks(&mut app, 3);
            assert_eq!(run(&app).room, room + 1);
        }
    }
    let p = progress(&mut app);
    assert_eq!(p.count(), Sector::ALL.len());
    assert!(p.finished && p.open(REACTOR));
}

#[test]
fn the_first_golem_fights_alone() {
    let mut app = game();
    enter(&mut app, 30);
    for _ in 0..3 {
        solve(&mut app);
    }
    let kinds = |app: &mut App| -> Vec<enemies::Kind> {
        let world = app.world_mut();
        world
            .query::<&Enemy>()
            .iter(world)
            .map(|e| e.kind)
            .collect()
    };
    ticks(&mut app, 60);
    assert_eq!(run(&app).step, 3);
    assert_eq!(kinds(&mut app), [enemies::Kind::Golem]);
    let world = app.world_mut();
    for mut e in world.query::<&mut Enemy>().iter_mut(world) {
        e.arrive = 0.;
        e.hp = 0.;
    }
    ticks(&mut app, 5);
    assert_eq!(kinds(&mut app).len(), 2);
}

#[test]
fn an_order_during_the_supernova_brings_the_right_rune() {
    use enemies::Pattern;
    let mut app = game();
    app.insert_resource(ControlMode::Solo(HeroId::Rudeus));
    enter(&mut app, 13);
    solve_entrance(&mut app);
    let world = app.world_mut();
    let mut boss = Vec2::ZERO;
    for (mut e, at) in world.query::<(&mut Enemy, &Transform)>().iter_mut(world) {
        e.arrive = 0.;
        e.pattern = Pattern::Open;
        e.timer = 5.;
        boss = at.translation.xz();
    }
    for mut h in world.query::<&mut heroes::Hero>().iter_mut(world) {
        if h.id == HeroId::Mine {
            h.order = Some((intent::TacticalPing::Combo, boss));
            h.order_time = 5.;
        }
    }
    // Bem antes de a IA responder sozinha.
    ticks(&mut app, 100);
    let world = app.world_mut();
    let e = world.query::<&Enemy>().single(world).unwrap();
    assert_eq!(e.pattern, Pattern::Stunned);
}

#[test]
fn an_order_without_enemies_lights_the_totem_on_screen() {
    use campaign::terrain::Totem;
    let mut app = game();
    app.insert_resource(ControlMode::Solo(HeroId::Rudeus));
    // Galeria Rachada: o totem fica além de um vão, longe da mira de quem entra.
    enter(&mut app, 30);
    let world = app.world_mut();
    let ahead = world.resource::<maps::Terrain>().spawn - Vec2::Y * 3.;
    for mut h in world.query::<&mut heroes::Hero>().iter_mut(world) {
        if h.id == HeroId::Mine {
            h.order = Some((intent::TacticalPing::Combo, ahead));
            h.order_time = 5.;
        }
    }
    ticks(&mut app, 60 * 5);
    let world = app.world_mut();
    assert!(world.query::<&Totem>().iter(world).any(|t| t.lit));
}

#[test]
fn defeat_returns_to_the_last_objective_with_open_gates() {
    let mut app = game();
    enter(&mut app, 10);
    solve(&mut app);
    solve(&mut app);
    assert_eq!(run(&app).step, 2);
    let anchor = run(&app).anchor;
    let world = app.world_mut();
    for mut v in world.query::<&mut Vitality>().iter_mut(world) {
        v.grace = 0.;
        v.hurt(1e7);
    }
    ticks(&mut app, 3);
    assert_eq!(state(&app), PlayState::Defeat);
    app.world_mut()
        .resource_mut::<NextState<PlayState>>()
        .set(PlayState::Exploring);
    enter(&mut app, 10);
    assert_eq!((run(&app).step, run(&app).anchor), (2, anchor));
    let t = app.world().resource::<maps::Terrain>();
    assert_eq!(t.marks(b'D').count(), 0);
    assert!(t.marks(b'E').count() > 0);
    app.world_mut().resource_mut::<Run>().restart();
    ticks(&mut app, 2);
    assert_eq!(run(&app).step, 0);
    assert!(app.world().resource::<maps::Terrain>().marks(b'D').count() > 0);
}

#[test]
fn a_real_refracted_beam_lights_campaign_locks_and_breaks_the_ward() {
    use campaign::terrain::Relic;
    let mut app = game();
    enter(&mut app, 21);
    // Salão das Comportas começa pelas trancas ou chega a elas.
    while !matches!(
        campaign::stages::stage(21).unwrap().steps[run(&app).step].goal,
        campaign::stages::Goal::Locks(_)
    ) {
        solve(&mut app);
    }
    ticks(&mut app, 2);
    let (a, b) = (move_to(&mut app, b'o'), Vec2::ZERO);
    assert_ne!(a, b);
    assert_eq!(run(&app).locks, [false; 2]);
    enter(&mut app, campaign::THRONE);
    let world = app.world_mut();
    assert_eq!(world.query::<&Relic>().iter(world).count(), 1);
    place(&mut app, HeroId::Rudeus, Vec2::new(-3., 4.));
    place(&mut app, HeroId::Mine, Vec2::new(0., 4.));
    ticks(&mut app, 90);
    let warded = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<&Enemy>()
            .iter(world)
            .any(|e| e.ward.is_some())
    };
    assert!(warded(&mut app));
    place(&mut app, HeroId::Mine, Vec2::new(0., 4.));
    action(
        &mut app,
        HeroId::Mine,
        Vec2::ZERO,
        PlayerIntent {
            primary: true,
            ..default()
        },
    );
    ticks(&mut app, 24);
    assert!(!warded(&mut app));
}

#[test]
fn ice_opens_a_path_over_water_and_melts_away() {
    use campaign::stages::VILLAGE_PLAN;
    let mut app = game();
    enter(&mut app, 21);
    let t = app.world().resource::<maps::Terrain>().clone();
    let canal = t.marks(b'~').next().expect("canal");
    assert!(!t.fits(canal, 0.3));
    let mut commands = app.world_mut().commands();
    combat::burst(&mut commands, canal, Effect::Ice, 1.);
    app.world_mut().flush();
    ticks(&mut app, 2);
    assert_eq!(app.world().resource::<maps::Terrain>().tile_at(canal), b'i');
    ticks(&mut app, 640);
    assert_eq!(app.world().resource::<maps::Terrain>().tile_at(canal), b'~');
    assert_eq!(VILLAGE_PLAN.len(), 21);
}

#[test]
fn village_talks_sells_and_opens_portals() {
    use campaign::{
        VILLAGE,
        script::{After, Counter},
        village::{Contact, Doorway, Nearby, Npc, NpcId, PORTALS},
    };
    let mut app = game();
    app.insert_resource(ControlMode::Solo(HeroId::Rudeus));
    progress(&mut app).tutorial = true;
    enter(&mut app, VILLAGE);
    let world = app.world_mut();
    let terrain = world.resource::<maps::Terrain>().clone();
    let reach = terrain.reachable(terrain.spawn);
    let people: Vec<(NpcId, Vec2)> = world
        .query::<(&Npc, &Transform)>()
        .iter(world)
        .map(|(n, t)| (n.id, t.translation.xz()))
        .collect();
    assert_eq!(people.len(), 8);
    // Dá para chegar perto de todos os moradores e portais.
    for at in people.iter().map(|p| p.1).chain(PORTALS.map(|p| p.1)) {
        assert!(
            reach.iter().any(|p| p.distance(at) < 1.9),
            "{at} fora de alcance"
        );
    }
    let brasa = people.iter().find(|p| p.0 == NpcId::Brasa).unwrap().1;
    place(&mut app, HeroId::Rudeus, brasa + Vec2::new(1.2, 1.));
    ticks(&mut app, 2);
    // O clique que avança a fala não abre outra conversa.
    let click = PlayerIntent {
        primary: true,
        ..default()
    };
    action(&mut app, HeroId::Rudeus, brasa, click);
    assert_eq!(state(&app), PlayState::Exploring);
    assert_eq!(
        app.world().resource::<Nearby>().0,
        Some(Contact::Npc(NpcId::Brasa))
    );
    action(
        &mut app,
        HeroId::Rudeus,
        brasa,
        PlayerIntent {
            special: true,
            ..default()
        },
    );
    ticks(&mut app, 4);
    assert_eq!(state(&app), PlayState::Panel);
    assert_eq!(
        app.world().resource::<Counter>().0,
        After::Shop(campaign::Upgrade::Carga)
    );
    assert!(progress(&mut app).buy(campaign::Upgrade::Carga));
    app.world_mut()
        .resource_mut::<NextState<PlayState>>()
        .set(PlayState::Exploring);
    ticks(&mut app, 2);
    assert_eq!(app.world().resource::<CargaPool>().max, 17);
    let (_, gate) = PORTALS[4];
    place(&mut app, HeroId::Rudeus, gate + Vec2::Y * 1.2);
    ticks(&mut app, 2);
    assert_eq!(
        app.world().resource::<Nearby>().0,
        Some(Contact::Door(Doorway::Reactor))
    );
}

/// Joga cada chefe com o piloto automático e mostra tempo, janelas e quedas.
/// `cargo test --features dev -- --ignored --nocapture equilibrio`
#[test]
#[ignore = "medição de equilíbrio"]
fn equilibrio() {
    use enemies::Pattern;
    for (room, crystals) in [(13, 0), (23, 1), (33, 2), (43, 3), (51, 4)] {
        for hero_id in [HeroId::Rudeus, HeroId::Mine] {
            let mut app = game();
            app.insert_resource(ControlMode::Solo(hero_id));
            app.world_mut()
                .resource_mut::<heroes::companion_ai::Autopilot>()
                .0 = true;
            {
                let mut p = progress(&mut app);
                p.tutorial = true;
                p.crystals[..crystals].fill(true);
                // Melhorias que o preço permite comprar até aqui.
                p.upgrades = [
                    [0, 0, 0, 1],
                    [1, 1, 0, 1],
                    [1, 2, 1, 1],
                    [2, 2, 1, 2],
                    [2, 3, 2, 2],
                ][crystals];
            }
            enter(&mut app, room);
            place(&mut app, HeroId::Rudeus, Vec2::new(-0.6, 4.));
            place(&mut app, HeroId::Mine, Vec2::new(0.6, 4.));
            let (mut stuns, mut windows, mut last) = (0, 0, Pattern::Hunt);
            let mut falls = 0;
            let mut down = [false; 2];
            let mut seconds = 0.;
            let mut life = 1.;
            for frame in 0..60 * 420 {
                app.update();
                seconds = frame as f32 / 60.;
                let world = app.world_mut();
                for (i, v) in world.query::<&Vitality>().iter(world).enumerate() {
                    falls += usize::from(v.downed.is_some() && !down[i]);
                    down[i] = v.downed.is_some();
                }
                if let Some(e) = world.query::<&Enemy>().iter(world).find(|e| e.boss) {
                    life = e.hp / e.max;
                    if e.pattern != last {
                        windows += usize::from(e.pattern == Pattern::Open);
                        stuns += usize::from(e.pattern == Pattern::Stunned);
                        last = e.pattern;
                    }
                }
                if state(&app) == PlayState::Defeat || progress(&mut app).cleared.contains(&room) {
                    break;
                }
            }
            let won = progress(&mut app).cleared.contains(&room);
            println!(
                "fase {room} com {hero_id:?}: {} em {seconds:.0} s, janelas {windows}, atordoou {stuns}, quedas {falls}, vida do chefe {:.0}%",
                if won { "venceu" } else { "perdeu" },
                life.max(0.) * 100.
            );
        }
    }
}

/// Luta as ondas de cada fase com o piloto automático.
#[test]
#[ignore = "medição de equilíbrio"]
fn equilibrio_das_ondas() {
    use campaign::stages::{Goal, STAGES};
    for stage in STAGES.iter().filter(|s| s.steps.len() > 1) {
        let mut app = game();
        app.insert_resource(ControlMode::Solo(HeroId::Rudeus));
        {
            let mut p = progress(&mut app);
            p.tutorial = true;
            let done = usize::from(stage.room / 10 - 1).min(4);
            p.crystals[..done].fill(true);
        }
        enter(&mut app, stage.room);
        let mut report = String::new();
        for (i, s) in stage.steps.iter().enumerate() {
            if !matches!(s.goal, Goal::Waves(_)) {
                solve(&mut app);
                continue;
            }
            step_in(&mut app);
            app.world_mut()
                .resource_mut::<heroes::companion_ai::Autopilot>()
                .0 = true;
            let mut ticks_used = 0;
            let mut falls = 0;
            let mut down = [false; 2];
            while run(&app).step == i && !run(&app).cleared && ticks_used < 60 * 120 {
                app.update();
                ticks_used += 1;
                let world = app.world_mut();
                for (k, v) in world.query::<&Vitality>().iter(world).enumerate() {
                    falls += usize::from(v.downed.is_some() && !down[k]);
                    down[k] = v.downed.is_some();
                }
                if state(&app) == PlayState::Defeat {
                    break;
                }
            }
            let world = app.world_mut();
            let hp: f32 = world
                .query::<&Vitality>()
                .iter(world)
                .map(|v| v.hp / v.max)
                .sum();
            report += &format!(
                "  passo {i}: {} s, quedas {falls}, vida {:.0}%{};",
                ticks_used / 60,
                hp * 50.,
                if state(&app) == PlayState::Defeat {
                    " DERROTA"
                } else if run(&app).step == i && !run(&app).cleared {
                    " SEM FIM"
                } else {
                    ""
                }
            );
            app.world_mut()
                .resource_mut::<heroes::companion_ai::Autopilot>()
                .0 = false;
            if state(&app) == PlayState::Defeat || ticks_used >= 60 * 120 {
                break;
            }
        }
        println!("fase {}{report}", stage.room);
    }
}
