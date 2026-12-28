use bevy::prelude::*;

use super::components::RoadVehicle;
use crate::world::{config::ROW_HALF_WIDTH, utils::wrap_x};

pub(in crate::world) fn move_road_vehicles(
    time: Res<Time>,
    mut road_vehicles: Query<(&mut RoadVehicle, &mut Transform)>,
) {
    let delta_time = time.delta_secs();

    for (mut road_vehicle, mut transf) in &mut road_vehicles {
        let next_x = transf.translation.x + road_vehicle.velocity_x * delta_time;
        if !(-ROW_HALF_WIDTH..ROW_HALF_WIDTH).contains(&next_x) {
            road_vehicle.horn_checked = false;
        }

        transf.translation.x = wrap_x(next_x);
    }
}
