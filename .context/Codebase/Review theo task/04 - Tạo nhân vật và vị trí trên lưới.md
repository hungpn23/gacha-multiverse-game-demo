---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/player.rs"
  - ".context/Board/04 - Tạo nhân vật và vị trí trên lưới.md"
verified_at: 2026-12-01
---

# 04 - Tạo nhân vật và vị trí trên lưới

Thẻ gốc: [[Board/04 - Tạo nhân vật và vị trí trên lưới|04 - Tạo nhân vật và vị trí trên lưới]].

Mục tiêu: hiểu nhân vật được cấu tạo từ các hộp và vì sao vị trí trên lưới khác vị trí hình ảnh trong thế giới.

## Đọc code theo từng đoạn

### Dữ liệu Player và Hop

Nguồn: `src/player.rs`, dòng 1–32.

```rust
   1 | use bevy::prelude::*;
   2 |
   3 | use crate::{
   4 |     config,
   5 |     game::GameState,
   6 |     scene::{BlockedCells, matte_material},
   7 | };
   8 |
   9 | pub struct PlayerPlugin;
  10 |
  11 | impl Plugin for PlayerPlugin {
  12 |     fn build(&self, app: &mut App) {
  13 |         app.add_systems(Startup, spawn_player);
  14 |         app.add_systems(Update, move_player.run_if(in_state(GameState::Playing)));
  15 |         app.add_systems(OnExit(GameState::GameOver), reset_player);
  16 |     }
  17 | }
  18 |
  19 | #[derive(Component)]
  20 | pub(crate) struct Player {
  21 |     pub(crate) grid_position: IVec2,
  22 |     pub(crate) riding: Option<Entity>,
  23 |     hop: Option<Hop>,
  24 |     buffered_direction: Option<IVec2>,
  25 | }
  26 |
  27 | struct Hop {
  28 |     from: Vec3,
  29 |     to: Vec3,
  30 |     destination: IVec2,
  31 |     elapsed: f32,
  32 | }
```

Dòng 1–7 import kiểu Bevy và module dùng chung. Dòng 9–17 đăng ký: tạo nhân vật lúc Startup, xử lý di chuyển khi Playing và reset lúc rời GameOver. Dòng 19–25: `#[derive(Component)]` cho phép gắn `Player` lên entity. `grid_position: IVec2` giữ hai số nguyên `(x,hàng)`; `riding: Option<Entity>` có thể là `Some(id)` khi đứng trên gỗ hoặc `None`; `hop` và `buffered_direction` cũng có thể vắng mặt. Đây là trạng thái gameplay, không phải bản thân hình gà.

Dòng 27–32: `Hop` giữ điểm xuất phát/đích ba chiều, ô đích và thời gian đã trôi. Hai loại vị trí cùng tồn tại vì hình cần đi qua điểm trung gian trong khi ô logic chỉ được cập nhật khi nhảy hoàn tất. `pub(crate)` giới hạn nơi được truy cập. Xem [[Knowledge/Rust/Struct|struct]], [[Knowledge/Rust/i32|i32]], [[Knowledge/Bevy/Vec3|Vec3]].

### spawn_part: một phần cơ thể

Nguồn: `src/player.rs`, dòng 177–194.

```rust
 177 | fn spawn_part(
 178 |     commands: &mut Commands,
 179 |     parent: Entity,
 180 |     mesh: &Handle<Mesh>,
 181 |     material: &Handle<StandardMaterial>,
 182 |     position: Vec3,
 183 |     size: Vec3,
 184 | ) {
 185 |     let mut transform = Transform::from_translation(position);
 186 |
 187 |     transform.scale = size;
 188 |     commands.spawn((
 189 |         Mesh3d(mesh.clone()),
 190 |         MeshMaterial3d(material.clone()),
 191 |         transform,
 192 |         ChildOf(parent),
 193 |     ));
 194 | }
```

Mỗi tham số ghi tên và kiểu; `&mut Commands` cho phép xếp lệnh, `parent: Entity` là ID của nhân vật, hai `&Handle` chỉ mượn tài nguyên. Dòng 185–187 tạo vị trí tương đối và kích thước; 188–193 gắn mesh, vật liệu, transform và quan hệ con vào entity mới. Vì phần thân là con, dịch entity cha sẽ kéo cả các phần theo. `Vec3` giữ ba tọa độ; `ChildOf` không biến phần con thành biến trường trong `Player`.

### spawn_player: ghép thân, đầu, mỏ, mắt

Nguồn: `src/player.rs`, dòng 196–260.

```rust
 196 | fn spawn_player(
 197 |     mut commands: Commands,
 198 |     mut meshes: ResMut<Assets<Mesh>>,
 199 |     mut materials: ResMut<Assets<StandardMaterial>>,
 200 | ) {
 201 |     let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
 202 |     let body = matte_material(&mut materials, Color::srgb(0.95, 0.95, 0.91));
 203 |     let beak = matte_material(&mut materials, Color::srgb(0.95, 0.48, 0.08));
 204 |     let eye = matte_material(&mut materials, Color::srgb(0.03, 0.03, 0.03));
 205 |
 206 |     let player = Player {
 207 |         grid_position: IVec2::ZERO,
 208 |         riding: None,
 209 |         hop: None,
 210 |         buffered_direction: None,
 211 |     };
 212 |     // The second grid coordinate maps to Z; forward is negative Z.
 213 |     let position = Vec3::new(
 214 |         player.grid_position.x as f32,
 215 |         0.0,
 216 |         player.grid_position.y as f32,
 217 |     );
 218 |     let entity = commands.spawn((
 219 |         player,
 220 |         Transform::from_translation(position),
 221 |         Visibility::default(),
 222 |     ));
 223 |     let player_entity = entity.id();
 224 |
 225 |     spawn_part(
 226 |         &mut commands,
 227 |         player_entity,
 228 |         &cube,
 229 |         &body,
 230 |         Vec3::new(0.0, 0.35, 0.0),
 231 |         Vec3::new(0.7, 0.7, 0.7),
 232 |     );
 233 |     spawn_part(
 234 |         &mut commands,
 235 |         player_entity,
 236 |         &cube,
 237 |         &body,
 238 |         Vec3::new(0.0, 0.9, -0.1),
 239 |         Vec3::new(0.52, 0.48, 0.52),
 240 |     );
 241 |     spawn_part(
 242 |         &mut commands,
 243 |         player_entity,
 244 |         &cube,
 245 |         &beak,
 246 |         Vec3::new(0.0, 0.9, -0.42),
 247 |         Vec3::new(0.24, 0.16, 0.22),
 248 |     );
 249 |
 250 |     for x in [-0.27, 0.27] {
 251 |         spawn_part(
 252 |             &mut commands,
 253 |             player_entity,
 254 |             &cube,
 255 |             &eye,
 256 |             Vec3::new(x, 1.0, -0.18),
 257 |             Vec3::new(0.04, 0.1, 0.1),
 258 |         );
 259 |     }
 260 | }
```

- Dòng 196–200: system nhận kho mesh/vật liệu có thể sửa. Dòng 201 tạo một khối đơn vị; 202–204 tạo vật liệu trắng, cam và gần đen dùng chung.
- Dòng 206–211 khởi tạo ô (0,0), chưa đứng trên gỗ, chưa nhảy, chưa có lệnh đệm. Dòng 212–217: ô `(grid.x, grid.y)` ánh xạ thành `(x, 0, z)`; tiến về trước là Z âm. `as f32` đổi số nguyên tọa độ sang số thực để vẽ; trục Y của lưới không phải trục chiều cao Y trong không gian 3D.
- Dòng 218–223 tạo entity cha, gắn `Player`, transform và visibility rồi lấy ID. Không gắn mesh cho cha; hình là các entity con. `Visibility::default()` không phải một phép đo vị trí.
- Dòng 225–248 lần lượt tạo thân tâm `(0,.35,0)` cỡ `(.7,.7,.7)`, đầu `(0,.9,-.1)`, mỏ `(0,.9,-.42)`; dấu âm Z đặt mỏ về phía trước. Dòng 250–259 lặp `x` qua `[-.27,.27]`, tạo hai mắt đối xứng. Các giá trị là tọa độ **cục bộ** của con; khi cha dịch, các phần vẫn giữ vị trí tương đối.

## Phân biệt ô và vị trí vẽ bằng một ví dụ

Nhân vật bắt đầu tại ô `(0,0)` nên entity cha ở thế giới `(0,0,0)`. Thân có tâm cục bộ `(0,.35,0)`: vị trí thế giới ban đầu cũng gần `(0,.35,0)`. Khi cha di chuyển tới `(2,0,-3)` và giả sử không xoay/scale cha, tâm thân trở thành `(2,.35,-3)`. Mỏ có Z cục bộ âm nên đi cùng cha nhưng vẫn nằm về phía trước nó. Trong một bước nhảy, transform có thể ở giữa hai ô, còn `grid_position` vẫn là ô trước cho tới khi đáp; vì vậy không thay thế hai dữ liệu này cho nhau.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/IVec2|IVec2]], [[Knowledge/Bevy/ChildOf|ChildOf]], [[Knowledge/Rust/Option|Option]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/03 - Dựng các hàng tĩnh và ánh sáng|Task 03]] · [[Codebase/Review theo task/05 - Nhảy theo ô và nhận lệnh liên tiếp|Task 05]] →
