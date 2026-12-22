use bevy::prelude::*;

pub(in crate::world) const RIVER_COLOR: Color = Color::srgb(0.15, 0.49, 0.72);
pub(in crate::world) const TEST_RIVER_ROW: i32 = -2;

pub(in crate::world) const TEST_LOG_X: f32 = -12.0;
pub(in crate::world) const LOG_SIZE: Vec3 = Vec3::new(3.0, 0.4, 0.8);
pub(in crate::world) const LOG_COLOR: Color = Color::srgb(0.42, 0.28, 0.18);
pub(in crate::world) const LOG_SPEED: f32 = 1.2;
pub(in crate::world) const LOG_WRAP_X: f32 = 18.0;
