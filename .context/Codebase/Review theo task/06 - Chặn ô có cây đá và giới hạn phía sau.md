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

Nguồn: `src/player.rs`, dòng 44–77.

```rust
  44 | impl Player {
  45 |     pub(crate) fn is_hopping(&self) -> bool {
  46 |         self.hop.is_some()
  47 |     }
  48 |
  49 |     #[rustfmt::skip]
  50 |     fn start_hop(
  51 |         &mut self,
  52 |         direction: IVec2,
  53 |         position: Vec3,
  54 |         blocked: &BlockedCells,
  55 |         camera: &Camera,
  56 |         camera_transform: &GlobalTransform,
  57 |     ) {
  58 |         let destination = self.grid_position + direction;
  59 |         // Board 09: visible edge obstacles use the same blocked-cell check.
  60 |         if blocked.0.contains(&destination) { return; }
  61 |
  62 |         if direction.y > 0 {
  63 |             let Some(viewport) = camera.logical_viewport_rect() else { return };
  64 |             let world_position = Vec3::new(destination.x as f32, 0.0, destination.y as f32);
  65 |             let Ok(screen_position) = camera.world_to_viewport(camera_transform, world_position) else { return };
  66 |             if screen_position.y >= viewport.max.y { return; }
  67 |         }
  68 |
  69 |         self.hop = Some(Hop {
  70 |             from: position,
  71 |             to: Vec3::new(destination.x as f32, 0.0, destination.y as f32),
  72 |             destination,
  73 |             elapsed: 0.0,
  74 |         });
  75 |         self.riding = None;
  76 |     }
  77 | }
```

Dòng 45–47: `is_hopping()` trả `bool` dựa trên `self.hop.is_some()`. `&self` mượn nhân vật chỉ đọc. Dòng 50–57: `&mut self` cho phép sửa trạng thái nhảy; các đối số còn lại là hướng, vị trí hiện tại, ô chặn, camera và transform toàn cục camera.

Dòng 58 tính ô đích bằng phép cộng từng thành phần. Dòng 60 dùng `contains(&destination)` để từ chối ô có cây/đá, bao gồm rừng biên đã được thêm vào tập chặn. Khu chơi nằm từ X=-5 đến X=5; ô X=-6 và X=6 thuộc rừng nên bị chặn giống các cây/đá khác. Chi tiết sinh rừng ở task 09. Dòng 62 chỉ kiểm tra mép dưới khi `direction.y > 0` tức bước lùi. Dòng 63: `Some(viewport)` lấy vùng nhìn nếu có; nếu `None`, `else { return }` từ chối bước lùi. Dòng 64 dựng tọa độ thế giới ở chiều cao 0. Dòng 65 chuyển sang tọa độ màn hình, nếu `Err` thì cũng từ chối. Dòng 66: Y màn hình tăng xuống dưới; chạm hoặc vượt mép dưới `>= max.y` thì bị chặn.

Dòng 69–74 chỉ chạy sau mọi kiểm tra: tạo `Some(Hop)` với vị trí đầu, đích, ô đích và thời gian 0. Dòng 75 bỏ trạng thái cưỡi gỗ để bước nhảy tự di chuyển. Xem [[Knowledge/Game-Development/3D coordinates|tọa độ]], [[Knowledge/Game-Development/Collision|va chạm]].

### Thêm và xóa ô chặn theo vòng đời hàng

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

Vòng `for` xét các cột nền chính từ -12 đến 12. Cột 0 luôn bỏ qua; ô khác chỉ được chọn nếu lần rút số nằm trong tỷ lệ tương ứng. `continue` bỏ phần còn lại của lượt lặp, không kết thúc hàm. Code vẫn rút loại cây/đá cho ô được chọn trước khi gọi `insert`; nếu ô đã thuộc rừng biên, `insert` trả về `false` và không tạo thêm vật cản trùng. Riêng rừng biên được ghi vào tập khi sinh từng hàng như task 09 giải thích.

### Dọn ô chặn của hàng cũ

Nguồn: `src/scene.rs`, dòng 831–845.

```rust
 831 | fn update_world(
 832 |     mut commands: Commands,
 833 |     mut world: ResMut<WorldGen>,
 834 |     mut blocked: ResMut<BlockedCells>,
 835 |     assets: Res<SceneAssets>,
 836 |     lanes: Query<(Entity, &Lane)>,
 837 |     player: Single<&Player>,
 838 |     camera: Res<CameraRig>,
 839 | ) {
 840 |     for (entity, lane) in &lanes {
 841 |         if lane.z_index as f32 > camera.scroll_z + config::WORLD_BEHIND_ROWS as f32 {
 842 |             blocked.0.retain(|cell| cell.y != lane.z_index);
 843 |             commands.entity(entity).despawn();
 844 |         }
 845 |     }
```

Hàm nhận camera, bộ sinh, nhân vật và danh sách hàng; vòng 840–844 xét các hàng đã ở sau giới hạn dọn. `retain(|cell| cell.y != lane.z_index)` giữ các ô không thuộc hàng bị xóa; sau đó xếp lệnh xóa entity hàng. Dấu `|cell|` khai báo tham số của closure; nó chạy cho từng phần tử trong tập. Xem toàn bộ cơ chế sinh/dọn ở task 09.

## Đọc thêm kiến thức liên quan

Tham khảo thêm: [[Knowledge/Rust/if let|if let]].

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Rust/HashSet|HashSet]], [[Knowledge/Rust/Option|Option]], [[Knowledge/Rust/Result|Result]], [[Knowledge/Rust/let else|let else]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/05 - Nhảy theo ô và nhận lệnh liên tiếp|Task 05]] · [[Codebase/Review theo task/07 - Camera theo dõi tiến độ nhân vật|Task 07]] →
