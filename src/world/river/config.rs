use bevy::prelude::*;

pub(super) const LOG_WRAP_X: f32 = 18.0;
pub(super) const LOG_QTY: i32 = 6;
pub(super) const MIN_LOG_SPEED: f32 = 0.8;
pub(super) const MAX_LOG_SPEED: f32 = 1.5;
pub(super) const MIN_LOG_LENGTH: f32 = 2.4;
pub(super) const MAX_LOG_LENGTH: f32 = 4.0;
pub(super) const LOG_HEIGHT: f32 = 0.36;
pub(super) const LOG_DEPTH: f32 = 0.8;
pub(in crate::world) const LOG_COLOR: Color = Color::srgb(0.42, 0.28, 0.18);
