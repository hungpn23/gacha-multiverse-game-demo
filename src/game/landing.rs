use bevy::prelude::*;

use crate::{player::Player, world::RowKind};

pub(super) fn find_player_row<'a>(
    rows: &'a Query<(Entity, &RowKind, &Transform), Without<Player>>,
    player_z: f32,
) -> Option<(Entity, &'a RowKind, &'a Transform)> {
    let rounded_player_z = player_z.round();

    rows.iter()
        .find(|(_, _, transf)| transf.translation.z == rounded_player_z)
}

pub(super) fn handle_ground_landing(player: &mut Player, player_transf: &mut Transform) {
    if player.just_landed {
        player_transf.translation.x = player_transf.translation.x.round();
    }

    player.riding_log = None;
}
