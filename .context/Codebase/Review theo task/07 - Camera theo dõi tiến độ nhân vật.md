---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/camera.rs"
  - ".context/Board/07 - Camera theo dõi tiến độ nhân vật.md"
verified_at: 2026-12-01
---

# 07 - Camera theo dõi tiến độ nhân vật

Thẻ gốc: [[Board/07 - Camera theo dõi tiến độ nhân vật|07 - Camera theo dõi tiến độ nhân vật]].

Mục tiêu: camera theo tiến độ nhưng không đi lùi cùng nhân vật. Task 08 bổ sung tự cuộn, do đó code hiện tại là sự kết hợp cả hai cơ chế.

## Đọc code theo từng đoạn

### Cấu hình trạng thái bám

Nguồn: `src/camera.rs`, dòng 17–42.

```rust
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
```

`furthest_z` bắt đầu 0 và ghi nhớ hàng Z âm nhỏ nhất từng đạt; `scroll_z` là tiến độ mà camera đang dùng để tự cuộn; `follow_lerp` điều khiển độ mượt; `pitch`, `yaw`, `distance`, `zoom_width` điều khiển góc và khung nhìn. Đây là resource tồn tại qua nhiều lượt cập nhật, không phải biến tính lại từ đầu mỗi frame.

### adjust_camera: sau khi nhân vật đã di chuyển

Nguồn: `src/camera.rs`, dòng 68–136.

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
 110 |
 111 |     let (mut transform, mut projection) = camera.into_inner();
 112 |     let (player, player_transform) = *player;
 113 |     rig.furthest_z = rig.furthest_z.min(player.grid_position.y as f32);
 114 |     rig.scroll_z = rig.scroll_z.min(rig.furthest_z);
 115 |     rig.scroll_z -= rig.scroll_speed * time.delta_secs();
 116 |     rig.scroll_speed += config::CAMERA_SCROLL_ACCELERATION * time.delta_secs();
 117 |     let target = Vec3::new(
 118 |         player_transform
 119 |             .translation
 120 |             .x
 121 |             .clamp(config::WORLD_MIN_X as f32, config::WORLD_MAX_X as f32),
 122 |         0.0,
 123 |         rig.scroll_z - config::CAMERA_LOOK_AHEAD,
 124 |     );
 125 |     let desired = camera_transform(&rig, target);
 126 |     let follow_weight = (rig.follow_lerp * time.delta_secs()).min(1.0);
 127 |     transform.translation = transform
 128 |         .translation
 129 |         .lerp(desired.translation, follow_weight);
 130 |     transform.rotation = desired.rotation;
 131 |     if let Projection::Orthographic(orthographic) = &mut *projection {
 132 |         orthographic.scaling_mode = ScalingMode::FixedHorizontal {
 133 |             viewport_width: rig.zoom_width,
 134 |         };
 135 |     }
 136 | }
```

Chữ ký 69–74 và phím 75–109 đã được giải thích ở task 02. Dòng 111 lấy hai thành phần camera có thể sửa; 112 đọc nhân vật và transform của nó. Dòng 113: `min` lưu Z nhỏ nhất giữa kỷ lục cũ và ô nhân vật. Ví dụ từ -5 lùi về -3 vẫn giữ -5; đi tới -6 đổi thành -6. Dòng 114 bảo đảm `scroll_z` không ở sau tiến độ xa nhất; 115–116 bổ sung tự cuộn và gia tốc (task 08).

Dòng 117–124 tạo điểm đích `(x,0,scroll_z−3.5)`. X là X hiển thị của nhân vật sau khi kẹp theo biên nền chính [-12,12], không chỉ là ô nguyên; khu chơi thực tế từ -5 đến 5 được chặn bằng cây/đá như task 09. Y cố định 0; Z nhìn trước 3,5 đơn vị theo chiều âm. Dòng 125 tính transform đích, xem task 02. Dòng 126: trọng số `min(5×delta, 1)`, ví dụ delta=.016 giây cho trọng số .08. Dòng 127–129 nội suy vị trí hiện tại về vị trí đích theo trọng số mỗi lần cập nhật; đó là bám mượt theo từng bước, không phải cam kết tới đích trong đúng 0,2 giây. Dòng 130 gán góc quay đích ngay. Dòng 131–135 chỉ sửa độ rộng nếu projection là biến thể Orthographic; `if let` bóc giá trị khi khớp, không ép các biến thể khác.

## Ví dụ theo dõi khi lùi và khi tiến

Giả sử `furthest_z=-5`, `scroll_z=-5.2`. Nhân vật lùi từ hàng -5 về -3: `min(-5,-3)=-5`, rồi `min(-5.2,-5)=-5.2`, nên camera không bị kéo lùi về -3. Nếu nhân vật tiến đến -7, `furthest_z=-7`, `scroll_z=min(-5.2,-7)=-7`, rồi còn giảm thêm do tự cuộn. Đích có Z khoảng `-10.5` trước khi tính thêm bước tự cuộn; vị trí camera hiển thị nội suy về đích này, không nhảy ngay tới đó.

## Đọc thêm kiến thức liên quan

Tham khảo thêm: [[Knowledge/Rust/if let|if let]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Quat|Quat]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/06 - Chặn ô có cây đá và giới hạn phía sau|Task 06]] · [[Codebase/Review theo task/08 - Camera tự tiến và thua khi bị bỏ lại|Task 08]] →
