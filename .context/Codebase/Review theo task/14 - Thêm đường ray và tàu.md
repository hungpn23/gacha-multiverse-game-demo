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

Nguồn: `src/scene.rs`, dòng 640–739.

```rust
 640 | // Board 14: tracks, a flashing signal and a train share the lane's lifetime.
 641 | fn spawn_railway(
 642 |     commands: &mut Commands,
 643 |     seed: u64,
 644 |     assets: &SceneAssets,
 645 |     lane: Entity,
 646 |     z_index: i32,
 647 | ) {
 648 |     let width = (config::WORLD_MAX_X - config::WORLD_MIN_X + 1) as f32;
 649 |     let center = (config::WORLD_MIN_X + config::WORLD_MAX_X) as f32 / 2.0;
 650 |
 651 |     for z in [-0.3, 0.3] {
 652 |         spawn_box(
 653 |             commands,
 654 |             lane,
 655 |             &assets.cube,
 656 |             &assets.rail_metal,
 657 |             Vec3::new(center, 0.04, z),
 658 |             Vec3::new(width, 0.08, 0.08),
 659 |         );
 660 |     }
 661 |
 662 |     for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
 663 |         spawn_box(
 664 |             commands,
 665 |             lane,
 666 |             &assets.cube,
 667 |             &assets.trunk,
 668 |             Vec3::new(x as f32, 0.01, 0.0),
 669 |             Vec3::new(0.16, 0.04, 0.85),
 670 |         );
 671 |     }
 672 |
 673 |     spawn_box(
 674 |         commands,
 675 |         lane,
 676 |         &assets.cube,
 677 |         &assets.wheel,
 678 |         Vec3::new(4.0, 0.45, 0.35),
 679 |         Vec3::new(0.14, 0.9, 0.14),
 680 |     );
 681 |
 682 |     let mut signal_transform = Transform::from_xyz(4.0, 1.0, 0.35);
 683 |
 684 |     signal_transform.scale = Vec3::splat(0.32);
 685 |
 686 |     let signal = commands.spawn((
 687 |         RailSignal,
 688 |         Mesh3d(assets.cube.clone()),
 689 |         MeshMaterial3d(assets.signal.clone()),
 690 |         signal_transform,
 691 |         Visibility::Hidden,
 692 |         ChildOf(lane),
 693 |     ));
 694 |     let signal = signal.id();
 695 |
 696 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ z_index as u64 ^ 14);
 697 |
 698 |     let direction = if rng.random_range(0..2) == 0 {
 699 |         -1.0
 700 |     } else {
 701 |         1.0
 702 |     };
 703 |
 704 |     let speed = direction * rng.random_range(40.0..44.0);
 705 |     let elapsed = rng.random_range(0.0..config::TRAIN_WAIT);
 706 |     let train = commands.spawn((
 707 |         Train { elapsed, signal },
 708 |         Vehicle {
 709 |             speed,
 710 |             row: z_index,
 711 |             half_length: config::TRAIN_HALF_LENGTH,
 712 |         },
 713 |         Transform::from_xyz(
 714 |             -direction * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH),
 715 |             0.0,
 716 |             0.0,
 717 |         ),
 718 |         Visibility::Hidden,
 719 |         ChildOf(lane),
 720 |     ));
 721 |     let train = train.id();
 722 |
 723 |     spawn_box(
 724 |         commands,
 725 |         train,
 726 |         &assets.cube,
 727 |         &assets.vehicle_colors[0],
 728 |         Vec3::new(0.0, 0.65, 0.0),
 729 |         Vec3::new(config::TRAIN_HALF_LENGTH * 2.0, 1.2, 0.8),
 730 |     );
 731 |     spawn_box(
 732 |         commands,
 733 |         train,
 734 |         &assets.cube,
 735 |         &assets.vehicle_window,
 736 |         Vec3::new(direction * 2.2, 1.0, 0.0),
 737 |         Vec3::new(0.8, 0.35, 0.82),
 738 |     );
 739 | }
```

Dòng 648–660 tạo hai thanh kim loại nằm ở Z cục bộ -0,3 và +0,3 trải khắp bề rộng; 662–671 tạo tà vẹt gỗ theo từng cột. 673–680 tạo cột đèn. 682–694 tạo hộp đỏ, ban đầu ẩn, dưới cùng hàng và lấy ID.

Dòng 696 tạo RNG riêng có thêm XOR 14, để lựa chọn của tàu không tiêu thụ chuỗi địa hình; 698–705 chọn chiều, tốc độ và thời gian khởi tạo trong [0,3). Dòng 706–720 tạo entity có cả `Train`, `Vehicle`, transform, visibility ẩn, quan hệ con; vị trí đầu là `−direction×(18+3)`. 723–738 tạo thân dài 6 và cửa sổ. Cùng tốc độ có dấu được dùng trong tính vị trí lẫn va chạm.

### move_trains: chu kỳ chờ, nháy, chạy

Nguồn: `src/scene.rs`, dòng 741–780.

```rust
 741 | fn move_trains(
 742 |     time: Res<Time>,
 743 |     mut trains: Query<(&mut Train, &Vehicle, &mut Transform, &mut Visibility), Without<RailSignal>>,
 744 |     mut signals: Query<&mut Visibility, (With<RailSignal>, Without<Train>)>,
 745 | ) {
 746 |     for (mut train, vehicle, mut transform, mut visibility) in &mut trains {
 747 |         let warning_end = config::TRAIN_WAIT + config::TRAIN_WARNING;
 748 |         let distance = 2.0 * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH);
 749 |         let travel_duration = distance / vehicle.speed.abs();
 750 |         let cycle = warning_end + travel_duration;
 751 |
 752 |         train.elapsed = (train.elapsed + time.delta_secs()).rem_euclid(cycle);
 753 |
 754 |         let warning = train.elapsed >= config::TRAIN_WAIT && train.elapsed < warning_end;
 755 |         let blinking = (train.elapsed - config::TRAIN_WAIT).rem_euclid(0.4) < 0.2;
 756 |
 757 |         if let Ok(mut signal) = signals.get_mut(train.signal) {
 758 |             *signal = if warning && blinking {
 759 |                 Visibility::Inherited
 760 |             } else {
 761 |                 Visibility::Hidden
 762 |             };
 763 |         }
 764 |
 765 |         let moving = train.elapsed >= warning_end && train.elapsed < warning_end + travel_duration;
 766 |
 767 |         *visibility = if moving {
 768 |             Visibility::Inherited
 769 |         } else {
 770 |             Visibility::Hidden
 771 |         };
 772 |
 773 |         if moving {
 774 |             let direction = vehicle.speed.signum();
 775 |             let start = -direction * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH);
 776 |
 777 |             transform.translation.x = start + vehicle.speed * (train.elapsed - warning_end);
 778 |         }
 779 |     }
 780 | }
```

Dòng 742–744 nhận thời gian, tàu và đèn; các bộ lọc `Without` giúp Bevy phân biệt hai truy vấn có quyền sửa visibility. Dòng 747: hết cảnh báo ở `3+1=4` giây. 748–750: tàu đi từ -21 tới +21 hoặc ngược lại, tổng 42 đơn vị; `travel_duration = 42/abs(speed)`; toàn chu kỳ là `4 + travel_duration` giây. Ví dụ tốc độ 42 => chạy 1 giây, chu kỳ 5 giây. Tàu chạy xong thì bắt đầu ngay 3 giây chờ của chu kỳ tiếp theo.

Dòng 752 cộng thời gian rồi lấy phần dư không âm theo chu kỳ. 754 chọn khoảng cảnh báo `[3,4)`. 755 chia chu kỳ nháy .4 giây: nửa đầu .2 bật, nửa sau tắt; 757–763 tìm đèn qua ID, nếu còn thì đặt visibility theo cả `warning` và `blinking`. 765–771 hiện tàu chỉ trong khoảng di chuyển. 773–778 tính X từ vị trí xuất phát cộng `speed×thời_gian_kể_từ_lúc_bắt_đầu_chạy`. Khi tàu ẩn, hàm kiểm tra va chạm bỏ qua theo visibility; đọc task 13.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]].

Tham khảo thêm: [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/rem_euclid|rem_euclid]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/13 - Va chạm xe và kết thúc lượt chơi|Task 13]] · [[Codebase/Review theo task/15 - Sinh sông và các khúc gỗ trôi|Task 15]] →
