use bevy::{camera::ScalingMode, prelude::*};

use crate::player::Player;

use super::config::{CAMERA_FOLLOW_LERP_SPEED_PER_SEC, CAMERA_SNAP_DISTANCE, CAMERA_ZOOM_WIDTH};
use super::resources::CameraRig;
use super::utils::calc_camera_translation;

pub(super) fn spawn_camera(mut commands: Commands, camera_rig: Res<CameraRig>) {
    let projection = OrthographicProjection {
        scaling_mode: ScalingMode::FixedHorizontal {
            viewport_width: CAMERA_ZOOM_WIDTH,
        },
        ..OrthographicProjection::default_3d()
    };

    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(projection),
        Msaa::Sample4,
        camera_rig.default_transform(),
    ));
}

pub(super) fn reset_camera(mut camera_rig: ResMut<CameraRig>, mut transform: Single<&mut Transform, With<Camera3d>>) {
    *camera_rig = CameraRig::default();
    **transform = camera_rig.default_transform();
}

pub(super) fn ctrl_camera_rig(
    mut camera_rig: ResMut<CameraRig>,
    player_components: Single<(&Player, &Transform)>,
) -> Vec3 {
    let (player, transform) = player_components.into_inner();

    if camera_rig.should_update_lowest_z(player.is_idle(), transform.translation.z) {
        camera_rig.update_lowest_z(transform.translation.z);
    }

    camera_rig.calc_target_pos(transform.translation.x)
}

pub(super) fn move_camera(
    In(target_pos): In<Vec3>,
    time: Res<Time>,
    mut transform: Single<&mut Transform, With<Camera3d>>,
) {
    let delta_secs = time.delta_secs();
    let lerp_factor = (CAMERA_FOLLOW_LERP_SPEED_PER_SEC * delta_secs).min(1.0);
    let desired_translation = calc_camera_translation(target_pos);
    let interpolated_translation = transform.translation.lerp(desired_translation, lerp_factor);
    let remaining_distance = interpolated_translation.distance(desired_translation);

    let next_translation = if remaining_distance <= CAMERA_SNAP_DISTANCE {
        desired_translation
    } else {
        interpolated_translation
    };

    if transform.translation != next_translation {
        transform.translation = next_translation;
    }
}
