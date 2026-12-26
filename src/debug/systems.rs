use bevy::{dev_tools::fps_overlay::FpsOverlayConfig, prelude::*};
use bevy_inspector_egui::{
    bevy_egui::{EguiContext, PrimaryEguiContext, egui},
    bevy_inspector,
};

use crate::{
    debug::config::INSPECTOR_DEFAULT_SIZE_POINTS,
    game::{EndReason, GameCommand},
    player::Player,
};

use super::resources::InspectorVisibility;

pub(super) fn show_world_inspector(world: &mut World) {
    let egui_context = world
        .query_filtered::<&EguiContext, With<PrimaryEguiContext>>()
        .single(world)
        .cloned();

    let Ok(mut egui_context) = egui_context else {
        return;
    };

    let window = egui::Window::new("World Inspector").default_size(INSPECTOR_DEFAULT_SIZE_POINTS);

    window.show(egui_context.get_mut(), |ui| {
        egui::ScrollArea::both().show(ui, |ui| {
            bevy_inspector::ui_for_world(world, ui);
            ui.allocate_space(ui.available_size());
        });
    });
}

pub(super) fn print_player_position(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    player_components: Single<(&Player, &Transform)>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyP) {
        let (player, transform) = player_components.into_inner();

        info!(
            "Vị trí trong không gian: ({}, {}, {}) | Hướng nhảy chờ: {:?}",
            transform.translation.x, transform.translation.y, transform.translation.z, player.pending_jump_dir
        );
    }
}

pub(super) fn write_end_cmd(keyboard_input: Res<ButtonInput<KeyCode>>, mut msg_writer: MessageWriter<GameCommand>) {
    keyboard_input
        .just_pressed(KeyCode::KeyK)
        .then(|| msg_writer.write(GameCommand::End(EndReason::Debug)));
}

pub(super) fn toggle_debug_overlays(mut inspector: ResMut<InspectorVisibility>, mut fps: ResMut<FpsOverlayConfig>) {
    inspector.is_visible = !inspector.is_visible;
    fps.enabled = inspector.is_visible;
    fps.frame_time_graph_config.enabled = inspector.is_visible;
}
