mod config;
mod rail;
mod river;
mod road;
mod systems;
mod utils;

use bevy::prelude::*;

pub(crate) use {
    config::{PLAYABLE_HALF_WIDTH, TEST_STONE_CELL, TEST_TREE_CELL},
    rail::components::Train,
    river::{
        components::Log,
        config::{LOG_SIZE, LOG_SPEED},
        system_sets::LogMovement,
    },
    road::{components::Car, system_sets::VehicleMovement},
    utils::is_test_river_row,
};

use crate::{
    game::GameState,
    world::{
        rail::systems::{move_trains, reset_trains, spawn_test_railway},
        systems::{
            movement::{move_cars, move_logs},
            setup::{spawn_floor, spawn_light, spawn_test_cars, spawn_test_logs, spawn_test_stones, spawn_test_tree},
        },
    },
};

pub(crate) struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (
                spawn_floor,
                spawn_light,
                spawn_test_cars,
                spawn_test_logs,
                spawn_test_railway,
                spawn_test_stones,
                spawn_test_tree,
            ),
        );
        app.add_systems(OnExit(GameState::GameOver), reset_trains);

        app.add_systems(
            Update,
            (
                (move_cars, move_trains).in_set(VehicleMovement),
                move_logs.in_set(LogMovement),
            ),
        );
    }
}
