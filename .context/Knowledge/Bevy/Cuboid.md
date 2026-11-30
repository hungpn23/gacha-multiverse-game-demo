---
type: knowledge
mastery:
reviewed_at:
tags:
  - domain/bevy
  - topic/scene
---
# Cuboid

**Mức độ:** Chưa đánh giá.

## Định nghĩa và tác dụng

Cuboid là hình hộp chữ nhật ba chiều, xác định bằng kích thước theo ba trục. Dùng nó để tạo hình đơn giản như sàn hoặc khối hộp trước khi cần mô hình chi tiết.

## Chuẩn bị chung

Cần Rust và Cargo, cùng Bevy **0.20.1**. Từ root dự án, tạo thư mục `tmp/bevy-learning/src` và file `tmp/bevy-learning/Cargo.toml` với nội dung:
```toml
[package]
name = "bevy-learning"
version = "0.1.0"
edition = "2024"

[dependencies]
bevy = "=0.20.1"
```
Ví dụ là chương trình độc lập: thay toàn bộ `tmp/bevy-learning/src/main.rs` bằng code của ví dụ rồi chạy lệnh ngay dưới ví dụ. Ví dụ chỉ in kết quả, không mở cửa sổ; ví dụ cần biên dịch và liên kết Bevy. Có thể cần mạng để Cargo tải dependency nếu máy chưa có sẵn.

## Ví dụ — Khối lập phương

```rust
use bevy::prelude::*;

fn main() {
    let shape = Cuboid::new(1.0, 1.0, 1.0);
    println!("{}", shape.half_size.x);
}
```
Chạy: `cargo run --manifest-path tmp/bevy-learning/Cargo.toml`.
Kết quả dự kiến: In `0.5`: thuộc tính ghi nửa kích thước.
**Thử lỗi compiler:** Bỏ một đối số trong `Cuboid::new`; compiler báo sai số lượng đối số.

## Kiểm tra

Đã biên dịch và chạy ví dụ bằng Cargo với Bevy 0.20.1 trong dự án tạm có bật `dynamic_linking`; kết quả in ra đúng như ghi trên máy hiện tại. Lệnh hướng dẫn dùng `src/main.rs` chưa được chạy nguyên văn. Ví dụ không kiểm tra hiển thị đồ họa.

## Liên hệ

- [[Maps/Bevy foundations|Các khái niệm nền]]: phần tổng hợp giải thích những thành phần cơ bản của ứng dụng; không khẳng định ông đã nắm các nội dung đó.
- [[Knowledge/Bevy/Mesh|Mesh]]: Hình hộp có thể được chuyển thành dữ liệu hình học để hiển thị.
