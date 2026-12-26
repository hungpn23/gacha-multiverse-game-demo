use bevy::prelude::*;

use super::config::{RAIL_COLOR, RAIL_WARNING_COLOR, TRAIN_COLOR, TRAIN_SIZE};

pub(in crate::world) struct RailAssets {
    pub(in crate::world) ground: Handle<StandardMaterial>,
    pub(super) warning: Handle<StandardMaterial>,
    pub(super) train_mesh: Handle<Mesh>,
    pub(super) train_material: Handle<StandardMaterial>,
}

impl RailAssets {
    pub(in crate::world) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            ground: materials.add(StandardMaterial::from_color(RAIL_COLOR)),
            warning: materials.add(StandardMaterial::from_color(RAIL_WARNING_COLOR)),
            train_mesh: meshes.add(Cuboid::from_size(TRAIN_SIZE)),
            train_material: materials.add(StandardMaterial::from_color(TRAIN_COLOR)),
        }
    }
}
