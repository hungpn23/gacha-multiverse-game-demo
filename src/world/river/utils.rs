use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::RngExt;

use super::{
    components::Log,
    config::{
        LOG_DEPTH, LOG_HEIGHT, LOG_QTY, LOG_SUBMERGED_HEIGHT, LOG_WRAP_X, MAX_LOG_LENGTH, MAX_LOG_SPEED,
        MIN_LOG_LENGTH, MIN_LOG_SPEED,
    },
};
use crate::{
    common::traits::EntityName,
    world::{config::TILE_THICKNESS, resources::RowAssets},
};

pub(in crate::world) fn spawn_logs(commands: &mut Commands, assets: &RowAssets, rng: &mut ChaCha8Rng, row: Entity) {
    let direction = if rng.random_bool(0.5) { -1.0 } else { 1.0 };
    let speed = direction * rng.random_range(MIN_LOG_SPEED..MAX_LOG_SPEED);
    let spacing = 2.0 * LOG_WRAP_X / LOG_QTY as f32;
    let offset = rng.random_range(0.0..spacing);
    let log_y = (LOG_HEIGHT + TILE_THICKNESS) / 2.0 - LOG_SUBMERGED_HEIGHT;

    for index in 0..LOG_QTY {
        let x = -LOG_WRAP_X + offset + index as f32 * spacing;
        let length = rng.random_range(MIN_LOG_LENGTH..MAX_LOG_LENGTH);

        commands
            .spawn((
                Name::new(Log::entity_name()),
                ChildOf(row),
                Log { speed },
                Transform::from_xyz(x, log_y, 0.0).with_scale(Vec3::new(length, LOG_HEIGHT, LOG_DEPTH)),
                Visibility::default(),
            ))
            .with_child(WorldAssetRoot(assets.log_scene.clone()));
    }
}
