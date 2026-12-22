mod config;
mod resources;
mod systems;
mod utils;

use bevy::prelude::*;

use crate::{
    camera::{
        resources::CameraRig,
        systems::{ctrl_camera_rig, move_camera, reset_camera, spawn_camera},
    },
    game::GameState,
    player::PlayerMovement,
};

pub(crate) struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraRig>();
        app.add_systems(Startup, spawn_camera);
        app.add_systems(OnExit(GameState::GameOver), reset_camera);
        app.add_systems(
            Update,
            ctrl_camera_rig
                .pipe(move_camera)
                .run_if(in_state(GameState::Playing))
                .after(PlayerMovement),
        );
    }
}
