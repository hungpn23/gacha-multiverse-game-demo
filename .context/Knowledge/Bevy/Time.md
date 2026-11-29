---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# Time

**Mức độ:** Chưa đánh giá.

`Time` lưu thông tin về thời gian, gồm khoảng thời gian của lần cập nhật gần nhất và tổng thời gian đã trôi qua. Trong ứng dụng Bevy, dùng thời gian giữa các lần cập nhật để điều chỉnh lượng chuyển động theo thời gian thay vì tăng một lượng cố định mỗi lần cập nhật. Thời gian có thể chịu ảnh hưởng của cách cấu hình đồng hồ; ví dụ trong note dùng đồng hồ tự tiến thủ công.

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

Với mỗi ví dụ, chép toàn bộ code vào `tmp/time-learning/src/main.rs` rồi chạy lệnh ngay sau ví dụ. Các ví dụ độc lập, không cần đồ họa; Cargo có thể cần tải dependency.

## Ví dụ 1 — Khoảng thời gian lần cập nhật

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

## Ví dụ 2 — Tổng thời gian

```rust
use bevy::prelude::*;
use std::time::Duration;

fn main() {
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_secs(1));
    time.advance_by(Duration::from_secs(2));
    println!("{}", time.elapsed_secs());
}
```

Chạy: `cargo run --manifest-path tmp/time-learning/Cargo.toml`. Kết quả: `3` giây tổng cộng.

**Thử lỗi compiler:** thay đối số `Duration::from_secs(1)` bằng `1`; `advance_by` yêu cầu `Duration`.

## Ví dụ 3 — Tính lượng chuyển động

```rust
use bevy::prelude::*;
use std::time::Duration;

fn main() {
    let mut time = Time::<()>::default();
    time.advance_by(Duration::from_millis(500));
    let distance = 4.0 * time.delta_secs();
    println!("{distance}");
}
```

Chạy: `cargo run --manifest-path tmp/time-learning/Cargo.toml`. Kết quả: `2` đơn vị khi tốc độ là 4 đơn vị/giây và thời gian là nửa giây. Nhân sai thời gian có thể làm tốc độ sai lúc chạy; compiler không tự phát hiện điều đó.

**Thử lỗi compiler:** thay `4.0` bằng `"4"`; không thể nhân chuỗi với số.

## Kiểm tra và liên hệ

Chưa chạy riêng các ví dụ hoặc kiểm tra lệnh với đường dẫn ở trên. API được đối chiếu với Bevy 0.20.1; các ví dụ không kiểm tra đồ họa.

- [[Knowledge/Bevy/Res|Res]]: dùng để đọc `Time` khi nó là resource trong system.
- [[Knowledge/Bevy/Transform|Transform]]: vị trí hoặc hướng có thể thay đổi dựa trên thời gian đã qua.

## Tự kiểm tra

1. `delta_secs` khác `elapsed_secs` thế nào?
2. Nếu tốc độ là 2 đơn vị/giây, sau 0,25 giây di chuyển bao nhiêu?
