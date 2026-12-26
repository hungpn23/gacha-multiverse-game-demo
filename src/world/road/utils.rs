use std::f32::consts::PI;

use bevy::{camera::primitives::Aabb, prelude::*};
use chacha20::ChaCha8Rng;
use rand::RngExt;

use super::{
    components::Car,
    config::{
        BASE_VEHICLE_QTY, CAR_SIZE, CAR_WRAP_X, DIFFICULTY_RAMP_ROWS, DIFFICULTY_SPEED_FACTOR, EXTRA_VEHICLE_QTY,
        MAX_SPEED, MIN_SPEED, ROAD_STRIPE_SIZE, TRUCK_SIZE,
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
    let car_yaw = if direction < 0.0 { PI } else { 0.0 };
    let speed = direction * rng.random_range(MIN_SPEED..MAX_SPEED) * (1.0 + difficulty * DIFFICULTY_SPEED_FACTOR);
    let qty = BASE_VEHICLE_QTY + (difficulty * EXTRA_VEHICLE_QTY).round() as i32;
    let spacing = 2.0 * CAR_WRAP_X / qty as f32;
    let offset = rng.random_range(0.0..spacing);

    for x in (-half_width..=half_width).step_by(2) {
        commands.spawn((
            ChildOf(row),
            Mesh3d(assets.stripe_mesh.clone()),
            MeshMaterial3d(assets.stripe_material.clone()),
            Transform::from_xyz(x as f32, stripe_y, 0.0),
        ));
    }

    for index in 0..qty {
        let is_truck = index % 3 == 0;
        let (name, size) = if is_truck {
            ("Truck", TRUCK_SIZE)
        } else {
            ("Car", CAR_SIZE)
        };
        let vehicle_x = -CAR_WRAP_X + offset + index as f32 * spacing;
        let vehicle_y = (size.y + TILE_THICKNESS) / 2.0;

        let mut vehicle = commands.spawn((
            Name::new(name),
            ChildOf(row),
            Car {
                speed,
                horn_played: false,
            },
            Aabb::from_min_max(-size / 2.0, size / 2.0),
            Transform::from_xyz(vehicle_x, vehicle_y, 0.0),
            Visibility::default(),
        ));

        if is_truck {
            vehicle.insert((
                Mesh3d(assets.truck_mesh.clone()),
                MeshMaterial3d(assets.truck_material.clone()),
            ));
        } else {
            vehicle.with_child((
                WorldAssetRoot(assets.car_scene.clone()),
                Transform::from_rotation(Quat::from_rotation_y(car_yaw)),
            ));
        }
    }
}
