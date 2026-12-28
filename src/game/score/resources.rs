use bevy::prelude::*;

use crate::player::Player;

#[derive(Default, Resource)]
pub(in crate::game) struct Score(pub(in crate::game) i32);

impl Score {
    pub(in crate::game) fn reset(mut score: ResMut<Self>) {
        *score = Self::default();
    }

    pub(in crate::game) fn update(mut score: ResMut<Self>, player_components: Single<(&Player, &Transform)>) {
        let (player, player_transf) = player_components.into_inner();
        let landed_score = (-player_transf.translation.z).round() as i32;

        if player.just_landed && landed_score > score.0 {
            score.0 = landed_score;
        }
    }
}
