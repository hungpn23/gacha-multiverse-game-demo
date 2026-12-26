use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct SfxAssets {
    pub(super) click: Handle<AudioSource>,
    pub(super) jump: Handle<AudioSource>,
    pub(super) coin: Handle<AudioSource>,
    pub(super) crash: Handle<AudioSource>,
    pub(super) bubble: Handle<AudioSource>,
    pub(super) horn: Handle<AudioSource>,
    pub(super) behind_camera: Handle<AudioSource>,
}
