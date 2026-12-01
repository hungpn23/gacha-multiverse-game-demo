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

Nguồn: `src/scene.rs`, dòng 474–511.

```rust
 474 | // Board 17: use a separate seed so coins never change the terrain layout.
 475 | fn spawn_coins(
 476 |     commands: &mut Commands,
 477 |     seed: u64,
 478 |     blocked: &BlockedCells,
 479 |     assets: &SceneAssets,
 480 |     lane: Entity,
 481 |     z_index: i32,
 482 | ) {
 483 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ z_index as u64 ^ 17);
 484 |
 485 |     for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
 486 |         let position = IVec2::new(x, z_index);
 487 |
 488 |         if blocked.0.contains(&position) {
 489 |             continue;
 490 |         }
 491 |
 492 |         if rng.random_range(0..100) >= config::WORLD_COIN_PERCENT {
 493 |             continue;
 494 |         }
 495 |
 496 |         spawn_coin(commands, assets, lane, position);
 497 |     }
 498 | }
 499 |
 500 | fn spawn_coin(commands: &mut Commands, assets: &SceneAssets, lane: Entity, position: IVec2) {
 501 |     let mut transform = Transform::from_xyz(position.x as f32, 0.45, 0.0);
 502 |
 503 |     transform.scale = Vec3::new(0.42, 0.65, 0.15);
 504 |     commands.spawn((
 505 |         Coin { position },
 506 |         Mesh3d(assets.cube.clone()),
 507 |         MeshMaterial3d(assets.coin.clone()),
 508 |         transform,
 509 |         ChildOf(lane),
 510 |     ));
 511 | }
```

Dòng 475–482 nhận commands, seed, ô chặn, assets, hàng cha và chỉ số hàng. Dòng 483 dùng RNG riêng `seed ^ z_index as u64 ^ 17`; các lần rút coin không làm đổi chuỗi địa hình. 485–496 duyệt từng cột: tạo ô, bỏ ô bị cây/đá chiếm, chỉ sinh khi số rút trong [0,100) nhỏ hơn 8. Đây là 8% mỗi ô đủ điều kiện trong nhánh này, không bảo đảm mỗi hàng có coin. Hàng an toàn -1 có một coin cố định ở giữa theo nhánh riêng của task 09.

Dòng 500–511 tạo hộp màu coin; X theo ô, Y=.45, Z cục bộ bằng 0 vì cha đã ở hàng Z tương ứng. Scale `(.42,.65,.15)` cho hình mỏng; `Coin { position }` lưu vị trí logic để nhặt. Không có animation xoay trong đoạn này.

### HUD, thu thập và reset

Nguồn: `src/scene.rs`, dòng 513–566.

```rust
 513 | fn show_coin_count(mut commands: Commands) {
 514 |     commands.spawn((
 515 |         CoinLabel,
 516 |         Visibility::Hidden,
 517 |         Text::new("Coin: 0"),
 518 |         TextFont {
 519 |             font_size: FontSize::Px(36.0),
 520 |             ..default()
 521 |         },
 522 |         Node {
 523 |             position_type: PositionType::Absolute,
 524 |             top: px(20),
 525 |             right: px(24),
 526 |             ..default()
 527 |         },
 528 |     ));
 529 | }
 530 |
 531 | fn show_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
 532 |     **label = Visibility::Inherited;
 533 | }
 534 |
 535 | fn hide_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
 536 |     **label = Visibility::Hidden;
 537 | }
 538 |
 539 | fn collect_coins(
 540 |     mut commands: Commands,
 541 |     player: Single<&Player>,
 542 |     coins: Query<(Entity, &Coin)>,
 543 |     mut count: ResMut<CoinCount>,
 544 |     mut label: Single<&mut Text, With<CoinLabel>>,
 545 | ) {
 546 |     if player.is_hopping() {
 547 |         return;
 548 |     }
 549 |
 550 |     for (entity, coin) in &coins {
 551 |         if coin.position != player.grid_position {
 552 |             continue;
 553 |         }
 554 |
 555 |         let mut coin_entity = commands.entity(entity);
 556 |
 557 |         coin_entity.despawn();
 558 |         count.0 += 1;
 559 |         label.0 = format!("Coin: {}", count.0);
 560 |     }
 561 | }
 562 |
 563 | fn reset_coin_count(mut count: ResMut<CoinCount>, mut label: Single<&mut Text, With<CoinLabel>>) {
 564 |     count.0 = 0;
 565 |     label.0 = "Coin: 0".to_string();
 566 | }
```

Dòng 513–529 tạo chữ `Coin: 0`, ẩn ban đầu, cỡ 36 pixel, cách trên 20 và phải 24. 531–537 bật/tắt cùng trạng thái Playing. 539–545 nhận danh sách coin, nhân vật, số đếm, chữ và lệnh; 546 bỏ qua nếu đang nhảy, do đó nhặt khi đã đáp. 550–560 duyệt coin: khác ô thì `continue`, trùng ô thì xếp xóa entity, tăng `count.0` và format chữ mới. `format!` tạo chuỗi; nó không ghi log. 563–566 đặt số và chữ về 0 khi reset. Số coin không được cộng vào `Score` và không được ghi vào file kỷ lục trong code hiện tại.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]], [[Knowledge/Rust/u32|u32]].

Tham khảo thêm: [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Range|Range]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/16 - Đứng trên gỗ và rơi xuống nước|Task 16]] · [[Codebase/Review theo task/18 - Menu, màn kết thúc và chơi lại|Task 18]] →
