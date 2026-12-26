use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button, observe},
};

use super::config::{
    BUTTON_COLOR, BUTTON_FONT_SIZE_PX, BUTTON_HEIGHT_PX, BUTTON_TEXT_COLOR, BUTTON_WIDTH_PX,
    GAME_OVER_SCORE_FONT_SIZE_PX, HINT_FONT_SIZE_PX, OVERLAY_COLOR, ROW_GAP_PX, TITLE_FONT_SIZE_PX,
};
use crate::game::{GameCommand, GameState, score::Score};

pub(in crate::game) fn show_menu(mut commands: Commands) {
    spawn_screen(&mut commands, GameState::Menu, "CROSSY RUN", "START GAME");
}

pub(in crate::game) fn show_game_over(mut commands: Commands, score: Res<Score>) {
    let screen = spawn_screen(&mut commands, GameState::GameOver, "GAME OVER", "PLAY AGAIN");
    let score_label = commands
        .spawn((
            Text::new(format!("Score: {}", score.0)),
            TextFont {
                font_size: FontSize::Px(GAME_OVER_SCORE_FONT_SIZE_PX),
                ..default()
            },
        ))
        .id();

    commands.entity(screen).insert_children(1, &[score_label]);
}

fn spawn_screen(commands: &mut Commands, state: GameState, title: &str, button_label: &str) -> Entity {
    let screen = commands.spawn((
        DespawnOnExit(state),
        Node {
            width: percent(100),
            height: percent(100),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(ROW_GAP_PX),
            ..default()
        },
        BackgroundColor(OVERLAY_COLOR),
        children![
            (
                Text::new(title),
                TextFont {
                    font_size: FontSize::Px(TITLE_FONT_SIZE_PX),
                    ..default()
                },
            ),
            (
                Button,
                Node {
                    width: px(BUTTON_WIDTH_PX),
                    height: px(BUTTON_HEIGHT_PX),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(BUTTON_COLOR),
                children![(
                    Text::new(button_label),
                    TextColor(BUTTON_TEXT_COLOR),
                    TextFont {
                        font_size: FontSize::Px(BUTTON_FONT_SIZE_PX),
                        ..default()
                    },
                )],
                observe(move |_: On<Activate>, mut msg_writer: MessageWriter<GameCommand>| {
                    let command = match state {
                        GameState::Menu => GameCommand::Start,
                        GameState::GameOver => GameCommand::Retry,
                        GameState::Playing => return,
                    };

                    msg_writer.write(command);
                }),
            ),
            (
                Text::new("Press Enter"),
                TextFont {
                    font_size: FontSize::Px(HINT_FONT_SIZE_PX),
                    ..default()
                },
            ),
        ],
    ));

    screen.id()
}
