use bevy::{gltf::GltfAssetLabel, prelude::*};

use super::config::{LOG_MODEL_PATH, RIVER_MODEL_PATH};

pub(in crate::world) struct RiverAssets {
    pub(in crate::world) scene: Handle<WorldAsset>,
    pub(super) foam_animation: (Handle<AnimationGraph>, AnimationNodeIndex),
    pub(super) log_scene: Handle<WorldAsset>,
}

impl RiverAssets {
    pub(in crate::world) fn new(asset_server: &AssetServer, animation_graphs: &mut Assets<AnimationGraph>) -> Self {
        let foam_clip = asset_server.load(GltfAssetLabel::Animation(0).from_asset(RIVER_MODEL_PATH));
        let (graph, node) = AnimationGraph::from_clip(foam_clip);

        Self {
            scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(RIVER_MODEL_PATH)),
            foam_animation: (animation_graphs.add(graph), node),
            log_scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(LOG_MODEL_PATH)),
        }
    }
}
