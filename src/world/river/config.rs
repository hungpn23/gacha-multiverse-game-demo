use crate::world::config::TILE_THICKNESS;

pub(super) const RIVER_MODEL_PATH: &str = "models/voxel_river.glb";
pub(super) const LOG_MODEL_PATH: &str = "models/voxel_log.glb";
pub(super) const MIN_LOG_COUNT: i32 = 5;
pub(super) const MAX_LOG_COUNT: i32 = 7;
pub(super) const MIN_LOG_SPEED: f32 = 1.0;
pub(super) const MAX_LOG_SPEED: f32 = 2.0;
pub(super) const MIN_LOG_LENGTH: f32 = 2.4;
pub(super) const MAX_LOG_LENGTH: f32 = 3.6;
pub(super) const LOG_HEIGHT: f32 = 0.36;
pub(super) const LOG_SUBMERGED_HEIGHT: f32 = LOG_HEIGHT * 0.20;
pub(super) const LOG_FLOAT_CENTER_Y: f32 = (LOG_HEIGHT + TILE_THICKNESS) / 2.0 - LOG_SUBMERGED_HEIGHT;
pub(super) const LOG_DEPTH: f32 = 0.8;

pub(super) const LOG_LANDING_DIP: f32 = 0.12;
pub(super) const LOG_LANDING_DIP_DURATION: f32 = 0.07;
pub(super) const LOG_LANDING_RECOVERY_DURATION: f32 = 0.25;
