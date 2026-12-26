use bevy::prelude::*;

use crate::audio::Sfx;

#[derive(Message)]
pub(crate) enum GameCommand {
    Start,
    End(EndReason),
    Retry,
}

#[derive(Clone, Copy)]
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
