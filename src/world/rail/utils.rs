use bevy::prelude::*;

use super::{
    components::Train,
    config::{RAIL_BLINK_SECS, RAIL_COLOR, RAIL_WARNING_COLOR, TRAIN_SPEED, TRAIN_START_X, TRAIN_WAIT_SECS},
};

pub(super) fn update_rail_warning(materials: &mut Assets<StandardMaterial>, train: &Train, wait_warning_secs: f32) {
    let is_warning = (TRAIN_WAIT_SECS..wait_warning_secs).contains(&train.cycle_elapsed_secs);
    let blink_secs = (train.cycle_elapsed_secs - TRAIN_WAIT_SECS).rem_euclid(2.0 * RAIL_BLINK_SECS);
    let rail_color = if is_warning && blink_secs < RAIL_BLINK_SECS {
        RAIL_WARNING_COLOR
    } else {
        RAIL_COLOR
    };

    if let Some(mut material) = materials.get_mut(&train.rail_material)
        && material.base_color != rail_color
    {
        material.base_color = rail_color;
    }
}

pub(super) fn update_train_motion(
    mut transform: Mut<Transform>,
    mut visibility: Mut<Visibility>,
    cycle_elapsed_secs: f32,
    wait_warning_secs: f32,
) {
    let is_moving = cycle_elapsed_secs >= wait_warning_secs;

    visibility.set_if_neq(if is_moving {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });

    let next_x = TRAIN_START_X + TRAIN_SPEED * (cycle_elapsed_secs - wait_warning_secs).max(0.0);
    if transform.translation.x != next_x {
        transform.translation.x = next_x;
    }
}
