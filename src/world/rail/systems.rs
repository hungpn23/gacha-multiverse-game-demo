use bevy::prelude::*;

use super::{
    components::Train,
    config::{TRAIN_WAIT_DURATION, TRAIN_WARNING_DURATION},
    utils::{update_rail_warning, update_train_motion},
};
use crate::world::{components::RowKind, resources::RowAssets};

pub(in crate::world) fn move_trains(
    time: Res<Time>,
    assets: Res<RowAssets>,
    mut trains: Query<(&mut Train, &mut Transform, &mut Visibility, &ChildOf)>,
    mut rail_materials: Query<&mut MeshMaterial3d<StandardMaterial>, With<RowKind>>,
) {
    let delta_time = time.delta_secs();
    let travel_start_time = TRAIN_WAIT_DURATION + TRAIN_WARNING_DURATION;

    for (mut train, transf, visibility, parent) in &mut trains {
        let travel_duration = 2.0 * train.start_x.abs() / train.speed.abs();
        let cycle_duration = travel_start_time + travel_duration;

        train.cycle_elapsed = (train.cycle_elapsed + delta_time).rem_euclid(cycle_duration);

        if let Ok(mut material) = rail_materials.get_mut(parent.parent()) {
            update_rail_warning(&mut material, &assets.rail, train.cycle_elapsed, travel_start_time);
        }

        update_train_motion(transf, visibility, &train, travel_start_time);
    }
}
