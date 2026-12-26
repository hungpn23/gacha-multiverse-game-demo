use bevy::prelude::*;

#[derive(Component)]
pub(in crate::game) struct Coin(pub(super) IVec2);

#[derive(Component)]
pub(in crate::game) struct CoinLabel;
