use bevy::{color::Color, math::Vec3};

pub(crate) const TILE_SIZE: f32 = 1.0;
pub(super) const TILE_THICKNESS: f32 = 0.1;

pub(super) const GRASS_LIGHT_GREEN: Color = Color::srgb(0.66, 0.83, 0.51);
pub(super) const GRASS_DARK_GREEN: Color = Color::srgb(0.59, 0.78, 0.46);

pub(super) const ROAD_COLOR: Color = Color::srgb(0.24, 0.29, 0.36);
pub(super) const ROAD_STRIPE_COLOR: Color = Color::srgb(0.79, 0.83, 0.80);
pub(super) const TEST_ROAD_ROW: i32 = -1;

pub(super) const CAR_SIZE: Vec3 = Vec3::new(1.3, 0.45, 0.72);
pub(super) const TRUCK_SIZE: Vec3 = Vec3::new(2.4, 0.9, 0.72);
pub(super) const VEHICLE_SPEED: f32 = 4.0;
pub(super) const VEHICLE_RED: Color = Color::srgb(0.80, 0.22, 0.20);
pub(super) const VEHICLE_BLUE: Color = Color::srgb(0.20, 0.55, 0.80);
pub(super) const VEHICLE_YELLOW: Color = Color::srgb(0.76, 0.65, 0.24);

pub(super) const TREE_TRUNK_COLOR: Color = Color::srgb(0.42, 0.28, 0.18);
pub(super) const TREE_FOLIAGE_COLOR: Color = Color::srgb(0.30, 0.57, 0.30);
pub(super) const STONE_COLOR: Color = Color::srgb(0.55, 0.58, 0.58);
