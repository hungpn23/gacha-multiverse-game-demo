use bevy::prelude::*;

pub(in crate::world) const TEST_RAIL_ROW: f32 = -5.0;
pub(super) const TEST_RAIL_SURFACE_Y: f32 = 0.01;
pub(in crate::world) const RAIL_COLOR: Color = Color::srgb(0.46, 0.40, 0.35);
pub(super) const RAIL_WARNING_COLOR: Color = Color::srgb(1.0, 0.03, 0.04);
pub(super) const RAIL_BLINK_SECS: f32 = 0.2;

pub(super) const TRAIN_COLOR: Color = Color::srgb(0.80, 0.22, 0.20);
pub(super) const TRAIN_SIZE: Vec3 = Vec3::new(6.0, 1.2, 0.8);
pub(super) const TRAIN_SPEED: f32 = -42.0;
pub(super) const TRAIN_START_X: f32 = -TRAIN_SPEED.signum() * (18.0 + TRAIN_SIZE.x / 2.0);
pub(super) const TRAIN_WAIT_SECS: f32 = 3.0;
pub(super) const TRAIN_WARNING_SECS: f32 = 1.0;
