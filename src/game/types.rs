use bevy::prelude::*;

use crate::{
    player::Player,
    world::{Log, RoadVehicle, Train},
};

pub(super) type VehicleFilter = (Or<(With<RoadVehicle>, With<Train>)>, Without<Player>);
pub(super) type LogFilter = (With<Log>, Without<Player>);
