---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# Event

**Mức độ** — Chưa đánh giá.

## Định nghĩa

Trong Bevy 0.20.1, `Event` mô tả một việc kích hoạt observer. Với `World::trigger(...)`, observer chạy ngay trong lời gọi trigger. Với `Commands::trigger(...)`, lệnh kích hoạt được xếp hàng và observer chạy lúc lệnh được áp dụng. Dùng cơ chế này cho phản ứng trực tiếp như xử lý việc một nút vừa được kích hoạt.

`Message` phục vụ luồng có hàng đợi. System gửi bằng `MessageWriter`, system nhận đọc bằng `MessageReader` khi đến lượt nó chạy. Từ Bevy 0.17, kiểu sự kiện có hàng đợi của các bản cũ được gọi là `Message`, còn `Event` phục vụ observer. [Bevy 0.17](https://bevy.org/news/bevy-0-17/#events-vs-messages) · [API Event](https://docs.rs/bevy/latest/bevy/ecs/event/trait.Event.html)

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo, chạy `mkdir -p tmp/bevy-event/src`, rồi tạo `tmp/bevy-event/Cargo.toml` với nội dung sau.

```toml
[package]
name = "bevy-event-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

## Ví dụ

Mã cũ dùng `On<Activate>` để xử lý nút bắt đầu. Ví dụ sau mô phỏng lần kích hoạt bằng `StartPressed`, thay nút và cửa sổ bằng một lời gọi trực tiếp để quan sát thời điểm observer chạy. Chép toàn bộ vào `tmp/bevy-event/src/main.rs`.

```rust
use bevy::prelude::*;

#[derive(Event)]
struct StartPressed;

fn log_start(_: On<StartPressed>) {
    println!("Observer nhận nút Start");
}

fn main() {
    let mut app = App::new();

    app.add_observer(log_start);
    println!("Trước trigger");
    app.world_mut().trigger(StartPressed);
    println!("Sau trigger");
}
```

Chạy `cargo run --manifest-path tmp/bevy-event/Cargo.toml`. Dòng từ observer in giữa `Trước trigger` và `Sau trigger`.

## Thử thay đổi

Bỏ `#[derive(Event)]`. `StartPressed` mất trait `Event`, nên kiểu tham số `On<StartPressed>` và lời gọi `trigger(StartPressed)` đều không hợp lệ. Nếu chỉ bỏ `app.add_observer(log_start)`, chương trình vẫn biên dịch và in hai dòng bao quanh lời gọi `trigger`.

## Kiểm tra

Đã chạy trong một dự án Cargo tạm dùng Bevy 0.20.1. Observer in giữa hai dòng như dự kiến, bỏ `derive` báo `E0277`, và bỏ đăng ký observer vẫn chạy với hai dòng. Ví dụ kiểm tra thứ tự gọi trên terminal.

## Liên hệ

- [[Knowledge/Bevy/Message|Message]] dùng để chuyển dữ liệu qua hàng đợi giữa các system.
- [[Knowledge/Bevy/Commands|Commands]] giải thích lúc các lệnh đã xếp hàng được áp dụng.
- [[Codebase/Review theo task/18 - Menu, màn kết thúc và chơi lại|Menu và màn kết thúc]] ghi lại cách bản game trước gắn observer vào nút.
