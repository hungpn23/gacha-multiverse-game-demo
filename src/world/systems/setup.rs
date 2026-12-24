use bevy::prelude::*;

use crate::{
    common::traits::EntityName,
    world::{
        TILE_SIZE, Vehicle,
        config::TILE_THICKNESS,
        river::{
            components::Log,
            config::{LOG_COLOR, LOG_SIZE, TEST_LOG_X, TEST_RIVER_ROW},
        },
        road::config::{CAR_COLOR, CAR_SIZE, TEST_CAR_X, TEST_ROAD_ROW, TEST_TRUCK_X, TRUCK_COLOR, TRUCK_SIZE},
        utils::floor_color,
    },
};

pub(in crate::world) fn spawn_floor(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for z in -20..=20 {
        for x in -12..=12 {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(TILE_SIZE, TILE_THICKNESS, TILE_SIZE))),
                MeshMaterial3d(materials.add(StandardMaterial::from_color(floor_color(x, z)))),
                Transform::from_xyz(
                    x.val_num_f32() * TILE_SIZE,
                    -TILE_THICKNESS / 2.0,
                    z.val_num_f32() * TILE_SIZE,
                ),
            ));
        }
    }
}

pub(in crate::world) fn spawn_test_vehicles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let road_z = TEST_ROAD_ROW.val_num_f32() * TILE_SIZE;

    let vehicles = [
        (TEST_TRUCK_X, TRUCK_SIZE, TRUCK_COLOR),
        (TEST_CAR_X, CAR_SIZE, CAR_COLOR),
    ];

    for (x, size, color) in vehicles {
        commands.spawn((
            Name::new(Vehicle::entity_name()),
            Vehicle,
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(materials.add(StandardMaterial::from_color(color))),
            Transform::from_xyz(x, size.y / 2.0, road_z),
        ));
    }
}

pub(in crate::world) fn spawn_test_logs(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let river_z = TEST_RIVER_ROW.val_num_f32() * TILE_SIZE;

    commands.spawn((
        Name::new(Log::entity_name()),
        Log,
        Mesh3d(meshes.add(Cuboid::from_size(LOG_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(LOG_COLOR))),
        Transform::from_xyz(TEST_LOG_X, LOG_SIZE.y / 2.0, river_z),
    ));
    commands.spawn((
        Name::new(Log::entity_name()),
        Log,
        Mesh3d(meshes.add(Cuboid::from_size(LOG_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(LOG_COLOR))),
        Transform::from_xyz(TEST_LOG_X + 3.1, LOG_SIZE.y / 2.0, river_z),
    ));

    commands.spawn((
        Name::new(Log::entity_name()),
        Log,
        Mesh3d(meshes.add(Cuboid::from_size(LOG_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(LOG_COLOR))),
        Transform::from_xyz(TEST_LOG_X, LOG_SIZE.y / 2.0, river_z - 1.0),
    ));
    commands.spawn((
        Name::new(Log::entity_name()),
        Log,
        Mesh3d(meshes.add(Cuboid::from_size(LOG_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(LOG_COLOR))),
        Transform::from_xyz(TEST_LOG_X + 3.1, LOG_SIZE.y / 2.0, river_z - 1.0),
    ));
}

pub(in crate::world) fn spawn_light(mut commands: Commands) {
    let mut transform = Transform::from_xyz(4.0, 8.0, 4.0);

    transform.look_at(Vec3::ZERO, Vec3::Y);

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        transform,
    ));
}
