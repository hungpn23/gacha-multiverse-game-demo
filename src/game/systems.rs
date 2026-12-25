use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{
    game::{GameCommand, GameState, types::VehicleFilter},
    player::{PLAYER_SIZE, Player},
    world::{LOG_SIZE, LOG_SPEED, Log, TILE_SIZE, is_test_river_row},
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
    vehicles: Query<(&Transform, &Aabb, &Visibility), VehicleFilter>,
    mut msg_writer: MessageWriter<GameCommand>,
) {
    let player_x = player_transform.translation.x;
    let rounded_player_z = player_transform.translation.z.round();
    let player_half_len = PLAYER_SIZE.x / 2.0;

    for (vehicle_transform, aabb, visibility) in vehicles {
        if visibility == Visibility::Hidden {
            continue;
        }

        let vehicle_x = vehicle_transform.translation.x;
        let is_collide = (player_x - vehicle_x).abs() <= player_half_len + aabb.half_extents.x;
        let is_same_z = rounded_player_z == vehicle_transform.translation.z;

        if is_same_z && is_collide {
            Player::flatten(&mut player_transform);
            msg_writer.write(GameCommand::End);
        }
    }
}

pub(super) fn handle_log_collision(
    time: Res<Time>,
    player_components: Single<(&mut Player, &mut Transform)>,
    logs: Query<(Entity, &Transform), (With<Log>, Without<Player>)>,
    mut msg_writer: MessageWriter<GameCommand>,
) {
    let (mut player, mut player_transform) = player_components.into_inner();
    let player_x = player_transform.translation.x;
    let player_z = player_transform.translation.z;

    if let Some(riding_log) = player.riding_log
        && let Ok((_log_entity, log_transform)) = logs.get(riding_log)
    {
        let log_distance = time.delta_secs() * LOG_SPEED;
        let log_x = log_transform.translation.x;

        let next_player_x = player_x + log_distance;
        let is_collide = (next_player_x - log_x).abs() <= LOG_SIZE.x / 2.0;

        if is_collide {
            player_transform.translation.x = next_player_x;
            return;
        }
    }

    player.riding_log = None;

    if player.just_landed {
        for (log_entity, log_transform) in logs {
            let log_x = log_transform.translation.x;
            let log_half_len = LOG_SIZE.x / 2.0;

            let is_same_z = player_z == log_transform.translation.z;
            let is_collide = (player_x - log_x).abs() <= log_half_len;
            if is_same_z && is_collide {
                player.riding_log = Some(log_entity);
                player_transform.translation.y = (player_transform.translation.y + LOG_SIZE.y).min(0.9);
                return;
            }
        }

        if is_test_river_row(player_z / TILE_SIZE) {
            Player::sink(&mut player_transform);
            msg_writer.write(GameCommand::End);
        }
    }
}
