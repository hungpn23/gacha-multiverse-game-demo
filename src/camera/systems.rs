use bevy::{camera::ScalingMode, prelude::*};

use super::components;
use super::config;

pub(super) fn spawn_main_camera(mut commands: Commands) {
    let projection = OrthographicProjection {
        scaling_mode: ScalingMode::FixedHorizontal {
            viewport_width: config::CAMERA_ZOOM_WIDTH,
        },
        ..OrthographicProjection::default_3d()
    };

    let (sin_pitch, cos_pitch) = config::CAMERA_PITCH_DEGREES.to_radians().sin_cos();
    let (sin_yaw, cos_yaw) = config::CAMERA_YAW_DEGREES.to_radians().sin_cos();
    let camera_unit_vector = Vec3::new(sin_yaw * cos_pitch, sin_pitch, cos_yaw * cos_pitch);

    let target_translation = Vec3::new(0.0, 0.0, config::CAMERA_LOOK_AHEAD_Z);

    let mut camera_transform = Transform::from_translation(
        target_translation + camera_unit_vector * config::CAMERA_DISTANCE,
    );

    camera_transform.look_at(target_translation, Vec3::Y);

    commands.spawn((
        components::MainCamera,
        Camera3d::default(),
        Projection::Orthographic(projection),
        Msaa::Sample4,
        camera_transform,
    ));
}
