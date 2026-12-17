use bevy::prelude::*;

use crate::world;

use super::components::{Movement, Player};
use super::config;

pub(super) fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Player { movement: None },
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

    if let Some(movement) = player.movement.as_mut() {
        movement.elapsed_time_seconds += time.delta_secs();

        if movement.elapsed_time_seconds >= config::MOVEMENT_DURATION_SECONDS {
            // movement completed
            transform.translation = movement.end_translation;
            player.movement = None;
        } else {
            // movement in progress
            let movement_progress =
                movement.elapsed_time_seconds / config::MOVEMENT_DURATION_SECONDS;
            let eased_movement_progress =
                movement_progress.powi(2) * (3.0 - 2.0 * movement_progress);
            let jump_height_meters =
                4.0 * config::JUMP_HEIGHT_METERS * movement_progress * (1.0 - movement_progress);

            transform.translation = movement
                .begin_translation
                .lerp(movement.end_translation, eased_movement_progress)
                + Vec3::Y * jump_height_meters;
        }

        return;
    }

    if let Some(movement_direction) = get_movement_direction(&keyboard_input) {
        // movement initiated
        let movement_offset_meters = movement_direction * world::TITLE_SIZE_METERS;
        let begin_translation = transform.translation;
        let end_translation =
            (begin_translation + movement_offset_meters).with_y(config::GROUNDED_CENTER_Y_METERS);

        player.movement = Some(Movement {
            begin_translation,
            end_translation,
            elapsed_time_seconds: 0.0,
        });
    }
}

fn get_movement_direction(keyboard_input: &Res<ButtonInput<KeyCode>>) -> Option<Vec3> {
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
