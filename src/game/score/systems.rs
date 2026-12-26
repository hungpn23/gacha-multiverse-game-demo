use bevy::prelude::*;

use super::{
    components::ScoreLabel,
    config::{SCORE_HUD_FONT_SIZE_PX, SCORE_HUD_LEFT_PX, SCORE_HUD_TOP_PX},
    resources::Score,
};
use crate::{
    game::{
        GameState,
        config::{HUD_TEXT_COLOR, HUD_TEXT_SHADOW},
    },
    player::Player,
};

pub(in crate::game) fn setup_score(mut commands: Commands, mut score: ResMut<Score>) {
    *score = Score::default();

    commands.spawn((
        ScoreLabel,
        DespawnOnExit(GameState::Playing),
        Text::new(score.0.to_string()),
        TextColor(HUD_TEXT_COLOR),
        HUD_TEXT_SHADOW,
        TextFont {
            font_size: FontSize::Px(SCORE_HUD_FONT_SIZE_PX),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: px(SCORE_HUD_TOP_PX),
            left: px(SCORE_HUD_LEFT_PX),
            ..default()
        },
    ));
}

pub(in crate::game) fn update_score(
    mut score: ResMut<Score>,
    player_components: Single<(&Player, &Transform)>,
    mut label: Single<&mut Text, With<ScoreLabel>>,
) {
    let (player, player_transf) = player_components.into_inner();
    let rounded_player_z = (-player_transf.translation.z).round() as i32;

    if player.just_landed && rounded_player_z > score.0 {
        score.0 = rounded_player_z;
        label.0 = rounded_player_z.to_string();
    }
}
