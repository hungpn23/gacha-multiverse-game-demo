use bevy::prelude::*;

use super::components;

pub(super) fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        components::Player,
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial::default())),
        Transform::from_xyz(0.0, 0.5, 0.0),
    ));
}

pub(super) fn move_player(
    mut player_transform: Single<&mut Transform, With<components::Player>>,
    keyboard_inputs: Res<ButtonInput<KeyCode>>,
) {
    if keyboard_inputs.just_pressed(KeyCode::KeyW) {
        player_transform.translation.z -= 1.0;
    }
    if keyboard_inputs.just_pressed(KeyCode::KeyS) {
        player_transform.translation.z += 1.0;
    }
    if keyboard_inputs.just_pressed(KeyCode::KeyA) {
        player_transform.translation.x -= 1.0;
    }
    if keyboard_inputs.just_pressed(KeyCode::KeyD) {
        player_transform.translation.x += 1.0;
    }
}
