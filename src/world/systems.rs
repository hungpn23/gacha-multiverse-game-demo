use bevy::prelude::*;

use super::{
    components::RowKind,
    config::{
        GRASS_DARK_GREEN, GRASS_LIGHT_GREEN, RIVER_COLOR, ROAD_COLOR, ROW_WIDTH, ROWS_AHEAD_Z, ROWS_MAX_Z,
        TILE_THICKNESS,
    },
    obstacles::{
        boundaries::spawn_boundaries,
        config::{STONE_COLOR, TREE_FOLIAGE_COLOR},
    },
    rail::config::RAIL_COLOR,
    resources::{RowAssets, WorldGenerator},
};
use crate::{camera::CameraRig, player::Player};

pub(super) fn setup_rows(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut generator = WorldGenerator::default();
    let assets = RowAssets {
        mesh: meshes.add(Cuboid::new(ROW_WIDTH, TILE_THICKNESS, 1.0)),
        boundary_cube: meshes.add(Cuboid::from_size(Vec3::ONE)),
        stone: materials.add(StandardMaterial::from_color(STONE_COLOR)),
        tree: materials.add(StandardMaterial::from_color(TREE_FOLIAGE_COLOR)),
        light_grass: materials.add(StandardMaterial::from_color(GRASS_LIGHT_GREEN)),
        dark_grass: materials.add(StandardMaterial::from_color(GRASS_DARK_GREEN)),
        road: materials.add(StandardMaterial::from_color(ROAD_COLOR)),
        rail: materials.add(StandardMaterial::from_color(RAIL_COLOR)),
        river: materials.add(StandardMaterial::from_color(RIVER_COLOR)),
    };

    spawn_rows(&mut commands, &mut generator, &assets, -ROWS_AHEAD_Z);
    commands.insert_resource(generator);
    commands.insert_resource(assets);
}

pub(super) fn extend_rows(
    mut commands: Commands,
    mut generator: ResMut<WorldGenerator>,
    assets: Res<RowAssets>,
    player_components: Single<(&Player, &Transform)>,
) {
    let (player, player_transf) = player_components.into_inner();

    if player.just_landed {
        let player_z = player_transf.translation.z.round() as i32;
        let required_z = player_z - ROWS_AHEAD_Z;

        spawn_rows(&mut commands, &mut generator, &assets, required_z);
    }
}

pub(super) fn despawn_rows_behind_camera(
    mut commands: Commands,
    camera_rig: Res<CameraRig>,
    rows: Query<(Entity, &Transform), With<RowKind>>,
) {
    let max_z = camera_rig.anchor_z() + ROWS_MAX_Z as f32;

    for (entity, transf) in &rows {
        if transf.translation.z > max_z {
            commands.entity(entity).despawn();
        }
    }
}

pub(super) fn reset_rows(
    mut commands: Commands,
    mut generator: ResMut<WorldGenerator>,
    assets: Res<RowAssets>,
    spawned_rows: Query<Entity, With<RowKind>>,
) {
    for entity in &spawned_rows {
        commands.entity(entity).despawn();
    }

    generator.reset_state();
    spawn_rows(&mut commands, &mut generator, &assets, -ROWS_AHEAD_Z);
}

fn spawn_rows(commands: &mut Commands, generator: &mut WorldGenerator, assets: &RowAssets, required_z: i32) {
    while generator.next_z >= required_z {
        let z = generator.next_z;
        let kind = generator.choose_kind();
        let material = match kind {
            RowKind::Grass if z % 2 == 0 => &assets.dark_grass,
            RowKind::Grass => &assets.light_grass,
            RowKind::Road => &assets.road,
            RowKind::Rail => &assets.rail,
            RowKind::River => &assets.river,
        };

        let row = commands
            .spawn((
                kind,
                Name::new(format!("{kind:?} row {z}")),
                Mesh3d(assets.mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_xyz(0.0, -TILE_THICKNESS / 2.0, z as f32),
            ))
            .id();

        spawn_boundaries(commands, assets, &mut generator.rng, row, z);
        generator.next_z -= 1;
    }
}

pub(super) fn spawn_light(mut commands: Commands) {
    let mut transform = Transform::from_xyz(4.0, 8.0, 4.0);

    transform.look_at(Vec3::ZERO, Vec3::Y);

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        transform,
    ));
}
