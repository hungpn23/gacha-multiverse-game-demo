use bevy::{prelude::*, world_serialization::WorldInstanceReady};

use super::{components::Log, config::LOG_WRAP_X};
use crate::world::resources::RowAssets;

pub(in crate::world) fn move_logs(time: Res<Time>, mut logs: Query<(&mut Log, &mut Transform)>) {
    let delta_time = time.delta_secs();
    let wrap_width = 2.0 * LOG_WRAP_X;

    for (mut log, mut transf) in &mut logs {
        let next_x = transf.translation.x + log.velocity_x * delta_time;

        transf.translation.x = (next_x + LOG_WRAP_X).rem_euclid(wrap_width) - LOG_WRAP_X;
        log.update_landing_dip(delta_time, &mut transf);
    }
}

pub(in crate::world) fn play_river_foam(
    scene_ready: On<WorldInstanceReady>,
    mut commands: Commands,
    assets: Res<RowAssets>,
    children: Query<&Children>,
    mut animation_players: Query<&mut AnimationPlayer>,
) {
    let (graph, node) = &assets.river_foam_animation;

    for entity in children.iter_descendants(scene_ready.entity) {
        if let Ok(mut animation_player) = animation_players.get_mut(entity) {
            animation_player.play(*node).repeat();
            commands.entity(entity).insert(AnimationGraphHandle(graph.clone()));
        }
    }
}
