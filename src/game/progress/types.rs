use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Deserialize, PartialEq, Eq, Serialize)]
pub(super) struct ProgressData {
    pub(super) best_score: u32,
    pub(super) total_coins: u32,
}

impl ProgressData {
    pub(super) fn from_run(score: i32, coins: u32) -> Self {
        Self {
            best_score: score.max(0) as u32,
            total_coins: coins,
        }
    }

    pub(super) fn merge(self, other: Self) -> Self {
        Self {
            best_score: self.best_score.max(other.best_score),
            total_coins: self.total_coins.saturating_add(other.total_coins),
        }
    }
}
