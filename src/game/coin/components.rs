use bevy::prelude::*;

#[derive(Component, Default)]
pub(in crate::game) struct CoinLabel {
    pub(super) pulse_remaining: f32,
}
