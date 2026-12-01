use bevy::prelude::*;

mod camera;
mod config;
mod game;
mod player;
mod scene;

fn main() {
    let mut app = App::new();

    app.add_plugins(DefaultPlugins);
    app.add_plugins(game::GamePlugin);
    app.add_plugins(camera::GameCameraPlugin);
    app.add_plugins(scene::ScenePlugin);
    app.add_plugins(player::PlayerPlugin);
    app.run();
}
