use bevy::prelude::*;

use super::config::{
    FIRST_GRASS_ROW_Z, FLOOR_HALF_LEN, GRASS_DARK_GREEN, GRASS_LIGHT_GREEN, LAST_GRASS_ROW_Z, TILE_THICKNESS,
};

pub(super) fn spawn_grass_rows(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let row_width = FLOOR_HALF_LEN * 2.0 + 1.0;
    let mesh = meshes.add(Cuboid::new(row_width, TILE_THICKNESS, 1.0));
    let light_grass = materials.add(StandardMaterial::from_color(GRASS_LIGHT_GREEN));
    let dark_grass = materials.add(StandardMaterial::from_color(GRASS_DARK_GREEN));

    for row_z in (LAST_GRASS_ROW_Z..=FIRST_GRASS_ROW_Z).rev() {
        let material = if row_z % 2 == 0 { &light_grass } else { &dark_grass };

        commands.spawn((
            Name::new(format!("Grass row {row_z}")),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0.0, -TILE_THICKNESS / 2.0, row_z as f32),
        ));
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
