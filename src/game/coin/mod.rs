mod components;
mod config;
mod resources;
pub(super) mod systems;
mod types;
mod utils;

pub(super) use resources::CoinCount;

pub(crate) use {types::CoinAssets, utils::spawn_grass_coins};
