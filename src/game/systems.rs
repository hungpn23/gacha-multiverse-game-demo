use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{
    game::{
        GameCommand, GameState,
        config::DROWN_CENTER_Y,
        types::{LogFilter, VehicleFilter},
    },
    player::{PLAYER_SIZE, Player},
    world::{BlockedCells, Log, PLAYABLE_HALF_WIDTH, RowKind},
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
    vehicles: Query<(&GlobalTransform, &Aabb, &Visibility), VehicleFilter>,
    mut msg_writer: MessageWriter<GameCommand>,
) {
    let player_x = player_transf.translation.x;
    let rounded_player_z = player_transf.translation.z.round();
    let player_half_len = PLAYER_SIZE.x / 2.0;

    for (vehicle_transf, aabb, visibility) in vehicles {
        if visibility == Visibility::Hidden {
            continue;
        }

        let vehicle_transl = vehicle_transf.translation();
        let is_collide = (player_x - vehicle_transl.x).abs() <= player_half_len + aabb.half_extents.x;
        let is_same_z = rounded_player_z == vehicle_transl.z;

        if is_same_z && is_collide {
            Player::flatten(&mut player_transf);
            msg_writer.write(GameCommand::End);
        }
    }
}

pub(super) fn handle_log_collision(
    time: Res<Time>,
    blocked_cells: Res<BlockedCells>,
    mut msg_writer: MessageWriter<GameCommand>,
    player_components: Single<(&mut Player, &mut Transform)>,
    rows: Query<(Entity, &RowKind, &Transform), Without<Player>>,
    logs: Query<(Entity, &Log, &Transform, &ChildOf), LogFilter>,
) {
    let (mut player, mut player_transf) = player_components.into_inner();
    if !player.just_landed && player.riding_log.is_none() {
        return;
    }

    let rounded_player_z = player_transf.translation.z.round();

    let landed_row = rows
        .iter()
        .find(|(_, _, transf)| transf.translation.z == rounded_player_z);

    let (river, river_transf) = match landed_row {
        Some((entity, RowKind::River, transf)) => (entity, transf),
        _ => {
            if player.just_landed && landed_row.is_some() {
                player_transf.translation.x = player_transf.translation.x.round();
            }

            player.riding_log = None;
            return;
        }
    };

    if let Some(riding_log) = player.riding_log
        && let Ok((_, log, _, child_of)) = logs.get(riding_log)
        && child_of.parent() == river
    {
        let next_x = (player_transf.translation.x + log.speed * time.delta_secs())
            .clamp(-PLAYABLE_HALF_WIDTH, PLAYABLE_HALF_WIDTH);
        let next_cell = IVec2::new(next_x.round() as i32, rounded_player_z as i32);

        if !blocked_cells.blocked_at(next_cell) {
            player_transf.translation.x = next_x;
        }
    }

    for (log_entity, _, log_transf, child_of) in &logs {
        let log_transl = river_transf.transform_point(log_transf.translation);
        let log_half_len = log_transf.scale.x / 2.0;
        let is_on_log = (player_transf.translation.x - log_transl.x).abs() <= log_half_len;

        if child_of.parent() == river && is_on_log {
            player.riding_log = Some(log_entity);
            player_transf.translation.y = log_transl.y + (log_transf.scale.y + PLAYER_SIZE.y) / 2.0;
            return;
        }
    }

    player.riding_log = None;
    player_transf.translation.y = DROWN_CENTER_Y;
    msg_writer.write(GameCommand::End);
}
