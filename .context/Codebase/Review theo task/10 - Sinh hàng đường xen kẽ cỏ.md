---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/scene.rs"
  - ".context/Board/10 - Sinh hàng đường xen kẽ cỏ.md"
verified_at: 2026-12-01
---

# 10 - Sinh hàng đường xen kẽ cỏ

Thẻ gốc: [[Board/10 - Sinh hàng đường xen kẽ cỏ|10 - Sinh hàng đường xen kẽ cỏ]].

Mục tiêu: đọc cách hàng đường, ray, sông và cỏ được chọn, đặc biệt những giới hạn chuỗi làm thay đổi kết quả của lần rút số.

## Đọc code theo từng đoạn

### Các marker và bộ đếm

Nguồn: `src/scene.rs`, dòng 14–23.

```rust
  14 | #[derive(Component)]
  15 | struct Lane {
  16 |     z_index: i32,
  17 | }
  18 |
  19 | #[derive(Component)]
  20 | pub(crate) struct Road;
  21 |
  22 | #[derive(Component)]
  23 | struct River;
```

`Lane` lưu chỉ số hàng. `Road` và `River` là marker component không có trường; sự có mặt của marker dùng để nhận biết loại hàng. Ray không có marker riêng trong đoạn này: hình ray và tàu được sinh theo nhánh tương ứng. Đừng suy ra `Road` tự chứa danh sách xe.

### spawn_lane: chia ngưỡng xác suất

Nguồn: `src/scene.rs`, dòng 316–430.

```rust
 316 | fn spawn_lane(
 317 |     commands: &mut Commands,
 318 |     world: &mut WorldGen,
 319 |     blocked: &mut BlockedCells,
 320 |     assets: &SceneAssets,
 321 |     z_index: i32,
 322 | ) {
 323 |     let lane = commands.spawn((
 324 |         Lane { z_index },
 325 |         Transform::from_xyz(0.0, 0.0, z_index as f32),
 326 |         Visibility::default(),
 327 |     ));
 328 |     let lane_entity = lane.id();
 329 |
 330 |     spawn_boundaries(commands, assets, blocked, lane_entity, z_index, world.seed);
 331 |
 332 |     // Board 20: farther rows increase difficulty up to a fixed maximum.
 333 |     let distance = (-z_index - config::WORLD_SAFE_ROWS).max(0) as f32;
 334 |     let difficulty = (distance / config::DIFFICULTY_RAMP_ROWS).min(1.0);
 335 |
 336 |     // Board 10, 14, 15: keep the opening safe and limit hazardous rows.
 337 |     let roll = if z_index <= -config::WORLD_SAFE_ROWS
 338 |         && world.consecutive_hazards < config::WORLD_MAX_HAZARD_ROWS
 339 |     {
 340 |         world.rng.random_range(0..100)
 341 |     } else {
 342 |         100
 343 |     };
 344 |
 345 |     let is_road = roll < config::WORLD_ROAD_PERCENT;
 346 |     let is_rail = !is_road && roll < config::WORLD_ROAD_PERCENT + config::WORLD_RAIL_PERCENT;
 347 |     let is_river = !is_road
 348 |         && !is_rail
 349 |         && roll
 350 |             < config::WORLD_ROAD_PERCENT + config::WORLD_RAIL_PERCENT + config::WORLD_RIVER_PERCENT
 351 |         && world.consecutive_rivers < config::WORLD_MAX_RIVER_ROWS;
 352 |
 353 |     if is_river {
 354 |         world.consecutive_rivers += 1;
 355 |
 356 |         let mut lane = commands.entity(lane_entity);
 357 |
 358 |         lane.insert(River);
 359 |     } else {
 360 |         world.consecutive_rivers = 0;
 361 |     }
 362 |
 363 |     if is_road || is_rail || is_river {
 364 |         world.consecutive_hazards += 1;
 365 |     } else {
 366 |         world.consecutive_hazards = 0;
 367 |     }
 368 |
 369 |     if is_road {
 370 |         let mut lane = commands.entity(lane_entity);
 371 |
 372 |         lane.insert(Road);
 373 |     }
 374 |
 375 |     let material = if is_road {
 376 |         &assets.road
 377 |     } else if is_rail {
 378 |         &assets.rail_ground
 379 |     } else if is_river {
 380 |         &assets.water
 381 |     } else if z_index % 2 == 0 {
 382 |         &assets.grass[0]
 383 |     } else {
 384 |         &assets.grass[1]
 385 |     };
 386 |
 387 |     let width = (config::WORLD_MAX_X - config::WORLD_MIN_X + 1) as f32;
 388 |     let center = (config::WORLD_MIN_X + config::WORLD_MAX_X) as f32 / 2.0;
 389 |
 390 |     spawn_box(
 391 |         commands,
 392 |         lane_entity,
 393 |         &assets.cube,
 394 |         material,
 395 |         Vec3::new(center, -0.05, 0.0),
 396 |         Vec3::new(width, 0.1, 1.0),
 397 |     );
 398 |
 399 |     if is_road {
 400 |         for x in (config::WORLD_MIN_X..=config::WORLD_MAX_X).step_by(2) {
 401 |             spawn_box(
 402 |                 commands,
 403 |                 lane_entity,
 404 |                 &assets.cube,
 405 |                 &assets.stripe,
 406 |                 Vec3::new(x as f32, 0.01, 0.43),
 407 |                 Vec3::new(0.9, 0.02, 0.06),
 408 |             );
 409 |         }
 410 |
 411 |         spawn_traffic(
 412 |             commands,
 413 |             world.seed,
 414 |             assets,
 415 |             lane_entity,
 416 |             z_index,
 417 |             difficulty,
 418 |         );
 419 |         return;
 420 |     }
 421 |
 422 |     if is_rail {
 423 |         spawn_railway(commands, world.seed, assets, lane_entity, z_index);
 424 |         return;
 425 |     }
 426 |
 427 |     if is_river {
 428 |         spawn_logs(commands, world.seed, assets, lane_entity, z_index);
 429 |         return;
 430 |     }
```

Dòng 333–334 tính độ khó, chưa dùng để quyết định loại địa hình. Dòng 337–343 xác định có được rút số hay buộc `roll=100`; xem các hàng an toàn và giới hạn 3 ở task 09. Khi được rút `0..100` và không bị giới hạn sông: 345 chọn đường `0..39` (40 giá trị); 346 chọn ray `40..51` (12); 347–351 chọn sông `52..69` (18); 30 giá trị còn lại cho cỏ. Nếu chuỗi sông đã đạt 2, dải 52–69 cũng thành cỏ. Nếu đủ 3 nguy hiểm liên tiếp, cả hàng kế tiếp thành cỏ. Các phần trăm này là có điều kiện, không độc lập với lịch sử hàng trước.

Dòng 353–367 cập nhật cả hai bộ đếm sau khi xác định loại, do đó một hàng đường hoặc ray ngắt chuỗi sông nhưng tiếp tục chuỗi nguy hiểm. 369–373 gắn Road. 375–385 chọn màu; cỏ chẵn/lẻ thay đổi theo `z_index % 2`. 387–397 tạo nền chính rộng 25, cao 0,1, sâu 1; rừng và nền cỏ hai bên đã được tạo riêng ở dòng 330. 399–418 tạo vạch cách hai cột và gọi sinh xe; dòng 419 `return` tránh tiếp tục xử lý như cỏ. 422–425 sinh ray và thoát; 427–430 sinh gỗ và thoát. Vì hàng nguy hiểm được quyết định cùng một phép rút, không được cộng nhầm 40% đường với 52% ray.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Range|Range]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/09 - Sinh các hàng cỏ liên tục|Task 09]] · [[Codebase/Review theo task/11 - Cho xe chạy trên các hàng đường|Task 11]] →
