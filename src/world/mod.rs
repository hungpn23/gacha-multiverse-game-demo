mod components;
mod config;
mod obstacles;
mod rail;
mod resources;
mod river;
mod road;
mod systems;

use bevy::prelude::*;

pub(crate) use {
    config::{PLAYABLE_HALF_WIDTH, TILE_THICKNESS},
    obstacles::resources::BlockedCells,
    rail::components::Train,
    river::{
        components::Log,
        config::{LOG_SIZE, LOG_SPEED},
        system_sets::LogMovement,
    },
    road::{components::Car, system_sets::VehicleMovement},
};

use crate::{
    game::GameState,
    player::PlayerJump,
    world::{
        rail::systems::move_trains,
        river::systems::move_logs,
        road::systems::move_cars,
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
            despawn_rows_behind_camera.run_if(in_state(GameState::Playing)),
        );

        app.add_systems(
            Update,
            (
                (move_cars, move_trains).in_set(VehicleMovement),
                move_logs.in_set(LogMovement),
                extend_rows.after(PlayerJump).run_if(in_state(GameState::Playing)),
            ),
        );
    }
}
