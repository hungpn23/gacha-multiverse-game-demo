use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Coin {
    pub(crate) cell: IVec2,
}

#[derive(Component, Default)]
pub(crate) struct CoinPickup {
    pub(super) elapsed: f32,
}

#[derive(Component)]
pub(in crate::world) struct CoinPickupMaterial;
