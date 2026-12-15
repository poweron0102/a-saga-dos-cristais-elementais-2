use bevy::{app::AppExit, prelude::*};

/// Estados principais do jogo.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    MainMenu,
    Playing,
}

/// Plugin principal de gameplay e fluxo de telas.
pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>()
            .add_systems(Startup, setup_camera)
            .add_systems(OnEnter(GameState::MainMenu), setup_main_menu)
            .add_systems(
                Update,
                (animate_crystals, handle_menu_input).run_if(in_state(GameState::MainMenu)),
            )
            .add_systems(OnEnter(GameState::Playing), setup_playing_scene)
            .add_systems(
                Update,
                handle_playing_input.run_if(in_state(GameState::Playing)),
            );
    }
}

#[derive(Component)]
struct ElementalCrystal {
    orbit_radius: f32,
    orbit_speed: f32,
    phase: f32,
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn setup_main_menu(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Quatro cristais elementais orbitando na tela inicial (Fogo, Água, Terra, Ar)
    let crystal_mesh = meshes.add(Rhombus::new(26.0, 44.0));
    let crystals = [
        (Color::srgb(0.95, 0.32, 0.20), 0.0),                        // Fogo
        (Color::srgb(0.20, 0.65, 0.98), std::f32::consts::FRAC_PI_2), // Água
        (Color::srgb(0.32, 0.80, 0.42), std::f32::consts::PI),        // Terra
        (Color::srgb(0.86, 0.90, 1.00), 3.0 * std::f32::consts::FRAC_PI_2), // Ar
    ];

    for (color, phase) in crystals {
        commands.spawn((
            DespawnOnExit(GameState::MainMenu),
            Mesh2d(crystal_mesh.clone()),
            MeshMaterial2d(materials.add(color)),
            Transform::from_xyz(phase.cos() * 140.0, phase.sin() * 140.0 - 40.0, 0.0),
            ElementalCrystal {
                orbit_radius: 140.0,
                orbit_speed: 0.75,
                phase,
            },
        ));
    }

    // Interface do menu inicial
    commands.spawn((
        DespawnOnExit(GameState::MainMenu),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            padding: UiRect::all(Val::Px(48.0)),
            ..default()
        },
        children![
            (
                Text::new("A Saga dos Cristais Elementais 2"),
                TextFont::from_font_size(FontSize::Px(42.0)),
                TextColor(Color::srgb(0.92, 0.96, 1.0)),
            ),
            (
                Text::new("ENTER / ESPACO: Iniciar   |   ESC: Sair"),
                TextFont::from_font_size(FontSize::Px(20.0)),
                TextColor(Color::srgb(0.68, 0.76, 0.88)),
            ),
        ],
    ));
}

fn animate_crystals(time: Res<Time>, mut query: Query<(&ElementalCrystal, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (crystal, mut transform) in &mut query {
        let angle = crystal.phase + t * crystal.orbit_speed;
        transform.translation.x = angle.cos() * crystal.orbit_radius;
        transform.translation.y = angle.sin() * crystal.orbit_radius - 40.0;
        transform.rotation = Quat::from_rotation_z((t * 1.4 + crystal.phase).sin() * 0.18);
    }
}

fn handle_menu_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut app_exit: MessageWriter<AppExit>,
) {
    if keyboard.just_pressed(KeyCode::Enter) || keyboard.just_pressed(KeyCode::Space) {
        next_state.set(GameState::Playing);
    } else if keyboard.just_pressed(KeyCode::Escape) {
        app_exit.write(AppExit::Success);
    }
}

fn setup_playing_scene(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(GameState::Playing),
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(16.0),
            ..default()
        },
        children![
            (
                Text::new("Cena de Gameplay (placeholder)"),
                TextFont::from_font_size(FontSize::Px(32.0)),
                TextColor(Color::srgb(0.92, 0.96, 1.0)),
            ),
            (
                Text::new("Pressione ESC para voltar ao menu inicial"),
                TextFont::from_font_size(FontSize::Px(18.0)),
                TextColor(Color::srgb(0.68, 0.76, 0.88)),
            ),
        ],
    ));
}

fn handle_playing_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_state.set(GameState::MainMenu);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    #[test]
    fn game_state_starts_in_main_menu_and_transitions() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<GameState>();

        app.update();
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::MainMenu);

        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Playing);
        app.update();
        assert_eq!(*app.world().resource::<State<GameState>>().get(), GameState::Playing);
    }
}
