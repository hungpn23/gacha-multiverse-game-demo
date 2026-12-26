mod config;
mod resources;
mod systems;

use bevy::{
    dev_tools::fps_overlay::{FpsOverlayConfig, FpsOverlayPlugin, FpsOverlaySystems, FrameTimeGraphConfig},
    input::common_conditions::input_just_pressed,
    prelude::*,
};
use bevy_inspector_egui::{
    DefaultInspectorConfigPlugin,
    bevy_egui::{EguiPlugin, EguiPrimaryContextPass},
};

use crate::{
    debug::{
        resources::InspectorVisibility,
        systems::{print_player_position, show_world_inspector, toggle_debug_overlays, write_end_cmd},
    },
    game::{GameCommandWriter, GameState},
};

pub(crate) struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(InspectorVisibility { is_visible: false });
        app.add_plugins((EguiPlugin::default(), DefaultInspectorConfigPlugin));
        app.add_plugins(FpsOverlayPlugin {
            config: FpsOverlayConfig {
                enabled: false,
                frame_time_graph_config: FrameTimeGraphConfig {
                    enabled: false,
                    ..default()
                },
                ..default()
            },
        });
        app.add_systems(
            EguiPrimaryContextPass,
            show_world_inspector.run_if(|visibility: Res<InspectorVisibility>| visibility.is_visible),
        );
        app.add_systems(
            Update,
            toggle_debug_overlays
                .before(FpsOverlaySystems::Customize)
                .run_if(input_just_pressed(KeyCode::Tab)),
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
