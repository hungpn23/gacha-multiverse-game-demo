---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/config.rs"
  - "src/scene.rs"
  - ".context/Board/14 - Thêm đường ray và tàu.md"
verified_at: 2026-12-01
---

# 14 - Thêm đường ray và tàu

Thẻ gốc: [[Board/14 - Thêm đường ray và tàu|14 - Thêm đường ray và tàu]].

Mục tiêu: xem cách cùng một entity có thể vừa là tàu, vừa dùng dữ liệu va chạm của Vehicle, và cách đèn báo hoạt động theo thời gian.

## Chu kỳ tàu hiện tại

Mỗi hàng ray tự vận hành trong lúc chơi: chờ 3 giây → đèn nhấp nháy 1 giây → tàu chạy qua với tốc độ từ 40 đến dưới 44 đơn vị/giây → bắt đầu ngay 3 giây chờ của lượt tiếp theo. Không có khoảng nghỉ 2 giây bổ sung sau khi tàu chạy qua, và chu kỳ không phụ thuộc khoảng cách từ nhân vật đến hàng ray.

Khi hàng ray mới được sinh, thời gian ban đầu được chọn trong khoảng từ 0 đến dưới 3 giây. Vì vậy, lần cảnh báo đầu tiên có thể bắt đầu sau tối đa 3 giây; các lượt sau mới theo đầy đủ chu kỳ trên. Tàu đi qua 42 đơn vị, mất khoảng 0,95–1,05 giây; một chu kỳ đầy đủ vì vậy kéo dài khoảng 4,95–5,05 giây.

## Đọc code theo từng đoạn

### Dữ liệu và hằng số tàu

Nguồn: `src/scene.rs`, dòng 49–56.

```rust
  49 | #[derive(Component)]
  50 | struct Train {
  51 |     elapsed: f32,
  52 |     signal: Entity,
  53 | }
  54 |
  55 | #[derive(Component)]
  56 | struct RailSignal;
```

`Train` lưu thời gian đã trôi trong chu kỳ và ID của đèn để sửa trực tiếp; `RailSignal` đánh dấu entity đèn. Tàu còn có `Vehicle`, nên được phép kiểm tra va chạm chung ở task 13.

### Thông số

Nguồn: `src/config.rs`, dòng 41–44.

```rust
  41 | pub const TRAIN_WAIT: f32 = 3.0;
  42 | pub const TRAIN_WARNING: f32 = 1.0;
  43 | pub const TRAIN_HALF_LENGTH: f32 = 3.0;
  44 | pub const TRAIN_START_X: f32 = 18.0;
```

Chờ 3 giây, báo 1 giây, nửa chiều dài tàu 3 => cả tàu dài 6; tâm xuất phát nằm ngoài vị trí 18 thêm nửa chiều dài, tức ±21. Tốc độ cụ thể được rút trong [40,44) và gắn dấu theo hướng.

### spawn_railway: ray, đèn và tàu

Nguồn: `src/scene.rs`, dòng 586–677.

```rust
 586 | // Board 14: tracks, a flashing signal and a train share the lane's lifetime.
 587 | fn spawn_railway(
 588 |     commands: &mut Commands,
 589 |     seed: u64,
 590 |     assets: &SceneAssets,
 591 |     lane: Entity,
 592 |     z_index: i32,
 593 | ) {
 594 |     let width = (config::WORLD_MAX_X - config::WORLD_MIN_X + 1) as f32;
 595 |     let center = (config::WORLD_MIN_X + config::WORLD_MAX_X) as f32 / 2.0;
 596 |     for z in [-0.3, 0.3] {
 597 |         spawn_box(
 598 |             commands,
 599 |             lane,
 600 |             &assets.cube,
 601 |             &assets.rail_metal,
 602 |             Vec3::new(center, 0.04, z),
 603 |             Vec3::new(width, 0.08, 0.08),
 604 |         );
 605 |     }
 606 |     for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
 607 |         spawn_box(
 608 |             commands,
 609 |             lane,
 610 |             &assets.cube,
 611 |             &assets.trunk,
 612 |             Vec3::new(x as f32, 0.01, 0.0),
 613 |             Vec3::new(0.16, 0.04, 0.85),
 614 |         );
 615 |     }
 616 |
 617 |     spawn_box(
 618 |         commands,
 619 |         lane,
 620 |         &assets.cube,
 621 |         &assets.wheel,
 622 |         Vec3::new(4.0, 0.45, 0.35),
 623 |         Vec3::new(0.14, 0.9, 0.14),
 624 |     );
 625 |     let mut signal_transform = Transform::from_xyz(4.0, 1.0, 0.35);
 626 |     signal_transform.scale = Vec3::splat(0.32);
 627 |     let signal = commands.spawn((
 628 |         RailSignal,
 629 |         Mesh3d(assets.cube.clone()),
 630 |         MeshMaterial3d(assets.signal.clone()),
 631 |         signal_transform,
 632 |         Visibility::Hidden,
 633 |         ChildOf(lane),
 634 |     ));
 635 |     let signal = signal.id();
 636 |
 637 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ z_index as u64 ^ 14);
 638 |     let direction = if rng.random_range(0..2) == 0 {
 639 |         -1.0
 640 |     } else {
 641 |         1.0
 642 |     };
 643 |     let speed = direction * rng.random_range(40.0..44.0);
 644 |     let elapsed = rng.random_range(0.0..config::TRAIN_WAIT);
 645 |     let train = commands.spawn((
 646 |         Train { elapsed, signal },
 647 |         Vehicle {
 648 |             speed,
 649 |             row: z_index,
 650 |             half_length: config::TRAIN_HALF_LENGTH,
 651 |         },
 652 |         Transform::from_xyz(
 653 |             -direction * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH),
 654 |             0.0,
 655 |             0.0,
 656 |         ),
 657 |         Visibility::Hidden,
 658 |         ChildOf(lane),
 659 |     ));
 660 |     let train = train.id();
 661 |     spawn_box(
 662 |         commands,
 663 |         train,
 664 |         &assets.cube,
 665 |         &assets.vehicle_colors[0],
 666 |         Vec3::new(0.0, 0.65, 0.0),
 667 |         Vec3::new(config::TRAIN_HALF_LENGTH * 2.0, 1.2, 0.8),
 668 |     );
 669 |     spawn_box(
 670 |         commands,
 671 |         train,
 672 |         &assets.cube,
 673 |         &assets.vehicle_window,
 674 |         Vec3::new(direction * 2.2, 1.0, 0.0),
 675 |         Vec3::new(0.8, 0.35, 0.82),
 676 |     );
 677 | }
```

Dòng 594–605 tạo hai thanh kim loại nằm ở Z cục bộ -0,3 và +0,3 trải khắp bề rộng; 606–615 tạo tà vẹt gỗ theo từng cột. 617–624 tạo cột đèn. 625–635 tạo hộp đỏ, ban đầu ẩn, dưới cùng hàng và lấy ID.

Dòng 637 tạo RNG riêng có thêm XOR 14, để lựa chọn của tàu không tiêu thụ chuỗi địa hình; 638–644 chọn chiều, tốc độ và thời gian khởi tạo trong [0,3). Dòng 645–659 tạo entity có cả `Train`, `Vehicle`, transform, visibility ẩn, quan hệ con; vị trí đầu là `−direction×(18+3)`. 661–676 tạo thân dài 6 và cửa sổ. Cùng tốc độ có dấu được dùng trong tính vị trí lẫn va chạm.

### move_trains: chu kỳ chờ, nháy, chạy

Nguồn: `src/scene.rs`, dòng 679–711.

```rust
 679 | fn move_trains(
 680 |     time: Res<Time>,
 681 |     mut trains: Query<(&mut Train, &Vehicle, &mut Transform, &mut Visibility), Without<RailSignal>>,
 682 |     mut signals: Query<&mut Visibility, (With<RailSignal>, Without<Train>)>,
 683 | ) {
 684 |     for (mut train, vehicle, mut transform, mut visibility) in &mut trains {
 685 |         let warning_end = config::TRAIN_WAIT + config::TRAIN_WARNING;
 686 |         let distance = 2.0 * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH);
 687 |         let travel_duration = distance / vehicle.speed.abs();
 688 |         let cycle = warning_end + travel_duration;
 689 |         train.elapsed = (train.elapsed + time.delta_secs()).rem_euclid(cycle);
 690 |         let warning = train.elapsed >= config::TRAIN_WAIT && train.elapsed < warning_end;
 691 |         let blinking = (train.elapsed - config::TRAIN_WAIT).rem_euclid(0.4) < 0.2;
 692 |         if let Ok(mut signal) = signals.get_mut(train.signal) {
 693 |             *signal = if warning && blinking {
 694 |                 Visibility::Inherited
 695 |             } else {
 696 |                 Visibility::Hidden
 697 |             };
 698 |         }
 699 |         let moving = train.elapsed >= warning_end && train.elapsed < warning_end + travel_duration;
 700 |         *visibility = if moving {
 701 |             Visibility::Inherited
 702 |         } else {
 703 |             Visibility::Hidden
 704 |         };
 705 |         if moving {
 706 |             let direction = vehicle.speed.signum();
 707 |             let start = -direction * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH);
 708 |             transform.translation.x = start + vehicle.speed * (train.elapsed - warning_end);
 709 |         }
 710 |     }
 711 | }
```

Dòng 680–682 nhận thời gian, tàu và đèn; các bộ lọc `Without` giúp Bevy phân biệt hai truy vấn có quyền sửa visibility. Dòng 685: hết cảnh báo ở `3+1=4` giây. 686–688: tàu đi từ -21 tới +21 hoặc ngược lại, tổng 42 đơn vị; `travel_duration = 42/abs(speed)`; toàn chu kỳ là `4 + travel_duration` giây. Ví dụ tốc độ 42 => chạy 1 giây, chu kỳ 5 giây. Tàu chạy xong thì bắt đầu ngay 3 giây chờ của chu kỳ tiếp theo.

Dòng 689 cộng thời gian rồi lấy phần dư không âm theo chu kỳ. 690 chọn khoảng cảnh báo `[3,4)`. 691 chia chu kỳ nháy .4 giây: nửa đầu .2 bật, nửa sau tắt; 692–698 tìm đèn qua ID, nếu còn thì đặt visibility theo cả `warning` và `blinking`. 699–704 hiện tàu chỉ trong khoảng di chuyển. 705–709 tính X từ vị trí xuất phát cộng `speed×thời_gian_kể_từ_lúc_bắt_đầu_chạy`. Khi tàu ẩn, hàm kiểm tra va chạm bỏ qua theo visibility; đọc task 13.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]].

Tham khảo thêm: [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/rem_euclid|rem_euclid]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/13 - Va chạm xe và kết thúc lượt chơi|Task 13]] · [[Codebase/Review theo task/15 - Sinh sông và các khúc gỗ trôi|Task 15]] →
