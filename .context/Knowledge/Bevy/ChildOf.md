---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# ChildOf

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

`ChildOf(parent)` gắn một entity con với entity cha. Nó biểu diễn quan hệ trong World; transform con là tương đối với cha khi hệ thống transform được cập nhật, và quan hệ này cấu hình để xóa con khi xóa cha. Game dùng quan hệ này cho bộ phận nhân vật và vật thể thuộc hàng; dùng khi các phần cần có cùng vòng đời hoặc hệ tọa độ phân cấp.

## Điều kiện chạy

Cần Rust hỗ trợ edition 2024, Cargo và Bevy 0.20.1. Từ root repo, tạo `tmp/review-bevy/src` và file `tmp/review-bevy/Cargo.toml`:

```toml
[package]
name = "review-bevy"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Với mỗi ví dụ, chép toàn bộ code vào `tmp/review-bevy/src/main.rs`; chạy `cargo run --manifest-path tmp/review-bevy/Cargo.toml` từ root. Các ví dụ độc lập, giản lược từ game và không mở cửa sổ. Cargo có thể cần tải dependency nếu chưa có trong cache.

## Ví dụ 1 — Tạo con

```rust
use bevy::prelude::*;
fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    let parent_entity = world.spawn_empty();
    let parent = parent_entity.id();
    let child_entity = world.spawn(ChildOf(parent));
    let child = child_entity.id();
    let world = app.world();
    let relation = world.get::<ChildOf>(child);
    println!("{}", relation.is_some());
}
```

Kết quả dự kiến: `true`.

**Thử lỗi compiler:** Thay `parent` bằng `1`: ChildOf cần Entity, không phải số nguyên.

## Ví dụ 2 — Đếm con

```rust
use bevy::prelude::*;
fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    let parent_entity = world.spawn_empty();
    let parent = parent_entity.id();
    world.spawn(ChildOf(parent));
    let world = app.world();
    let children = world.get::<Children>(parent);
    let children = children.unwrap();
    println!("{}", children.len());
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Bỏ `::<Children>`: compiler không đủ thông tin để xác định loại component cần lấy.

## Ví dụ 3 — Xóa cha

```rust
use bevy::prelude::*;
fn main() {
    let mut app = App::new();
    let world = app.world_mut();
    let parent_entity = world.spawn_empty();
    let parent = parent_entity.id();
    let child_entity = world.spawn(ChildOf(parent));
    let child = child_entity.id();
    world.despawn(parent);
    let world = app.world();
    let result = world.get_entity(child);
    println!("{}", result.is_ok());
}
```

Kết quả dự kiến: `false`.

**Thử lỗi compiler:** Đổi `despawn(parent)` thành `despawn(0)`: tham số phải là Entity.

## Kiểm tra và liên hệ

Đã biên dịch và chạy các ví dụ bằng Bevy 0.20.1; đây là kiểm tra không có cửa sổ, không chứng minh giao diện hoặc hình ảnh của game.

- [[Knowledge/Bevy/Transform|Transform]] là vị trí cục bộ; [[Knowledge/Bevy/GlobalTransform|GlobalTransform]] thể hiện kết quả toàn cục.
- [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|Bộ review theo task]] chỉ ra các vị trí trong game.

## Tự kiểm tra

Thêm một entity con thứ hai và dự đoán số con trước khi xóa cha.
