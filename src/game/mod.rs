mod coin;
mod config;
mod enums;
mod events;
mod landing;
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

pub(crate) use {enums::EndReason, events::GameCommand, states::GameState, system_sets::LogCollision};

use self::{
    coin::{CoinCount, animate_coin_hud, collect_coins, spawn_coin_hud, sync_coin_hud},
    progress::{Progress, save_run_progress},
    score::{Score, spawn_score_hud, sync_score_hud},
    screen::systems::{show_game_over, show_menu},
    systems::{
        handle_player_landed, handle_vehicle_interactions, on_game_command, on_run_ended, trigger_retry_cmd,
        trigger_start_cmd,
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

        app.add_observer(on_game_command);
        app.add_observer(on_run_ended);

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
                trigger_start_cmd.run_if(in_state(GameState::Menu)),
                trigger_retry_cmd.run_if(in_state(GameState::GameOver)),
                handle_player_landed
                    .in_set(LogCollision)
                    .after(PlayerJump)
                    .after(LogMovement)
                    .run_if(in_state(GameState::Playing)),
            ),
        );
        app.add_systems(
            PostUpdate,
            handle_vehicle_interactions
                .after(TransformSystems::Propagate)
                .run_if(in_state(GameState::Playing)),
        );
    }
}
