use bevy::prelude::*;

use crate::audio::Sfx;

use super::config::HORN_DISTANCE;

#[derive(Component)]
pub(crate) struct Car {
    pub(super) speed: f32,
    pub(super) horn_played: bool,
}

impl Car {
    pub(crate) fn try_horn(&mut self, sfx_writer: &mut MessageWriter<Sfx>, distance: f32) {
        let approach_distance = distance * self.speed.signum();
        let should_play = !self.horn_played && (0.0..=HORN_DISTANCE).contains(&approach_distance);

        if should_play {
            self.horn_played = true;
            sfx_writer.write(Sfx::Horn);
        }
    }
}
