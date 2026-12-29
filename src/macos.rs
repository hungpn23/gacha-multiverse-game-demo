use std::{env, fs, io};

use bevy::asset::AssetPlugin;

pub(super) fn configure_runtime_paths() -> io::Result<AssetPlugin> {
    let exe = env::current_exe()?;
    let mut assets = AssetPlugin::default();

    if let Some(contents) = exe.parent().and_then(|macos| macos.parent())
        && contents.ends_with("Contents")
        && contents.parent().and_then(|bundle| bundle.extension()) == Some("app".as_ref())
    {
        let home =
            env::home_dir().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Home directory not found"))?;
        let save_dir = home.join("Library/Application Support/Crossy Road");

        fs::create_dir_all(&save_dir)?;
        env::set_current_dir(save_dir)?;
        assets.file_path = contents.join("Resources/assets").to_string_lossy().into_owned();
    }

    Ok(assets)
}
