use bevy::prelude::*;

use crate::{
    player::Player,
    world::{Car, Train},
};

pub(super) type VehicleFilter = (Or<(With<Car>, With<Train>)>, Without<Player>);
