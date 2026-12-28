use bevy::prelude::*;

use super::{
    enums::{SaveResult, SavedCounter},
    storage,
    types::ProgressData,
};

#[derive(Resource)]
pub(in crate::game) struct Progress {
    pub(in crate::game) best_score: SavedCounter,
    pub(in crate::game) total_coins: SavedCounter,
    pending: ProgressData,
}

impl Progress {
    pub(in crate::game) fn load() -> Self {
        let (best_score, total_coins) = match storage::read_progress() {
            Some(data) => (
                SavedCounter::Available(data.best_score),
                SavedCounter::Available(data.total_coins),
            ),
            None => (SavedCounter::Unavailable, SavedCounter::Unavailable),
        };

        Self {
            best_score,
            total_coins,
            pending: ProgressData::default(),
        }
    }

    pub(super) fn save_run(&mut self, score: i32, coins: u32) {
        let run_result = ProgressData::from_run(score, coins);

        self.pending = self.pending.merge(run_result);

        let result = storage::save_pending(self.pending);

        self.apply_save_result(result);
    }

    fn apply_save_result(&mut self, result: SaveResult) {
        match result {
            SaveResult::Saved(data) | SaveResult::Unchanged(data) => {
                self.best_score = SavedCounter::Available(data.best_score);
                self.total_coins = SavedCounter::Available(data.total_coins);
                self.pending = ProgressData::default();
            }
            SaveResult::NotSaved(data) => {
                self.best_score = SavedCounter::NotSaved(data.best_score);
                self.total_coins = SavedCounter::NotSaved(data.total_coins);
            }
            SaveResult::Unavailable => {
                self.best_score = SavedCounter::Unavailable;
                self.total_coins = SavedCounter::Unavailable;
            }
        }
    }
}
