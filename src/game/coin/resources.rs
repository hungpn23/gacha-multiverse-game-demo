use bevy::prelude::*;

#[derive(Default, Resource)]
pub(in crate::game) struct CoinCount(pub(super) u32);
