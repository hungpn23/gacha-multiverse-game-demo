#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod audio;
mod camera;
mod common;
mod game;
mod player;
mod world;

#[cfg(feature = "dev")]
mod debug;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use bevy::prelude::*;

fn main() -> std::io::Result<AppExit> {
    // GamePlugin đọc progress.json ngay khi được đăng ký.
    #[cfg(target_os = "macos")]
    macos::configure_save_dir()?;
    #[cfg(target_os = "windows")]
    windows::configure_save_dir()?;

    let mut app = App::new();

    app.add_plugins(DefaultPlugins);
    app.add_plugins((
        audio::SfxPlugin,
        game::GamePlugin,
        camera::CameraPlugin,
        #[cfg(feature = "dev")]
        debug::DebugPlugin,
        player::PlayerPlugin,
        world::WorldPlugin,
    ));

    Ok(app.run())
}
