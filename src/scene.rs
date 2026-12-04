use std::collections::HashSet;

use bevy::{light::CascadeShadowConfigBuilder, prelude::*};
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

use crate::{camera::CameraRig, config, game::GameState, player::Player};

pub struct ScenePlugin;

#[derive(Default, Resource)]
pub struct BlockedCells(pub HashSet<IVec2>);

#[derive(Component)]
struct Lane {
    row_index: i32,
}

#[derive(Component)]
pub struct Road;

#[derive(Component)]
struct River;

#[derive(Component)]
struct Log {
    speed: f32,
    row_index: i32,
}

#[derive(Component)]
struct Coin {
    position: IVec2,
}

#[derive(Component)]
struct CoinLabel;

#[derive(Default, Resource)]
struct CoinCount(u32);

#[derive(Component)]
struct Vehicle {
    speed: f32,
    row_index: i32,
    half_length: f32,
}

#[derive(Component)]
struct Train {
    time_in_cycle_seconds: f32,
    signal: Entity,
}

#[derive(Component)]
struct RailSignal;

#[derive(Resource)]
struct WorldGenerator {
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

#[derive(Resource)]
struct SceneAssets {
    cube: Handle<Mesh>,
    grass: [Handle<StandardMaterial>; 2],
    road: Handle<StandardMaterial>,
    stripe: Handle<StandardMaterial>,
    rail_ground: Handle<StandardMaterial>,
    rail_metal: Handle<StandardMaterial>,
    water: Handle<StandardMaterial>,
    coin: Handle<StandardMaterial>,
    signal: Handle<StandardMaterial>,
    vehicle_colors: [Handle<StandardMaterial>; 3],
    vehicle_window: Handle<StandardMaterial>,
    wheel: Handle<StandardMaterial>,
    trunk: Handle<StandardMaterial>,
    foliage: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
}

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlockedCells>();
        app.init_resource::<WorldGenerator>();
        app.init_resource::<CoinCount>();
        app.insert_resource(ClearColor(Color::srgb(0.75, 0.86, 0.91)));
        app.insert_resource(GlobalAmbientLight {
            brightness: 250.0,
            ..default()
        });
        app.add_systems(Startup, setup_scene);
        app.add_systems(Startup, show_coin_count);
        app.add_systems(OnEnter(GameState::Playing), show_coin_hud);
        app.add_systems(OnExit(GameState::Playing), hide_coin_hud);

        let update_world = update_world.after(crate::camera::adjust_camera);

        app.add_systems(Update, update_world.run_if(in_state(GameState::Playing)));
        app.add_systems(Update, move_vehicles.run_if(in_state(GameState::Playing)));
        app.add_systems(Update, move_trains.run_if(in_state(GameState::Playing)));
        app.add_systems(Update, move_logs.run_if(in_state(GameState::Playing)));

        let ride_logs = ride_logs.after(move_logs);
        let ride_logs = ride_logs.after(crate::player::move_player);

        app.add_systems(Update, ride_logs.run_if(in_state(GameState::Playing)));

        let collision = check_vehicle_collision.after(move_vehicles);
        let collision = collision.after(move_trains);
        let collision = collision.after(crate::player::move_player);

        app.add_systems(Update, collision.run_if(in_state(GameState::Playing)));

        let collect_coins = collect_coins.after(crate::player::move_player);

        app.add_systems(Update, collect_coins.run_if(in_state(GameState::Playing)));
        app.add_systems(OnExit(GameState::GameOver), reset_world);
        app.add_systems(OnExit(GameState::GameOver), reset_coin_count);
    }
}

pub fn apply_matte_material(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 1.0,
        reflectance: 0.1,
        ..default()
    })
}

fn spawn_box(
    commands: &mut Commands,
    parent: Entity,
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    position: Vec3,
    size: Vec3,
) {
    let mut transform = Transform::from_translation(position);

    transform.scale = size;
    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        transform,
        ChildOf(parent),
    ));
}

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
fn spawn_boundaries(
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
            blocked.0.insert(IVec2::new(x, row_index));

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

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let assets = SceneAssets {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        grass: [
            apply_matte_material(&mut materials, Color::srgb(0.59, 0.78, 0.46)),
            apply_matte_material(&mut materials, Color::srgb(0.66, 0.83, 0.51)),
        ],
        road: apply_matte_material(&mut materials, Color::srgb(0.24, 0.29, 0.36)),
        stripe: apply_matte_material(&mut materials, Color::srgb(0.79, 0.83, 0.80)),
        rail_ground: apply_matte_material(&mut materials, Color::srgb(0.46, 0.40, 0.35)),
        rail_metal: apply_matte_material(&mut materials, Color::srgb(0.65, 0.67, 0.66)),
        water: apply_matte_material(&mut materials, Color::srgb(0.15, 0.49, 0.72)),
        coin: apply_matte_material(&mut materials, Color::srgb(1.0, 0.75, 0.05)),
        signal: apply_matte_material(&mut materials, Color::srgb(1.0, 0.03, 0.03)),
        vehicle_colors: [
            apply_matte_material(&mut materials, Color::srgb(0.80, 0.22, 0.20)),
            apply_matte_material(&mut materials, Color::srgb(0.20, 0.55, 0.80)),
            apply_matte_material(&mut materials, Color::srgb(0.76, 0.65, 0.24)),
        ],
        vehicle_window: apply_matte_material(&mut materials, Color::srgb(0.15, 0.20, 0.25)),
        wheel: apply_matte_material(&mut materials, Color::srgb(0.08, 0.08, 0.09)),
        trunk: apply_matte_material(&mut materials, Color::srgb(0.42, 0.28, 0.18)),
        foliage: apply_matte_material(&mut materials, Color::srgb(0.30, 0.57, 0.30)),
        stone: apply_matte_material(&mut materials, Color::srgb(0.55, 0.58, 0.58)),
    };

    commands.insert_resource(assets);

    let mut light_transform = Transform::from_xyz(4.0, 8.0, 4.0);

    light_transform.look_at(Vec3::ZERO, Vec3::Y);

    let shadow_config = CascadeShadowConfigBuilder {
        num_cascades: 1,
        minimum_distance: 25.0,
        maximum_distance: 60.0,
        ..default()
    };

    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        light_transform,
        shadow_config.build(),
    ));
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
            spawn_coin(commands, assets, lane_entity, IVec2::new(0, row_index));
        }

        return;
    }

    // Keep the center column clear so there is always a route from the start.
    let obstacle_extra = difficulty * config::WORLD_OBSTACLE_EXTRA_PERCENT as f32;
    let obstacle_percent = config::WORLD_OBSTACLE_PERCENT + obstacle_extra.round() as i32;

    for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
        if x == 0 || world.rng.random_range(0..100) >= obstacle_percent {
            continue;
        }

        // Board 09: keep the terrain RNG sequence when the forest covers a cell.
        let is_tree = world.rng.random_range(0..2) == 0;
        let position = IVec2::new(x, row_index);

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

    spawn_coins(
        commands,
        world.seed,
        blocked,
        assets,
        lane_entity,
        row_index,
    );
}

// Board 17: use a separate seed so coins never change the terrain layout.
fn spawn_coins(
    commands: &mut Commands,
    seed: u64,
    blocked: &BlockedCells,
    assets: &SceneAssets,
    lane: Entity,
    row_index: i32,
) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ row_index as u64 ^ 17);

    for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
        let position = IVec2::new(x, row_index);

        if blocked.0.contains(&position) {
            continue;
        }

        if rng.random_range(0..100) >= config::WORLD_COIN_PERCENT {
            continue;
        }

        spawn_coin(commands, assets, lane, position);
    }
}

fn spawn_coin(commands: &mut Commands, assets: &SceneAssets, lane: Entity, position: IVec2) {
    let mut transform = Transform::from_xyz(position.x as f32, 0.45, 0.0);

    transform.scale = Vec3::new(0.42, 0.65, 0.15);
    commands.spawn((
        Coin { position },
        Mesh3d(assets.cube.clone()),
        MeshMaterial3d(assets.coin.clone()),
        transform,
        ChildOf(lane),
    ));
}

fn show_coin_count(mut commands: Commands) {
    commands.spawn((
        CoinLabel,
        Visibility::Hidden,
        Text::new("Coin: 0"),
        TextFont {
            font_size: FontSize::Px(36.0),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: px(20),
            right: px(24),
            ..default()
        },
    ));
}

fn show_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
    **label = Visibility::Inherited;
}

fn hide_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
    **label = Visibility::Hidden;
}

fn collect_coins(
    mut commands: Commands,
    player: Single<&Player>,
    coins: Query<(Entity, &Coin)>,
    mut count: ResMut<CoinCount>,
    mut label: Single<&mut Text, With<CoinLabel>>,
) {
    if player.is_hopping() {
        return;
    }

    for (entity, coin) in &coins {
        if coin.position != player.grid_position {
            continue;
        }

        let mut coin_entity = commands.entity(entity);

        coin_entity.despawn();
        count.0 += 1;
        label.0 = format!("Coin: {}", count.0);
    }
}

fn reset_coin_count(mut count: ResMut<CoinCount>, mut label: Single<&mut Text, With<CoinLabel>>) {
    count.0 = 0;
    label.0 = "Coin: 0".to_string();
}

// Board 11: use a separate seed per road so traffic does not change later terrain.
fn spawn_traffic(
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
fn spawn_railway(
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

fn move_trains(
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

fn move_vehicles(time: Res<Time>, mut vehicles: Query<(&Vehicle, &mut Transform), Without<Train>>) {
    let width = config::TRAFFIC_WRAP_X * 2.0;

    for (vehicle, mut transform) in &mut vehicles {
        let x = transform.translation.x + vehicle.speed * time.delta_secs();

        transform.translation.x =
            (x + config::TRAFFIC_WRAP_X).rem_euclid(width) - config::TRAFFIC_WRAP_X;
    }
}

// Board 15: logs in the same river row share a direction and speed.
fn spawn_logs(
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

fn move_logs(time: Res<Time>, mut logs: Query<(&Log, &mut Transform)>) {
    let width = config::LOG_WRAP_X * 2.0;

    for (log, mut transform) in &mut logs {
        let x = transform.translation.x + log.speed * time.delta_secs();

        transform.translation.x = (x + config::LOG_WRAP_X).rem_euclid(width) - config::LOG_WRAP_X;
    }
}

// Board 09, 16: logs carry the player until a tree or rock blocks the way.
fn ride_logs(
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

    let row_index = player.grid_position.y;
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
        let next_cell = IVec2::new(next_x.round() as i32, row_index);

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
        player.grid_position.x = transform.translation.x.round() as i32;
        transform.translation.y = log_transform.translation.y + log_transform.scale.y / 2.0;
        return;
    }

    player.riding_log_entity = None;
    transform.translation.y = -0.25;
    transform.scale = Vec3::new(1.1, 0.4, 1.1);
    next_state.set(GameState::GameOver);
}

// Board 13, 14: compare horizontal bounds only with visible vehicles on the player's row.
fn check_vehicle_collision(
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

fn update_world(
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
            blocked.0.retain(|cell| cell.y != lane.row_index);
            commands.entity(entity).despawn();
        }
    }

    let minimum_required_row_index = player.grid_position.y - config::WORLD_AHEAD_ROWS;

    while world.next_row_to_spawn >= minimum_required_row_index {
        let row_index = world.next_row_to_spawn;

        spawn_lane(&mut commands, &mut world, &mut blocked, &assets, row_index);
        world.next_row_to_spawn -= 1;
    }
}

fn reset_world(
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
