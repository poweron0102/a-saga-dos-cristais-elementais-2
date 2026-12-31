mod bosses;
mod camera;
mod campaign;
mod combat;
mod constructs;
mod display;
mod enemies;
mod hazards;
mod heroes;
mod intent;
#[cfg(feature = "lab")]
pub mod lab;
mod lang;
mod magic;
mod maps;
mod persistence;
mod prologue;
// As regras já conhecem peças e runas dos setores, que o prólogo não entrega.
#[allow(dead_code)]
mod rules;
mod settings;
mod sound;
mod tutorial;
pub mod ui;
pub mod visuals;
mod voice;
#[cfg(target_arch = "wasm32")]
mod web;

use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    MainMenu,
    Playing,
    /// O prólogo novo, com regras e tela próprias.
    Prologue,
}

#[derive(SubStates, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[source(GameState = GameState::Playing)]
enum PlayState {
    #[default]
    Exploring,
    InCombat,
    ConfigMenu,
    Paused,
    Defeat,
    TutorialComplete,
    /// Diálogo ou cena em andamento.
    Scene,
    /// Loja, portal ou créditos, abertos a partir da vila.
    Panel,
}

fn simulating(state: Option<Res<State<PlayState>>>) -> bool {
    state.is_some_and(|s| matches!(s.get(), PlayState::Exploring | PlayState::InCombat))
}

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Tick {
    Intents,
    Heroes,
    Builds,
    Enemies,
    Impacts,
    Progress,
}

pub struct GamePlugin;
impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        // Um engasgo longo vira câmera lenta curta, não uma rajada de passos.
        app.insert_resource(settings::Settings::load())
            .insert_resource(campaign::Progress::load())
            .add_systems(
                Update,
                (
                    campaign::script::tell.run_if(simulating),
                    campaign::autosave,
                ),
            );
        app.world_mut()
            .get_resource_or_init::<Time<Virtual>>()
            .set_max_delta(std::time::Duration::from_millis(60));
        app.add_plugins((
            lang::plugin,
            SimulationPlugin,
            intent::ControlsPlugin,
            camera::CameraPlugin,
            display::DisplayPlugin,
            visuals::VisualPlugin,
            prologue::view::PrologueView,
            sound::SoundPlugin,
            voice::plugin,
            ui::InterfacePlugin,
        ));
    }
}

/// Só o que `SpatialQuery` precisa do Avian. Sem corpos dinâmicos, o
/// resolvedor, as fases de contato e as juntas seriam trabalho perdido.
struct ColliderQueries;
impl PluginGroup for ColliderQueries {
    fn build(self) -> bevy::app::PluginGroupBuilder {
        use avian3d::{
            collider_tree::ColliderTreePlugin, prelude::*, schedule::PhysicsSchedulePlugin,
        };
        bevy::app::PluginGroupBuilder::start::<Self>()
            .add(PhysicsSchedulePlugin::new(FixedPostUpdate))
            .add(ColliderHierarchyPlugin)
            .add(ColliderTransformPlugin::new(FixedPostUpdate))
            .add(ColliderBackendPlugin::<Collider>::new(FixedPostUpdate))
            .add(ColliderTreePlugin::<Collider>::default())
            .add(PhysicsTransformPlugin::new(FixedPostUpdate))
    }
}

/// Mantém a simulação executável sem janela, GPU ou dispositivos de entrada.
struct SimulationPlugin;
impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        use Tick::*;
        app.init_state::<GameState>()
            .add_sub_state::<PlayState>()
            .insert_resource(Time::<Fixed>::from_hz(60.0))
            .init_resource::<settings::Settings>()
            .init_resource::<intent::ControlMode>()
            .init_resource::<intent::Chosen>()
            .init_resource::<persistence::Loadout>()
            .configure_sets(
                FixedUpdate,
                (Intents, Heroes, Builds, Enemies, Impacts, Progress)
                    .chain()
                    .run_if(simulating),
            )
            .add_plugins((
                ColliderQueries,
                |app: &mut App| {
                    use avian3d::dynamics::solver::schedule::SolverSystems;
                    use avian3d::{collision::broad_phase::BroadPhaseSystems, prelude::*};
                    app.configure_sets(
                        PhysicsSchedule,
                        (
                            BroadPhaseSystems::Last.in_set(PhysicsStepSystems::BroadPhase),
                            SolverSystems::Finalize.in_set(PhysicsStepSystems::Solver),
                        ),
                    );
                },
                tutorial::TutorialPlugin,
                heroes::HeroesPlugin,
                constructs::ConstructsPlugin,
                enemies::EnemiesPlugin,
                bosses::plugin,
                hazards::HazardPlugin,
                combat::CombatPlugin,
                campaign::CampaignPlugin,
            ));
    }
}

fn ground(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}

fn decay(value: &mut f32, delta: f32) {
    *value = (*value - delta).max(0.);
}

#[cfg(test)]
mod tests;
