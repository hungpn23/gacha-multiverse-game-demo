use bevy::prelude::*;

use crate::{
    player::Player,
    world::{Car, Log, Train},
};

pub(super) type VehicleFilter = (Or<(With<Car>, With<Train>)>, Without<Player>);
pub(super) type LogFilter = (With<Log>, Without<Player>);
