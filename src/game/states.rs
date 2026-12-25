use bevy::prelude::*;

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}
