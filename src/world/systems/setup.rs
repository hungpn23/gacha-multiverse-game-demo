use bevy::prelude::*;

use crate::{
    common::traits::EntityName,
    world::{
        Car,
        config::{
            FLOOR_HALF_DEPTH, FLOOR_HALF_LEN, PLAYABLE_HALF_WIDTH, STONE_COLOR, STONE_SIZE, TEST_STONE_CELL,
            TEST_TREE_CELL, TILE_THICKNESS, TREE_FOLIAGE_COLOR, TREE_FOLIAGE_SIZE, TREE_TRUNK_COLOR, TREE_TRUNK_SIZE,
        },
        rail::config::TEST_RAIL_ROW,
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
    let mut z = -FLOOR_HALF_DEPTH;

    while z <= FLOOR_HALF_DEPTH {
        if z == TEST_RAIL_ROW {
            z += 1.0;
            continue;
        }

        let mut x = -FLOOR_HALF_LEN;

        while x <= FLOOR_HALF_LEN {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.0, TILE_THICKNESS, 1.0))),
                MeshMaterial3d(materials.add(StandardMaterial::from_color(floor_color(x, z)))),
                Transform::from_xyz(x, -TILE_THICKNESS / 2.0, z),
            ));
            x += 1.0;
        }

        z += 1.0;
    }
}

pub(in crate::world) fn spawn_test_stones(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mesh = meshes.add(Cuboid::from_size(STONE_SIZE));
    let material = materials.add(StandardMaterial::from_color(STONE_COLOR));
    let edge_x = PLAYABLE_HALF_WIDTH + 1.0;
    let stone_y = STONE_SIZE.y / 2.0;
    let mut row = -FLOOR_HALF_DEPTH;

    while row <= FLOOR_HALF_DEPTH {
        for x in [-edge_x, edge_x] {
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(x, stone_y, row),
            ));
        }

        row += 1.0;
    }

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_xyz(TEST_STONE_CELL.x, stone_y, TEST_STONE_CELL.y),
    ));
}

pub(in crate::world) fn spawn_test_tree(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let tree_x = TEST_TREE_CELL.x;
    let tree_z = TEST_TREE_CELL.y;

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(TREE_TRUNK_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(TREE_TRUNK_COLOR))),
        Transform::from_xyz(tree_x, TREE_TRUNK_SIZE.y / 2.0, tree_z),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(TREE_FOLIAGE_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(TREE_FOLIAGE_COLOR))),
        Transform::from_xyz(tree_x, TREE_TRUNK_SIZE.y + TREE_FOLIAGE_SIZE.y / 2.0, tree_z),
    ));
}

pub(in crate::world) fn spawn_test_cars(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cars = [
        (TEST_TRUCK_X, TRUCK_SIZE, TRUCK_COLOR),
        (TEST_CAR_X, CAR_SIZE, CAR_COLOR),
    ];

    for (x, size, color) in cars {
        commands.spawn((
            Name::new(Car::entity_name()),
            Car,
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(materials.add(StandardMaterial::from_color(color))),
            Transform::from_xyz(x, size.y / 2.0, TEST_ROAD_ROW),
        ));
    }
}

pub(in crate::world) fn spawn_test_logs(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Name::new(Log::entity_name()),
        Log,
        Mesh3d(meshes.add(Cuboid::from_size(LOG_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(LOG_COLOR))),
        Transform::from_xyz(TEST_LOG_X, LOG_SIZE.y / 2.0, TEST_RIVER_ROW),
    ));
    commands.spawn((
        Name::new(Log::entity_name()),
        Log,
        Mesh3d(meshes.add(Cuboid::from_size(LOG_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(LOG_COLOR))),
        Transform::from_xyz(TEST_LOG_X + 3.1, LOG_SIZE.y / 2.0, TEST_RIVER_ROW),
    ));

    commands.spawn((
        Name::new(Log::entity_name()),
        Log,
        Mesh3d(meshes.add(Cuboid::from_size(LOG_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(LOG_COLOR))),
        Transform::from_xyz(TEST_LOG_X, LOG_SIZE.y / 2.0, TEST_RIVER_ROW - 1.0),
    ));
    commands.spawn((
        Name::new(Log::entity_name()),
        Log,
        Mesh3d(meshes.add(Cuboid::from_size(LOG_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(LOG_COLOR))),
        Transform::from_xyz(TEST_LOG_X + 3.1, LOG_SIZE.y / 2.0, TEST_RIVER_ROW - 1.0),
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
