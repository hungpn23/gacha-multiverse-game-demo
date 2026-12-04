---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/ownership
---
# Mut::into_inner

**Mức độ** — Chưa đánh giá.

## Định nghĩa và khi dùng

Trong Bevy 0.20.1, `Mut<T>::into_inner(self)` nhận `Mut<T>` theo giá trị, đánh dấu component đã thay đổi và trả về `&mut T`. Dùng cách này khi phần code tiếp theo cần tham chiếu sửa trực tiếp và ông muốn chuyển quyền truy cập đang được `Mut<T>` giữ sang tham chiếu đó. Bevy đánh dấu ngay khi gọi hàm, kể cả khi chưa có phép ghi nào sau đó.

`Single::into_inner()` trả về kết quả truy vấn. Ví dụ, với `Single<(&mut Player, &mut Transform)>`, hàm trả về `(Mut<Player>, Mut<Transform>)`. Khi gọi tiếp `into_inner()` trên phần tử `Mut<Transform>`, kết quả mới là `&mut Transform`.

## Ví dụ chạy độc lập

Trong game, `reset_player` cập nhật vị trí qua `Mut<Transform>`. Ví dụ dưới đây lấy cùng kiểu dữ liệu từ một nhân vật giả và cho thấy cách nhận `&mut Transform` để đổi tọa độ X.

Cần Rust hỗ trợ edition 2024, Cargo và Bevy 0.20.1. Từ root dự án, chạy `mkdir -p tmp/mut-into-inner-demo/src` rồi lưu cấu hình dưới đây vào `tmp/mut-into-inner-demo/Cargo.toml`.

```toml
[package]
name = "mut-into-inner-demo"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Lưu đoạn sau vào `tmp/mut-into-inner-demo/src/main.rs`.

```rust
use bevy::prelude::*;

fn main() {
    let mut world = World::new();
    let player = world.spawn(Transform::default()).id();

    world.clear_trackers();

    let tracked_transform = world.get_mut::<Transform>(player).unwrap();

    assert!(!tracked_transform.is_changed());

    let transform: &mut Transform = tracked_transform.into_inner();
    let x_before = transform.translation.x;

    assert_eq!(x_before, 0.0);
    assert!(world.get_mut::<Transform>(player).unwrap().is_changed());

    let transform = world.get_mut::<Transform>(player).unwrap().into_inner();

    transform.translation.x = 2.0;

    let transform = world.get::<Transform>(player).unwrap();

    println!("x = {}", transform.translation.x);
}
```

Chạy từ root dự án bằng `cargo run --manifest-path tmp/mut-into-inner-demo/Cargo.toml --target-dir target`. Kết quả dự kiến là `x = 2`. Lần gọi đầu chỉ đọc X sau khi lấy tham chiếu. Phép kiểm tra ngay sau đó cho thấy component đã được đánh dấu thay đổi.

## Thử lỗi biên dịch

Thêm `println!("{}", tracked_transform.translation.x);` ngay sau dòng `let x_before = transform.translation.x;`. Compiler báo `E0382` vì lời gọi `into_inner()` đã chuyển `tracked_transform` vào hàm.

## Liên quan

- [[Knowledge/Bevy/Mut|Mut]] mô tả kiểu theo dõi thay đổi mà lời gọi này nhận.
- [[Knowledge/Bevy/Single#Định nghĩa và liên hệ với game|Single]] dùng cùng tên phương thức cho thao tác lấy kết quả truy vấn.
- [[Knowledge/Rust/Mutable reference|Mutable reference]] giải thích quyền truy cập của giá trị `&mut Transform` trả về.
- [[Knowledge/Rust/self receiver|self receiver]] giải thích vì sao lời gọi nhận `self` chuyển giá trị vào hàm.
