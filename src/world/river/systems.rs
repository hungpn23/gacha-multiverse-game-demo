use bevy::prelude::*;

use super::{components::Log, config::LOG_WRAP_X};

pub(in crate::world) fn move_logs(time: Res<Time>, mut logs: Query<(&Log, &mut Transform)>) {
    let delta_secs = time.delta_secs();
    let wrap_width = 2.0 * LOG_WRAP_X;

    for (log, mut transf) in &mut logs {
        let next_x = transf.translation.x + log.speed * delta_secs;

        transf.translation.x = (next_x + LOG_WRAP_X).rem_euclid(wrap_width) - LOG_WRAP_X;
    }
}
