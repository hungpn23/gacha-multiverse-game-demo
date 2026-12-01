---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/player.rs"
  - "src/scene.rs"
  - ".context/Board/06 - Chặn ô có cây đá và giới hạn phía sau.md"
verified_at: 2026-12-01
---

# 06 - Chặn ô có cây đá và giới hạn phía sau

Thẻ gốc: [[Board/06 - Chặn ô có cây đá và giới hạn phía sau|06 - Chặn ô có cây đá và giới hạn phía sau]].

Mục tiêu: xem các điều kiện từ chối một bước nhảy. Mỗi bước được kiểm tra trước khi tạo hoạt ảnh; giới hạn trái/phải và mép màn hình là hai cơ chế khác nhau.

## Đọc code theo từng đoạn

### BlockedCells: tập ô đã bị chiếm

Nguồn: `src/scene.rs`, dòng 9–17.

```rust
   9 | pub struct ScenePlugin;
  10 |
  11 | #[derive(Default, Resource)]
  12 | pub(crate) struct BlockedCells(pub(crate) HashSet<IVec2>);
  13 |
  14 | #[derive(Component)]
  15 | struct Lane {
  16 |     z_index: i32,
  17 | }
```

`BlockedCells` là resource bọc `HashSet<IVec2>`; `.0` truy cập trường duy nhất của tuple struct. `HashSet` lưu các ô duy nhất và cho phép kiểm tra một ô có thuộc tập hay không. Mỗi ô là `(x,z_index)` dưới dạng hai số nguyên. `Lane` giữ số hàng cho entity cha. Cây/đá được thêm vào tập khi sinh và bị gỡ khi dọn hàng, không phải lấy hình 3D rồi tính va chạm liên tục.

### start_hop: quyết định có được nhảy hay không

Nguồn: `src/player.rs`, dòng 34–79.

```rust
  34 | impl Player {
  35 |     pub(crate) fn is_hopping(&self) -> bool {
  36 |         self.hop.is_some()
  37 |     }
  38 |
  39 |     fn start_hop(
  40 |         &mut self,
  41 |         direction: IVec2,
  42 |         position: Vec3,
  43 |         blocked: &BlockedCells,
  44 |         camera: &Camera,
  45 |         camera_transform: &GlobalTransform,
  46 |     ) {
  47 |         let destination = self.grid_position + direction;
  48 |
  49 |         // Board 09: visible edge obstacles use the same blocked-cell check.
  50 |         if blocked.0.contains(&destination) {
  51 |             return;
  52 |         }
  53 |
  54 |         if direction.y > 0 {
  55 |             let Some(viewport) = camera.logical_viewport_rect() else {
  56 |                 return;
  57 |             };
  58 |
  59 |             let world_position = Vec3::new(destination.x as f32, 0.0, destination.y as f32);
  60 |
  61 |             let Ok(screen_position) = camera.world_to_viewport(camera_transform, world_position)
  62 |             else {
  63 |                 return;
  64 |             };
  65 |
  66 |             if screen_position.y >= viewport.max.y {
  67 |                 return;
  68 |             }
  69 |         }
  70 |
  71 |         self.hop = Some(Hop {
  72 |             from: position,
  73 |             to: Vec3::new(destination.x as f32, 0.0, destination.y as f32),
  74 |             destination,
  75 |             elapsed: 0.0,
  76 |         });
  77 |         self.riding = None;
  78 |     }
  79 | }
```

Dòng 35–37: `is_hopping()` trả `bool` dựa trên `self.hop.is_some()`. `&self` mượn nhân vật chỉ đọc. Dòng 39–46: `&mut self` cho phép sửa trạng thái nhảy; các đối số còn lại là hướng, vị trí hiện tại, ô chặn, camera và transform toàn cục camera.

Dòng 47 tính ô đích bằng phép cộng từng thành phần. Dòng 50 dùng `contains(&destination)` để từ chối ô có cây/đá, bao gồm rừng biên đã được thêm vào tập chặn. Khu chơi nằm từ X=-5 đến X=5; ô X=-6 và X=6 thuộc rừng nên bị chặn giống các cây/đá khác. Chi tiết sinh rừng ở task 09. Dòng 54 chỉ kiểm tra mép dưới khi `direction.y > 0` tức bước lùi. Dòng 55: `Some(viewport)` lấy vùng nhìn nếu có; nếu `None`, `else { return }` từ chối bước lùi. Dòng 59 dựng tọa độ thế giới ở chiều cao 0. Dòng 61 chuyển sang tọa độ màn hình, nếu `Err` thì cũng từ chối. Dòng 66: Y màn hình tăng xuống dưới; chạm hoặc vượt mép dưới `>= max.y` thì bị chặn.

Dòng 71–76 chỉ chạy sau mọi kiểm tra: tạo `Some(Hop)` với vị trí đầu, đích, ô đích và thời gian 0. Dòng 77 bỏ trạng thái cưỡi gỗ để bước nhảy tự di chuyển. Xem [[Knowledge/Game-Development/3D coordinates|tọa độ]], [[Knowledge/Game-Development/Collision|va chạm]].

### Thêm và xóa ô chặn theo vòng đời hàng

Nguồn: `src/scene.rs`, dòng 440–471.

```rust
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
```

Vòng `for` xét các cột nền chính từ -12 đến 12. Cột 0 luôn bỏ qua; ô khác chỉ được chọn nếu lần rút số nằm trong tỷ lệ tương ứng. `continue` bỏ phần còn lại của lượt lặp, không kết thúc hàm. Code vẫn rút loại cây/đá cho ô được chọn trước khi gọi `insert`; nếu ô đã thuộc rừng biên, `insert` trả về `false` và không tạo thêm vật cản trùng. Riêng rừng biên được ghi vào tập khi sinh từng hàng như task 09 giải thích.

### Dọn ô chặn của hàng cũ

Nguồn: `src/scene.rs`, dòng 937–951.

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
```

Hàm nhận camera, bộ sinh, nhân vật và danh sách hàng; vòng 946–950 xét các hàng đã ở sau giới hạn dọn. `retain(|cell| cell.y != lane.z_index)` giữ các ô không thuộc hàng bị xóa; sau đó xếp lệnh xóa entity hàng. Dấu `|cell|` khai báo tham số của closure; nó chạy cho từng phần tử trong tập. Xem toàn bộ cơ chế sinh/dọn ở task 09.

## Đọc thêm kiến thức liên quan

Tham khảo thêm: [[Knowledge/Rust/if let|if let]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/HashSet|HashSet]], [[Knowledge/Rust/Option|Option]], [[Knowledge/Rust/Result|Result]], [[Knowledge/Rust/let else|let else]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/05 - Nhảy theo ô và nhận lệnh liên tiếp|Task 05]] · [[Codebase/Review theo task/07 - Camera theo dõi tiến độ nhân vật|Task 07]] →
