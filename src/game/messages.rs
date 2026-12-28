use bevy::prelude::*;

use super::GameState;
use crate::audio::Sfx;

#[derive(Message)]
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

#[derive(Event, Clone, Copy)]
pub(crate) enum EndReason {
    Vehicle,
    Water,
    Camera,
}

impl EndReason {
    pub(super) fn sfx(&self) -> Sfx {
        match self {
            EndReason::Vehicle => Sfx::Crash,
            EndReason::Water => Sfx::Bubble,
            EndReason::Camera => Sfx::BehindCamera,
        }
    }
}
