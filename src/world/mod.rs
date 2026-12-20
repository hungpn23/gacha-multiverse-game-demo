mod config;
mod systems;

use bevy::prelude::*;

pub(crate) use config::TILE_SIZE;

use systems::{spawn_floor, spawn_light};

pub(crate) struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_floor, spawn_light));
    }
}
