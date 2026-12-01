use std::collections::HashSet;

use bevy::{light::CascadeShadowConfigBuilder, prelude::*};
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

use crate::{camera::CameraRig, config, game::GameState, player::Player};

pub struct ScenePlugin;

#[derive(Default, Resource)]
pub(crate) struct BlockedCells(pub(crate) HashSet<IVec2>);

#[derive(Component)]
struct Lane {
    z_index: i32,
}

#[derive(Component)]
pub(crate) struct Road;

#[derive(Resource)]
struct WorldGen {
    seed: u64,
    rng: ChaCha8Rng,
    next_row: i32,
    consecutive_roads: u8,
}

impl Default for WorldGen {
    fn default() -> Self {
        let seed = config::WORLD_SEED;
        Self {
            seed,
            rng: ChaCha8Rng::seed_from_u64(seed),
            next_row: config::WORLD_BEHIND_ROWS,
            consecutive_roads: 0,
        }
    }
}

#[derive(Resource)]
struct SceneAssets {
    cube: Handle<Mesh>,
    grass: [Handle<StandardMaterial>; 2],
    road: Handle<StandardMaterial>,
    stripe: Handle<StandardMaterial>,
    trunk: Handle<StandardMaterial>,
    foliage: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
}

impl Plugin for ScenePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlockedCells>();
        app.init_resource::<WorldGen>();
        app.insert_resource(ClearColor(Color::srgb(0.75, 0.86, 0.91)));
        app.insert_resource(GlobalAmbientLight {
            brightness: 250.0,
            ..default()
        });
        app.add_systems(Startup, setup_scene);
        let update_world = update_world.after(crate::camera::adjust_camera);
        app.add_systems(Update, update_world.run_if(in_state(GameState::Playing)));
        app.add_systems(OnExit(GameState::GameOver), reset_world);
    }
}

pub(crate) fn matte_material(
    materials: &mut Assets<StandardMaterial>,
    color: Color,
) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial {
        base_color: color,
        perceptual_roughness: 1.0,
        metallic: 0.0,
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

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let assets = SceneAssets {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        grass: [
            matte_material(&mut materials, Color::srgb(0.59, 0.78, 0.46)),
            matte_material(&mut materials, Color::srgb(0.66, 0.83, 0.51)),
        ],
        road: matte_material(&mut materials, Color::srgb(0.24, 0.29, 0.36)),
        stripe: matte_material(&mut materials, Color::srgb(0.79, 0.83, 0.80)),
        trunk: matte_material(&mut materials, Color::srgb(0.42, 0.28, 0.18)),
        foliage: matte_material(&mut materials, Color::srgb(0.30, 0.57, 0.30)),
        stone: matte_material(&mut materials, Color::srgb(0.55, 0.58, 0.58)),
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
    world: &mut WorldGen,
    blocked: &mut BlockedCells,
    assets: &SceneAssets,
    z_index: i32,
) {
    let lane = commands.spawn((
        Lane { z_index },
        Transform::from_xyz(0.0, 0.0, z_index as f32),
        Visibility::default(),
    ));
    let lane_entity = lane.id();
    // Board 10: keep the opening safe and insert grass after three roads.
    let is_road = z_index <= -config::WORLD_SAFE_ROWS
        && world.consecutive_roads < config::WORLD_MAX_ROAD_ROWS
        && world.rng.random_range(0..100) < config::WORLD_ROAD_PERCENT;
    if is_road {
        world.consecutive_roads += 1;
        let mut lane = commands.entity(lane_entity);
        lane.insert(Road);
    } else {
        world.consecutive_roads = 0;
    }
    let material = if is_road {
        &assets.road
    } else if z_index % 2 == 0 {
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
        return;
    }

    if z_index > -config::WORLD_SAFE_ROWS {
        return;
    }

    // Keep the center column clear so there is always a route from the start.
    for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
        if x == 0 || world.rng.random_range(0..100) >= config::WORLD_OBSTACLE_PERCENT {
            continue;
        }
        blocked.0.insert(IVec2::new(x, z_index));
        let x = x as f32;

        if world.rng.random_range(0..2) == 0 {
            spawn_box(
                commands,
                lane_entity,
                &assets.cube,
                &assets.trunk,
                Vec3::new(x, 0.35, 0.0),
                Vec3::new(0.3, 0.7, 0.3),
            );
            spawn_box(
                commands,
                lane_entity,
                &assets.cube,
                &assets.foliage,
                Vec3::new(x, 1.0, 0.0),
                Vec3::new(0.9, 0.8, 0.9),
            );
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

fn update_world(
    mut commands: Commands,
    mut world: ResMut<WorldGen>,
    mut blocked: ResMut<BlockedCells>,
    assets: Res<SceneAssets>,
    lanes: Query<(Entity, &Lane)>,
    player: Single<&Player>,
    camera: Res<CameraRig>,
) {
    for (entity, lane) in &lanes {
        if lane.z_index as f32 > camera.scroll_z + config::WORLD_BEHIND_ROWS as f32 {
            blocked.0.retain(|cell| cell.y != lane.z_index);
            commands.entity(entity).despawn();
        }
    }

    let furthest_needed = player.grid_position.y - config::WORLD_AHEAD_ROWS;
    while world.next_row >= furthest_needed {
        let z_index = world.next_row;
        spawn_lane(&mut commands, &mut world, &mut blocked, &assets, z_index);
        world.next_row -= 1;
    }
}

fn reset_world(
    mut commands: Commands,
    lanes: Query<Entity, With<Lane>>,
    mut world: ResMut<WorldGen>,
    mut blocked: ResMut<BlockedCells>,
) {
    for entity in &lanes {
        commands.entity(entity).despawn();
    }
    blocked.0.clear();
    world.rng = ChaCha8Rng::seed_from_u64(world.seed);
    world.next_row = config::WORLD_BEHIND_ROWS;
    world.consecutive_roads = 0;
}
