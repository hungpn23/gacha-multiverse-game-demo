mod coin;
mod cursor;
mod enemy;
mod player;
mod scene;
mod ui;

use bevy::prelude::IntoScheduleConfigs;
use bevy::{DefaultPlugins, app::prelude::*};

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    // Task: collect_score_021; Subtasks: collect_score_021_02.
    app.insert_resource(coin::Score { points: 0 });
    // Task: collect_score_021; Subtasks: collect_score_021_03.
    app.add_message::<coin::CoinCollected>();
    // Chuẩn bị cảnh một lần khi bắt đầu; sau đó cập nhật chuyển động trong lúc chạy.
    // Task: scene_005; Subtasks: scene_005_01, scene_005_02, scene_005_03, scene_005_04.
    app.add_systems(Startup, scene::setup_scene);
    // Task: enemy_chase_028; Subtasks: enemy_chase_028_01, enemy_chase_028_04.
    app.add_systems(Startup, enemy::setup_enemy_spawning);
    // Task: collect_score_021; Subtasks: collect_score_021_04.
    app.add_systems(Startup, ui::setup_hud);
    // Task: move_004; Subtasks: move_004_04.
    app.add_systems(Startup, cursor::lock_cursor_at_start);
    // Tasks: scene_005, collect_score_021; Subtasks: scene_005_04, collect_score_021_01.
    app.add_systems(Update, scene::rotate_objects);
    // Task: move_004; Subtasks: move_004_01, move_004_02, move_004_03.
    app.add_systems(Update, player::move_player);
    // Task: enemy_chase_028; Subtasks: enemy_chase_028_02, enemy_chase_028_03.
    app.add_systems(Update, enemy::chase_player.after(player::move_player));
    // Task: player_damage_020; Subtasks: player_damage_020_02, player_damage_020_03.
    app.add_systems(
        Update,
        player::apply_enemy_contact_damage.after(enemy::chase_player),
    );
    // Task: player_damage_020; Subtasks: player_damage_020_03.
    app.add_systems(
        Update,
        ui::update_health_display.after(player::apply_enemy_contact_damage),
    );
    // Task: enemy_chase_028; Subtasks: enemy_chase_028_04.
    app.add_systems(Update, enemy::spawn_enemies_over_time);
    // Nhặt coin sau khi cập nhật vị trí nhân vật.
    // Task: collect_score_021; Subtasks: collect_score_021_02.
    app.add_systems(
        Update,
        coin::collect_nearby_coins.after(player::move_player),
    );
    // Task: collect_score_021; Subtasks: collect_score_021_03.
    app.add_systems(
        Update,
        coin::add_points_for_collected_coins.after(coin::collect_nearby_coins),
    );
    // Task: collect_score_021; Subtasks: collect_score_021_04.
    app.add_systems(
        Update,
        ui::update_score_display.after(coin::add_points_for_collected_coins),
    );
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
