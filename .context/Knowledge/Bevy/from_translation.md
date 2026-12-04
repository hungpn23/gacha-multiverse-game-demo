---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Transform::from_translation

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`Transform::from_translation(position)` tạo một `Transform` mới với vị trí là `position`, chưa xoay và có tỉ lệ `(1, 1, 1)`. Dùng khi đã có vị trí dạng `Vec3`. `Transform::from_xyz(x, y, z)` cho cùng kết quả khi truyền ba số tương ứng. Trong game, vị trí được tính từ điểm camera nhìn tới cộng độ dời; ví dụ dưới giản lược thành một vị trí cố định.

## Ví dụ độc lập

Cần Rust hỗ trợ edition 2024, Cargo và Bevy 0.20.1. Từ root repo, tạo `tmp/transform-learning/src` và `tmp/transform-learning/Cargo.toml`:

```toml
[package]
name = "transform-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = "=0.20.1"
```

Chép code vào `tmp/transform-learning/src/main.rs`:

```rust
use bevy::prelude::*;

fn main() {
    let position = Vec3::new(0.0, 3.0, 4.0);
    let transform = Transform::from_translation(position);

    println!("position: {}", transform.translation);
    println!("scale: {}", transform.scale);
    println!("no rotation: {}", transform.rotation == Quat::IDENTITY);
}
```

Chạy `cargo run --manifest-path tmp/transform-learning/Cargo.toml`. Dự kiến vị trí `(0, 3, 4)`, tỉ lệ `(1, 1, 1)` và `no rotation: true`; không mở cửa sổ. Cargo có thể cần tải dependency.

**Thử lỗi compiler:** thay `position` bằng `3.0`; hàm yêu cầu `Vec3`, không phải một số. Nhập nhầm tọa độ nhưng vẫn đúng kiểu chỉ làm vị trí sai lúc chạy; compiler không biết ý định của ông.

## Kiểm tra và liên hệ

Đối chiếu source Bevy 0.20.1. Ví dụ và lệnh với đường dẫn trên chưa được chạy; không kiểm tra đồ họa.

- [[Knowledge/Bevy/Transform|Transform]] chứa vị trí, hướng và tỉ lệ.
- [[Knowledge/Bevy/Vec3|Vec3]] biểu diễn ba tọa độ truyền vào.
- [[Knowledge/Bevy/look_at|look_at]] có thể xoay transform sau khi tạo vị trí.
