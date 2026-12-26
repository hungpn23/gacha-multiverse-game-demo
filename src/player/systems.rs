use bevy::prelude::*;

use crate::{
    audio::Sfx,
    common::traits::EntityName,
    player::{PLAYER_SIZE, Player, components::Jump},
    world::BlockedCells,
};

pub(super) fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Name::new(Player::entity_name()),
        Player::default(),
        Player::default_transf(),
        Mesh3d(meshes.add(Cuboid::from_size(PLAYER_SIZE))),
        MeshMaterial3d(materials.add(StandardMaterial::default())),
    ));
}

pub(super) fn reset_player(player_components: Single<(&mut Player, &mut Transform)>) {
    let (mut player, mut transform) = player_components.into_inner();

    *player = Player::default();
    *transform = Player::default_transf();
}

pub(super) fn handle_jump(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    blocked_cells: Res<BlockedCells>,
    mut sfx_writer: MessageWriter<Sfx>,
    player_components: Single<(&mut Player, &mut Transform)>,
) {
    let (mut player, mut transform) = player_components.into_inner();

    player.before_handle_jump();

    let mut jump_dir = Jump::get_jump_dir(&keyboard_input);

    if player.jump.is_none() {
        if let Some(pending_jump_dir) = player.pending_jump_dir.take() {
            player.start_jump(&transform, &blocked_cells, &mut sfx_writer, pending_jump_dir);
        } else if let Some(jump_dir) = jump_dir.take() {
            player.start_jump(&transform, &blocked_cells, &mut sfx_writer, jump_dir);
        }
    }

    if player.pending_jump_dir.is_none() {
        player.pending_jump_dir = jump_dir;
    }

    if let Some(jump) = &mut player.jump {
        jump.update(&time, &mut transform)
            .then(|| player.on_jump_finished(&mut transform));
    }
}
