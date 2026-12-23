use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{
    game::{GameCommand, GameState, types::VehicleFilter},
    player::{PLAYER_SIZE, Player},
};

pub(super) fn write_start_cmd(keyboard_input: Res<ButtonInput<KeyCode>>, mut msg_writer: MessageWriter<GameCommand>) {
    keyboard_input
        .just_pressed(KeyCode::Enter)
        .then(|| msg_writer.write(GameCommand::Start));
}

pub(super) fn write_retry_cmd(keyboard_input: Res<ButtonInput<KeyCode>>, mut msg_writer: MessageWriter<GameCommand>) {
    keyboard_input
        .any_just_pressed([KeyCode::KeyR, KeyCode::Enter])
        .then(|| msg_writer.write(GameCommand::Retry));
}

pub(super) fn handle_game_cmd(
    mut msg_reader: MessageReader<GameCommand>,
    game_state: Res<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    let mut target_game_state = None;

    for cmd in msg_reader.read() {
        if target_game_state.is_some() {
            continue;
        }

        target_game_state = match (game_state.get(), cmd) {
            (GameState::Menu, GameCommand::Start) => Some(GameState::Playing),
            (GameState::Playing, GameCommand::End) => Some(GameState::GameOver),
            (GameState::GameOver, GameCommand::Retry) => Some(GameState::Playing),
            _ => None,
        };
    }

    if let Some(target_game_state) = target_game_state {
        next_game_state.set(target_game_state);
    }
}

pub(super) fn handle_vehicle_collision(
    mut player_transform: Single<&mut Transform, With<Player>>,
    vehicles: Query<(&Transform, &Aabb), VehicleFilter>,
    mut msg_writer: MessageWriter<GameCommand>,
) {
    let player_x = player_transform.translation.x;
    let rounded_player_z = player_transform.translation.z.round();
    let player_half_len = PLAYER_SIZE.x / 2.0;

    for (vehicle_transform, aabb) in vehicles {
        let vehicle_x = vehicle_transform.translation.x;
        let is_collide = (player_x - vehicle_x).abs() <= player_half_len + aabb.half_extents.x;
        let is_same_z = rounded_player_z == vehicle_transform.translation.z;

        if is_same_z && is_collide {
            Player::flatten(&mut player_transform);
            msg_writer.write(GameCommand::End);
        }
    }
}
