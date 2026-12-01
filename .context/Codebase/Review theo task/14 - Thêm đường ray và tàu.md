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
  51 |     time_in_cycle_seconds: f32,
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

Nguồn: `src/scene.rs`, dòng 654–756.

```rust
 654 | // Board 14: tracks, a flashing signal and a train share the lane's lifetime.
 655 | fn spawn_railway(
 656 |     commands: &mut Commands,
 657 |     seed: u64,
 658 |     assets: &SceneAssets,
 659 |     lane: Entity,
 660 |     row_index: i32,
 661 | ) {
 662 |     let width = (config::WORLD_MAX_X - config::WORLD_MIN_X + 1) as f32;
 663 |     let center = (config::WORLD_MIN_X + config::WORLD_MAX_X) as f32 / 2.0;
 664 |
 665 |     for z in [-0.3, 0.3] {
 666 |         spawn_box(
 667 |             commands,
 668 |             lane,
 669 |             &assets.cube,
 670 |             &assets.rail_metal,
 671 |             Vec3::new(center, 0.04, z),
 672 |             Vec3::new(width, 0.08, 0.08),
 673 |         );
 674 |     }
 675 |
 676 |     for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
 677 |         spawn_box(
 678 |             commands,
 679 |             lane,
 680 |             &assets.cube,
 681 |             &assets.trunk,
 682 |             Vec3::new(x as f32, 0.01, 0.0),
 683 |             Vec3::new(0.16, 0.04, 0.85),
 684 |         );
 685 |     }
 686 |
 687 |     spawn_box(
 688 |         commands,
 689 |         lane,
 690 |         &assets.cube,
 691 |         &assets.wheel,
 692 |         Vec3::new(4.0, 0.45, 0.35),
 693 |         Vec3::new(0.14, 0.9, 0.14),
 694 |     );
 695 |
 696 |     let mut signal_transform = Transform::from_xyz(4.0, 1.0, 0.35);
 697 |
 698 |     signal_transform.scale = Vec3::splat(0.32);
 699 |
 700 |     let signal = commands.spawn((
 701 |         RailSignal,
 702 |         Mesh3d(assets.cube.clone()),
 703 |         MeshMaterial3d(assets.signal.clone()),
 704 |         signal_transform,
 705 |         Visibility::Hidden,
 706 |         ChildOf(lane),
 707 |     ));
 708 |     let signal = signal.id();
 709 |
 710 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ row_index as u64 ^ 14);
 711 |
 712 |     let direction = if rng.random_range(0..2) == 0 {
 713 |         -1.0
 714 |     } else {
 715 |         1.0
 716 |     };
 717 |
 718 |     let speed = direction * rng.random_range(40.0..44.0);
 719 |     let time_in_cycle_seconds = rng.random_range(0.0..config::TRAIN_WAIT);
 720 |     let train = commands.spawn((
 721 |         Train {
 722 |             time_in_cycle_seconds,
 723 |             signal,
 724 |         },
 725 |         Vehicle {
 726 |             speed,
 727 |             row_index,
 728 |             half_length: config::TRAIN_HALF_LENGTH,
 729 |         },
 730 |         Transform::from_xyz(
 731 |             -direction * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH),
 732 |             0.0,
 733 |             0.0,
 734 |         ),
 735 |         Visibility::Hidden,
 736 |         ChildOf(lane),
 737 |     ));
 738 |     let train = train.id();
 739 |
 740 |     spawn_box(
 741 |         commands,
 742 |         train,
 743 |         &assets.cube,
 744 |         &assets.vehicle_colors[0],
 745 |         Vec3::new(0.0, 0.65, 0.0),
 746 |         Vec3::new(config::TRAIN_HALF_LENGTH * 2.0, 1.2, 0.8),
 747 |     );
 748 |     spawn_box(
 749 |         commands,
 750 |         train,
 751 |         &assets.cube,
 752 |         &assets.vehicle_window,
 753 |         Vec3::new(direction * 2.2, 1.0, 0.0),
 754 |         Vec3::new(0.8, 0.35, 0.82),
 755 |     );
 756 | }
```

Dòng 662–674 tạo hai thanh kim loại nằm ở Z cục bộ -0,3 và +0,3 trải khắp bề rộng; 676–685 tạo tà vẹt gỗ theo từng cột. 687–694 tạo cột đèn. 696–708 tạo hộp đỏ, ban đầu ẩn, dưới cùng hàng và lấy ID.

Dòng 710 tạo RNG riêng có thêm XOR 14, để lựa chọn của tàu không tiêu thụ chuỗi địa hình; 712–719 chọn chiều, tốc độ và thời gian khởi tạo trong [0,3). Dòng 720–737 tạo entity có cả `Train`, `Vehicle`, transform, visibility ẩn, quan hệ con; vị trí đầu là `−direction×(18+3)`. 740–755 tạo thân dài 6 và cửa sổ. Cùng tốc độ có dấu được dùng trong tính vị trí lẫn va chạm.

### move_trains: chu kỳ chờ, nháy, chạy

Nguồn: `src/scene.rs`, dòng 758–801.

```rust
 758 | fn move_trains(
 759 |     time: Res<Time>,
 760 |     mut trains: Query<(&mut Train, &Vehicle, &mut Transform, &mut Visibility), Without<RailSignal>>,
 761 |     mut signals: Query<&mut Visibility, (With<RailSignal>, Without<Train>)>,
 762 | ) {
 763 |     for (mut train, vehicle, mut transform, mut visibility) in &mut trains {
 764 |         let warning_end = config::TRAIN_WAIT + config::TRAIN_WARNING;
 765 |         let distance = 2.0 * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH);
 766 |         let travel_duration = distance / vehicle.speed.abs();
 767 |         let cycle = warning_end + travel_duration;
 768 |
 769 |         train.time_in_cycle_seconds =
 770 |             (train.time_in_cycle_seconds + time.delta_secs()).rem_euclid(cycle);
 771 |
 772 |         let warning = train.time_in_cycle_seconds >= config::TRAIN_WAIT
 773 |             && train.time_in_cycle_seconds < warning_end;
 774 |         let blinking = (train.time_in_cycle_seconds - config::TRAIN_WAIT).rem_euclid(0.4) < 0.2;
 775 |
 776 |         if let Ok(mut signal) = signals.get_mut(train.signal) {
 777 |             *signal = if warning && blinking {
 778 |                 Visibility::Inherited
 779 |             } else {
 780 |                 Visibility::Hidden
 781 |             };
 782 |         }
 783 |
 784 |         let moving = train.time_in_cycle_seconds >= warning_end
 785 |             && train.time_in_cycle_seconds < warning_end + travel_duration;
 786 |
 787 |         *visibility = if moving {
 788 |             Visibility::Inherited
 789 |         } else {
 790 |             Visibility::Hidden
 791 |         };
 792 |
 793 |         if moving {
 794 |             let direction = vehicle.speed.signum();
 795 |             let start = -direction * (config::TRAIN_START_X + config::TRAIN_HALF_LENGTH);
 796 |
 797 |             transform.translation.x =
 798 |                 start + vehicle.speed * (train.time_in_cycle_seconds - warning_end);
 799 |         }
 800 |     }
 801 | }
```

Dòng 759–761 nhận thời gian, tàu và đèn; các bộ lọc `Without` giúp Bevy phân biệt hai truy vấn có quyền sửa visibility. Dòng 764: hết cảnh báo ở `3+1=4` giây. 765–767: tàu đi từ -21 tới +21 hoặc ngược lại, tổng 42 đơn vị; `travel_duration = 42/abs(speed)`; toàn chu kỳ là `4 + travel_duration` giây. Ví dụ tốc độ 42 => chạy 1 giây, chu kỳ 5 giây. Tàu chạy xong thì bắt đầu ngay 3 giây chờ của chu kỳ tiếp theo.

Dòng 769–770 cộng thời gian rồi lấy phần dư không âm theo chu kỳ. 772 chọn khoảng cảnh báo `[3,4)`. 774 chia chu kỳ nháy .4 giây: nửa đầu .2 bật, nửa sau tắt; 776–782 tìm đèn qua ID, nếu còn thì đặt visibility theo cả `warning` và `blinking`. 784–791 hiện tàu chỉ trong khoảng di chuyển. 793–799 tính X từ vị trí xuất phát cộng `speed×thời_gian_kể_từ_lúc_bắt_đầu_chạy`. Khi tàu ẩn, hàm kiểm tra va chạm bỏ qua theo visibility; đọc task 13.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]].

Tham khảo thêm: [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/rem_euclid|rem_euclid]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/13 - Va chạm xe và kết thúc lượt chơi|Task 13]] · [[Codebase/Review theo task/15 - Sinh sông và các khúc gỗ trôi|Task 15]] →
