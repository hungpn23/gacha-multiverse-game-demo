use bevy::prelude::*;

use super::{
    coin::types::CoinAssets,
    components::RowKind,
    config::{
        BEGIN_RANDOM_Z, BOUNDARY_LINE_COLOR, BOUNDARY_LINE_WIDTH, MAX_CONSECUTIVE_HAZARDS, RAIL_ROLL_END,
        RIVER_ROLL_END, ROAD_ROLL_END, ROW_WIDTH, ROWS_BEHIND_CAMERA, TILE_THICKNESS,
    },
    obstacles::types::ObstacleAssets,
    rail::types::RailAssets,
    river::types::RiverAssets,
    road::types::RoadAssets,
    types::{GrassAssets, RowLayout},
};

#[derive(Resource)]
pub(super) struct WorldGenerator {
    next_z: i32,
    consecutive_hazards: u8,
}

impl Default for WorldGenerator {
    fn default() -> Self {
        Self {
            next_z: ROWS_BEHIND_CAMERA,
            consecutive_hazards: 0,
        }
    }
}

impl WorldGenerator {
    pub(super) fn next_row(&mut self, required_z: i32) -> Option<RowLayout> {
        if self.next_z < required_z {
            return None;
        }

        let z = self.next_z;
        let kind = self.choose_row_kind();
        if kind == RowKind::Grass {
            self.consecutive_hazards = 0;
        } else {
            self.consecutive_hazards += 1;
        }

        self.next_z -= 1;
        Some(RowLayout { z, kind })
    }

    fn choose_row_kind(&self) -> RowKind {
        if self.next_z > BEGIN_RANDOM_Z || self.consecutive_hazards >= MAX_CONSECUTIVE_HAZARDS {
            return RowKind::Grass;
        }

        match rand::random_range(0..100) {
            0..ROAD_ROLL_END => RowKind::Road,
            ROAD_ROLL_END..RAIL_ROLL_END => RowKind::Rail,
            RAIL_ROLL_END..RIVER_ROLL_END => RowKind::River,
            _ => RowKind::Grass,
        }
    }
}

#[derive(Resource)]
pub(super) struct RowAssets {
    pub(super) ground_mesh: Handle<Mesh>,
    pub(super) boundary_line: (Mesh3d, MeshMaterial3d<StandardMaterial>),
    pub(super) grass: GrassAssets,
    pub(super) road: RoadAssets,
    pub(super) rail: RailAssets,
    pub(super) river: RiverAssets,
    pub(super) coin: CoinAssets,
    pub(super) obstacles: ObstacleAssets,
}

impl RowAssets {
    pub(super) fn new(
        asset_server: &AssetServer,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
        animation_graphs: &mut Assets<AnimationGraph>,
    ) -> Self {
        Self {
            ground_mesh: meshes.add(Cuboid::new(ROW_WIDTH, TILE_THICKNESS, 1.0)),
            boundary_line: (
                Mesh3d(meshes.add(Plane3d::default().mesh().size(BOUNDARY_LINE_WIDTH, 1.0))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: BOUNDARY_LINE_COLOR,
                    unlit: true,
                    ..default()
                })),
            ),
            grass: GrassAssets::new(materials),
            road: RoadAssets::new(asset_server, meshes, materials),
            rail: RailAssets::new(asset_server, materials),
            river: RiverAssets::new(asset_server, animation_graphs),
            coin: CoinAssets::new(asset_server, animation_graphs),
            obstacles: ObstacleAssets::new(asset_server),
        }
    }
}
