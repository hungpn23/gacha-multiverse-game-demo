use bevy::{gltf::GltfAssetLabel, prelude::*};

use super::config::{RAIL_COLOR, RAIL_MODEL_PATH, RAIL_WARNING_COLOR, TRAIN_MODEL_PATH};

pub(in crate::world) struct RailAssets {
    pub(in crate::world) ground: Handle<StandardMaterial>,
    pub(super) warning: Handle<StandardMaterial>,
    pub(super) track_scene: Handle<WorldAsset>,
    pub(super) train_scene: Handle<WorldAsset>,
}

impl RailAssets {
    pub(in crate::world) fn new(asset_server: &AssetServer, materials: &mut Assets<StandardMaterial>) -> Self {
        Self {
            ground: materials.add(StandardMaterial::from_color(RAIL_COLOR)),
            warning: materials.add(StandardMaterial::from_color(RAIL_WARNING_COLOR)),
            track_scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(RAIL_MODEL_PATH)),
            train_scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(TRAIN_MODEL_PATH)),
        }
    }
}
