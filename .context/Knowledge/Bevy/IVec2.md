---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# IVec2

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

`IVec2` là vector hai thành phần số nguyên có dấu, thường dùng làm tọa độ trên lưới. Trong cách biểu diễn cũ của game, `(x,y)` của `IVec2` tương ứng với cột X và hàng Z. Các ví dụ dưới đây minh họa cách biểu diễn đó. Game hiện dùng [[Knowledge/Bevy/IVec3|IVec3]] cho tọa độ ô và [[Knowledge/Bevy/Vec3|Vec3]] cho vị trí 3D có số thực.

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

## Ví dụ 1 — Ô xuất phát

```rust
use bevy::prelude::*;
fn main() {
    let cell = IVec2::ZERO;
    println!("{} {}", cell.x, cell.y);
}
```

Kết quả dự kiến: `0 0`.

**Thử lỗi compiler:** Đổi `cell.x` thành `cell.z`: IVec2 chỉ có x và y.

## Ví dụ 2 — Tính ô tiến

```rust
use bevy::prelude::*;
fn main() {
    let cell = IVec2::new(2, -3);
    let destination = cell + IVec2::new(0, -1);
    println!("{} {}", destination.x, destination.y);
}
```

Kết quả dự kiến: `2 -4`.

**Thử lỗi compiler:** Dùng `IVec2::new(0.5, -1)`: đối số 0.5 không phải số nguyên.

## Ví dụ 3 — Sang vị trí 3D

```rust
use bevy::prelude::*;
fn main() {
    let cell = IVec2::new(2, -4);
    let position = Vec3::new(cell.x as f32, 0.0, cell.y as f32);
    println!("{} {} {}", position.x, position.y, position.z);
}
```

Kết quả dự kiến: `2 0 -4`.

**Thử lỗi compiler:** Bỏ cả hai `as f32`: Vec3::new yêu cầu f32, không nhận i32 trực tiếp.

## Kiểm tra và liên hệ

Đã biên dịch và chạy các ví dụ bằng Bevy 0.20.1; đây là kiểm tra không có cửa sổ, không chứng minh giao diện hoặc hình ảnh của game.

- [[Knowledge/Game-Development/3D coordinates|Tọa độ 3D]] giải thích các trục; [[Knowledge/Bevy/Vec3|Vec3]] lưu vị trí hiển thị.
- [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|Bộ review theo task]] chỉ ra các vị trí trong game.

## Tự kiểm tra

Tự đổi hướng sang trái và tính ô đích khi đang ở (2,-3).
