use bevy::prelude::*;

use crate::world::{
    Car,
    rail::components::Train,
    river::{
        components::Log,
        config::{LOG_SPEED, LOG_WRAP_X},
    },
    road::config::{CAR_SPEED, CAR_WRAP_X},
};

pub(in crate::world) fn move_cars(time: Res<Time>, mut transforms: Query<&mut Transform, (With<Car>, Without<Train>)>) {
    let delta_secs = time.delta_secs();

    for mut transform in &mut transforms {
        if transform.translation.x >= CAR_WRAP_X {
            transform.translation.x = -CAR_WRAP_X;
        }

        transform.translation.x += CAR_SPEED * delta_secs;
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
