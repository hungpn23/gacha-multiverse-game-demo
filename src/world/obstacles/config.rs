use bevy::prelude::*;

pub(in crate::world) const TREE_COLOR: Color = Color::srgb(0.30, 0.57, 0.30);
pub(in crate::world) const STONE_COLOR: Color = Color::srgb(0.55, 0.58, 0.58);

pub(super) const BOUNDARY_WIDTH: i32 = 2;
pub(super) const BOUNDARY_BLOCK_CENTER_Y: f32 = 0.5 + crate::world::config::TILE_THICKNESS / 2.0;
pub(super) const GRASS_OBSTACLE_BASE_PERCENT: f32 = 14.0;
pub(super) const GRASS_OBSTACLE_EXTRA_PERCENT: f32 = 16.0;
pub(super) const GRASS_OBSTACLE_RAMP_ROWS: f32 = 80.0;
