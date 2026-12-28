use bevy::{camera::primitives::Aabb, prelude::*};

use crate::{
    audio::Sfx,
    game::{
        EndReason, GameCommand, GameState,
        events::RunEnded,
        landing::{find_player_row, handle_ground_landing},
        river::handle_river,
        types::{RiverLogs, VehicleFilter},
        vehicle::is_colliding,
    },
    player::Player,
    world::{BlockedCells, RoadVehicle, RowKind},
};

pub(super) fn trigger_start_cmd(mut commands: Commands, keyboard_input: Res<ButtonInput<KeyCode>>) {
    if keyboard_input.just_pressed(KeyCode::Enter) {
        commands.trigger(GameCommand::Start);
    }
}

pub(super) fn trigger_retry_cmd(mut commands: Commands, keyboard_input: Res<ButtonInput<KeyCode>>) {
    if keyboard_input.any_just_pressed([KeyCode::KeyR, KeyCode::Enter]) {
        commands.trigger(GameCommand::Retry);
    }
}

pub(super) fn on_game_command(
    command: On<GameCommand>,
    mut commands: Commands,
    game_state: Res<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut sfx_writer: MessageWriter<Sfx>,
) {
    if !matches!(*next_game_state, NextState::Unchanged) || !command.is_valid_in(*game_state.get()) {
        return;
    }

    match *command {
        GameCommand::Start | GameCommand::Retry => {
            next_game_state.set(GameState::Playing);
            sfx_writer.write(Sfx::Click);
        }
        GameCommand::End(reason) => {
            next_game_state.set(GameState::GameOver);
            commands.trigger(RunEnded { reason });
        }
    }
}

pub(super) fn on_run_ended(
    event: On<RunEnded>,
    mut sfx_writer: MessageWriter<Sfx>,
    mut players: Query<(&mut Player, &mut Transform)>,
) {
    if let Ok((mut player, mut transf)) = players.single_mut() {
        player.apply_end_pose(&mut transf, event.reason);
    }

    sfx_writer.write(event.reason.sfx());
}

pub(super) fn handle_vehicle_interactions(
    mut commands: Commands,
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
            commands.trigger(GameCommand::End(EndReason::Vehicle));
        } else if let Some(mut road_vehicle) = road_vehicle
            && road_vehicle.try_horn(delta_x_to_player)
        {
            sfx_writer.write(Sfx::Horn);
        }
    }
}

pub(super) fn handle_player_landed(
    commands: Commands,
    time: Res<Time>,
    blocked_cells: Res<BlockedCells>,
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
            commands,
        ),
    }
}
