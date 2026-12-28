use bevy::prelude::*;

use super::{EndReason, GameState};

#[derive(Event)]
pub(crate) enum GameCommand {
    Start,
    End(EndReason),
    Retry,
}

impl GameCommand {
    pub(super) fn is_valid_in(&self, state: GameState) -> bool {
        matches!(
            (state, self),
            (GameState::Menu, Self::Start) | (GameState::Playing, Self::End(_)) | (GameState::GameOver, Self::Retry)
        )
    }
}

#[derive(Event)]
pub(super) struct RunEnded {
    pub reason: EndReason,
}
