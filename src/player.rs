use bevy::prelude::*;

use crate::scene::matte_material;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player);
    }
}

#[derive(Component)]
struct Player {
    grid_position: IVec2,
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
