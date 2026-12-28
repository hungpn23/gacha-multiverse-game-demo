use bevy::prelude::*;

use super::{components::RoadVehicle, config::ROAD_VEHICLE_WRAP_X};

pub(in crate::world) fn move_road_vehicles(
    time: Res<Time>,
    mut road_vehicles: Query<(&mut RoadVehicle, &mut Transform)>,
) {
    let delta_time = time.delta_secs();
    let wrap_width = 2.0 * ROAD_VEHICLE_WRAP_X;

    for (mut road_vehicle, mut transf) in &mut road_vehicles {
        let next_x = transf.translation.x + road_vehicle.velocity_x * delta_time;

        if !(-ROAD_VEHICLE_WRAP_X..ROAD_VEHICLE_WRAP_X).contains(&next_x) {
            road_vehicle.horn_checked = false;
        }

        transf.translation.x = (next_x + ROAD_VEHICLE_WRAP_X).rem_euclid(wrap_width) - ROAD_VEHICLE_WRAP_X;
    }
}
