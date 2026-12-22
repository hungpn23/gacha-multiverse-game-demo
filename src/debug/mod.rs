mod systems;

use bevy::prelude::*;

use crate::{
    debug::systems::{print_player_position, write_end_cmd},
    game::{GameCommandWriter, GameState},
};

pub(crate) struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, print_player_position);
        app.add_systems(
            Update,
            write_end_cmd
                .in_set(GameCommandWriter)
                .run_if(in_state(GameState::Playing)),
        );
    }
}
