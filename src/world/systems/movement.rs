use bevy::prelude::*;

use crate::world::{
    Vehicle,
    road::config::{VEHICLE_SPEED, VEHICLE_WRAP_X},
};

pub(in crate::world) fn move_vehicles(time: Res<Time>, mut transforms: Query<&mut Transform, With<Vehicle>>) {
    let delta_secs = time.delta_secs();

    for mut transform in &mut transforms {
        if transform.translation.x >= VEHICLE_WRAP_X {
            transform.translation.x = -VEHICLE_WRAP_X;
        }

        transform.translation.x += VEHICLE_SPEED * delta_secs;
    }
}
