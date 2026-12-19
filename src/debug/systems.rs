use bevy::prelude::*;

use crate::player;

pub(super) fn print_player_position(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player_components: Single<(&player::Player, &Transform), With<player::Player>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        let (player, transform) = player_components.into_inner();

        info!(
            "Vị trí trong không gian: ({}, {}, {}) | Hướng nhảy chờ: {:?}",
            transform.translation.x,
            transform.translation.y,
            transform.translation.z,
            player.pending_movement_direction
        );
    }
}
