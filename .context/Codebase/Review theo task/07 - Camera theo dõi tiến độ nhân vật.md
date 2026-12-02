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

Nguồn: `src/camera.rs`, dòng 19–44.

```rust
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

`furthest_player_row_z` bắt đầu 0 và ghi nhớ hàng Z âm nhỏ nhất từng đạt; `scroll_anchor_z` là tiến độ mà camera đang dùng để tự cuộn; `follow_lerp_speed` điều khiển độ mượt; `pitch`, `yaw`, `distance`, `zoom_width` điều khiển góc và khung nhìn. Đây là resource tồn tại qua nhiều lượt cập nhật, không phải biến tính lại từ đầu mỗi frame.

### adjust_camera: sau khi nhân vật đã di chuyển

Nguồn: `src/camera.rs`, dòng 46–118.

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
  88 |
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

Chữ ký 47–52 và phím 53–87 đã được giải thích ở task 02. Dòng 89 lấy hai thành phần camera có thể sửa; 90 đọc nhân vật và transform của nó. Dòng 92: `min` lưu Z nhỏ nhất giữa kỷ lục cũ và ô nhân vật. Ví dụ từ -5 lùi về -3 vẫn giữ -5; đi tới -6 đổi thành -6. Dòng 93 bảo đảm `scroll_anchor_z` không ở sau tiến độ xa nhất; 94–95 bổ sung tự cuộn và gia tốc (task 08).

Dòng 97–104 tạo điểm đích `(x,0,scroll_anchor_z−3.5)`. X là X hiển thị của nhân vật sau khi kẹp theo biên nền chính [-12,12], không chỉ là ô nguyên; khu chơi thực tế từ -5 đến 5 được chặn bằng cây/đá như task 09. Y cố định 0; Z nhìn trước 3,5 đơn vị theo chiều âm. Dòng 105 tính transform đích, xem task 02. Dòng 106: trọng số `min(5×delta, 1)`, ví dụ delta=.016 giây cho trọng số .08. Dòng 108–110 nội suy vị trí hiện tại về vị trí đích theo trọng số mỗi lần cập nhật; đó là bám mượt theo từng bước, không phải cam kết tới đích trong đúng 0,2 giây. Dòng 111 gán góc quay đích ngay. Dòng 113–117 chỉ sửa độ rộng nếu projection là biến thể Orthographic; `if let` bóc giá trị khi khớp, không ép các biến thể khác.

## Ví dụ theo dõi khi lùi và khi tiến

Giả sử `furthest_player_row_z=-5`, `scroll_anchor_z=-5.2`. Nhân vật lùi từ hàng -5 về -3: `min(-5,-3)=-5`, rồi `min(-5.2,-5)=-5.2`, nên camera không bị kéo lùi về -3. Nếu nhân vật tiến đến -7, `furthest_player_row_z=-7`, `scroll_anchor_z=min(-5.2,-7)=-7`, rồi còn giảm thêm do tự cuộn. Đích có Z khoảng `-10.5` trước khi tính thêm bước tự cuộn; vị trí camera hiển thị nội suy về đích này, không nhảy ngay tới đó.

## Đọc thêm kiến thức liên quan

Tham khảo thêm: [[Knowledge/Rust/if let|if let]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Quat|Quat]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/06 - Chặn ô có cây đá và giới hạn phía sau|Task 06]] · [[Codebase/Review theo task/08 - Camera tự tiến và thua khi bị bỏ lại|Task 08]] →
