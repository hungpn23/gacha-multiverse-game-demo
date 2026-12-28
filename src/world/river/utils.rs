use bevy::prelude::*;

use super::{
    components::Log,
    config::{
        LOG_DEPTH, LOG_FLOAT_CENTER_Y, LOG_HEIGHT, MAX_LOG_COUNT, MAX_LOG_LENGTH, MAX_LOG_SPEED, MIN_LOG_COUNT,
        MIN_LOG_LENGTH, MIN_LOG_SPEED,
    },
    types::RiverAssets,
};
use crate::{common::traits::EntityName, world::utils::random_lane_positions};

pub(in crate::world) fn spawn_logs(commands: &mut Commands, assets: &RiverAssets, row: Entity) {
    let direction = if rand::random() { -1.0 } else { 1.0 };
    let velocity_x = direction * rand::random_range(MIN_LOG_SPEED..MAX_LOG_SPEED);
    let log_count = rand::random_range(MIN_LOG_COUNT..=MAX_LOG_COUNT);

    for x in random_lane_positions(log_count, MAX_LOG_LENGTH) {
        let length = rand::random_range(MIN_LOG_LENGTH..MAX_LOG_LENGTH);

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
