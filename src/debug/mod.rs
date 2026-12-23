mod systems;

use bevy::{input::common_conditions::input_just_pressed, prelude::*};
use bevy_inspector_egui::{bevy_egui::EguiPlugin, quick::WorldInspectorPlugin};

use crate::{
    debug::systems::{print_player_position, write_end_cmd},
    game::{GameCommandWriter, GameState},
};

pub(crate) struct DebugPlugin;

#[derive(Resource, Default)]
struct InspectorVisibility {
    is_visible: bool,
}

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        let inspector = WorldInspectorPlugin::new();

        app.init_resource::<InspectorVisibility>();
        app.add_plugins((
            EguiPlugin::default(),
            inspector.run_if(|visibility: Res<InspectorVisibility>| visibility.is_visible),
        ));
        app.add_systems(
            Update,
            toggle_inspector_visibility.run_if(input_just_pressed(KeyCode::Tab)),
        );
        app.add_systems(Update, print_player_position);
        app.add_systems(
            Update,
            write_end_cmd
                .in_set(GameCommandWriter)
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn toggle_inspector_visibility(mut visibility: ResMut<InspectorVisibility>) {
    visibility.is_visible = !visibility.is_visible;
}
