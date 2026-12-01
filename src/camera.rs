use bevy::{camera::ScalingMode, prelude::*};

use crate::config;

pub struct GameCameraPlugin;

impl Plugin for GameCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>();
        app.add_systems(Startup, setup_camera);
        app.add_systems(Update, adjust_camera);
    }
}

#[derive(Resource)]
struct CameraRig {
    pitch: f32,
    yaw: f32,
    distance: f32,
    zoom_width: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            pitch: config::CAMERA_PITCH,
            yaw: config::CAMERA_YAW,
            distance: config::CAMERA_DISTANCE,
            zoom_width: config::CAMERA_WIDTH,
        }
    }
}

fn camera_transform(rig: &CameraRig) -> Transform {
    let target = Vec3::new(0.0, 0.0, -config::CAMERA_LOOK_AHEAD);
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
        camera_transform(&rig),
    ));
}

fn adjust_camera(
    keys: Res<ButtonInput<KeyCode>>,
    mut rig: ResMut<CameraRig>,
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
    *transform = camera_transform(&rig);
    if let Projection::Orthographic(orthographic) = &mut *projection {
        orthographic.scaling_mode = ScalingMode::FixedHorizontal {
            viewport_width: rig.zoom_width,
        };
    }
}
