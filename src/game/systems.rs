use bevy::prelude::*;

use super::{GameCommand, GameState};

pub(super) fn write_start_cmd(keyboard_input: Res<ButtonInput<KeyCode>>, mut msg_writer: MessageWriter<GameCommand>) {
    if keyboard_input.just_pressed(KeyCode::Enter) {
        msg_writer.write(GameCommand::Start);
    }
}

pub(super) fn write_retry_cmd(keyboard_input: Res<ButtonInput<KeyCode>>, mut msg_writer: MessageWriter<GameCommand>) {
    if keyboard_input.any_just_pressed([KeyCode::KeyR, KeyCode::Enter]) {
        msg_writer.write(GameCommand::Retry);
    }
}

pub(super) fn handle_game_cmd(
    mut msg_reader: MessageReader<GameCommand>,
    game_state: Res<State<GameState>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    let mut target_game_state = None;

    for cmd in msg_reader.read() {
        if target_game_state.is_some() {
            continue;
        }

        target_game_state = match (game_state.get(), cmd) {
            (GameState::Menu, GameCommand::Start) => Some(GameState::Playing),
            (GameState::Playing, GameCommand::End) => Some(GameState::GameOver),
            (GameState::GameOver, GameCommand::Retry) => Some(GameState::Playing),
            _ => None,
        };
    }

    if let Some(target_game_state) = target_game_state {
        next_game_state.set(target_game_state);
    }
}
