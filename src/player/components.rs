use bevy::prelude::*;

use crate::{
    audio::Sfx,
    common::traits::EntityName,
    game::EndReason,
    player::{
        config::{DROWN_CENTER_Y, GROUNDED_CENTER_Y, JUMP_DURATION, JUMP_HEIGHT, PLAYER_SIZE},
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
    pub(super) landing_remaining: f32,
}

impl EntityName for Player {
    fn entity_name() -> &'static str {
        "Player"
    }
}

impl Player {
    pub(crate) fn mount_log(&mut self, transf: &mut Transform, log_entity: Entity, log_center_y: f32, log_height: f32) {
        self.riding_log = Some(log_entity);
        transf.translation.y = log_center_y + (log_height + PLAYER_SIZE.y) / 2.0;
    }

    pub(crate) fn apply_end_pose(&mut self, transf: &mut Transform, reason: EndReason) {
        match reason {
            EndReason::Water => {
                self.riding_log = None;
                transf.translation.y = DROWN_CENTER_Y;
            }
            EndReason::Vehicle => {
                transf.translation.y = 0.0;
                transf.scale.y = 0.1;
            }
            EndReason::Camera => {}
        }
    }

    pub(crate) fn default_transf() -> Transform {
        Transform::from_xyz(0.0, GROUNDED_CENTER_Y, 0.0)
    }

    pub(super) fn clear_landing_flag(&mut self) {
        self.just_landed = false;
    }

    pub(super) fn start_jump(
        &mut self,
        transf: &Transform,
        blocked_cells: &BlockedCells,
        sfx_writer: &mut MessageWriter<Sfx>,
        dir: Vec3,
    ) {
        let begin_transl = transf.translation;
        let end_transl = begin_transl + dir;
        if blocked_cells.blocked_at(end_transl.xz().round().as_ivec2()) {
            return;
        }

        self.riding_log = None;
        self.jump = Some(Jump {
            begin_transl,
            end_transl,
            begin_rotation: transf.rotation,
            end_rotation: Transform::IDENTITY.looking_to(dir, Vec3::Y).rotation,
            elapsed: 0.0,
        });
        sfx_writer.write(Sfx::Jump);
    }

    pub(super) fn on_jump_finished(&mut self, transf: &mut Transform) {
        self.just_landed = true;
        self.jump = None;

        self.riding_log
            .is_none()
            .then(|| transf.translation.y = GROUNDED_CENTER_Y);
    }
}

#[derive(Reflect)]
pub(super) struct Jump {
    begin_transl: Vec3,
    end_transl: Vec3,
    begin_rotation: Quat,
    end_rotation: Quat,
    elapsed: f32,
}

impl Jump {
    pub(super) fn advance_and_check_completion(&mut self, time: &Time, transf: &mut Transform) -> bool {
        self.elapsed += time.delta_secs();

        let is_finished = self.elapsed >= JUMP_DURATION;
        if is_finished {
            transf.translation = self.end_transl;
            transf.rotation = self.end_rotation;
        } else {
            let progress = self.elapsed / JUMP_DURATION;
            let smoothed_progress = cubic_smoothstep(progress);
            let height = parabolic_height(progress, JUMP_HEIGHT);

            transf.translation = self.begin_transl.lerp(self.end_transl, smoothed_progress) + Vec3::Y * height;
            transf.rotation = self.begin_rotation.slerp(self.end_rotation, smoothed_progress);
        }

        is_finished
    }

    pub(super) fn read_jump_dir(keyboard_input: &ButtonInput<KeyCode>) -> Option<Vec3> {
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
