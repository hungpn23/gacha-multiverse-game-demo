---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# OrthographicProjection

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

`OrthographicProjection` mô tả phép chiếu trực giao: trong mô hình này kích thước chiếu không nhỏ đi chỉ vì vật ở xa camera hơn. `ScalingMode::FixedHorizontal` giữ bề rộng vùng nhìn theo đơn vị thế giới, còn chiều cao thay đổi theo tỉ lệ viewport. Game dùng chế độ này để giữ bề ngang; dùng khi muốn kích thước đối tượng không đổi theo khoảng cách như camera hiện tại.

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

## Ví dụ 1 — Khởi tạo projection

```rust
use bevy::prelude::*;
fn main() {
    let projection = OrthographicProjection::default_3d();
    println!("{}", projection.scale);
}
```

Kết quả dự kiến: `1`.

**Thử lỗi compiler:** Gọi `OrthographicProjection::new()` không có hàm này trong API được dùng; compiler sẽ báo không tìm thấy hàm.

## Ví dụ 2 — Bề rộng cố định

```rust
use bevy::{camera::ScalingMode, prelude::*};
fn main() {
    let projection = OrthographicProjection {
        scaling_mode: ScalingMode::FixedHorizontal { viewport_width: 20.0 },
        ..OrthographicProjection::default_3d()
    };
    if let ScalingMode::FixedHorizontal { viewport_width } = projection.scaling_mode {
        println!("{viewport_width}");
    }
}
```

Kết quả dự kiến: `20`.

**Thử lỗi compiler:** Đổi `viewport_width: 20.0` thành chuỗi: trường yêu cầu f32.

## Ví dụ 3 — Thay bề rộng

```rust
use bevy::{camera::ScalingMode, prelude::*};
fn main() {
    let mut projection = OrthographicProjection::default_3d();
    projection.scaling_mode = ScalingMode::FixedHorizontal { viewport_width: 10.0 };
    if let ScalingMode::FixedHorizontal { viewport_width } = projection.scaling_mode {
        println!("{viewport_width}");
    }
}
```

Kết quả dự kiến: `10`.

**Thử lỗi compiler:** Bỏ `mut` khỏi projection: không thể gán trường của binding bất biến.

## Kiểm tra và liên hệ

Đã biên dịch và chạy các ví dụ bằng Bevy 0.20.1; đây là kiểm tra không có cửa sổ, không chứng minh giao diện hoặc hình ảnh của game.

- [[Knowledge/Bevy/Camera3d|Camera3d]] tạo camera; [[Knowledge/Bevy/Transform|Transform]] quyết định vị trí và hướng camera.
- [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|Bộ review theo task]] chỉ ra các vị trí trong game.

## Tự kiểm tra

Nếu cửa sổ cao hơn nhưng rộng không đổi, điều gì thay đổi ở vùng nhìn cố định bề ngang?
