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

Nguồn: `src/scene.rs`, dòng 14–24.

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
  24 |
```

`Lane` lưu chỉ số hàng. `Road` và `River` là marker component không có trường; sự có mặt của marker dùng để nhận biết loại hàng. Ray không có marker riêng trong đoạn này: hình ray và tàu được sinh theo nhánh tương ứng. Đừng suy ra `Road` tự chứa danh sách xe.

### spawn_lane: chia ngưỡng xác suất

Nguồn: `src/scene.rs`, dòng 299–399.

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
 331 |     if is_river {
 332 |         world.consecutive_rivers += 1;
 333 |         let mut lane = commands.entity(lane_entity);
 334 |         lane.insert(River);
 335 |     } else {
 336 |         world.consecutive_rivers = 0;
 337 |     }
 338 |     if is_road || is_rail || is_river {
 339 |         world.consecutive_hazards += 1;
 340 |     } else {
 341 |         world.consecutive_hazards = 0;
 342 |     }
 343 |     if is_road {
 344 |         let mut lane = commands.entity(lane_entity);
 345 |         lane.insert(Road);
 346 |     }
 347 |     let material = if is_road {
 348 |         &assets.road
 349 |     } else if is_rail {
 350 |         &assets.rail_ground
 351 |     } else if is_river {
 352 |         &assets.water
 353 |     } else if z_index % 2 == 0 {
 354 |         &assets.grass[0]
 355 |     } else {
 356 |         &assets.grass[1]
 357 |     };
 358 |     let width = (config::WORLD_MAX_X - config::WORLD_MIN_X + 1) as f32;
 359 |     let center = (config::WORLD_MIN_X + config::WORLD_MAX_X) as f32 / 2.0;
 360 |     spawn_box(
 361 |         commands,
 362 |         lane_entity,
 363 |         &assets.cube,
 364 |         material,
 365 |         Vec3::new(center, -0.05, 0.0),
 366 |         Vec3::new(width, 0.1, 1.0),
 367 |     );
 368 |
 369 |     if is_road {
 370 |         for x in (config::WORLD_MIN_X..=config::WORLD_MAX_X).step_by(2) {
 371 |             spawn_box(
 372 |                 commands,
 373 |                 lane_entity,
 374 |                 &assets.cube,
 375 |                 &assets.stripe,
 376 |                 Vec3::new(x as f32, 0.01, 0.43),
 377 |                 Vec3::new(0.9, 0.02, 0.06),
 378 |             );
 379 |         }
 380 |         spawn_traffic(
 381 |             commands,
 382 |             world.seed,
 383 |             assets,
 384 |             lane_entity,
 385 |             z_index,
 386 |             difficulty,
 387 |         );
 388 |         return;
 389 |     }
 390 |
 391 |     if is_rail {
 392 |         spawn_railway(commands, world.seed, assets, lane_entity, z_index);
 393 |         return;
 394 |     }
 395 |
 396 |     if is_river {
 397 |         spawn_logs(commands, world.seed, assets, lane_entity, z_index);
 398 |         return;
 399 |     }
```

Dòng 314–315 tính độ khó, chưa dùng để quyết định loại địa hình. Dòng 317–323 xác định có được rút số hay buộc `roll=100`; xem các hàng an toàn và giới hạn 3 ở task 09. Khi được rút `0..100` và không bị giới hạn sông: 324 chọn đường `0..39` (40 giá trị); 325 chọn ray `40..51` (12); 326–330 chọn sông `52..69` (18); 30 giá trị còn lại cho cỏ. Nếu chuỗi sông đã đạt 2, dải 52–69 cũng thành cỏ. Nếu đủ 3 nguy hiểm liên tiếp, cả hàng kế tiếp thành cỏ. Các phần trăm này là có điều kiện, không độc lập với lịch sử hàng trước.

Dòng 331–342 cập nhật cả hai bộ đếm sau khi xác định loại, do đó một hàng đường hoặc ray ngắt chuỗi sông nhưng tiếp tục chuỗi nguy hiểm. 343–346 gắn Road. 347–357 chọn màu; cỏ chẵn/lẻ thay đổi theo `z_index % 2`. 358–367 tạo nền chính rộng 25, cao 0,1, sâu 1; rừng và nền cỏ hai bên đã được tạo riêng ở dòng 312. 369–387 tạo vạch cách hai cột và gọi sinh xe; dòng 388 `return` tránh tiếp tục xử lý như cỏ. 391–394 sinh ray và thoát; 396–399 sinh gỗ và thoát. Vì hàng nguy hiểm được quyết định cùng một phép rút, không được cộng nhầm 40% đường với 52% ray.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/Range|Range]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/09 - Sinh các hàng cỏ liên tục|Task 09]] · [[Codebase/Review theo task/11 - Cho xe chạy trên các hàng đường|Task 11]] →
