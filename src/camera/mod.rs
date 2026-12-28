mod config;
mod resources;
mod systems;
mod utils;

pub(crate) use resources::CameraRig;

use bevy::{camera::CameraUpdateSystems, prelude::*};

use crate::{
    camera::systems::{check_player_below_viewport, follow_player, reset_camera, spawn_camera},
    game::{GameCommandWriter, GameState, LogCollision},
};

pub(crate) struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>();
        app.add_systems(Startup, spawn_camera);
        app.add_systems(OnExit(GameState::GameOver), reset_camera);

        app.add_systems(
            Update,
            follow_player.after(LogCollision).run_if(in_state(GameState::Playing)),
        );

        app.add_systems(
            PostUpdate,
            check_player_below_viewport
                .after(TransformSystems::Propagate)
                .after(CameraUpdateSystems)
                .in_set(GameCommandWriter)
                .run_if(in_state(GameState::Playing)),
        );
    }
}
