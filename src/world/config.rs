use bevy::prelude::*;

pub(super) const TILE_THICKNESS: f32 = 0.1;
pub(super) const FLOOR_HALF_LEN: f32 = 12.0;
pub(super) const FLOOR_HALF_DEPTH: f32 = 20.0;
pub(crate) const PLAYABLE_HALF_WIDTH: f32 = 5.0;

pub(crate) const TEST_STONE_CELL: Vec2 = Vec2::new(-2.0, 1.0);
pub(crate) const TEST_TREE_CELL: Vec2 = Vec2::new(2.0, 1.0);
pub(super) const STONE_SIZE: Vec3 = Vec3::new(0.9, 0.8, 0.9);
pub(super) const TREE_TRUNK_SIZE: Vec3 = Vec3::new(0.3, 0.7, 0.3);
pub(super) const TREE_FOLIAGE_SIZE: Vec3 = Vec3::new(0.9, 0.8, 0.9);

pub(super) const GRASS_LIGHT_GREEN: Color = Color::srgb(0.66, 0.83, 0.51);
pub(super) const GRASS_DARK_GREEN: Color = Color::srgb(0.59, 0.78, 0.46);

pub(super) const TREE_FOLIAGE_COLOR: Color = Color::srgb(0.30, 0.57, 0.30);
pub(super) const TREE_TRUNK_COLOR: Color = Color::srgb(0.42, 0.28, 0.18);
pub(super) const STONE_COLOR: Color = Color::srgb(0.55, 0.58, 0.58);
