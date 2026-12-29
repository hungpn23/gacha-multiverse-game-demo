use std::{env, fs, io, path::PathBuf};

use bevy::asset::AssetPlugin;

pub(super) fn configure_runtime_paths() -> io::Result<AssetPlugin> {
    let exe = env::current_exe()?;
    let exe_dir = exe
        .parent()
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Game directory not found"))?;
    let local_app_data = env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is missing"))?;
    let save_dir = PathBuf::from(local_app_data).join("Crossy Road");

    fs::create_dir_all(&save_dir)?;
    env::set_current_dir(save_dir)?;

    Ok(AssetPlugin {
        file_path: exe_dir.join("assets").to_string_lossy().into_owned(),
        ..Default::default()
    })
}
