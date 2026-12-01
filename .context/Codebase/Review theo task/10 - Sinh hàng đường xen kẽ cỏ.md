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
  16 |     row_index: i32,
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

Nguồn: `src/scene.rs`, dòng 316–437.

```rust
 316 | fn spawn_lane(
 317 |     commands: &mut Commands,
 318 |     world: &mut WorldGenerator,
 319 |     blocked: &mut BlockedCells,
 320 |     assets: &SceneAssets,
 321 |     row_index: i32,
 322 | ) {
 323 |     let lane = commands.spawn((
 324 |         Lane { row_index },
 325 |         Transform::from_xyz(0.0, 0.0, row_index as f32),
 326 |         Visibility::default(),
 327 |     ));
 328 |     let lane_entity = lane.id();
 329 |
 330 |     spawn_boundaries(
 331 |         commands,
 332 |         assets,
 333 |         blocked,
 334 |         lane_entity,
 335 |         row_index,
 336 |         world.seed,
 337 |     );
 338 |
 339 |     // Board 20: farther rows increase difficulty up to a fixed maximum.
 340 |     let distance = (-row_index - config::WORLD_SAFE_ROWS).max(0) as f32;
 341 |     let difficulty = (distance / config::DIFFICULTY_RAMP_ROWS).min(1.0);
 342 |
 343 |     // Board 10, 14, 15: keep the opening safe and limit hazardous rows.
 344 |     let roll = if row_index <= -config::WORLD_SAFE_ROWS
 345 |         && world.consecutive_hazards < config::WORLD_MAX_CONSECUTIVE_HAZARD_ROWS
 346 |     {
 347 |         world.rng.random_range(0..100)
 348 |     } else {
 349 |         100
 350 |     };
 351 |
 352 |     let is_road = roll < config::WORLD_ROAD_PERCENT;
 353 |     let is_rail = !is_road && roll < config::WORLD_ROAD_PERCENT + config::WORLD_RAIL_PERCENT;
 354 |     let is_river = !is_road
 355 |         && !is_rail
 356 |         && roll
 357 |             < config::WORLD_ROAD_PERCENT + config::WORLD_RAIL_PERCENT + config::WORLD_RIVER_PERCENT
 358 |         && world.consecutive_rivers < config::WORLD_MAX_CONSECUTIVE_RIVER_ROWS;
 359 |
 360 |     if is_river {
 361 |         world.consecutive_rivers += 1;
 362 |
 363 |         let mut lane = commands.entity(lane_entity);
 364 |
 365 |         lane.insert(River);
 366 |     } else {
 367 |         world.consecutive_rivers = 0;
 368 |     }
 369 |
 370 |     if is_road || is_rail || is_river {
 371 |         world.consecutive_hazards += 1;
 372 |     } else {
 373 |         world.consecutive_hazards = 0;
 374 |     }
 375 |
 376 |     if is_road {
 377 |         let mut lane = commands.entity(lane_entity);
 378 |
 379 |         lane.insert(Road);
 380 |     }
 381 |
 382 |     let material = if is_road {
 383 |         &assets.road
 384 |     } else if is_rail {
 385 |         &assets.rail_ground
 386 |     } else if is_river {
 387 |         &assets.water
 388 |     } else if row_index % 2 == 0 {
 389 |         &assets.grass[0]
 390 |     } else {
 391 |         &assets.grass[1]
 392 |     };
 393 |
 394 |     let width = (config::WORLD_MAX_X - config::WORLD_MIN_X + 1) as f32;
 395 |     let center = (config::WORLD_MIN_X + config::WORLD_MAX_X) as f32 / 2.0;
 396 |
 397 |     spawn_box(
 398 |         commands,
 399 |         lane_entity,
 400 |         &assets.cube,
 401 |         material,
 402 |         Vec3::new(center, -0.05, 0.0),
 403 |         Vec3::new(width, 0.1, 1.0),
 404 |     );
 405 |
 406 |     if is_road {
 407 |         for x in (config::WORLD_MIN_X..=config::WORLD_MAX_X).step_by(2) {
 408 |             spawn_box(
 409 |                 commands,
 410 |                 lane_entity,
 411 |                 &assets.cube,
 412 |                 &assets.stripe,
 413 |                 Vec3::new(x as f32, 0.01, 0.43),
 414 |                 Vec3::new(0.9, 0.02, 0.06),
 415 |             );
 416 |         }
 417 |
 418 |         spawn_traffic(
 419 |             commands,
 420 |             world.seed,
 421 |             assets,
 422 |             lane_entity,
 423 |             row_index,
 424 |             difficulty,
 425 |         );
 426 |         return;
 427 |     }
 428 |
 429 |     if is_rail {
 430 |         spawn_railway(commands, world.seed, assets, lane_entity, row_index);
 431 |         return;
 432 |     }
 433 |
 434 |     if is_river {
 435 |         spawn_logs(commands, world.seed, assets, lane_entity, row_index);
 436 |         return;
 437 |     }
```

Dòng 340–341 tính độ khó, chưa dùng để quyết định loại địa hình. Dòng 344–350 xác định có được rút số hay buộc `roll=100`; xem các hàng an toàn và giới hạn 3 ở task 09. Khi được rút `0..100` và không bị giới hạn sông: 352 chọn đường `0..39` (40 giá trị); 353 chọn ray `40..51` (12); 354–358 chọn sông `52..69` (18); 30 giá trị còn lại cho cỏ. Nếu chuỗi sông đã đạt 2, dải 52–69 cũng thành cỏ. Nếu đủ 3 nguy hiểm liên tiếp, cả hàng kế tiếp thành cỏ. Các phần trăm này là có điều kiện, không độc lập với lịch sử hàng trước.

Dòng 360–374 cập nhật cả hai bộ đếm sau khi xác định loại, do đó một hàng đường hoặc ray ngắt chuỗi sông nhưng tiếp tục chuỗi nguy hiểm. 376–380 gắn Road. 382–392 chọn màu; cỏ chẵn/lẻ thay đổi theo `row_index % 2`. 394–404 tạo nền chính rộng 25, cao 0,1, sâu 1; rừng và nền cỏ hai bên đã được tạo riêng ở dòng 330–337. 406–425 tạo vạch cách hai cột và gọi sinh xe; dòng 426 `return` tránh tiếp tục xử lý như cỏ. 429–432 sinh ray và thoát; 434–437 sinh gỗ và thoát. Vì hàng nguy hiểm được quyết định cùng một phép rút, không được cộng nhầm 40% đường với 52% ray.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Range|Range]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/09 - Sinh các hàng cỏ liên tục|Task 09]] · [[Codebase/Review theo task/11 - Cho xe chạy trên các hàng đường|Task 11]] →
