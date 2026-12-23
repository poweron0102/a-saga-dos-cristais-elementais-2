// Assinaturas de sistemas do Bevy: muitos parâmetros e consultas compostas.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod game;

use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
};

use game::GamePlugin;

fn main() {
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.05, 0.06, 0.11)));
    #[cfg(feature = "lab")]
    if let Some(script) = game::lab::requested() {
        use bevy::{app::ScheduleRunnerPlugin, window::ExitCondition, winit::WinitPlugin};
        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..default()
                })
                .disable::<WinitPlugin>(),
        )
        .add_plugins((
            ScheduleRunnerPlugin::run_loop(std::time::Duration::ZERO),
            GamePlugin,
            game::lab::LabPlugin(script),
        ))
        .run();
        return;
    }
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "A Saga dos Cristais Elementais 2".into(),
            resolution: WindowResolution::new(1280, 720),
            present_mode: PresentMode::AutoVsync,
            ..default()
        }),
        ..default()
    }))
    .add_plugins(GamePlugin)
    .run();
}
