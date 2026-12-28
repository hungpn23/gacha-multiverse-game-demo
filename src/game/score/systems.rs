use bevy::prelude::*;

use super::{
    components::ScoreLabel,
    config::{SCORE_HUD_FONT_SIZE_PX, SCORE_HUD_LEFT_PX, SCORE_HUD_TOP_PX},
    resources::Score,
};
use crate::game::{
    GameState,
    config::{HUD_TEXT_COLOR, HUD_TEXT_SHADOW},
};

pub(in crate::game) fn spawn_score_hud(mut commands: Commands) {
    commands.spawn((
        ScoreLabel,
        DespawnOnExit(GameState::Playing),
        Text::default(),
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

pub(in crate::game) fn sync_score_hud(score: Res<Score>, mut labels: Query<&mut Text, With<ScoreLabel>>) {
    for mut text in &mut labels {
        if score.is_changed() || text.is_added() {
            text.0 = score.0.to_string();
        }
    }
}
