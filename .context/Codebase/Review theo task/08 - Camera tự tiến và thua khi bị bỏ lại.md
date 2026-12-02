---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/camera.rs"
  - "src/config.rs"
  - "src/game.rs"
  - ".context/Board/08 - Camera tự tiến và thua khi bị bỏ lại.md"
verified_at: 2026-12-01
---

# 08 - Camera tự tiến và thua khi bị bỏ lại

Thẻ gốc: [[Board/08 - Camera tự tiến và thua khi bị bỏ lại|08 - Camera tự tiến và thua khi bị bỏ lại]].

Mục tiêu: hiểu áp lực phải tiến lên, điều kiện thua khi bị bỏ lại và việc đưa camera về đầu lượt.

## Đọc code theo từng đoạn

### Tốc độ và gia tốc

Nguồn: `src/config.rs`, dòng 5–8.

```rust
   5 | pub const CAMERA_LOOK_AHEAD: f32 = 3.5;
   6 | pub const CAMERA_FOLLOW_LERP_SPEED: f32 = 5.0;
   7 | pub const CAMERA_SCROLL_SPEED: f32 = 0.45;
   8 | pub const CAMERA_SCROLL_ACCELERATION: f32 = 0.015;
```

Ban đầu tốc độ tự cuộn là 0,45 đơn vị/giây, gia tốc 0,015 đơn vị/giây²; look-ahead và follow lerp phục vụ cách nhìn ở task 07. Các giá trị được cộng theo thời gian đã trôi, không cộng một lượng cố định mỗi frame.

### Camera tự tiến và đặt lại

Nguồn: `src/camera.rs`, dòng 89–118.

```rust
  89 |     let (mut transform, mut projection) = camera.into_inner();
  90 |     let (player, player_transform) = *player;
  91 |
  92 |     rig.furthest_player_row_z = rig.furthest_player_row_z.min(player.grid_position.y as f32);
  93 |     rig.scroll_anchor_z = rig.scroll_anchor_z.min(rig.furthest_player_row_z);
  94 |     rig.scroll_anchor_z -= rig.auto_scroll_speed * time.delta_secs();
  95 |     rig.auto_scroll_speed += config::CAMERA_SCROLL_ACCELERATION * time.delta_secs();
  96 |
  97 |     let target = Vec3::new(
  98 |         player_transform
  99 |             .translation
 100 |             .x
 101 |             .clamp(config::WORLD_MIN_X as f32, config::WORLD_MAX_X as f32),
 102 |         0.0,
 103 |         rig.scroll_anchor_z - config::CAMERA_LOOK_AHEAD,
 104 |     );
 105 |     let desired = camera_transform(&rig, target);
 106 |     let follow_weight = (rig.follow_lerp_speed * time.delta_secs()).min(1.0);
 107 |
 108 |     transform.translation = transform
 109 |         .translation
 110 |         .lerp(desired.translation, follow_weight);
 111 |     transform.rotation = desired.rotation;
 112 |
 113 |     if let Projection::Orthographic(orthographic) = &mut *projection {
 114 |         orthographic.scaling_mode = ScalingMode::FixedHorizontal {
 115 |             viewport_width: rig.zoom_width,
 116 |         };
 117 |     }
 118 | }
```

Nguồn: `src/camera.rs`, dòng 146–155.

```rust
 146 | fn reset_camera(mut rig: ResMut<CameraRig>, camera: Single<&mut Transform, With<Camera3d>>) {
 147 |     rig.furthest_player_row_z = 0.0;
 148 |     rig.scroll_anchor_z = 0.0;
 149 |     rig.auto_scroll_speed = config::CAMERA_SCROLL_SPEED;
 150 |
 151 |     let target = Vec3::new(0.0, 0.0, -config::CAMERA_LOOK_AHEAD);
 152 |     let mut transform = camera.into_inner();
 153 |
 154 |     *transform = camera_transform(&rig, target);
 155 | }
```

Dòng 92–93 kết hợp tiến độ xa nhất như task 07. Dòng 94: `scroll_anchor_z -= speed × delta_seconds`, nên trục Z giảm theo thời gian. Dòng 95 tăng tốc độ bằng `acceleration × delta_seconds`. Ví dụ trong một bước 0,1 giây lúc đầu: vị trí giảm khoảng 0,045 và tốc độ thành 0,4515; đây là tích phân từng bước, không phải công thức liên tục chính xác tuyệt đối. Mức bám mượt ở dòng 105–111 khiến vị trí camera hiển thị có thể trễ so với đích.

Dòng 146–155: khi rời GameOver, đặt lại hàng xa nhất, cuộn và tốc độ ban đầu; dựng target và đặt lại toàn bộ transform camera. Góc pitch/yaw/zoom đã chỉnh không được reset trong hàm này; đừng suy ra mọi trường CameraRig trở về mặc định.

### check_left_behind: chiếu ra màn hình để xét thua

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

Dòng 106–111 lấy đúng một camera và một nhân vật; `GlobalTransform` biểu diễn transform toàn cục, khác transform cục bộ. Dòng 113–115 lấy hình chữ nhật viewport; nếu chưa có thì dừng, chưa quyết định thua. Dòng 117–120 chiếu vị trí nhân vật từ thế giới 3D sang tọa độ viewport; nếu chuyển đổi thất bại cũng dừng. Dòng 122–124: nếu Y màn hình lớn hơn mép dưới thì đặt `NextState` là GameOver. Lưu ý ở đây là `>`; kiểm tra chặn bước lùi ở task 06 dùng `>=`.

Dòng 126–131 xét trường hợp riêng đang cưỡi gỗ mà trôi ra ngoài bên trái/phải: hạ thấp và làm dẹt hình rồi yêu cầu GameOver. Nhánh thua vì mép dưới không tự đặt hiệu ứng dẹt. Việc đặt trạng thái là yêu cầu chuyển trạng thái; các xử lý khi vào/rời trạng thái được giải thích ở task 18.

### Thứ tự kiểm tra và phím chơi lại

Nguồn: `src/game.rs`, dòng 44–54.

```rust
  44 |         let update_score = update_score.after(move_player);
  45 |
  46 |         app.add_systems(Update, update_score.run_if(in_state(GameState::Playing)));
  47 |         app.add_systems(OnEnter(GameState::GameOver), show_game_over);
  48 |         app.add_systems(OnExit(GameState::GameOver), reset_score);
  49 |         app.add_systems(Update, restart.run_if(in_state(GameState::GameOver)));
  50 |
  51 |         let check = check_left_behind.after(TransformSystems::Propagate);
  52 |         let check = check.after(CameraUpdateSystems);
  53 |
  54 |         app.add_systems(PostUpdate, check.run_if(in_state(GameState::Playing)));
```

Hàm kiểm tra được đăng ký trong `PostUpdate` sau `TransformSystems::Propagate` và `CameraUpdateSystems`, để sử dụng dữ liệu vị trí/camera đã được cập nhật trong lịch tương ứng. `.after(...)` thể hiện phụ thuộc thứ tự cụ thể, không chứng minh mọi system trong game đều được sắp xếp theo danh sách khai báo.

### restart

Nguồn: `src/game.rs`, dòng 285–289.

```rust
 285 | fn restart(keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
 286 |     if keys.just_pressed(KeyCode::KeyR) || keys.just_pressed(KeyCode::Enter) {
 287 |         next_state.set(GameState::Playing);
 288 |     }
 289 | }
```

Khi GameOver, bấm R hoặc Enter sẽ yêu cầu Playing. Các resource và đối tượng được đặt lại bởi các system `OnExit(GameOver)`, không phải bản thân `restart` tự đặt lại từng trường. Task 18 trình bày toàn luồng.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Option|Option]], [[Knowledge/Rust/Result|Result]], [[Knowledge/Bevy/Game state|Game state]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/07 - Camera theo dõi tiến độ nhân vật|Task 07]] · [[Codebase/Review theo task/09 - Sinh các hàng cỏ liên tục|Task 09]] →
