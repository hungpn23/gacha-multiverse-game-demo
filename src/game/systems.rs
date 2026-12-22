use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{
    game::{GameCommand, GameState, types::VehicleFilter, utils::has_vehicle_collision},
    player::Player,
};

pub(super) fn write_start_cmd(keyboard_input: Res<ButtonInput<KeyCode>>, mut msg_writer: MessageWriter<GameCommand>) {
    if keyboard_input.just_pressed(KeyCode::Enter) {
        msg_writer.write(GameCommand::Start);
    }
}

pub(super) fn write_retry_cmd(keyboard_input: Res<ButtonInput<KeyCode>>, mut msg_writer: MessageWriter<GameCommand>) {
    if keyboard_input.any_just_pressed([KeyCode::KeyR, KeyCode::Enter]) {
        msg_writer.write(GameCommand::Retry);
    }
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
    let rounded_player_z = player_transform.translation.z.round();

    for (vehicle_transform, aabb) in vehicles.iter() {
        if vehicle_transform.translation.z.round() == rounded_player_z
            && has_vehicle_collision(
                player_transform.translation.x,
                vehicle_transform.translation.x,
                aabb.half_extents.x,
            )
        {
            Player::flatten(&mut player_transform);
            msg_writer.write(GameCommand::End);
        }
    }
}
