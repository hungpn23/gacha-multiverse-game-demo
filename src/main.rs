use bevy::prelude::*;

mod camera;
mod config;
mod scene;

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_plugins(camera::GameCameraPlugin);
    app.add_plugins(scene::ScenePlugin);
    app.run();
}
