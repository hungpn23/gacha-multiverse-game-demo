use bevy::{gltf::GltfAssetLabel, prelude::*};

use super::config::COIN_MODEL_PATH;

pub(in crate::world) struct CoinAssets {
    pub(super) scene: Handle<WorldAsset>,
}

impl CoinAssets {
    pub(in crate::world) fn new(asset_server: &AssetServer) -> Self {
        Self {
            scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(COIN_MODEL_PATH)),
        }
    }
}
