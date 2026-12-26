use bevy::prelude::*;

use super::config::HORN_DISTANCE;

#[derive(Component)]
pub(crate) struct Car {
    pub(super) speed: f32,
    pub(super) horn_played: bool,
}

impl Car {
    pub(crate) fn try_horn(&mut self, distance: f32) -> bool {
        let approach_distance = distance * self.speed.signum();
        let should_play = !self.horn_played && (0.0..=HORN_DISTANCE).contains(&approach_distance);

        should_play.then(|| self.horn_played = true);
        should_play
    }
}
