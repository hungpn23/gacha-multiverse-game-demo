use bevy::prelude::*;

use super::{
    config::{FLOOR_HALF_DEPTH, FLOOR_HALF_LEN, TILE_THICKNESS},
    rail::config::TEST_RAIL_ROW,
    utils::floor_color,
};

pub(super) fn spawn_floor(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut z = -FLOOR_HALF_DEPTH;

    while z <= FLOOR_HALF_DEPTH {
        if z == TEST_RAIL_ROW {
            z += 1.0;
            continue;
        }

        let mut x = -FLOOR_HALF_LEN;

        while x <= FLOOR_HALF_LEN {
            commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.0, TILE_THICKNESS, 1.0))),
                MeshMaterial3d(materials.add(StandardMaterial::from_color(floor_color(x, z)))),
                Transform::from_xyz(x, -TILE_THICKNESS / 2.0, z),
            ));
            x += 1.0;
        }

        z += 1.0;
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
