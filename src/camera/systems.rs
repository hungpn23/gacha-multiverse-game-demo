use bevy::{camera::ScalingMode, prelude::*};

use crate::{
    camera::{CameraRig, config::CAMERA_ZOOM_WIDTH, utils::calc_next_camera_transl},
    game::{EndReason, GameCommand},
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

pub(super) fn reset_camera(mut camera_rig: ResMut<CameraRig>, mut transf: Single<&mut Transform, With<Camera3d>>) {
    *camera_rig = CameraRig::default();
    **transf = camera_rig.default_transf();
}

pub(super) fn follow_player(
    time: Res<Time>,
    mut camera_rig: ResMut<CameraRig>,
    player_components: Single<(&Player, &Transform)>,
    mut camera_transf: Single<&mut Transform, (With<Camera3d>, Without<Player>)>,
) {
    let (player, player_transf) = player_components.into_inner();

    if player.just_landed && player_transf.translation.z < camera_rig.anchor_z {
        camera_rig.anchor_z = player_transf.translation.z;
    }

    camera_rig.auto_scroll(time.delta_secs());

    let target_transl = camera_rig.calc_target_transl(player_transf.translation.x);

    let next_camera_transl = calc_next_camera_transl(&time, &camera_transf, target_transl);
    if camera_transf.translation != next_camera_transl {
        camera_transf.translation = next_camera_transl;
    }
}

pub(super) fn check_player_below_viewport(
    mut msg_writer: MessageWriter<GameCommand>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    player_global_transf: Single<&GlobalTransform, With<Player>>,
) {
    let (camera, camera_global_transf) = camera.into_inner();

    if let Some(viewport) = camera.logical_viewport_rect()
        && let Ok(player_pos) = camera.world_to_viewport(camera_global_transf, player_global_transf.translation())
        && player_pos.y > viewport.max.y
    {
        msg_writer.write(GameCommand::End(EndReason::Camera));
    }
}
