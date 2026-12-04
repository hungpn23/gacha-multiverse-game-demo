---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Transform::look_at

**Mức độ:** Chưa đánh giá.

## Định nghĩa

`transform.look_at(target, up)` sửa hướng xoay của transform hiện có để hướng trước của nó nhìn về điểm `target`. `up` là hướng tham chiếu cho phía trên, giúp chọn độ nghiêng quanh hướng nhìn; hướng lên thực tế phải vuông góc hướng nhìn nên không nhất thiết trùng hoàn toàn `up`. Vị trí và tỉ lệ không đổi. Với camera, hướng trước là trục Z âm cục bộ. Trong game, `target` là điểm camera hướng tới và `Vec3::Y` chọn Y dương làm hướng lên tham chiếu.

`looking_at` trả về một transform với hướng mới; `look_at` sửa trực tiếp transform hiện có. Nếu target trùng vị trí, hoặc hướng nhìn song song với up, Bevy 0.20.1 chọn hướng thay thế; kết quả không còn thể hiện một hướng nhìn duy nhất theo ý định ban đầu.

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
    let mut camera = Transform::from_xyz(0.0, 0.0, 4.0);
    let target = Vec3::ZERO;

    camera.look_at(target, Vec3::Y);
    println!("position: {}", camera.translation);
    println!("forward: {}", camera.forward());
}
```

Chạy `cargo run --manifest-path tmp/transform-learning/Cargo.toml`. Dự kiến vị trí `(0, 0, 4)`, hướng nhìn gần `(0, 0, -1)`. Ví dụ giản lược phép đặt và hướng camera của game, chỉ in số và không mở cửa sổ. Cargo có thể cần tải dependency.

**Thử lỗi compiler:** bỏ `mut` khỏi `camera`; `look_at` cần quyền sửa transform. Truyền nhầm tọa độ target vẫn đúng kiểu có thể khiến camera nhìn sai khi chạy, compiler không phát hiện ý định đó.

## Kiểm tra và liên hệ

Đối chiếu source Bevy 0.20.1. Ví dụ và lệnh với đường dẫn trên chưa được chạy; không kiểm tra đồ họa.

- [[Knowledge/Bevy/Transform|Transform]] chứa hướng được sửa và vị trí dùng để tính hướng nhìn.
- [[Knowledge/Bevy/Vec3|Vec3]] biểu diễn target và hướng up.
- [[Knowledge/Bevy/from_translation|from_translation]] tạo transform tại vị trí trước khi hướng nhìn được tính.
