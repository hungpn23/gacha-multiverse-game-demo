use bevy::prelude::*;

pub(super) const TILE_THICKNESS: f32 = 0.1;
pub(super) const FLOOR_HALF_LEN: f32 = 12.0;
pub(super) const FIRST_GRASS_ROW_Z: i32 = 10;
pub(super) const LAST_GRASS_ROW_Z: i32 = -20;
pub(super) const FLOOR_HALF_DEPTH: f32 = 20.0;
pub(crate) const PLAYABLE_HALF_WIDTH: f32 = 5.0;

pub(super) const GRASS_LIGHT_GREEN: Color = Color::srgb(0.66, 0.83, 0.51);
pub(super) const GRASS_DARK_GREEN: Color = Color::srgb(0.59, 0.78, 0.46);
