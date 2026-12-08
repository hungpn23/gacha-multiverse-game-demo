use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button, observe},
};

use super::{
    GameState,
    high_score::{HighScoreResult, update_high_score},
    score::Score,
};

// Board 18: both screens start a fresh or reset run through the same action.
pub(super) fn show_menu(mut commands: Commands) {
    show_screen(
        &mut commands,
        GameState::Menu,
        "CROSSY RUN",
        "",
        "START GAME",
    );
}

pub(super) fn show_game_over(mut commands: Commands, score: Res<Score>) {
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

pub(super) fn start_with_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Playing);
    }
}

pub(super) fn restart(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::KeyR) || keys.just_pressed(KeyCode::Enter) {
        next_state.set(GameState::Playing);
    }
}
