use std::f32::consts::PI;

use bevy::{light::NotShadowCaster, prelude::*};

use super::{
    coin::utils::spawn_grass_coins,
    components::RowKind,
    config::{ROW_HALF_WIDTH, ROW_WIDTH, SIDE_OVERLAY_HEIGHT, SIDE_OVERLAY_WIDTH, TILE_THICKNESS},
    obstacles::{resources::BlockedCells, utils::spawn_grass_obstacles},
    rail::utils::spawn_rail,
    resources::{RowAssets, WorldGenerator},
    river::{systems::play_river_foam, utils::spawn_logs},
    road::utils::spawn_road,
    types::RowLayout,
};

pub(super) fn spawn_rows(
    commands: &mut Commands,
    generator: &mut WorldGenerator,
    assets: &RowAssets,
    blocked_cells: &mut BlockedCells,
    required_z: i32,
) {
    while let Some(layout) = generator.next_row(required_z) {
        let row = spawn_row_ground(commands, assets, layout.z, layout.kind);

        spawn_row_contents(commands, assets, blocked_cells, row, layout);
    }
}

pub(super) fn wrap_x(x: f32) -> f32 {
    (x + ROW_HALF_WIDTH).rem_euclid(ROW_WIDTH) - ROW_HALF_WIDTH
}

pub(super) fn random_lane_positions(count: i32, max_length: f32) -> impl Iterator<Item = f32> {
    let slot_width = ROW_WIDTH / count as f32;
    let first_slot_x = -ROW_HALF_WIDTH + rand::random_range(0.0..slot_width);
    let max_slot_offset = slot_width - max_length;

    (0..count).map(move |index| {
        let x = first_slot_x + index as f32 * slot_width + rand::random_range(0.0..=max_slot_offset);

        wrap_x(x)
    })
}

fn spawn_row_ground(commands: &mut Commands, assets: &RowAssets, z: i32, kind: RowKind) -> Entity {
    let mut row = commands.spawn((
        kind,
        Name::new(format!("{kind:?} row {z}")),
        Transform::from_xyz(0.0, -TILE_THICKNESS / 2.0, z as f32),
        Visibility::default(),
    ));
    let ground =
        |material: &Handle<StandardMaterial>| (Mesh3d(assets.ground_mesh.clone()), MeshMaterial3d(material.clone()));

    match kind {
        RowKind::Grass => row.insert(ground(assets.grass.material_at(z))),
        RowKind::Road => row.insert(ground(&assets.road.ground)),
        RowKind::Rail => row.insert(ground(&assets.rail.ground)),
        RowKind::River => row.with_children(|parent| {
            let river_yaw = if rand::random() { 0.0 } else { PI };

            parent
                .spawn((
                    WorldAssetRoot(assets.river.scene.clone()),
                    Transform::from_rotation(Quat::from_rotation_y(river_yaw)),
                ))
                .observe(play_river_foam);
        }),
    };

    let overlay_x = ROW_HALF_WIDTH - SIDE_OVERLAY_WIDTH / 2.0;
    let overlay_y = TILE_THICKNESS / 2.0 + SIDE_OVERLAY_HEIGHT;

    for x in [-overlay_x, overlay_x] {
        row.with_child((
            assets.side_overlay.clone(),
            Transform::from_xyz(x, overlay_y, 0.0),
            NotShadowCaster,
        ));
    }

    row.id()
}

fn spawn_row_contents(
    commands: &mut Commands,
    assets: &RowAssets,
    blocked_cells: &mut BlockedCells,
    row: Entity,
    layout: RowLayout,
) {
    match layout.kind {
        RowKind::Grass => {
            if let Some(path_columns) = layout.path_columns {
                spawn_grass_obstacles(commands, &assets.obstacles, path_columns, blocked_cells, row, layout.z);
                spawn_grass_coins(commands, &assets.coin, blocked_cells, row, layout.z);
            }
        }
        RowKind::Road => spawn_road(commands, &assets.road, row, layout.z),
        RowKind::Rail => spawn_rail(commands, &assets.rail, row),
        RowKind::River => spawn_logs(commands, &assets.river, row),
    }
}
