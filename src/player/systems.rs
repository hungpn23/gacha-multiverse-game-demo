use bevy::prelude::*;

use super::components::Player;
use super::config;

pub(super) fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Player {
            movement: None,
            pending_movement_direction: None,
        },
        Mesh3d(meshes.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial::default())),
        Transform::from_xyz(0.0, config::GROUNDED_CENTER_Y_METERS, 0.0),
    ));
}

pub(super) fn control_player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    player_components: Single<(&mut Player, &mut Transform), With<Player>>,
) {
    let (mut player, mut transform) = player_components.into_inner();

    let mut movement_direction = get_movement_direction(&keyboard_input);

    if player.movement.is_none() {
        if let Some(pending_movement_direction) = player.pending_movement_direction.take() {
            player.start_movement(&transform, pending_movement_direction);
        } else if let Some(movement_direction) = movement_direction.take() {
            player.start_movement(&transform, movement_direction);
        }
    }

    if player.pending_movement_direction.is_none() {
        player.pending_movement_direction = movement_direction;
    }

    if let Some(movement) = &mut player.movement {
        let is_movement_finished = movement.update(&time, &mut transform);
        if is_movement_finished {
            player.movement = None;
        }
    }
}

fn get_movement_direction(keyboard_input: &ButtonInput<KeyCode>) -> Option<Vec3> {
    if keyboard_input.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        return Some(Vec3::NEG_Z);
    }

    if keyboard_input.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        return Some(Vec3::Z);
    }

    if keyboard_input.any_just_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
        return Some(Vec3::NEG_X);
    }

    if keyboard_input.any_just_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
        return Some(Vec3::X);
    }

    None
}
