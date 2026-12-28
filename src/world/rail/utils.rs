use std::f32::consts::PI;

use bevy::{camera::primitives::Aabb, prelude::*};
use chacha20::ChaCha8Rng;
use rand::RngExt;

use super::{
    components::Train,
    config::{
        MAX_TRAIN_SPEED, MIN_TRAIN_SPEED, RAIL_BLINK_INTERVAL, TRAIN_SIZE, TRAIN_TRAVEL_LIMIT_X, TRAIN_WAIT_DURATION,
    },
    types::RailAssets,
};
use crate::{common::traits::EntityName, world::config::TILE_THICKNESS};

pub(in crate::world) fn spawn_rail(commands: &mut Commands, assets: &RailAssets, rng: &mut ChaCha8Rng, row: Entity) {
    let direction = if rng.random_bool(0.5) { -1.0 } else { 1.0 };
    let train_yaw = if direction < 0.0 { PI } else { 0.0 };
    let speed = direction * rng.random_range(MIN_TRAIN_SPEED..MAX_TRAIN_SPEED);
    let start_x = -direction * TRAIN_TRAVEL_LIMIT_X;
    let cycle_elapsed = rng.random_range(0.0..TRAIN_WAIT_DURATION);
    let train_y = (TRAIN_SIZE.y + TILE_THICKNESS) / 2.0;

    commands.spawn((
        ChildOf(row),
        WorldAssetRoot(assets.track_scene.clone()),
        Transform::from_xyz(0.0, TILE_THICKNESS / 2.0, 0.0),
    ));

    commands
        .spawn((
            Name::new(Train::entity_name()),
            ChildOf(row),
            Train {
                cycle_elapsed,
                speed,
                start_x,
            },
            Aabb::from_min_max(-TRAIN_SIZE / 2.0, TRAIN_SIZE / 2.0),
            Transform::from_xyz(start_x, train_y, 0.0),
            Visibility::Hidden,
        ))
        .with_child((
            WorldAssetRoot(assets.train_scene.clone()),
            Transform::from_rotation(Quat::from_rotation_y(train_yaw)),
        ));
}

pub(super) fn update_rail_warning(
    rail_material: &mut MeshMaterial3d<StandardMaterial>,
    assets: &RailAssets,
    cycle_elapsed: f32,
    travel_start_time: f32,
) {
    let is_warning = (TRAIN_WAIT_DURATION..travel_start_time).contains(&cycle_elapsed);
    let blink_elapsed = (cycle_elapsed - TRAIN_WAIT_DURATION).rem_euclid(2.0 * RAIL_BLINK_INTERVAL);
    let material = if is_warning && blink_elapsed < RAIL_BLINK_INTERVAL {
        &assets.warning
    } else {
        &assets.ground
    };

    if rail_material.0 != *material {
        rail_material.0 = material.clone();
    }
}

pub(super) fn update_train_motion(
    mut transf: Mut<Transform>,
    mut visibility: Mut<Visibility>,
    train: &Train,
    travel_start_time: f32,
) {
    let is_moving = train.cycle_elapsed >= travel_start_time;
    let next_x = train.start_x + train.speed * (train.cycle_elapsed - travel_start_time).max(0.0);

    visibility.set_if_neq(if is_moving {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });

    if transf.translation.x != next_x {
        transf.translation.x = next_x;
    }
}
