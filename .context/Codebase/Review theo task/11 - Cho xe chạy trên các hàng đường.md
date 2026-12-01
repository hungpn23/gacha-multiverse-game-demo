---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/config.rs"
  - "src/scene.rs"
  - ".context/Board/11 - Cho xe chạy trên các hàng đường.md"
verified_at: 2026-12-01
---

# 11 - Cho xe chạy trên các hàng đường

Thẻ gốc: [[Board/11 - Cho xe chạy trên các hàng đường|11 - Cho xe chạy trên các hàng đường]].

Mục tiêu: đọc cách tạo các xe đều khoảng cách, chọn hướng, tốc độ và quay vòng; xử lý va chạm được giải thích riêng ở task 13.

## Đọc code theo từng đoạn

### Vehicle và thông số

Nguồn: `src/scene.rs`, dòng 42–47.

```rust
  42 | #[derive(Component)]
  43 | struct Vehicle {
  44 |     speed: f32,
  45 |     row_index: i32,
  46 |     half_length: f32,
  47 | }
```

`Vehicle` giữ tốc độ có dấu, chỉ số hàng và nửa chiều dài theo trục X. Component này dùng chung cho cả xe thường lẫn tàu; xe có `Train` được tách ra bằng bộ lọc trong `move_vehicles`. `half_length` là số phục vụ phép kiểm tra va chạm, không phải kích thước được tự động đọc lại từ mesh.

### Thông số lưu lượng

Nguồn: `src/config.rs`, dòng 35–40.

```rust
  35 | pub const TRAFFIC_WRAP_X: f32 = 24.0;
  36 | pub const TRAFFIC_BASE_COUNT: i32 = 6;
  37 | pub const TRAFFIC_EXTRA_COUNT: i32 = 2;
  38 | pub const TRAFFIC_MIN_SPEED: f32 = 1.5;
  39 | pub const TRAFFIC_MAX_SPEED: f32 = 3.0;
  40 | pub const TRAFFIC_DIFFICULTY_SPEED_FACTOR: f32 = 0.8;
```

Phạm vi quay vòng là [-24,24), dài 48. Số xe ban đầu 6, tăng tối đa thêm 2 theo độ khó; tốc độ cơ sở được rút trong khoảng [1,5;3,0) và có thể nhân thêm tới 1,8. Dấu âm/dương của tốc độ quyết định chiều chạy.

### spawn_traffic: chọn làn và ghép xe

Nguồn: `src/scene.rs`, dòng 582–652.

```rust
 582 | // Board 11: use a separate seed per road so traffic does not change later terrain.
 583 | fn spawn_traffic(
 584 |     commands: &mut Commands,
 585 |     seed: u64,
 586 |     assets: &SceneAssets,
 587 |     lane: Entity,
 588 |     row_index: i32,
 589 |     difficulty: f32,
 590 | ) {
 591 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ (row_index as u64));
 592 |
 593 |     let direction = if rng.random_range(0..2) == 0 {
 594 |         -1.0
 595 |     } else {
 596 |         1.0
 597 |     };
 598 |
 599 |     let speed_multiplier = 1.0 + difficulty * config::TRAFFIC_DIFFICULTY_SPEED_FACTOR;
 600 |     let speed = rng.random_range(config::TRAFFIC_MIN_SPEED..config::TRAFFIC_MAX_SPEED);
 601 |     let speed = direction * speed * speed_multiplier;
 602 |     let extra_count = difficulty * config::TRAFFIC_EXTRA_COUNT as f32;
 603 |     let count = config::TRAFFIC_BASE_COUNT + extra_count.round() as i32;
 604 |     let spacing = 2.0 * config::TRAFFIC_WRAP_X / count as f32;
 605 |     let phase = rng.random_range(0.0..spacing);
 606 |
 607 |     for index in 0..count {
 608 |         let is_truck = index % 3 == 0;
 609 |         let length = if is_truck { 2.4 } else { 1.3 };
 610 |         let x = -config::TRAFFIC_WRAP_X + phase + index as f32 * spacing;
 611 |         let vehicle = commands.spawn((
 612 |             Vehicle {
 613 |                 speed,
 614 |                 row_index,
 615 |                 half_length: length / 2.0,
 616 |             },
 617 |             Transform::from_xyz(x, 0.0, 0.0),
 618 |             Visibility::default(),
 619 |             ChildOf(lane),
 620 |         ));
 621 |         let vehicle = vehicle.id();
 622 |         let color = rng.random_range(0..assets.vehicle_colors.len());
 623 |
 624 |         spawn_box(
 625 |             commands,
 626 |             vehicle,
 627 |             &assets.cube,
 628 |             &assets.vehicle_colors[color],
 629 |             Vec3::new(0.0, 0.36, 0.0),
 630 |             Vec3::new(length, 0.45, 0.72),
 631 |         );
 632 |         spawn_box(
 633 |             commands,
 634 |             vehicle,
 635 |             &assets.cube,
 636 |             &assets.vehicle_window,
 637 |             Vec3::new(direction * length * 0.2, 0.68, 0.0),
 638 |             Vec3::new(0.65, 0.28, 0.65),
 639 |         );
 640 |
 641 |         for x in [-length * 0.32, length * 0.32] {
 642 |             spawn_box(
 643 |                 commands,
 644 |                 vehicle,
 645 |                 &assets.cube,
 646 |                 &assets.wheel,
 647 |                 Vec3::new(x, 0.18, 0.0),
 648 |                 Vec3::new(0.28, 0.3, 0.84),
 649 |             );
 650 |         }
 651 |     }
 652 | }
```

- Dòng 591: tạo RNG riêng từ `seed ^ (row_index as u64)`; `^` là XOR bit, không phải lũy thừa. Chuyển hàng âm sang `u64` là phép chuyển kiểu số nguyên của Rust; đừng đọc nó như giá trị tuyệt đối. Tách RNG để rút thông số xe không làm thay đổi chuỗi rút địa hình chính.
- Dòng 593–601: chọn hướng -1 hoặc 1; rút tốc độ, nhân với hướng và hệ số `1 + difficulty × 0,8`. Mọi xe của một hàng dùng cùng tốc độ và hướng.
- Dòng 602–605: `count = 6 + round(difficulty × 2)`; `spacing = 48/count`; `phase` ngẫu nhiên từ 0 đến dưới spacing. Ví dụ ở đầu game 6 xe cách nhau 8 đơn vị theo tâm, ở độ khó tối đa 8 xe cách 6 đơn vị theo tâm.
- Dòng 607–621: lặp index từ 0 tới `count−1`; mỗi index chia hết cho 3 là xe tải dài 2,4, còn lại xe dài 1,3. Tâm X = `−24 + phase + index×spacing`; nửa chiều dài bằng `length/2`. Tạo entity cha cho xe dưới hàng, có transform và visibility.
- Dòng 622–639 chọn một trong ba màu và tạo thân cùng cửa sổ; vị trí cửa sổ phụ thuộc chiều, `direction×length×.2`. Dòng 641–649 tạo hai hộp bánh tại `±.32×length`. Vì các xe cùng làn có cùng tốc độ và tâm ban đầu đều nhau, khoảng cách tâm được giữ khi quay vòng; khoảng cách mép phụ thuộc kích thước xe.

### move_vehicles: chuyển động và quay vòng

Nguồn: `src/scene.rs`, dòng 803–812.

```rust
 803 | fn move_vehicles(time: Res<Time>, mut vehicles: Query<(&Vehicle, &mut Transform), Without<Train>>) {
 804 |     let width = config::TRAFFIC_WRAP_X * 2.0;
 805 |
 806 |     for (vehicle, mut transform) in &mut vehicles {
 807 |         let x = transform.translation.x + vehicle.speed * time.delta_secs();
 808 |
 809 |         transform.translation.x =
 810 |             (x + config::TRAFFIC_WRAP_X).rem_euclid(width) - config::TRAFFIC_WRAP_X;
 811 |     }
 812 | }
```

`Query<(&Vehicle,&mut Transform), Without<Train>>` chọn các xe thường, loại tàu ra; `&Vehicle` chỉ đọc còn transform có thể sửa. `width=48`; mỗi bước tính `x = old_x + speed×delta_seconds`. Sau đó `(x+24).rem_euclid(48)−24` đưa tâm vào [-24,24), kể cả khi X âm hoặc bước vượt biên nhiều lần. Ví dụ x=24,2 thành -23,8. `rem_euclid` khác phép dư `%` ở cách xử lý dấu khi số đầu vào âm. Chuyển vị phụ thuộc thời gian, không phải một đơn vị mỗi frame.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]].

Tham khảo thêm: [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/rem_euclid|rem_euclid]], [[Knowledge/Rust/as|as]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/10 - Sinh hàng đường xen kẽ cỏ|Task 10]] · [[Codebase/Review theo task/12 - Tính và hiển thị điểm tiến xa|Task 12]] →
