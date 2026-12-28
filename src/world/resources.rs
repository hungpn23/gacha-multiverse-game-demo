use std::ops::RangeInclusive;

use bevy::prelude::*;

use super::{
    coin::types::CoinAssets,
    components::RowKind,
    config::{
        BEGIN_RANDOM_Z, MAX_CONSECUTIVE_HAZARDS, PLAYABLE_HALF_WIDTH, RAIL_ROLL_END, RIVER_ROLL_END, ROAD_ROLL_END,
        ROW_WIDTH, ROWS_BEHIND_CAMERA, SIDE_OVERLAY_COLOR, SIDE_OVERLAY_HEIGHT, SIDE_OVERLAY_WIDTH, TILE_THICKNESS,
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
    path_exit_x: Option<i32>,
}

impl Default for WorldGenerator {
    fn default() -> Self {
        Self {
            next_z: ROWS_BEHIND_CAMERA,
            consecutive_hazards: 0,
            path_exit_x: None,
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
        let path_columns = match kind {
            RowKind::Grass => {
                self.consecutive_hazards = 0;
                (z <= BEGIN_RANDOM_Z).then(|| self.next_path_columns())
            }
            RowKind::Road | RowKind::Rail | RowKind::River => {
                self.consecutive_hazards += 1;
                self.path_exit_x = None;
                None
            }
        };

        self.next_z -= 1;
        Some(RowLayout { z, kind, path_columns })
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

    fn next_path_columns(&mut self) -> RangeInclusive<i32> {
        let half_width = PLAYABLE_HALF_WIDTH as i32;
        let entry_x = self
            .path_exit_x
            .unwrap_or_else(|| rand::random_range(-half_width..=half_width));
        let exit_x = rand::random_range((entry_x - 1).max(-half_width)..=(entry_x + 1).min(half_width));

        self.path_exit_x = Some(exit_x);
        entry_x.min(exit_x)..=entry_x.max(exit_x)
    }
}

#[derive(Resource)]
pub(super) struct RowAssets {
    pub(super) ground_mesh: Handle<Mesh>,
    pub(super) overlay_mesh: Handle<Mesh>,
    pub(super) overlay_material: Handle<StandardMaterial>,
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
        toward_camera: Dir3,
    ) -> Self {
        // Lift the overlay along the orthographic view ray so its edge stays on the tile boundary.
        let offset = toward_camera * (SIDE_OVERLAY_HEIGHT / toward_camera.y);
        let overlay = Plane3d::default().mesh().size(SIDE_OVERLAY_WIDTH, 1.0).build();

        Self {
            ground_mesh: meshes.add(Cuboid::new(ROW_WIDTH, TILE_THICKNESS, 1.0)),
            overlay_mesh: meshes.add(overlay.translated_by(offset)),
            overlay_material: materials.add(StandardMaterial {
                base_color: SIDE_OVERLAY_COLOR,
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            }),
            grass: GrassAssets::new(materials),
            road: RoadAssets::new(asset_server, meshes, materials),
            rail: RailAssets::new(asset_server, materials),
            river: RiverAssets::new(asset_server, animation_graphs),
            coin: CoinAssets::new(asset_server, animation_graphs),
            obstacles: ObstacleAssets::new(asset_server),
        }
    }
}
