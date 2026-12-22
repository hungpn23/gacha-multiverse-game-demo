mod components;
mod config;
mod systems;
mod utils;

use bevy::prelude::*;

pub(crate) use components::Vehicle;
pub(crate) use config::TILE_SIZE;

use crate::world::systems::{move_car, spawn_floor, spawn_light, spawn_test_car};

#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub(crate) struct VehicleMovement;

pub(crate) struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_floor, spawn_light, spawn_test_car));
        app.add_systems(Update, move_car.in_set(VehicleMovement));
    }
}
