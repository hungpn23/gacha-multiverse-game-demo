use bevy::prelude::*;

use crate::{
    config,
    game::GameState,
    scene::{BlockedCells, matte_material},
};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player);
        app.add_systems(Update, move_player.run_if(in_state(GameState::Playing)));
        app.add_systems(OnExit(GameState::GameOver), reset_player);
    }
}

#[derive(Component)]
pub(crate) struct Player {
    pub(crate) grid_position: IVec2,
    pub(crate) riding: Option<Entity>,
    hop: Option<Hop>,
    buffered_direction: Option<IVec2>,
}

struct Hop {
    from: Vec3,
    to: Vec3,
    destination: IVec2,
    time_since_hop_start_seconds: f32,
}

impl Player {
    pub(crate) fn is_hopping(&self) -> bool {
        self.hop.is_some()
    }

    fn start_hop(
        &mut self,
        direction: IVec2,
        position: Vec3,
        blocked: &BlockedCells,
        camera: &Camera,
        camera_transform: &GlobalTransform,
    ) {
        let destination = self.grid_position + direction;

        // Board 09: visible edge obstacles use the same blocked-cell check.
        if blocked.0.contains(&destination) {
            return;
        }

        if direction.y > 0 {
            let Some(viewport) = camera.logical_viewport_rect() else {
                return;
            };

            let world_position = Vec3::new(destination.x as f32, 0.0, destination.y as f32);

            let Ok(screen_position) = camera.world_to_viewport(camera_transform, world_position)
            else {
                return;
            };

            if screen_position.y >= viewport.max.y {
                return;
            }
        }

        self.hop = Some(Hop {
            from: position,
            to: Vec3::new(destination.x as f32, 0.0, destination.y as f32),
            destination,
            time_since_hop_start_seconds: 0.0,
        });
        self.riding = None;
    }
}

pub(crate) fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    blocked: Res<BlockedCells>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    player: Single<(&mut Player, &mut Transform)>,
) {
    let (camera, camera_transform) = *camera;
    let (mut player, mut transform) = player.into_inner();

    if player.hop.is_none()
        && let Some(direction) = player.buffered_direction.take()
    {
        player.start_hop(
            direction,
            transform.translation,
            &blocked,
            camera,
            camera_transform,
        );
    }

    if let Some(direction) = input_direction(&keys) {
        if player.hop.is_some() {
            if player.buffered_direction.is_none() {
                player.buffered_direction = Some(direction);
            }
        } else {
            player.start_hop(
                direction,
                transform.translation,
                &blocked,
                camera,
                camera_transform,
            );
        }
    }

    let Some(mut hop) = player.hop.take() else {
        return;
    };

    hop.time_since_hop_start_seconds += time.delta_secs();

    let progress = (hop.time_since_hop_start_seconds / config::PLAYER_HOP_DURATION).min(1.0);
    let smooth_progress = progress * progress * (3.0 - 2.0 * progress);

    transform.translation = hop.from.lerp(hop.to, smooth_progress);
    transform.translation.y += 4.0 * config::PLAYER_HOP_HEIGHT * progress * (1.0 - progress);

    let landing_progress = (progress - config::PLAYER_SQUASH_START_PROGRESS).max(0.0);
    let landing_progress = landing_progress / (1.0 - config::PLAYER_SQUASH_START_PROGRESS);
    let flatten_amount = landing_progress * config::PLAYER_LANDING_SQUASH;

    transform.scale = Vec3::new(
        1.0 + flatten_amount,
        1.0 - flatten_amount,
        1.0 + flatten_amount,
    );

    if progress >= 1.0 {
        player.grid_position = hop.destination;
        transform.translation = hop.to;
        transform.scale = Vec3::ONE;
    } else {
        player.hop = Some(hop);
    }
}

fn reset_player(player: Single<(&mut Player, &mut Transform)>) {
    let (mut player, mut transform) = player.into_inner();

    player.grid_position = IVec2::ZERO;
    player.riding = None;
    player.hop = None;
    player.buffered_direction = None;
    transform.translation = Vec3::ZERO;
    transform.scale = Vec3::ONE;
}

fn input_direction(keys: &ButtonInput<KeyCode>) -> Option<IVec2> {
    if keys.just_pressed(KeyCode::KeyW) || keys.just_pressed(KeyCode::ArrowUp) {
        return Some(IVec2::new(0, -1));
    }

    if keys.just_pressed(KeyCode::KeyS) || keys.just_pressed(KeyCode::ArrowDown) {
        return Some(IVec2::new(0, 1));
    }

    if keys.just_pressed(KeyCode::KeyA) || keys.just_pressed(KeyCode::ArrowLeft) {
        return Some(IVec2::new(-1, 0));
    }

    if keys.just_pressed(KeyCode::KeyD) || keys.just_pressed(KeyCode::ArrowRight) {
        return Some(IVec2::new(1, 0));
    }

    None
}

fn spawn_part(
    commands: &mut Commands,
    parent: Entity,
    mesh: &Handle<Mesh>,
    material: &Handle<StandardMaterial>,
    position: Vec3,
    size: Vec3,
) {
    let mut transform = Transform::from_translation(position);

    transform.scale = size;
    commands.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(material.clone()),
        transform,
        ChildOf(parent),
    ));
}

fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let body = matte_material(&mut materials, Color::srgb(0.95, 0.95, 0.91));
    let beak = matte_material(&mut materials, Color::srgb(0.95, 0.48, 0.08));
    let eye = matte_material(&mut materials, Color::srgb(0.03, 0.03, 0.03));

    let player = Player {
        grid_position: IVec2::ZERO,
        riding: None,
        hop: None,
        buffered_direction: None,
    };
    // The second grid coordinate maps to Z; forward is negative Z.
    let position = Vec3::new(
        player.grid_position.x as f32,
        0.0,
        player.grid_position.y as f32,
    );
    let entity = commands.spawn((
        player,
        Transform::from_translation(position),
        Visibility::default(),
    ));
    let player_entity = entity.id();

    spawn_part(
        &mut commands,
        player_entity,
        &cube,
        &body,
        Vec3::new(0.0, 0.35, 0.0),
        Vec3::new(0.7, 0.7, 0.7),
    );
    spawn_part(
        &mut commands,
        player_entity,
        &cube,
        &body,
        Vec3::new(0.0, 0.9, -0.1),
        Vec3::new(0.52, 0.48, 0.52),
    );
    spawn_part(
        &mut commands,
        player_entity,
        &cube,
        &beak,
        Vec3::new(0.0, 0.9, -0.42),
        Vec3::new(0.24, 0.16, 0.22),
    );

    for x in [-0.27, 0.27] {
        spawn_part(
            &mut commands,
            player_entity,
            &cube,
            &eye,
            Vec3::new(x, 1.0, -0.18),
            Vec3::new(0.04, 0.1, 0.1),
        );
    }
}
