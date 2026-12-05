use bevy::{camera::ScalingMode, prelude::*};

use crate::{config, game::GameState, player::Player};

pub struct GameCameraPlugin;

impl Plugin for GameCameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>();
        app.add_systems(Startup, setup_camera);

        let update_camera = adjust_camera.after(Player::handle_movement);

        app.add_systems(Update, update_camera.run_if(in_state(GameState::Playing)));
        app.add_systems(OnExit(GameState::GameOver), reset_camera);
    }
}

#[derive(Resource)]
pub struct CameraRig {
    follow_lerp_speed: f32,
    furthest_player_row_z: f32,
    pub scroll_anchor_z: f32,
    auto_scroll_speed: f32,
}

impl Default for CameraRig {
    fn default() -> Self {
        Self {
            follow_lerp_speed: config::CAMERA_FOLLOW_LERP_SPEED,
            furthest_player_row_z: 0.0,
            scroll_anchor_z: 0.0,
            auto_scroll_speed: config::CAMERA_SCROLL_SPEED,
        }
    }
}

pub fn project_to_ndc(
    camera: &Camera,
    camera_transform: &GlobalTransform,
    world_position: Vec3,
) -> Option<Vec3> {
    // The scaling factor is available once Bevy initializes the camera's render target.
    camera.target_scaling_factor()?;

    let Some(ndc_position) = camera.world_to_ndc(camera_transform, world_position) else {
        return None;
    };

    // Check depth here and keep X/Y so callers can compare the screen edges.
    let is_within_depth = (0.0..=1.0).contains(&ndc_position.z);

    if !is_within_depth {
        return None;
    }

    Some(ndc_position)
}

pub fn adjust_camera(
    time: Res<Time>,
    mut rig: ResMut<CameraRig>,
    player: Single<(&Player, &Transform), Without<Camera3d>>,
    camera: Single<&mut Transform, With<Camera3d>>,
) {
    let mut transform = camera.into_inner();
    let (player, player_transform) = *player;

    rig.furthest_player_row_z = rig.furthest_player_row_z.min(player.position.z as f32);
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
    let desired = camera_transform(target);
    let follow_weight = (rig.follow_lerp_speed * time.delta_secs()).min(1.0);

    transform.translation = transform
        .translation
        .lerp(desired.translation, follow_weight);
    transform.rotation = desired.rotation;
}

fn camera_transform(target: Vec3) -> Transform {
    let pitch = config::CAMERA_PITCH.to_radians();
    let yaw = config::CAMERA_YAW.to_radians();
    let offset = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z;
    let mut transform = Transform::from_translation(target + offset * config::CAMERA_DISTANCE);

    transform.look_at(target, Vec3::Y);
    transform
}

fn setup_camera(mut commands: Commands) {
    let projection = OrthographicProjection {
        scaling_mode: ScalingMode::FixedHorizontal {
            viewport_width: config::CAMERA_ZOOM_WIDTH,
        },
        ..OrthographicProjection::default_3d()
    };

    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(projection),
        Msaa::Sample4,
        camera_transform(Vec3::new(0.0, 0.0, -config::CAMERA_LOOK_AHEAD)),
    ));
}

fn reset_camera(mut rig: ResMut<CameraRig>, camera: Single<&mut Transform, With<Camera3d>>) {
    rig.furthest_player_row_z = 0.0;
    rig.scroll_anchor_z = 0.0;
    rig.auto_scroll_speed = config::CAMERA_SCROLL_SPEED;

    let target = Vec3::new(0.0, 0.0, -config::CAMERA_LOOK_AHEAD);
    let mut transform = camera.into_inner();

    *transform = camera_transform(target);
}
