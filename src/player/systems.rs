use bevy::{gltf::GltfAssetLabel, prelude::*};

use crate::{
    audio::Sfx,
    common::traits::EntityName,
    player::{
        Player,
        components::{ChickenModel, Jump},
        config::{
            CHICKEN_MODEL_PATH, GROUNDED_CENTER_Y, LANDING_RECOVERY_SECS, LANDING_SCALE_XZ_INCREASE,
            LANDING_SCALE_Y_REDUCTION,
        },
    },
    world::BlockedCells,
};

pub(super) fn spawn_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    let chicken_scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset(CHICKEN_MODEL_PATH));

    commands
        .spawn((
            Name::new(Player::entity_name()),
            Player::default(),
            Player::default_transf(),
            Visibility::default(),
        ))
        .with_child((ChickenModel::default(), WorldAssetRoot(chicken_scene)));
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

pub(super) fn animate_landing(
    time: Res<Time>,
    player_components: Single<(&Player, &Transform)>,
    model_components: Single<(&mut ChickenModel, &mut Transform), Without<Player>>,
) {
    let (player, player_transf) = player_components.into_inner();
    let (mut model, mut model_transf) = model_components.into_inner();

    if player.just_landed {
        let on_ground = player.riding_log.is_none() && player_transf.translation.y == GROUNDED_CENTER_Y;

        model.landing_remaining_secs = if on_ground { LANDING_RECOVERY_SECS } else { 0.0 };
    } else if model.landing_remaining_secs > 0.0 {
        model.landing_remaining_secs = (model.landing_remaining_secs - time.delta_secs()).max(0.0);
    }

    let remaining = model.landing_remaining_secs / LANDING_RECOVERY_SECS;
    let squash = remaining * remaining;
    let height_scale = 1.0 - LANDING_SCALE_Y_REDUCTION * squash;
    let width_scale = 1.0 + LANDING_SCALE_XZ_INCREASE * squash;
    let scale = Vec3::new(width_scale, height_scale, width_scale);
    if model_transf.scale != scale {
        model_transf.scale = scale;
        model_transf.translation.y = (height_scale - 1.0) * GROUNDED_CENTER_Y;
    }
}

pub(super) fn reset_landing_pose(model_components: Single<(&mut ChickenModel, &mut Transform)>) {
    let (mut model, mut transf) = model_components.into_inner();

    model.landing_remaining_secs = 0.0;
    *transf = Transform::IDENTITY;
}
