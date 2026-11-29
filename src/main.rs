mod cursor;
mod player;
mod scene;

use bevy::prelude::IntoScheduleConfigs;
use bevy::{DefaultPlugins, app::prelude::*};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    // Chuẩn bị cảnh một lần khi bắt đầu; sau đó cập nhật chuyển động trong lúc chạy.
    // Task: scene_005; Subtasks: scene_005_01, scene_005_02, scene_005_03, scene_005_04.
    app.add_systems(Startup, scene::setup_scene);
    // Task: move_004; Subtasks: move_004_04.
    app.add_systems(Startup, cursor::lock_cursor_at_start);
    app.add_systems(Update, scene::rotate_box);
    // Task: move_004; Subtasks: move_004_01, move_004_02, move_004_03.
    app.add_systems(Update, player::move_player);
    // Task: jump_bounds_006; Subtasks: jump_bounds_006_02, jump_bounds_006_03.
    app.add_systems(Update, player::update_player_jump);
    // Cập nhật trạng thái chuột trước khi dùng chuyển động chuột để xoay góc nhìn.
    // Task: move_004; Subtasks: move_004_04.
    app.add_systems(
        Update,
        cursor::update_cursor_lock.before(player::look_around),
    );
    app.add_systems(Update, player::look_around);
    app.run();
}
