use std::f32::consts::PI;

use bevy::prelude::*;

use super::{
    coin::utils::spawn_grass_coins,
    components::RowKind,
    config::{AMBIENT_LIGHT_BRIGHTNESS, BEGIN_RANDOM_Z, ROWS_AHEAD_OF_PLAYER, ROWS_BEHIND_CAMERA, TILE_THICKNESS},
    obstacles::{boundaries::spawn_boundaries, resources::BlockedCells, utils::spawn_grass_obstacles},
    rail::utils::spawn_rail,
    resources::{RowAssets, WorldGenerator},
    river::{systems::play_river_foam, utils::spawn_logs},
    road::utils::spawn_road,
};
use crate::{camera::CameraRig, player::Player};

pub(super) fn setup_rows(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut animation_graphs: ResMut<Assets<AnimationGraph>>,
) {
    let mut generator = WorldGenerator::default();
    let assets = RowAssets::new(&asset_server, &mut meshes, &mut materials, &mut animation_graphs);
    let mut blocked_cells = BlockedCells::default();

    spawn_rows(
        &mut commands,
        &mut generator,
        &assets,
        &mut blocked_cells,
        -ROWS_AHEAD_OF_PLAYER,
    );
    commands.insert_resource(blocked_cells);
    commands.insert_resource(generator);
    commands.insert_resource(assets);
}

pub(super) fn extend_rows(
    mut commands: Commands,
    mut generator: ResMut<WorldGenerator>,
    assets: Res<RowAssets>,
    mut blocked_cells: ResMut<BlockedCells>,
    player_components: Single<(&Player, &Transform)>,
) {
    let (player, player_transf) = player_components.into_inner();

    if player.just_landed {
        let player_z = player_transf.translation.z.round() as i32;
        let required_z = player_z - ROWS_AHEAD_OF_PLAYER;

        spawn_rows(&mut commands, &mut generator, &assets, &mut blocked_cells, required_z);
    }
}

pub(super) fn despawn_rows_behind_camera(
    mut commands: Commands,
    camera_rig: Res<CameraRig>,
    mut blocked_cells: ResMut<BlockedCells>,
    rows: Query<(Entity, &Transform), With<RowKind>>,
) {
    let max_z = camera_rig.anchor_z() + ROWS_BEHIND_CAMERA as f32;

    for (entity, transf) in &rows {
        if transf.translation.z > max_z {
            blocked_cells.remove_at_z(transf.translation.z as i32);
            commands.entity(entity).despawn();
        }
    }
}

pub(super) fn reset_rows(
    mut commands: Commands,
    mut generator: ResMut<WorldGenerator>,
    assets: Res<RowAssets>,
    mut blocked_cells: ResMut<BlockedCells>,
    spawned_rows: Query<Entity, With<RowKind>>,
) {
    for entity in &spawned_rows {
        commands.entity(entity).despawn();
    }

    generator.reset_row_counters();
    *blocked_cells = BlockedCells::default();
    spawn_rows(
        &mut commands,
        &mut generator,
        &assets,
        &mut blocked_cells,
        -ROWS_AHEAD_OF_PLAYER,
    );
}

fn spawn_rows(
    commands: &mut Commands,
    generator: &mut WorldGenerator,
    assets: &RowAssets,
    blocked_cells: &mut BlockedCells,
    required_z: i32,
) {
    while generator.next_z >= required_z {
        let z = generator.next_z;
        let kind = generator.next_kind();
        let grass_material = assets.grass.material_at(z);
        let material = match kind {
            RowKind::Grass => Some(grass_material),
            RowKind::Road => Some(&assets.road.ground),
            RowKind::Rail => Some(&assets.rail.ground),
            RowKind::River => None,
        };
        let mut row_commands = commands.spawn((
            kind,
            Name::new(format!("{kind:?} row {z}")),
            Transform::from_xyz(0.0, -TILE_THICKNESS / 2.0, z as f32),
            Visibility::default(),
        ));

        if let Some(material) = material {
            row_commands.insert((Mesh3d(assets.ground_mesh.clone()), MeshMaterial3d(material.clone())));
        } else {
            let river_yaw = if z % 2 == 0 { 0.0 } else { PI };

            row_commands.with_children(|parent| {
                parent
                    .spawn((
                        WorldAssetRoot(assets.river.scene.clone()),
                        Transform::from_rotation(Quat::from_rotation_y(river_yaw)),
                    ))
                    .observe(play_river_foam);
            });
        }

        let row = row_commands.id();

        spawn_boundaries(commands, &assets.obstacles, grass_material, &mut generator.rng, row);

        if kind == RowKind::Grass && z <= BEGIN_RANDOM_Z {
            spawn_grass_obstacles(commands, &assets.obstacles, &mut generator.rng, blocked_cells, row, z);
            spawn_grass_coins(commands, &assets.coin, &mut generator.rng, blocked_cells, row, z);
        } else if kind == RowKind::Road {
            spawn_road(commands, &assets.road, &mut generator.rng, row, z);
        } else if kind == RowKind::Rail {
            spawn_rail(commands, &assets.rail, &mut generator.rng, row);
        } else if kind == RowKind::River {
            spawn_logs(commands, &assets.river, &mut generator.rng, row);
        }

        generator.next_z -= 1;
    }
}

pub(super) fn spawn_light(mut commands: Commands, mut ambient_light: ResMut<GlobalAmbientLight>) {
    let mut transf = Transform::from_xyz(4.0, 8.0, 4.0);

    ambient_light.brightness = AMBIENT_LIGHT_BRIGHTNESS;
    transf.look_at(Vec3::ZERO, Vec3::Y);

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        transf,
    ));
}
