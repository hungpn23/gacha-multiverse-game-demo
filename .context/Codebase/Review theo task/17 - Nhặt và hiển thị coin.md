---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/scene.rs"
  - ".context/Board/17 - Nhặt và hiển thị coin.md"
verified_at: 2026-12-01
---

# 17 - Nhặt và hiển thị coin

Thẻ gốc: [[Board/17 - Nhặt và hiển thị coin|17 - Nhặt và hiển thị coin]].

Mục tiêu: rải vật phẩm, nhặt theo ô và giữ số coin tách biệt với điểm tiến xa.

## Đọc code theo từng đoạn

### Dữ liệu coin

Nguồn: `src/scene.rs`, dòng 31–40.

```rust
  31 | #[derive(Component)]
  32 | struct Coin {
  33 |     position: IVec2,
  34 | }
  35 |
  36 | #[derive(Component)]
  37 | struct CoinLabel;
  38 |
  39 | #[derive(Default, Resource)]
  40 | struct CoinCount(u32);
```

`Coin` lưu ô `(x,z)`; `CoinLabel` đánh dấu chữ UI; `CoinCount(u32)` là resource số đếm nguyên không âm, mặc định 0. Các kiểu marker giúp tìm đúng đối tượng; bản thân chúng không vẽ UI hay tự cộng điểm.

### Rải coin và tạo hình

Nguồn: `src/scene.rs`, dòng 488–525.

```rust
 488 | // Board 17: use a separate seed so coins never change the terrain layout.
 489 | fn spawn_coins(
 490 |     commands: &mut Commands,
 491 |     seed: u64,
 492 |     blocked: &BlockedCells,
 493 |     assets: &SceneAssets,
 494 |     lane: Entity,
 495 |     row_index: i32,
 496 | ) {
 497 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ row_index as u64 ^ 17);
 498 |
 499 |     for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
 500 |         let position = IVec2::new(x, row_index);
 501 |
 502 |         if blocked.0.contains(&position) {
 503 |             continue;
 504 |         }
 505 |
 506 |         if rng.random_range(0..100) >= config::WORLD_COIN_PERCENT {
 507 |             continue;
 508 |         }
 509 |
 510 |         spawn_coin(commands, assets, lane, position);
 511 |     }
 512 | }
 513 |
 514 | fn spawn_coin(commands: &mut Commands, assets: &SceneAssets, lane: Entity, position: IVec2) {
 515 |     let mut transform = Transform::from_xyz(position.x as f32, 0.45, 0.0);
 516 |
 517 |     transform.scale = Vec3::new(0.42, 0.65, 0.15);
 518 |     commands.spawn((
 519 |         Coin { position },
 520 |         Mesh3d(assets.cube.clone()),
 521 |         MeshMaterial3d(assets.coin.clone()),
 522 |         transform,
 523 |         ChildOf(lane),
 524 |     ));
 525 | }
```

Dòng 489–496 nhận commands, seed, ô chặn, assets, hàng cha và chỉ số hàng. Dòng 497 dùng RNG riêng `seed ^ row_index as u64 ^ 17`; các lần rút coin không làm đổi chuỗi địa hình. 499–510 duyệt từng cột: tạo ô, bỏ ô bị cây/đá chiếm, chỉ sinh khi số rút trong [0,100) nhỏ hơn 8. Đây là 8% mỗi ô đủ điều kiện trong nhánh này, không bảo đảm mỗi hàng có coin. Hàng an toàn -1 có một coin cố định ở giữa theo nhánh riêng của task 09.

Dòng 514–525 tạo hộp màu coin; X theo ô, Y=.45, Z cục bộ bằng 0 vì cha đã ở hàng Z tương ứng. Scale `(.42,.65,.15)` cho hình mỏng; `Coin { position }` lưu vị trí logic để nhặt. Không có animation xoay trong đoạn này.

### HUD, thu thập và reset

Nguồn: `src/scene.rs`, dòng 527–580.

```rust
 527 | fn show_coin_count(mut commands: Commands) {
 528 |     commands.spawn((
 529 |         CoinLabel,
 530 |         Visibility::Hidden,
 531 |         Text::new("Coin: 0"),
 532 |         TextFont {
 533 |             font_size: FontSize::Px(36.0),
 534 |             ..default()
 535 |         },
 536 |         Node {
 537 |             position_type: PositionType::Absolute,
 538 |             top: px(20),
 539 |             right: px(24),
 540 |             ..default()
 541 |         },
 542 |     ));
 543 | }
 544 |
 545 | fn show_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
 546 |     **label = Visibility::Inherited;
 547 | }
 548 |
 549 | fn hide_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
 550 |     **label = Visibility::Hidden;
 551 | }
 552 |
 553 | fn collect_coins(
 554 |     mut commands: Commands,
 555 |     player: Single<&Player>,
 556 |     coins: Query<(Entity, &Coin)>,
 557 |     mut count: ResMut<CoinCount>,
 558 |     mut label: Single<&mut Text, With<CoinLabel>>,
 559 | ) {
 560 |     if player.is_hopping() {
 561 |         return;
 562 |     }
 563 |
 564 |     for (entity, coin) in &coins {
 565 |         if coin.position != player.grid_position {
 566 |             continue;
 567 |         }
 568 |
 569 |         let mut coin_entity = commands.entity(entity);
 570 |
 571 |         coin_entity.despawn();
 572 |         count.0 += 1;
 573 |         label.0 = format!("Coin: {}", count.0);
 574 |     }
 575 | }
 576 |
 577 | fn reset_coin_count(mut count: ResMut<CoinCount>, mut label: Single<&mut Text, With<CoinLabel>>) {
 578 |     count.0 = 0;
 579 |     label.0 = "Coin: 0".to_string();
 580 | }
```

Dòng 527–543 tạo chữ `Coin: 0`, ẩn ban đầu, cỡ 36 pixel, cách trên 20 và phải 24. 545–551 bật/tắt cùng trạng thái Playing. 553–559 nhận danh sách coin, nhân vật, số đếm, chữ và lệnh; 560 bỏ qua nếu đang nhảy, do đó nhặt khi đã đáp. 564–574 duyệt coin: khác ô thì `continue`, trùng ô thì xếp xóa entity, tăng `count.0` và format chữ mới. `format!` tạo chuỗi; nó không ghi log. 577–580 đặt số và chữ về 0 khi reset. Số coin không được cộng vào `Score` và không được ghi vào file kỷ lục trong code hiện tại.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]], [[Knowledge/Rust/u32|u32]].

Tham khảo thêm: [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Range|Range]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/16 - Đứng trên gỗ và rơi xuống nước|Task 16]] · [[Codebase/Review theo task/18 - Menu, màn kết thúc và chơi lại|Task 18]] →
