---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/config.rs"
  - "src/scene.rs"
  - ".context/Board/13 - Va chạm xe và kết thúc lượt chơi.md"
verified_at: 2026-12-01
---

# 13 - Va chạm xe và kết thúc lượt chơi

Thẻ gốc: [[Board/13 - Va chạm xe và kết thúc lượt chơi|13 - Va chạm xe và kết thúc lượt chơi]].

Mục tiêu: xe cán khi có giao nhau theo trục X tại cùng hàng; game dùng phép tính riêng, không có engine vật lý cho va chạm này.

## Đọc code theo từng đoạn

### Kích thước va chạm

Nguồn: `src/config.rs`, dòng 18–18.

```rust
  18 | pub const PLAYER_COLLISION_HALF_WIDTH: f32 = 0.35;
```

Nhân vật được coi có nửa rộng 0,35 theo X. Đây là số cố định phục vụ kiểm tra, không tự thay đổi theo hoạt ảnh scale hay theo từng khối hình của con gà.

### check_vehicle_collision

Nguồn: `src/scene.rs`, dòng 925–953.

```rust
 925 | // Board 13, 14: compare horizontal bounds only with visible vehicles on the player's row.
 926 | fn check_vehicle_collision(
 927 |     player: Single<&mut Transform, With<Player>>,
 928 |     vehicles: Query<(&Vehicle, &Transform, &Visibility), Without<Player>>,
 929 |     mut next_state: ResMut<NextState<GameState>>,
 930 | ) {
 931 |     let mut player = player.into_inner();
 932 |     let row_index = player.translation.z.round() as i32;
 933 |
 934 |     for (vehicle, transform, visibility) in &vehicles {
 935 |         if *visibility == Visibility::Hidden {
 936 |             continue;
 937 |         }
 938 |
 939 |         if vehicle.row_index != row_index {
 940 |             continue;
 941 |         }
 942 |
 943 |         let distance = (player.translation.x - transform.translation.x).abs();
 944 |
 945 |         if distance > vehicle.half_length + config::PLAYER_COLLISION_HALF_WIDTH {
 946 |             continue;
 947 |         }
 948 |
 949 |         player.scale = Vec3::new(1.25, 0.15, 1.25);
 950 |         next_state.set(GameState::GameOver);
 951 |         return;
 952 |     }
 953 | }
```

Dòng 926–930: lấy transform nhân vật, danh sách `Vehicle` kèm transform/visibility và quyền yêu cầu trạng thái mới. Query bao gồm cả tàu vì tàu cũng mang `Vehicle`; `Without<Player>` loại entity nhân vật. Dòng 931–932 lấy tọa độ Z **hiển thị**, làm tròn về hàng nguyên và ép `i32`; không dùng `player.grid_position` ở kiểm tra này, kể cả khi đang nhảy.

Dòng 934–941: duyệt từng xe/tàu, bỏ xe có `Visibility::Hidden`, bỏ xe khác hàng. Dòng 943: khoảng cách tâm theo ngang `d = |player_x − vehicle_x|`. Dòng 945: nếu `d > half_length_xe + .35` thì chưa chạm, bỏ qua; nếu bằng đúng ngưỡng thì tính là va chạm. Đây chính là kiểm tra hai đoạn trên trục X có giao nhau, kết hợp điều kiện cùng hàng Z đã làm tròn. Ví dụ xe dài 2,4 => nửa dài 1,2, cộng 0,35 thành 1,55: d=1,50 va chạm, d=1,60 thì không.

Dòng 949 nén scale Y xuống 0,15 và nới X/Z lên 1,25 để thấy hiệu ứng; 950 yêu cầu GameOver; 951 thoát sau lần chạm đầu. Không xét độ cao Y của nhân vật và không có phát hiện va chạm liên tục giữa hai frame; kết quả phụ thuộc vị trí được lấy mẫu. `visibility` ở đây là component Visibility của đối tượng được truy vấn, không phải một phép kiểm tra hình có đang nằm trong khung hình.

### Thứ tự cập nhật

Nguồn: `src/scene.rs`, dòng 118–135.

```rust
 118 |         app.add_systems(Update, move_vehicles.run_if(in_state(GameState::Playing)));
 119 |         app.add_systems(Update, move_trains.run_if(in_state(GameState::Playing)));
 120 |         app.add_systems(Update, move_logs.run_if(in_state(GameState::Playing)));
 121 |
 122 |         let ride_logs = ride_logs.after(move_logs);
 123 |         let ride_logs = ride_logs.after(crate::player::move_player);
 124 |
 125 |         app.add_systems(Update, ride_logs.run_if(in_state(GameState::Playing)));
 126 |
 127 |         let collision = check_vehicle_collision.after(move_vehicles);
 128 |         let collision = collision.after(move_trains);
 129 |         let collision = collision.after(crate::player::move_player);
 130 |
 131 |         app.add_systems(Update, collision.run_if(in_state(GameState::Playing)));
 132 |
 133 |         let collect_coins = collect_coins.after(crate::player::move_player);
 134 |
 135 |         app.add_systems(Update, collect_coins.run_if(in_state(GameState::Playing)));
```

Dòng 118–119 đăng ký di chuyển xe và tàu; 127–131 yêu cầu kiểm tra va chạm chạy sau `move_vehicles`, `move_trains` và `move_player`. Điều đó nói rõ thứ tự cần thiết cho các hệ thống được nêu, không khẳng định thứ tự tất cả hệ thống khác.

## Vẽ hai khoảng để tự kiểm tra phép va chạm

Giả sử tâm nhân vật X=2, nửa rộng `.35`, đoạn chiếm chỗ là `[1.65, 2.35]`. Xe tâm X=3.5, nửa dài `1.2`, đoạn là `[2.3, 4.7]`. Hai đoạn cùng chứa từ `2.3` tới `2.35`; khoảng cách tâm `1.5 <= 1.2+.35=1.55`, nên nếu cùng hàng và xe không ẩn, code tính va chạm. Nếu đổi tâm xe thành 3.6 thì khoảng cách `1.6 > 1.55`, hai đoạn rời nhau và nhánh này không xử thua. Kiểm tra này không xét riêng bánh xe hay độ cao nhảy.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Game state|Game state]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/12 - Tính và hiển thị điểm tiến xa|Task 12]] · [[Codebase/Review theo task/14 - Thêm đường ray và tàu|Task 14]] →
