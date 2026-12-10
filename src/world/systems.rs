use bevy::prelude::*;

use super::config;

pub(super) fn spawn_floor(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for z_index in -2..=2 {
        for x_index in -2..=2 {
            let color = if (z_index + x_index) % 2 == 0 {
                config::LIGHT_GREEN
            } else {
                config::DARK_GREEN
            };

            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(
                    config::TITLE_SIZE_METERS,
                    config::TITLE_THICKNESS_METERS,
                    config::TITLE_SIZE_METERS,
                ))),
                MeshMaterial3d(materials.add(StandardMaterial::from_color(color))),
                Transform::from_xyz(
                    x_index.val_num_f32() * config::TITLE_SIZE_METERS,
                    -config::TITLE_THICKNESS_METERS / 2.0,
                    z_index.val_num_f32() * config::TITLE_SIZE_METERS,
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
