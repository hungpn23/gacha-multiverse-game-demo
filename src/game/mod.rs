mod coin;
mod config;
mod messages;
mod score;
mod screen;
mod states;
mod system_sets;
mod systems;
mod types;

use bevy::prelude::*;

pub(crate) use {
    coin::{CoinAssets, spawn_grass_coins},
    messages::{EndReason, GameCommand},
    states::GameState,
    system_sets::{GameCommandWriter, LogCollision},
};

use self::{
    coin::{
        CoinCount,
        systems::{collect_coins, rotate_coins, setup_coin_hud},
    },
    score::{Score, setup_score, update_score},
    screen::systems::{show_game_over, show_menu},
};

use crate::{
    game::systems::{
        handle_game_cmd, handle_log_collision, handle_vehicle_collision, write_retry_cmd, write_start_cmd,
    },
    player::PlayerJump,
    world::LogMovement,
};

pub(crate) struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.init_resource::<Score>();
        app.init_resource::<CoinCount>();
        app.add_message::<GameCommand>();
        app.add_systems(OnEnter(GameState::Menu), show_menu);
        app.add_systems(OnEnter(GameState::GameOver), show_game_over);
        app.add_systems(OnEnter(GameState::Playing), (setup_score, setup_coin_hud));
        app.add_systems(
            Update,
            (
                rotate_coins,
                (update_score, collect_coins)
                    .after(PlayerJump)
                    .run_if(in_state(GameState::Playing)),
                write_start_cmd
                    .in_set(GameCommandWriter)
                    .run_if(in_state(GameState::Menu)),
                write_retry_cmd
                    .in_set(GameCommandWriter)
                    .run_if(in_state(GameState::GameOver)),
                handle_log_collision
                    .in_set(GameCommandWriter)
                    .in_set(LogCollision)
                    .after(PlayerJump)
                    .after(LogMovement)
                    .run_if(in_state(GameState::Playing)),
            ),
        );
        app.add_systems(
            PostUpdate,
            (
                handle_vehicle_collision
                    .after(TransformSystems::Propagate)
                    .in_set(GameCommandWriter)
                    .run_if(in_state(GameState::Playing)),
                handle_game_cmd.after(GameCommandWriter),
            ),
        );
    }
}
