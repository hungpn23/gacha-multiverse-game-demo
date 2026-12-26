use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    components::{Coin, CoinLabel},
    config::{COIN_HUD_FONT_SIZE_PX, COIN_HUD_RIGHT_PX, COIN_HUD_TOP_PX, COIN_ROTATION_PERIOD},
    resources::CoinCount,
};
use crate::{
    audio::Sfx,
    game::{
        GameState,
        config::{HUD_TEXT_COLOR, HUD_TEXT_SHADOW},
    },
    player::Player,
};

pub(in crate::game) fn rotate_coins(time: Res<Time>, mut coins: Query<&mut Transform, With<Coin>>) {
    let rotation_radians = TAU * time.delta_secs() / COIN_ROTATION_PERIOD;

    for mut transform in &mut coins {
        transform.rotate_local_y(rotation_radians);
    }
}

pub(in crate::game) fn setup_coin_hud(mut commands: Commands, mut count: ResMut<CoinCount>) {
    *count = CoinCount::default();

    commands.spawn((
        CoinLabel,
        DespawnOnExit(GameState::Playing),
        Text::new("Coin: 0"),
        TextColor(HUD_TEXT_COLOR),
        HUD_TEXT_SHADOW,
        TextFont {
            font_size: FontSize::Px(COIN_HUD_FONT_SIZE_PX),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: px(COIN_HUD_TOP_PX),
            right: px(COIN_HUD_RIGHT_PX),
            ..default()
        },
    ));
}

pub(in crate::game) fn collect_coins(
    mut commands: Commands,
    mut count: ResMut<CoinCount>,
    mut sfx_writer: MessageWriter<Sfx>,
    player_components: Single<(&Player, &Transform)>,
    coins: Query<(Entity, &Coin)>,
    mut label: Single<&mut Text, With<CoinLabel>>,
) {
    let (player, player_transf) = player_components.into_inner();

    if player.just_landed {
        let landed_cell = player_transf.translation.xz().round().as_ivec2();

        for (entity, coin) in &coins {
            if coin.0 == landed_cell {
                commands.entity(entity).despawn();
                count.0 += 1;
                label.0 = format!("Coin: {}", count.0);
                sfx_writer.write(Sfx::Coin);
            }
        }
    }
}
