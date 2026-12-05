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
            Player::handle_movement.run_if(in_state(GameState::Playing)),
        );
        app.add_systems(OnExit(GameState::GameOver), Player::reset);
    }
}

#[derive(Component, Default)]
pub struct Player {
    pub position: IVec3,
    pub riding_log_entity: Option<Entity>,
    active_hop: Option<ActiveHop>,
    pending_hop_direction: Option<IVec3>,
}

#[derive(Bundle)]
struct PlayerBundle {
    player: Player,
    transform: Transform,
    visibility: Visibility,
}

struct ActiveHop {
    from_translation: Vec3,
    to_translation: Vec3,
    target_position: IVec3,
    elapsed_time_seconds: f32,
}

impl Player {
    pub fn is_hopping(&self) -> bool {
        self.active_hop.is_some()
    }

    fn activate_hop(
        &mut self,
        hop_direction: IVec3,
        player_translation: Vec3,
        blocked_cells: &BlockedCells,
    ) {
        let target_position = self.position + hop_direction;

        if blocked_cells.0.contains(&target_position) {
            return;
        }

        let to_translation = target_position.as_vec3();

        self.active_hop = Some(ActiveHop {
            from_translation: player_translation,
            to_translation,
            target_position,
            elapsed_time_seconds: 0.0,
        });
        self.riding_log_entity = None;
    }

    pub fn handle_movement(
        keys: Res<ButtonInput<KeyCode>>,
        time: Res<Time>,
        blocked: Res<BlockedCells>,
        player_entity: Single<(&mut Player, &mut Transform)>,
    ) {
        let (mut player, mut transform) = player_entity.into_inner();

        if !player.is_hopping()
            && let Some(pending_hop_direction) = player.pending_hop_direction.take()
        {
            player.activate_hop(pending_hop_direction, transform.translation, &blocked);
        }

        match Self::get_hop_direction_from_input(&keys) {
            Some(hop_direction) => {
                if !player.is_hopping() {
                    player.activate_hop(hop_direction, transform.translation, &blocked);
                } else if player.pending_hop_direction.is_none() {
                    player.pending_hop_direction = Some(hop_direction);
                }
            }
            None => {}
        }

        if let Some(mut active_hop) = player.active_hop.take() {
            active_hop.elapsed_time_seconds += time.delta_secs();

            let active_hop_progress: f32 =
                (active_hop.elapsed_time_seconds / config::PLAYER_HOP_DURATION_SECONDS).min(1.0);

            let smooth_hop_progress =
                active_hop_progress.powi(2) * (3.0 - 2.0 * active_hop_progress);

            transform.translation = active_hop
                .from_translation
                .lerp(active_hop.to_translation, smooth_hop_progress);

            transform.translation.y +=
                4.0 * config::PLAYER_HOP_HEIGHT * active_hop_progress * (1.0 - active_hop_progress);

            transform.scale = Self::get_landing_squash_scale(active_hop_progress);

            if active_hop_progress >= 1.0 {
                player.position = active_hop.target_position;
                transform.translation = active_hop.to_translation;
                transform.scale = Vec3::ONE;
            } else {
                player.active_hop = Some(active_hop);
            }
        }
    }

    fn get_landing_squash_scale(active_hop_progress: f32) -> Vec3 {
        let landing_progress =
            (active_hop_progress - config::PLAYER_SQUASH_START_PROGRESS).max(0.0);
        let landing_progress = landing_progress / (1.0 - config::PLAYER_SQUASH_START_PROGRESS);
        let flatten_amount = landing_progress * config::PLAYER_LANDING_SQUASH;

        Vec3::new(
            1.0 + flatten_amount,
            1.0 - flatten_amount,
            1.0 + flatten_amount,
        )
    }

    fn get_hop_direction_from_input(keys: &ButtonInput<KeyCode>) -> Option<IVec3> {
        if keys.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
            return Some(IVec3::NEG_Z);
        }

        if keys.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
            return Some(IVec3::Z);
        }

        if keys.any_just_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
            return Some(IVec3::NEG_X);
        }

        if keys.any_just_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
            return Some(IVec3::X);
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
        let player_translation = player.position.as_vec3();

        let player_entity = commands
            .spawn(PlayerBundle {
                player,
                transform: Transform::from_translation(player_translation),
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

    fn reset(player_entity: Single<(&mut Player, &mut Transform)>) {
        let (mut player, mut transform) = player_entity.into_inner();

        *player = Player::default();
        *transform = Transform::default();
    }
}
