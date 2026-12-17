use bevy::prelude::*;

use crate::player;

pub(super) fn print_player_position(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player_transform: Single<&Transform, With<player::Player>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        let player_translation = player_transform.translation;

        info!(
            "Vị trí trong không gian: ({}, {}, {})",
            player_translation.x, player_translation.y, player_translation.z
        );
    }
}
