use bevy::prelude::*;

pub(super) const FIXED_COIN_CELL: IVec2 = IVec2::new(0, -1);
pub(super) const COIN_CENTER_Y: f32 = 0.45;
pub(super) const COIN_SIZE: Vec3 = Vec3::new(0.42, 0.65, 0.15);
pub(super) const COIN_COLOR: Color = Color::srgb(1.0, 0.75, 0.05);
pub(super) const COIN_HUD_FONT_SIZE_PX: f32 = 36.0;
pub(super) const COIN_HUD_TOP_PX: f32 = 20.0;
pub(super) const COIN_HUD_RIGHT_PX: f32 = 24.0;
