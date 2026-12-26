use bevy::prelude::*;

use super::{
    components::CoinLabel,
    config::{
        COIN_HUD_FONT_SIZE_PX, COIN_HUD_PULSE_DURATION_SECS, COIN_HUD_PULSE_SCALE_INCREASE, COIN_HUD_RIGHT_PX,
        COIN_HUD_TOP_PX,
    },
    resources::CoinCount,
};
use crate::{
    audio::Sfx,
    game::{
        GameState,
        config::{HUD_TEXT_COLOR, HUD_TEXT_SHADOW},
    },
    player::Player,
    world::{Coin, CoinPickup},
};

pub(in crate::game) fn setup_coin_hud(mut commands: Commands, mut count: ResMut<CoinCount>) {
    *count = CoinCount::default();

    commands.spawn((
        CoinLabel::default(),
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
    label: Single<(&mut Text, &mut CoinLabel)>,
) {
    let (player, player_transf) = player_components.into_inner();
    let (mut text, mut label) = label.into_inner();

    if player.just_landed {
        let landed_cell = player_transf.translation.xz().round().as_ivec2();

        for (entity, coin) in &coins {
            if coin.cell == landed_cell {
                commands.entity(entity).remove::<Coin>().insert(CoinPickup::default());
                count.0 += 1;
                text.0 = format!("Coin: {}", count.0);
                label.pulse_remaining_secs = COIN_HUD_PULSE_DURATION_SECS;
                sfx_writer.write(Sfx::Coin);
            }
        }
    }
}

pub(in crate::game) fn animate_coin_hud(time: Res<Time>, label: Single<(&mut CoinLabel, &mut UiTransform)>) {
    let (mut label, mut transf) = label.into_inner();
    if label.pulse_remaining_secs > 0.0 {
        label.pulse_remaining_secs = (label.pulse_remaining_secs - time.delta_secs()).max(0.0);

        let remaining = label.pulse_remaining_secs / COIN_HUD_PULSE_DURATION_SECS;
        let pulse = 4.0 * remaining * (1.0 - remaining);

        transf.scale = Vec2::splat(1.0 + COIN_HUD_PULSE_SCALE_INCREASE * pulse);
    }
}
