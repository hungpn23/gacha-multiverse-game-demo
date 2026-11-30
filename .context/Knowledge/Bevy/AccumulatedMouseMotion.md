---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
---
# AccumulatedMouseMotion

**Mức độ:** Chưa đánh giá.

## Định nghĩa và khi nào dùng

`AccumulatedMouseMotion` là dữ liệu Bevy cộng dồn chuyển động chuột được ghi nhận trong một lượt cập nhật. `delta.x` biểu thị chuyển động ngang và `delta.y` biểu thị chuyển động dọc; cả hai mô tả **độ thay đổi**, không phải tọa độ hiện tại của con trỏ trên cửa sổ. Đơn vị và độ nhạy cảm nhận có thể phụ thuộc thiết bị, hệ điều hành và cấu hình.

Trong vòng chạy thông thường với bộ xử lý đầu vào mặc định, Bevy cập nhật giá trị này mỗi lượt. Dùng nó khi cần phản ứng với độ dịch chuyển chuột, chẳng hạn điều khiển góc nhìn. Bản thân giá trị là lượng chuyển động được cộng dồn, nên ví dụ điều khiển góc nhìn chính thức của Bevy 0.20.1 không nhân thêm với thời gian giữa các lượt: làm vậy sẽ thay đổi độ nhạy theo nhịp cập nhật.

Ví dụ dưới đây tự đặt số để quan sát dữ liệu; không đọc chuột thật hoặc mở cửa sổ.

## Chuẩn bị

Cần Rust, Cargo và Bevy **0.20.1**. Từ root repo, tạo `tmp/mouse-motion-learning/src` và `tmp/mouse-motion-learning/Cargo.toml`:

```toml
[package]
name = "mouse-motion-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
```

Ví dụ độc lập: chép toàn bộ code vào `tmp/mouse-motion-learning/src/main.rs` rồi chạy lệnh ngay dưới ví dụ. Cargo có thể cần tải dependency.

## Ví dụ — Không có chuyển động

Mục đích: xem giá trị mặc định của chuyển động ngang.

```rust
use bevy::input::mouse::AccumulatedMouseMotion;

fn main() {
    let motion = AccumulatedMouseMotion::default();
    println!("{}", motion.delta.x);
}
```

Chạy: `cargo run --manifest-path tmp/mouse-motion-learning/Cargo.toml`. Kết quả dự kiến: `0`.

**Thử lỗi compiler:** đổi `motion.delta.x` thành `motion.delta.missing`; không có trường đó.

## Kiểm tra

Đã chạy ví dụ trong dự án tạm bằng Cargo với Bevy 0.20.1; kết quả đúng như trên. Chưa chạy nguyên văn lệnh với đường dẫn `tmp/mouse-motion-learning`. Cách dùng đã đối chiếu với ví dụ `first_person_view_model` của Bevy 0.20.1. Ví dụ không kiểm tra chuột vật lý hay hành vi cửa sổ.

## Liên hệ

- [[Knowledge/Bevy/Res|Res]]: system có thể đọc dữ liệu chuyển động chuột dùng chung.
- [[Knowledge/Bevy/Transform|Transform]]: dữ liệu chuyển động có thể dùng để thay đổi hướng góc nhìn.
- [[Knowledge/Bevy/Time|Time]]: dữ liệu chuột trong note này đã là độ thay đổi, khác với tốc độ cần nhân thời gian để tính quãng đường.
