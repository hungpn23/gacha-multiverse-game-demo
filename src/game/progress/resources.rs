use std::{
    fmt,
    fs::{self, OpenOptions},
    io::{self, ErrorKind},
};

use bevy::prelude::*;

use super::config::{COINS_FILE, COINS_TEMP_FILE, HIGH_SCORE_FILE, HIGH_SCORE_TEMP_FILE, PROGRESS_LOCK_FILE};

#[derive(Resource)]
pub(in crate::game) struct Progress {
    pub(in crate::game) best_score: SavedCounter,
    pub(in crate::game) total_coins: SavedCounter,
    pending_coins: u32,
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

impl Progress {
    pub(in crate::game) fn load() -> Self {
        Self {
            best_score: read_counter(HIGH_SCORE_FILE).map_or(SavedCounter::Unavailable, SavedCounter::Available),
            total_coins: read_counter(COINS_FILE).map_or(SavedCounter::Unavailable, SavedCounter::Available),
            pending_coins: 0,
        }
    }

    pub(super) fn save_run(&mut self, score: i32, coins: u32) {
        self.pending_coins = self.pending_coins.saturating_add(coins);

        // Keep the lock across both read/modify/write operations, including the temp file renames.
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(PROGRESS_LOCK_FILE)
            .and_then(|lock| {
                lock.lock()?;
                Ok(lock)
            });

        if let Err(error) = &lock {
            error!("Cannot lock {PROGRESS_LOCK_FILE}: {error}");
        }

        let score = score.max(0) as u32;
        let pending_coins = self.pending_coins;

        self.best_score = save_counter(HIGH_SCORE_FILE, HIGH_SCORE_TEMP_FILE, lock.is_ok(), |best| {
            best.max(score)
        });
        self.total_coins = save_counter(COINS_FILE, COINS_TEMP_FILE, lock.is_ok(), |total| {
            total.saturating_add(pending_coins)
        });

        if matches!(self.total_coins, SavedCounter::Available(_)) {
            self.pending_coins = 0;
        }
    }
}

fn read_counter(path: &str) -> Option<u32> {
    let value = fs::read_to_string(path).and_then(|contents| {
        contents
            .trim()
            .parse::<u32>()
            .map_err(|error| io::Error::new(ErrorKind::InvalidData, error))
    });

    match value {
        Ok(value) => Some(value),
        Err(error) if error.kind() == ErrorKind::NotFound => Some(0),
        Err(error) => {
            error!("Cannot read {path}: {error}");
            None
        }
    }
}

fn save_counter(path: &str, temp_path: &str, can_write: bool, update: impl FnOnce(u32) -> u32) -> SavedCounter {
    let Some(current) = read_counter(path) else {
        return SavedCounter::Unavailable;
    };

    let next = update(current);

    if next == current {
        SavedCounter::Available(current)
    } else if can_write {
        match fs::write(temp_path, next.to_string()).and_then(|()| fs::rename(temp_path, path)) {
            Ok(()) => SavedCounter::Available(next),
            Err(error) => {
                error!("Cannot save {path}: {error}");
                SavedCounter::NotSaved(next)
            }
        }
    } else {
        SavedCounter::NotSaved(next)
    }
}
