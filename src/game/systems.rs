use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{
    game::{
        GameCommand, GameState,
        types::{LogFilter, VehicleFilter},
    },
    player::{PLAYER_SIZE, Player},
    world::{LOG_SIZE, LOG_SPEED, is_test_river_row},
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
    mut player_transf: Single<&mut Transform, With<Player>>,
    vehicles: Query<(&Transform, &Aabb, &Visibility), VehicleFilter>,
    mut msg_writer: MessageWriter<GameCommand>,
) {
    let player_x = player_transf.translation.x;
    let rounded_player_z = player_transf.translation.z.round();
    let player_half_len = PLAYER_SIZE.x / 2.0;

    for (vehicle_transf, aabb, visibility) in vehicles {
        if visibility == Visibility::Hidden {
            continue;
        }

        let vehicle_x = vehicle_transf.translation.x;
        let is_collide = (player_x - vehicle_x).abs() <= player_half_len + aabb.half_extents.x;
        let is_same_z = rounded_player_z == vehicle_transf.translation.z;

        if is_same_z && is_collide {
            Player::flatten(&mut player_transf);
            msg_writer.write(GameCommand::End);
        }
    }
}

pub(super) fn handle_log_collision(
    time: Res<Time>,
    player_components: Single<(&mut Player, &mut Transform)>,
    logs: Query<(Entity, &Transform), LogFilter>,
    mut msg_writer: MessageWriter<GameCommand>,
) {
    let (mut player, mut player_transf) = player_components.into_inner();
    if !player.just_landed && player.riding_log.is_none() {
        return;
    }

    if player.riding_log.is_some() {
        let next_transl = player_transf.translation + time.delta_secs() * LOG_SPEED;

        if !Player::is_blocked(next_transl) {
            player_transf.translation.x = next_transl.x;
        }
    }

    let player_transl = player_transf.translation;
    let log_half_len = LOG_SIZE.x / 2.0;

    for (log_entity, log_transf) in logs {
        let log_transl = log_transf.translation;
        let is_same_row = player_transl.z == log_transl.z;
        let is_on_log = (player_transl.x - log_transl.x).abs() <= log_half_len;
        if is_same_row && is_on_log {
            player.riding_log = Some(log_entity);
            if player.just_landed {
                player_transf.translation.y = (player_transl.y + LOG_SIZE.y).min(0.9);
            }

            return;
        }
    }

    player.riding_log = None;

    if is_test_river_row(player_transl.z) {
        Player::sink(&mut player_transf);
        msg_writer.write(GameCommand::End);
    }
}
