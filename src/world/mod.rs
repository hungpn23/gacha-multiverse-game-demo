mod config;
mod road;
mod systems;
mod utils;

use bevy::prelude::*;

pub(crate) use {config::TILE_SIZE, road::components::Vehicle};

use crate::world::systems::{
    movement::move_vehicles,
    setup::{spawn_floor, spawn_light, spawn_test_vehicles},
};

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) struct VehicleMovement;

pub(crate) struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_floor, spawn_light, spawn_test_vehicles));
        app.add_systems(Update, move_vehicles.in_set(VehicleMovement));
    }
}
