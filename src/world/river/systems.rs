use bevy::prelude::*;

use crate::common::traits::EntityName;

use super::{
    components::Log,
    config::{LOG_COLOR, LOG_SIZE, LOG_SPEED, LOG_WRAP_X, TEST_LOG_X, TEST_RIVER_ROW},
};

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

pub(in crate::world) fn move_logs(time: Res<Time>, mut transforms: Query<&mut Transform, With<Log>>) {
    let delta_secs = time.delta_secs();

    for mut transform in &mut transforms {
        if transform.translation.x >= LOG_WRAP_X {
            transform.translation.x = -LOG_WRAP_X;
        }

        transform.translation.x += LOG_SPEED * delta_secs;
    }
}
