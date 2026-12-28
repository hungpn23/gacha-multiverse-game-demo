use std::{
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind},
};

use bevy::prelude::error;

use super::{
    config::{PROGRESS_FILE, PROGRESS_LOCK_FILE, PROGRESS_TEMP_FILE},
    enums::SaveResult,
    types::ProgressData,
};

pub(super) fn read_progress() -> Option<ProgressData> {
    let data = fs::read(PROGRESS_FILE).and_then(|bytes| {
        serde_json::from_slice(&bytes).map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
    });

    match data {
        Ok(data) => Some(data),
        Err(error) if error.kind() == ErrorKind::NotFound => Some(ProgressData::default()),
        Err(error) => {
            error!("Cannot read {PROGRESS_FILE}: {error}");
            None
        }
    }
}

pub(super) fn save_pending(pending: ProgressData) -> SaveResult {
    // A failed lock still allows a read for display, but must prevent any write.
    let lock = lock_progress();
    let Some(saved) = read_progress() else {
        return SaveResult::Unavailable;
    };

    let updated = saved.merge(pending);
    if updated == saved {
        return SaveResult::Unchanged(saved);
    }

    match lock.and_then(|_lock| write_progress(updated)) {
        Ok(()) => SaveResult::Saved(updated),
        Err(error) => {
            error!("Cannot save {PROGRESS_FILE}: {error}");
            SaveResult::NotSaved(updated)
        }
    }
}

fn lock_progress() -> io::Result<File> {
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(PROGRESS_LOCK_FILE)?;

    lock.lock()?;
    Ok(lock)
}

fn write_progress(progress: ProgressData) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(&progress)?;

    fs::write(PROGRESS_TEMP_FILE, json)?;
    fs::rename(PROGRESS_TEMP_FILE, PROGRESS_FILE)
}
