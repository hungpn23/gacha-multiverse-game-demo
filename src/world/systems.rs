use bevy::prelude::*;

use super::config::{DARK_GREEN, LIGHT_GREEN, TILE_SIZE, TILE_THICKNESS};

pub(super) fn spawn_floor(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for z in -2..=2 {
        for x in -2..=2 {
            let color = if (z + x) % 2 == 0 { LIGHT_GREEN } else { DARK_GREEN };

            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(TILE_SIZE, TILE_THICKNESS, TILE_SIZE))),
                MeshMaterial3d(materials.add(StandardMaterial::from_color(color))),
                Transform::from_xyz(
                    x.val_num_f32() * TILE_SIZE,
                    -TILE_THICKNESS / 2.0,
                    z.val_num_f32() * TILE_SIZE,
                ),
            ));
        }
    }
}

pub(super) fn spawn_light(mut commands: Commands) {
    let mut light_transform = Transform::from_xyz(-4.0, 8.0, -4.0);

    light_transform.look_at(Vec3::ZERO, Vec3::Y);

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        light_transform,
    ));
}
