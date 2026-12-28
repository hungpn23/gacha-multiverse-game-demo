use bevy::prelude::*;

use super::config::{HORN_CHANCE, HORN_DISTANCE};

#[derive(Component)]
pub(crate) struct RoadVehicle {
    pub(super) velocity_x: f32,
    pub(super) horn_checked: bool,
}

impl RoadVehicle {
    pub(crate) fn try_horn(&mut self, delta_x_to_player: f32) -> bool {
        let approach_distance = delta_x_to_player * self.velocity_x.signum();
        if self.horn_checked || !(0.0..=HORN_DISTANCE).contains(&approach_distance) {
            return false;
        }

        self.horn_checked = true;
        rand::random_bool(HORN_CHANCE)
    }
}
