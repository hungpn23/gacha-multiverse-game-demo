use bevy::prelude::*;

use super::components;
use super::config;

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
    mut commands: Commands,
    keyboard_inputs: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    player: Single<
        (Entity, &mut Transform, Option<&mut components::ActiveHop>),
        With<components::Player>,
    >,
) {
    let (player_entity, mut player_transform, active_hop) = player.into_inner();

    if active_hop.is_none() && keyboard_inputs.just_pressed(KeyCode::KeyW) {
        let start_translation = player_transform.translation;

        commands
            .entity(player_entity)
            .insert(components::ActiveHop {
                start_translation,
                landing_translation: start_translation + Vec3::NEG_Z,
                elapsed_seconds: 0.0,
            });

        return;
    }

    if let Some(mut active_hop) = active_hop {
        active_hop.elapsed_seconds += time.delta_secs();

        let hop_progress = (active_hop.elapsed_seconds / config::HOP_DURATION_SECONDS).min(1.0);

        if hop_progress >= 1.0 {
            player_transform.translation = active_hop.landing_translation;

            commands
                .entity(player_entity)
                .remove::<components::ActiveHop>();
        } else {
            player_transform.translation = active_hop
                .start_translation
                .lerp(active_hop.landing_translation, hop_progress);
        }

        return;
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
