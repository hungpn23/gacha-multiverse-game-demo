use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

use super::{
    coin::types::CoinAssets,
    components::RowKind,
    config::{
        BEGIN_RANDOM_Z, MAX_CONSECUTIVE_HAZARDS, MAX_CONSECUTIVE_RIVERS, RAIL_ROLL_END, RIVER_ROLL_END, RNG_SEED,
        ROAD_ROLL_END, ROWS_BEHIND_CAMERA,
    },
    rail::types::RailAssets,
    road::types::RoadAssets,
};

#[derive(Resource)]
pub(super) struct WorldGenerator {
    pub(super) next_z: i32,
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

    pub(super) fn next_kind(&mut self) -> RowKind {
        let kind = if self.next_z <= BEGIN_RANDOM_Z && self.consecutive_hazards < MAX_CONSECUTIVE_HAZARDS {
            match self.rng.random_range(0..100) {
                0..ROAD_ROLL_END => RowKind::Road,
                ROAD_ROLL_END..RAIL_ROLL_END => RowKind::Rail,
                RAIL_ROLL_END..RIVER_ROLL_END if self.consecutive_rivers < MAX_CONSECUTIVE_RIVERS => RowKind::River,
                _ => RowKind::Grass,
            }
        } else {
            RowKind::Grass
        };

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

        kind
    }
}

#[derive(Resource)]
pub(super) struct RowAssets {
    pub(super) coin: CoinAssets,
    pub(super) ground_mesh: Handle<Mesh>,
    pub(super) boundary_cube: Handle<Mesh>,
    pub(super) stone_scene: Handle<WorldAsset>,
    pub(super) tree_scene: Handle<WorldAsset>,
    pub(super) light_grass: Handle<StandardMaterial>,
    pub(super) dark_grass: Handle<StandardMaterial>,
    pub(super) road_material: Handle<StandardMaterial>,
    pub(super) road_assets: RoadAssets,
    pub(super) rail: RailAssets,
    pub(super) river_scene: Handle<WorldAsset>,
    pub(super) river_foam_animation: (Handle<AnimationGraph>, AnimationNodeIndex),
    pub(super) log_scene: Handle<WorldAsset>,
}
