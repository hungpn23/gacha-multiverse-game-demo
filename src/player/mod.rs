mod components;
mod config;
mod system_sets;
mod systems;
mod utils;

use bevy::prelude::*;

pub(crate) use {components::Player, config::PLAYER_SIZE, system_sets::PlayerJump};

use crate::{
    game::GameState,
    player::systems::{handle_jump, reset_player, spawn_player},
};

pub(crate) struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player);
        app.add_systems(
            Update,
            handle_jump.in_set(PlayerJump).run_if(in_state(GameState::Playing)),
        );
        app.add_systems(OnExit(GameState::GameOver), reset_player);
    }
}
