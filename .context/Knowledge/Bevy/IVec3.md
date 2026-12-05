---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# IVec3

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

`IVec3` là vector gồm ba số nguyên có dấu `(x, y, z)`. Dùng kiểu này khi mỗi trục chỉ nhận giá trị nguyên, như tọa độ ô và hướng nhảy một ô. Trong game, X là cột, Z là hàng và Y của ô bằng `0` trên mặt đất. `IVec3::NEG_Z` là hướng `(0, 0, -1)` mà phím W tạo ra.

`as_vec3()` chuyển từng thành phần nguyên sang số thực và giữ nguyên thứ tự X/Y/Z. Game dùng kết quả cho vị trí hiển thị, vì nhân vật có thể đi qua những vị trí nằm giữa hai ô và có độ cao phân số khi nhảy.

## Ví dụ — Tính điểm đáp khi nhấn W

Cần Cargo, Rust hỗ trợ edition 2024 và Bevy 0.20.1. Từ root repo, tạo `tmp/ivec3-note/src` và lưu nội dung sau vào `tmp/ivec3-note/Cargo.toml`.

```toml
[package]
name = "ivec3-note"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", default-features = false }
```

Chép ví dụ vào `tmp/ivec3-note/src/main.rs`. Nó dùng phép cộng ô và chuyển kiểu như trong `Player::hop`, với hướng W được gán sẵn.

```rust
use bevy::prelude::IVec3;

fn main() {
    let position = IVec3::new(2, 0, -3);
    let destination = position + IVec3::NEG_Z;
    let landing_position = destination.as_vec3();

    println!("Ô đích: ({}, {}, {})", destination.x, destination.y, destination.z);
    println!(
        "Điểm đáp: ({:.1}, {:.1}, {:.1})",
        landing_position.x, landing_position.y, landing_position.z,
    );
}
```

Từ root, chạy `cp Cargo.lock tmp/ivec3-note/Cargo.lock`, rồi chạy `cargo run --manifest-path tmp/ivec3-note/Cargo.toml`. Kết quả dự kiến gồm `Ô đích: (2, 0, -4)` và `Điểm đáp: (2.0, 0.0, -4.0)`.

**Thử lỗi compiler.** Đổi `IVec3::new(2, 0, -3)` thành `IVec3::new(2, 0.5, -3)`. Đối số Y phải là số nguyên `i32`, nên compiler báo kiểu không khớp. Nếu dùng `IVec3::NEG_Y` thay cho `IVec3::NEG_Z`, chương trình vẫn biên dịch nhưng sẽ giảm độ cao thay vì tiến một hàng.

**Kiểm tra.** Ví dụ chạy bằng Bevy 0.20.1 cho hai dòng như dự kiến. Bản đổi Y thành `0.5` báo `E0308`.

## Liên hệ

- [[Knowledge/Bevy/IVec2|IVec2]] giải thích cách biểu diễn cột và hàng bằng hai số nguyên trong lưới cũ.
- [[Knowledge/Bevy/Vec3|Vec3]] giữ vị trí 3D có thể chứa phần lẻ khi vật thể di chuyển.
- [[Knowledge/Game-Development/3D coordinates|Tọa độ 3D]] giải thích các trục được dùng để đặt ô và dựng cảnh.
