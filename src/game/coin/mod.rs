mod components;
mod config;
mod resources;
mod systems;

pub(super) use {
    resources::CoinCount,
    systems::{animate_coin_hud, collect_coins, spawn_coin_hud, sync_coin_hud},
};
