mod components;
mod config;
mod systems;
mod utils;

use bevy::prelude::*;

pub(crate) use components::Player;

pub(crate) struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, systems::spawn_player);
        app.add_systems(Update, systems::control_player_movement);
    }
}
