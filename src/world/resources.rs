use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

use super::{
    coin::types::CoinAssets,
    components::RowKind,
    config::{
        BEGIN_RANDOM_Z, MAX_CONSECUTIVE_HAZARDS, MAX_CONSECUTIVE_RIVERS, RAIL_ROLL_END, RIVER_ROLL_END, RNG_SEED,
        ROAD_ROLL_END, ROW_WIDTH, ROWS_BEHIND_CAMERA, TILE_THICKNESS,
    },
    obstacles::types::ObstacleAssets,
    rail::types::RailAssets,
    river::types::RiverAssets,
    road::types::RoadAssets,
    types::GrassAssets,
};

#[derive(Resource)]
pub(super) struct WorldGenerator {
    next_z: i32,
    pub(super) rng: ChaCha8Rng,
    consecutive_hazards: u8,
    consecutive_rivers: u8,
}

impl Default for WorldGenerator {
    fn default() -> Self {
        Self {
            next_z: ROWS_BEHIND_CAMERA,
            rng: ChaCha8Rng::seed_from_u64(RNG_SEED),
            consecutive_hazards: 0,
            consecutive_rivers: 0,
        }
    }
}

impl WorldGenerator {
    pub(super) fn reset_row_counters(&mut self) {
        self.next_z = ROWS_BEHIND_CAMERA;
        self.consecutive_hazards = 0;
        self.consecutive_rivers = 0;
    }

    pub(super) fn next_row(&mut self, required_z: i32) -> Option<(i32, RowKind)> {
        if self.next_z < required_z {
            return None;
        }

        let z = self.next_z;
        let kind = self.choose_row_kind();

        self.update_row_counters(kind);
        self.next_z -= 1;

        Some((z, kind))
    }

    fn choose_row_kind(&mut self) -> RowKind {
        if self.next_z > BEGIN_RANDOM_Z || self.consecutive_hazards >= MAX_CONSECUTIVE_HAZARDS {
            return RowKind::Grass;
        }

        match self.rng.random_range(0..100) {
            0..ROAD_ROLL_END => RowKind::Road,
            ROAD_ROLL_END..RAIL_ROLL_END => RowKind::Rail,
            RAIL_ROLL_END..RIVER_ROLL_END if self.consecutive_rivers < MAX_CONSECUTIVE_RIVERS => RowKind::River,
            _ => RowKind::Grass,
        }
    }

    fn update_row_counters(&mut self, kind: RowKind) {
        match kind {
            RowKind::Grass => {
                self.consecutive_hazards = 0;
                self.consecutive_rivers = 0;
            }
            RowKind::River => {
                self.consecutive_hazards += 1;
                self.consecutive_rivers += 1;
            }
            RowKind::Road | RowKind::Rail => {
                self.consecutive_hazards += 1;
                self.consecutive_rivers = 0;
            }
        }
    }
}

#[derive(Resource)]
pub(super) struct RowAssets {
    pub(super) ground_mesh: Handle<Mesh>,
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
            grass: GrassAssets::new(materials),
            road: RoadAssets::new(asset_server, meshes, materials),
            rail: RailAssets::new(asset_server, materials),
            river: RiverAssets::new(asset_server, animation_graphs),
            coin: CoinAssets::new(asset_server, animation_graphs),
            obstacles: ObstacleAssets::new(asset_server, meshes),
        }
    }
}
