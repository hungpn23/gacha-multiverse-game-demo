use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

use crate::{camera::CameraRig, config, player::Player};

use super::{
    BlockedCells, Lane,
    coins::{spawn_coin, spawn_coins},
    river::{River, spawn_logs},
    terrain::{spawn_boundaries, spawn_grass_obstacles},
    traffic::{Road, spawn_railway, spawn_traffic},
    visuals::{SceneAssets, spawn_box},
};

#[derive(Resource)]
pub(super) struct WorldGenerator {
    seed: u64,
    rng: ChaCha8Rng,
    next_row_to_spawn: i32,
    consecutive_hazards: u8,
    consecutive_rivers: u8,
}

impl Default for WorldGenerator {
    fn default() -> Self {
        let seed = config::WORLD_SEED;

        Self {
            seed,
            rng: ChaCha8Rng::seed_from_u64(seed),
            next_row_to_spawn: config::WORLD_BEHIND_ROWS,
            consecutive_hazards: 0,
            consecutive_rivers: 0,
        }
    }
}

fn spawn_lane(
    commands: &mut Commands,
    world: &mut WorldGenerator,
    blocked: &mut BlockedCells,
    assets: &SceneAssets,
    row_index: i32,
) {
    let lane = commands.spawn((
        Lane { row_index },
        Transform::from_xyz(0.0, 0.0, row_index as f32),
        Visibility::default(),
    ));
    let lane_entity = lane.id();

    spawn_boundaries(
        commands,
        assets,
        blocked,
        lane_entity,
        row_index,
        world.seed,
    );

    // Board 20: farther rows increase difficulty up to a fixed maximum.
    let distance = (-row_index - config::WORLD_SAFE_ROWS).max(0) as f32;
    let difficulty = (distance / config::DIFFICULTY_RAMP_ROWS).min(1.0);

    // Board 10, 14, 15: keep the opening safe and limit hazardous rows.
    let roll = if row_index <= -config::WORLD_SAFE_ROWS
        && world.consecutive_hazards < config::WORLD_MAX_CONSECUTIVE_HAZARD_ROWS
    {
        world.rng.random_range(0..100)
    } else {
        100
    };

    let is_road = roll < config::WORLD_ROAD_PERCENT;
    let is_rail = !is_road && roll < config::WORLD_ROAD_PERCENT + config::WORLD_RAIL_PERCENT;
    let is_river = !is_road
        && !is_rail
        && roll
            < config::WORLD_ROAD_PERCENT + config::WORLD_RAIL_PERCENT + config::WORLD_RIVER_PERCENT
        && world.consecutive_rivers < config::WORLD_MAX_CONSECUTIVE_RIVER_ROWS;

    if is_river {
        world.consecutive_rivers += 1;

        let mut lane = commands.entity(lane_entity);

        lane.insert(River);
    } else {
        world.consecutive_rivers = 0;
    }

    if is_road || is_rail || is_river {
        world.consecutive_hazards += 1;
    } else {
        world.consecutive_hazards = 0;
    }

    if is_road {
        let mut lane = commands.entity(lane_entity);

        lane.insert(Road);
    }

    let material = if is_road {
        &assets.road
    } else if is_rail {
        &assets.rail_ground
    } else if is_river {
        &assets.water
    } else if row_index % 2 == 0 {
        &assets.grass[0]
    } else {
        &assets.grass[1]
    };

    let width = (config::WORLD_MAX_X - config::WORLD_MIN_X + 1) as f32;
    let center = (config::WORLD_MIN_X + config::WORLD_MAX_X) as f32 / 2.0;

    spawn_box(
        commands,
        lane_entity,
        &assets.cube,
        material,
        Vec3::new(center, -0.05, 0.0),
        Vec3::new(width, 0.1, 1.0),
    );

    if is_road {
        for x in (config::WORLD_MIN_X..=config::WORLD_MAX_X).step_by(2) {
            spawn_box(
                commands,
                lane_entity,
                &assets.cube,
                &assets.stripe,
                Vec3::new(x as f32, 0.01, 0.43),
                Vec3::new(0.9, 0.02, 0.06),
            );
        }

        spawn_traffic(
            commands,
            world.seed,
            assets,
            lane_entity,
            row_index,
            difficulty,
        );
        return;
    }

    if is_rail {
        spawn_railway(commands, world.seed, assets, lane_entity, row_index);
        return;
    }

    if is_river {
        spawn_logs(commands, world.seed, assets, lane_entity, row_index);
        return;
    }

    if row_index > -config::WORLD_SAFE_ROWS {
        if row_index == -1 {
            spawn_coin(commands, assets, lane_entity, IVec3::new(0, 0, row_index));
        }

        return;
    }

    spawn_grass_obstacles(
        commands,
        assets,
        blocked,
        lane_entity,
        row_index,
        difficulty,
        &mut world.rng,
    );

    spawn_coins(
        commands,
        world.seed,
        blocked,
        assets,
        lane_entity,
        row_index,
    );
}

pub(super) fn update_world(
    mut commands: Commands,
    mut world: ResMut<WorldGenerator>,
    mut blocked: ResMut<BlockedCells>,
    assets: Res<SceneAssets>,
    lanes: Query<(Entity, &Lane)>,
    player: Single<&Player>,
    camera: Res<CameraRig>,
) {
    for (entity, lane) in &lanes {
        if lane.row_index as f32 > camera.scroll_anchor_z + config::WORLD_BEHIND_ROWS as f32 {
            blocked.0.retain(|cell| cell.z != lane.row_index);
            commands.entity(entity).despawn();
        }
    }

    let minimum_required_row_index = player.position.z - config::WORLD_AHEAD_ROWS;

    while world.next_row_to_spawn >= minimum_required_row_index {
        let row_index = world.next_row_to_spawn;

        spawn_lane(&mut commands, &mut world, &mut blocked, &assets, row_index);
        world.next_row_to_spawn -= 1;
    }
}

pub(super) fn reset_world(
    mut commands: Commands,
    lanes: Query<Entity, With<Lane>>,
    mut world: ResMut<WorldGenerator>,
    mut blocked: ResMut<BlockedCells>,
) {
    for entity in &lanes {
        commands.entity(entity).despawn();
    }

    blocked.0.clear();
    world.rng = ChaCha8Rng::seed_from_u64(world.seed);
    world.next_row_to_spawn = config::WORLD_BEHIND_ROWS;
    world.consecutive_hazards = 0;
    world.consecutive_rivers = 0;
}
