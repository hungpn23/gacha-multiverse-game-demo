---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/game-development
---

# Đường bắn bằng tia

**Mức độ:** Chưa đánh giá.

Bắn bằng tia là cách kiểm tra một đường xuất phát từ camera theo hướng nhìn để xác định vật đầu tiên bị trúng. Đây là phép kiểm tra tức thời, không tạo viên đạn bay. Game bỏ qua coin, cho vật cản chặn tia, rồi kiểm tra khoảng cách để giới hạn tầm bắn.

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

**Thử lỗi compiler:** thay `Dir3::NEG_Z` bằng `Vec3::NEG_Z`; `Ray3d::new` cần hướng kiểu `Dir3`. Nếu đổi tọa độ hoặc bỏ bộ lọc coin, code vẫn có thể biên dịch nhưng vật trúng sẽ khác dự kiến.

## Ví dụ 2 — Coin không chắn, tường chắn kẻ địch

Coin ở gần nhất được lọc bỏ; tường ở trước kẻ địch nên tia trúng tường trước. Kết quả dự kiến: `Trúng tường, cách 1.5`.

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
    world.spawn((Mesh3d(mesh.clone()), GlobalTransform::from_xyz(0.0, 0.0, -1.0), bounds, Visibility::default(), Coin));
    world.spawn((Mesh3d(mesh.clone()), GlobalTransform::from_xyz(0.0, 0.0, -2.0), bounds, Visibility::default(), Wall));
    world.spawn((Mesh3d(mesh), GlobalTransform::from_xyz(0.0, 0.0, -4.0), bounds, Visibility::default()));
    app.add_systems(Update, cast);
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/raycast-learning/Cargo.toml`.

**Thử lỗi compiler:** thay `Dir3::NEG_Z` bằng `Vec3::NEG_Z`; `Ray3d::new` cần hướng kiểu `Dir3`. Nếu đổi tọa độ hoặc bỏ bộ lọc coin, code vẫn có thể biên dịch nhưng vật trúng sẽ khác dự kiến.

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

**Thử lỗi compiler:** thay `Dir3::NEG_Z` bằng `Vec3::NEG_Z`; `Ray3d::new` cần hướng kiểu `Dir3`. Nếu đổi tọa độ hoặc bỏ bộ lọc coin, code vẫn có thể biên dịch nhưng vật trúng sẽ khác dự kiến.

## Liên quan

- [[Knowledge/Bevy/Ray3d|Ray3d]]: biểu diễn điểm gốc và hướng của đường bắn.
- [[Knowledge/Bevy/MeshRayCast|MeshRayCast]]: xác định các giao điểm với mesh.
- [[Knowledge/Bevy/MeshRayCastSettings|MeshRayCastSettings]]: quyết định đối tượng nào được xét.
- [[Knowledge/Bevy/RayCastBackfaces|RayCastBackfaces]]: cho phép kiểm tra mặt trong khi camera ở trong khối.
- [[Knowledge/Game-Development/3D coordinates|Tọa độ 3D]]: giúp hiểu hướng tia và vị trí mục tiêu.

## Tự kiểm tra

1. Vì sao tường đứng trước kẻ địch có thể chặn đường bắn?
2. Vì sao trong ví dụ 2 coin ở gần hơn vẫn không chặn?
3. Nếu gốc tia nằm trong khối, ví dụ 3 cần thêm thành phần gì?

Đã biên dịch và chạy ba ví dụ với Bevy 0.20.1; chưa chạy các biến thể gây lỗi compiler. Các ví dụ không kiểm tra thao tác chuột hay hiển thị trong game.
