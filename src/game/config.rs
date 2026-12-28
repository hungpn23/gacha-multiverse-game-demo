use bevy::prelude::*;

pub(super) const HUD_TEXT_COLOR: Color = Color::srgb_u8(0xF7, 0xFB, 0xFF);
pub(super) const HUD_TEXT_SHADOW: TextShadow = TextShadow {
    offset: Vec2::new(2.0, 2.0),
    color: Color::srgb_u8(0x26, 0x34, 0x47),
};
