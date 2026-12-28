use bevy::prelude::*;

use crate::{
    player::Player,
    world::{Log, RoadVehicle, Train},
};

pub(super) type VehicleFilter = (Or<(With<RoadVehicle>, With<Train>)>, Without<Player>);
pub(super) type RiverLogs<'w, 's> =
    Query<'w, 's, (Entity, &'static mut Log, &'static Transform, &'static ChildOf), Without<Player>>;
