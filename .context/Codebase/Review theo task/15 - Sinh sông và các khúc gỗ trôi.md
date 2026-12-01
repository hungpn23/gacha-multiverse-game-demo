---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/config.rs"
  - "src/scene.rs"
  - ".context/Board/15 - Sinh sông và các khúc gỗ trôi.md"
verified_at: 2026-12-01
---

# 15 - Sinh sông và các khúc gỗ trôi

Thẻ gốc: [[Board/15 - Sinh sông và các khúc gỗ trôi|15 - Sinh sông và các khúc gỗ trôi]].

Mục tiêu: hiểu hình hàng sông và gỗ trôi. Phần kiểm tra đứng trên gỗ và rơi nước thuộc task 16.

## Đọc code theo từng đoạn

### Dữ liệu và thông số gỗ

Nguồn: `src/scene.rs`, dòng 22–29.

```rust
  22 | #[derive(Component)]
  23 | struct River;
  24 |
  25 | #[derive(Component)]
  26 | struct Log {
  27 |     speed: f32,
  28 |     row: i32,
  29 | }
```

`River` đánh dấu hàng nước; `Log` lưu tốc độ có dấu và số hàng. `Log` gắn trực tiếp lên entity hộp gỗ thay vì dùng một cha xe kèm nhiều hộp con.

### Khoảng quay vòng

Nguồn: `src/config.rs`, dòng 45–46.

```rust
  45 | pub const LOG_WRAP_X: f32 = 24.0;
  46 | pub const LOG_SPACING: f32 = 8.0;
```

Gỗ quay trong khoảng [-24,24), chu vi 48; tâm các gỗ cách nhau 8 đơn vị, tính ra 48/8=6 khúc trên mỗi hàng.

### spawn_logs

Nguồn: `src/scene.rs`, dòng 793–830.

```rust
 793 | // Board 15: logs in the same river row share a direction and speed.
 794 | fn spawn_logs(
 795 |     commands: &mut Commands,
 796 |     seed: u64,
 797 |     assets: &SceneAssets,
 798 |     lane: Entity,
 799 |     z_index: i32,
 800 | ) {
 801 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ z_index as u64 ^ 15);
 802 |
 803 |     let direction = if rng.random_range(0..2) == 0 {
 804 |         -1.0
 805 |     } else {
 806 |         1.0
 807 |     };
 808 |
 809 |     let speed = direction * rng.random_range(0.8..1.5);
 810 |     let phase = rng.random_range(0.0..config::LOG_SPACING);
 811 |     let count = (2.0 * config::LOG_WRAP_X / config::LOG_SPACING) as i32;
 812 |
 813 |     for index in 0..count {
 814 |         let x = -config::LOG_WRAP_X + phase + index as f32 * config::LOG_SPACING;
 815 |         let length = rng.random_range(2.4..4.0);
 816 |         let mut transform = Transform::from_xyz(x, 0.18, 0.0);
 817 |
 818 |         transform.scale = Vec3::new(length, 0.36, 0.8);
 819 |         commands.spawn((
 820 |             Log {
 821 |                 speed,
 822 |                 row: z_index,
 823 |             },
 824 |             Mesh3d(assets.cube.clone()),
 825 |             MeshMaterial3d(assets.trunk.clone()),
 826 |             transform,
 827 |             ChildOf(lane),
 828 |         ));
 829 |     }
 830 | }
```

Dòng 801 khởi tạo RNG riêng với seed, hàng và XOR 15; 803–809 chọn một hướng và tốc độ cơ sở [0,8;1,5), mọi khúc của hàng dùng cùng tốc độ. 810–811 chọn pha ngẫu nhiên dưới 8 và tính số gỗ. 813–815 lần lượt đặt tâm `−24 + phase + index×8` và rút chiều dài trong [2,4;4,0). 816–818 đặt tâm Y=.18, scale `(length,.36,.8)`; mặt trên của hộp ở .18+.36/2=.36. 819–828 tạo entity có Log, mesh, vật liệu gỗ, transform và quan hệ con với hàng. Chiều dài mỗi khúc có thể khác nhau dù tốc độ chung.

### move_logs

Nguồn: `src/scene.rs`, dòng 832–840.

```rust
 832 | fn move_logs(time: Res<Time>, mut logs: Query<(&Log, &mut Transform)>) {
 833 |     let width = config::LOG_WRAP_X * 2.0;
 834 |
 835 |     for (log, mut transform) in &mut logs {
 836 |         let x = transform.translation.x + log.speed * time.delta_secs();
 837 |
 838 |         transform.translation.x = (x + config::LOG_WRAP_X).rem_euclid(width) - config::LOG_WRAP_X;
 839 |     }
 840 | }
```

Mỗi lần cập nhật: `x_mới = x_cũ + speed×delta_seconds`, sau đó `(x_mới+24).rem_euclid(48)−24` để quay vòng. Phép quay vòng áp dụng cho tâm khúc gỗ; kiểm tra nhân vật cưỡi xử lý riêng sau đó.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]].

Tham khảo thêm: [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/rem_euclid|rem_euclid]], [[Knowledge/Bevy/IVec2|IVec2]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/14 - Thêm đường ray và tàu|Task 14]] · [[Codebase/Review theo task/16 - Đứng trên gỗ và rơi xuống nước|Task 16]] →
