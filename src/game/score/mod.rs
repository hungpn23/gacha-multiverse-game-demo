mod components;
mod config;
mod resources;
mod systems;

pub(super) use {
    resources::Score,
    systems::{spawn_score_hud, sync_score_hud},
};
