use bevy::prelude::*;

use super::config::{COIN_COLOR, COIN_SIZE};

pub(crate) struct CoinAssets {
    pub(super) mesh: Handle<Mesh>,
    pub(super) material: Handle<StandardMaterial>,
}

impl CoinAssets {
    pub(crate) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            mesh: meshes.add(Cuboid::from_size(COIN_SIZE)),
            material: materials.add(StandardMaterial::from_color(COIN_COLOR)),
        }
    }
}
