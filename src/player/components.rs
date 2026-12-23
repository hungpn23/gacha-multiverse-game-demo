use bevy::prelude::*;

use crate::{
    common::traits::EntityName,
    player::{
        config::{GROUNDED_CENTER_Y, JUMP_HEIGHT, MOVEMENT_DURATION_SECS},
        utils::{cubic_smoothstep, parabolic_jump_height},
    },
    world::TILE_SIZE,
};

#[derive(Component, Default, Reflect)]
pub(crate) struct Player {
    pub(super) movement: Option<Movement>,
    pub(crate) pending_movement_dir: Option<Vec3>,
    pub(crate) riding_log: Option<Entity>,
    pub(crate) just_landed: bool,
}

impl EntityName for Player {
    fn entity_name() -> &'static str {
        "Player"
    }
}

impl Player {
    pub(crate) fn flatten(transform: &mut Transform) {
        transform.translation.y = 0.0;
        transform.scale.y = 0.1;
    }

    pub(super) fn finish_movement(&mut self) {
        self.just_landed = true;
        self.movement = None;
    }

    pub(super) fn start_movement(&mut self, transform: &Transform, movement_dir: Vec3) {
        let movement_offset = movement_dir * TILE_SIZE;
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

#[derive(Reflect)]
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
