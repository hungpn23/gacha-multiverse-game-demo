use bevy::prelude::*;

use super::{
    components::RowKind,
    config::{AMBIENT_LIGHT_BRIGHTNESS, ROWS_AHEAD_OF_PLAYER, ROWS_BEHIND_CAMERA},
    obstacles::resources::BlockedCells,
    resources::{RowAssets, WorldGenerator},
    utils::spawn_rows,
};
use crate::{camera::CameraRig, player::Player};

pub(super) fn setup_rows(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut animation_graphs: ResMut<Assets<AnimationGraph>>,
    camera_transf: Single<&Transform, With<Camera3d>>,
) {
    let mut generator = WorldGenerator::default();
    let assets = RowAssets::new(
        &asset_server,
        &mut meshes,
        &mut materials,
        &mut animation_graphs,
        camera_transf.back(),
    );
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

    *generator = WorldGenerator::default();
    *blocked_cells = BlockedCells::default();
    spawn_rows(
        &mut commands,
        &mut generator,
        &assets,
        &mut blocked_cells,
        -ROWS_AHEAD_OF_PLAYER,
    );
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
