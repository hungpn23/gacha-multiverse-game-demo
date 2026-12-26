use bevy::prelude::*;

use super::{
    components::GrassRow,
    config::{FLOOR_HALF_LEN, GRASS_DARK_GREEN, GRASS_LIGHT_GREEN, ROWS_AHEAD_Z, ROWS_MAX_Z, TILE_THICKNESS},
    resources::GrassRows,
};
use crate::{camera::CameraRig, player::Player};

pub(super) fn setup_rows(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let row_width = FLOOR_HALF_LEN * 2.0 + 1.0;
    let mut rows = GrassRows {
        next_z: ROWS_MAX_Z,
        mesh: meshes.add(Cuboid::new(row_width, TILE_THICKNESS, 1.0)),
        light_grass: materials.add(StandardMaterial::from_color(GRASS_LIGHT_GREEN)),
        dark_grass: materials.add(StandardMaterial::from_color(GRASS_DARK_GREEN)),
    };

    spawn_rows(&mut commands, &mut rows, -ROWS_AHEAD_Z);
    commands.insert_resource(rows);
}

pub(super) fn extend_rows(
    mut commands: Commands,
    mut rows: ResMut<GrassRows>,
    player_components: Single<(&Player, &Transform)>,
) {
    let (player, player_transf) = player_components.into_inner();

    if player.just_landed {
        let player_z = player_transf.translation.z.round() as i32;
        let required_z = player_z - ROWS_AHEAD_Z;

        spawn_rows(&mut commands, &mut rows, required_z);
    }
}

pub(super) fn despawn_rows_behind_camera(
    mut commands: Commands,
    camera_rig: Res<CameraRig>,
    rows: Query<(Entity, &Transform), With<GrassRow>>,
) {
    let max_z = camera_rig.anchor_z() + ROWS_MAX_Z as f32;

    for (entity, transf) in &rows {
        if transf.translation.z > max_z {
            commands.entity(entity).despawn();
        }
    }
}

pub(super) fn reset_rows(
    mut commands: Commands,
    mut rows: ResMut<GrassRows>,
    spawned_rows: Query<Entity, With<GrassRow>>,
) {
    for entity in &spawned_rows {
        commands.entity(entity).despawn();
    }

    rows.next_z = ROWS_MAX_Z;
    spawn_rows(&mut commands, &mut rows, -ROWS_AHEAD_Z);
}

fn spawn_rows(commands: &mut Commands, rows: &mut GrassRows, required_z: i32) {
    while rows.next_z >= required_z {
        let z = rows.next_z;
        let material = if z % 2 == 0 {
            &rows.light_grass
        } else {
            &rows.dark_grass
        };

        commands.spawn((
            GrassRow,
            Name::new(format!("Grass row {z}")),
            Mesh3d(rows.mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0.0, -TILE_THICKNESS / 2.0, z as f32),
        ));
        rows.next_z -= 1;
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
