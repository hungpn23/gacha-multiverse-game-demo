use bevy::prelude::*;

use crate::camera::{
    config::{CAMERA_LOOK_AHEAD_Z, CAMERA_MAX_X, CAMERA_MIN_X, CAMERA_SCROLL_SPEED},
    utils::calc_camera_transl,
};

#[derive(Resource)]
pub(crate) struct CameraRig {
    pub(super) anchor_z: f32,
    scroll_speed: f32,
}

impl CameraRig {
    pub(crate) fn anchor_z(&self) -> f32 {
        self.anchor_z
    }

    pub(super) fn auto_scroll(&mut self, delta_secs: f32) {
        self.anchor_z -= self.scroll_speed * delta_secs;
    }

    pub(super) fn calc_target_transl(&self, player_x: f32) -> Vec3 {
        Vec3::new(
            player_x.clamp(CAMERA_MIN_X, CAMERA_MAX_X),
            0.0,
            self.anchor_z + CAMERA_LOOK_AHEAD_Z,
        )
    }

    pub(super) fn default_transf(&self) -> Transform {
        let target_transl = self.calc_target_transl(0.0);
        let mut transf = Transform::from_translation(calc_camera_transl(target_transl));

        transf.look_at(target_transl, Vec3::Y);

        transf
    }
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            anchor_z: 0.0,
            scroll_speed: CAMERA_SCROLL_SPEED,
        }
    }
}
