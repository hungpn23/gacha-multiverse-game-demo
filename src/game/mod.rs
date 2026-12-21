mod systems;

use bevy::prelude::*;

use systems::{handle_game_cmd, write_start_cmd};

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

#[derive(Message)]
enum GameCommand {
    Start,
    End,
    Retry,
}

pub(crate) struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.add_message::<GameCommand>();
        app.add_systems(
            Update,
            (write_start_cmd.run_if(in_state(GameState::Menu)), handle_game_cmd).chain(),
        );
    }
}
