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

Nguồn: `src/scene.rs`, dòng 80–110.

```rust
  80 | #[derive(Resource)]
  81 | struct SceneAssets {
  82 |     cube: Handle<Mesh>,
  83 |     grass: [Handle<StandardMaterial>; 2],
  84 |     road: Handle<StandardMaterial>,
  85 |     stripe: Handle<StandardMaterial>,
  86 |     rail_ground: Handle<StandardMaterial>,
  87 |     rail_metal: Handle<StandardMaterial>,
  88 |     water: Handle<StandardMaterial>,
  89 |     coin: Handle<StandardMaterial>,
  90 |     signal: Handle<StandardMaterial>,
  91 |     vehicle_colors: [Handle<StandardMaterial>; 3],
  92 |     vehicle_window: Handle<StandardMaterial>,
  93 |     wheel: Handle<StandardMaterial>,
  94 |     trunk: Handle<StandardMaterial>,
  95 |     foliage: Handle<StandardMaterial>,
  96 |     stone: Handle<StandardMaterial>,
  97 | }
  98 |
  99 | impl Plugin for ScenePlugin {
 100 |     fn build(&self, app: &mut App) {
 101 |         app.init_resource::<BlockedCells>();
 102 |         app.init_resource::<WorldGen>();
 103 |         app.init_resource::<CoinCount>();
 104 |         app.insert_resource(ClearColor(Color::srgb(0.75, 0.86, 0.91)));
 105 |         app.insert_resource(GlobalAmbientLight {
 106 |             brightness: 250.0,
 107 |             ..default()
 108 |         });
 109 |         app.add_systems(Startup, setup_scene);
 110 |         app.add_systems(Startup, show_coin_count);
```

Dòng 80–97: `SceneAssets` giữ các `Handle` trỏ đến mesh và vật liệu đã đăng ký; mảng `[...; 2]` có đúng hai màu cỏ, `[...; 3]` ba màu xe. Handle là tham chiếu quản lý tài nguyên, không phải bản sao hình 3D. Dòng 99–103: plugin tạo dữ liệu ô chặn, bộ sinh thế giới và số coin nếu chưa có. Dòng 104 đặt màu nền, 105–108 đặt ánh sáng môi trường với độ sáng 250 và các trường còn lại mặc định. Dòng 109–110 đăng ký tạo cảnh và chữ coin khi khởi động. Xem [[Knowledge/Bevy/Assets|Assets]], [[Knowledge/Bevy/Color|Color]], [[Knowledge/Rust/Array|array]].

### matte_material và spawn_box: tái sử dụng tài nguyên

Nguồn: `src/scene.rs`, dòng 132–161.

```rust
 132 | pub(crate) fn matte_material(
 133 |     materials: &mut Assets<StandardMaterial>,
 134 |     color: Color,
 135 | ) -> Handle<StandardMaterial> {
 136 |     materials.add(StandardMaterial {
 137 |         base_color: color,
 138 |         perceptual_roughness: 1.0,
 139 |         metallic: 0.0,
 140 |         reflectance: 0.1,
 141 |         ..default()
 142 |     })
 143 | }
 144 |
 145 | fn spawn_box(
 146 |     commands: &mut Commands,
 147 |     parent: Entity,
 148 |     mesh: &Handle<Mesh>,
 149 |     material: &Handle<StandardMaterial>,
 150 |     position: Vec3,
 151 |     size: Vec3,
 152 | ) {
 153 |     let mut transform = Transform::from_translation(position);
 154 |     transform.scale = size;
 155 |     commands.spawn((
 156 |         Mesh3d(mesh.clone()),
 157 |         MeshMaterial3d(material.clone()),
 158 |         transform,
 159 |         ChildOf(parent),
 160 |     ));
 161 | }
```

Dòng 132–143: nhận quyền sửa kho vật liệu và một màu; `materials.add(...)` đăng ký `StandardMaterial` rồi trả `Handle`. `base_color` là màu; `perceptual_roughness: 1.0` làm bề mặt nhám, `metallic: 0.0` không có tính kim loại, `reflectance: 0.1` giảm phản xạ; `..default()` điền các trường còn lại. Không có `;` sau biểu thức cuối vì giá trị được trả về.

Dòng 145–161: `spawn_box` nhận lệnh, entity cha, handle mesh/vật liệu, vị trí và kích thước. Dòng 153 tạo transform tại vị trí, 154 gán scale; 155–160 xếp lệnh tạo entity có mesh, vật liệu, transform và `ChildOf(parent)`. `clone()` ở đây sao chép handle để mỗi entity giữ tham chiếu tới cùng asset, không phải tự nhân bản mesh. Transform của con tính tương đối theo cha: ví dụ một vạch đặt Z=0.43 dưới hàng Z=-5 xuất hiện quanh Z=-4.57. Quan hệ cha-con cũng liên quan việc dọn cả hàng. Xem [[Knowledge/Bevy/Commands|Commands]], [[Knowledge/Bevy/Mesh3d|Mesh3d]], [[Knowledge/Bevy/MeshMaterial3d|MeshMaterial3d]], [[Knowledge/Rust/Clone|Clone]].

### setup_scene: màu, ánh sáng và bóng

Nguồn: `src/scene.rs`, dòng 249–297.

```rust
 249 | fn setup_scene(
 250 |     mut commands: Commands,
 251 |     mut meshes: ResMut<Assets<Mesh>>,
 252 |     mut materials: ResMut<Assets<StandardMaterial>>,
 253 | ) {
 254 |     let assets = SceneAssets {
 255 |         cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
 256 |         grass: [
 257 |             matte_material(&mut materials, Color::srgb(0.59, 0.78, 0.46)),
 258 |             matte_material(&mut materials, Color::srgb(0.66, 0.83, 0.51)),
 259 |         ],
 260 |         road: matte_material(&mut materials, Color::srgb(0.24, 0.29, 0.36)),
 261 |         stripe: matte_material(&mut materials, Color::srgb(0.79, 0.83, 0.80)),
 262 |         rail_ground: matte_material(&mut materials, Color::srgb(0.46, 0.40, 0.35)),
 263 |         rail_metal: matte_material(&mut materials, Color::srgb(0.65, 0.67, 0.66)),
 264 |         water: matte_material(&mut materials, Color::srgb(0.15, 0.49, 0.72)),
 265 |         coin: matte_material(&mut materials, Color::srgb(1.0, 0.75, 0.05)),
 266 |         signal: matte_material(&mut materials, Color::srgb(1.0, 0.03, 0.03)),
 267 |         vehicle_colors: [
 268 |             matte_material(&mut materials, Color::srgb(0.80, 0.22, 0.20)),
 269 |             matte_material(&mut materials, Color::srgb(0.20, 0.55, 0.80)),
 270 |             matte_material(&mut materials, Color::srgb(0.76, 0.65, 0.24)),
 271 |         ],
 272 |         vehicle_window: matte_material(&mut materials, Color::srgb(0.15, 0.20, 0.25)),
 273 |         wheel: matte_material(&mut materials, Color::srgb(0.08, 0.08, 0.09)),
 274 |         trunk: matte_material(&mut materials, Color::srgb(0.42, 0.28, 0.18)),
 275 |         foliage: matte_material(&mut materials, Color::srgb(0.30, 0.57, 0.30)),
 276 |         stone: matte_material(&mut materials, Color::srgb(0.55, 0.58, 0.58)),
 277 |     };
 278 |     commands.insert_resource(assets);
 279 |
 280 |     let mut light_transform = Transform::from_xyz(4.0, 8.0, 4.0);
 281 |     light_transform.look_at(Vec3::ZERO, Vec3::Y);
 282 |     let shadow_config = CascadeShadowConfigBuilder {
 283 |         num_cascades: 1,
 284 |         minimum_distance: 25.0,
 285 |         maximum_distance: 60.0,
 286 |         ..default()
 287 |     };
 288 |     commands.spawn((
 289 |         DirectionalLight {
 290 |             illuminance: 12_000.0,
 291 |             shadow_maps_enabled: true,
 292 |             ..default()
 293 |         },
 294 |         light_transform,
 295 |         shadow_config.build(),
 296 |     ));
 297 | }
```

Dòng 249–253: Bevy truyền lệnh và quyền sửa hai kho tài nguyên cho system. Dòng 254–277: tạo một khối đơn vị và các vật liệu; `Color::srgb(r,g,b)` dùng thành phần màu từ 0 đến 1; tên trường cho biết cỏ, đường, ray, nước, coin, xe, thân cây, lá và đá. `matte_material` được gọi nhiều lần nhưng tạo các vật liệu có màu riêng. Dòng 278 xếp việc lưu cả tập handle thành resource cho các system khác.

Dòng 280–281 đặt hướng đèn từ vị trí (4,8,4) nhìn về gốc; với directional light, hướng là yếu tố chính, vị trí không hoạt động như nguồn sáng điểm. Dòng 282–287 tạo cấu hình một tầng bóng, khoảng 25–60 theo tham số cấu hình Bevy; không phải cam kết mọi vật trong khoảng đều có bóng. Dòng 288–296 tạo đèn cường độ 12.000, bật shadow map, gắn transform và cấu hình bóng. Bóng và độ mượt còn phụ thuộc thiết bị/thiết lập hiển thị.

### Cách một hàng có nền và trang trí

Nguồn: `src/scene.rs`, dòng 299–312.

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
```

`spawn_lane` nhận bộ sinh có thể sửa, tập ô chặn có thể sửa, tài sản chỉ đọc và số hàng `z_index`. Dòng 306–311 tạo entity cha tại `(0,0,z_index)` và lấy ID; toàn bộ hộp nền, cây và xe của hàng được gắn dưới cha này. Dòng 312 sinh rừng biên cho hàng, xem task 09. Đọc phần chọn loại hàng ở task 09–10 và chi tiết nền ở task 10.

### Nền và vạch đường

Nguồn: `src/scene.rs`, dòng 347–387.

```rust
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
```

Dòng 347–357 chọn vật liệu theo loại hàng; cỏ chẵn/lẻ có màu khác. `% 2` kiểm tra phần dư, kể cả số hàng âm thì so sánh `== 0` vẫn chọn hàng chẵn đúng. Dòng 358–359: bề rộng nền chính = `12 - (-12) + 1 = 25`, tâm = `(-12 + 12)/2 = 0`. Hai dải cỏ phụ bên ngoài được tạo riêng bởi `spawn_boundaries`. Dòng 360–367 tạo nền cao 0,1 với tâm Y=-0,05, nên mặt trên ở Y=0. Dòng 369–379 tạo vạch từ trái sang phải, cách 2 ô, tại Z cục bộ 0,43. Dòng 380–387 gọi hàm sinh xe, sẽ đọc trong task 11.

## Đọc thêm kiến thức liên quan

Các note sau giải thích riêng khái niệm được dùng trong chương này, có ví dụ độc lập: [[Knowledge/Bevy/Handle|Handle]], [[Knowledge/Bevy/ChildOf|ChildOf]]. Mức độ nắm kiến thức trong từng note chưa được đánh giá.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

← [[Codebase/Review theo task/02 - Chỉnh góc camera và vùng nhìn|Task 02]] · [[Codebase/Review theo task/04 - Tạo nhân vật và vị trí trên lưới|Task 04]] →
