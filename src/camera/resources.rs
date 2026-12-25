use bevy::prelude::*;

use crate::camera::{
    config::{CAMERA_LOOK_AHEAD_Z, CAMERA_MAX_X, CAMERA_MIN_X},
    utils::calc_camera_transl,
};

#[derive(Resource)]
pub(super) struct CameraRig {
    lowest_z: f32,
}

impl CameraRig {
    pub(super) fn should_update_lowest_z(&self, just_landed: bool, new_z: f32) -> bool {
        just_landed && new_z < self.lowest_z
    }

    pub(super) fn update_lowest_z(&mut self, new_z: f32) {
        self.lowest_z = new_z;
    }

    pub(super) fn calc_target_transl(&self, player_x: f32) -> Vec3 {
        Vec3::new(
            player_x.clamp(CAMERA_MIN_X, CAMERA_MAX_X),
            0.0,
            self.lowest_z + CAMERA_LOOK_AHEAD_Z,
        )
    }

    pub(super) fn default_transf(&self) -> Transform {
        let target_transl = self.calc_target_transl(0.0);
        let mut transform = Transform::from_translation(calc_camera_transl(target_transl));

        transform.look_at(target_transl, Vec3::Y);

        transform
    }
}

impl Default for CameraRig {
    fn default() -> Self {
        Self { lowest_z: 0.0 }
    }
}
