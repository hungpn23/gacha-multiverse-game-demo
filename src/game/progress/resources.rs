use std::{
    fmt,
    fs::{self, OpenOptions},
    io::{self, ErrorKind},
};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::config::{PROGRESS_FILE, PROGRESS_LOCK_FILE, PROGRESS_TEMP_FILE};

#[derive(Resource)]
pub(in crate::game) struct Progress {
    pub(in crate::game) best_score: SavedCounter,
    pub(in crate::game) total_coins: SavedCounter,
    pending: ProgressData,
}

pub(in crate::game) enum SavedCounter {
    Available(u32),
    Unavailable,
    NotSaved(u32),
}

impl fmt::Display for SavedCounter {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Available(value) => write!(formatter, "{value}"),
            Self::Unavailable => formatter.write_str("unavailable"),
            Self::NotSaved(value) => write!(formatter, "{value} (not saved)"),
        }
    }
}

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq, Serialize)]
struct ProgressData {
    best_score: u32,
    total_coins: u32,
}

impl Progress {
    pub(in crate::game) fn load() -> Self {
        let saved = read_progress();

        Self {
            best_score: saved.map_or(SavedCounter::Unavailable, |data| {
                SavedCounter::Available(data.best_score)
            }),
            total_coins: saved.map_or(SavedCounter::Unavailable, |data| {
                SavedCounter::Available(data.total_coins)
            }),
            pending: ProgressData::default(),
        }
    }

    pub(super) fn save_run(&mut self, score: i32, coins: u32) {
        self.pending.best_score = self.pending.best_score.max(score.max(0) as u32);
        self.pending.total_coins = self.pending.total_coins.saturating_add(coins);

        // Keep the lock across reading, updating and replacing the save.
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(PROGRESS_LOCK_FILE)
            .and_then(|lock| {
                lock.lock()?;
                Ok(lock)
            });

        let Some(saved) = read_progress() else {
            self.best_score = SavedCounter::Unavailable;
            self.total_coins = SavedCounter::Unavailable;
            return;
        };

        let updated = ProgressData {
            best_score: saved.best_score.max(self.pending.best_score),
            total_coins: saved.total_coins.saturating_add(self.pending.total_coins),
        };

        let result = if saved == updated {
            Ok(())
        } else {
            lock.and_then(|_lock| write_progress(updated))
        };

        match result {
            Ok(()) => {
                self.best_score = SavedCounter::Available(updated.best_score);
                self.total_coins = SavedCounter::Available(updated.total_coins);
                self.pending = ProgressData::default();
            }
            Err(error) => {
                error!("Cannot save {PROGRESS_FILE}: {error}");
                self.best_score = SavedCounter::NotSaved(updated.best_score);
                self.total_coins = SavedCounter::NotSaved(updated.total_coins);
            }
        }
    }
}

fn read_progress() -> Option<ProgressData> {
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

fn write_progress(progress: ProgressData) -> io::Result<()> {
    let json = serde_json::to_vec_pretty(&progress)?;

    fs::write(PROGRESS_TEMP_FILE, json)?;
    fs::rename(PROGRESS_TEMP_FILE, PROGRESS_FILE)
}
