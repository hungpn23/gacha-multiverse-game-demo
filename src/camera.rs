use bevy::{camera::ScalingMode, prelude::*};

use crate::{config, game::GameState, player::Player};

pub struct GameCameraPlugin;

impl Plugin for GameCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>();
        app.add_systems(Startup, setup_camera);

        let update_camera = adjust_camera.after(crate::player::move_player);

        app.add_systems(Update, update_camera.run_if(in_state(GameState::Playing)));
        app.add_systems(OnExit(GameState::GameOver), reset_camera);
    }
}

#[derive(Resource)]
pub(crate) struct CameraRig {
    pitch: f32,
    yaw: f32,
    distance: f32,
    zoom_width: f32,
    follow_lerp_speed: f32,
    furthest_player_row_z: f32,
    pub(crate) scroll_anchor_z: f32,
    auto_scroll_speed: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            pitch: config::CAMERA_PITCH,
            yaw: config::CAMERA_YAW,
            distance: config::CAMERA_DISTANCE,
            zoom_width: config::CAMERA_ZOOM_WIDTH,
            follow_lerp_speed: config::CAMERA_FOLLOW_LERP_SPEED,
            furthest_player_row_z: 0.0,
            scroll_anchor_z: 0.0,
            auto_scroll_speed: config::CAMERA_SCROLL_SPEED,
        }
    }
}

pub(crate) fn adjust_camera(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut rig: ResMut<CameraRig>,
    player: Single<(&Player, &Transform), Without<Camera3d>>,
    camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
) {
    if keys.just_pressed(KeyCode::Digit1) {
        rig.pitch -= config::CAMERA_ANGLE_STEP;
    }

    if keys.just_pressed(KeyCode::Digit2) {
        rig.pitch += config::CAMERA_ANGLE_STEP;
    }

    if keys.just_pressed(KeyCode::Digit3) {
        rig.yaw -= config::CAMERA_ANGLE_STEP;
    }

    if keys.just_pressed(KeyCode::Digit4) {
        rig.yaw += config::CAMERA_ANGLE_STEP;
    }

    if keys.just_pressed(KeyCode::Digit5) {
        rig.zoom_width -= config::CAMERA_WIDTH_STEP;
    }

    if keys.just_pressed(KeyCode::Digit6) {
        rig.zoom_width += config::CAMERA_WIDTH_STEP;
    }

    rig.pitch = rig
        .pitch
        .clamp(config::CAMERA_MIN_PITCH, config::CAMERA_MAX_PITCH);
    rig.zoom_width = rig.zoom_width.max(config::CAMERA_MIN_WIDTH);

    if keys.just_pressed(KeyCode::Digit0) {
        info!(
            "pitch = {}, yaw = {}, distance = {}, zoom_width = {}",
            rig.pitch, rig.yaw, rig.distance, rig.zoom_width
        );
    }

    let (mut transform, mut projection) = camera.into_inner();
    let (player, player_transform) = *player;

    rig.furthest_player_row_z = rig.furthest_player_row_z.min(player.grid_position.y as f32);
    rig.scroll_anchor_z = rig.scroll_anchor_z.min(rig.furthest_player_row_z);
    rig.scroll_anchor_z -= rig.auto_scroll_speed * time.delta_secs();
    rig.auto_scroll_speed += config::CAMERA_SCROLL_ACCELERATION * time.delta_secs();

    let target = Vec3::new(
        player_transform
            .translation
            .x
            .clamp(config::WORLD_MIN_X as f32, config::WORLD_MAX_X as f32),
        0.0,
        rig.scroll_anchor_z - config::CAMERA_LOOK_AHEAD,
    );
    let desired = camera_transform(&rig, target);
    let follow_weight = (rig.follow_lerp_speed * time.delta_secs()).min(1.0);

    transform.translation = transform
        .translation
        .lerp(desired.translation, follow_weight);
    transform.rotation = desired.rotation;

    if let Projection::Orthographic(orthographic) = &mut *projection {
        orthographic.scaling_mode = ScalingMode::FixedHorizontal {
            viewport_width: rig.zoom_width,
        };
    }
}

fn camera_transform(rig: &CameraRig, target: Vec3) -> Transform {
    let pitch = rig.pitch.to_radians();
    let yaw = rig.yaw.to_radians();
    let offset = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z;
    let mut transform = Transform::from_translation(target + offset * rig.distance);

    transform.look_at(target, Vec3::Y);
    transform
}

fn setup_camera(mut commands: Commands, rig: Res<CameraRig>) {
    let projection = OrthographicProjection {
        scaling_mode: ScalingMode::FixedHorizontal {
            viewport_width: rig.zoom_width,
        },
        ..OrthographicProjection::default_3d()
    };

    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(projection),
        Msaa::Sample4,
        camera_transform(&rig, Vec3::new(0.0, 0.0, -config::CAMERA_LOOK_AHEAD)),
    ));
}

fn reset_camera(mut rig: ResMut<CameraRig>, camera: Single<&mut Transform, With<Camera3d>>) {
    rig.furthest_player_row_z = 0.0;
    rig.scroll_anchor_z = 0.0;
    rig.auto_scroll_speed = config::CAMERA_SCROLL_SPEED;

    let target = Vec3::new(0.0, 0.0, -config::CAMERA_LOOK_AHEAD);
    let mut transform = camera.into_inner();

    *transform = camera_transform(&rig, target);
}
