use bevy::prelude::*;

use super::{
    Sfx,
    config::{
        BEHIND_CAMERA_SFX_PATH, BUBBLE_SFX_PATH, CLICK_SFX_PATH, COIN_SFX_PATH, CRASH_SFX_PATH, HORN_SFX_PATH,
        JUMP_SFX_PATH,
    },
    resources::SfxAssets,
};

pub(super) fn load_sfx(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(SfxAssets {
        click: asset_server.load(CLICK_SFX_PATH),
        jump: asset_server.load(JUMP_SFX_PATH),
        coin: asset_server.load(COIN_SFX_PATH),
        crash: asset_server.load(CRASH_SFX_PATH),
        bubble: asset_server.load(BUBBLE_SFX_PATH),
        horn: asset_server.load(HORN_SFX_PATH),
        behind_camera: asset_server.load(BEHIND_CAMERA_SFX_PATH),
    });
}

pub(super) fn play_sfx(mut commands: Commands, assets: Res<SfxAssets>, mut sfx_reader: MessageReader<Sfx>) {
    for sfx in sfx_reader.read() {
        let source = match sfx {
            Sfx::Click => &assets.click,
            Sfx::Jump => &assets.jump,
            Sfx::Coin => &assets.coin,
            Sfx::Crash => &assets.crash,
            Sfx::Bubble => &assets.bubble,
            Sfx::Horn => &assets.horn,
            Sfx::BehindCamera => &assets.behind_camera,
        };

        commands.spawn((AudioPlayer::new(source.clone()), PlaybackSettings::DESPAWN));
    }
}
