use bevy::prelude::*;

use super::{
    config::{FIRST_GRASS_Z, FLOOR_HALF_LEN, GRASS_DARK_GREEN, GRASS_LIGHT_GREEN, GRASS_ROWS_AHEAD, TILE_THICKNESS},
    resources::GrassRows,
};
use crate::player::Player;

pub(super) fn setup_grass_rows(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let row_width = FLOOR_HALF_LEN * 2.0 + 1.0;
    let mut rows = GrassRows {
        next_z: FIRST_GRASS_Z,
        mesh: meshes.add(Cuboid::new(row_width, TILE_THICKNESS, 1.0)),
        light_grass: materials.add(StandardMaterial::from_color(GRASS_LIGHT_GREEN)),
        dark_grass: materials.add(StandardMaterial::from_color(GRASS_DARK_GREEN)),
    };

    spawn_grass_rows_through(&mut commands, &mut rows, -GRASS_ROWS_AHEAD);
    commands.insert_resource(rows);
}

pub(super) fn extend_grass_rows(
    mut commands: Commands,
    mut rows: ResMut<GrassRows>,
    player_components: Single<(&Player, &Transform)>,
) {
    let (player, player_transf) = player_components.into_inner();

    if player.just_landed {
        let player_z = player_transf.translation.z.round() as i32;
        let required_z = player_z - GRASS_ROWS_AHEAD;

        spawn_grass_rows_through(&mut commands, &mut rows, required_z);
    }
}

fn spawn_grass_rows_through(commands: &mut Commands, rows: &mut GrassRows, required_z: i32) {
    while rows.next_z >= required_z {
        let z = rows.next_z;
        let material = if z % 2 == 0 {
            &rows.light_grass
        } else {
            &rows.dark_grass
        };

        commands.spawn((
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
