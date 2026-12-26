use bevy::prelude::*;

use crate::{
    audio::Sfx,
    common::traits::EntityName,
    player::{
        config::{GROUNDED_CENTER_Y, JUMP_DURATION_SECS, JUMP_HEIGHT},
        utils::{cubic_smoothstep, parabolic_height},
    },
    world::BlockedCells,
};

#[derive(Component, Default, Reflect)]
pub(crate) struct Player {
    pub(super) jump: Option<Jump>,
    pub(crate) pending_jump_dir: Option<Vec3>,
    pub(crate) riding_log: Option<Entity>,
    pub(crate) just_landed: bool,
}

#[derive(Component, Default)]
pub(super) struct ChickenModel {
    pub(super) landing_remaining_secs: f32,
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

    pub(crate) fn default_transf() -> Transform {
        Transform::from_xyz(0.0, GROUNDED_CENTER_Y, 0.0)
    }

    pub(super) fn before_handle_jump(&mut self) {
        self.just_landed = false;
    }

    pub(super) fn start_jump(
        &mut self,
        transform: &Transform,
        blocked_cells: &BlockedCells,
        sfx_writer: &mut MessageWriter<Sfx>,
        dir: Vec3,
    ) {
        let begin_transl = transform.translation;
        let end_transl = begin_transl + dir;
        if blocked_cells.blocked_at(end_transl.xz().round().as_ivec2()) {
            return;
        }

        self.riding_log = None;
        self.jump = Some(Jump {
            begin_transl,
            end_transl,
            begin_rotation: transform.rotation,
            end_rotation: Transform::IDENTITY.looking_to(dir, Vec3::Y).rotation,
            elapsed_secs: 0.0,
        });
        sfx_writer.write(Sfx::Jump);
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
    begin_transl: Vec3,
    end_transl: Vec3,
    begin_rotation: Quat,
    end_rotation: Quat,
    elapsed_secs: f32,
}

impl Jump {
    pub(super) fn update(&mut self, time: &Time, transform: &mut Transform) -> bool {
        self.elapsed_secs += time.delta_secs();

        let is_finished = self.elapsed_secs >= JUMP_DURATION_SECS;
        if is_finished {
            transform.translation = self.end_transl;
            transform.rotation = self.end_rotation;
        } else {
            let progress = self.elapsed_secs / JUMP_DURATION_SECS;
            let smoothed_progress = cubic_smoothstep(progress);
            let height = parabolic_height(progress, JUMP_HEIGHT);

            transform.translation = self.begin_transl.lerp(self.end_transl, smoothed_progress) + Vec3::Y * height;
            transform.rotation = self.begin_rotation.slerp(self.end_rotation, smoothed_progress);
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
