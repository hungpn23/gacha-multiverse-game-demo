use bevy::prelude::*;

use super::{
    components::Train,
    config::{TRAIN_WAIT_SECS, TRAIN_WARNING_SECS},
    utils::{update_rail_warning, update_train_motion},
};
use crate::world::{components::RowKind, resources::RowAssets};

pub(in crate::world) fn move_trains(
    time: Res<Time>,
    assets: Res<RowAssets>,
    mut trains: Query<(&mut Train, &mut Transform, &mut Visibility, &ChildOf)>,
    mut rail_materials: Query<&mut MeshMaterial3d<StandardMaterial>, With<RowKind>>,
) {
    let delta_secs = time.delta_secs();
    let wait_warning_secs = TRAIN_WAIT_SECS + TRAIN_WARNING_SECS;

    for (mut train, transf, visibility, parent) in &mut trains {
        let travel_duration_secs = 2.0 * train.start_x.abs() / train.speed.abs();
        let cycle_duration_secs = wait_warning_secs + travel_duration_secs;

        train.cycle_elapsed_secs = (train.cycle_elapsed_secs + delta_secs).rem_euclid(cycle_duration_secs);

        if let Ok(mut material) = rail_materials.get_mut(parent.parent()) {
            update_rail_warning(&mut material, &assets.rail, train.cycle_elapsed_secs, wait_warning_secs);
        }

        update_train_motion(transf, visibility, &train, wait_warning_secs);
    }
}
