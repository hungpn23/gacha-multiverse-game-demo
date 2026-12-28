use bevy::{gltf::GltfAssetLabel, prelude::*};

use super::config::{CAR_MODEL_PATH, ROAD_COLOR, ROAD_STRIPE_COLOR, ROAD_STRIPE_SIZE, TRUCK_MODEL_PATH};

pub(in crate::world) struct RoadAssets {
    pub(in crate::world) ground: Handle<StandardMaterial>,
    pub(super) car_scene: Handle<WorldAsset>,
    pub(super) truck_scene: Handle<WorldAsset>,
    pub(super) stripe_mesh: Handle<Mesh>,
    pub(super) stripe_material: Handle<StandardMaterial>,
}

impl RoadAssets {
    pub(in crate::world) fn new(
        asset_server: &AssetServer,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        Self {
            ground: materials.add(StandardMaterial::from_color(ROAD_COLOR)),
            car_scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(CAR_MODEL_PATH)),
            truck_scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(TRUCK_MODEL_PATH)),
            stripe_mesh: meshes.add(Cuboid::from_size(ROAD_STRIPE_SIZE)),
            stripe_material: materials.add(StandardMaterial::from_color(ROAD_STRIPE_COLOR)),
        }
    }
}
