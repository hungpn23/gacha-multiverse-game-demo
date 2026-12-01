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
  45 |     row: i32,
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
  40 | pub const TRAFFIC_SPEED_BOOST: f32 = 0.8;
```

Phạm vi quay vòng là [-24,24), dài 48. Số xe ban đầu 6, tăng tối đa thêm 2 theo độ khó; tốc độ cơ sở được rút trong khoảng [1,5;3,0) và có thể nhân thêm tới 1,8. Dấu âm/dương của tốc độ quyết định chiều chạy.

### spawn_traffic: chọn làn và ghép xe

Nguồn: `src/scene.rs`, dòng 568–638.

```rust
 568 | // Board 11: use a separate seed per road so traffic does not change later terrain.
 569 | fn spawn_traffic(
 570 |     commands: &mut Commands,
 571 |     seed: u64,
 572 |     assets: &SceneAssets,
 573 |     lane: Entity,
 574 |     z_index: i32,
 575 |     difficulty: f32,
 576 | ) {
 577 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ (z_index as u64));
 578 |
 579 |     let direction = if rng.random_range(0..2) == 0 {
 580 |         -1.0
 581 |     } else {
 582 |         1.0
 583 |     };
 584 |
 585 |     let speed_multiplier = 1.0 + difficulty * config::TRAFFIC_SPEED_BOOST;
 586 |     let speed = rng.random_range(config::TRAFFIC_MIN_SPEED..config::TRAFFIC_MAX_SPEED);
 587 |     let speed = direction * speed * speed_multiplier;
 588 |     let extra_count = difficulty * config::TRAFFIC_EXTRA_COUNT as f32;
 589 |     let count = config::TRAFFIC_BASE_COUNT + extra_count.round() as i32;
 590 |     let spacing = 2.0 * config::TRAFFIC_WRAP_X / count as f32;
 591 |     let phase = rng.random_range(0.0..spacing);
 592 |
 593 |     for index in 0..count {
 594 |         let is_truck = index % 3 == 0;
 595 |         let length = if is_truck { 2.4 } else { 1.3 };
 596 |         let x = -config::TRAFFIC_WRAP_X + phase + index as f32 * spacing;
 597 |         let vehicle = commands.spawn((
 598 |             Vehicle {
 599 |                 speed,
 600 |                 row: z_index,
 601 |                 half_length: length / 2.0,
 602 |             },
 603 |             Transform::from_xyz(x, 0.0, 0.0),
 604 |             Visibility::default(),
 605 |             ChildOf(lane),
 606 |         ));
 607 |         let vehicle = vehicle.id();
 608 |         let color = rng.random_range(0..assets.vehicle_colors.len());
 609 |
 610 |         spawn_box(
 611 |             commands,
 612 |             vehicle,
 613 |             &assets.cube,
 614 |             &assets.vehicle_colors[color],
 615 |             Vec3::new(0.0, 0.36, 0.0),
 616 |             Vec3::new(length, 0.45, 0.72),
 617 |         );
 618 |         spawn_box(
 619 |             commands,
 620 |             vehicle,
 621 |             &assets.cube,
 622 |             &assets.vehicle_window,
 623 |             Vec3::new(direction * length * 0.2, 0.68, 0.0),
 624 |             Vec3::new(0.65, 0.28, 0.65),
 625 |         );
 626 |
 627 |         for x in [-length * 0.32, length * 0.32] {
 628 |             spawn_box(
 629 |                 commands,
 630 |                 vehicle,
 631 |                 &assets.cube,
 632 |                 &assets.wheel,
 633 |                 Vec3::new(x, 0.18, 0.0),
 634 |                 Vec3::new(0.28, 0.3, 0.84),
 635 |             );
 636 |         }
 637 |     }
 638 | }
```

- Dòng 577: tạo RNG riêng từ `seed ^ (z_index as u64)`; `^` là XOR bit, không phải lũy thừa. Chuyển hàng âm sang `u64` là phép chuyển kiểu số nguyên của Rust; đừng đọc nó như giá trị tuyệt đối. Tách RNG để rút thông số xe không làm thay đổi chuỗi rút địa hình chính.
- Dòng 579–587: chọn hướng -1 hoặc 1; rút tốc độ, nhân với hướng và hệ số `1 + difficulty × 0,8`. Mọi xe của một hàng dùng cùng tốc độ và hướng.
- Dòng 588–591: `count = 6 + round(difficulty × 2)`; `spacing = 48/count`; `phase` ngẫu nhiên từ 0 đến dưới spacing. Ví dụ ở đầu game 6 xe cách nhau 8 đơn vị theo tâm, ở độ khó tối đa 8 xe cách 6 đơn vị theo tâm.
- Dòng 593–607: lặp index từ 0 tới `count−1`; mỗi index chia hết cho 3 là xe tải dài 2,4, còn lại xe dài 1,3. Tâm X = `−24 + phase + index×spacing`; nửa chiều dài bằng `length/2`. Tạo entity cha cho xe dưới hàng, có transform và visibility.
- Dòng 608–625 chọn một trong ba màu và tạo thân cùng cửa sổ; vị trí cửa sổ phụ thuộc chiều, `direction×length×.2`. Dòng 627–635 tạo hai hộp bánh tại `±.32×length`. Vì các xe cùng làn có cùng tốc độ và tâm ban đầu đều nhau, khoảng cách tâm được giữ khi quay vòng; khoảng cách mép phụ thuộc kích thước xe.

### move_vehicles: chuyển động và quay vòng

Nguồn: `src/scene.rs`, dòng 782–791.

```rust
 782 | fn move_vehicles(time: Res<Time>, mut vehicles: Query<(&Vehicle, &mut Transform), Without<Train>>) {
 783 |     let width = config::TRAFFIC_WRAP_X * 2.0;
 784 |
 785 |     for (vehicle, mut transform) in &mut vehicles {
 786 |         let x = transform.translation.x + vehicle.speed * time.delta_secs();
 787 |
 788 |         transform.translation.x =
 789 |             (x + config::TRAFFIC_WRAP_X).rem_euclid(width) - config::TRAFFIC_WRAP_X;
 790 |     }
 791 | }
```

`Query<(&Vehicle,&mut Transform), Without<Train>>` chọn các xe thường, loại tàu ra; `&Vehicle` chỉ đọc còn transform có thể sửa. `width=48`; mỗi bước tính `x = old_x + speed×delta_seconds`. Sau đó `(x+24).rem_euclid(48)−24` đưa tâm vào [-24,24), kể cả khi X âm hoặc bước vượt biên nhiều lần. Ví dụ x=24,2 thành -23,8. `rem_euclid` khác phép dư `%` ở cách xử lý dấu khi số đầu vào âm. Chuyển vị phụ thuộc thời gian, không phải một đơn vị mỗi frame.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]].

Tham khảo thêm: [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/rem_euclid|rem_euclid]], [[Knowledge/Rust/as|as]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/10 - Sinh hàng đường xen kẽ cỏ|Task 10]] · [[Codebase/Review theo task/12 - Tính và hiển thị điểm tiến xa|Task 12]] →
