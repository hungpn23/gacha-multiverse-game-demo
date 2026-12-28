mod coin;
mod config;
mod landing;
mod messages;
mod progress;
mod river;
mod score;
mod screen;
mod states;
mod system_sets;
mod systems;
mod types;
mod vehicle;

use bevy::prelude::*;

pub(crate) use {
    messages::{EndReason, GameCommand},
    states::GameState,
    system_sets::{GameCommandWriter, LogCollision},
};

use self::{
    coin::{CoinCount, animate_coin_hud, collect_coins, spawn_coin_hud, sync_coin_hud},
    progress::{Progress, save_run_progress},
    score::{Score, spawn_score_hud, sync_score_hud},
    screen::systems::{show_game_over, show_menu},
    systems::{
        end_run, handle_game_cmd, handle_player_row, handle_vehicle_interactions, write_retry_cmd, write_start_cmd,
    },
};

use crate::{player::PlayerJump, world::LogMovement};

pub(crate) struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.init_resource::<Score>();
        app.init_resource::<CoinCount>();
        app.insert_resource(Progress::load());
        app.add_message::<GameCommand>();
        app.add_observer(end_run);

        app.add_systems(OnEnter(GameState::Menu), show_menu);
        app.add_systems(
            OnEnter(GameState::Playing),
            (Score::reset, CoinCount::reset, spawn_score_hud, spawn_coin_hud),
        );
        app.add_systems(
            OnEnter(GameState::GameOver),
            (save_run_progress, show_game_over).chain(),
        );

        app.add_systems(
            Update,
            (
                (Score::update, sync_score_hud).chain(),
                (collect_coins, sync_coin_hud, animate_coin_hud).chain(),
            )
                .after(PlayerJump)
                .run_if(in_state(GameState::Playing)),
        );

        app.add_systems(
            Update,
            (
                write_start_cmd
                    .in_set(GameCommandWriter)
                    .run_if(in_state(GameState::Menu)),
                write_retry_cmd
                    .in_set(GameCommandWriter)
                    .run_if(in_state(GameState::GameOver)),
                (handle_player_row.in_set(GameCommandWriter), handle_game_cmd)
                    .chain()
                    .in_set(LogCollision)
                    .after(PlayerJump)
                    .after(LogMovement)
                    .run_if(in_state(GameState::Playing)),
            ),
        );
        app.add_systems(
            PostUpdate,
            (
                handle_vehicle_interactions
                    .after(TransformSystems::Propagate)
                    .in_set(GameCommandWriter)
                    .run_if(in_state(GameState::Playing)),
                handle_game_cmd.after(GameCommandWriter),
            ),
        );
    }
}
