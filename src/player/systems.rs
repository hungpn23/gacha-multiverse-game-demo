use bevy::prelude::*;

use crate::world;

use super::components::{Movement, Player};
use super::config;
use super::utils;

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
            start_movement(&mut player, &transform, pending_movement_direction);
        } else if let Some(movement_direction) = movement_direction.take() {
            start_movement(&mut player, &transform, movement_direction);
        }
    }

    if player.pending_movement_direction.is_none() {
        player.pending_movement_direction = movement_direction;
    }

    if let Some(movement) = &mut player.movement {
        let is_movement_finished = update_current_movement(&time, movement, &mut transform);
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

fn update_current_movement(time: &Time, movement: &mut Movement, transform: &mut Transform) -> bool {
    movement.elapsed_time_seconds += time.delta_secs();

    let is_movement_finished = movement.elapsed_time_seconds >= config::MOVEMENT_DURATION_SECONDS;
    if is_movement_finished {
        transform.translation = movement.end_translation;
    } else {
        let movement_progress = movement.elapsed_time_seconds / config::MOVEMENT_DURATION_SECONDS;
        let smoothed_movement_progress = utils::cubic_smoothstep(movement_progress);
        let jump_height_meters = utils::parabolic_jump_height(movement_progress, config::JUMP_HEIGHT_METERS);

        transform.translation = movement
            .begin_translation
            .lerp(movement.end_translation, smoothed_movement_progress)
            + Vec3::Y * jump_height_meters;
    }

    is_movement_finished
}

fn start_movement(player: &mut Player, transform: &Transform, movement_direction: Vec3) {
    let movement_offset_meters = movement_direction * world::TITLE_SIZE_METERS;
    let begin_translation = transform.translation;
    let end_translation = (begin_translation + movement_offset_meters).with_y(config::GROUNDED_CENTER_Y_METERS);

    player.movement = Some(Movement {
        begin_translation,
        end_translation,
        elapsed_time_seconds: 0.0,
    });
}
