---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/ownership
---
# Mut

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi dùng

`Mut<T>` là kiểu Bevy trả về khi cho phép sửa một component kiểu `T` đã có trong thế giới game. Nó giữ quyền truy cập có thể sửa và thông tin để Bevy theo dõi thay đổi. Khi ghi qua `*value` hoặc qua một trường như `value.translation`, Bevy đánh dấu component đã thay đổi.

Trong `reset_player` ở `src/player.rs`, phần truy vấn `&mut Transform` cho ra một `Mut<Transform>`. Phép gán `*transform = Transform::default()` thay toàn bộ giá trị component. Phép gán `transform = Transform::default()` nhắm vào chính biến kiểu `Mut<Transform>` và bị từ chối vì hai vế khác kiểu.

## Ví dụ chạy độc lập

Ví dụ tạo một nhân vật giả chỉ có vị trí. Nó dùng `World::get_mut` để lấy cùng kiểu `Mut<Transform>` như trong game, bỏ qua các phần khác của nhân vật và luồng chơi lại. Ví dụ chạy trong bộ nhớ và không mở cửa sổ.

Cần Rust hỗ trợ edition 2024, Cargo và Bevy 0.20.1. Từ root repo, tạo `tmp/mut-demo/src` bằng `mkdir -p tmp/mut-demo/src`. Lưu cấu hình sau vào `tmp/mut-demo/Cargo.toml`.

```toml
[package]
name = "mut-demo"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Lưu code sau vào `tmp/mut-demo/src/main.rs` rồi chạy `cargo run --manifest-path tmp/mut-demo/Cargo.toml` từ root repo.

```rust
use bevy::prelude::*;

fn main() {
    let mut world = World::new();
    let player = world.spawn(Transform::from_xyz(3.0, 0.0, -5.0)).id();
    let mut transform = world.get_mut::<Transform>(player).unwrap();

    *transform = Transform::default();

    let stored_transform = world.get::<Transform>(player).unwrap();

    assert_eq!(*stored_transform, Transform::default());
    println!("Đã đặt lại vị trí {0} và tỉ lệ {1}.", stored_transform.translation, stored_transform.scale);
}
```

Kết quả dự kiến là vị trí `[0, 0, 0]` và tỉ lệ `[1, 1, 1]`. Phép kiểm tra đọc lại component từ thế giới game để xác nhận cả hướng xoay cũng về mặc định.

## Thử lỗi biên dịch

- Bỏ dấu `*` trong phép gán. Compiler báo `E0308` vì đích có kiểu `Mut<Transform>` còn giá trị gán có kiểu `Transform`.
- Bỏ `mut` ở `let mut transform`. Compiler báo `E0596` vì thao tác ghi cần mượn biến `transform` theo cách cho phép sửa.

## Liên quan

- [[Knowledge/Bevy/Single|Single]] trả dữ liệu truy vấn của một entity, trong đó truy vấn component có thể sửa cho ra `Mut<T>`.
- [[Knowledge/Rust/Dereference|Dereference]] giải thích dấu `*` dùng để truy cập giá trị bên trong.
- [[Knowledge/Bevy/Transform|Transform]] mô tả dữ liệu mà `Mut<Transform>` cho phép cập nhật.
