use bevy::{gltf::GltfAssetLabel, prelude::*};

use super::config::{CAR_MODEL_PATH, ROAD_STRIPE_COLOR, ROAD_STRIPE_SIZE, TRUCK_COLOR, TRUCK_SIZE};

pub(in crate::world) struct RoadAssets {
    pub(super) car_scene: Handle<WorldAsset>,
    pub(super) truck_mesh: Handle<Mesh>,
    pub(super) stripe_mesh: Handle<Mesh>,
    pub(super) truck_material: Handle<StandardMaterial>,
    pub(super) stripe_material: Handle<StandardMaterial>,
}

impl RoadAssets {
    pub(in crate::world) fn new(
        asset_server: &AssetServer,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        Self {
            car_scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(CAR_MODEL_PATH)),
            truck_mesh: meshes.add(Cuboid::from_size(TRUCK_SIZE)),
            stripe_mesh: meshes.add(Cuboid::from_size(ROAD_STRIPE_SIZE)),
            truck_material: materials.add(StandardMaterial::from_color(TRUCK_COLOR)),
            stripe_material: materials.add(StandardMaterial::from_color(ROAD_STRIPE_COLOR)),
        }
    }
}
