use std::f32::consts::PI;

use bevy::{camera::primitives::Aabb, prelude::*};

use super::{
    components::RoadVehicle,
    config::{
        CAR_SIZE, DIFFICULTY_RAMP_ROWS, DIFFICULTY_SPEED_FACTOR, MAX_SPEED, MAX_VEHICLE_COUNT, MIN_SPEED,
        MIN_VEHICLE_COUNT, ROAD_STRIPE_SIZE, TRUCK_SIZE,
    },
    types::RoadAssets,
};
use crate::world::{
    config::{BEGIN_RANDOM_Z, ROW_WIDTH, TILE_THICKNESS},
    utils::random_lane_positions,
};

pub(in crate::world) fn spawn_road(commands: &mut Commands, assets: &RoadAssets, row: Entity, z: i32) {
    let last_stripe_x = (ROW_WIDTH as i32 - 1) / 2;
    let stripe_y = (TILE_THICKNESS + ROAD_STRIPE_SIZE.y) / 2.0;
    let difficulty = ((BEGIN_RANDOM_Z - z) as f32 / DIFFICULTY_RAMP_ROWS).clamp(0.0, 1.0);
    let direction = if rand::random() { -1.0 } else { 1.0 };
    let vehicle_yaw = if direction < 0.0 { PI } else { 0.0 };
    let velocity_x =
        direction * rand::random_range(MIN_SPEED..MAX_SPEED) * (1.0 + difficulty * DIFFICULTY_SPEED_FACTOR);
    let vehicle_count = rand::random_range(MIN_VEHICLE_COUNT..=MAX_VEHICLE_COUNT);

    for x in (-last_stripe_x..=last_stripe_x).step_by(2) {
        commands.spawn((
            ChildOf(row),
            Mesh3d(assets.stripe_mesh.clone()),
            MeshMaterial3d(assets.stripe_material.clone()),
            Transform::from_xyz(x as f32, stripe_y, 0.0),
        ));
    }

    for vehicle_x in random_lane_positions(vehicle_count, TRUCK_SIZE.x) {
        let (name, size, scenes) = if rand::random_ratio(1, 3) {
            ("Truck", TRUCK_SIZE, &assets.truck_scenes)
        } else {
            ("Car", CAR_SIZE, &assets.car_scenes)
        };
        let color_index = rand::random_range(0..scenes.len());
        let vehicle_y = (size.y + TILE_THICKNESS) / 2.0;

        commands
            .spawn((
                Name::new(name),
                ChildOf(row),
                RoadVehicle {
                    velocity_x,
                    horn_checked: false,
                },
                Aabb::from_min_max(-size / 2.0, size / 2.0),
                Transform::from_xyz(vehicle_x, vehicle_y, 0.0),
                Visibility::default(),
            ))
            .with_child((
                WorldAssetRoot(scenes[color_index].clone()),
                Transform::from_rotation(Quat::from_rotation_y(vehicle_yaw)),
            ));
    }
}
