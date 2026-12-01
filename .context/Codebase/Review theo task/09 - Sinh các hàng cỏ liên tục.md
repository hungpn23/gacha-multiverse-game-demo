---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/config.rs"
  - "src/scene.rs"
  - ".context/Board/09 - Sinh các hàng cỏ liên tục.md"
verified_at: 2026-12-01
---

# 09 - Sinh các hàng cỏ liên tục

Thẻ gốc: [[Board/09 - Sinh các hàng cỏ liên tục|09 - Sinh các hàng cỏ liên tục]].

Mục tiêu: hiểu một bản đồ vô tận được tạo từng hàng, giới hạn ngang cố định và việc dọn dữ liệu cũ. Cùng seed và cùng thứ tự gọi bộ sinh thì bố cục sinh ra lặp lại; thời điểm nhìn thấy vật thể chuyển động còn phụ thuộc thời gian chơi.

## Đọc code theo từng đoạn

### Các import của scene

Nguồn: `src/scene.rs`, dòng 1–7.

```rust
   1 | use std::collections::HashSet;
   2 |
   3 | use bevy::{light::CascadeShadowConfigBuilder, prelude::*};
   4 | use chacha20::ChaCha8Rng;
   5 | use rand::{RngExt, SeedableRng};
   6 |
   7 | use crate::{camera::CameraRig, config, game::GameState, player::Player};
```

Dòng 1 lấy `HashSet` từ thư viện chuẩn. Dòng 3 lấy cấu hình bóng và nhóm tên Bevy thông dụng. Dòng 4–5 nhập bộ sinh `ChaCha8Rng`, trait lấy số và trait khởi tạo bằng seed; trait cho phép dùng các phương thức tương ứng trên kiểu phù hợp. Dòng 7 dùng `crate::` để lấy resource camera, config, trạng thái game và Player từ các module trong cùng chương trình. Dấu `{...}` trong `use` nhóm các đường dẫn có cùng tiền tố.

### Thông số thế giới

Nguồn: `src/config.rs`, dòng 19–34.

```rust
  19 | pub const WORLD_SEED: u64 = 20261201;
  20 | pub const WORLD_MIN_X: i32 = -12;
  21 | pub const WORLD_MAX_X: i32 = 12;
  22 | pub const WORLD_PLAYABLE_HALF_WIDTH: i32 = 5;
  23 | pub const WORLD_AHEAD_ROWS: i32 = 20;
  24 | pub const WORLD_BEHIND_ROWS: i32 = 10;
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
```

Seed 20261201; nền chính từ X=-12 đến 12, gồm 25 cột. Khu chơi từ -5 đến 5 gồm 11 cột; cây/đá lấp kín các cột biên -14 đến -6 và 6 đến 14, bao gồm hai cột nền cỏ bổ sung ở mỗi bên. Cần sẵn 20 hàng phía trước nhân vật và dọn hàng quá 10 đơn vị sau tiến độ cuộn camera; các hàng gần điểm xuất phát được bảo vệ theo điều kiện trong `spawn_lane`. 14% vật cản nền và tối đa thêm 16% theo độ khó; 8% coin; ngưỡng đường 40, ray thêm 12, sông thêm 18. Tối đa 3 hàng nguy hiểm và 2 hàng sông liên tiếp. Tỷ lệ là xác suất lựa chọn khi điều kiện cho phép, không bảo đảm chính xác trên từng nhóm nhỏ.

### WorldGen: trạng thái bộ sinh

Nguồn: `src/scene.rs`, dòng 58–79.

```rust
  58 | #[derive(Resource)]
  59 | struct WorldGen {
  60 |     seed: u64,
  61 |     rng: ChaCha8Rng,
  62 |     next_row: i32,
  63 |     consecutive_hazards: u8,
  64 |     consecutive_rivers: u8,
  65 | }
  66 |
  67 | impl Default for WorldGen {
  68 |     fn default() -> Self {
  69 |         let seed = config::WORLD_SEED;
  70 |
  71 |         Self {
  72 |             seed,
  73 |             rng: ChaCha8Rng::seed_from_u64(seed),
  74 |             next_row: config::WORLD_BEHIND_ROWS,
  75 |             consecutive_hazards: 0,
  76 |             consecutive_rivers: 0,
  77 |         }
  78 |     }
  79 | }
```

`WorldGen` lưu seed, bộ sinh `ChaCha8Rng`, chỉ số hàng kế tiếp và số hàng nguy hiểm/sông liên tiếp. `Default::default()` đọc seed từ config, `seed_from_u64(seed)` khởi tạo bộ sinh xác định, `next_row=10` để sinh từ sau nhân vật rồi giảm dần về phía trước; hai bộ đếm bằng 0. Đây là giả ngẫu nhiên có thể lặp lại, không phải rút số mới thật từ môi trường. Nếu thay code hoặc thứ tự dùng bộ sinh, cùng seed không hứa cho cùng bản đồ cũ.

### spawn_tree: hình cây dùng chung

Nguồn: `src/scene.rs`, dòng 173–197.

```rust
 173 | // Board 09: the same tree shape is used in grass and at the map edges.
 174 | fn spawn_tree(
 175 |     commands: &mut Commands,
 176 |     assets: &SceneAssets,
 177 |     parent: Entity,
 178 |     x: f32,
 179 |     height_scale: f32,
 180 | ) {
 181 |     spawn_box(
 182 |         commands,
 183 |         parent,
 184 |         &assets.cube,
 185 |         &assets.trunk,
 186 |         Vec3::new(x, 0.35 * height_scale, 0.0),
 187 |         Vec3::new(0.3, 0.7 * height_scale, 0.3),
 188 |     );
 189 |     spawn_box(
 190 |         commands,
 191 |         parent,
 192 |         &assets.cube,
 193 |         &assets.foliage,
 194 |         Vec3::new(x, height_scale, 0.0),
 195 |         Vec3::new(0.9, 0.8 * height_scale, 0.9),
 196 |     );
 197 | }
```

Dòng 174–180 nhận hàng cha, vị trí X và hệ số chiều cao. Dòng 181–188 tạo thân cây; 189–196 tạo tán cây. Cả vị trí Y lẫn chiều cao hai hộp được nhân `height_scale`, còn bề ngang giữ nguyên. Cây trong khu cỏ dùng hệ số 1; cây ở biên rút hệ số riêng nên có độ cao khác nhau. Hai hộp cùng gắn vào hàng cha và được dọn cùng hàng.

### spawn_boundaries: rừng chặn hai bên

Nguồn: `src/scene.rs`, dòng 199–260.

```rust
 199 | // Board 09: trees and rocks fill both sides outside the playable area.
 200 | fn spawn_boundaries(
 201 |     commands: &mut Commands,
 202 |     assets: &SceneAssets,
 203 |     blocked: &mut BlockedCells,
 204 |     lane: Entity,
 205 |     z_index: i32,
 206 |     seed: u64,
 207 | ) {
 208 |     let mut rng = ChaCha8Rng::seed_from_u64(seed ^ z_index as u64 ^ 90);
 209 |
 210 |     let grass = if z_index % 2 == 0 {
 211 |         &assets.grass[0]
 212 |     } else {
 213 |         &assets.grass[1]
 214 |     };
 215 |
 216 |     for (edge_x, side) in [(config::WORLD_MIN_X - 1, -1), (config::WORLD_MAX_X + 1, 1)] {
 217 |         let bank_x = edge_x as f32 + side as f32 * 0.5;
 218 |
 219 |         spawn_box(
 220 |             commands,
 221 |             lane,
 222 |             &assets.cube,
 223 |             grass,
 224 |             Vec3::new(bank_x, -0.05, 0.0),
 225 |             Vec3::new(2.0, 0.1, 1.0),
 226 |         );
 227 |     }
 228 |
 229 |     let forests = [
 230 |         (
 231 |             config::WORLD_MIN_X - 2,
 232 |             -config::WORLD_PLAYABLE_HALF_WIDTH - 1,
 233 |         ),
 234 |         (
 235 |             config::WORLD_PLAYABLE_HALF_WIDTH + 1,
 236 |             config::WORLD_MAX_X + 2,
 237 |         ),
 238 |     ];
 239 |
 240 |     for (start_x, end_x) in forests {
 241 |         for x in start_x..=end_x {
 242 |             blocked.0.insert(IVec2::new(x, z_index));
 243 |
 244 |             if rng.random_range(0..4) == 0 {
 245 |                 spawn_box(
 246 |                     commands,
 247 |                     lane,
 248 |                     &assets.cube,
 249 |                     &assets.stone,
 250 |                     Vec3::new(x as f32, 0.4, 0.0),
 251 |                     Vec3::new(0.9, 0.8, 0.9),
 252 |                 );
 253 |             } else {
 254 |                 let height_scale = rng.random_range(0.8..1.4);
 255 |
 256 |                 spawn_tree(commands, assets, lane, x as f32, height_scale);
 257 |             }
 258 |         }
 259 |     }
 260 | }
```

Dòng 200–207 nhận bộ lệnh, tài nguyên hình ảnh, tập ô chặn, hàng cha, chỉ số hàng và seed. Dòng 208 tạo bộ sinh riêng cho hàng từ seed, chỉ số hàng và 90 bằng XOR; rút cây/đá biên không tiêu thụ bộ sinh địa hình chính. Dòng 210–214 chọn màu cỏ theo hàng chẵn/lẻ.

Dòng 216–227 tạo mỗi bên một dải cỏ rộng 2 đơn vị: bên trái che các cột -14, -13; bên phải che 13, 14. Dòng 229–238 tính hai khoảng rừng gồm cả hai đầu: -14 đến -6 và 6 đến 14. Mỗi bên có 9 cột; tổng cộng mỗi hàng có 18 ô rừng, còn khu chơi là -5 đến 5.

Dòng 240–242 duyệt từng ô và thêm tọa độ vào `BlockedCells`. Dòng 244–257 rút số từ 0 đến 3: khi bằng 0 tạo đá, ba giá trị còn lại tạo cây với hệ số chiều cao từ 0,8 đến dưới 1,4. Vì vậy mỗi ô luôn có một vật cản, với xác suất chọn đá 25% và cây 75%. `start_hop` dùng cùng tập ô này để từ chối bước nhảy; `ride_logs` kiểm tra ô khi gỗ đưa nhân vật đi ngang. Các vật cản thuộc entity cha của hàng và được dọn khi hàng bị xóa. Việc thêm rừng làm thay đổi các ô đủ điều kiện sinh coin. Bộ sinh riêng giúp các lần rút của rừng không trực tiếp tiêu thụ bộ sinh địa hình, nhưng việc mở rộng số cột được duyệt vẫn có thể làm bố cục khác phiên bản cũ.

### Quy tắc chọn loại và quản lý chuỗi

Nguồn: `src/scene.rs`, dòng 316–373.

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
```

Dòng 323–328 tạo cha hàng và ID. Dòng 330 gọi `spawn_boundaries` cho mọi loại hàng, kể cả đường, ray và sông. 333–334 tính độ khó của chính hàng (task 20). 337–343: chỉ rút `0..100` khi `z_index <= -4` và chưa đủ 3 hàng nguy hiểm; `0..100` gồm 0 đến 99, không gồm 100. Trường hợp còn lại đặt 100 để không rơi vào các ngưỡng nguy hiểm. Vì vậy các hàng `-3` tới `0` an toàn ban đầu; hàng -4 **có thể** nguy hiểm. 345–351 chia dải số thành đường/ray/sông; nếu đã có 2 sông liên tiếp thì giá trị rơi vào dải sông trở thành cỏ. 353–367 cập nhật các bộ đếm: hàng không phải sông reset chuỗi sông; hàng cỏ reset chuỗi nguy hiểm. 369–373 gắn marker Road. Task 10 đi sâu vào xác suất.

### Cỏ an toàn, cây và đá

Nguồn: `src/scene.rs`, dòng 427–472.

```rust
 427 |     if is_river {
 428 |         spawn_logs(commands, world.seed, assets, lane_entity, z_index);
 429 |         return;
 430 |     }
 431 |
 432 |     if z_index > -config::WORLD_SAFE_ROWS {
 433 |         if z_index == -1 {
 434 |             spawn_coin(commands, assets, lane_entity, IVec2::new(0, z_index));
 435 |         }
 436 |
 437 |         return;
 438 |     }
 439 |
 440 |     // Keep the center column clear so there is always a route from the start.
 441 |     let obstacle_extra = difficulty * config::WORLD_OBSTACLE_EXTRA_PERCENT as f32;
 442 |     let obstacle_percent = config::WORLD_OBSTACLE_PERCENT + obstacle_extra.round() as i32;
 443 |
 444 |     for x in config::WORLD_MIN_X..=config::WORLD_MAX_X {
 445 |         if x == 0 || world.rng.random_range(0..100) >= obstacle_percent {
 446 |             continue;
 447 |         }
 448 |
 449 |         // Board 09: keep the terrain RNG sequence when the forest covers a cell.
 450 |         let is_tree = world.rng.random_range(0..2) == 0;
 451 |         let position = IVec2::new(x, z_index);
 452 |
 453 |         if blocked.0.insert(position) {
 454 |             let x = x as f32;
 455 |
 456 |             if is_tree {
 457 |                 spawn_tree(commands, assets, lane_entity, x, 1.0);
 458 |             } else {
 459 |                 spawn_box(
 460 |                     commands,
 461 |                     lane_entity,
 462 |                     &assets.cube,
 463 |                     &assets.stone,
 464 |                     Vec3::new(x, 0.2, 0.0),
 465 |                     Vec3::new(0.65, 0.4, 0.65),
 466 |                 );
 467 |             }
 468 |         }
 469 |     }
 470 |
 471 |     spawn_coins(commands, world.seed, blocked, assets, lane_entity, z_index);
 472 | }
```

Dòng 427–430 xử lý sông rồi return; tương tự các nhánh đường/ray trước đó. 432–438: trên hàng an toàn, riêng hàng -1 luôn có một coin tại X=0 rồi kết thúc. Dòng 441–447 tính tỷ lệ và xét các cột nền chính, bỏ qua cột giữa. Với ô được chọn, 450 rút loại cây/đá, 451–453 thử thêm ô vào tập chặn; nếu ô đã được rừng biên chiếm thì không tạo thêm vật cản. Việc rút trước khi kiểm tra trùng giữ lần rút loại vật cản cho ô được chọn, kể cả ô đã có rừng; thay đổi phạm vi cột vẫn có thể thay đổi chuỗi rút so với phiên bản cũ. Dòng 456–467 sinh cây hoặc đá cho ô mới; 471 rải coin bằng bộ sinh riêng sau khi biết ô nào bị chặn. Cột giữa không có cây/đá **không** bảo đảm an toàn tức thời khi đi xuyên đường, ray hoặc sông.

### update_world và reset_world

Nguồn: `src/scene.rs`, dòng 937–978.

```rust
 937 | fn update_world(
 938 |     mut commands: Commands,
 939 |     mut world: ResMut<WorldGen>,
 940 |     mut blocked: ResMut<BlockedCells>,
 941 |     assets: Res<SceneAssets>,
 942 |     lanes: Query<(Entity, &Lane)>,
 943 |     player: Single<&Player>,
 944 |     camera: Res<CameraRig>,
 945 | ) {
 946 |     for (entity, lane) in &lanes {
 947 |         if lane.z_index as f32 > camera.scroll_z + config::WORLD_BEHIND_ROWS as f32 {
 948 |             blocked.0.retain(|cell| cell.y != lane.z_index);
 949 |             commands.entity(entity).despawn();
 950 |         }
 951 |     }
 952 |
 953 |     let furthest_needed = player.grid_position.y - config::WORLD_AHEAD_ROWS;
 954 |
 955 |     while world.next_row >= furthest_needed {
 956 |         let z_index = world.next_row;
 957 |
 958 |         spawn_lane(&mut commands, &mut world, &mut blocked, &assets, z_index);
 959 |         world.next_row -= 1;
 960 |     }
 961 | }
 962 |
 963 | fn reset_world(
 964 |     mut commands: Commands,
 965 |     lanes: Query<Entity, With<Lane>>,
 966 |     mut world: ResMut<WorldGen>,
 967 |     mut blocked: ResMut<BlockedCells>,
 968 | ) {
 969 |     for entity in &lanes {
 970 |         commands.entity(entity).despawn();
 971 |     }
 972 |
 973 |     blocked.0.clear();
 974 |     world.rng = ChaCha8Rng::seed_from_u64(world.seed);
 975 |     world.next_row = config::WORLD_BEHIND_ROWS;
 976 |     world.consecutive_hazards = 0;
 977 |     world.consecutive_rivers = 0;
 978 | }
```

Dòng 937–945 nhận dữ liệu cần thiết. 946–951 duyệt hàng cũ: nếu `lane.z_index > camera.scroll_z + 10`, xóa ô chặn của hàng đó và xếp xóa hàng. 953 tính `furthest_needed = player.grid_position.y - 20`; 955–960: trong khi `next_row >= furthest_needed`, sinh hàng rồi giảm `next_row` đi 1. Ví dụ ở ô Z=0, ban đầu sinh từ 10 xuống -20 bao gồm cả hai đầu. Các entity con thuộc hàng đi theo vòng đời hàng. Camera tự tiến và người chơi có thể có tiến độ khác nhau; điều kiện sinh dùng ô nhân vật, điều kiện dọn dùng camera.

Dòng 963–978 reset khi rời GameOver: xếp xóa tất cả hàng, xóa tập ô chặn, dựng lại RNG bằng seed cũ, đưa `next_row` về 10 và reset hai bộ đếm. Nó không xóa tài sản, ánh sáng hay camera; các hệ thống tương ứng đặt lại dữ liệu khác.

## Theo dõi một vòng đời hàng

Ví dụ tại đầu lượt `next_row=10`, ô nhân vật Z=0. System tính giới hạn phía trước `0−20=-20`, sinh lần lượt `10, 9, …, -20`, rồi giữ `next_row=-21` cho lần cập nhật sau. Khi nhân vật tới Z=-1, giới hạn mới là -21, nên chỉ cần sinh thêm hàng -21 nếu nó chưa tồn tại. Trong khi đó, nếu `scroll_z=-5`, một hàng có `z_index > -5+10=5` đủ điều kiện dọn. Hai phép tính dùng hai đầu vào khác nhau, vì vậy đừng mô tả hệ thống như lúc nào cũng giữ chính xác 31 hàng.

Khi reset, seed và thứ tự sinh về đầu, nhưng tín hiệu tàu, vị trí xe/gỗ ở thời điểm ông nhìn thấy còn bị ảnh hưởng bởi thời gian đã trôi. Tính xác định của dữ liệu sinh không đồng nghĩa toàn bộ các frame chơi lại giống hệt nhau.

## Đọc thêm kiến thức liên quan

Khái niệm liên quan: [[Knowledge/Rust/ChaCha8Rng|ChaCha8Rng]], [[Knowledge/Rust/u64|u64]].

Tham khảo thêm: [[Knowledge/Rust/while|while]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/HashSet|HashSet]], [[Knowledge/Rust/Range|Range]], [[Knowledge/Rust/Closure|Closure]], [[Knowledge/Rust/as|as]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/08 - Camera tự tiến và thua khi bị bỏ lại|Task 08]] · [[Codebase/Review theo task/10 - Sinh hàng đường xen kẽ cỏ|Task 10]] →
