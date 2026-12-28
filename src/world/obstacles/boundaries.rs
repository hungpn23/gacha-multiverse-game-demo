use bevy::prelude::*;
use chacha20::ChaCha8Rng;

use super::{config::BOUNDARY_WIDTH, types::ObstacleAssets, utils::spawn_obstacle};
use crate::world::config::{PLAYABLE_HALF_WIDTH, ROW_WIDTH, TILE_THICKNESS};

pub(in crate::world) fn spawn_boundaries(
    commands: &mut Commands,
    assets: &ObstacleAssets,
    grass_material: &Handle<StandardMaterial>,
    rng: &mut ChaCha8Rng,
    row: Entity,
) {
    let strip_x = (ROW_WIDTH + BOUNDARY_WIDTH as f32) / 2.0;
    let strip_size = Vec3::new(BOUNDARY_WIDTH as f32, TILE_THICKNESS, 1.0);

    for x in [-strip_x, strip_x] {
        commands.spawn((
            ChildOf(row),
            Mesh3d(assets.boundary_cube.clone()),
            MeshMaterial3d(grass_material.clone()),
            Transform::from_xyz(x, 0.0, 0.0).with_scale(strip_size),
        ));
    }

    let outer_x = (ROW_WIDTH as i32 - 1) / 2 + BOUNDARY_WIDTH;
    let inner_x = PLAYABLE_HALF_WIDTH as i32 + 1;

    let columns = (-outer_x..=-inner_x).chain(inner_x..=outer_x);

    for x in columns {
        spawn_obstacle(commands, assets, rng, row, x);
    }
}
