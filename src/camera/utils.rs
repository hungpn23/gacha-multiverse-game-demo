use ::bevy::prelude::*;

use crate::camera::config::{CAMERA_DISTANCE, CAMERA_PITCH_DEGREES, CAMERA_SNAP_DISTANCE, CAMERA_YAW_DEGREES};

pub(super) fn calc_camera_translation(target_pos: Vec3) -> Vec3 {
    let (sin_pitch, cos_pitch) = CAMERA_PITCH_DEGREES.to_radians().sin_cos();
    let (sin_yaw, cos_yaw) = CAMERA_YAW_DEGREES.to_radians().sin_cos();
    let camera_unit_vector = Vec3::new(sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch);

    camera_unit_vector * CAMERA_DISTANCE + target_pos
}

pub(super) fn snap_translation_if_close(interpolated_translation: Vec3, desired_translation: Vec3) -> Vec3 {
    let remaining_distance = interpolated_translation.distance(desired_translation);
    if remaining_distance <= CAMERA_SNAP_DISTANCE {
        desired_translation
    } else {
        interpolated_translation
    }
}
