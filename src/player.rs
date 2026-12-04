use bevy::prelude::*;

use crate::{
    config,
    game::GameState,
    scene::{BlockedCells, apply_matte_material},
};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Player::spawn);
        app.add_systems(
            Update,
            Player::exec_move.run_if(in_state(GameState::Playing)),
        );
        app.add_systems(OnExit(GameState::GameOver), Player::reset);
    }
}

#[derive(Component, Default)]
pub struct Player {
    pub grid_position: IVec2,
    pub riding_log_entity: Option<Entity>,
    hop: Option<Hop>,
    pending_hop_direction: Option<IVec2>,
}

#[derive(Bundle)]
struct PlayerBundle {
    player: Player,
    transform: Transform,
    visibility: Visibility,
}

struct Hop {
    from: Vec3,
    to: Vec3,
    destination: IVec2,
    time_since_hop_start_seconds: f32,
}

impl Player {
    pub fn is_hopping(&self) -> bool {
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
        self.riding_log_entity = None;
    }

    pub fn exec_move(
        keys: Res<ButtonInput<KeyCode>>,
        time: Res<Time>,
        blocked: Res<BlockedCells>,
        camera_entity: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
        player_entity: Single<(&mut Player, &mut Transform)>,
    ) {
        let (camera, camera_transform) = *camera_entity;
        let (mut player, mut transform) = player_entity.into_inner();

        if !player.is_hopping()
            && let Some(pending_hop_direction) = player.pending_hop_direction.take()
        {
            player.start_hop(
                pending_hop_direction,
                transform.translation,
                &blocked,
                camera,
                camera_transform,
            );
        }

        match Self::get_hop_direction_from_input(&keys) {
            Some(hop_direction) => {
                if !player.is_hopping() {
                    player.start_hop(
                        hop_direction,
                        transform.translation,
                        &blocked,
                        camera,
                        camera_transform,
                    );
                } else if player.pending_hop_direction.is_none() {
                    player.pending_hop_direction = Some(hop_direction);
                }
            }
            None => {}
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

    fn reset(player_entity: Single<(&mut Player, &mut Transform)>) {
        let (mut player, mut transform) = player_entity.into_inner();

        *player = Player::default();
        *transform = Transform::default();
    }

    fn get_hop_direction_from_input(keys: &ButtonInput<KeyCode>) -> Option<IVec2> {
        if keys.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
            return Some(IVec2::NEG_Y);
        }

        if keys.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
            return Some(IVec2::Y);
        }

        if keys.any_just_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
            return Some(IVec2::NEG_X);
        }

        if keys.any_just_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
            return Some(IVec2::X);
        }

        None
    }

    fn spawn_body(
        commands: &mut Commands,
        player_entity: Entity,
        mesh: &Handle<Mesh>,
        material: &Handle<StandardMaterial>,
        position: Vec3,
        scale: Vec3,
    ) {
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform {
                translation: position,
                scale,
                ..Default::default()
            },
            ChildOf(player_entity),
        ));
    }

    fn spawn(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        let player = Player::default();

        let player_position = Vec3::new(
            player.grid_position.x.val_num_f32(),
            0.0,
            player.grid_position.y.val_num_f32(),
        );

        let player_entity = commands
            .spawn(PlayerBundle {
                player,
                transform: Transform::from_translation(player_position),
                visibility: Visibility::default(),
            })
            .id();

        let cube_mesh = meshes.add(Cuboid::from_size(Vec3::ONE));
        let body_material = apply_matte_material(&mut materials, Color::srgb(0.95, 0.95, 0.91));
        Self::spawn_body(
            &mut commands,
            player_entity,
            &cube_mesh,
            &body_material,
            Vec3::new(0.0, 0.35, 0.0),
            Vec3::new(0.7, 0.7, 0.7),
        );
        Self::spawn_body(
            &mut commands,
            player_entity,
            &cube_mesh,
            &body_material,
            Vec3::new(0.0, 0.9, -0.1),
            Vec3::new(0.52, 0.48, 0.52),
        );

        let beak_material = apply_matte_material(&mut materials, Color::srgb(0.95, 0.48, 0.08));
        Self::spawn_body(
            &mut commands,
            player_entity,
            &cube_mesh,
            &beak_material,
            Vec3::new(0.0, 0.9, -0.42),
            Vec3::new(0.24, 0.16, 0.22),
        );

        let eye_material = apply_matte_material(&mut materials, Color::srgb(0.03, 0.03, 0.03));
        for x in [-0.27, 0.27] {
            Self::spawn_body(
                &mut commands,
                player_entity,
                &cube_mesh,
                &eye_material,
                Vec3::new(x, 1.0, -0.18),
                Vec3::new(0.04, 0.1, 0.1),
            );
        }
    }
}
