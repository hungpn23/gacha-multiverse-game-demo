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

Mỗi ví dụ độc lập: chép toàn bộ vào `tmp/keycode-learning/src/main.rs`, rồi chạy lệnh dưới ví dụ. Các ví dụ không mở cửa sổ; Cargo có thể cần tải dependency.

## Ví dụ 1 — Phân biệt hai phím

```rust
use bevy::prelude::*;

fn main() {
    let forward = KeyCode::KeyW;
    println!("{}", forward == KeyCode::KeyW);
}
```

Chạy: `cargo run --manifest-path tmp/keycode-learning/Cargo.toml`. Kết quả dự kiến: `true`.

**Thử lỗi compiler:** thay `KeyCode::KeyW` bằng `KeyCode::MissingKey`; tên mã phím đó không tồn tại.

## Ví dụ 2 — Kiểm tra một phím khác

```rust
use bevy::prelude::*;

fn main() {
    let forward = KeyCode::KeyW;
    println!("{}", forward == KeyCode::KeyS);
}
```

Chạy: `cargo run --manifest-path tmp/keycode-learning/Cargo.toml`. Kết quả dự kiến: `false` vì hai mã khác nhau.

**Thử lỗi compiler:** so sánh `forward` với `"W"`; chuỗi không phải `KeyCode`.

## Ví dụ 3 — Mã phím khoảng trắng

```rust
use bevy::prelude::*;

fn main() {
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::Space);
    println!("{}", keys.pressed(KeyCode::Space));
}
```

Chạy: `cargo run --manifest-path tmp/keycode-learning/Cargo.toml`. Kết quả dự kiến: `true`. Kiểm tra nhầm mã hợp lệ vẫn biên dịch nhưng có thể tạo điều khiển sai lúc chạy.

**Thử lỗi compiler:** thay `KeyCode::Space` bằng `"Space"` trong `press`; kiểu chuỗi không phù hợp.

## Kiểm tra và liên hệ

Chưa chạy riêng các ví dụ hoặc lệnh trên; các mã phím được đối chiếu với Bevy 0.20.1.

- [[Knowledge/Bevy/ButtonInput|ButtonInput]]: lưu trạng thái nhấn và nhả theo từng mã phím.

## Tự kiểm tra

1. `KeyCode::KeyW` biểu diễn phím vật lý hay ký tự văn bản được nhập?
2. Sửa ví dụ 3 để kiểm tra một phím khác, rồi dự đoán và chạy kết quả.
