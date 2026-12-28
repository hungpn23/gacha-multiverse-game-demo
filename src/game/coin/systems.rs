use bevy::prelude::*;

use super::{
    components::CoinLabel,
    config::{
        COIN_HUD_FONT_SIZE_PX, COIN_HUD_PULSE_DURATION, COIN_HUD_PULSE_SCALE_INCREASE, COIN_HUD_RIGHT_PX,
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

pub(in crate::game) fn spawn_coin_hud(mut commands: Commands) {
    commands.spawn((
        CoinLabel::default(),
        DespawnOnExit(GameState::Playing),
        Text::default(),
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
) {
    let (player, player_transf) = player_components.into_inner();

    if player.just_landed {
        let landed_cell = player_transf.translation.xz().round().as_ivec2();

        for (entity, coin) in &coins {
            if coin.cell == landed_cell {
                commands.entity(entity).remove::<Coin>().insert(CoinPickup::default());
                count.increase();
                sfx_writer.write(Sfx::Coin);
            }
        }
    }
}

pub(in crate::game) fn sync_coin_hud(count: Res<CoinCount>, mut labels: Query<(&mut Text, &mut CoinLabel)>) {
    for (mut text, mut label) in &mut labels {
        if count.is_changed() || text.is_added() {
            text.0 = format!("Coin: {}", count.0);
        }

        if count.is_changed() && count.0 > 0 {
            label.pulse_remaining = COIN_HUD_PULSE_DURATION;
        }
    }
}

pub(in crate::game) fn animate_coin_hud(time: Res<Time>, mut labels: Query<(&mut CoinLabel, &mut UiTransform)>) {
    for (mut label, mut transf) in &mut labels {
        if label.pulse_remaining > 0.0 {
            label.pulse_remaining = (label.pulse_remaining - time.delta_secs()).max(0.0);

            let remaining = label.pulse_remaining / COIN_HUD_PULSE_DURATION;
            let pulse = 4.0 * remaining * (1.0 - remaining);

            transf.scale = Vec2::splat(1.0 + COIN_HUD_PULSE_SCALE_INCREASE * pulse);
        }
    }
}
