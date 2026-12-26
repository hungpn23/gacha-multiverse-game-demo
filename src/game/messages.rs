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
    Debug,
}

impl EndReason {
    pub(super) fn sfx(&self) -> Option<Sfx> {
        match self {
            EndReason::Vehicle => Some(Sfx::Crash),
            EndReason::Water => Some(Sfx::Bubble),
            EndReason::Camera => Some(Sfx::BehindCamera),
            EndReason::Debug => None,
        }
    }
}
