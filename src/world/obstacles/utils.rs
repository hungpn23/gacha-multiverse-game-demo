use bevy::prelude::*;

use super::{
    config::{GRASS_OBSTACLE_BASE_PERCENT, GRASS_OBSTACLE_EXTRA_PERCENT, GRASS_OBSTACLE_RAMP_ROWS},
    resources::BlockedCells,
    types::ObstacleAssets,
};
use crate::world::config::{BEGIN_RANDOM_Z, PLAYABLE_HALF_WIDTH, ROW_WIDTH, TILE_THICKNESS};

pub(in crate::world) fn spawn_grass_obstacles(
    commands: &mut Commands,
    assets: &ObstacleAssets,
    blocked_cells: &mut BlockedCells,
    row: Entity,
    z: i32,
) {
    let difficulty = ((BEGIN_RANDOM_Z - z) as f32 / GRASS_OBSTACLE_RAMP_ROWS).clamp(0.0, 1.0);
    let obstacle_percent = (GRASS_OBSTACLE_BASE_PERCENT + (difficulty * GRASS_OBSTACLE_EXTRA_PERCENT).round()) as i32;
    let boundary_x = (ROW_WIDTH as i32 - 1) / 2;

    for x in -boundary_x..=boundary_x {
        let cell = IVec2::new(x, z);
        if cell != IVec2::ZERO && rand::random_range(0..100) < obstacle_percent {
            spawn_obstacle(commands, assets, row, x);

            if x.abs() <= PLAYABLE_HALF_WIDTH as i32 {
                blocked_cells.insert(cell);
            }
        }
    }
}

fn spawn_obstacle(commands: &mut Commands, assets: &ObstacleAssets, row: Entity, x: i32) {
    let scene = if rand::random() {
        &assets.tree_scene
    } else {
        &assets.stone_scene
    };

    commands.spawn((
        ChildOf(row),
        WorldAssetRoot(scene.clone()),
        Transform::from_xyz(x as f32, TILE_THICKNESS / 2.0, 0.0),
    ));
}
