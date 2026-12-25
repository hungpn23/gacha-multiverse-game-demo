use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    camera::{CameraRig, config::CAMERA_ZOOM_WIDTH, utils::calc_next_camera_transl},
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
        camera_rig.default_transf(),
    ));
}

pub(super) fn reset_camera(mut camera_rig: ResMut<CameraRig>, mut transform: Single<&mut Transform, With<Camera3d>>) {
    *camera_rig = CameraRig::default();
    **transform = camera_rig.default_transf();
}

pub(super) fn ctrl_camera(
    time: Res<Time>,
    mut camera_rig: ResMut<CameraRig>,
    player_components: Single<(&Player, &Transform)>,
    mut camera_transf: Single<&mut Transform, (With<Camera3d>, Without<Player>)>,
) {
    let (player, player_transf) = player_components.into_inner();

    camera_rig
        .should_update_lowest_z(player.just_landed, player_transf.translation.z)
        .then(|| camera_rig.update_lowest_z(player_transf.translation.z));

    let target_transl = camera_rig.calc_target_transl(player_transf.translation.x);

    let next_camera_transl = calc_next_camera_transl(&time, &camera_transf, target_transl);
    if camera_transf.translation != next_camera_transl {
        camera_transf.translation = next_camera_transl;
    }
}
