---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Quat

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

`Quat` là quaternion biểu diễn phép quay 3D. Trong game phép quay quanh X và Y được nhân theo thứ tự rồi áp vào vector để tìm hướng đặt camera; thứ tự phép quay quan trọng. Dùng khi cần kết hợp và áp dụng hướng quay 3D, khác `Vec3` lưu vị trí hoặc hướng thông thường.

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

## Ví dụ 1 — Không quay

```rust
use bevy::prelude::*;
fn main() {
    let result = Quat::IDENTITY * Vec3::Z;
    println!("{}", result.z);
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Thay Vec3::Z bằng chuỗi: phép nhân không hỗ trợ &str.

## Ví dụ 2 — Quay quanh Y

```rust
use bevy::prelude::*;
fn main() {
    let q = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    let result = q * Vec3::Z;
    println!("{}", result.x.round());
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Truyền chuỗi vào `from_rotation_y`: hàm cần góc f32.

## Ví dụ 3 — Đổi độ sang radian

```rust
use bevy::prelude::*;
fn main() {
    let degrees = 90.0_f32;
    let q = Quat::from_rotation_x(degrees.to_radians());
    let result = q * Vec3::Y;
    println!("{}", result.z.round());
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Bỏ hậu tố `_f32` ở 90.0 trong ví dụ rồi gọi phương thức khi compiler không suy ra kiểu số phù hợp: kiểu số thực có thể bị mơ hồ.

## Kiểm tra và liên hệ

Đã biên dịch và chạy các ví dụ bằng Bevy 0.20.1; đây là kiểm tra không có cửa sổ, không chứng minh giao diện hoặc hình ảnh của game.

- [[Knowledge/Game-Development/Radian|Radian]] giải thích đơn vị góc; [[Knowledge/Game-Development/Rotation axes|trục quay]] giải thích X, Y, Z.
- [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|Bộ review theo task]] chỉ ra các vị trí trong game.

## Tự kiểm tra

Đổi góc quanh Y thành 0 và dự đoán thành phần X của kết quả.
