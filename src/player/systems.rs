use bevy::prelude::*;

use crate::{
    common::traits::EntityName,
    player::{PLAYER_SIZE, Player},
};

pub(super) fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Name::new(Player::entity_name()),
        Player::default(),
        Player::default_transform(),
        Mesh3d(meshes.add(Cuboid::from_size(PLAYER_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::default())),
    ));
}

pub(super) fn reset_player(player_components: Single<(&mut Player, &mut Transform)>) {
    let (mut player, mut transform) = player_components.into_inner();

    *player = Player::default();
    *transform = Player::default_transform();
}

pub(super) fn ctrl_player_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    player_components: Single<(&mut Player, &mut Transform)>,
) {
    let (mut player, mut transform) = player_components.into_inner();

    player.just_landed = false;

    let mut movement_dir = get_movement_dir(&keyboard_input);

    if player.movement.is_none() {
        if let Some(pending_movement_dir) = player.pending_movement_dir.take() {
            player.start_movement(&transform, pending_movement_dir);
        } else if let Some(movement_dir) = movement_dir.take() {
            player.start_movement(&transform, movement_dir);
        }
    }

    if player.pending_movement_dir.is_none() {
        player.pending_movement_dir = movement_dir;
    }

    if let Some(movement) = &mut player.movement {
        movement.update(&time, &mut transform).then(|| player.finish_movement());
    }
}

fn get_movement_dir(keyboard_input: &ButtonInput<KeyCode>) -> Option<Vec3> {
    if keyboard_input.any_just_pressed([KeyCode::KeyW, KeyCode::ArrowUp]) {
        return Some(Vec3::NEG_Z);
    }

    if keyboard_input.any_just_pressed([KeyCode::KeyS, KeyCode::ArrowDown]) {
        return Some(Vec3::Z);
    }

    if keyboard_input.any_just_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]) {
        return Some(Vec3::NEG_X);
    }

    if keyboard_input.any_just_pressed([KeyCode::KeyD, KeyCode::ArrowRight]) {
        return Some(Vec3::X);
    }

    None
}
