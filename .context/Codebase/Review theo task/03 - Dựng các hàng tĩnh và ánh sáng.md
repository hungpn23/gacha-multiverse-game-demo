---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - "src/scene.rs"
  - ".context/Board/03 - Dựng các hàng tĩnh và ánh sáng.md"
verified_at: 2026-12-01
---

# 03 - Dựng các hàng tĩnh và ánh sáng

Thẻ gốc: [[Board/03 - Dựng các hàng tĩnh và ánh sáng|03 - Dựng các hàng tĩnh và ánh sáng]].

Task ban đầu dựng cảnh tĩnh. Bây giờ địa hình được sinh theo hàng; chương này giải thích hình khối, vật liệu và ánh sáng đang được tái sử dụng trong cảnh hiện tại.

## Đọc code theo từng đoạn

### Thiết lập chung của cảnh

Nguồn: `src/scene.rs`, dòng 81–111.

```rust
  81 | #[derive(Resource)]
  82 | struct SceneAssets {
  83 |     cube: Handle<Mesh>,
  84 |     grass: [Handle<StandardMaterial>; 2],
  85 |     road: Handle<StandardMaterial>,
  86 |     stripe: Handle<StandardMaterial>,
  87 |     rail_ground: Handle<StandardMaterial>,
  88 |     rail_metal: Handle<StandardMaterial>,
  89 |     water: Handle<StandardMaterial>,
  90 |     coin: Handle<StandardMaterial>,
  91 |     signal: Handle<StandardMaterial>,
  92 |     vehicle_colors: [Handle<StandardMaterial>; 3],
  93 |     vehicle_window: Handle<StandardMaterial>,
  94 |     wheel: Handle<StandardMaterial>,
  95 |     trunk: Handle<StandardMaterial>,
  96 |     foliage: Handle<StandardMaterial>,
  97 |     stone: Handle<StandardMaterial>,
  98 | }
  99 |
 100 | impl Plugin for ScenePlugin {
 101 |     fn build(&self, app: &mut App) {
 102 |         app.init_resource::<BlockedCells>();
 103 |         app.init_resource::<WorldGenerator>();
 104 |         app.init_resource::<CoinCount>();
 105 |         app.insert_resource(ClearColor(Color::srgb(0.75, 0.86, 0.91)));
 106 |         app.insert_resource(GlobalAmbientLight {
 107 |             brightness: 250.0,
 108 |             ..default()
 109 |         });
 110 |         app.add_systems(Startup, setup_scene);
 111 |         app.add_systems(Startup, show_coin_count);
```

Dòng 81–98: `SceneAssets` giữ các `Handle` trỏ đến mesh và vật liệu đã đăng ký; mảng `[...; 2]` có đúng hai màu cỏ, `[...; 3]` ba màu xe. Handle là tham chiếu quản lý tài nguyên, không phải bản sao hình 3D. Dòng 100–104: plugin tạo dữ liệu ô chặn, bộ sinh thế giới và số coin nếu chưa có. Dòng 105 đặt màu nền, 106–109 đặt ánh sáng môi trường với độ sáng 250 và các trường còn lại mặc định. Dòng 110–111 đăng ký tạo cảnh và chữ coin khi khởi động. Xem [[Knowledge/Bevy/Assets|Assets]], [[Knowledge/Bevy/Color|Color]], [[Knowledge/Rust/Array|array]].

### matte_material và spawn_box: tái sử dụng tài nguyên

Nguồn: `src/scene.rs`, dòng 141–171.

```rust
 141 | pub(crate) fn matte_material(
 142 |     materials: &mut Assets<StandardMaterial>,
 143 |     color: Color,
 144 | ) -> Handle<StandardMaterial> {
 145 |     materials.add(StandardMaterial {
 146 |         base_color: color,
 147 |         perceptual_roughness: 1.0,
 148 |         metallic: 0.0,
 149 |         reflectance: 0.1,
 150 |         ..default()
 151 |     })
 152 | }
 153 |
 154 | fn spawn_box(
 155 |     commands: &mut Commands,
 156 |     parent: Entity,
 157 |     mesh: &Handle<Mesh>,
 158 |     material: &Handle<StandardMaterial>,
 159 |     position: Vec3,
 160 |     size: Vec3,
 161 | ) {
 162 |     let mut transform = Transform::from_translation(position);
 163 |
 164 |     transform.scale = size;
 165 |     commands.spawn((
 166 |         Mesh3d(mesh.clone()),
 167 |         MeshMaterial3d(material.clone()),
 168 |         transform,
 169 |         ChildOf(parent),
 170 |     ));
 171 | }
```

Dòng 141–152: nhận quyền sửa kho vật liệu và một màu; `materials.add(...)` đăng ký `StandardMaterial` rồi trả `Handle`. `base_color` là màu; `perceptual_roughness: 1.0` làm bề mặt nhám, `metallic: 0.0` không có tính kim loại, `reflectance: 0.1` giảm phản xạ; `..default()` điền các trường còn lại. Không có `;` sau biểu thức cuối vì giá trị được trả về.

Dòng 154–171: `spawn_box` nhận lệnh, entity cha, handle mesh/vật liệu, vị trí và kích thước. Dòng 162 tạo transform tại vị trí, 164 gán scale; 165–170 xếp lệnh tạo entity có mesh, vật liệu, transform và `ChildOf(parent)`. `clone()` ở đây sao chép handle để mỗi entity giữ tham chiếu tới cùng asset, không phải tự nhân bản mesh. Transform của con tính tương đối theo cha: ví dụ một vạch đặt Z=0.43 dưới hàng Z=-5 xuất hiện quanh Z=-4.57. Quan hệ cha-con cũng liên quan việc dọn cả hàng. Xem [[Knowledge/Bevy/Commands|Commands]], [[Knowledge/Bevy/Mesh3d|Mesh3d]], [[Knowledge/Bevy/MeshMaterial3d|MeshMaterial3d]], [[Knowledge/Rust/Clone|Clone]].

### setup_scene: màu, ánh sáng và bóng

Nguồn: `src/scene.rs`, dòng 262–314.

```rust
 262 | fn setup_scene(
 263 |     mut commands: Commands,
 264 |     mut meshes: ResMut<Assets<Mesh>>,
 265 |     mut materials: ResMut<Assets<StandardMaterial>>,
 266 | ) {
 267 |     let assets = SceneAssets {
 268 |         cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
 269 |         grass: [
 270 |             matte_material(&mut materials, Color::srgb(0.59, 0.78, 0.46)),
 271 |             matte_material(&mut materials, Color::srgb(0.66, 0.83, 0.51)),
 272 |         ],
 273 |         road: matte_material(&mut materials, Color::srgb(0.24, 0.29, 0.36)),
 274 |         stripe: matte_material(&mut materials, Color::srgb(0.79, 0.83, 0.80)),
 275 |         rail_ground: matte_material(&mut materials, Color::srgb(0.46, 0.40, 0.35)),
 276 |         rail_metal: matte_material(&mut materials, Color::srgb(0.65, 0.67, 0.66)),
 277 |         water: matte_material(&mut materials, Color::srgb(0.15, 0.49, 0.72)),
 278 |         coin: matte_material(&mut materials, Color::srgb(1.0, 0.75, 0.05)),
 279 |         signal: matte_material(&mut materials, Color::srgb(1.0, 0.03, 0.03)),
 280 |         vehicle_colors: [
 281 |             matte_material(&mut materials, Color::srgb(0.80, 0.22, 0.20)),
 282 |             matte_material(&mut materials, Color::srgb(0.20, 0.55, 0.80)),
 283 |             matte_material(&mut materials, Color::srgb(0.76, 0.65, 0.24)),
 284 |         ],
 285 |         vehicle_window: matte_material(&mut materials, Color::srgb(0.15, 0.20, 0.25)),
 286 |         wheel: matte_material(&mut materials, Color::srgb(0.08, 0.08, 0.09)),
 287 |         trunk: matte_material(&mut materials, Color::srgb(0.42, 0.28, 0.18)),
 288 |         foliage: matte_material(&mut materials, Color::srgb(0.30, 0.57, 0.30)),
 289 |         stone: matte_material(&mut materials, Color::srgb(0.55, 0.58, 0.58)),
 290 |     };
 291 |
 292 |     commands.insert_resource(assets);
 293 |
 294 |     let mut light_transform = Transform::from_xyz(4.0, 8.0, 4.0);
 295 |
 296 |     light_transform.look_at(Vec3::ZERO, Vec3::Y);
 297 |
 298 |     let shadow_config = CascadeShadowConfigBuilder {
 299 |         num_cascades: 1,
 300 |         minimum_distance: 25.0,
 301 |         maximum_distance: 60.0,
 302 |         ..default()
 303 |     };
 304 |
 305 |     commands.spawn((
 306 |         DirectionalLight {
 307 |             illuminance: 12_000.0,
 308 |             shadow_maps_enabled: true,
 309 |             ..default()
 310 |         },
 311 |         light_transform,
 312 |         shadow_config.build(),
 313 |     ));
 314 | }
```

Dòng 262–266: Bevy truyền lệnh và quyền sửa hai kho tài nguyên cho system. Dòng 267–290: tạo một khối đơn vị và các vật liệu; `Color::srgb(r,g,b)` dùng thành phần màu từ 0 đến 1; tên trường cho biết cỏ, đường, ray, nước, coin, xe, thân cây, lá và đá. `matte_material` được gọi nhiều lần nhưng tạo các vật liệu có màu riêng. Dòng 292 xếp việc lưu cả tập handle thành resource cho các system khác.

Dòng 294–296 đặt hướng đèn từ vị trí (4,8,4) nhìn về gốc; với directional light, hướng là yếu tố chính, vị trí không hoạt động như nguồn sáng điểm. Dòng 298–303 tạo cấu hình một tầng bóng, khoảng 25–60 theo tham số cấu hình Bevy; không phải cam kết mọi vật trong khoảng đều có bóng. Dòng 305–313 tạo đèn cường độ 12.000, bật shadow map, gắn transform và cấu hình bóng. Bóng và độ mượt còn phụ thuộc thiết bị/thiết lập hiển thị.

### Cách một hàng có nền và trang trí

Nguồn: `src/scene.rs`, dòng 316–337.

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
```

`spawn_lane` nhận bộ sinh có thể sửa, tập ô chặn có thể sửa, tài sản chỉ đọc và số hàng `row_index`. Dòng 323–328 tạo entity cha tại `(0,0,row_index)` và lấy ID; toàn bộ hộp nền, cây và xe của hàng được gắn dưới cha này. Dòng 330–337 sinh rừng biên cho hàng, xem task 09. Đọc phần chọn loại hàng ở task 09–10 và chi tiết nền ở task 10.

### Nền và vạch đường

Nguồn: `src/scene.rs`, dòng 382–425.

```rust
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
```

Dòng 382–392 chọn vật liệu theo loại hàng; cỏ chẵn/lẻ có màu khác. `% 2` kiểm tra phần dư, kể cả số hàng âm thì so sánh `== 0` vẫn chọn hàng chẵn đúng. Dòng 394–395: bề rộng nền chính = `12 - (-12) + 1 = 25`, tâm = `(-12 + 12)/2 = 0`. Hai dải cỏ phụ bên ngoài được tạo riêng bởi `spawn_boundaries`. Dòng 397–404 tạo nền cao 0,1 với tâm Y=-0,05, nên mặt trên ở Y=0. Dòng 406–416 tạo vạch từ trái sang phải, cách 2 ô, tại Z cục bộ 0,43. Dòng 418–425 gọi hàm sinh xe, sẽ đọc trong task 11.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Handle|Handle]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/02 - Chỉnh góc camera và vùng nhìn|Task 02]] · [[Codebase/Review theo task/04 - Tạo nhân vật và vị trí trên lưới|Task 04]] →
