mod audio;
mod camera;
mod common;
mod debug;
mod game;
mod player;
mod world;

use bevy::prelude::*;

fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins);
    app.add_plugins(audio::SfxPlugin);
    app.add_plugins(game::GamePlugin);
    app.add_plugins(camera::CameraPlugin);
    app.add_plugins(debug::DebugPlugin);
    app.add_plugins(player::PlayerPlugin);
    app.add_plugins(world::WorldPlugin);
    app.run();
}
