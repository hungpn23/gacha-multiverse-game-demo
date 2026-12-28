use bevy::prelude::*;

pub(super) const PLAYER_SIZE: Vec3 = Vec3::ONE;
pub(super) const DROWN_CENTER_Y: f32 = 0.0;

pub(super) const GROUNDED_CENTER_Y: f32 = 0.5;
pub(super) const CHICKEN_MODEL_PATH: &str = "models/crossy_road_chicken.glb";
pub(super) const JUMP_DURATION: f32 = 0.1;
pub(super) const JUMP_HEIGHT: f32 = 0.35;
pub(super) const LANDING_RECOVERY_DURATION: f32 = 0.2;
pub(super) const LANDING_SCALE_Y_REDUCTION: f32 = 0.4;
pub(super) const LANDING_SCALE_XZ_INCREASE: f32 = 0.04;
