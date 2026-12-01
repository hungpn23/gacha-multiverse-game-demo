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

Nguồn: `src/scene.rs`, dòng 438–467.

```rust
 438 | // Board 17: use a separate seed so coins never change the terrain layout.
 439 | #[rustfmt::skip]
 440 | fn spawn_coins(
 441 |     commands: &mut Commands,
 442 |     seed: u64,
 443 |     blocked: &BlockedCells,
 444 |     assets: &SceneAssets,
 445 |     lane: Entity,
 446 |     z_index: i32,
 447 | ) {
 448 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ z_index as u64 ^ 17);
 449 |     for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
 450 |         let position = IVec2::new(x, z_index);
 451 |         if blocked.0.contains(&position) { continue; }
 452 |         if rng.random_range(0..100) >= config::WORLD_COIN_PERCENT { continue; }
 453 |         spawn_coin(commands, assets, lane, position);
 454 |     }
 455 | }
 456 |
 457 | fn spawn_coin(commands: &mut Commands, assets: &SceneAssets, lane: Entity, position: IVec2) {
 458 |     let mut transform = Transform::from_xyz(position.x as f32, 0.45, 0.0);
 459 |     transform.scale = Vec3::new(0.42, 0.65, 0.15);
 460 |     commands.spawn((
 461 |         Coin { position },
 462 |         Mesh3d(assets.cube.clone()),
 463 |         MeshMaterial3d(assets.coin.clone()),
 464 |         transform,
 465 |         ChildOf(lane),
 466 |     ));
 467 | }
```

Dòng 440–447 nhận commands, seed, ô chặn, assets, hàng cha và chỉ số hàng. Dòng 448 dùng RNG riêng `seed ^ z_index as u64 ^ 17`; các lần rút coin không làm đổi chuỗi địa hình. 449–453 duyệt từng cột: tạo ô, bỏ ô bị cây/đá chiếm, chỉ sinh khi số rút trong [0,100) nhỏ hơn 8. Đây là 8% mỗi ô đủ điều kiện trong nhánh này, không bảo đảm mỗi hàng có coin. Hàng an toàn -1 có một coin cố định ở giữa theo nhánh riêng của task 09.

Dòng 457–467 tạo hộp màu coin; X theo ô, Y=.45, Z cục bộ bằng 0 vì cha đã ở hàng Z tương ứng. Scale `(.42,.65,.15)` cho hình mỏng; `Coin { position }` lưu vị trí logic để nhặt. Không có animation xoay trong đoạn này.

### HUD, thu thập và reset

Nguồn: `src/scene.rs`, dòng 469–516.

```rust
 469 | fn show_coin_count(mut commands: Commands) {
 470 |     commands.spawn((
 471 |         CoinLabel,
 472 |         Visibility::Hidden,
 473 |         Text::new("Coin: 0"),
 474 |         TextFont {
 475 |             font_size: FontSize::Px(36.0),
 476 |             ..default()
 477 |         },
 478 |         Node {
 479 |             position_type: PositionType::Absolute,
 480 |             top: px(20),
 481 |             right: px(24),
 482 |             ..default()
 483 |         },
 484 |     ));
 485 | }
 486 |
 487 | fn show_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
 488 |     **label = Visibility::Inherited;
 489 | }
 490 |
 491 | fn hide_coin_hud(mut label: Single<&mut Visibility, With<CoinLabel>>) {
 492 |     **label = Visibility::Hidden;
 493 | }
 494 |
 495 | #[rustfmt::skip]
 496 | fn collect_coins(
 497 |     mut commands: Commands,
 498 |     player: Single<&Player>,
 499 |     coins: Query<(Entity, &Coin)>,
 500 |     mut count: ResMut<CoinCount>,
 501 |     mut label: Single<&mut Text, With<CoinLabel>>,
 502 | ) {
 503 |     if player.is_hopping() { return; }
 504 |     for (entity, coin) in &coins {
 505 |         if coin.position != player.grid_position { continue; }
 506 |         let mut coin_entity = commands.entity(entity);
 507 |         coin_entity.despawn();
 508 |         count.0 += 1;
 509 |         label.0 = format!("Coin: {}", count.0);
 510 |     }
 511 | }
 512 |
 513 | fn reset_coin_count(mut count: ResMut<CoinCount>, mut label: Single<&mut Text, With<CoinLabel>>) {
 514 |     count.0 = 0;
 515 |     label.0 = "Coin: 0".to_string();
 516 | }
```

Dòng 469–485 tạo chữ `Coin: 0`, ẩn ban đầu, cỡ 36 pixel, cách trên 20 và phải 24. 487–493 bật/tắt cùng trạng thái Playing. 496–502 nhận danh sách coin, nhân vật, số đếm, chữ và lệnh; 503 bỏ qua nếu đang nhảy, do đó nhặt khi đã đáp. 504–510 duyệt coin: khác ô thì `continue`, trùng ô thì xếp xóa entity, tăng `count.0` và format chữ mới. `format!` tạo chuỗi; nó không ghi log. 513–516 đặt số và chữ về 0 khi reset. Số coin không được cộng vào `Score` và không được ghi vào file kỷ lục trong code hiện tại.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]], [[Knowledge/Rust/u32|u32]].

Tham khảo thêm: [[Knowledge/Rust/Bitwise XOR|Bitwise XOR]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Range|Range]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/16 - Đứng trên gỗ và rơi xuống nước|Task 16]] · [[Codebase/Review theo task/18 - Menu, màn kết thúc và chơi lại|Task 18]] →
