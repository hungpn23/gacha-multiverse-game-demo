mod config;
mod resources;
mod systems;
mod utils;

use bevy::prelude::*;

use crate::game::GameState;
use crate::player::PlayerMovementSet;

use resources::CameraRig;
use systems::{ctrl_camera_rig, move_camera, spawn_main_camera};

pub(crate) struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>();
        app.add_systems(Startup, spawn_main_camera);
        app.add_systems(
            Update,
            ctrl_camera_rig
                .pipe(move_camera)
                .run_if(in_state(GameState::Playing))
                .after(PlayerMovementSet),
        );
    }
}
