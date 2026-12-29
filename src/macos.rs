use std::{env, fs, io};

pub(super) fn configure_save_dir() -> io::Result<()> {
    let home_dir =
        env::home_dir().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "Home directory not found"))?;
    let save_dir = home_dir.join("Library/Application Support/Crossy Road");

    fs::create_dir_all(&save_dir)?;
    env::set_current_dir(save_dir)
}
