use bevy::prelude::*;

use crate::world::{
    Vehicle,
    river::{
        components::Log,
        config::{LOG_SPEED, LOG_WRAP_X},
    },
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

pub(in crate::world) fn move_logs(time: Res<Time>, mut transforms: Query<&mut Transform, With<Log>>) {
    let delta_secs = time.delta_secs();

    for mut transform in &mut transforms {
        if transform.translation.x >= LOG_WRAP_X {
            transform.translation.x = -LOG_WRAP_X;
        }

        transform.translation.x += LOG_SPEED * delta_secs;
    }
}
