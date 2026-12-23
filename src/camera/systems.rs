use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    camera::{CameraRig, config::CAMERA_ZOOM_WIDTH, utils::calc_next_camera_translation},
    player::Player,
};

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

pub(super) fn ctrl_camera(
    time: Res<Time>,
    mut camera_rig: ResMut<CameraRig>,
    player_components: Single<(&Player, &Transform)>,
    mut camera_transform: Single<&mut Transform, (With<Camera3d>, Without<Player>)>,
) {
    let (player, player_transform) = player_components.into_inner();

    camera_rig
        .should_update_lowest_z(player.just_landed, player_transform.translation.z)
        .then(|| camera_rig.update_lowest_z(player_transform.translation.z));

    let target_pos = camera_rig.calc_target_pos(player_transform.translation.x);

    let next_camera_translation = calc_next_camera_translation(&time, &camera_transform, target_pos);
    if camera_transform.translation != next_camera_translation {
        camera_transform.translation = next_camera_translation;
    }
}
