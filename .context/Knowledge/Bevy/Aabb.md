---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# Aabb

**Mức độ:** Chưa đánh giá.

`Aabb` mô tả hộp bao có các cạnh song song trục, dùng làm phạm vi sơ bộ trước khi kiểm tra mesh chi tiết. Trong ví dụ, hộp bao được tạo thủ công quanh khối; trong ứng dụng đồ họa, các hệ thống Bevy có thể tạo và cập nhật dữ liệu cần thiết.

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

Với ví dụ độc lập, chép code vào `tmp/raycast-learning/src/main.rs` rồi chạy `cargo run --manifest-path tmp/raycast-learning/Cargo.toml`. Cargo có thể cần tải dependency. Ví dụ dựng dữ liệu 3D giản lược trong bộ nhớ, tự cấp hộp bao và trạng thái hiển thị, không mở cửa sổ.

## Ví dụ — Bắn vào một khối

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

**Thử lỗi compiler:** Đổi `Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5))` thành `Aabb::from_min_max(1, 2)`; hàm cần hai `Vec3`. Thay sai tọa độ hoặc cấu hình nhưng vẫn dùng đúng kiểu có thể làm kết quả lúc chạy sai; compiler không tự nhận biết ý định chơi game.

## Liên quan

- [[Knowledge/Bevy/Ray3d|Ray3d]]: điểm gốc và hướng của tia trong luồng bắn.

- [[Knowledge/Bevy/MeshRayCast|MeshRayCast]]: thực hiện kiểm tra mesh trong luồng bắn.

- [[Knowledge/Bevy/MeshRayCastSettings|MeshRayCastSettings]]: cấu hình lọc và cách tìm trong luồng bắn.

- [[Knowledge/Bevy/RayCastVisibility|RayCastVisibility]]: quy tắc xét hiển thị trong luồng bắn.

- [[Knowledge/Bevy/RayCastBackfaces|RayCastBackfaces]]: xét mặt sau khi cần trong luồng bắn.

- [[Knowledge/Bevy/RayMeshHit|RayMeshHit]]: dữ liệu điểm trúng trong luồng bắn.

- [[Knowledge/Bevy/Dir3|Dir3]]: hướng đã chuẩn hóa trong luồng bắn.

- [[Knowledge/Bevy/GlobalTransform|GlobalTransform]]: vị trí mesh trong thế giới trong luồng bắn.

- [[Knowledge/Bevy/Visibility|Visibility]]: trạng thái hiển thị trong luồng bắn.

- [[Knowledge/Game-Development/3D coordinates|Tọa độ 3D]]: giải thích vị trí và hướng X/Y/Z.
