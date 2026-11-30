---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Time

**Mức độ:** Chưa đánh giá.

`Time` lưu thông tin về thời gian. `delta_secs()` trả số giây của lần cập nhật gần nhất, còn `elapsed_secs()` trả tổng số giây đã trôi qua trên đồng hồ đó. Trong ứng dụng Bevy, dùng thời gian giữa các lần cập nhật để điều chỉnh lượng chuyển động theo thời gian thay vì tăng một lượng cố định mỗi lần cập nhật. Thời gian có thể chịu ảnh hưởng của cách cấu hình đồng hồ; ví dụ trong note dùng đồng hồ tự tiến thủ công.

## Chuẩn bị

Cần Rust, Cargo và Bevy 0.20.1. Từ root repo tạo `tmp/time-learning/src` và `tmp/time-learning/Cargo.toml`:

```toml
[package]
name = "time-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Với ví dụ, chép toàn bộ code vào `tmp/time-learning/src/main.rs` rồi chạy lệnh ngay sau ví dụ. Ví dụ độc lập, không cần đồ họa; Cargo có thể cần tải dependency.

## Ví dụ — Khoảng thời gian lần cập nhật

```rust
use bevy::prelude::*;
use std::time::Duration;

fn main() {
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(500));
    println!("{}", time.delta_secs());
}
```

Chạy: `cargo run --manifest-path tmp/time-learning/Cargo.toml`. Kết quả: `0.5` giây cho lần cập nhật gần nhất.

**Thử lỗi compiler:** xóa `mut` ở `time`; không thể thay đổi đồng hồ bất biến.

## Kiểm tra và liên hệ

Chưa chạy riêng ví dụ hoặc kiểm tra lệnh với đường dẫn ở trên. API được đối chiếu với Bevy 0.20.1; ví dụ không kiểm tra đồ họa.

- [[Knowledge/Bevy/Res|Res]]: dùng để đọc `Time` khi nó là resource trong system.
- [[Knowledge/Bevy/Transform|Transform]]: vị trí hoặc hướng có thể thay đổi dựa trên thời gian đã qua.
