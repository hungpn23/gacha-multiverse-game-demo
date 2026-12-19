use bevy::prelude::*;

use crate::world;

use super::config;
use super::utils;

#[derive(Component)]
pub(crate) struct Player {
    pub(crate) pending_movement_direction: Option<Vec3>,
    pub(super) movement: Option<Movement>,
}

impl Player {
    pub(super) fn start_movement(&mut self, transform: &Transform, movement_direction: Vec3) {
        let movement_offset_meters = movement_direction * world::TITLE_SIZE_METERS;
        let begin_translation = transform.translation;
        let end_translation = (begin_translation + movement_offset_meters).with_y(config::GROUNDED_CENTER_Y_METERS);

        self.movement = Some(Movement {
            begin_translation,
            end_translation,
            elapsed_time_seconds: 0.0,
        });
    }
}

pub(super) struct Movement {
    begin_translation: Vec3,
    end_translation: Vec3,
    elapsed_time_seconds: f32,
}

impl Movement {
    pub(super) fn update(&mut self, time: &Time, transform: &mut Transform) -> bool {
        self.elapsed_time_seconds += time.delta_secs();

        let is_movement_finished = self.elapsed_time_seconds >= config::MOVEMENT_DURATION_SECONDS;
        if is_movement_finished {
            transform.translation = self.end_translation;
        } else {
            let movement_progress = self.elapsed_time_seconds / config::MOVEMENT_DURATION_SECONDS;
            let smoothed_movement_progress = utils::cubic_smoothstep(movement_progress);
            let jump_height_meters = utils::parabolic_jump_height(movement_progress, config::JUMP_HEIGHT_METERS);

            transform.translation = self
                .begin_translation
                .lerp(self.end_translation, smoothed_movement_progress)
                + Vec3::Y * jump_height_meters;
        }

        is_movement_finished
    }
}
