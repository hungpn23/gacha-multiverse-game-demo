mod config;
mod systems;

use bevy::prelude::*;

pub(crate) use config::TITLE_SIZE_METERS;

pub(crate) struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (systems::spawn_floor, systems::spawn_light));
    }
}
