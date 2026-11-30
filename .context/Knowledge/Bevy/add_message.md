---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---

# add_message

**Mức độ:** Chưa đánh giá.

`app.add_message::<T>()` đăng ký kiểu message `T` cho ứng dụng và thiết lập phần lưu trữ cần thiết. Ví dụ, phải đăng ký `CoinCollected` trước khi các system gửi hoặc đọc kiểu này.

Message là dữ liệu tồn tại ngắn hạn, không phải nơi lưu điểm lâu dài. Ví dụ dưới đây giản lược game: không có đồ họa hay tính khoảng cách, chỉ mô phỏng việc coin đã được nhặt.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo tạo `tmp/message-learning/src` và file `tmp/message-learning/Cargo.toml`:

```toml
[package]
name = "message-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }

[profile.dev]
opt-level = 1

[profile.dev.package."*"]
opt-level = 3
```

Với ví dụ độc lập, chép toàn bộ code vào `tmp/message-learning/src/main.rs` rồi chạy `cargo run --manifest-path tmp/message-learning/Cargo.toml`. Ví dụ không mở cửa sổ; Cargo có thể cần tải dependency.

## Ví dụ — Một coin được nhặt

Một thông báo tương ứng một coin; kết quả dự kiến là `Nhặt 1 coin`.

```rust
use bevy::prelude::*;

#[derive(Message)]
struct CoinCollected;

fn collect(mut writer: MessageWriter<CoinCollected>) {
    writer.write(CoinCollected);
}

fn show(mut reader: MessageReader<CoinCollected>) {
    for _ in reader.read() {
        println!("Nhặt 1 coin");
    }
}

fn main() {
    let mut app = App::new();
    app.add_message::<CoinCollected>();
    app.add_systems(Update, collect);
    app.add_systems(Update, show.after(collect));
    app.update();
}
```

Chạy: `cargo run --manifest-path tmp/message-learning/Cargo.toml`.

**Thử lỗi compiler:** Thay `CoinCollected` trong `add_message` bằng `u32`; `u32` không triển khai `Message`. Bỏ đăng ký `app.add_message` có thể vẫn biên dịch nhưng system thiếu dữ liệu message khi chạy; đây là lỗi runtime.

## Liên quan

- [[Knowledge/Bevy/Message|Message]]: định nghĩa thông tin được gửi.
- [[Knowledge/Bevy/MessageWriter|MessageWriter]]: gửi thông tin sau khi nhặt coin.
- [[Knowledge/Bevy/MessageReader|MessageReader]]: cho từng system đọc thông tin riêng.
- [[Knowledge/Bevy/IntoScheduleConfigs|IntoScheduleConfigs]]: sắp thứ tự gửi trước đọc trong cùng lượt cập nhật.
