use bevy::prelude::*;

use crate::world;

use super::config::{GROUNDED_CENTER_Y, JUMP_HEIGHT, MOVEMENT_DURATION_SECS};
use super::utils::{cubic_smoothstep, parabolic_jump_height};

#[derive(Component, Default)]
pub(crate) struct Player {
    pub(super) movement: Option<Movement>,
    pub(crate) pending_movement_dir: Option<Vec3>,
}

impl Player {
    pub(crate) fn is_idle(&self) -> bool {
        self.movement.is_none()
    }

    pub(super) fn start_movement(&mut self, transform: &Transform, movement_dir: Vec3) {
        let movement_offset = movement_dir * world::TILE_SIZE;
        let begin_translation = transform.translation;
        let end_translation = (begin_translation + movement_offset).with_y(GROUNDED_CENTER_Y);

        self.movement = Some(Movement {
            begin_translation,
            end_translation,
            elapsed_secs: 0.0,
        });
    }

    pub(super) fn default_transform() -> Transform {
        Transform::from_xyz(0.0, GROUNDED_CENTER_Y, 0.0)
    }
}

pub(super) struct Movement {
    begin_translation: Vec3,
    end_translation: Vec3,
    elapsed_secs: f32,
}

impl Movement {
    pub(super) fn update(&mut self, time: &Time, transform: &mut Transform) -> bool {
        self.elapsed_secs += time.delta_secs();

        let is_movement_finished = self.elapsed_secs >= MOVEMENT_DURATION_SECS;
        if is_movement_finished {
            transform.translation = self.end_translation;
        } else {
            let movement_progress = self.elapsed_secs / MOVEMENT_DURATION_SECS;
            let smoothed_movement_progress = cubic_smoothstep(movement_progress);
            let jump_height = parabolic_jump_height(movement_progress, JUMP_HEIGHT);

            transform.translation = self
                .begin_translation
                .lerp(self.end_translation, smoothed_movement_progress)
                + Vec3::Y * jump_height;
        }

        is_movement_finished
    }
}
