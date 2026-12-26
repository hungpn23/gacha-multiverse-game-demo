use bevy::{gltf::GltfAssetLabel, prelude::*};

use super::{components::CoinPickupMaterial, config::COIN_MODEL_PATH};

pub(in crate::world) type CoinPickupVisual = (
    Option<&'static mut AnimationPlayer>,
    Option<&'static mut MeshMaterial3d<StandardMaterial>>,
    Has<CoinPickupMaterial>,
);

pub(in crate::world) struct CoinAssets {
    pub(super) scene: Handle<WorldAsset>,
    pub(super) pickup_animation: (Handle<AnimationGraph>, AnimationNodeIndex),
}

impl CoinAssets {
    pub(in crate::world) fn new(asset_server: &AssetServer, animation_graphs: &mut Assets<AnimationGraph>) -> Self {
        let pickup_clip = asset_server.load(GltfAssetLabel::Animation(0).from_asset(COIN_MODEL_PATH));
        let (graph, node) = AnimationGraph::from_clip(pickup_clip);

        Self {
            scene: asset_server.load(GltfAssetLabel::Scene(0).from_asset(COIN_MODEL_PATH)),
            pickup_animation: (animation_graphs.add(graph), node),
        }
    }
}
