use bevy::prelude::*;

pub(super) const TILE_THICKNESS: f32 = 0.1;
pub(super) const ROW_WIDTH: f32 = 25.0;
pub(super) const ROWS_BEHIND_CAMERA: i32 = 10;
pub(super) const ROWS_AHEAD_OF_PLAYER: i32 = 20;
pub(crate) const PLAYABLE_HALF_WIDTH: f32 = 5.0;

pub(super) const GRASS_LIGHT_GREEN: Color = Color::srgb_u8(0x84, 0xC8, 0x4F);
pub(super) const GRASS_DARK_GREEN: Color = Color::srgb_u8(0x76, 0xBA, 0x46);

pub(super) const RNG_SEED: u64 = 20261201;
pub(super) const BEGIN_RANDOM_Z: i32 = -4;
pub(super) const ROAD_ROLL_END: i32 = 40;
pub(super) const RAIL_ROLL_END: i32 = 52;
pub(super) const RIVER_ROLL_END: i32 = 70;
pub(super) const MAX_CONSECUTIVE_HAZARDS: u8 = 3;
pub(super) const MAX_CONSECUTIVE_RIVERS: u8 = 2;

pub(super) const ROAD_COLOR: Color = Color::srgb_u8(0x34, 0x3C, 0x4C);
pub(super) const AMBIENT_LIGHT_BRIGHTNESS: f32 = 160.0;
