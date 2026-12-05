use bevy::prelude::*;

use crate::player::Player;

#[derive(Default, Resource)]
pub struct Score(pub i32);

#[derive(Component)]
pub struct ScoreLabel;

pub fn spawn_score_hud(mut commands: Commands) {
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

pub fn show_score_hud(mut label: Single<&mut Visibility, With<ScoreLabel>>) {
    **label = Visibility::Inherited;
}

pub fn hide_score_hud(mut label: Single<&mut Visibility, With<ScoreLabel>>) {
    **label = Visibility::Hidden;
}

pub fn update_score(
    player: Single<&Player>,
    mut score: ResMut<Score>,
    mut label: Single<&mut Text, With<ScoreLabel>>,
) {
    let progress_rows = -player.position.z;

    if progress_rows <= score.0 {
        return;
    }

    score.0 = progress_rows;
    label.0 = progress_rows.to_string();
}

pub fn reset_score(mut score: ResMut<Score>, mut label: Single<&mut Text, With<ScoreLabel>>) {
    score.0 = 0;
    label.0 = "0".to_string();
}
