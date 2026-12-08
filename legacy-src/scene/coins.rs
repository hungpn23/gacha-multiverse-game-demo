use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::{RngExt, SeedableRng};

use crate::{config, player::Player};

use super::{BlockedCells, visuals::SceneAssets};

#[derive(Component)]
pub(super) struct Coin {
    position: IVec3,
}

#[derive(Component)]
pub(super) struct CoinLabel;

#[derive(Default, Resource)]
pub(super) struct CoinCount(u32);

// Board 17: use a separate seed so coins never change the terrain layout.
pub(super) fn spawn_coins(
    commands: &mut Commands,
    seed: u64,
    blocked: &BlockedCells,
    assets: &SceneAssets,
    lane: Entity,
    row_index: i32,
) {
    let mut rng = ChaCha8Rng::seed_from_u64(seed ^ row_index as u64 ^ 17);

    for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
        let position = IVec3::new(x, 0, row_index);

        if blocked.0.contains(&position) {
            continue;
        }

        if rng.random_range(0..100) >= config::WORLD_COIN_PERCENT {
            continue;
        }

        spawn_coin(commands, assets, lane, position);
    }
}

pub(super) fn spawn_coin(
    commands: &mut Commands,
    assets: &SceneAssets,
    lane: Entity,
    position: IVec3,
) {
    let mut transform = Transform::from_xyz(position.x as f32, 0.45, 0.0);

    transform.scale = Vec3::new(0.42, 0.65, 0.15);
    commands.spawn((
        Coin { position },
        Mesh3d(assets.cube.clone()),
        MeshMaterial3d(assets.coin.clone()),
        transform,
        ChildOf(lane),
    ));
}

pub(super) fn show_coin_count(mut commands: Commands) {
    commands.spawn((
        CoinLabel,
        Visibility::Hidden,
        Text::new("Coin: 0"),
        TextFont {
            font_size: FontSize::Px(36.0),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: px(20),
            right: px(24),
            ..default()
        },
    ));
}

pub(super) fn show_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
    **label = Visibility::Inherited;
}

pub(super) fn hide_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
    **label = Visibility::Hidden;
}

pub(super) fn collect_coins(
    mut commands: Commands,
    player: Single<&Player>,
    coins: Query<(Entity, &Coin)>,
    mut count: ResMut<CoinCount>,
    mut label: Single<&mut Text, With<CoinLabel>>,
) {
    if player.is_hopping() {
        return;
    }

    for (entity, coin) in &coins {
        if coin.position != player.position {
            continue;
        }

        let mut coin_entity = commands.entity(entity);

        coin_entity.despawn();
        count.0 += 1;
        label.0 = format!("Coin: {}", count.0);
    }
}

pub(super) fn reset_coin_count(
    mut count: ResMut<CoinCount>,
    mut label: Single<&mut Text, With<CoinLabel>>,
) {
    count.0 = 0;
    label.0 = "Coin: 0".to_string();
}
