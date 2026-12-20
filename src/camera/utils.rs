use ::bevy::prelude::*;

use super::config::{CAMERA_DISTANCE, CAMERA_PITCH_DEGREES, CAMERA_YAW_DEGREES};

pub(super) fn calc_camera_translation(target_pos: Vec3) -> Vec3 {
    let (sin_pitch, cos_pitch) = CAMERA_PITCH_DEGREES.to_radians().sin_cos();
    let (sin_yaw, cos_yaw) = CAMERA_YAW_DEGREES.to_radians().sin_cos();
    let camera_unit_vector = Vec3::new(sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch);

    camera_unit_vector * CAMERA_DISTANCE + target_pos
}
