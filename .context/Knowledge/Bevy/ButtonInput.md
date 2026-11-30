---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# ButtonInput

**Mức độ:** Chưa đánh giá.

`ButtonInput<T>` lưu trạng thái nhấn, vừa nhấn và vừa nhả của các nút kiểu `T`. Dùng `ButtonInput<KeyCode>` để đọc trạng thái bàn phím: `pressed` đúng khi phím đang được giữ; `just_pressed` đúng trong lượt vừa nhấn; `just_released` đúng trong lượt vừa nhả. Trong ứng dụng thật, Bevy cập nhật trạng thái từ thiết bị; ví dụ sau tự thay đổi trạng thái để dễ thử, không mở cửa sổ.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo, tạo `tmp/input-learning/src` và `tmp/input-learning/Cargo.toml`:

```toml
[package]
name = "input-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Ví dụ độc lập: chép toàn bộ vào `tmp/input-learning/src/main.rs`, rồi chạy lệnh dưới ví dụ. Cargo có thể cần tải dependency.

## Ví dụ — Kiểm tra phím đang được giữ

```rust
use bevy::prelude::*;

fn main() {
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::KeyW);
    println!("{}", keys.pressed(KeyCode::KeyW));
}
```

Chạy: `cargo run --manifest-path tmp/input-learning/Cargo.toml`. Kết quả dự kiến: `true`.

**Thử lỗi compiler:** xóa `mut` khỏi `keys`; không thể gọi `press` để sửa trạng thái.

## Kiểm tra và liên hệ

Chưa chạy riêng ví dụ hoặc lệnh trên; cách đọc trạng thái đã được đối chiếu với ví dụ Bevy 0.20.1.

- [[Knowledge/Bevy/KeyCode|KeyCode]]: mã định danh phím vật lý mà `ButtonInput` theo dõi.
- [[Knowledge/Bevy/Res|Res]]: system có thể đọc trạng thái bàn phím được quản lý như resource.
