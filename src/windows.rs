use std::{env, fs, io, path::PathBuf};

pub(super) fn configure_save_dir() -> io::Result<()> {
    let local_app_data = env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "LOCALAPPDATA is missing"))?;
    let save_dir = PathBuf::from(local_app_data).join("Crossy Road");

    fs::create_dir_all(&save_dir)?;
    env::set_current_dir(save_dir)
}
