---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/game.rs"
  - "src/scene.rs"
  - ".context/Board/16 - Đứng trên gỗ và rơi xuống nước.md"
verified_at: 2026-12-01
---

# 16 - Đứng trên gỗ và rơi xuống nước

Thẻ gốc: [[Board/16 - Đứng trên gỗ và rơi xuống nước|16 - Đứng trên gỗ và rơi xuống nước]].

Mục tiêu: phân biệt cập nhật gỗ, kiểm tra đỡ nhân vật, trôi theo và thua khi rơi hay trôi khỏi màn hình.

## Đọc code theo từng đoạn

### Thứ tự đăng ký

Nguồn: `src/scene.rs`, dòng 118–125.

```rust
 118 |         app.add_systems(Update, move_vehicles.run_if(in_state(GameState::Playing)));
 119 |         app.add_systems(Update, move_trains.run_if(in_state(GameState::Playing)));
 120 |         app.add_systems(Update, move_logs.run_if(in_state(GameState::Playing)));
 121 |
 122 |         let ride_logs = ride_logs.after(move_logs);
 123 |         let ride_logs = ride_logs.after(crate::player::move_player);
 124 |
 125 |         app.add_systems(Update, ride_logs.run_if(in_state(GameState::Playing)));
```

`move_logs` cập nhật trước `ride_logs`; `ride_logs` cũng được yêu cầu chạy sau `move_player`. Cả hai chỉ được đăng ký chạy khi Playing. Các ràng buộc này đảm bảo kiểm tra gỗ dựa trên các bước cập nhật đã nêu; không khẳng định có thứ tự ngầm cho mọi system khác.

### ride_logs: đi qua từng điều kiện

Nguồn: `src/scene.rs`, dòng 842–905.

```rust
 842 | // Board 09, 16: logs carry the player until a tree or rock blocks the way.
 843 | fn ride_logs(
 844 |     time: Res<Time>,
 845 |     blocked: Res<BlockedCells>,
 846 |     player: Single<(&mut Player, &mut Transform)>,
 847 |     rivers: Query<&Lane, With<River>>,
 848 |     logs: Query<(Entity, &Log, &Transform), Without<Player>>,
 849 |     mut next_state: ResMut<NextState<GameState>>,
 850 | ) {
 851 |     let (mut player, mut transform) = player.into_inner();
 852 |
 853 |     if player.is_hopping() {
 854 |         return;
 855 |     }
 856 |
 857 |     let row = player.grid_position.y;
 858 |     let mut on_river = false;
 859 |
 860 |     for river in &rivers {
 861 |         if river.z_index == row {
 862 |             on_river = true;
 863 |             break;
 864 |         }
 865 |     }
 866 |
 867 |     if !on_river {
 868 |         player.riding = None;
 869 |         return;
 870 |     }
 871 |
 872 |     if let Some(log_entity) = player.riding
 873 |         && let Ok((_, log, _)) = logs.get(log_entity)
 874 |     {
 875 |         let next_x = transform.translation.x + log.speed * time.delta_secs();
 876 |         let next_cell = IVec2::new(next_x.round() as i32, row);
 877 |
 878 |         if !blocked.0.contains(&next_cell) {
 879 |             transform.translation.x = next_x;
 880 |         }
 881 |     }
 882 |
 883 |     for (entity, log, log_transform) in &logs {
 884 |         if log.row != row {
 885 |             continue;
 886 |         }
 887 |
 888 |         let distance = (transform.translation.x - log_transform.translation.x).abs();
 889 |         let safe_half_length = log_transform.scale.x / 2.0 - config::PLAYER_COLLISION_HALF_WIDTH;
 890 |
 891 |         if distance > safe_half_length {
 892 |             continue;
 893 |         }
 894 |
 895 |         player.riding = Some(entity);
 896 |         player.grid_position.x = transform.translation.x.round() as i32;
 897 |         transform.translation.y = log_transform.translation.y + log_transform.scale.y / 2.0;
 898 |         return;
 899 |     }
 900 |
 901 |     player.riding = None;
 902 |     transform.translation.y = -0.25;
 903 |     transform.scale = Vec3::new(1.1, 0.4, 1.1);
 904 |     next_state.set(GameState::GameOver);
 905 | }
```

- Dòng 843–850: nhận thời gian, tập ô chặn; nhân vật và transform có thể sửa; các hàng có marker River; các gỗ kèm ID, dữ liệu và transform; quyền yêu cầu GameOver. `With<River>`/`Without<Player>` là bộ lọc.
- Dòng 851–855: lấy nhân vật, nếu đang nhảy thì chưa xét đứng gỗ hoặc rơi trong system này. Dòng 857–865 tìm xem hàng theo `grid_position.y` có phải sông không. `break` kết thúc vòng tìm ngay khi thấy.
- Dòng 867–870: nếu không ở sông, bỏ `riding`, kết thúc. Dòng 872–881: nếu đang có ID gỗ và truy vấn còn tìm thấy gỗ đó, tính X dự kiến bằng X hiện tại cộng `log.speed×delta_seconds`, rồi làm tròn để xác định ô đích. Chỉ cập nhật X nếu ô đó không nằm trong tập chặn. Nhân vật có thể dừng trước cây/đá ở biên trong khi gỗ tiếp tục trôi; nếu không còn khúc gỗ nào đỡ thì nhánh cuối sẽ xử thua. `let Some(...)` và `let Ok(...)` cùng phải khớp; gỗ cũ không còn thì không có phép cộng này.
- Dòng 883–893: chỉ xét gỗ cùng hàng; tính khoảng cách tâm theo X. `safe_half_length = log_length/2 − .35` yêu cầu toàn bộ nửa rộng nhân vật nằm trong nửa gỗ theo X. Ví dụ gỗ dài 3: giới hạn tâm là `1,5−.35=1,15`; d=1,15 vẫn được đỡ, d=1,16 không. Đây khác công thức **cộng** nửa rộng để xét hai vật va nhau ở task 13.
- Dòng 895–898: lưu ID gỗ đang đỡ; làm tròn X hiển thị thành X ô logic; đặt Y nhân vật bằng mặt trên gỗ, `.18 + .36/2 = .36`; rồi thoát. X logic vì vậy có thể thay đổi khi trôi, dù không nhấn phím.
- Dòng 901–904: nếu không gỗ nào đỡ, bỏ riding, hạ Y xuống -0,25, nén hình và yêu cầu GameOver. Đây là hiệu ứng đổi transform, không có mô phỏng chất lỏng. Chỉ dựa trên phép kiểm tra tại thời điểm cập nhật.

### Trôi qua mép màn hình

Nguồn: `src/game.rs`, dòng 105–132.

```rust
 105 | fn check_left_behind(
 106 |     camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
 107 |     player: Single<(&Player, &GlobalTransform, &mut Transform)>,
 108 |     mut next_state: ResMut<NextState<GameState>>,
 109 | ) {
 110 |     let (camera, camera_transform) = *camera;
 111 |     let (player, player_global, mut player_transform) = player.into_inner();
 112 |
 113 |     let Some(viewport) = camera.logical_viewport_rect() else {
 114 |         return;
 115 |     };
 116 |
 117 |     let Ok(position) = camera.world_to_viewport(camera_transform, player_global.translation())
 118 |     else {
 119 |         return;
 120 |     };
 121 |
 122 |     if position.y > viewport.max.y {
 123 |         next_state.set(GameState::GameOver);
 124 |     }
 125 |
 126 |     // Board 16: drifting past either side of the screen ends the run.
 127 |     if player.riding.is_some() && (position.x < viewport.min.x || position.x > viewport.max.x) {
 128 |         player_transform.translation.y = -0.25;
 129 |         player_transform.scale = Vec3::new(1.1, 0.4, 1.1);
 130 |         next_state.set(GameState::GameOver);
 131 |     }
 132 | }
```

Sau khi chiếu vị trí ra viewport, dòng 127–130 chỉ xét bên trái/phải nếu đang `riding`; ngoài mép thì hạ/nén nhân vật và yêu cầu GameOver. Điều kiện này dựa trên mép màn hình; việc cây/đá chặn ô ở biên khu chơi X=-5 đến 5 là cơ chế riêng. Xem thêm giới hạn khi chuyển đổi camera ở task 08.

## Vì sao đứng trên gỗ dùng dấu trừ?

Để **được gỗ đỡ hoàn toàn theo X**, mép nhân vật phải nằm trong mép gỗ. Với tâm gỗ `L`, nửa dài `h`, nửa rộng nhân vật `r`, điều kiện là `L−h <= player_x−r` và `player_x+r <= L+h`. Gom hai vế thành `|player_x−L| <= h−r`. Gỗ dài 3 có `h=1.5`, `r=.35`, nên tâm nhân vật được cách tâm gỗ tối đa `1.15`. Trong va chạm xe, chỉ cần hai đoạn **giao nhau** nên lại cộng hai nửa chiều dài; xem task 13.

## Đọc thêm kiến thức liên quan

Tham khảo thêm: [[Knowledge/Rust/if let|if let]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Option|Option]], [[Knowledge/Rust/Result|Result]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/15 - Sinh sông và các khúc gỗ trôi|Task 15]] · [[Codebase/Review theo task/17 - Nhặt và hiển thị coin|Task 17]] →
