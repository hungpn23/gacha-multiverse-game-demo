---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# KeyCode

**Mức độ:** Chưa đánh giá.

`KeyCode` biểu diễn mã phím vật lý, chẳng hạn `KeyW` hay `Space`. Dùng nó để kiểm tra phím nào được nhấn hoặc nhả. Mã phím vật lý khác với ký tự văn bản người dùng nhập: ký tự có thể phụ thuộc bố cục bàn phím và phím bổ trợ.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo, tạo `tmp/keycode-learning/src` và `tmp/keycode-learning/Cargo.toml`:

```toml
[package]
name = "keycode-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Ví dụ độc lập: chép toàn bộ vào `tmp/keycode-learning/src/main.rs`, rồi chạy lệnh dưới ví dụ. Ví dụ không mở cửa sổ; Cargo có thể cần tải dependency.

## Ví dụ — Phân biệt hai phím

```rust
use bevy::prelude::*;

fn main() {
    let forward = KeyCode::KeyW;
    println!("{}", forward == KeyCode::KeyW);
}
```

Chạy: `cargo run --manifest-path tmp/keycode-learning/Cargo.toml`. Kết quả dự kiến: `true`.

**Thử lỗi compiler:** thay `KeyCode::KeyW` bằng `KeyCode::MissingKey`; tên mã phím đó không tồn tại.

## Kiểm tra và liên hệ

Chưa chạy riêng ví dụ hoặc lệnh trên; các mã phím được đối chiếu với Bevy 0.20.1.

- [[Knowledge/Bevy/ButtonInput|ButtonInput]]: lưu trạng thái nhấn và nhả theo từng mã phím.
