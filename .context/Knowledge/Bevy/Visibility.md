---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# Visibility

**Mức độ:** Chưa đánh giá.

`Visibility` điều khiển mong muốn hiển thị của entity: kế thừa, ẩn hoặc hiện. Kết quả hiển thị thực tế còn phụ thuộc các hệ thống và ngữ cảnh hiển thị. Ví dụ đặt component này để mô phỏng dữ liệu của mesh; cấu hình tia `Any` không dùng nó để loại vật ẩn.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo tạo `tmp/raycast-learning/src` và `tmp/raycast-learning/Cargo.toml`:

```toml
[package]
name = "raycast-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Với từng ví dụ độc lập, chép code vào `tmp/raycast-learning/src/main.rs` rồi chạy `cargo run --manifest-path tmp/raycast-learning/Cargo.toml`. Cargo có thể cần tải dependency. Ví dụ dựng dữ liệu 3D giản lược trong bộ nhớ, tự cấp hộp bao và trạng thái hiển thị, không mở cửa sổ.

## Ví dụ 1 — Bắn vào một khối

Tia từ gốc nhìn thẳng theo Z âm; khối rộng một đơn vị có tâm tại Z = -3. Kết quả dự kiến: `Số vật trúng: 1` và `Khoảng cách: 2.5`.

```rust
use bevy::{
    camera::primitives::Aabb,
    picking::mesh_picking::ray_cast::{MeshRayCast, MeshRayCastSettings, RayCastVisibility},
    prelude::*,
};

fn cast(mut ray_cast: MeshRayCast) {
    let ray = Ray3d::new(Vec3::ZERO, Dir3::NEG_Z);
    let settings = MeshRayCastSettings { visibility: RayCastVisibility::Any, ..Default::default() };
    let hits = ray_cast.cast_ray(ray, &settings);
    println!("Số vật trúng: {}", hits.len());
    for (_, hit) in hits { println!("Khoảng cách: {:.1}", hit.distance); }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>();
    let world = app.world_mut();
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let bounds = Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5));
    world.spawn((Mesh3d(mesh), GlobalTransform::from_xyz(0.0, 0.0, -3.0), bounds, Visibility::default()));
    app.add_systems(Update, cast);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/raycast-learning/Cargo.toml`.

**Thử lỗi compiler:** Đổi `Visibility::default()` thành `Visibility::Unknown`; không có biến thể đó. Thay sai tọa độ hoặc cấu hình nhưng vẫn dùng đúng kiểu có thể làm kết quả lúc chạy sai; compiler không tự nhận biết ý định chơi game.

## Ví dụ 2 — Coin không chắn, tường chắn kẻ địch

Coin ở gần nhất được lọc bỏ; tường ở trước kẻ địch nên tia trúng tường trước. Kết quả dự kiến: `Trúng tường, cách 1.5`. Trong ví dụ này mesh bị đặt ẩn nhưng tia vẫn xét vì cấu hình là `Any`.

```rust
use bevy::{
    camera::primitives::Aabb,
    picking::mesh_picking::ray_cast::{MeshRayCast, MeshRayCastSettings, RayCastVisibility},
    prelude::*,
};

#[derive(Component)]
struct Coin;
#[derive(Component)]
struct Wall;

fn cast(mut ray_cast: MeshRayCast, coins: Query<(), With<Coin>>, walls: Query<Entity, With<Wall>>) {
    let ray = Ray3d::new(Vec3::ZERO, Dir3::NEG_Z);
    let filter = |entity| !coins.contains(entity);
    let settings = MeshRayCastSettings { visibility: RayCastVisibility::Any, filter: &filter, ..Default::default() };
    let hits = ray_cast.cast_ray(ray, &settings);
    for (hit_entity, hit) in hits {
        for wall in &walls {
            if wall == *hit_entity { println!("Trúng tường, cách {:.1}", hit.distance); }
        }
    }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>();
    let world = app.world_mut();
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let bounds = Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5));
    world.spawn((Mesh3d(mesh.clone()), GlobalTransform::from_xyz(0.0, 0.0, -1.0), bounds, Visibility::Hidden, Coin));
    world.spawn((Mesh3d(mesh.clone()), GlobalTransform::from_xyz(0.0, 0.0, -2.0), bounds, Visibility::Hidden, Wall));
    world.spawn((Mesh3d(mesh), GlobalTransform::from_xyz(0.0, 0.0, -4.0), bounds, Visibility::Hidden));
    app.add_systems(Update, cast);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/raycast-learning/Cargo.toml`.

**Thử lỗi compiler:** Đổi `Visibility::default()` thành `Visibility::default(1)`; hàm không nhận đối số. Thay sai tọa độ hoặc cấu hình nhưng vẫn dùng đúng kiểu có thể làm kết quả lúc chạy sai; compiler không tự nhận biết ý định chơi game.

## Ví dụ 3 — Camera ở trong khối kẻ địch

Tia xuất phát từ trong khối; cho phép xét mặt trong để vẫn trúng. Kết quả dự kiến: `Số vật trúng: 1`, `Khoảng cách: 0.5`.

```rust
use bevy::{
    camera::primitives::Aabb,
    picking::mesh_picking::ray_cast::{MeshRayCast, MeshRayCastSettings, RayCastBackfaces, RayCastVisibility},
    prelude::*,
};

fn cast(mut ray_cast: MeshRayCast) {
    let ray = Ray3d::new(Vec3::ZERO, Dir3::NEG_Z);
    let settings = MeshRayCastSettings { visibility: RayCastVisibility::Any, ..Default::default() };
    let hits = ray_cast.cast_ray(ray, &settings);
    println!("Số vật trúng: {}", hits.len());
    for (_, hit) in hits { println!("Khoảng cách: {:.1}", hit.distance); }
}

fn main() {
    let mut app = App::new();
    app.init_resource::<Assets<Mesh>>();
    let world = app.world_mut();
    let mut meshes = world.resource_mut::<Assets<Mesh>>();
    let mesh = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let bounds = Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5));
    world.spawn((Mesh3d(mesh), GlobalTransform::IDENTITY, bounds, Visibility::default(), RayCastBackfaces));
    app.add_systems(Update, cast);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/raycast-learning/Cargo.toml`.

**Thử lỗi compiler:** Đổi `Visibility::default()` thành `Visibility::Hidden()`; `Hidden` là biến thể không nhận đối số. Thay sai tọa độ hoặc cấu hình nhưng vẫn dùng đúng kiểu có thể làm kết quả lúc chạy sai; compiler không tự nhận biết ý định chơi game.

## Liên quan

- [[Knowledge/Bevy/Ray3d|Ray3d]]: điểm gốc và hướng của tia trong luồng bắn.

- [[Knowledge/Bevy/MeshRayCast|MeshRayCast]]: thực hiện kiểm tra mesh trong luồng bắn.

- [[Knowledge/Bevy/MeshRayCastSettings|MeshRayCastSettings]]: cấu hình lọc và cách tìm trong luồng bắn.

- [[Knowledge/Bevy/RayCastVisibility|RayCastVisibility]]: quy tắc xét hiển thị trong luồng bắn.

- [[Knowledge/Bevy/RayCastBackfaces|RayCastBackfaces]]: xét mặt sau khi cần trong luồng bắn.

- [[Knowledge/Bevy/RayMeshHit|RayMeshHit]]: dữ liệu điểm trúng trong luồng bắn.

- [[Knowledge/Bevy/Dir3|Dir3]]: hướng đã chuẩn hóa trong luồng bắn.

- [[Knowledge/Bevy/GlobalTransform|GlobalTransform]]: vị trí mesh trong thế giới trong luồng bắn.

- [[Knowledge/Bevy/Aabb|Aabb]]: phạm vi kiểm tra sơ bộ trong luồng bắn.

- [[Knowledge/Game-Development/3D coordinates|Tọa độ 3D]]: giải thích vị trí và hướng X/Y/Z.

## Tự kiểm tra

1. Khái niệm này tham gia bước nào từ camera tới vật trúng?
2. Trong ví dụ 2, vì sao coin không chặn mà tường lại chặn?
3. Nếu camera ở trong khối, ví dụ nào minh họa việc xử lý mặt trong?

Đã biên dịch và chạy ba ví dụ với Bevy 0.20.1, kết quả đúng như dự kiến. Chưa chạy các biến thể gây lỗi compiler; các ví dụ không kiểm tra thao tác chuột hoặc đồ họa của game.
