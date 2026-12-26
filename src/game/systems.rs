use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{
    audio::Sfx,
    game::{
        EndReason, GameCommand, GameState,
        config::DROWN_CENTER_Y,
        types::{LogFilter, VehicleFilter},
    },
    player::{PLAYER_SIZE, Player},
    world::{BlockedCells, Car, Log, PLAYABLE_HALF_WIDTH, RowKind},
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
    mut game_cmd_reader: MessageReader<GameCommand>,
    game_state: Res<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut sfx_writer: MessageWriter<Sfx>,
) {
    let transition = game_cmd_reader.read().find_map(|cmd| match (game_state.get(), cmd) {
        (GameState::Menu, GameCommand::Start) | (GameState::GameOver, GameCommand::Retry) => {
            Some((GameState::Playing, Some(Sfx::Click)))
        }
        (GameState::Playing, GameCommand::End(reason)) => Some((GameState::GameOver, reason.sfx())),
        _ => None,
    });

    game_cmd_reader.clear();

    if let Some((target_game_state, sound)) = transition {
        next_game_state.set(target_game_state);

        if let Some(sound) = sound {
            sfx_writer.write(sound);
        }
    }
}

pub(super) fn handle_vehicle_collision(
    mut msg_writer: MessageWriter<GameCommand>,
    mut sfx_writer: MessageWriter<Sfx>,
    mut player_transf: Single<&mut Transform, With<Player>>,
    mut vehicles: Query<(&GlobalTransform, &Aabb, &Visibility, Option<&mut Car>), VehicleFilter>,
) {
    let player_x = player_transf.translation.x;
    let rounded_player_z = player_transf.translation.z.round();
    let player_half_len = PLAYER_SIZE.x / 2.0;

    for (vehicle_transf, aabb, visibility, car) in &mut vehicles {
        let vehicle_transl = vehicle_transf.translation();
        let horn_distance = player_x - vehicle_transl.x;
        let collision_distance = player_half_len + aabb.half_extents.x;

        if *visibility != Visibility::Hidden && rounded_player_z == vehicle_transl.z {
            if horn_distance.abs() <= collision_distance {
                Player::flatten(&mut player_transf);
                msg_writer.write(GameCommand::End(EndReason::Vehicle));
            } else if let Some(mut car) = car
                && car.try_horn(horn_distance)
            {
                sfx_writer.write(Sfx::Horn);
            }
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
    msg_writer.write(GameCommand::End(EndReason::Water));
}
