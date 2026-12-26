use bevy::prelude::*;

pub(crate) const TEST_STONE_CELL: Vec2 = Vec2::new(-2.0, 1.0);
pub(crate) const TEST_TREE_CELL: Vec2 = Vec2::new(2.0, 1.0);
pub(super) const STONE_SIZE: Vec3 = Vec3::new(0.9, 0.8, 0.9);
pub(super) const TREE_TRUNK_SIZE: Vec3 = Vec3::new(0.3, 0.7, 0.3);
pub(super) const TREE_FOLIAGE_SIZE: Vec3 = Vec3::new(0.9, 0.8, 0.9);
pub(in crate::world) const TREE_FOLIAGE_COLOR: Color = Color::srgb(0.30, 0.57, 0.30);
pub(super) const TREE_TRUNK_COLOR: Color = Color::srgb(0.42, 0.28, 0.18);
pub(in crate::world) const STONE_COLOR: Color = Color::srgb(0.55, 0.58, 0.58);

pub(super) const BOUNDARY_WIDTH: i32 = 2;
pub(super) const BOUNDARY_BLOCK_CENTER_Y: f32 = 0.5 + crate::world::config::TILE_THICKNESS / 2.0;
