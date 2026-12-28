use bevy::prelude::*;

use super::{EndReason, GameCommand, types::RiverLogs};
use crate::{
    player::Player,
    world::{BlockedCells, Log, PLAYABLE_HALF_WIDTH},
};

pub(super) fn handle_river(
    player: &mut Player,
    player_transf: &mut Transform,
    (river, river_transf): (Entity, &Transform),
    mut logs: RiverLogs,
    blocked_cells: &BlockedCells,
    delta_time: f32,
    mut msg_writer: MessageWriter<GameCommand>,
) {
    carry_player_on_log(
        &mut player_transf.translation,
        player.riding_log,
        river,
        &logs,
        blocked_cells,
        delta_time,
    );

    let supporting_log = find_supporting_log(&mut logs, river, river_transf, player_transf.translation.x);
    if let Some((log_entity, mut log, log_transf)) = supporting_log {
        if player.just_landed {
            log.on_player_landed(log_transf.translation.y);
        }

        let log_center_y = river_transf.transform_point(log_transf.translation).y;

        player.mount_log(player_transf, log_entity, log_center_y, log_transf.scale.y);
    } else {
        player.drown(player_transf);
        msg_writer.write(GameCommand::End(EndReason::Water));
    }
}

fn carry_player_on_log(
    player_transl: &mut Vec3,
    riding_log: Option<Entity>,
    river: Entity,
    logs: &RiverLogs,
    blocked_cells: &BlockedCells,
    delta_time: f32,
) {
    if let Some(log_entity) = riding_log
        && let Ok((_, log, _, child_of)) = logs.get(log_entity)
        && child_of.parent() == river
    {
        let next_x = (player_transl.x + log.velocity_x * delta_time).clamp(-PLAYABLE_HALF_WIDTH, PLAYABLE_HALF_WIDTH);
        let next_cell = IVec2::new(next_x.round() as i32, player_transl.z.round() as i32);

        if !blocked_cells.blocked_at(next_cell) {
            player_transl.x = next_x;
        }
    }
}

fn find_supporting_log<'logs>(
    logs: &'logs mut RiverLogs,
    river: Entity,
    river_transf: &Transform,
    player_x: f32,
) -> Option<(Entity, Mut<'logs, Log>, &'logs Transform)> {
    for (entity, log, log_transf, child_of) in logs {
        if child_of.parent() == river {
            let log_x = river_transf.transform_point(log_transf.translation).x;
            let half_length = log_transf.scale.x / 2.0;

            if (player_x - log_x).abs() <= half_length {
                return Some((entity, log, log_transf));
            }
        }
    }

    None
}
