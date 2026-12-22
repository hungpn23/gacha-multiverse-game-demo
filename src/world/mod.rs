mod components;
mod config;
mod systems;
mod utils;

use bevy::prelude::*;

use crate::game::GameState;

pub(crate) use config::TILE_SIZE;

use systems::{move_car, spawn_floor, spawn_light, spawn_test_car};

pub(crate) struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_floor, spawn_light, spawn_test_car));
        app.add_systems(Update, move_car.run_if(in_state(GameState::Playing)));
    }
}
