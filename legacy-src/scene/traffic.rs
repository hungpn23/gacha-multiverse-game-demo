use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

use crate::{config, game::GameState, player::Player};

use super::visuals::{SceneAssets, spawn_box};

#[derive(Component)]
pub(super) struct Road;

#[derive(Component)]
pub(super) struct Vehicle {
    speed: f32,
    row_index: i32,
    half_length: f32,
}

#[derive(Component)]
pub(super) struct Train {
    time_in_cycle_seconds: f32,
    signal: Entity,
}

#[derive(Component)]
pub(super) struct RailSignal;

// Board 11: use a separate seed per road so traffic does not change later terrain.
pub(super) fn spawn_traffic(
    commands: &mut Commands,
    seed: u64,
    assets: &SceneAssets,
    lane: Entity,
    row_index: i32,
    difficulty: f32,
) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ (row_index as u64));

    let direction = if rng.random_range(0..2) == 0 {
        -1.0
    } else {
        1.0
    };

    let speed_multiplier = 1.0 + difficulty * config::TRAFFIC_DIFFICULTY_SPEED_FACTOR;
    let speed = rng.random_range(config::TRAFFIC_MIN_SPEED..config::TRAFFIC_MAX_SPEED);
    let speed = direction * speed * speed_multiplier;
    let extra_count = difficulty * config::TRAFFIC_EXTRA_COUNT as f32;
    let count = config::TRAFFIC_BASE_COUNT + extra_count.round() as i32;
    let spacing = 2.0 * config::TRAFFIC_WRAP_X / count as f32;
    let phase = rng.random_range(0.0..spacing);

    for index in 0..count {
        let is_truck = index % 3 == 0;
        let length = if is_truck { 2.4 } else { 1.3 };
        let x = -config::TRAFFIC_WRAP_X + phase + index as f32 * spacing;
        let vehicle = commands.spawn((
            Vehicle {
                speed,
                row_index,
                half_length: length / 2.0,
            },
            Transform::from_xyz(x, 0.0, 0.0),
            Visibility::default(),
            ChildOf(lane),
        ));
        let vehicle = vehicle.id();
        let color = rng.random_range(0..assets.vehicle_colors.len());

        spawn_box(
            commands,
            vehicle,
            &assets.cube,
            &assets.vehicle_colors[color],
            Vec3::new(0.0, 0.36, 0.0),
            Vec3::new(length, 0.45, 0.72),
        );
        spawn_box(
            commands,
            vehicle,
            &assets.cube,
            &assets.vehicle_window,
            Vec3::new(direction * length * 0.2, 0.68, 0.0),
            Vec3::new(0.65, 0.28, 0.65),
        );

        for x in [-length * 0.32, length * 0.32] {
            spawn_box(
                commands,
                vehicle,
                &assets.cube,
                &assets.wheel,
                Vec3::new(x, 0.18, 0.0),
                Vec3::new(0.28, 0.3, 0.84),
            );
        }
    }
}

// Board 14: tracks, a flashing signal and a train share the lane's lifetime.
pub(super) fn spawn_railway(
    commands: &mut Commands,
    seed: u64,
    assets: &SceneAssets,
    lane: Entity,
    row_index: i32,
) {
    let width = (config::WORLD_MAX_X - config::WORLD_MIN_X + 1) as f32;
    let center = (config::WORLD_MIN_X + config::WORLD_MAX_X) as f32 / 2.0;

    for z in [-0.3, 0.3] {
        spawn_box(
            commands,
            lane,
            &assets.cube,
            &assets.rail_metal,
            Vec3::new(center, 0.04, z),
            Vec3::new(width, 0.08, 0.08),
        );
    }

    for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
        spawn_box(
            commands,
            lane,
            &assets.cube,
            &assets.trunk,
            Vec3::new(x as f32, 0.01, 0.0),
            Vec3::new(0.16, 0.04, 0.85),
        );
    }

    spawn_box(
        commands,
        lane,
        &assets.cube,
        &assets.wheel,
        Vec3::new(4.0, 0.45, 0.35),
        Vec3::new(0.14, 0.9, 0.14),
    );

    let mut signal_transform = Transform::from_xyz(4.0, 1.0, 0.35);

    signal_transform.scale = Vec3::splat(0.32);

    let signal = commands.spawn((
        RailSignal,
        Mesh3d(assets.cube.clone()),
        MeshMaterial3d(assets.signal.clone()),
        signal_transform,
        Visibility::Hidden,
        ChildOf(lane),
    ));
    let signal = signal.id();

    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ row_index as u64 ^ 14);

    let direction = if rng.random_range(0..2) == 0 {
        -1.0
    } else {
        1.0
    };

    let speed = direction * rng.random_range(40.0..44.0);
    let time_in_cycle_seconds = rng.random_range(0.0..config::TRAIN_WAIT);
    let train = commands.spawn((
        Train {
            time_in_cycle_seconds,
            signal,
        },
        Vehicle {
            speed,
            row_index,
            half_length: config::TRAIN_HALF_LENGTH,
        },
        Transform::from_xyz(
            -direction * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH),
            0.0,
            0.0,
        ),
        Visibility::Hidden,
        ChildOf(lane),
    ));
    let train = train.id();

    spawn_box(
        commands,
        train,
        &assets.cube,
        &assets.vehicle_colors[0],
        Vec3::new(0.0, 0.65, 0.0),
        Vec3::new(config::TRAIN_HALF_LENGTH * 2.0, 1.2, 0.8),
    );
    spawn_box(
        commands,
        train,
        &assets.cube,
        &assets.vehicle_window,
        Vec3::new(direction * 2.2, 1.0, 0.0),
        Vec3::new(0.8, 0.35, 0.82),
    );
}

pub(super) fn move_trains(
    time: Res<Time>,
    mut trains: Query<(&mut Train, &Vehicle, &mut Transform, &mut Visibility), Without<RailSignal>>,
    mut signals: Query<&mut Visibility, (With<RailSignal>, Without<Train>)>,
) {
    for (mut train, vehicle, mut transform, mut visibility) in &mut trains {
        let warning_end = config::TRAIN_WAIT + config::TRAIN_WARNING;
        let distance = 2.0 * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH);
        let travel_duration = distance / vehicle.speed.abs();
        let cycle = warning_end + travel_duration;

        train.time_in_cycle_seconds =
            (train.time_in_cycle_seconds + time.delta_secs()).rem_euclid(cycle);

        let warning = train.time_in_cycle_seconds >= config::TRAIN_WAIT
            && train.time_in_cycle_seconds < warning_end;
        let blinking = (train.time_in_cycle_seconds - config::TRAIN_WAIT).rem_euclid(0.4) < 0.2;

        if let Ok(mut signal) = signals.get_mut(train.signal) {
            *signal = if warning && blinking {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }

        let moving = train.time_in_cycle_seconds >= warning_end
            && train.time_in_cycle_seconds < warning_end + travel_duration;

        *visibility = if moving {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };

        if moving {
            let direction = vehicle.speed.signum();
            let start = -direction * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH);

            transform.translation.x =
                start + vehicle.speed * (train.time_in_cycle_seconds - warning_end);
        }
    }
}

pub(super) fn move_vehicles(
    time: Res<Time>,
    mut vehicles: Query<(&Vehicle, &mut Transform), Without<Train>>,
) {
    let width = config::TRAFFIC_WRAP_X * 2.0;

    for (vehicle, mut transform) in &mut vehicles {
        let x = transform.translation.x + vehicle.speed * time.delta_secs();

        transform.translation.x =
            (x + config::TRAFFIC_WRAP_X).rem_euclid(width) - config::TRAFFIC_WRAP_X;
    }
}

// Board 13, 14: compare horizontal bounds only with visible vehicles on the player's row.
pub(super) fn check_vehicle_collision(
    player_transform: Single<&mut Transform, With<Player>>,
    vehicles: Query<(&Vehicle, &Transform, &Visibility), Without<Player>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let mut player = player_transform.into_inner();
    let row_index = player.translation.z.round() as i32;

    for (vehicle, transform, visibility) in &vehicles {
        if *visibility == Visibility::Hidden {
            continue;
        }

        if vehicle.row_index != row_index {
            continue;
        }

        let distance = (player.translation.x - transform.translation.x).abs();

        if distance > vehicle.half_length + config::PLAYER_COLLISION_HALF_WIDTH {
            continue;
        }

        player.scale = Vec3::new(1.25, 0.15, 1.25);
        next_state.set(GameState::GameOver);
        return;
    }
}
