use bevy::prelude::*;

use super::components::Vehicle;
use super::config::{
    CAR_SIZE, TEST_ROAD_ROW, TILE_SIZE, TILE_THICKNESS, TRUCK_SIZE, VEHICLE_BLUE, VEHICLE_RED, VEHICLE_SPEED,
    VEHICLE_YELLOW,
};
use super::utils::floor_color;

pub(super) fn spawn_floor(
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

pub(super) fn spawn_test_car(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let road_z = TEST_ROAD_ROW.val_num_f32() * TILE_SIZE;

    commands.spawn((
        Vehicle,
        Mesh3d(meshes.add(Cuboid::from_size(TRUCK_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(VEHICLE_RED))),
        Transform::from_xyz(-15.0, TRUCK_SIZE.y / 2.0, road_z),
    ));

    commands.spawn((
        Vehicle,
        Mesh3d(meshes.add(Cuboid::from_size(CAR_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(VEHICLE_BLUE))),
        Transform::from_xyz(-9.0, CAR_SIZE.y / 2.0, road_z),
    ));

    commands.spawn((
        Vehicle,
        Mesh3d(meshes.add(Cuboid::from_size(CAR_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(VEHICLE_YELLOW))),
        Transform::from_xyz(-3.0, CAR_SIZE.y / 2.0, road_z),
    ));

    commands.spawn((
        Vehicle,
        Mesh3d(meshes.add(Cuboid::from_size(CAR_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(VEHICLE_RED))),
        Transform::from_xyz(3.0, CAR_SIZE.y / 2.0, road_z),
    ));

    commands.spawn((
        Vehicle,
        Mesh3d(meshes.add(Cuboid::from_size(CAR_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(VEHICLE_BLUE))),
        Transform::from_xyz(9.0, CAR_SIZE.y / 2.0, road_z),
    ));

    commands.spawn((
        Vehicle,
        Mesh3d(meshes.add(Cuboid::from_size(TRUCK_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(VEHICLE_YELLOW))),
        Transform::from_xyz(15.0, TRUCK_SIZE.y / 2.0, road_z),
    ));
}

pub(super) fn move_car(time: Res<Time>, mut transforms: Query<&mut Transform, With<Vehicle>>) {
    for mut transform in transforms.iter_mut() {
        if transform.translation.x >= 18.0 {
            transform.translation.x = -18.0;
        }

        let delta_secs = time.delta_secs();
        transform.translation.x += VEHICLE_SPEED * delta_secs;
    }
}

pub(super) fn spawn_light(mut commands: Commands) {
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
