use bevy::prelude::*;
use chacha20::ChaCha8Rng;
use rand::RngExt;

use super::{
    components::Coin,
    config::{COIN_CENTER_Y, COIN_CHANCE},
    types::CoinAssets,
};
use crate::world::{
    config::{PLAYABLE_HALF_WIDTH, TILE_THICKNESS},
    obstacles::resources::BlockedCells,
};

pub(in crate::world) fn spawn_grass_coins(
    commands: &mut Commands,
    assets: &CoinAssets,
    rng: &mut ChaCha8Rng,
    blocked_cells: &BlockedCells,
    row: Entity,
    z: i32,
) {
    let half_width = PLAYABLE_HALF_WIDTH as i32;

    for x in -half_width..=half_width {
        let cell = IVec2::new(x, z);
        if !blocked_cells.blocked_at(cell) && rng.random_bool(COIN_CHANCE) {
            spawn_coin(commands, assets, row, cell);
        }
    }
}

fn spawn_coin(commands: &mut Commands, assets: &CoinAssets, row: Entity, cell: IVec2) {
    commands.spawn((
        Coin { cell },
        ChildOf(row),
        WorldAssetRoot(assets.scene.clone()),
        Transform::from_xyz(cell.x as f32, COIN_CENTER_Y + TILE_THICKNESS / 2.0, 0.0),
    ));
}
