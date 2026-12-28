use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{
    audio::Sfx,
    game::{
        EndReason, GameCommand, GameState,
        landing::{find_player_row, handle_ground_landing},
        river::handle_river,
        types::{RiverLogs, VehicleFilter},
        vehicle::is_colliding,
    },
    player::Player,
    world::{BlockedCells, RoadVehicle, RowKind},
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
    mut commands: Commands,
    game_state: Res<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut game_cmds: ResMut<Messages<GameCommand>>,
    mut sfx_writer: MessageWriter<Sfx>,
) {
    if !matches!(*next_game_state, NextState::Unchanged) {
        game_cmds.clear();
        return;
    }

    let first_valid_cmd = game_cmds.drain().find(|cmd| cmd.is_valid_in(*game_state.get()));

    match first_valid_cmd {
        Some(GameCommand::Start | GameCommand::Retry) => {
            next_game_state.set(GameState::Playing);
            sfx_writer.write(Sfx::Click);
        }
        Some(GameCommand::End(reason)) => commands.trigger(reason),
        None => {}
    }
}

pub(super) fn end_run(
    reason: On<EndReason>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut sfx_writer: MessageWriter<Sfx>,
    mut players: Query<(&mut Player, &mut Transform)>,
) {
    if let Ok((mut player, mut transf)) = players.single_mut() {
        player.apply_end_pose(&mut transf, *reason);
    }

    sfx_writer.write(reason.sfx());
    next_game_state.set(GameState::GameOver);
}

pub(super) fn handle_vehicle_interactions(
    mut msg_writer: MessageWriter<GameCommand>,
    mut sfx_writer: MessageWriter<Sfx>,
    player_transf: Single<&Transform, With<Player>>,
    mut vehicles: Query<(&GlobalTransform, &Aabb, &Visibility, Option<&mut RoadVehicle>), VehicleFilter>,
) {
    let player_x = player_transf.translation.x;
    let rounded_player_z = player_transf.translation.z.round();

    for (vehicle_transf, vehicle_bounds, visibility, road_vehicle) in &mut vehicles {
        let vehicle_transl = vehicle_transf.translation();
        if *visibility == Visibility::Hidden || vehicle_transl.z != rounded_player_z {
            continue;
        }

        let delta_x_to_player = player_x - vehicle_transl.x;
        if is_colliding(delta_x_to_player, vehicle_bounds) {
            msg_writer.write(GameCommand::End(EndReason::Vehicle));
        } else if let Some(mut road_vehicle) = road_vehicle
            && road_vehicle.try_horn(delta_x_to_player)
        {
            sfx_writer.write(Sfx::Horn);
        }
    }
}

pub(super) fn handle_player_row(
    time: Res<Time>,
    blocked_cells: Res<BlockedCells>,
    msg_writer: MessageWriter<GameCommand>,
    player_components: Single<(&mut Player, &mut Transform)>,
    rows: Query<(Entity, &RowKind, &Transform), Without<Player>>,
    logs: RiverLogs,
) {
    let (mut player, mut player_transf) = player_components.into_inner();
    if !player.just_landed && player.riding_log.is_none() {
        return;
    }

    let Some((row, kind, row_transf)) = find_player_row(&rows, player_transf.translation.z) else {
        player.riding_log = None;
        return;
    };

    match kind {
        RowKind::Grass | RowKind::Road | RowKind::Rail => handle_ground_landing(&mut player, &mut player_transf),
        RowKind::River => handle_river(
            &mut player,
            &mut player_transf,
            (row, row_transf),
            logs,
            &blocked_cells,
            time.delta_secs(),
            msg_writer,
        ),
    }
}
