use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::RngExt;

use super::{
    config::{GRASS_OBSTACLE_BASE_PERCENT, GRASS_OBSTACLE_EXTRA_PERCENT, GRASS_OBSTACLE_RAMP_ROWS},
    resources::BlockedCells,
    types::ObstacleAssets,
};
use crate::world::config::{BEGIN_RANDOM_Z, PLAYABLE_HALF_WIDTH, TILE_THICKNESS};

pub(in crate::world) fn spawn_grass_obstacles(
    commands: &mut Commands,
    assets: &ObstacleAssets,
    rng: &mut ChaCha8Rng,
    blocked_cells: &mut BlockedCells,
    row: Entity,
    z: i32,
) {
    let difficulty = ((BEGIN_RANDOM_Z - z) as f32 / GRASS_OBSTACLE_RAMP_ROWS).clamp(0.0, 1.0);
    let obstacle_percent = (GRASS_OBSTACLE_BASE_PERCENT + (difficulty * GRASS_OBSTACLE_EXTRA_PERCENT).round()) as i32;
    let half_width = PLAYABLE_HALF_WIDTH as i32;

    for x in (-half_width..0).chain(1..=half_width) {
        if rng.random_range(0..100) < obstacle_percent {
            spawn_obstacle(commands, assets, rng, row, x);
            blocked_cells.insert(IVec2::new(x, z));
        }
    }
}

pub(super) fn spawn_obstacle(
    commands: &mut Commands,
    assets: &ObstacleAssets,
    rng: &mut ChaCha8Rng,
    row: Entity,
    x: i32,
) {
    let scene = if rng.random_bool(0.5) {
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
