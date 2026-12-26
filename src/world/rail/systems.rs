use bevy::prelude::*;

use super::{
    components::Train,
    config::{TRAIN_SPEED, TRAIN_START_X, TRAIN_WAIT_SECS, TRAIN_WARNING_SECS},
    utils::{update_rail_warning, update_train_motion},
};

pub(in crate::world) fn move_trains(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut trains: Query<(&mut Train, &mut Transform, &mut Visibility)>,
) {
    let delta_secs = time.delta_secs();
    let wait_warning_secs = TRAIN_WAIT_SECS + TRAIN_WARNING_SECS;
    let travel_duration_secs = 2.0 * TRAIN_START_X.abs() / TRAIN_SPEED.abs();
    let cycle_duration_secs = wait_warning_secs + travel_duration_secs;

    for (mut train, transform, visibility) in &mut trains {
        train.cycle_elapsed_secs = (train.cycle_elapsed_secs + delta_secs).rem_euclid(cycle_duration_secs);

        update_rail_warning(&mut materials, &train, wait_warning_secs);
        update_train_motion(transform, visibility, train.cycle_elapsed_secs, wait_warning_secs);
    }
}
