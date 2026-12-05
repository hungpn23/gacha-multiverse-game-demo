use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

use crate::{config, game::GameState, player::Player};

use super::{BlockedCells, Lane, visuals::SceneAssets};

#[derive(Component)]
pub(super) struct River;

#[derive(Component)]
pub(super) struct Log {
    speed: f32,
    row_index: i32,
}

// Board 15: logs in the same river row share a direction and speed.
pub(super) fn spawn_logs(
    commands: &mut Commands,
    seed: u64,
    assets: &SceneAssets,
    lane: Entity,
    row_index: i32,
) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ row_index as u64 ^ 15);

    let direction = if rng.random_range(0..2) == 0 {
        -1.0
    } else {
        1.0
    };

    let speed = direction * rng.random_range(0.8..1.5);
    let phase = rng.random_range(0.0..config::LOG_SPACING);
    let count = (2.0 * config::LOG_WRAP_X / config::LOG_SPACING) as i32;

    for index in 0..count {
        let x = -config::LOG_WRAP_X + phase + index as f32 * config::LOG_SPACING;
        let length = rng.random_range(2.4..4.0);
        let mut transform = Transform::from_xyz(x, 0.18, 0.0);

        transform.scale = Vec3::new(length, 0.36, 0.8);
        commands.spawn((
            Log { speed, row_index },
            Mesh3d(assets.cube.clone()),
            MeshMaterial3d(assets.trunk.clone()),
            transform,
            ChildOf(lane),
        ));
    }
}

pub(super) fn move_logs(time: Res<Time>, mut logs: Query<(&Log, &mut Transform)>) {
    let width = config::LOG_WRAP_X * 2.0;

    for (log, mut transform) in &mut logs {
        let x = transform.translation.x + log.speed * time.delta_secs();

        transform.translation.x = (x + config::LOG_WRAP_X).rem_euclid(width) - config::LOG_WRAP_X;
    }
}

// Board 09, 16: logs carry the player until a tree or rock blocks the way.
pub(super) fn ride_logs(
    time: Res<Time>,
    blocked: Res<BlockedCells>,
    player: Single<(&mut Player, &mut Transform)>,
    rivers: Query<&Lane, With<River>>,
    logs: Query<(Entity, &Log, &Transform), Without<Player>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let (mut player, mut transform) = player.into_inner();

    if player.is_hopping() {
        return;
    }

    let row_index = player.position.z;
    let mut on_river = false;

    for river in &rivers {
        if river.row_index == row_index {
            on_river = true;
            break;
        }
    }

    if !on_river {
        player.riding_log_entity = None;
        return;
    }

    if let Some(log_entity) = player.riding_log_entity
        && let Ok((_, log, _)) = logs.get(log_entity)
    {
        let next_x = transform.translation.x + log.speed * time.delta_secs();
        let next_cell = IVec3::new(next_x.round() as i32, 0, row_index);

        if !blocked.0.contains(&next_cell) {
            transform.translation.x = next_x;
        }
    }

    for (entity, log, log_transform) in &logs {
        if log.row_index != row_index {
            continue;
        }

        let distance = (transform.translation.x - log_transform.translation.x).abs();
        let safe_half_length = log_transform.scale.x / 2.0 - config::PLAYER_COLLISION_HALF_WIDTH;

        if distance > safe_half_length {
            continue;
        }

        player.riding_log_entity = Some(entity);
        player.position.x = transform.translation.x.round() as i32;
        transform.translation.y = log_transform.translation.y + log_transform.scale.y / 2.0;
        return;
    }

    player.riding_log_entity = None;
    transform.translation.y = -0.25;
    transform.scale = Vec3::new(1.1, 0.4, 1.1);
    next_state.set(GameState::GameOver);
}
