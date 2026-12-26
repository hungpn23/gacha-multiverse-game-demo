use bevy::prelude::*;

pub(super) const TILE_THICKNESS: f32 = 0.1;
pub(super) const ROW_WIDTH: f32 = 25.0;
pub(super) const ROWS_MAX_Z: i32 = 10;
pub(super) const ROWS_AHEAD_Z: i32 = 20;
pub(super) const FLOOR_HALF_DEPTH: f32 = 20.0;
pub(crate) const PLAYABLE_HALF_WIDTH: f32 = 5.0;

pub(super) const GRASS_LIGHT_GREEN: Color = Color::srgb(0.66, 0.83, 0.51);
pub(super) const GRASS_DARK_GREEN: Color = Color::srgb(0.59, 0.78, 0.46);

pub(super) const RNG_SEED: u64 = 20261201;
pub(super) const BEGIN_RANDOM_Z: i32 = -4;
pub(super) const ROAD_RANGE: i32 = 40;
pub(super) const RAIL_RANGE: i32 = 52;
pub(super) const RIVER_RANGE: i32 = 70;
pub(super) const MAX_CONSECUTIVE_HAZARDS: u8 = 3;
pub(super) const MAX_CONSECUTIVE_RIVERS: u8 = 2;

pub(super) const ROAD_COLOR: Color = Color::srgb(0.24, 0.29, 0.36);
pub(super) const RIVER_COLOR: Color = Color::srgb(0.15, 0.49, 0.72);
