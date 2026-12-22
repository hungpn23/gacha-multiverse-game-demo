use bevy::prelude::*;

use crate::{player::Player, world::Vehicle};

pub(super) type VehicleFilter = (With<Vehicle>, Without<Player>);
