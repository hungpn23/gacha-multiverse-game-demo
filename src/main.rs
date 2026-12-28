#![cfg_attr(all(target_os = "windows", not(debug_assertions)), windows_subsystem = "windows")]

mod audio;
mod camera;
mod common;
#[cfg(all(debug_assertions, feature = "dev-tools"))]
mod debug;
mod game;
#[cfg(target_os = "macos")]
mod macos;
mod player;
#[cfg(all(target_os = "windows", not(debug_assertions)))]
mod windows;
mod world;

use bevy::prelude::*;

fn main() -> std::io::Result<()> {
    let mut app = App::new();

    #[cfg(target_os = "macos")]
    app.add_plugins(DefaultPlugins.set(macos::configure_runtime_paths()?));
    #[cfg(all(target_os = "windows", not(debug_assertions)))]
    app.add_plugins(DefaultPlugins.set(windows::configure_runtime_paths()?));
    #[cfg(not(any(target_os = "macos", all(target_os = "windows", not(debug_assertions)))))]
    app.add_plugins(DefaultPlugins);

    app.add_plugins(audio::SfxPlugin);
    app.add_plugins(game::GamePlugin);
    app.add_plugins(camera::CameraPlugin);
    #[cfg(all(debug_assertions, feature = "dev-tools"))]
    app.add_plugins(debug::DebugPlugin);
    app.add_plugins(player::PlayerPlugin);
    app.add_plugins(world::WorldPlugin);
    app.run();
    Ok(())
}
