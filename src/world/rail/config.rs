use bevy::prelude::*;

use crate::world::config::ROW_HALF_WIDTH;

pub(super) const RAIL_COLOR: Color = Color::srgb_u8(0x49, 0x46, 0x55);
pub(super) const RAIL_MODEL_PATH: &str = "models/voxel_rail.glb";
pub(super) const RAIL_WARNING_COLOR: Color = Color::srgb_u8(0xFF, 0x4B, 0x38);
pub(super) const RAIL_BLINK_INTERVAL: f32 = 0.2;

pub(super) const MIN_TRAIN_SPEED: f32 = 80.0;
pub(super) const MAX_TRAIN_SPEED: f32 = 88.0;
pub(super) const TRAIN_SIZE: Vec3 = Vec3::new(24.0, 1.2, 0.8);
pub(super) const TRAIN_MODEL_PATH: &str = "models/voxel_train.glb";
pub(super) const TRAIN_TRAVEL_LIMIT_X: f32 = ROW_HALF_WIDTH + TRAIN_SIZE.x / 2.0;
pub(super) const TRAIN_WAIT_DURATION: f32 = 3.0;
pub(super) const TRAIN_WARNING_DURATION: f32 = 1.0;
