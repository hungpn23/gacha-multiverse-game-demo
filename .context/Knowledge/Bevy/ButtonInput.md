---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# ButtonInput

**Mức độ:** Chưa đánh giá.

`ButtonInput<T>` lưu trạng thái nhấn, vừa nhấn và vừa nhả của các nút kiểu `T`. Dùng `ButtonInput<KeyCode>` để đọc trạng thái bàn phím: `pressed` còn đúng khi phím được giữ; `just_pressed` chỉ đánh dấu lần vừa nhấn trong lượt cập nhật tương ứng. Trong ứng dụng thật, Bevy cập nhật trạng thái từ thiết bị; ba ví dụ sau tự thay đổi trạng thái để dễ thử, không mở cửa sổ.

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

Mỗi ví dụ độc lập: chép toàn bộ vào `tmp/input-learning/src/main.rs`, rồi chạy lệnh dưới ví dụ. Cargo có thể cần tải dependency.

## Ví dụ 1 — Kiểm tra phím đang được giữ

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

## Ví dụ 2 — Nhả phím

```rust
use bevy::prelude::*;

fn main() {
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::KeyA);
    keys.release(KeyCode::KeyA);
    println!("{}", keys.pressed(KeyCode::KeyA));
}
```

Chạy: `cargo run --manifest-path tmp/input-learning/Cargo.toml`. Kết quả dự kiến: `false`, vì phím đã được nhả.

**Thử lỗi compiler:** đổi `KeyCode::KeyA` thành `"A"`; kiểu chuỗi không phải mã phím.

## Ví dụ 3 — Vừa nhấn

```rust
use bevy::prelude::*;

fn main() {
    let mut keys = ButtonInput::<KeyCode>::default();
    keys.press(KeyCode::KeyD);
    println!("{}", keys.just_pressed(KeyCode::KeyD));
}
```

Chạy: `cargo run --manifest-path tmp/input-learning/Cargo.toml`. Kết quả dự kiến: `true`. Dùng `just_pressed` để di chuyển liên tục sẽ chỉ phản ứng lúc vừa nhấn; đó là hành vi không mong muốn lúc chạy, không phải lỗi compiler.

**Thử lỗi compiler:** thay mã phím bằng `42`; kiểu số không phải `KeyCode`.

## Kiểm tra và liên hệ

Chưa chạy riêng các ví dụ hoặc lệnh trên; cách đọc trạng thái đã được đối chiếu với ví dụ Bevy 0.20.1.

- [[Knowledge/Bevy/KeyCode|KeyCode]]: mã định danh phím vật lý mà `ButtonInput` theo dõi.
- [[Knowledge/Bevy/Res|Res]]: system có thể đọc trạng thái bàn phím được quản lý như resource.

## Tự kiểm tra

1. Khi giữ phím, `pressed` và `just_pressed` khác nhau như thế nào?
2. Tại sao ví dụ 2 in `false` sau khi nhả phím?
