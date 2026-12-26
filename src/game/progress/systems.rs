use bevy::prelude::*;

use super::resources::Progress;
use crate::game::{coin::CoinCount, score::Score};

pub(in crate::game) fn save_run_progress(score: Res<Score>, coins: Res<CoinCount>, mut progress: ResMut<Progress>) {
    progress.save_run(score.0, coins.0);
}
