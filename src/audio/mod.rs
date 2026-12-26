mod config;
mod messages;
mod resources;
mod systems;

use bevy::prelude::*;

pub(crate) use messages::Sfx;

use self::systems::{load_sfx, play_sfx};

pub(crate) struct SfxPlugin;

impl Plugin for SfxPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sfx>();
        app.add_systems(Startup, load_sfx);
        app.add_systems(Last, play_sfx);
    }
}
