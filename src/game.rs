use bevy::{camera::CameraUpdateSystems, prelude::*, transform::TransformSystems};

use crate::player::Player;

pub struct GamePlugin;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq, States)]
pub(crate) enum GameState {
    #[default]
    Playing,
    GameOver,
}

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<GameState>();
        app.add_systems(OnEnter(GameState::GameOver), show_game_over);
        app.add_systems(Update, restart.run_if(in_state(GameState::GameOver)));
        let check = check_left_behind.after(TransformSystems::Propagate);
        let check = check.after(CameraUpdateSystems);
        app.add_systems(PostUpdate, check.run_if(in_state(GameState::Playing)));
    }
}

fn check_left_behind(
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    player: Single<&GlobalTransform, With<Player>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    let (camera, camera_transform) = *camera;
    let Some(viewport) = camera.logical_viewport_rect() else {
        return;
    };
    let Ok(position) = camera.world_to_viewport(camera_transform, player.translation()) else {
        return;
    };
    if position.y > viewport.max.y {
        next_state.set(GameState::GameOver);
    }
}

fn show_game_over(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(GameState::GameOver),
        Node {
            width: percent(100),
            height: percent(100),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        children![(
            Text::new("GAME OVER\nPress R to restart"),
            TextFont {
                font_size: FontSize::Px(40.0),
                ..default()
            },
            TextLayout::justify(Justify::Center),
        )],
    ));
}

fn restart(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::KeyR) {
        next_state.set(GameState::Playing);
    }
}
