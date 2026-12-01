use bevy::{camera::CameraUpdateSystems, prelude::*, transform::TransformSystems};

use crate::player::{Player, move_player};

pub struct GamePlugin;

#[derive(Default, Resource)]
struct Score(i32);

#[derive(Component)]
struct ScoreLabel;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub(crate) enum GameState {
    #[default]
    Playing,
    GameOver,
}

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.init_resource::<Score>();
        app.add_systems(Startup, show_score);
        let update_score = update_score.after(move_player);
        app.add_systems(Update, update_score.run_if(in_state(GameState::Playing)));
        app.add_systems(OnEnter(GameState::GameOver), show_game_over);
        app.add_systems(OnExit(GameState::GameOver), reset_score);
        app.add_systems(Update, restart.run_if(in_state(GameState::GameOver)));
        let check = check_left_behind.after(TransformSystems::Propagate);
        let check = check.after(CameraUpdateSystems);
        app.add_systems(PostUpdate, check.run_if(in_state(GameState::Playing)));
    }
}

// Board 12: score only increases when the player reaches a new furthest row.
fn show_score(mut commands: Commands) {
    commands.spawn((
        ScoreLabel,
        Text::new("0"),
        TextFont {
            font_size: FontSize::Px(48.0),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: px(20),
            left: px(24),
            ..default()
        },
    ));
}

#[rustfmt::skip]
fn update_score(
    player: Single<&Player>,
    mut score: ResMut<Score>,
    mut label: Single<&mut Text, With<ScoreLabel>>,
) {
    let row = -player.grid_position.y;
    if row <= score.0 { return; }
    score.0 = row;
    label.0 = row.to_string();
}

fn reset_score(mut score: ResMut<Score>, mut label: Single<&mut Text, With<ScoreLabel>>) {
    score.0 = 0;
    label.0 = "0".to_string();
}

fn check_left_behind(
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    player: Single<(&Player, &GlobalTransform, &mut Transform)>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let (camera, camera_transform) = *camera;
    let (player, player_global, mut player_transform) = player.into_inner();
    let Some(viewport) = camera.logical_viewport_rect() else {
        return;
    };
    let Ok(position) = camera.world_to_viewport(camera_transform, player_global.translation())
    else {
        return;
    };
    if position.y > viewport.max.y {
        next_state.set(GameState::GameOver);
    }
    // Board 16: drifting past either side of the screen ends the run.
    if player.riding.is_some() && (position.x < viewport.min.x || position.x > viewport.max.x) {
        player_transform.translation.y = -0.25;
        player_transform.scale = Vec3::new(1.1, 0.4, 1.1);
        next_state.set(GameState::GameOver);
    }
}

fn show_game_over(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(GameState::GameOver),
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        children![(
            Text::new("GAME OVER\nPress R to restart"),
            TextFont {
                font_size: FontSize::Px(40.0),
                ..default()
            },
            TextLayout::justify(Justify::Center),
        )],
    ));
}

fn restart(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::KeyR) {
        next_state.set(GameState::Playing);
    }
}
