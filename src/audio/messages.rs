use bevy::prelude::*;

#[derive(Message)]
pub(crate) enum Sfx {
    Click,
    Jump,
    Coin,
    Crash,
    Bubble,
    Horn,
    BehindCamera,
}
