---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/camera.rs"
  - ".context/Board/07 - Camera theo dõi tiến độ nhân vật.md"
verified_at: 2026-12-02
---

# 07 - Camera theo dõi tiến độ nhân vật

Thẻ gốc: [[Board/07 - Camera theo dõi tiến độ nhân vật|07 - Camera theo dõi tiến độ nhân vật]].

Mục tiêu: camera theo tiến độ nhưng không đi lùi cùng nhân vật. Task 08 bổ sung tự cuộn, do đó code hiện tại là sự kết hợp cả hai cơ chế.

## Đọc code theo từng đoạn

### Cấu hình trạng thái bám

Nguồn: `src/camera.rs`, dòng 19–36.

```rust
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

`furthest_player_row_z` bắt đầu 0 và ghi nhớ hàng Z âm nhỏ nhất từng đạt; `scroll_anchor_z` là tiến độ camera dùng để tự cuộn; `follow_lerp_speed` điều khiển độ mượt và `auto_scroll_speed` là tốc độ tự cuộn. Góc và vùng nhìn lấy trực tiếp từ cấu hình, xem task 02.

### adjust_camera: sau khi nhân vật đã di chuyển

Nguồn: `src/camera.rs`, dòng 38–67.

```rust
  38 | pub(crate) fn adjust_camera(
  39 |     time: Res<Time>,
  40 |     mut rig: ResMut<CameraRig>,
  41 |     player: Single<(&Player, &Transform), Without<Camera3d>>,
  42 |     camera: Single<&mut Transform, With<Camera3d>>,
  43 | ) {
  44 |     let mut transform = camera.into_inner();
  45 |     let (player, player_transform) = *player;
  46 |
  47 |     rig.furthest_player_row_z = rig.furthest_player_row_z.min(player.grid_position.y as f32);
  48 |     rig.scroll_anchor_z = rig.scroll_anchor_z.min(rig.furthest_player_row_z);
  49 |     rig.scroll_anchor_z -= rig.auto_scroll_speed * time.delta_secs();
  50 |     rig.auto_scroll_speed += config::CAMERA_SCROLL_ACCELERATION * time.delta_secs();
  51 |
  52 |     let target = Vec3::new(
  53 |         player_transform
  54 |             .translation
  55 |             .x
  56 |             .clamp(config::WORLD_MIN_X as f32, config::WORLD_MAX_X as f32),
  57 |         0.0,
  58 |         rig.scroll_anchor_z - config::CAMERA_LOOK_AHEAD,
  59 |     );
  60 |     let desired = camera_transform(target);
  61 |     let follow_weight = (rig.follow_lerp_speed * time.delta_secs()).min(1.0);
  62 |
  63 |     transform.translation = transform
  64 |         .translation
  65 |         .lerp(desired.translation, follow_weight);
  66 |     transform.rotation = desired.rotation;
  67 | }
```

Dòng 39–45 nhận thời gian, trạng thái camera, nhân vật và vị trí camera. Dòng 47 lưu Z nhỏ nhất giữa kỷ lục cũ và ô nhân vật; dòng 48 bảo đảm vị trí tự cuộn không ở sau tiến độ xa nhất. Dòng 49–50 bổ sung tự cuộn và gia tốc (task 08).

Dòng 52–59 tạo điểm đích `(x,0,scroll_anchor_z−3.5)`. X là X hiển thị của nhân vật sau khi kẹp theo biên nền chính [-12,12]; khu chơi thực tế từ -5 đến 5 được chặn bằng cây/đá như task 09. Dòng 60 tính vị trí và hướng đích, xem task 02. Dòng 61: trọng số `min(5×delta, 1)`, ví dụ delta=.016 giây cho trọng số .08. Dòng 63–65 nội suy vị trí hiện tại về vị trí đích theo trọng số mỗi lần cập nhật; đó là bám mượt theo từng bước, không phải cam kết tới đích trong đúng 0,2 giây. Dòng 66 gán góc quay đích ngay.

## Ví dụ theo dõi khi lùi và khi tiến

Giả sử `furthest_player_row_z=-5`, `scroll_anchor_z=-5.2`. Nhân vật lùi từ hàng -5 về -3: `min(-5,-3)=-5`, rồi `min(-5.2,-5)=-5.2`, nên camera không bị kéo lùi về -3. Nếu nhân vật tiến đến -7, `furthest_player_row_z=-7`, `scroll_anchor_z=min(-5.2,-7)=-7`, rồi còn giảm thêm do tự cuộn. Đích có Z khoảng `-10.5` trước khi tính thêm bước tự cuộn; vị trí camera hiển thị nội suy về đích này, không nhảy ngay tới đó.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Quat|Quat]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-02; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/06 - Chặn ô có cây đá và giới hạn phía sau|Task 06]] · [[Codebase/Review theo task/08 - Camera tự tiến và thua khi bị bỏ lại|Task 08]] →
