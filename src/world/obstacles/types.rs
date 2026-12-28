use bevy::{gltf::GltfAssetLabel, prelude::*};

use super::config::{STONE_MODEL_PATH, TREE_MODEL_PATH};

pub(in crate::world) struct ObstacleAssets {
    pub(super) boundary_cube: Handle<Mesh>,
    pub(super) stone_scene: Handle<WorldAsset>,
    pub(super) tree_scene: Handle<WorldAsset>,
}

impl ObstacleAssets {
    pub(in crate::world) fn new(asset_server: &AssetServer, meshes: &mut Assets<Mesh>) -> Self {
        Self {
            boundary_cube: meshes.add(Cuboid::from_size(Vec3::ONE)),
            stone_scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(STONE_MODEL_PATH)),
            tree_scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(TREE_MODEL_PATH)),
        }
    }
}
