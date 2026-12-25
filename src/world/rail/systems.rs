use bevy::prelude::*;

use crate::{
    common::traits::EntityName,
    world::{
        TILE_SIZE,
        config::{FLOOR_HALF_LEN, TILE_THICKNESS},
    },
};

use super::{
    components::Train,
    config::{
        RAIL_COLOR, TEST_RAIL_ROW, TRAIN_COLOR, TRAIN_SIZE, TRAIN_SPEED, TRAIN_START_X, TRAIN_WAIT_SECS,
        TRAIN_WARNING_SECS,
    },
    utils::{update_rail_warning, update_train_motion},
};

pub(in crate::world) fn spawn_test_railway(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let rail_z = TEST_RAIL_ROW * TILE_SIZE;
    let rail_len = (FLOOR_HALF_LEN * 2.0 + 1.0) * TILE_SIZE;
    let rail_material = materials.add(StandardMaterial::from_color(RAIL_COLOR));

    commands.spawn((
        Name::new("Railway"),
        Mesh3d(meshes.add(Cuboid::new(rail_len, TILE_THICKNESS, TILE_SIZE))),
        MeshMaterial3d(rail_material.clone()),
        Transform::from_xyz(0.0, -TILE_THICKNESS / 2.0, rail_z),
    ));

    commands.spawn((
        Name::new(Train::entity_name()),
        Train {
            cycle_elapsed_secs: 0.0,
            rail_material,
        },
        Mesh3d(meshes.add(Cuboid::from_size(TRAIN_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(TRAIN_COLOR))),
        Transform::from_xyz(TRAIN_START_X, TRAIN_SIZE.y / 2.0, rail_z),
        Visibility::Hidden,
    ));
}

pub(in crate::world) fn move_trains(
    time: Res<Time>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut trains: Query<(&mut Train, &mut Transform, &mut Visibility)>,
) {
    let delta_secs = time.delta_secs();
    let wait_warning_secs = TRAIN_WAIT_SECS + TRAIN_WARNING_SECS;
    let travel_duration_secs = 2.0 * TRAIN_START_X.abs() / TRAIN_SPEED.abs();
    let cycle_duration_secs = wait_warning_secs + travel_duration_secs;

    for (mut train, transform, visibility) in &mut trains {
        train.cycle_elapsed_secs = (train.cycle_elapsed_secs + delta_secs).rem_euclid(cycle_duration_secs);

        update_rail_warning(&mut materials, &train, wait_warning_secs);
        update_train_motion(transform, visibility, train.cycle_elapsed_secs, wait_warning_secs);
    }
}

pub(in crate::world) fn reset_trains(mut trains: Query<&mut Train>) {
    for mut train in &mut trains {
        train.cycle_elapsed_secs = 0.0;
    }
}
