use bevy::{prelude::*, world_serialization::WorldInstanceReady};

use super::components::Log;
use crate::world::{resources::RowAssets, utils::wrap_x};

pub(in crate::world) fn move_logs(time: Res<Time>, mut logs: Query<(&mut Log, &mut Transform)>) {
    let delta_time = time.delta_secs();

    for (mut log, mut transf) in &mut logs {
        let next_x = transf.translation.x + log.velocity_x * delta_time;

        transf.translation.x = wrap_x(next_x);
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
    let (graph, node) = &assets.river.foam_animation;

    for entity in children.iter_descendants(scene_ready.entity) {
        if let Ok(mut animation_player) = animation_players.get_mut(entity) {
            animation_player.play(*node).repeat();
            commands.entity(entity).insert(AnimationGraphHandle(graph.clone()));
        }
    }
}
