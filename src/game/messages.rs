use bevy::prelude::*;

#[derive(Message)]
pub(crate) enum GameCommand {
    Start,
    End,
    Retry,
}
