use std::f32::consts::PI;

use bevy::prelude::*;
use chacha20::ChaCha8Rng;

use super::{
    coin::utils::spawn_grass_coins,
    components::RowKind,
    config::{BEGIN_RANDOM_Z, TILE_THICKNESS},
    obstacles::{boundaries::spawn_boundaries, resources::BlockedCells, utils::spawn_grass_obstacles},
    rail::utils::spawn_rail,
    resources::{RowAssets, WorldGenerator},
    river::{systems::play_river_foam, utils::spawn_logs},
    road::utils::spawn_road,
};

pub(super) fn spawn_rows(
    commands: &mut Commands,
    generator: &mut WorldGenerator,
    assets: &RowAssets,
    blocked_cells: &mut BlockedCells,
    required_z: i32,
) {
    while let Some((z, kind)) = generator.next_row(required_z) {
        let grass_material = assets.grass.material_at(z);
        let row = spawn_row_ground(commands, assets, grass_material, z, kind);

        spawn_boundaries(commands, &assets.obstacles, grass_material, &mut generator.rng, row);
        spawn_row_contents(commands, assets, &mut generator.rng, blocked_cells, row, z, kind);
    }
}

fn spawn_row_ground(
    commands: &mut Commands,
    assets: &RowAssets,
    grass_material: &Handle<StandardMaterial>,
    z: i32,
    kind: RowKind,
) -> Entity {
    let mut row = commands.spawn((
        kind,
        Name::new(format!("{kind:?} row {z}")),
        Transform::from_xyz(0.0, -TILE_THICKNESS / 2.0, z as f32),
        Visibility::default(),
    ));
    let ground =
        |material: &Handle<StandardMaterial>| (Mesh3d(assets.ground_mesh.clone()), MeshMaterial3d(material.clone()));

    match kind {
        RowKind::Grass => row.insert(ground(grass_material)),
        RowKind::Road => row.insert(ground(&assets.road.ground)),
        RowKind::Rail => row.insert(ground(&assets.rail.ground)),
        RowKind::River => row.with_children(|parent| {
            let river_yaw = if z % 2 == 0 { 0.0 } else { PI };

            parent
                .spawn((
                    WorldAssetRoot(assets.river.scene.clone()),
                    Transform::from_rotation(Quat::from_rotation_y(river_yaw)),
                ))
                .observe(play_river_foam);
        }),
    };

    row.id()
}

fn spawn_row_contents(
    commands: &mut Commands,
    assets: &RowAssets,
    rng: &mut ChaCha8Rng,
    blocked_cells: &mut BlockedCells,
    row: Entity,
    z: i32,
    kind: RowKind,
) {
    match kind {
        RowKind::Grass if z <= BEGIN_RANDOM_Z => {
            spawn_grass_obstacles(commands, &assets.obstacles, rng, blocked_cells, row, z);
            spawn_grass_coins(commands, &assets.coin, rng, blocked_cells, row, z);
        }
        RowKind::Grass => {}
        RowKind::Road => spawn_road(commands, &assets.road, rng, row, z),
        RowKind::Rail => spawn_rail(commands, &assets.rail, rng, row),
        RowKind::River => spawn_logs(commands, &assets.river, rng, row),
    }
}
