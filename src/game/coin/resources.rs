use bevy::prelude::*;

#[derive(Default, Resource)]
pub(in crate::game) struct CoinCount(pub(in crate::game) u32);
