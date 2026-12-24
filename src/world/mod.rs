mod config;
mod river;
mod road;
mod systems;
mod utils;

use bevy::prelude::*;

pub(crate) use {
    config::TILE_SIZE,
    river::{
        components::Log,
        config::{LOG_SIZE, LOG_SPEED},
        system_sets::LogMovement,
    },
    road::{components::Vehicle, system_sets::VehicleMovement},
    utils::is_test_river_row,
};

use crate::world::systems::{
    movement::{move_logs, move_vehicles},
    setup::{spawn_floor, spawn_light, spawn_test_logs, spawn_test_vehicles},
};

pub(crate) struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Startup,
            (spawn_floor, spawn_light, spawn_test_vehicles, spawn_test_logs),
        );
        app.add_systems(
            Update,
            (move_vehicles.in_set(VehicleMovement), move_logs.in_set(LogMovement)),
        );
    }
}
