use bevy::prelude::*;

use super::config::{CAR_COLOR, CAR_SIZE, ROAD_STRIPE_COLOR, ROAD_STRIPE_SIZE, TRUCK_COLOR, TRUCK_SIZE};

pub(in crate::world) struct RoadAssets {
    pub(super) car_mesh: Handle<Mesh>,
    pub(super) truck_mesh: Handle<Mesh>,
    pub(super) stripe_mesh: Handle<Mesh>,
    pub(super) car_material: Handle<StandardMaterial>,
    pub(super) truck_material: Handle<StandardMaterial>,
    pub(super) stripe_material: Handle<StandardMaterial>,
}

impl RoadAssets {
    pub(in crate::world) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            car_mesh: meshes.add(Cuboid::from_size(CAR_SIZE)),
            truck_mesh: meshes.add(Cuboid::from_size(TRUCK_SIZE)),
            stripe_mesh: meshes.add(Cuboid::from_size(ROAD_STRIPE_SIZE)),
            car_material: materials.add(StandardMaterial::from_color(CAR_COLOR)),
            truck_material: materials.add(StandardMaterial::from_color(TRUCK_COLOR)),
            stripe_material: materials.add(StandardMaterial::from_color(ROAD_STRIPE_COLOR)),
        }
    }
}
