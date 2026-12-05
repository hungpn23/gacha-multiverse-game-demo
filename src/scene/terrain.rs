use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

use crate::config;

use super::{
    BlockedCells,
    visuals::{SceneAssets, spawn_box},
};

// Board 09: the same tree shape is used in grass and at the map edges.
fn spawn_tree(
    commands: &mut Commands,
    assets: &SceneAssets,
    parent: Entity,
    x: f32,
    height_scale: f32,
) {
    spawn_box(
        commands,
        parent,
        &assets.cube,
        &assets.trunk,
        Vec3::new(x, 0.35 * height_scale, 0.0),
        Vec3::new(0.3, 0.7 * height_scale, 0.3),
    );
    spawn_box(
        commands,
        parent,
        &assets.cube,
        &assets.foliage,
        Vec3::new(x, height_scale, 0.0),
        Vec3::new(0.9, 0.8 * height_scale, 0.9),
    );
}

// Board 09: trees and rocks fill both sides outside the playable area.
pub(super) fn spawn_boundaries(
    commands: &mut Commands,
    assets: &SceneAssets,
    blocked: &mut BlockedCells,
    lane: Entity,
    row_index: i32,
    seed: u64,
) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ row_index as u64 ^ 90);

    let grass = if row_index % 2 == 0 {
        &assets.grass[0]
    } else {
        &assets.grass[1]
    };

    for (edge_x, side) in [(config::WORLD_MIN_X - 1, -1), (config::WORLD_MAX_X + 1, 1)] {
        let side_grass_x = edge_x as f32 + side as f32 * 0.5;

        spawn_box(
            commands,
            lane,
            &assets.cube,
            grass,
            Vec3::new(side_grass_x, -0.05, 0.0),
            Vec3::new(2.0, 0.1, 1.0),
        );
    }

    let forests = [
        (
            config::WORLD_MIN_X - 2,
            -config::WORLD_PLAYABLE_HALF_WIDTH - 1,
        ),
        (
            config::WORLD_PLAYABLE_HALF_WIDTH + 1,
            config::WORLD_MAX_X + 2,
        ),
    ];

    for (start_x, end_x) in forests {
        for x in start_x..=end_x {
            blocked.0.insert(IVec3::new(x, 0, row_index));

            if rng.random_range(0..4) == 0 {
                spawn_box(
                    commands,
                    lane,
                    &assets.cube,
                    &assets.stone,
                    Vec3::new(x as f32, 0.4, 0.0),
                    Vec3::new(0.9, 0.8, 0.9),
                );
            } else {
                let height_scale = rng.random_range(0.8..1.4);

                spawn_tree(commands, assets, lane, x as f32, height_scale);
            }
        }
    }
}

pub(super) fn spawn_grass_obstacles(
    commands: &mut Commands,
    assets: &SceneAssets,
    blocked: &mut BlockedCells,
    lane_entity: Entity,
    row_index: i32,
    difficulty: f32,
    rng: &mut ChaCha8Rng,
) {
    // Keep the center column clear so there is always a route from the start.
    let obstacle_extra = difficulty * config::WORLD_OBSTACLE_EXTRA_PERCENT as f32;
    let obstacle_percent = config::WORLD_OBSTACLE_PERCENT + obstacle_extra.round() as i32;

    for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
        if x == 0 || rng.random_range(0..100) >= obstacle_percent {
            continue;
        }

        // Board 09: keep the terrain RNG sequence when the forest covers a cell.
        let is_tree = rng.random_range(0..2) == 0;
        let position = IVec3::new(x, 0, row_index);

        if blocked.0.insert(position) {
            let x = x as f32;

            if is_tree {
                spawn_tree(commands, assets, lane_entity, x, 1.0);
            } else {
                spawn_box(
                    commands,
                    lane_entity,
                    &assets.cube,
                    &assets.stone,
                    Vec3::new(x, 0.2, 0.0),
                    Vec3::new(0.65, 0.4, 0.65),
                );
            }
        }
    }
}
