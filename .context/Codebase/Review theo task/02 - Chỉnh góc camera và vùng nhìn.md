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
   4 | pub const CAMERA_WIDTH: f32 = 16.0;
   5 | pub const CAMERA_LOOK_AHEAD: f32 = 3.5;
   6 | pub const CAMERA_FOLLOW_LERP: f32 = 5.0;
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

Nguồn: `src/camera.rs`, dòng 1–66.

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
  11 |         let update_camera = adjust_camera.after(crate::player::move_player);
  12 |         app.add_systems(Update, update_camera.run_if(in_state(GameState::Playing)));
  13 |         app.add_systems(OnExit(GameState::GameOver), reset_camera);
  14 |     }
  15 | }
  16 |
  17 | #[derive(Resource)]
  18 | pub(crate) struct CameraRig {
  19 |     pitch: f32,
  20 |     yaw: f32,
  21 |     distance: f32,
  22 |     zoom_width: f32,
  23 |     follow_lerp: f32,
  24 |     furthest_z: f32,
  25 |     pub(crate) scroll_z: f32,
  26 |     scroll_speed: f32,
  27 | }
  28 |
  29 | impl Default for CameraRig {
  30 |     fn default() -> Self {
  31 |         Self {
  32 |             pitch: config::CAMERA_PITCH,
  33 |             yaw: config::CAMERA_YAW,
  34 |             distance: config::CAMERA_DISTANCE,
  35 |             zoom_width: config::CAMERA_WIDTH,
  36 |             follow_lerp: config::CAMERA_FOLLOW_LERP,
  37 |             furthest_z: 0.0,
  38 |             scroll_z: 0.0,
  39 |             scroll_speed: config::CAMERA_SCROLL_SPEED,
  40 |         }
  41 |     }
  42 | }
  43 |
  44 | fn camera_transform(rig: &CameraRig, target: Vec3) -> Transform {
  45 |     let pitch = rig.pitch.to_radians();
  46 |     let yaw = rig.yaw.to_radians();
  47 |     let offset = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch) * Vec3::Z;
  48 |     let mut transform = Transform::from_translation(target + offset * rig.distance);
  49 |     transform.look_at(target, Vec3::Y);
  50 |     transform
  51 | }
  52 |
  53 | fn setup_camera(mut commands: Commands, rig: Res<CameraRig>) {
  54 |     let projection = OrthographicProjection {
  55 |         scaling_mode: ScalingMode::FixedHorizontal {
  56 |             viewport_width: rig.zoom_width,
  57 |         },
  58 |         ..OrthographicProjection::default_3d()
  59 |     };
  60 |     commands.spawn((
  61 |         Camera3d::default(),
  62 |         Projection::Orthographic(projection),
  63 |         Msaa::Sample4,
  64 |         camera_transform(&rig, Vec3::new(0.0, 0.0, -config::CAMERA_LOOK_AHEAD)),
  65 |     ));
  66 | }
```

- Dòng 1–3 đưa kiểu và các module cần dùng vào phạm vi; `ScalingMode` không nằm trong nhóm prelude nên được nêu riêng.
- Dòng 5–15: `GameCameraPlugin` là kiểu đánh dấu; `impl Plugin for ...` cung cấp cách cấu hình ứng dụng. `build(&self, app: &mut App)` nhận tham chiếu chỉ đọc tới plugin và tham chiếu được sửa tới ứng dụng. Dòng 9 tạo `CameraRig` bằng mặc định nếu chưa có; 10 đăng ký tạo camera một lần; 11–12 buộc cập nhật camera sau di chuyển nhân vật và chỉ khi Playing; 13 đặt lại khi rời GameOver. Việc đăng ký không trực tiếp tạo camera ngay tại dòng đó.
- Dòng 17–27: `#[derive(Resource)]` cung cấp đặc tính cần thiết cho dữ liệu chung; các trường giữ góc, khoảng cách, độ rộng, hệ số bám, hàng xa nhất, vị trí tự cuộn và tốc độ. `pub(crate)` cho phép module khác trong cùng chương trình truy cập, không công khai ra ngoài crate. Xem [[Knowledge/Rust/derive|derive]], [[Knowledge/Rust/pub(crate)|pub(crate)]].
- Dòng 29–42: `impl Default`, `fn default() -> Self`; `Self` là chính `CameraRig`, `->` chỉ kiểu trả về. Từng trường nhận hằng số tương ứng; ban đầu tiến độ và cuộn đều 0. `{ field: value }` khởi tạo struct, dấu phẩy tách các trường.
- Dòng 44–51: đầu vào là cấu hình mượn chỉ đọc `&CameraRig` và điểm nhìn `target`; đầu ra là `Transform`. `to_radians()` đổi độ sang radian: 48° × π/180 ≈ 0,838 rad. Phép nhân ở dòng 47 kết hợp quay quanh Y, quay quanh X một góc âm, rồi tác động lên vector Z; thứ tự quay có ý nghĩa. `offset * distance` biến hướng thành độ dời; cộng target ra vị trí camera. `look_at(target, Vec3::Y)` định hướng camera về điểm nhìn với Y làm hướng lên. Xem [[Knowledge/Game-Development/Radian|radian]], [[Knowledge/Game-Development/Rotation axes|trục quay]], [[Knowledge/Bevy/Transform|Transform]], [[Knowledge/Bevy/Vec3|Vec3]].
- Dòng 53–66: system nhận `Commands` để xếp lệnh tạo đối tượng và `Res<CameraRig>` để đọc cấu hình. Projection trực giao có `FixedHorizontal` rộng `zoom_width`; chiều cao nhìn phụ thuộc tỉ lệ viewport, nên thay kích thước cửa sổ không có nghĩa giữ nguyên cả chiều rộng lẫn chiều cao. `..OrthographicProjection::default_3d()` lấy các trường chưa nêu từ giá trị mặc định. `spawn((...))` gắn camera, projection, `Msaa::Sample4` và vị trí/hướng khởi tạo lên cùng entity. `MSAA` lấy nhiều mẫu để làm mượt cạnh; không phải làm mờ toàn bộ ảnh.

### Phím chỉnh góc và độ rộng

Nguồn: `src/camera.rs`, dòng 68–109.

```rust
  68 | pub(crate) fn adjust_camera(
  69 |     keys: Res<ButtonInput<KeyCode>>,
  70 |     time: Res<Time>,
  71 |     mut rig: ResMut<CameraRig>,
  72 |     player: Single<(&Player, &Transform), Without<Camera3d>>,
  73 |     camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
  74 | ) {
  75 |     if keys.just_pressed(KeyCode::Digit1) {
  76 |         rig.pitch -= config::CAMERA_ANGLE_STEP;
  77 |     }
  78 |
  79 |     if keys.just_pressed(KeyCode::Digit2) {
  80 |         rig.pitch += config::CAMERA_ANGLE_STEP;
  81 |     }
  82 |
  83 |     if keys.just_pressed(KeyCode::Digit3) {
  84 |         rig.yaw -= config::CAMERA_ANGLE_STEP;
  85 |     }
  86 |
  87 |     if keys.just_pressed(KeyCode::Digit4) {
  88 |         rig.yaw += config::CAMERA_ANGLE_STEP;
  89 |     }
  90 |
  91 |     if keys.just_pressed(KeyCode::Digit5) {
  92 |         rig.zoom_width -= config::CAMERA_WIDTH_STEP;
  93 |     }
  94 |
  95 |     if keys.just_pressed(KeyCode::Digit6) {
  96 |         rig.zoom_width += config::CAMERA_WIDTH_STEP;
  97 |     }
  98 |
  99 |     rig.pitch = rig
 100 |         .pitch
 101 |         .clamp(config::CAMERA_MIN_PITCH, config::CAMERA_MAX_PITCH);
 102 |     rig.zoom_width = rig.zoom_width.max(config::CAMERA_MIN_WIDTH);
 103 |
 104 |     if keys.just_pressed(KeyCode::Digit0) {
 105 |         info!(
 106 |             "pitch = {}, yaw = {}, distance = {}, zoom_width = {}",
 107 |             rig.pitch, rig.yaw, rig.distance, rig.zoom_width
 108 |         );
 109 |     }
```

Dòng 69–73 khai báo dữ liệu đầu vào: phím, thời gian, cấu hình được sửa, đúng một nhân vật và đúng một camera. `Single` yêu cầu đúng một kết quả phù hợp; `With`/`Without` lọc, xem [[Knowledge/Bevy/Single|Single]], [[Knowledge/Bevy/With|With]], [[Knowledge/Bevy/Without|Without]]. Dòng 75–97: `just_pressed` chỉ bắt cạnh nhấn mới; 1/2 giảm/tăng pitch, 3/4 giảm/tăng yaw, 5/6 giảm/tăng bề rộng. Dòng 99–102: `clamp(min,max)` giới hạn pitch, `max(min)` giữ độ rộng không thấp hơn tối thiểu; yaw không bị giới hạn ở đây. Dòng 104–109: phím 0 ghi cấu hình qua `info!`, `{}` được thay theo thứ tự các giá trị. Phần áp dụng projection ở task 07; thông số sửa trong lúc chạy không ghi ngược vào config.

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
