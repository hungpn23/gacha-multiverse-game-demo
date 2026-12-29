use bevy::{gltf::GltfAssetLabel, prelude::*};

use super::config::{
    CAR_MODEL_PATH, ROAD_COLOR, ROAD_STRIPE_COLOR, ROAD_STRIPE_SIZE, TRUCK_MODEL_PATH, VEHICLE_COLOR_COUNT,
};

pub(in crate::world) struct RoadAssets {
    pub(in crate::world) ground: Handle<StandardMaterial>,
    pub(super) car_scenes: [Handle<WorldAsset>; VEHICLE_COLOR_COUNT],
    pub(super) truck_scenes: [Handle<WorldAsset>; VEHICLE_COLOR_COUNT],
    pub(super) stripe_mesh: Handle<Mesh>,
    pub(super) stripe_material: Handle<StandardMaterial>,
}

impl RoadAssets {
    pub(in crate::world) fn new(
        asset_server: &AssetServer,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let load_vehicle_scenes = |path: &'static str| {
            std::array::from_fn(|index| asset_server.load(GltfAssetLabel::Scene(index).from_asset(path)))
        };

        Self {
            ground: materials.add(StandardMaterial::from_color(ROAD_COLOR)),
            car_scenes: load_vehicle_scenes(CAR_MODEL_PATH),
            truck_scenes: load_vehicle_scenes(TRUCK_MODEL_PATH),
            stripe_mesh: meshes.add(Cuboid::from_size(ROAD_STRIPE_SIZE)),
            stripe_material: materials.add(StandardMaterial::from_color(ROAD_STRIPE_COLOR)),
        }
    }
}
