use std::f32::consts::PI;

use bevy::{camera::primitives::Aabb, prelude::*};
use chacha20::ChaCha8Rng;
use rand::RngExt;

use super::{
    components::RoadVehicle,
    config::{
        BASE_VEHICLE_COUNT, CAR_SIZE, DIFFICULTY_RAMP_ROWS, DIFFICULTY_SPEED_FACTOR, EXTRA_VEHICLE_COUNT, MAX_SPEED,
        MIN_SPEED, ROAD_STRIPE_SIZE, ROAD_VEHICLE_WRAP_X, TRUCK_SIZE,
    },
    types::RoadAssets,
};
use crate::world::config::{BEGIN_RANDOM_Z, ROW_WIDTH, TILE_THICKNESS};

pub(in crate::world) fn spawn_road(
    commands: &mut Commands,
    assets: &RoadAssets,
    rng: &mut ChaCha8Rng,
    row: Entity,
    z: i32,
) {
    let half_width = (ROW_WIDTH as i32 - 1) / 2;
    let stripe_y = (TILE_THICKNESS + ROAD_STRIPE_SIZE.y) / 2.0;
    let difficulty = ((BEGIN_RANDOM_Z - z) as f32 / DIFFICULTY_RAMP_ROWS).clamp(0.0, 1.0);
    let direction = if rng.random_bool(0.5) { -1.0 } else { 1.0 };
    let vehicle_yaw = if direction < 0.0 { PI } else { 0.0 };
    let velocity_x = direction * rng.random_range(MIN_SPEED..MAX_SPEED) * (1.0 + difficulty * DIFFICULTY_SPEED_FACTOR);
    let vehicle_count = BASE_VEHICLE_COUNT + (difficulty * EXTRA_VEHICLE_COUNT).round() as i32;
    let spacing = 2.0 * ROAD_VEHICLE_WRAP_X / vehicle_count as f32;
    let offset = rng.random_range(0.0..spacing);

    for x in (-half_width..=half_width).step_by(2) {
        commands.spawn((
            ChildOf(row),
            Mesh3d(assets.stripe_mesh.clone()),
            MeshMaterial3d(assets.stripe_material.clone()),
            Transform::from_xyz(x as f32, stripe_y, 0.0),
        ));
    }

    for index in 0..vehicle_count {
        let (name, size, scene) = if index % 3 == 0 {
            ("Truck", TRUCK_SIZE, &assets.truck_scene)
        } else {
            ("Car", CAR_SIZE, &assets.car_scene)
        };
        let vehicle_x = -ROAD_VEHICLE_WRAP_X + offset + index as f32 * spacing;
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
                WorldAssetRoot(scene.clone()),
                Transform::from_rotation(Quat::from_rotation_y(vehicle_yaw)),
            ));
    }
}
