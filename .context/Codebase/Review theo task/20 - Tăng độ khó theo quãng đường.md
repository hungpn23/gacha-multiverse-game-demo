---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/config.rs"
  - "src/scene.rs"
  - ".context/Board/20 - Tăng độ khó theo quãng đường.md"
verified_at: 2026-12-01
---

# 20 - Tăng độ khó theo quãng đường

Thẻ gốc: [[Board/20 - Tăng độ khó theo quãng đường|20 - Tăng độ khó theo quãng đường]].

Mục tiêu: hiểu độ khó phụ thuộc hàng được sinh như thế nào và thông số nào tăng/không tăng.

## Đọc code theo từng đoạn

### Các hằng số

Nguồn: `src/config.rs`, dòng 25–40.

```rust
  25 | pub const WORLD_SAFE_ROWS: i32 = 4;
  26 | pub const WORLD_OBSTACLE_PERCENT: i32 = 14;
  27 | pub const WORLD_OBSTACLE_EXTRA_PERCENT: i32 = 16;
  28 | pub const DIFFICULTY_RAMP_ROWS: f32 = 80.0;
  29 | pub const WORLD_COIN_PERCENT: i32 = 8;
  30 | pub const WORLD_ROAD_PERCENT: i32 = 40;
  31 | pub const WORLD_RAIL_PERCENT: i32 = 12;
  32 | pub const WORLD_RIVER_PERCENT: i32 = 18;
  33 | pub const WORLD_MAX_HAZARD_ROWS: u8 = 3;
  34 | pub const WORLD_MAX_RIVER_ROWS: u8 = 2;
  35 | pub const TRAFFIC_WRAP_X: f32 = 24.0;
  36 | pub const TRAFFIC_BASE_COUNT: i32 = 6;
  37 | pub const TRAFFIC_EXTRA_COUNT: i32 = 2;
  38 | pub const TRAFFIC_MIN_SPEED: f32 = 1.5;
  39 | pub const TRAFFIC_MAX_SPEED: f32 = 3.0;
  40 | pub const TRAFFIC_SPEED_BOOST: f32 = 0.8;
```

Cỏ có vật cản cơ bản 14%, có thể thêm tối đa 16 điểm phần trăm; quãng tăng là 80 hàng. Xe bắt đầu 6, thêm tối đa 2; tốc độ cơ sở [1,5;3,0), hệ số tăng tối đa .8. Các tỷ lệ chọn loại địa hình và giới hạn chuỗi là các hằng số riêng; chúng không thay đổi theo độ khó trong code này.

### Tính độ khó và chọn vật cản

Nguồn: `src/scene.rs`, dòng 299–330.

```rust
 299 | fn spawn_lane(
 300 |     commands: &mut Commands,
 301 |     world: &mut WorldGen,
 302 |     blocked: &mut BlockedCells,
 303 |     assets: &SceneAssets,
 304 |     z_index: i32,
 305 | ) {
 306 |     let lane = commands.spawn((
 307 |         Lane { z_index },
 308 |         Transform::from_xyz(0.0, 0.0, z_index as f32),
 309 |         Visibility::default(),
 310 |     ));
 311 |     let lane_entity = lane.id();
 312 |     spawn_boundaries(commands, assets, blocked, lane_entity, z_index, world.seed);
 313 |     // Board 20: farther rows increase difficulty up to a fixed maximum.
 314 |     let distance = (-z_index - config::WORLD_SAFE_ROWS).max(0) as f32;
 315 |     let difficulty = (distance / config::DIFFICULTY_RAMP_ROWS).min(1.0);
 316 |     // Board 10, 14, 15: keep the opening safe and limit hazardous rows.
 317 |     let roll = if z_index <= -config::WORLD_SAFE_ROWS
 318 |         && world.consecutive_hazards < config::WORLD_MAX_HAZARD_ROWS
 319 |     {
 320 |         world.rng.random_range(0..100)
 321 |     } else {
 322 |         100
 323 |     };
 324 |     let is_road = roll < config::WORLD_ROAD_PERCENT;
 325 |     let is_rail = !is_road && roll < config::WORLD_ROAD_PERCENT + config::WORLD_RAIL_PERCENT;
 326 |     let is_river = !is_road
 327 |         && !is_rail
 328 |         && roll
 329 |             < config::WORLD_ROAD_PERCENT + config::WORLD_RAIL_PERCENT + config::WORLD_RIVER_PERCENT
 330 |         && world.consecutive_rivers < config::WORLD_MAX_RIVER_ROWS;
```

Dòng 314: `distance = max(-z_index - 4, 0)`; dòng 315: `difficulty = min(distance/80,1)`. Ví dụ hàng -4 có distance 0, difficulty 0; hàng -44 có distance 40, difficulty .5; từ hàng -84 trở đi difficulty 1. Công thức dựa trên **chỉ số hàng đang sinh**, không đọc `Score` trực tiếp và cũng không thay đổi lại hàng đã sinh khi điểm tăng.

### Mật độ cây đá

Nguồn: `src/scene.rs`, dòng 408–435.

```rust
 408 |     // Keep the center column clear so there is always a route from the start.
 409 |     let obstacle_extra = difficulty * config::WORLD_OBSTACLE_EXTRA_PERCENT as f32;
 410 |     let obstacle_percent = config::WORLD_OBSTACLE_PERCENT + obstacle_extra.round() as i32;
 411 |     for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
 412 |         if x == 0 || world.rng.random_range(0..100) >= obstacle_percent {
 413 |             continue;
 414 |         }
 415 |         // Board 09: keep the terrain RNG sequence when the forest covers a cell.
 416 |         let is_tree = world.rng.random_range(0..2) == 0;
 417 |         let position = IVec2::new(x, z_index);
 418 |         if blocked.0.insert(position) {
 419 |             let x = x as f32;
 420 |
 421 |             if is_tree {
 422 |                 spawn_tree(commands, assets, lane_entity, x, 1.0);
 423 |             } else {
 424 |                 spawn_box(
 425 |                     commands,
 426 |                     lane_entity,
 427 |                     &assets.cube,
 428 |                     &assets.stone,
 429 |                     Vec3::new(x, 0.2, 0.0),
 430 |                     Vec3::new(0.65, 0.4, 0.65),
 431 |                 );
 432 |             }
 433 |         }
 434 |     }
 435 |     spawn_coins(commands, world.seed, blocked, assets, lane_entity, z_index);
```

Dòng 409–410: `obstacle_percent = 14 + round(difficulty×16)`. Các ví dụ trên cho 14%, 22%, 30%; dòng 411–414 giữ cột 0 trống và xét ngẫu nhiên từng cột còn lại của nền chính. Đó là xác suất chọn thêm cây/đá trên hàng cỏ, không áp dụng để quyết định rừng biên vốn đã phủ kín. Dòng 416 vẫn rút loại vật cản trước khi `insert` ở dòng 418 kiểm tra ô trùng; chỉ ô mới được tạo thêm hình. Số cột được duyệt thay đổi có thể làm chuỗi rút khác phiên bản cũ. Cách sinh cây/đá được trình bày ở task 09.

### Tốc độ và số lượng xe

Nguồn: `src/scene.rs`, dòng 518–540.

```rust
 518 | // Board 11: use a separate seed per road so traffic does not change later terrain.
 519 | fn spawn_traffic(
 520 |     commands: &mut Commands,
 521 |     seed: u64,
 522 |     assets: &SceneAssets,
 523 |     lane: Entity,
 524 |     z_index: i32,
 525 |     difficulty: f32,
 526 | ) {
 527 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ (z_index as u64));
 528 |     let direction = if rng.random_range(0..2) == 0 {
 529 |         -1.0
 530 |     } else {
 531 |         1.0
 532 |     };
 533 |     let speed_multiplier = 1.0 + difficulty * config::TRAFFIC_SPEED_BOOST;
 534 |     let speed = rng.random_range(config::TRAFFIC_MIN_SPEED..config::TRAFFIC_MAX_SPEED);
 535 |     let speed = direction * speed * speed_multiplier;
 536 |     let extra_count = difficulty * config::TRAFFIC_EXTRA_COUNT as f32;
 537 |     let count = config::TRAFFIC_BASE_COUNT + extra_count.round() as i32;
 538 |     let spacing = 2.0 * config::TRAFFIC_WRAP_X / count as f32;
 539 |     let phase = rng.random_range(0.0..spacing);
 540 |
```

Dòng 533: hệ số tốc độ `1 + difficulty×.8`: lần lượt 1; 1,4; 1,8 với khó 0; .5; 1. Dòng 534–535 nhân một tốc độ cơ sở được rút với hệ số và hướng; giá trị tối đa về mặt khoảng là dưới 3×1,8=5,4 đơn vị/giây. Dòng 536–538: số xe `6+round(difficulty×2)`: 6, 7, 8 trong ba ví dụ; khoảng cách tâm là `48/count`, tương ứng 8; khoảng 6,86; 6. `round()` tạo các bậc số nguyên, nên không tăng một chút ở mọi hàng. Không có phép tăng tốc tàu hay gỗ theo difficulty trong các hàm tương ứng.

## Tính độ khó tại ba hàng cụ thể

- Hàng -4: `distance=max(4−4,0)=0`, `difficulty=0`, vật cản 14%, số xe 6, hệ số tốc độ 1.
- Hàng -44: `distance=40`, `difficulty=.5`, vật cản `14+round(.5×16)=22%`, số xe `6+round(.5×2)=7`, hệ số tốc độ `1+.5×.8=1.4`.
- Hàng -84: `distance=80`, `difficulty=1`, vật cản 30%, số xe 8, hệ số tốc độ 1.8. Xa hơn vẫn bị chặn ở 1.

Đây là phép tính cho hàng đang được sinh. Vì game luôn sinh trước nhân vật 20 hàng, một hàng có thể đã được quyết định trước khi người chơi tới nó. Một hàng cỏ cụ thể vẫn có thể không có đủ vật cản đúng tỷ lệ lý thuyết do mỗi ô được rút riêng.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Range|Range]], [[Knowledge/Rust/as|as]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/19 - Lưu và hiển thị điểm cao nhất|Task 19]] · [[Codebase/Review theo task/21 - Hiển thị kỷ lục trên menu|Task 21]] →
