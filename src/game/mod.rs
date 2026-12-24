mod systems;
mod types;

use bevy::prelude::*;

use crate::{
    game::systems::{
        handle_game_cmd, handle_log_collision, handle_vehicle_collision, write_retry_cmd, write_start_cmd,
    },
    player::PlayerJump,
    world::{LogMovement, VehicleMovement},
};

#[derive(States, Default, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

#[derive(Message)]
pub(crate) enum GameCommand {
    Start,
    End,
    Retry,
}

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) struct GameCommandWriter;

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) struct LogCollision;

pub(crate) struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.add_message::<GameCommand>();
        app.add_systems(
            Update,
            (
                write_start_cmd
                    .in_set(GameCommandWriter)
                    .run_if(in_state(GameState::Menu)),
                write_retry_cmd
                    .in_set(GameCommandWriter)
                    .run_if(in_state(GameState::GameOver)),
                handle_vehicle_collision
                    .in_set(GameCommandWriter)
                    .after(PlayerJump)
                    .after(VehicleMovement)
                    .run_if(in_state(GameState::Playing)),
                handle_game_cmd.after(GameCommandWriter),
                handle_log_collision
                    .in_set(GameCommandWriter)
                    .in_set(LogCollision)
                    .after(PlayerJump)
                    .after(LogMovement)
                    .run_if(in_state(GameState::Playing)),
            ),
        );
    }
}
