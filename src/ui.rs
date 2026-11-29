use bevy::prelude::{
    BackgroundColor, Color, Commands, Component, Node, PositionType, Query, Res, Single, Text,
    UiRect, Val, With,
};

use crate::coin::Score;
use crate::player::{PLAYER_STARTING_HEALTH, Player, PlayerHealth};

// Task: collect_score_021; Subtasks: collect_score_021_04.
#[derive(Component)]
pub(crate) struct ScoreDisplay;

// Task: player_damage_020; Subtasks: player_damage_020_03.
#[derive(Component)]
pub(crate) struct HealthDisplay;

// Task: collect_score_021; Subtasks: collect_score_021_04.
pub(crate) fn setup_hud(mut commands: Commands, score: Res<Score>) {
    commands.spawn((
        Text::new(format!("Score: {}", score.points)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.0),
            top: Val::Px(20.0),
            ..Default::default()
        },
        ScoreDisplay,
    ));

    // Task: player_damage_020; Subtasks: player_damage_020_01, player_damage_020_03.
    commands.spawn((
        Text::new(format!("Health: {PLAYER_STARTING_HEALTH}")),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.0),
            top: Val::Px(50.0),
            ..Default::default()
        },
        HealthDisplay,
    ));

    // Hai nét chữ thập được căn giữa bằng cách lùi nửa chiều rộng và chiều cao.
    spawn_crosshair_line(&mut commands, 16.0, 2.0);
    spawn_crosshair_line(&mut commands, 2.0, 16.0);
}

// Task: player_damage_020; Subtasks: player_damage_020_03.
pub(crate) fn update_health_display(
    health: Single<&PlayerHealth, With<Player>>,
    mut displays: Query<&mut Text, With<HealthDisplay>>,
) {
    let displayed_health = if health.current == 0 {
        "Health: 0 - OUT OF HEALTH".to_string()
    } else {
        format!("Health: {}", health.current)
    };

    for mut display in &mut displays {
        if display.0 != displayed_health {
            display.0 = displayed_health.clone();
        }
    }
}

// Task: collect_score_021; Subtasks: collect_score_021_04.
fn spawn_crosshair_line(commands: &mut Commands, width: f32, height: f32) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Percent(50.0),
            width: Val::Px(width),
            height: Val::Px(height),
            margin: UiRect {
                left: Val::Px(-width / 2.0),
                top: Val::Px(-height / 2.0),
                ..Default::default()
            },
            ..Default::default()
        },
        BackgroundColor(Color::WHITE),
    ));
}

// Task: collect_score_021; Subtasks: collect_score_021_04.
pub(crate) fn update_score_display(
    score: Res<Score>,
    mut displays: Query<&mut Text, With<ScoreDisplay>>,
) {
    let displayed_score = format!("Score: {}", score.points);

    for mut display in &mut displays {
        // Chỉ đổi nội dung chữ khi điểm thay đổi.
        if display.0 != displayed_score {
            display.0 = displayed_score.clone();
        }
    }
}
