use std::{fs, io::ErrorKind};

use bevy::prelude::error;

const HIGH_SCORE_FILE: &str = "highscore.txt";
const HIGH_SCORE_TEMP_FILE: &str = "highscore.tmp";

pub(super) enum HighScoreResult {
    Available(u32),
    Unavailable,
    NotSaved(u32),
}

// Board 19: keep the old record intact if reading or writing fails.
pub(super) fn update_high_score(score: i32) -> HighScoreResult {
    let best = match fs::read_to_string(HIGH_SCORE_FILE) {
        Ok(contents) => {
            let contents = contents.trim();
            let parsed = contents.parse::<u32>();

            match parsed {
                Ok(best) => best,
                Err(error) => {
                    error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
                    return HighScoreResult::Unavailable;
                }
            }
        }
        Err(error) if error.kind() == ErrorKind::NotFound => 0,
        Err(error) => {
            error!("Cannot read high score from {HIGH_SCORE_FILE}: {error}");
            return HighScoreResult::Unavailable;
        }
    };

    let score = score as u32;

    if score <= best {
        return HighScoreResult::Available(best);
    }

    if let Err(error) = fs::write(HIGH_SCORE_TEMP_FILE, score.to_string()) {
        error!("Cannot save high score to {HIGH_SCORE_TEMP_FILE}: {error}");
        return HighScoreResult::NotSaved(score);
    }

    if let Err(error) = fs::rename(HIGH_SCORE_TEMP_FILE, HIGH_SCORE_FILE) {
        error!("Cannot replace {HIGH_SCORE_FILE}: {error}");
        return HighScoreResult::NotSaved(score);
    }

    HighScoreResult::Available(score)
}
