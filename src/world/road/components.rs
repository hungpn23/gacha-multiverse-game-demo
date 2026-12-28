use bevy::prelude::*;

use crate::audio::Sfx;

use super::config::HORN_DISTANCE;

#[derive(Component)]
pub(crate) struct RoadVehicle {
    pub(super) velocity_x: f32,
    pub(super) horn_played: bool,
}

impl RoadVehicle {
    pub(crate) fn try_horn(&mut self, sfx_writer: &mut MessageWriter<Sfx>, delta_x_to_player: f32) {
        let approach_distance = delta_x_to_player * self.velocity_x.signum();
        let should_play = !self.horn_played && (0.0..=HORN_DISTANCE).contains(&approach_distance);

        if should_play {
            self.horn_played = true;
            sfx_writer.write(Sfx::Horn);
        }
    }
}
