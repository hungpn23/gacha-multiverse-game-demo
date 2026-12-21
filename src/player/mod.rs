mod components;
mod config;
mod systems;
mod utils;

use bevy::prelude::*;

use crate::game::GameState;

pub(crate) use components::Player;

use systems::{ctrl_player_movement, spawn_player};

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) struct PlayerMovementSet;

pub(crate) struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player);
        app.add_systems(
            Update,
            ctrl_player_movement
                .in_set(PlayerMovementSet)
                .run_if(in_state(GameState::Playing)),
        );
    }
}
