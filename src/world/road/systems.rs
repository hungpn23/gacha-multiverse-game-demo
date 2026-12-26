use bevy::prelude::*;

use super::{components::Car, config::CAR_WRAP_X};

pub(in crate::world) fn move_cars(time: Res<Time>, mut cars: Query<(&Car, &mut Transform)>) {
    let delta_secs = time.delta_secs();
    let wrap_width = 2.0 * CAR_WRAP_X;

    for (car, mut transf) in &mut cars {
        let next_x = transf.translation.x + car.speed * delta_secs;

        transf.translation.x = (next_x + CAR_WRAP_X).rem_euclid(wrap_width) - CAR_WRAP_X;
    }
}
