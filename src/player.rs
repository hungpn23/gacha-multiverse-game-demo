use bevy::prelude::*;

use crate::{config, scene::matte_material};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player);
        app.add_systems(Update, move_player);
    }
}

#[derive(Component)]
struct Player {
    grid_position: IVec2,
    hop: Option<Hop>,
    buffered_direction: Option<IVec2>,
}

struct Hop {
    from: IVec2,
    to: IVec2,
    elapsed: f32,
}

impl Player {
    fn start_hop(&mut self, direction: IVec2) {
        self.hop = Some(Hop {
            from: self.grid_position,
            to: self.grid_position + direction,
            elapsed: 0.0,
        });
    }
}

#[rustfmt::skip]
fn input_direction(keys: &ButtonInput<KeyCode>) -> Option<IVec2> {
    if keys.just_pressed(KeyCode::KeyW) || keys.just_pressed(KeyCode::ArrowUp) { return Some(IVec2::new(0, -1)); }
    if keys.just_pressed(KeyCode::KeyS) || keys.just_pressed(KeyCode::ArrowDown) { return Some(IVec2::new(0, 1)); }
    if keys.just_pressed(KeyCode::KeyA) || keys.just_pressed(KeyCode::ArrowLeft) { return Some(IVec2::new(-1, 0)); }
    if keys.just_pressed(KeyCode::KeyD) || keys.just_pressed(KeyCode::ArrowRight) { return Some(IVec2::new(1, 0)); }
    None
}

#[rustfmt::skip]
fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    player: Single<(&mut Player, &mut Transform)>,
) {
    let (mut player, mut transform) = player.into_inner();

    if let Some(direction) = input_direction(&keys) {
        if player.hop.is_some() {
            if player.buffered_direction.is_none() { player.buffered_direction = Some(direction); }
        } else {
            player.start_hop(direction);
        }
    }

    let Some(mut hop) = player.hop.take() else { return };
    hop.elapsed += time.delta_secs();
    let progress = (hop.elapsed / config::PLAYER_HOP_DURATION).min(1.0);
    let eased = progress * progress * (3.0 - 2.0 * progress);
    let from = Vec3::new(hop.from.x as f32, 0.0, hop.from.y as f32);
    let to = Vec3::new(hop.to.x as f32, 0.0, hop.to.y as f32);
    transform.translation = from.lerp(to, eased);
    transform.translation.y = 4.0 * config::PLAYER_HOP_HEIGHT * progress * (1.0 - progress);

    let landing = (progress - config::PLAYER_LANDING_START).max(0.0);
    let landing = landing / (1.0 - config::PLAYER_LANDING_START);
    let squash = landing * config::PLAYER_LANDING_SQUASH;
    transform.scale = Vec3::new(1.0 + squash, 1.0 - squash, 1.0 + squash);

    if progress >= 1.0 {
        player.grid_position = hop.to;
        transform.translation = to;
        transform.scale = Vec3::ONE;
        if let Some(direction) = player.buffered_direction.take() { player.start_hop(direction); }
    } else {
        player.hop = Some(hop);
    }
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
