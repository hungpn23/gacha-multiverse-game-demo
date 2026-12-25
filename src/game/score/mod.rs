mod components;
mod config;
mod resources;
mod systems;

pub(super) use {
    resources::Score,
    systems::{setup_score, update_score},
};
