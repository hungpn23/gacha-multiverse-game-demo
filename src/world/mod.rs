mod coin;
mod components;
mod config;
mod obstacles;
mod rail;
mod resources;
mod river;
mod road;
mod systems;
mod types;
mod utils;

use bevy::{app::AnimationSystems, prelude::*};

pub(crate) use {
    coin::components::{Coin, CoinPickup},
    components::RowKind,
    config::PLAYABLE_HALF_WIDTH,
    obstacles::resources::BlockedCells,
    rail::components::Train,
    river::{components::Log, system_sets::LogMovement},
    road::{components::RoadVehicle, system_sets::VehicleMovement},
};

use crate::{
    game::GameState,
    player::PlayerJump,
    world::{
        coin::systems::{animate_coin_pickups, rotate_coins},
        rail::systems::move_trains,
        river::systems::move_logs,
        road::systems::move_road_vehicles,
        systems::{despawn_rows_behind_camera, extend_rows, reset_rows, setup_rows, spawn_light},
    },
};

pub(crate) struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (setup_rows, spawn_light));
        app.add_systems(OnExit(GameState::GameOver), reset_rows);

        app.add_systems(
            PostUpdate,
            (
                despawn_rows_behind_camera.run_if(in_state(GameState::Playing)),
                animate_coin_pickups.before(AnimationSystems),
            ),
        );

        app.add_systems(
            Update,
            (
                (move_road_vehicles, move_trains).in_set(VehicleMovement),
                move_logs.in_set(LogMovement),
                rotate_coins,
                extend_rows.after(PlayerJump).run_if(in_state(GameState::Playing)),
            ),
        );
    }
}
