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
verified_at: 2026-12-01
---

# 02 - Chỉnh góc camera và vùng nhìn

Thẻ gốc: [[Board/02 - Chỉnh góc camera và vùng nhìn|02 - Chỉnh góc camera và vùng nhìn]].

Mục tiêu là hiểu góc nhìn trực giao và các phím chỉnh camera. Giá trị hiện tại là rộng **16 đơn vị**, khác mục tiêu khoảng 9 ô trong thẻ ban đầu; đây là số đang được code dùng sau các thay đổi về góc nhìn.

## Đọc code theo từng đoạn

### Hằng số cho camera

Nguồn: `src/config.rs`, dòng 1–13.

```rust
   1 | pub const CAMERA_PITCH: f32 = 48.0;
   2 | pub const CAMERA_YAW: f32 = 20.0;
   3 | pub const CAMERA_DISTANCE: f32 = 40.0;
   4 | pub const CAMERA_ZOOM_WIDTH: f32 = 16.0;
   5 | pub const CAMERA_LOOK_AHEAD: f32 = 3.5;
   6 | pub const CAMERA_FOLLOW_LERP_SPEED: f32 = 5.0;
   7 | pub const CAMERA_SCROLL_SPEED: f32 = 0.45;
   8 | pub const CAMERA_SCROLL_ACCELERATION: f32 = 0.015;
   9 | pub const CAMERA_ANGLE_STEP: f32 = 2.0;
  10 | pub const CAMERA_WIDTH_STEP: f32 = 0.5;
  11 | pub const CAMERA_MIN_WIDTH: f32 = 1.0;
  12 | pub const CAMERA_MIN_PITCH: f32 = 5.0;
  13 | pub const CAMERA_MAX_PITCH: f32 = 85.0;
```

Dòng 1–4: pitch 48° là độ ngẩng/cúi, yaw 20° là quay quanh trục đứng, khoảng cách 40 và bề rộng nhìn 16. Dòng 5–8 là nhìn trước, độ mượt và tự tiến, xem task 07–08. Dòng 9–13: mỗi lần bấm đổi góc 2°, độ rộng 0,5; pitch bị kẹp trong [5°,85°], rộng tối thiểu 1. `pub const ...: f32` khai báo hằng số có thể truy cập theo đường dẫn module, kiểu số thực 32 bit; chúng không phải giá trị do người dùng đã thay đổi trong lượt chạy.

### CameraRig, plugin và phép tính hướng

Nguồn: `src/camera.rs`, dòng 1–44.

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
  21 |     pitch: f32,
  22 |     yaw: f32,
  23 |     distance: f32,
  24 |     zoom_width: f32,
  25 |     follow_lerp_speed: f32,
  26 |     furthest_player_row_z: f32,
  27 |     pub(crate) scroll_anchor_z: f32,
  28 |     auto_scroll_speed: f32,
  29 | }
  30 |
  31 | impl Default for CameraRig {
  32 |     fn default() -> Self {
  33 |         Self {
  34 |             pitch: config::CAMERA_PITCH,
  35 |             yaw: config::CAMERA_YAW,
  36 |             distance: config::CAMERA_DISTANCE,
  37 |             zoom_width: config::CAMERA_ZOOM_WIDTH,
  38 |             follow_lerp_speed: config::CAMERA_FOLLOW_LERP_SPEED,
  39 |             furthest_player_row_z: 0.0,
  40 |             scroll_anchor_z: 0.0,
  41 |             auto_scroll_speed: config::CAMERA_SCROLL_SPEED,
  42 |         }
  43 |     }
  44 | }
```

Nguồn: `src/camera.rs`, dòng 120–144.

```rust
 120 | fn camera_transform(rig: &CameraRig, target: Vec3) -> Transform {
 121 |     let pitch = rig.pitch.to_radians();
 122 |     let yaw = rig.yaw.to_radians();
 123 |     let offset = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z;
 124 |     let mut transform = Transform::from_translation(target + offset * rig.distance);
 125 |
 126 |     transform.look_at(target, Vec3::Y);
 127 |     transform
 128 | }
 129 |
 130 | fn setup_camera(mut commands: Commands, rig: Res<CameraRig>) {
 131 |     let projection = OrthographicProjection {
 132 |         scaling_mode: ScalingMode::FixedHorizontal {
 133 |             viewport_width: rig.zoom_width,
 134 |         },
 135 |         ..OrthographicProjection::default_3d()
 136 |     };
 137 |
 138 |     commands.spawn((
 139 |         Camera3d::default(),
 140 |         Projection::Orthographic(projection),
 141 |         Msaa::Sample4,
 142 |         camera_transform(&rig, Vec3::new(0.0, 0.0, -config::CAMERA_LOOK_AHEAD)),
 143 |     ));
 144 | }
```

- Dòng 1–3 đưa kiểu và các module cần dùng vào phạm vi; `ScalingMode` không nằm trong nhóm prelude nên được nêu riêng.
- Dòng 5–17: `GameCameraPlugin` là kiểu đánh dấu; `impl Plugin for ...` cung cấp cách cấu hình ứng dụng. `build(&self, app: &mut App)` nhận tham chiếu chỉ đọc tới plugin và tham chiếu được sửa tới ứng dụng. Dòng 9 tạo `CameraRig` bằng mặc định nếu chưa có; 10 đăng ký tạo camera một lần; 12–14 buộc cập nhật camera sau di chuyển nhân vật và chỉ khi Playing; 15 đặt lại khi rời GameOver. Việc đăng ký không trực tiếp tạo camera ngay tại dòng đó.
- Dòng 19–29: `#[derive(Resource)]` cung cấp đặc tính cần thiết cho dữ liệu chung; các trường giữ góc, khoảng cách, độ rộng, hệ số bám, hàng xa nhất, vị trí tự cuộn và tốc độ. `pub(crate)` cho phép module khác trong cùng chương trình truy cập, không công khai ra ngoài crate. Xem [[Knowledge/Rust/derive|derive]], [[Knowledge/Rust/pub(crate)|pub(crate)]].
- Dòng 31–44: `impl Default`, `fn default() -> Self`; `Self` là chính `CameraRig`, `->` chỉ kiểu trả về. Từng trường nhận hằng số tương ứng; ban đầu tiến độ và cuộn đều 0. `{ field: value }` khởi tạo struct, dấu phẩy tách các trường.
- Dòng 120–128: đầu vào là cấu hình mượn chỉ đọc `&CameraRig` và điểm nhìn `target`; đầu ra là `Transform`. `to_radians()` đổi độ sang radian: 48° × π/180 ≈ 0,838 rad. Phép nhân ở dòng 123 kết hợp quay quanh Y, quay quanh X một góc âm, rồi tác động lên vector Z; thứ tự quay có ý nghĩa. `offset * distance` biến hướng thành độ dời; cộng target ra vị trí camera. `look_at(target, Vec3::Y)` định hướng camera về điểm nhìn với Y làm hướng lên. Xem [[Knowledge/Game-Development/Radian|radian]], [[Knowledge/Game-Development/Rotation axes|trục quay]], [[Knowledge/Bevy/Transform|Transform]], [[Knowledge/Bevy/Vec3|Vec3]].
- Dòng 130–144: system nhận `Commands` để xếp lệnh tạo đối tượng và `Res<CameraRig>` để đọc cấu hình. Projection trực giao có `FixedHorizontal` rộng `zoom_width`; chiều cao nhìn phụ thuộc tỉ lệ viewport, nên thay kích thước cửa sổ không có nghĩa giữ nguyên cả chiều rộng lẫn chiều cao. `..OrthographicProjection::default_3d()` lấy các trường chưa nêu từ giá trị mặc định. `spawn((...))` gắn camera, projection, `Msaa::Sample4` và vị trí/hướng khởi tạo lên cùng entity. `MSAA` lấy nhiều mẫu để làm mượt cạnh; không phải làm mờ toàn bộ ảnh.

### Phím chỉnh góc và độ rộng

Nguồn: `src/camera.rs`, dòng 46–87.

```rust
  46 | pub(crate) fn adjust_camera(
  47 |     keys: Res<ButtonInput<KeyCode>>,
  48 |     time: Res<Time>,
  49 |     mut rig: ResMut<CameraRig>,
  50 |     player: Single<(&Player, &Transform), Without<Camera3d>>,
  51 |     camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
  52 | ) {
  53 |     if keys.just_pressed(KeyCode::Digit1) {
  54 |         rig.pitch -= config::CAMERA_ANGLE_STEP;
  55 |     }
  56 |
  57 |     if keys.just_pressed(KeyCode::Digit2) {
  58 |         rig.pitch += config::CAMERA_ANGLE_STEP;
  59 |     }
  60 |
  61 |     if keys.just_pressed(KeyCode::Digit3) {
  62 |         rig.yaw -= config::CAMERA_ANGLE_STEP;
  63 |     }
  64 |
  65 |     if keys.just_pressed(KeyCode::Digit4) {
  66 |         rig.yaw += config::CAMERA_ANGLE_STEP;
  67 |     }
  68 |
  69 |     if keys.just_pressed(KeyCode::Digit5) {
  70 |         rig.zoom_width -= config::CAMERA_WIDTH_STEP;
  71 |     }
  72 |
  73 |     if keys.just_pressed(KeyCode::Digit6) {
  74 |         rig.zoom_width += config::CAMERA_WIDTH_STEP;
  75 |     }
  76 |
  77 |     rig.pitch = rig
  78 |         .pitch
  79 |         .clamp(config::CAMERA_MIN_PITCH, config::CAMERA_MAX_PITCH);
  80 |     rig.zoom_width = rig.zoom_width.max(config::CAMERA_MIN_WIDTH);
  81 |
  82 |     if keys.just_pressed(KeyCode::Digit0) {
  83 |         info!(
  84 |             "pitch = {}, yaw = {}, distance = {}, zoom_width = {}",
  85 |             rig.pitch, rig.yaw, rig.distance, rig.zoom_width
  86 |         );
  87 |     }
```

Dòng 47–51 khai báo dữ liệu đầu vào: phím, thời gian, cấu hình được sửa, đúng một nhân vật và đúng một camera. `Single` yêu cầu đúng một kết quả phù hợp; `With`/`Without` lọc, xem [[Knowledge/Bevy/Single|Single]], [[Knowledge/Bevy/With|With]], [[Knowledge/Bevy/Without|Without]]. Dòng 53–75: `just_pressed` chỉ bắt cạnh nhấn mới; 1/2 giảm/tăng pitch, 3/4 giảm/tăng yaw, 5/6 giảm/tăng bề rộng. Dòng 77–80: `clamp(min,max)` giới hạn pitch, `max(min)` giữ độ rộng không thấp hơn tối thiểu; yaw không bị giới hạn ở đây. Dòng 82–87: phím 0 ghi cấu hình qua `info!`, `{}` được thay theo thứ tự các giá trị. Phần áp dụng projection ở task 07; thông số sửa trong lúc chạy không ghi ngược vào config.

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

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|Task 01]] · [[Codebase/Review theo task/03 - Dựng các hàng tĩnh và ánh sáng|Task 03]] →
