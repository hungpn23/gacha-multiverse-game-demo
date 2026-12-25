use bevy::prelude::*;

use crate::camera::config::{
    CAMERA_DISTANCE, CAMERA_FOLLOW_SPEED, CAMERA_PITCH_DEGREES, CAMERA_SNAP_THRESHOLD, CAMERA_YAW_DEGREES,
};

pub(super) fn calc_camera_transl(target_transl: Vec3) -> Vec3 {
    let (sin_pitch, cos_pitch) = CAMERA_PITCH_DEGREES.to_radians().sin_cos();
    let (sin_yaw, cos_yaw) = CAMERA_YAW_DEGREES.to_radians().sin_cos();
    let camera_unit_vector = Vec3::new(sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch);

    camera_unit_vector * CAMERA_DISTANCE + target_transl
}

pub(super) fn calc_next_camera_transl(time: &Time, transf: &Transform, target_transl: Vec3) -> Vec3 {
    let delta_secs = time.delta_secs();
    let lerp_factor = (CAMERA_FOLLOW_SPEED * delta_secs).min(1.0);
    let desired = calc_camera_transl(target_transl);
    let interpolated = transf.translation.lerp(desired, lerp_factor);

    let remaining_distance = interpolated.distance(desired);
    if remaining_distance <= CAMERA_SNAP_THRESHOLD {
        desired
    } else {
        interpolated
    }
}
