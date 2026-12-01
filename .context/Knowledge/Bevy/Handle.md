---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Handle

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

`Handle<T>` là định danh có kiểu để truy cập một asset T, như mesh hoặc vật liệu. Nhiều entity có thể giữ bản sao handle cùng trỏ tới asset; `clone()` handle không sao chép toàn bộ dữ liệu mesh. Dùng handle khi tài nguyên được lưu trong `Assets<T>` và tái sử dụng ở nhiều đối tượng.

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

## Ví dụ 1 — Thêm mesh

```rust
use bevy::prelude::*;
fn main() {
    let mut meshes = Assets::<Mesh>::default();
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let asset = meshes.get(&cube);
    println!("{}", asset.is_some());
}
```

Kết quả dự kiến: `true`.

**Thử lỗi compiler:** Đổi `meshes.get(&cube)` thành `meshes.get("cube")`: chuỗi không phải định danh asset hợp lệ.

## Ví dụ 2 — Sao chép handle

```rust
use bevy::prelude::*;
fn main() {
    let mut meshes = Assets::<Mesh>::default();
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let another = cube.clone();
    println!("{}", cube == another);
}
```

Kết quả dự kiến: `true`.

**Thử lỗi compiler:** Bỏ `.clone()` rồi dùng cả `cube` và `another`: handle đã được chuyển quyền sở hữu.

## Ví dụ 3 — Xóa asset khỏi kho

```rust
use bevy::prelude::*;
fn main() {
    let mut meshes = Assets::<Mesh>::default();
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    meshes.remove(cube.id());
    let asset = meshes.get(&cube);
    println!("{}", asset.is_some());
}
```

Kết quả dự kiến: `false` vì asset đã bị xóa khỏi kho.

**Thử lỗi compiler:** Khai báo `meshes` bất biến rồi gọi `add`: thêm asset cần quyền sửa.

## Kiểm tra và liên hệ

Đã biên dịch và chạy các ví dụ bằng Bevy 0.20.1; đây là kiểm tra không có cửa sổ, không chứng minh giao diện hoặc hình ảnh của game.

- [[Knowledge/Bevy/Assets|Assets]] là kho chứa asset; [[Knowledge/Bevy/Mesh3d|Mesh3d]] gắn handle mesh vào entity.
- [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|Bộ review theo task]] chỉ ra các vị trí trong game.

## Tự kiểm tra

Nếu sao chép handle 10 lần, code trên có gọi `add` thêm 10 lần không?
