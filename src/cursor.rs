use bevy::{
    prelude::{ButtonInput, KeyCode, MouseButton, Res, Single, Window, With},
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};

// Task: move_004; Subtasks: move_004_04.
pub(crate) fn lock_cursor_at_start(
    mut cursor_options: Single<&mut CursorOptions, With<PrimaryWindow>>,
) {
    set_cursor_locked(&mut cursor_options, true);
}

// Task: move_004; Subtasks: move_004_04.
pub(crate) fn update_cursor_lock(
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
) {
    let (window, mut cursor_options) = window.into_inner();

    if !window.focused {
        return;
    }

    // Esc nhả chuột; nhấp trái trong cửa sổ để tiếp tục nhìn quanh.
    if keyboard.just_pressed(KeyCode::Escape) {
        set_cursor_locked(&mut cursor_options, false);
    } else if mouse_buttons.just_pressed(MouseButton::Left) {
        set_cursor_locked(&mut cursor_options, true);
    }
}

// Task: move_004; Subtasks: move_004_04.
// Khi khóa thì ẩn con trỏ; khi nhả thì hiện lại.
fn set_cursor_locked(cursor_options: &mut CursorOptions, locked: bool) {
    cursor_options.visible = !locked;

    if locked {
        cursor_options.grab_mode = CursorGrabMode::Locked;
    } else {
        cursor_options.grab_mode = CursorGrabMode::None;
    }
}
