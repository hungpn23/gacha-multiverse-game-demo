use std::{fs, io::ErrorKind};

use bevy::{
    camera::CameraUpdateSystems,
    prelude::*,
    transform::TransformSystems,
    ui_widgets::{Activate, Button, observe},
};

use crate::player::{Player, move_player};

pub struct GamePlugin;

const HIGH_SCORE_FILE: &str = "highscore.txt";
const HIGH_SCORE_TEMP_FILE: &str = "highscore.tmp";

#[derive(Default, Resource)]
struct Score(i32);

#[derive(Component)]
struct ScoreLabel;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.init_resource::<Score>();
        app.add_systems(Startup, show_score);
        app.add_systems(OnEnter(GameState::Menu), show_menu);
        app.add_systems(
            Update,
            start_with_keyboard.run_if(in_state(GameState::Menu)),
        );
        app.add_systems(OnEnter(GameState::Playing), show_score_hud);
        app.add_systems(OnExit(GameState::Playing), hide_score_hud);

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
        Visibility::Hidden,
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

fn show_score_hud(mut label: Single<&mut Visibility, With<ScoreLabel>>) {
    **label = Visibility::Inherited;
}

fn hide_score_hud(mut label: Single<&mut Visibility, With<ScoreLabel>>) {
    **label = Visibility::Hidden;
}

fn update_score(
    player: Single<&Player>,
    mut score: ResMut<Score>,
    mut label: Single<&mut Text, With<ScoreLabel>>,
) {
    let progress_rows = -player.grid_position.y;

    if progress_rows <= score.0 {
        return;
    }

    score.0 = progress_rows;
    label.0 = progress_rows.to_string();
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
    if player.riding_log_entity.is_some()
        && (position.x < viewport.min.x || position.x > viewport.max.x)
    {
        player_transform.translation.y = -0.25;
        player_transform.scale = Vec3::new(1.1, 0.4, 1.1);
        next_state.set(GameState::GameOver);
    }
}

// Board 18: both screens start a fresh or reset run through the same action.
fn show_menu(mut commands: Commands) {
    show_screen(
        &mut commands,
        GameState::Menu,
        "CROSSY RUN",
        "",
        "START GAME",
    );
}

fn show_game_over(mut commands: Commands, score: Res<Score>) {
    let result = update_high_score(score.0);
    let best = format_high_score_result(result);
    let detail = format!("Score: {}\n{}", score.0, best);

    show_screen(
        &mut commands,
        GameState::GameOver,
        "GAME OVER",
        &detail,
        "PLAY AGAIN",
    );
}

enum HighScoreResult {
    Available(u32),
    Unavailable,
    NotSaved(u32),
}

// Board 19: keep the old record intact if reading or writing fails.
fn update_high_score(score: i32) -> HighScoreResult {
    let best = match fs::read_to_string(HIGH_SCORE_FILE) {
        Ok(contents) => {
            let contents = contents.trim();
            let parsed = contents.parse::<u32>();

            match parsed {
                Ok(best) => best,
                Err(error) => {
                    error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
                    return HighScoreResult::Unavailable;
                }
            }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => 0,
        Err(error) => {
            error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
            return HighScoreResult::Unavailable;
        }
    };

    let score = score as u32;

    if score <= best {
        return HighScoreResult::Available(best);
    }

    if let Err(error) = fs::write(HIGH_SCORE_TEMP_FILE, score.to_string()) {
        error!("Cannot save high score to {HIGH_SCORE_TEMP_FILE}: {error}");
        return HighScoreResult::NotSaved(score);
    }

    if let Err(error) = fs::rename(HIGH_SCORE_TEMP_FILE, HIGH_SCORE_FILE) {
        error!("Cannot replace {HIGH_SCORE_FILE}: {error}");
        return HighScoreResult::NotSaved(score);
    }

    HighScoreResult::Available(score)
}

fn format_high_score_result(result: HighScoreResult) -> String {
    match result {
        HighScoreResult::Available(best) => format!("Best: {best}"),
        HighScoreResult::Unavailable => "Best: unavailable".to_string(),
        HighScoreResult::NotSaved(score) => format!("Best: {score} (not saved)"),
    }
}

fn show_screen(commands: &mut Commands, state: GameState, title: &str, detail: &str, button: &str) {
    commands.spawn((
        DespawnOnExit(state),
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(20),
            ..default()
        },
        BackgroundColor(Color::srgba(0.03, 0.07, 0.12, 0.85)),
        children![
            (
                Text::new(title),
                TextFont {
                    font_size: FontSize::Px(52.0),
                    ..default()
                }
            ),
            (
                Text::new(detail),
                TextFont {
                    font_size: FontSize::Px(32.0),
                    ..default()
                }
            ),
            (
                Button,
                Node {
                    width: px(240),
                    height: px(65),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.21, 0.58, 0.33)),
                children![(
                    Text::new(button),
                    TextFont {
                        font_size: FontSize::Px(28.0),
                        ..default()
                    }
                )],
                observe(start_game),
            ),
            (
                Text::new("Press Enter"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                }
            ),
        ],
    ));
}

fn start_game(_activate: On<Activate>, mut next_state: ResMut<NextState<GameState>>) {
    next_state.set(GameState::Playing);
}

fn start_with_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Playing);
    }
}

fn restart(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::KeyR) || keys.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Playing);
    }
}
