// Assinaturas de sistemas do Bevy: muitos parâmetros e consultas compostas.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod game;

use bevy::{
    prelude::*,
    window::{PresentMode, WindowResolution},
};

use game::GamePlugin;

#[cfg(target_os = "android")]
#[bevy_main]
fn main() {
    run();
}

pub fn run() {
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.05, 0.06, 0.11)));
    #[cfg(feature = "lab")]
    let relief = game::visuals::relief::requested()
        || game::visuals::mine::demo::requested()
        || game::visuals::cast::requested();
    #[cfg(feature = "lab")]
    if game::visuals::cast::requested() {
        game::visuals::cast::sources(&mut app);
    }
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
            game::lab::LabPlugin(script),
        ));
        if relief {
            app.add_plugins(game::visuals::relief::ReliefPlugin);
        } else {
            app.add_plugins(GamePlugin);
        }
        app.run();
        return;
    }
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                meta_check: bevy::asset::AssetMetaCheck::Never,
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "A Saga dos Cristais Elementais 2".into(),
                    resolution: WindowResolution::new(1280, 720),
                    present_mode: PresentMode::AutoVsync,
                    canvas: if cfg!(target_arch = "wasm32") {
                        Some("#bevy".into())
                    } else {
                        None
                    },
                    fit_canvas_to_parent: true,
                    prevent_default_event_handling: true,
                    ..default()
                }),
                ..default()
            }),
    );
    #[cfg(feature = "lab")]
    if relief {
        app.add_plugins(game::visuals::relief::ReliefPlugin).run();
        return;
    }
    app.add_plugins(GamePlugin).run();
}
