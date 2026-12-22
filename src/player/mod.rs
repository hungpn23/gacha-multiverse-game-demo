mod components;
mod config;
mod systems;
mod utils;

use bevy::prelude::*;

pub(crate) use components::Player;
pub(crate) use config::PLAYER_SIZE;

use crate::{
    game::GameState,
    player::systems::{ctrl_player_movement, reset_player, spawn_player},
};

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) struct PlayerMovement;

pub(crate) struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player);
        app.add_systems(
            Update,
            ctrl_player_movement
                .in_set(PlayerMovement)
                .run_if(in_state(GameState::Playing)),
        );
        app.add_systems(OnExit(GameState::GameOver), reset_player);
    }
}
