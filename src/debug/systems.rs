use bevy::prelude::*;

use crate::player;

pub(super) fn print_player_position(
    player_transform: Single<&Transform, With<player::Player>>,
    keyboard_inputs: Res<ButtonInput<KeyCode>>,
) {
    let player_translation = player_transform.translation;

    info!(
        "Vị trí trong không gian: ({}, {}, {})",
        player_translation.x, player_translation.y, player_translation.z
    );
}
