mod high_score;
mod score;
mod screens;

use crate::{camera, player::Player};
use bevy::{camera::CameraUpdateSystems, prelude::*, transform::TransformSystems};

pub struct GamePlugin;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub enum GameState {
    #[default]
    Menu,
    Playing,
    GameOver,
}

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.init_resource::<score::Score>();
        app.add_systems(Startup, score::spawn_score_hud);
        app.add_systems(OnEnter(GameState::Menu), screens::show_menu);
        app.add_systems(
            Update,
            screens::start_with_keyboard.run_if(in_state(GameState::Menu)),
        );
        app.add_systems(OnEnter(GameState::Playing), score::show_score_hud);
        app.add_systems(OnExit(GameState::Playing), score::hide_score_hud);

        let update_score = score::update_score.after(Player::handle_movement);

        app.add_systems(Update, update_score.run_if(in_state(GameState::Playing)));
        app.add_systems(OnEnter(GameState::GameOver), screens::show_game_over);
        app.add_systems(OnExit(GameState::GameOver), score::reset_score);
        app.add_systems(
            Update,
            screens::restart.run_if(in_state(GameState::GameOver)),
        );

        let check = check_left_behind.after(TransformSystems::Propagate);
        let check = check.after(CameraUpdateSystems);

        app.add_systems(PostUpdate, check.run_if(in_state(GameState::Playing)));
    }
}

fn check_left_behind(
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    player: Single<(&Player, &GlobalTransform, &mut Transform)>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let (camera, camera_transform) = *camera;
    let (player, player_global, mut player_transform) = player.into_inner();

    let Some(ndc_position) =
        camera::project_to_ndc(camera, camera_transform, player_global.translation())
    else {
        return;
    };

    if ndc_position.y < -1.0 {
        next_state.set(GameState::GameOver);
    }

    // Board 16: drifting past either side of the screen ends the run.
    if player.riding_log_entity.is_some() && !(-1.0..=1.0).contains(&ndc_position.x) {
        player_transform.translation.y = -0.25;
        player_transform.scale = Vec3::new(1.1, 0.4, 1.1);
        next_state.set(GameState::GameOver);
    }
}
