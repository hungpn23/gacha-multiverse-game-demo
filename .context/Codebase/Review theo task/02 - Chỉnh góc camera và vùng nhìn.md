---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/camera.rs"
  - "src/config.rs"
  - ".context/Board/02 - Chỉnh góc camera và vùng nhìn.md"
verified_at: 2026-12-02
---

# 02 - Chỉnh góc camera và vùng nhìn

Thẻ gốc: [[Board/02 - Chỉnh góc camera và vùng nhìn|02 - Chỉnh góc camera và vùng nhìn]].

Mục tiêu là hiểu góc nhìn trực giao và cấu hình camera. Camera không còn được điều chỉnh bằng phím trong lúc chơi. Giá trị hiện tại là rộng **16 đơn vị**, khác mục tiêu khoảng 9 ô trong thẻ ban đầu; đây là số đang được code dùng sau các thay đổi về góc nhìn.

## Đọc code theo từng đoạn

### Hằng số cho camera

Nguồn: `src/config.rs`, dòng 1–8.

```rust
   1 | pub const CAMERA_PITCH: f32 = 48.0;
   2 | pub const CAMERA_YAW: f32 = 20.0;
   3 | pub const CAMERA_DISTANCE: f32 = 40.0;
   4 | pub const CAMERA_ZOOM_WIDTH: f32 = 16.0;
   5 | pub const CAMERA_LOOK_AHEAD: f32 = 3.5;
   6 | pub const CAMERA_FOLLOW_LERP_SPEED: f32 = 5.0;
   7 | pub const CAMERA_SCROLL_SPEED: f32 = 0.45;
   8 | pub const CAMERA_SCROLL_ACCELERATION: f32 = 0.015;
```

Dòng 1–4: pitch 48° là độ ngẩng/cúi, yaw 20° là quay quanh trục đứng, khoảng cách 40 và bề rộng nhìn 16. Dòng 5–8 là nhìn trước, độ mượt và tự tiến, xem task 07–08. Các giá trị góc và vùng nhìn được dùng trực tiếp từ cấu hình.

### CameraRig, plugin và phép tính hướng

Nguồn: `src/camera.rs`, dòng 1–36.

```rust
   1 | use bevy::{camera::ScalingMode, prelude::*};
   2 |
   3 | use crate::{config, game::GameState, player::Player};
   4 |
   5 | pub struct GameCameraPlugin;
   6 |
   7 | impl Plugin for GameCameraPlugin {
   8 |     fn build(&self, app: &mut App) {
   9 |         app.init_resource::<CameraRig>();
  10 |         app.add_systems(Startup, setup_camera);
  11 |
  12 |         let update_camera = adjust_camera.after(crate::player::move_player);
  13 |
  14 |         app.add_systems(Update, update_camera.run_if(in_state(GameState::Playing)));
  15 |         app.add_systems(OnExit(GameState::GameOver), reset_camera);
  16 |     }
  17 | }
  18 |
  19 | #[derive(Resource)]
  20 | pub(crate) struct CameraRig {
  21 |     follow_lerp_speed: f32,
  22 |     furthest_player_row_z: f32,
  23 |     pub(crate) scroll_anchor_z: f32,
  24 |     auto_scroll_speed: f32,
  25 | }
  26 |
  27 | impl Default for CameraRig {
  28 |     fn default() -> Self {
  29 |         Self {
  30 |             follow_lerp_speed: config::CAMERA_FOLLOW_LERP_SPEED,
  31 |             furthest_player_row_z: 0.0,
  32 |             scroll_anchor_z: 0.0,
  33 |             auto_scroll_speed: config::CAMERA_SCROLL_SPEED,
  34 |         }
  35 |     }
  36 | }
```

Nguồn: `src/camera.rs`, dòng 69–93.

```rust
  69 | fn camera_transform(target: Vec3) -> Transform {
  70 |     let pitch = config::CAMERA_PITCH.to_radians();
  71 |     let yaw = config::CAMERA_YAW.to_radians();
  72 |     let offset = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z;
  73 |     let mut transform = Transform::from_translation(target + offset * config::CAMERA_DISTANCE);
  74 |
  75 |     transform.look_at(target, Vec3::Y);
  76 |     transform
  77 | }
  78 |
  79 | fn setup_camera(mut commands: Commands) {
  80 |     let projection = OrthographicProjection {
  81 |         scaling_mode: ScalingMode::FixedHorizontal {
  82 |             viewport_width: config::CAMERA_ZOOM_WIDTH,
  83 |         },
  84 |         ..OrthographicProjection::default_3d()
  85 |     };
  86 |
  87 |     commands.spawn((
  88 |         Camera3d::default(),
  89 |         Projection::Orthographic(projection),
  90 |         Msaa::Sample4,
  91 |         camera_transform(Vec3::new(0.0, 0.0, -config::CAMERA_LOOK_AHEAD)),
  92 |     ));
  93 | }
```

- Dòng 5–17 đăng ký tạo camera, cập nhật sau di chuyển nhân vật khi Playing và đặt lại khi rời GameOver.
- Dòng 19–36: `CameraRig` giữ hệ số bám, hàng xa nhất, vị trí tự cuộn và tốc độ; góc, khoảng cách và độ rộng được đọc trực tiếp từ cấu hình. Xem [[Knowledge/Rust/derive|derive]], [[Knowledge/Rust/pub(crate)|pub(crate)]].
- Dòng 69–77 tính vị trí và hướng từ điểm nhìn `target`, góc và khoảng cách cố định. `to_radians()` đổi độ sang radian: 48° × π/180 ≈ 0,838 rad. Các phép quay tạo hướng, nhân khoảng cách được độ dời; `look_at` hướng camera về target. Xem [[Knowledge/Game-Development/Radian|radian]], [[Knowledge/Game-Development/Rotation axes|trục quay]], [[Knowledge/Bevy/Transform|Transform]], [[Knowledge/Bevy/Vec3|Vec3]].
- Dòng 79–93 tạo camera với vùng nhìn trực giao rộng 16 đơn vị; chiều cao phụ thuộc tỉ lệ viewport. `Msaa::Sample4` lấy nhiều mẫu để làm mượt cạnh.

### Điều chỉnh trong lúc chơi

Các phím 1–6 và phím 0 không còn điều chỉnh hay in thông số camera. Cấu hình góc và vùng nhìn được đặt trong `src/config.rs`; camera vẫn tự theo nhân vật và tự tiến như task 07–08.

## Tính thử vị trí camera lúc khởi động

Giả sử target ban đầu là `(0, 0, -3.5)`, pitch `48°`, yaw `20°` và khoảng cách `40`. Đặt `p = 48 × π/180`, `y = 20 × π/180`.

1. Vector ban đầu `Vec3::Z` là `(0,0,1)`. Quay quanh X góc `-p` cho `(0, sin(p), cos(p))`.
2. Tiếp tục quay quanh Y góc `y`: hướng là `(sin(y)cos(p), sin(p), cos(y)cos(p))`, gần `(0.229, 0.743, 0.629)`.
3. Nhân khoảng cách 40 được độ lệch khoảng `(9.15, 29.73, 25.15)`; cộng target ra vị trí camera xấp xỉ `(9.15, 29.73, 21.65)`.
4. `look_at` quay camera nhìn về target. Projection trực giao quyết định cách chiếu; transform quyết định máy được đặt ở đâu và hướng nào. Đổi cửa sổ không làm công thức vị trí này tự thay đổi.

Số làm tròn để dễ đọc; kết quả thực có thể lệch một ít do số thực. Không đảo thứ tự hai phép quay: phép quay 3D nói chung không giao hoán.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/OrthographicProjection|OrthographicProjection]], [[Knowledge/Bevy/Quat|Quat]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-02; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|Task 01]] · [[Codebase/Review theo task/03 - Dựng các hàng tĩnh và ánh sáng|Task 03]] →
