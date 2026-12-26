use bevy::prelude::*;

pub(in crate::world) const TREE_COLOR: Color = Color::srgb(0.30, 0.57, 0.30);
pub(in crate::world) const STONE_COLOR: Color = Color::srgb(0.55, 0.58, 0.58);

pub(super) const BOUNDARY_WIDTH: i32 = 2;
pub(super) const BOUNDARY_BLOCK_CENTER_Y: f32 = 0.5 + crate::world::config::TILE_THICKNESS / 2.0;
