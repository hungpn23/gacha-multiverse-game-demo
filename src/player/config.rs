use bevy::prelude::*;

pub(crate) const PLAYER_SIZE: Vec3 = Vec3::ONE;

pub(super) const GROUNDED_CENTER_Y: f32 = 0.5;
pub(super) const CHICKEN_MODEL_PATH: &str = "models/crossy_road_chicken.glb";
pub(super) const CHICKEN_MODEL_SCALE: f32 = 1.0 / 18.0;
pub(super) const CHICKEN_MODEL_CENTER: Vec3 = Vec3::new(7.5, 17.5, -7.5);
pub(super) const JUMP_DURATION_SECS: f32 = 0.1;
pub(super) const JUMP_HEIGHT: f32 = 0.35;
