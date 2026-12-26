use bevy::prelude::*;

use super::{
    components::{Coin, CoinLabel},
    config::{
        COIN_CENTER_Y, COIN_COLOR, COIN_HUD_FONT_SIZE_PX, COIN_HUD_RIGHT_PX, COIN_HUD_TOP_PX, COIN_SIZE,
        FIXED_COIN_CELL,
    },
    resources::CoinCount,
};
use crate::{game::GameState, player::Player};

pub(in crate::game) fn setup_coin(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut count: ResMut<CoinCount>,
) {
    *count = CoinCount::default();

    commands.spawn((
        Coin(FIXED_COIN_CELL),
        DespawnOnExit(GameState::Playing),
        Mesh3d(meshes.add(Cuboid::from_size(COIN_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::from_color(COIN_COLOR))),
        Transform::from_xyz(FIXED_COIN_CELL.x as f32, COIN_CENTER_Y, FIXED_COIN_CELL.y as f32),
    ));

    commands.spawn((
        CoinLabel,
        DespawnOnExit(GameState::Playing),
        Text::new("Coin: 0"),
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
            }
        }
    }
}
