use bevy::prelude::*;

use crate::{game::GameCommand, player::Player};

pub(super) fn print_player_position(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player_components: Single<(&Player, &Transform)>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        let (player, transform) = player_components.into_inner();

        info!(
            "Vị trí trong không gian: ({}, {}, {}) | Hướng nhảy chờ: {:?}",
            transform.translation.x, transform.translation.y, transform.translation.z, player.pending_movement_dir
        );
    }
}

pub(super) fn write_end_cmd(keyboard_input: Res<ButtonInput<KeyCode>>, mut msg_writer: MessageWriter<GameCommand>) {
    keyboard_input
        .just_pressed(KeyCode::KeyK)
        .then(|| msg_writer.write(GameCommand::End));
}
