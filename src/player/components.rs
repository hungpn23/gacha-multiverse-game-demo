use bevy::prelude::*;

use crate::{
    common::traits::EntityName,
    player::{
        config::{GROUNDED_CENTER_Y, JUMP_DURATION_SECS, JUMP_HEIGHT},
        utils::{cubic_smoothstep, parabolic_height},
    },
    world::{PLAYABLE_HALF_WIDTH, TEST_STONE_CELL, TEST_TREE_CELL},
};

#[derive(Component, Default, Reflect)]
pub(crate) struct Player {
    pub(super) jump: Option<Jump>,
    pub(crate) pending_jump_dir: Option<Vec3>,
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

    pub(crate) fn sink(transform: &mut Transform) {
        transform.translation.y = 0.0;
        transform.scale.y = 0.3;
    }

    pub(crate) fn default_transform() -> Transform {
        Transform::from_xyz(0.0, GROUNDED_CENTER_Y, 0.0)
    }

    pub(crate) fn is_blocked(next_translation: Vec3) -> bool {
        let next_rounded_xz: Vec2 = next_translation.xz().round();

        next_rounded_xz.x.abs() > PLAYABLE_HALF_WIDTH
            || next_rounded_xz == TEST_STONE_CELL
            || next_rounded_xz == TEST_TREE_CELL
    }

    pub(super) fn before_handle_jump(&mut self) {
        self.just_landed = false;
    }

    pub(super) fn start_jump(&mut self, transform: &Transform, dir: Vec3) {
        let begin_translation = transform.translation;
        let end_translation = begin_translation + dir;
        if Self::is_blocked(end_translation) {
            return;
        }

        self.riding_log = None;
        self.jump = Some(Jump {
            begin_translation,
            end_translation,
            elapsed_secs: 0.0,
        });
    }

    pub(super) fn on_jump_finished(&mut self, transform: &mut Transform) {
        self.just_landed = true;
        self.jump = None;

        self.riding_log
            .is_none()
            .then(|| transform.translation.y = GROUNDED_CENTER_Y);
    }
}

#[derive(Reflect)]
pub(super) struct Jump {
    begin_translation: Vec3,
    end_translation: Vec3,
    elapsed_secs: f32,
}

impl Jump {
    pub(super) fn update(&mut self, time: &Time, transform: &mut Transform) -> bool {
        self.elapsed_secs += time.delta_secs();

        let is_finished = self.elapsed_secs >= JUMP_DURATION_SECS;
        if is_finished {
            transform.translation = self.end_translation;
        } else {
            let progress = self.elapsed_secs / JUMP_DURATION_SECS;
            let smoothed_progress = cubic_smoothstep(progress);
            let height = parabolic_height(progress, JUMP_HEIGHT);

            transform.translation =
                self.begin_translation.lerp(self.end_translation, smoothed_progress) + Vec3::Y * height;
        }

        is_finished
    }

    pub(super) fn get_jump_dir(keyboard_input: &ButtonInput<KeyCode>) -> Option<Vec3> {
        if keyboard_input.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
            return Some(Vec3::NEG_Z);
        }

        if keyboard_input.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
            return Some(Vec3::Z);
        }

        if keyboard_input.any_just_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
            return Some(Vec3::NEG_X);
        }

        if keyboard_input.any_just_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
            return Some(Vec3::X);
        }

        None
    }
}
