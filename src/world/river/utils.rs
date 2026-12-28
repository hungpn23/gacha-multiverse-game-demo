use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::RngExt;

use super::{
    components::Log,
    config::{
        LOG_COUNT, LOG_DEPTH, LOG_FLOAT_CENTER_Y, LOG_HEIGHT, LOG_WRAP_X, MAX_LOG_LENGTH, MAX_LOG_SPEED,
        MIN_LOG_LENGTH, MIN_LOG_SPEED,
    },
};
use crate::{common::traits::EntityName, world::resources::RowAssets};

pub(in crate::world) fn spawn_logs(commands: &mut Commands, assets: &RowAssets, rng: &mut ChaCha8Rng, row: Entity) {
    let direction = if rng.random_bool(0.5) { -1.0 } else { 1.0 };
    let velocity_x = direction * rng.random_range(MIN_LOG_SPEED..MAX_LOG_SPEED);
    let spacing = 2.0 * LOG_WRAP_X / LOG_COUNT as f32;
    let offset = rng.random_range(0.0..spacing);

    for index in 0..LOG_COUNT {
        let x = -LOG_WRAP_X + offset + index as f32 * spacing;
        let length = rng.random_range(MIN_LOG_LENGTH..MAX_LOG_LENGTH);

        commands
            .spawn((
                Name::new(Log::entity_name()),
                ChildOf(row),
                Log::new(velocity_x),
                Transform::from_xyz(x, LOG_FLOAT_CENTER_Y, 0.0).with_scale(Vec3::new(length, LOG_HEIGHT, LOG_DEPTH)),
                Visibility::default(),
            ))
            .with_child(WorldAssetRoot(assets.log_scene.clone()));
    }
}
